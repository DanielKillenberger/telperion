//! Every shipped preset at its shipped age, exported and read back: the
//! container, every accessor against its view, every index and joint in
//! range, the wood's winding, the node tree, the skin and the capsules.
mod glb;
use glb::{parse, Glb};
use serde_json::{json, Value};
use telperion_core::{
    foliage::withered,
    mesh,
    presets::{Family, Preset, CATALOGUE},
    Error,
};
use telperion_export::{export, write, Fit, Options, Scene};
use telperion_materials::outline::leaf_mask;

fn index(v: &Value) -> usize {
    v.as_u64().expect("an index") as usize
}

/// Counts of what a file holds, for the per-preset assertions.
#[derive(Default)]
struct Seen {
    wood_triangles: usize,
    /// Twice the wood's area, and the part of it wound against its normals.
    area: f64,
    inward: f64,
    instances: usize,
    joints: usize,
    capsules: Vec<Value>,
}

fn primitives(g: &Glb, seen: &mut Seen) {
    let joints = g
        .array("skins")
        .first()
        .map_or(0, |s| s["joints"].as_array().unwrap().len());
    for mesh in g.array("meshes") {
        for p in mesh["primitives"].as_array().unwrap() {
            let attributes = p["attributes"].as_object().unwrap();
            let position = index(&attributes["POSITION"]);
            let n = g.count(position);
            for (name, a) in attributes {
                assert_eq!(g.count(index(a)), n, "{name} counts its vertices");
            }
            let xyz = g.floats(position);
            let (a, _) = g.bytes(position);
            // A reader holds the box in float32, as the positions are.
            let bound = |key: &str, k: usize| a[key][k % 3].as_f64().unwrap() as f32;
            for (k, v) in xyz.iter().enumerate() {
                let inside = *v >= bound("min", k) && *v <= bound("max", k);
                assert!(inside, "POSITION inside its box");
            }
            let indices = g.uints(index(&p["indices"]));
            assert_eq!(indices.len() % 3, 0);
            assert!(
                indices.iter().all(|&i| (i as usize) < n),
                "indices below the vertex count"
            );
            assert!(index(&p["material"]) < g.array("materials").len());
            if let Some(normal) = attributes.get("NORMAL") {
                let normals = g.floats(index(normal));
                for nm in normals.chunks_exact(3) {
                    let len = nm.iter().map(|v| v * v).sum::<f32>().sqrt();
                    assert!((len - 1.0).abs() < 1e-3, "unit normals");
                }
                winding(&xyz, &normals, &indices, seen);
            }
            if let Some(bound) = attributes.get("JOINTS_0") {
                assert!(g.uints(index(bound)).iter().all(|&j| (j as usize) < joints));
                let weights = g.uints(index(&attributes["WEIGHTS_0"]));
                assert!(weights
                    .chunks_exact(4)
                    .all(|w| w.iter().sum::<u32>() == 255));
            }
        }
    }
}

/// Sums the wood's area whose counter-clockwise face turns from the
/// normals its corners carry.
fn winding(xyz: &[f32], normals: &[f32], indices: &[u32], seen: &mut Seen) {
    let at = |v: &[f32], i: u32| {
        let i = i as usize * 3;
        [v[i] as f64, v[i + 1] as f64, v[i + 2] as f64]
    };
    for t in indices.chunks_exact(3) {
        let [a, b, c] = [at(xyz, t[0]), at(xyz, t[1]), at(xyz, t[2])];
        let (u, v) = (
            [0, 1, 2].map(|k| b[k] - a[k]),
            [0, 1, 2].map(|k| c[k] - a[k]),
        );
        let face = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let n = [0, 1, 2].map(|k| t.iter().map(|&i| at(normals, i)[k]).sum::<f64>());
        let dot: f64 = (0..3).map(|k| face[k] * n[k]).sum();
        let area = face.iter().map(|f| f * f).sum::<f64>().sqrt();
        seen.wood_triangles += 1;
        seen.area += area;
        seen.inward += if dot < 0.0 { area } else { 0.0 };
    }
}

