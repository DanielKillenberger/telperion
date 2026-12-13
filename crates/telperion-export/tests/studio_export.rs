//! Studio export options, detail integrity, estimate accuracy, collider
//! reconstruction and checked-length / allocation refusals (R3, R5–R9, R11, R13).
mod glb;
use glb::{parse, Glb};
use serde_json::Value;
use telperion_core::{
    colliders::{self, Fit},
    presets::{Family, Preset},
    Error,
};
use telperion_export::{
    check_glb_lengths, export, try_reserve_bytes, write_json_fallible, ExportOptions,
    FoliageDetail, Options, Prepared, WoodDetail,
};

fn compact_oak() -> Family {
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 15.0;
    family
}

fn reducible_oak() -> Family {
    let mut family = compact_oak();
    family.surface.lobes = 0;
    family.surface.radial_segments = 24;
    family
}

fn idx(v: &Value) -> usize {
    v.as_u64().expect("index") as usize
}

fn decoded_counts(g: &Glb) -> (u64, u64, usize, usize) {
    let meshes = g.array("meshes");
    let mut wood_tris = 0u64;
    let mut mesh_tris = Vec::with_capacity(meshes.len());
    for mesh in meshes {
        let mut tris = 0u64;
        for p in mesh["primitives"].as_array().unwrap() {
            let count = g.count(idx(&p["indices"])) as u64;
            tris += count / 3;
        }
        if mesh["name"] == "wood" {
            wood_tris += tris;
        }
        mesh_tris.push(tris);
    }

    let mut foliage_tris = 0u64;
    let mut capsules = 0usize;
    for node in g.array("nodes") {
        if let Some(inst) = node.pointer("/extensions/EXT_mesh_gpu_instancing/attributes") {
            let instances = g.count(idx(&inst["TRANSLATION"])) as u64;
            let m = idx(&node["mesh"]);
            foliage_tris += mesh_tris[m] * instances;
        }
        if node.pointer("/extras/telperion/collider").is_some() {
            capsules += 1;
        }
    }
    let joints = g
        .array("skins")
        .first()
        .map_or(0, |s| s["joints"].as_array().unwrap().len());
    (wood_tris, foliage_tris, capsules, joints)
}

fn rotate_quat(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let (qx, qy, qz, qw) = (q[0], q[1], q[2], q[3]);
    let tx = 2.0 * (qy * v[2] - qz * v[1]);
    let ty = 2.0 * (qz * v[0] - qx * v[2]);
    let tz = 2.0 * (qx * v[1] - qy * v[0]);
    [
        v[0] + qw * tx + (qy * tz - qz * ty),
        v[1] + qw * ty + (qz * tx - qx * tz),
        v[2] + qw * tz + (qx * ty - qy * tx),
    ]
}

fn node_world_translation(g: &Glb, parents: &[Option<usize>], node_idx: usize) -> [f64; 3] {
    let mut cur = Some(node_idx);
    let mut pos = [0.0; 3];
    while let Some(i) = cur {
        if let Some(t) = g.array("nodes")[i]
            .get("translation")
            .and_then(Value::as_array)
        {
            pos[0] += t[0].as_f64().unwrap();
            pos[1] += t[1].as_f64().unwrap();
            pos[2] += t[2].as_f64().unwrap();
        }
        cur = parents[i];
    }
    pos
}