fn nodes(g: &Glb, seen: &mut Seen) {
    let parents = g.parents();
    for node in g.array("nodes") {
        if let Some(m) = node.get("mesh") {
            assert!(index(m) < g.array("meshes").len());
        }
        let Some(inst) = node.pointer("/extensions/EXT_mesh_gpu_instancing/attributes") else {
            if let Some(c) = node.pointer("/extras/telperion/collider") {
                seen.capsules.push(c.clone());
            }
            continue;
        };
        let count = g.count(index(&inst["TRANSLATION"]));
        assert_eq!(g.count(index(&inst["ROTATION"])), count);
        assert_eq!(g.count(index(&inst["SCALE"])), count);
        let quats = g.floats(index(&inst["ROTATION"]));
        assert!(quats
            .chunks_exact(4)
            .all(|q| (q.iter().map(|v| v * v).sum::<f32>() - 1.0).abs() < 1e-4));
        assert!(g
            .floats(index(&inst["SCALE"]))
            .iter()
            .all(|s| *s > 0.0 && s.is_finite()));
        // A stalk is written in pieces (`tests/stalks.rs`).
        if !["flower.stalk", "flower.cup"]
            .iter()
            .any(|n| node["name"] == *n)
        {
            seen.instances += count;
        }
    }
    for skin in g.array("skins") {
        let joints: Vec<usize> = skin["joints"]
            .as_array()
            .unwrap()
            .iter()
            .map(index)
            .collect();
        assert!(joints.iter().all(|&j| j < parents.len()));
        let mut unique = joints.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), joints.len(), "each joint once");
        assert_eq!(g.count(index(&skin["inverseBindMatrices"])), joints.len());
        let skeleton = index(&skin["skeleton"]);
        let under = |mut at: usize| loop {
            match parents[at] {
                _ if at == skeleton => return true,
                Some(p) => at = p,
                None => return false,
            }
        };
        assert!(
            joints.iter().all(|&j| under(j)),
            "the skeleton holds every joint"
        );
        seen.joints = joints.len();
    }
}

fn read(bytes: &[u8]) -> Seen {
    let g = parse(bytes);
    let mut seen = Seen::default();
    primitives(&g, &mut seen);
    nodes(&g, &mut seen);
    seen
}

/// Every material has the colour and roughness of the rows the renderers draw.
fn materials(family: &Family, g: &Glb) {
    let m = family.applied().material;
    let [stalk, cup] = m.stalk_colours();
    let rows = [
        ("bark", [m.bark_red, m.bark_green, m.bark_blue]),
        (
            "leaf",
            [m.leaf_front_red, m.leaf_front_green, m.leaf_front_blue],
        ),
        (
            "leaf.dead",
            [m.leaf_dead_red, m.leaf_dead_green, m.leaf_dead_blue],
        ),
        (
            "bloom",
            [m.bloom_front_red, m.bloom_front_green, m.bloom_front_blue],
        ),
        ("stalk", stalk),
        ("cup", cup),
    ];
    let written = g.array("materials");
    assert!(written.len() == 4 || written.len() == 6);
    for (material, (name, rgb)) in written.iter().zip(rows) {
        assert_eq!(material["name"], name);
        let pbr = &material["pbrMetallicRoughness"];
        let colour = json!([rgb[0], rgb[1], rgb[2], 1.0]);
        assert_eq!(pbr["baseColorFactor"], colour, "{name}");
        let rough = (name == "bark").then_some(m.bark_roughness);
        assert_eq!(pbr["roughnessFactor"].as_f64(), rough, "{name}");
    }
}

fn preset(p: Preset) {
    let family = p.parameters();
    let bytes = export(&family, Options::default()).unwrap();
    let seen = read(&bytes);
    materials(&family, &parse(&bytes));
    let built = mesh::build(&family).unwrap();
    let wood = built.wood.as_ref().unwrap();
    assert_eq!(
        seen.wood_triangles,
        wood.triangles(),
        "{p:?}: every wood triangle"
    );
    // Outward counter-clockwise, as glTF reads it, but for small folds at
    // forks (0.3% of the oak's area) that the double-sided bark still draws.
    let inward = seen.inward / seen.area;
    assert!(
        inward < 0.01,
        "{p:?}: {inward:.4} of the wood's area faces inward"
    );
    // Florets only: a flagged organ instance is a rachis, a stalk alone.
    let florets = |o: &mesh::Foliage| o.instances.leaves.iter().filter(|&&l| !withered(l)).count();
    let organs = built.organ.as_ref().map_or(0, florets);
    assert_eq!(
        seen.instances,
        built.foliage.instances.len() + organs,
        "{p:?}: every leaf and flower"
    );
    assert!(seen.joints > 0, "{p:?}: a skin");
    let caps = &seen.capsules;
    assert!(
        caps.iter().any(|c| c["run"] == 0),
        "{p:?}: the trunk carries capsules"
    );
    assert!(
        caps.iter().any(|c| c["order"].as_u64() >= Some(1)),
        "{p:?}: a scaffold carries capsules"
    );
    for c in caps {
        assert!(c["radius"].as_f64().unwrap() > 0.0 && c["shape"] == "capsule");
        assert!(c["parent"].is_null() || index(&c["parent"]) < caps.len());
    }
}

#[test]
fn ordinary() {
    preset(Preset::Ordinary);
}
#[test]
fn oregon_white_oak() {
    preset(Preset::OregonWhiteOak);
}
#[test]
fn norway_spruce() {
    preset(Preset::NorwaySpruce);
}
#[test]
fn scots_pine() {
    preset(Preset::ScotsPine);
}
#[test]
fn japanese_maple() {
    preset(Preset::JapaneseMaple);
}
#[test]
fn european_beech() {
    preset(Preset::EuropeanBeech);
}
#[test]
fn weeping_willow() {
    preset(Preset::WeepingWillow);
}
#[test]
fn silver_birch() {
    preset(Preset::SilverBirch);
}
#[test]
fn date_palm() {
    preset(Preset::DatePalm);
}
#[test]
fn yoshino_cherry() {
    preset(Preset::YoshinoCherry);
}
#[test]
fn telperion() {
    preset(Preset::Telperion);
}
#[test]
fn laurelin() {
    preset(Preset::Laurelin);
}

fn young_oak() -> Family {
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 15.0;
    family
}

/// The renderer scales the bark's lengths past what a family may state.
#[test]
fn a_large_legendary_tree_with_a_wide_young_shoot_is_exported() {
    let mut family = young_oak();
    (family.supernatural.enabled, family.supernatural.scale) = (true, 2.0);
    family.material.shoot_radius = 2.0;
    export(&family, Options::default()).unwrap();
}

/// A forked cluster places a stalk whose own flower is shut, at the size of
/// the flowers it bears. Its stalk is exported, and no flower with it.
#[test]
fn a_shut_flower_is_not_exported() {
    let mut family = Preset::YoshinoCherry.parameters();
    family.age = 6.0;
    (family.bloom.florets, family.bloom.stalk_branching) = (20.0, 0.9);
    (family.bloom.lasts, family.bloom.opens) = (0.1, 0.45);
    (family.bloom.stagger, family.bloom.display_phase) = (1.0, 0.47);
    let organs = mesh::drawn(&family).unwrap().organ.unwrap().instances;
    let placed = (0..organs.len()).filter(|&i| !withered(organs.leaves[i]));
    let (shut, open): (Vec<_>, Vec<_>) = placed.partition(|&i| organs.development[i][0] == 0);
    assert!(shut.len() > 20 && open.len() > 20);
    let options = Options {
        skin: false,
        ..Options::default()
    };
    let g = parse(&export(&family, options).unwrap());
    let flowers = g
        .array("nodes")
        .iter()
        .filter(|n| n["name"] == "flower.bloom");
    let instanced = &flowers.map(|n| &n["extensions"]["EXT_mesh_gpu_instancing"]["attributes"]);
    let scales: Vec<f32> = instanced
        .clone()
        .flat_map(|a| g.floats(index(&a["SCALE"])))
        .collect();
    assert_eq!(scales.len(), 3 * open.len());
    assert!(scales.iter().all(|s| *s > 0.0));
}

#[test]
fn an_export_without_a_skin_hangs_its_capsules_under_one_node_and_repeats() {
    let family = young_oak();
    let options = Options {
        skin: false,
        ..Options::default()
    };
    let bytes = export(&family, options).unwrap();
    assert_eq!(
        bytes,
        export(&family, options).unwrap(),
        "an export repeats"
    );
    let g = parse(&bytes);
    assert!(g.array("skins").is_empty());
    let seen = read(&bytes);
    assert!(!seen.capsules.is_empty());
    let group = g
        .array("nodes")
        .iter()
        .position(|n| n["name"] == "colliders")
        .unwrap();
    let held = g.array("nodes")[group]["children"]
        .as_array()
        .unwrap()
        .len();
    assert_eq!(held, seen.capsules.len());
    let bare = Options {
        colliders: false,
        ..options
    };
    assert!(read(&export(&family, bare).unwrap()).capsules.is_empty());
}