#[test]
fn all_eight_switch_combinations_match_summary_and_contracts() {
    let family = compact_oak();
    let expected_fit = colliders::fit_diagnosed(
        &telperion_core::mesh::drawn(&family).unwrap().curve,
        Fit::default(),
    )
    .unwrap();

    for skin in [false, true] {
        for foliage in [false, true] {
            for colliders in [false, true] {
                let options = ExportOptions {
                    skin,
                    foliage,
                    colliders,
                    wood_detail: WoodDetail::Full,
                    foliage_detail: FoliageDetail::Full,
                    scaffold: Fit::default(),
                };
                let prepared = Prepared::prepare(&family, options).unwrap();
                let summary = prepared.summary();
                let bytes = prepared.to_glb().unwrap();

                // Full detail with foliage matches native `export` byte-for-byte.
                if foliage {
                    let native = export(
                        &family,
                        Options {
                            skin,
                            colliders,
                            scaffold: Fit::default(),
                        },
                    )
                    .unwrap();
                    assert_eq!(bytes, native, "skin={skin} colliders={colliders}");
                }

                let g = parse(&bytes);
                let (wood_tris, foliage_tris, capsule_count, joint_count) = decoded_counts(&g);
                assert_eq!(summary.wood_triangles, wood_tris);
                assert_eq!(summary.foliage_triangles, foliage_tris);
                assert_eq!(summary.capsule_count, capsule_count);
                assert_eq!(summary.joint_count, joint_count);

                // Estimate within max(15%, 64 KiB).
                let actual = bytes.len() as u64;
                let diff = summary.estimated_bytes.abs_diff(actual);
                let tol = (actual * 15 / 100).max(64 * 1024);
                assert!(
                    diff <= tol,
                    "skin={skin} foliage={foliage} colliders={colliders}: est={} actual={actual} diff={diff} tol={tol}",
                    summary.estimated_bytes
                );

                // Skin checks.
                assert_eq!(!g.array("skins").is_empty(), skin);
                let wood_mesh = g
                    .array("meshes")
                    .iter()
                    .find(|m| m["name"] == "wood")
                    .unwrap();
                for p in wood_mesh["primitives"].as_array().unwrap() {
                    let attrs = p["attributes"].as_object().unwrap();
                    assert_eq!(attrs.contains_key("JOINTS_0"), skin);
                    assert_eq!(attrs.contains_key("WEIGHTS_0"), skin);
                }

                // Foliage checks.
                let has_ext = g
                    .json
                    .get("extensionsUsed")
                    .and_then(Value::as_array)
                    .is_some_and(|e| e.iter().any(|v| v == "EXT_mesh_gpu_instancing"));
                if foliage {
                    assert!(foliage_tris > 0);
                    assert!(has_ext);
                } else {
                    assert_eq!(foliage_tris, 0);
                    assert!(
                        !has_ext,
                        "no unused instancing extension when foliage is off"
                    );
                    assert_eq!(g.array("materials").len(), 1, "only bark material");
                }

                // Collider checks and rest-space reconstruction within 0.0001 m.
                if colliders {
                    assert_eq!(capsule_count, expected_fit.capsules.len());
                    assert_eq!(summary.max_fit_error, expected_fit.max_fit_error);
                    let parents = g.parents();
                    let mut seen = 0usize;
                    for (node_idx, node) in g.array("nodes").iter().enumerate() {
                        let Some(c) = node.pointer("/extras/telperion/collider") else {
                            continue;
                        };
                        let expected = &expected_fit.capsules[seen];
                        seen += 1;
                        let centre = node_world_translation(&g, &parents, node_idx);
                        let rot: [f64; 4] = node["rotation"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .map(|v| v.as_f64().unwrap())
                            .collect::<Vec<_>>()
                            .try_into()
                            .unwrap();
                        let h = c["height"].as_f64().unwrap();
                        let half = rotate_quat(rot, [0.0, 0.5 * h, 0.0]);
                        let a = [
                            centre[0] - half[0],
                            centre[1] - half[1],
                            centre[2] - half[2],
                        ];
                        let b = [
                            centre[0] + half[0],
                            centre[1] + half[1],
                            centre[2] + half[2],
                        ];
                        let da = ((a[0] - expected.a.x).powi(2)
                            + (a[1] - expected.a.y).powi(2)
                            + (a[2] - expected.a.z).powi(2))
                        .sqrt();
                        let db = ((b[0] - expected.b.x).powi(2)
                            + (b[1] - expected.b.y).powi(2)
                            + (b[2] - expected.b.z).powi(2))
                        .sqrt();
                        assert!(
                            da < 1e-4 && db < 1e-4,
                            "skin={skin} collider {seen}: da={da}, db={db}"
                        );
                    }
                    assert_eq!(seen, expected_fit.capsules.len());
                } else {
                    assert_eq!(capsule_count, 0);
                    assert_eq!(summary.max_fit_error, None);
                }
            }
        }
    }
}

#[test]
fn wood_and_foliage_detail_reduce_geometry_while_preserving_scaffold_and_colliders() {
    let family = reducible_oak();
    let full = Prepared::prepare(
        &family,
        ExportOptions {
            skin: true,
            foliage: true,
            colliders: true,
            wood_detail: WoodDetail::Full,
            foliage_detail: FoliageDetail::Full,
            scaffold: Fit::default(),
        },
    )
    .unwrap();
    let balanced = Prepared::prepare(
        &family,
        ExportOptions {
            skin: true,
            foliage: true,
            colliders: true,
            wood_detail: WoodDetail::Balanced,
            foliage_detail: FoliageDetail::Balanced,
            scaffold: Fit::default(),
        },
    )
    .unwrap();
    let light = Prepared::prepare(
        &family,
        ExportOptions {
            skin: true,
            foliage: true,
            colliders: true,
            wood_detail: WoodDetail::Light,
            foliage_detail: FoliageDetail::Light,
            scaffold: Fit::default(),
        },
    )
    .unwrap();

    assert!(
        balanced.summary().wood_triangles < full.summary().wood_triangles,
        "balanced wood {} < full {}",
        balanced.summary().wood_triangles,
        full.summary().wood_triangles
    );
    assert!(
        light.summary().wood_triangles < balanced.summary().wood_triangles,
        "light wood {} < balanced {}",
        light.summary().wood_triangles,
        balanced.summary().wood_triangles
    );
    assert!(
        balanced.summary().foliage_instances < full.summary().foliage_instances,
        "balanced foliage {} < full {}",
        balanced.summary().foliage_instances,
        full.summary().foliage_instances
    );
    assert!(
        light.summary().foliage_instances < balanced.summary().foliage_instances,
        "light foliage {} < balanced {}",
        light.summary().foliage_instances,
        balanced.summary().foliage_instances
    );

    // Every detail combination preserves exact scaffold capsules and joint count.
    assert_eq!(balanced.capsules(), full.capsules());
    assert_eq!(light.capsules(), full.capsules());
    assert_eq!(balanced.summary().joint_count, full.summary().joint_count);
    assert_eq!(light.summary().joint_count, full.summary().joint_count);

    // Light GLB still serializes cleanly and matches its summary.
    let light_glb = light.to_glb().unwrap();
    let (wood_tris, foliage_tris, capsules, joints) = decoded_counts(&parse(&light_glb));
    assert_eq!(wood_tris, light.summary().wood_triangles);
    assert_eq!(foliage_tris, light.summary().foliage_triangles);
    assert_eq!(capsules, light.summary().capsule_count);
    assert_eq!(joints, light.summary().joint_count);
}

#[test]
fn checked_length_overflow_and_failed_allocation_are_refused_by_name() {
    let over_bin = check_glb_lengths(1024, u64::from(u32::MAX) + 1).unwrap_err();
    assert_eq!(
        over_bin,
        Error::ResourceLimit("glb past the format's 4 GiB")
    );

    let over_total = check_glb_lengths(1024, u64::from(u32::MAX) - 512).unwrap_err();
    assert_eq!(
        over_total,
        Error::ResourceLimit("glb past the format's 4 GiB")
    );

    let ok = check_glb_lengths(13, 17).unwrap();
    assert_eq!(ok, 12 + 8 + 16 + 8 + 20);

    let oom = try_reserve_bytes(u64::MAX / 2, "glb").unwrap_err();
    assert_eq!(
        oom,
        Error::Memory {
            store: "glb",
            needed: u64::MAX / 2,
        }
    );

    // Fallible JSON staging refuses with store name and required bytes when budget is exceeded.
    let payload = serde_json::json!({
        "nodes": (0..64).map(|i| serde_json::json!({ "name": format!("collider.{i}") })).collect::<Vec<_>>()
    });
    let json_oom = write_json_fallible(&payload, 0, Some(128)).unwrap_err();
    assert!(
        matches!(json_oom, Error::Memory { store: "glb json", needed } if needed > 128),
        "expected named glb json memory refusal, got {json_oom:?}"
    );
    let json_ok = write_json_fallible(&payload, 64, None).unwrap();
    assert_eq!(json_ok.len() % 4, 0);

    // Peak memory accounting includes concurrent BIN + JSON + GLB + browser transfer copy.
    let prepared = Prepared::prepare(&compact_oak(), ExportOptions::default()).unwrap();
    let s = prepared.summary();
    assert!(
        s.estimated_peak_bytes > s.estimated_bytes * 2,
        "peak {} must exceed 2x GLB {}",
        s.estimated_peak_bytes,
        s.estimated_bytes
    );
}