#[test]
fn a_cut_leaf_carries_its_outline_and_a_whole_one_carries_none() {
    for (_, p, ..) in CATALOGUE {
        let mut family = Preset::from_id(p).unwrap().parameters();
        family.age = family.age.min(6.0);
        let g = parse(&export(&family, Options::default()).unwrap());
        let element = mesh::build(&family).unwrap().foliage.element;
        let outline = &element.anatomy.as_ref().unwrap().outline;
        let mask = leaf_mask(outline, element.section_roundness as f32);
        assert_eq!(
            g.array("images").len(),
            usize::from(mask.is_some()),
            "{p:?}"
        );
        for m in g.array("meshes") {
            let part = &m["primitives"][0];
            let name = m["name"].as_str().unwrap_or("");
            let cut = mask.is_some() && name.starts_with("leaf");
            let material = &g.array("materials")[index(&part["material"])];
            assert_eq!(material["alphaMode"] == "MASK", cut, "{p:?} {name}");
            let texture = &material["pbrMetallicRoughness"]["baseColorTexture"];
            assert_eq!(texture["index"] == 0, cut, "{p:?} {name}");
            let uv = &part["attributes"]["TEXCOORD_0"];
            assert_eq!(uv.is_u64(), cut, "{p:?} {name}");
            if cut {
                let read = g.floats(index(uv));
                assert_eq!(read.len(), element.coords.len());
                assert!(read.iter().all(|v| (0.0..=1.0).contains(v)));
                assert!((read[7] - (0.5 + 0.5 * element.coords[7])).abs() < 1e-6);
            }
        }
        let Some(mask) = mask else { continue };
        let view = &g.array("bufferViews")[index(&g.array("images")[0]["bufferView"])];
        let at = index(&view["byteOffset"]);
        let png = &g.bin[at..at + index(&view["byteLength"])];
        let mut reader = png::Decoder::new(std::io::Cursor::new(png))
            .read_info()
            .unwrap();
        let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut rgba).unwrap();
        assert!(rgba
            .chunks_exact(4)
            .zip(&mask)
            .all(|(t, a)| t == [255, 255, 255, *a]));
    }
}

#[test]
fn what_the_writer_cannot_draw_is_refused_by_name() {
    let family = young_oak();
    let drawn = mesh::drawn(&family).unwrap();
    let scene = Scene {
        mesh: &drawn,
        material: &family.material,
        bloom: &family.bloom,
        rig: None,
        colliders: &[],
        scaffold: Fit::default(),
    };
    assert_eq!(
        write(&scene).unwrap_err(),
        Error::InvalidInput("glb export needs the CPU wood surface (mesh::build)")
    );
    let mut short = mesh::build(&family).unwrap();
    short.foliage.element.coords.truncate(6);
    assert_eq!(
        write(&Scene {
            mesh: &short,
            ..scene
        })
        .unwrap_err(),
        Error::InvalidInput("leaf coordinates are not one pair a vertex")
    );
    let bad = Options {
        scaffold: Fit {
            segment_error: -1.0,
            ..Fit::default()
        },
        ..Options::default()
    };
    assert!(matches!(
        export(&family, bad).unwrap_err(),
        Error::InvalidValue {
            field: "fit.segment_error",
            ..
        }
    ));
}

#[test]
fn the_cli_writes_a_preset_and_refuses_what_it_cannot() {
    let cli = env!("CARGO_BIN_EXE_telperion-export");
    let dir = std::env::temp_dir().join(format!("telperion-export-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = dir.join("palm.glb");
    let ran = std::process::Command::new(cli)
        .args(["date-palm"])
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    let seen = read(&std::fs::read(&out).unwrap());
    assert!(seen.joints > 0 && !seen.capsules.is_empty());
    let unknown = std::process::Command::new(cli)
        .args(["no-such-tree"])
        .arg(&out)
        .output()
        .unwrap();
    assert!(!unknown.status.success());
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("preset identity"));
    let blocked = dir.join("missing").join("palm.glb");
    let unwritable = std::process::Command::new(cli)
        .args(["date-palm"])
        .arg(&blocked)
        .output()
        .unwrap();
    assert!(!unwritable.status.success());
    std::fs::remove_dir_all(&dir).unwrap();
}
