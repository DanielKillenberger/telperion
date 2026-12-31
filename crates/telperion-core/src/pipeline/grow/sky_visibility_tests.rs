//! Deterministic unit tests for volumetric `sky_visibility` (R1) and
//! optical-area-conserving sun-vs-shade leaf allometry (R2).

use super::engine::GrowthSession as EngineSession;
use super::light::{LightField, LightScratch};
use super::pass2::collect_sagged_light_deposits;
use super::solid::{Occluder, Solid};
use super::traits::ModelConstants;
use crate::math::Vec3;
use crate::mesh::{GrowthSession, TreeMesh};
use crate::pipeline::{self, Detail, Request};
use crate::presets::Preset;
use crate::surface::CurvePoint;

fn mean_scale(m: &[f32; 16]) -> f64 {
    let sx = (f64::from(m[0]).powi(2) + f64::from(m[1]).powi(2) + f64::from(m[2]).powi(2)).sqrt();
    let sy = (f64::from(m[4]).powi(2) + f64::from(m[5]).powi(2) + f64::from(m[6]).powi(2)).sqrt();
    let sz = (f64::from(m[8]).powi(2) + f64::from(m[9]).powi(2) + f64::from(m[10]).powi(2)).sqrt();
    (sx + sy + sz) / 3.0
}

fn build_preset(preset: Preset, wood: bool) -> pipeline::Built {
    let family = preset.parameters();
    let req = Request {
        wood,
        curve: true,
        leaves: true,
        ..Request::default()
    };
    pipeline::build(&family, req).expect("preset build")
}

#[test]
fn interior_crown_leaves_have_lower_sky_visibility_than_outer_upper_shell() {
    for preset in [
        Preset::OregonWhiteOak,
        Preset::JapaneseMaple,
        Preset::NorwaySpruce,
        Preset::WeepingWillow,
    ] {
        let built = build_preset(preset, false);
        let leaves = built.outputs.leaves.as_ref().expect("leaves");
        let inst = &leaves.instances;
        assert_eq!(
            inst.sky_visibility.len(),
            inst.leaves.len(),
            "{preset:?}: sky_visibility must match leaves length"
        );
        assert!(!inst.is_empty());

        let mut c = Vec3::ZERO;
        let mut y_min = f64::INFINITY;
        let mut y_max = f64::NEG_INFINITY;
        for i in 0..inst.len() {
            let p = inst.position(i);
            c += p;
            y_min = y_min.min(p.y);
            y_max = y_max.max(p.y);
        }
        c = c / (inst.len() as f64);
        let max_r = (0..inst.len())
            .map(|i| {
                let p = inst.position(i);
                (p.x - c.x).hypot(p.z - c.z)
            })
            .fold(0.0_f64, f64::max)
            .max(1e-3);
        let h_span = (y_max - y_min).max(1e-3);

        let (mut in_sum, mut in_n) = (0.0_f64, 0usize);
        let (mut out_sum, mut out_n) = (0.0_f64, 0usize);
        for i in 0..inst.len() {
            let p = inst.position(i);
            let sv = f64::from(inst.sky_visibility_at(i));
            let r_frac = (p.x - c.x).hypot(p.z - c.z) / max_r;
            let h_frac = (p.y - y_min) / h_span;
            if r_frac < 0.45 && h_frac < 0.55 {
                in_sum += sv;
                in_n += 1;
            } else if h_frac > 0.78 || (r_frac > 0.75 && h_frac > 0.45) {
                out_sum += sv;
                out_n += 1;
            }
        }
        assert!(
            in_n > 50 && out_n > 50,
            "{preset:?}: in={in_n}, out={out_n}"
        );
        let mean_in = in_sum / (in_n as f64);
        let mean_out = out_sum / (out_n as f64);
        assert!(
            mean_in + 0.12 < mean_out,
            "{preset:?}: interior mean sky_vis ({mean_in:.3}) must be strictly lower than outer shell ({mean_out:.3})"
        );
    }
}

#[test]
fn sheltered_interior_boughs_have_lower_sky_visibility_than_exposed_upper_tips() {
    for preset in [Preset::OregonWhiteOak, Preset::NorwaySpruce] {
        let built = build_preset(preset, true);
        let curve = built.outputs.curve.as_ref().expect("curve");
        let wood = built.outputs.wood.as_ref().expect("wood");
        assert!(!curve.points.is_empty());

        let y_max = curve
            .points
            .iter()
            .map(|p| p.centre.y)
            .fold(0.0_f64, f64::max)
            .max(1e-3);
        let max_r = curve
            .points
            .iter()
            .map(|p| p.centre.x.hypot(p.centre.z))
            .fold(0.0_f64, f64::max)
            .max(1e-3);

        // Verify CurvePoint sky_visibility (both raw and PackedPoint round-trip).
        let (mut in_sum, mut in_n) = (0.0_f64, 0usize);
        let (mut tip_sum, mut tip_n) = (0.0_f64, 0usize);
        for pt in &curve.points {
            let unpacked = CurvePoint::unpack(&pt.pack());
            let sv = f64::from(unpacked.sky_visibility);
            let h_frac = pt.centre.y / y_max;
            let r_frac = pt.centre.x.hypot(pt.centre.z) / max_r;
            if h_frac > 0.15 && h_frac < 0.50 && r_frac < 0.45 {
                in_sum += sv;
                in_n += 1;
            } else if h_frac > 0.80 || (r_frac > 0.78 && h_frac > 0.50) {
                tip_sum += sv;
                tip_n += 1;
            }
        }
        assert!(
            in_n > 20 && tip_n > 20,
            "{preset:?}: in={in_n}, tip={tip_n}"
        );
        let mean_in = in_sum / (in_n as f64);
        let mean_tip = tip_sum / (tip_n as f64);
        assert!(
            mean_in + 0.06 < mean_tip && mean_tip > mean_in * 1.5,
            "{preset:?} Curve: sheltered boughs ({mean_in:.3}) must be strictly darker than exposed tips ({mean_tip:.3})"
        );

        // Verify SurfaceMesh vertex sky_visibility matches.
        let flat = wood.flattened();
        assert_eq!(flat.sky_visibility.len(), flat.positions.len() / 3);
        let (mut m_in_sum, mut m_in_n) = (0.0_f64, 0usize);
        let (mut m_tip_sum, mut m_tip_n) = (0.0_f64, 0usize);
        for (idx, pos) in flat.positions.chunks_exact(3).enumerate() {
            let sv = f64::from(flat.sky_visibility[idx]) / 255.0;
            let h_frac = f64::from(pos[1]) / y_max;
            let r_frac = f64::from(pos[0]).hypot(f64::from(pos[2])) / max_r;
            if h_frac > 0.15 && h_frac < 0.50 && r_frac < 0.45 {
                m_in_sum += sv;
                m_in_n += 1;
            } else if h_frac > 0.80 || (r_frac > 0.78 && h_frac > 0.50) {
                m_tip_sum += sv;
                m_tip_n += 1;
            }
        }
        assert!(m_in_n > 20 && m_tip_n > 20);
        let mean_m_in = m_in_sum / (m_in_n as f64);
        let mean_m_tip = m_tip_sum / (m_tip_n as f64);
        assert!(
            mean_m_in + 0.06 < mean_m_tip && mean_m_tip > mean_m_in * 1.5,
            "{preset:?} SurfaceMesh: sheltered boughs ({mean_m_in:.3}) must be strictly darker than exposed tips ({mean_m_tip:.3})"
        );
    }
}

#[test]
fn overhead_occluder_measurably_reduces_sky_visibility_beneath_it() {
    let family = Preset::OregonWhiteOak.parameters();
    let age = family.age;

    // Grow an open-sky oak and an identical oak under an overhead slab covering x > 0.
    let mut open = GrowthSession::begin(family.clone()).expect("open session");
    open.grow_to(age).expect("open step");
    let open_mesh = open.drawn(age).expect("open drawn");

    // Place an opaque overhead ledge at y = [12, 14] covering x in [-1, 16], z in [-10, 10].
    let roof = Occluder {
        solid: Solid::cuboid(
            [0.0, 0.0, 0.0],
            0.0,
            [6.0, 13.0, 0.0],
            [7.0, 1.0, 10.0],
            0.0,
        ),
        attenuation: f64::INFINITY,
    };
    let mut shaded = GrowthSession::begin(family).expect("shaded session");
    shaded.set_occluders(vec![roof]);
    shaded.grow_to(age).expect("shaded step");
    let shaded_mesh = shaded.drawn(age).expect("shaded drawn");

    let mean_sv = |mesh: &TreeMesh, filter: fn(Vec3) -> bool| -> (f64, usize) {
        let inst = &mesh.foliage.instances;
        let mut sum = 0.0;
        let mut n = 0usize;
        for i in 0..inst.len() {
            let p = inst.position(i);
            if filter(p) {
                sum += f64::from(inst.sky_visibility_at(i));
                n += 1;
            }
        }
        (sum / (n.max(1) as f64), n)
    };

    let (open_all, _) = mean_sv(&open_mesh, |_| true);
    let (shaded_all, _) = mean_sv(&shaded_mesh, |_| true);
    let (under_roof, n_under) = mean_sv(&shaded_mesh, |p| p.x > 0.5 && p.y < 12.0);
    let (clear_side, n_clear) = mean_sv(&shaded_mesh, |p| p.x < -1.5);

    assert!(
        shaded_all + 0.05 < open_all,
        "overhead occluder must reduce crown mean sky_visibility: shaded={shaded_all:.3}, open={open_all:.3}"
    );
    if n_under > 20 && n_clear > 20 {
        assert!(
            under_roof + 0.02 < clear_side,
            "leaves under roof ({under_roof:.3}, n={n_under}) must be darker than clear side ({clear_side:.3}, n={n_clear})"
        );
    }

    // Wood nodes under the roof must also darken measurably compared to the open control.
    let wood_mean = |mesh: &TreeMesh| -> f64 {
        let pts = &mesh.curve.points;
        pts.iter().map(|p| f64::from(p.sky_visibility)).sum::<f64>() / (pts.len() as f64)
    };
    let open_wood = wood_mean(&open_mesh);
    let shaded_wood = wood_mean(&shaded_mesh);
    assert!(
        shaded_wood + 0.04 < open_wood,
        "overhead occluder must reduce wood sky_visibility: shaded={shaded_wood:.3}, open={open_wood:.3}"
    );

    // Direct conversion check: placing a full overhead occluder above the grown open crown
    // reduces sky_visibility substantially without changing any geometry.
    let full_roof = Occluder {
        solid: Solid::cuboid(
            [0.0, 0.0, 0.0],
            0.0,
            [0.0, 14.0, 0.0],
            [12.0, 1.0, 12.0],
            0.0,
        ),
        attenuation: f64::INFINITY,
    };
    open.set_occluders(vec![full_roof]);
    open.grow_to(age).expect("validate overhead occluder");
    let covered_mesh = open.drawn(age).expect("covered drawn");
    let (covered_all, _) = mean_sv(&covered_mesh, |_| true);
    let covered_wood = wood_mean(&covered_mesh);
    assert!(
        covered_all < open_all * 0.5,
        "full overhead occluder must cut leaf sky_visibility by >50%: covered={covered_all:.3}, open={open_all:.3}"
    );
    assert!(
        covered_wood < open_wood * 0.5,
        "full overhead occluder must cut wood sky_visibility by >50%: covered={covered_wood:.3}, open={open_wood:.3}"
    );
}

#[test]
fn sun_vs_shade_leaf_allometry_scales_monotonically_and_conserves_optical_area() {
    for preset in [
        Preset::OregonWhiteOak,
        Preset::JapaneseMaple,
        Preset::NorwaySpruce,
    ] {
        let family = preset.parameters();
        let req = Request {
            leaves: true,
            ..Request::default()
        };
        let built = pipeline::build(&family, req).expect("build");
        let inst = &built.outputs.leaves.as_ref().expect("leaves").instances;

        // The same crown with its light cleared: every leaf the same size but
        // for its own stray, and so another number of them.
        let mut baseline_tree = built.skeleton.tree.clone();
        baseline_tree.sky_light = None;
        baseline_tree.sky_visibility.clear();
        let crown = baseline_tree.carried.as_mut().expect("limbs with leaf");
        // Half lit is the light that leaves a leaf its species' size.
        crown.bearers.iter_mut().for_each(|b| b.light = 0.5);
        let base_out = pipeline::from_tree(&family, &mut baseline_tree, req, 0.0).expect("base");
        let base_inst = &base_out.leaves.as_ref().expect("base leaves").instances;

        // Mean scale of the outer exposed and the sheltered interior leaves.
        let (mut sun_sc, mut sun_n) = (0.0_f64, 0usize);
        let (mut shade_sc, mut shade_n) = (0.0_f64, 0usize);
        let mut area_mod = 0.0_f64;
        for i in 0..inst.len() {
            let s = mean_scale(&inst.matrix(i));
            area_mod += s * s;
            let sv = f64::from(inst.sky_visibility_at(i));
            if sv >= 0.65 {
                sun_sc += s;
                sun_n += 1;
            } else if sv <= 0.35 {
                shade_sc += s;
                shade_n += 1;
            }
        }
        assert!(
            sun_n > 50 && shade_n > 50,
            "{preset:?}: sun={sun_n}, shade={shade_n}"
        );
        let sun_to_shade = (sun_sc / sun_n as f64) / (shade_sc / shade_n as f64);
        assert!(
            sun_to_shade < 1.,
            "{preset:?}: sun leaves are {sun_to_shade:.4} of shade leaves"
        );
        // A short twig holds a small spray, and in the shade more twigs are
        // short: what light does is what it adds to the same crown without.
        let tree = &built.skeleton.tree;
        let unlit = |sun: bool| {
            let sizes = (0..base_inst.len()).filter_map(|i| {
                let m = base_inst.matrix(i);
                let at = Vec3::new(m[12].into(), m[13].into(), m[14].into());
                let sky = tree.sample_sky_visibility(at);
                (if sun { sky >= 0.65 } else { sky <= 0.35 }).then(|| mean_scale(&m))
            });
            let (sum, count) = sizes.fold((0., 0.), |(sum, n), size| (sum + size, n + 1.));
            sum / count
        };
        let light = sun_to_shade / (unlit(true) / unlit(false));
        println!("{preset:?}: {sun_to_shade:.4} in all, {light:.4} by light");
        assert!(
            light < 0.96,
            "{preset:?}: light makes sun leaves {light:.4} of shade leaves"
        );

        // And their optical leaf area stays what it was.
        let area_base: f64 = (0..base_inst.len())
            .map(|i| {
                let s = mean_scale(&base_inst.matrix(i));
                s * s
            })
            .sum();
        let rel_delta = (area_mod - area_base).abs() / area_base.max(1e-9);
        assert!(
            rel_delta < 0.02,
            "{preset:?}: optical leaf area drift {:.3}% exceeds 2% budget (mod={area_mod:.2}, base={area_base:.2})",
            rel_delta * 100.0
        );
    }

    // Verify prefix thinning preserves per-leaf scales (crown-wide norm is prefix-invariant).
    let oak = Preset::OregonWhiteOak.parameters();
    let full = pipeline::build(
        &oak,
        Request {
            leaves: true,
            ..Request::default()
        },
    )
    .expect("full oak");
    let thin = pipeline::build(
        &oak,
        Request {
            leaves: true,
            detail: Detail {
                foliage_prefix: 0.25,
                ..Detail::default()
            },
            ..Request::default()
        },
    )
    .expect("thin oak");
    let full_mean: f64 = (0..full.outputs.leaves.as_ref().unwrap().instances.len())
        .map(|i| mean_scale(&full.outputs.leaves.as_ref().unwrap().instances.matrix(i)))
        .sum::<f64>()
        / (full.outputs.leaves.as_ref().unwrap().instances.len() as f64);
    let thin_inst = &thin.outputs.leaves.as_ref().unwrap().instances;
    assert_eq!(thin_inst.sky_visibility.len(), thin_inst.len());
    let thin_mean: f64 = (0..thin_inst.len())
        .map(|i| mean_scale(&thin_inst.matrix(i)))
        .sum::<f64>()
        / (thin_inst.len() as f64);
    assert!(
        (thin_mean - full_mean).abs() / full_mean < 0.015,
        "prefix-thinned mean leaf scale ({thin_mean:.4}) drifted from full ({full_mean:.4})"
    );
}

#[test]
fn rosette_and_flowering_presets_export_coherent_sky_visibility() {
    for preset in [Preset::DatePalm, Preset::YoshinoCherry] {
        let built = build_preset(preset, false);
        let leaves = built.outputs.leaves.as_ref().expect("leaves");
        assert_eq!(
            leaves.instances.sky_visibility.len(),
            leaves.instances.leaves.len(),
            "{preset:?}: leaves sky_visibility mismatch"
        );
        if let Some(organ) = &built.outputs.organ {
            assert_eq!(
                organ.instances.sky_visibility.len(),
                organ.instances.leaves.len(),
                "{preset:?}: organ sky_visibility mismatch"
            );
        }
    }
}

#[test]
fn curve_point_pack_round_trips_sky_visibility_and_frame() {
    for &sv in &[0.0_f32, 0.12, 0.25, 0.5, 0.75, 0.91, 1.0] {
        let normal = Vec3::new(0.36, 0.48, -0.80).normalized();
        let tangent = Vec3::new(-0.80, 0.60, 0.0).normalized();
        let binormal = tangent.cross(normal).normalized();
        let normal = binormal.cross(tangent).normalized();
        let pt = CurvePoint {
            centre: Vec3::new(1.25, 4.5, -2.75),
            radius: 0.18,
            along: 6.2,
            normal,
            binormal,
            sky_visibility: sv,
        };
        let unpacked = CurvePoint::unpack(&pt.pack());
        assert!(
            unpacked.normal.distance(pt.normal) < 1e-6,
            "normal error {}",
            unpacked.normal.distance(pt.normal)
        );
        assert!(
            unpacked.binormal.distance(pt.binormal) < 1e-6,
            "binormal error {}",
            unpacked.binormal.distance(pt.binormal)
        );
        assert!(
            (unpacked.radius - pt.radius).abs() < 1e-6,
            "radius mismatch: expected {}, got {}",
            pt.radius,
            unpacked.radius
        );
        assert!(
            (unpacked.sky_visibility - sv).abs() <= 0.5 / 31.0 + 1e-6,
            "sky_visibility mismatch: expected {sv}, got {}",
            unpacked.sky_visibility
        );
    }
}

#[test]
fn benchmark_9_ray_vs_13_ray_sky_visibility() {
    let mc = ModelConstants::default();
    for preset in [
        Preset::OregonWhiteOak,
        Preset::JapaneseMaple,
        Preset::NorwaySpruce,
    ] {
        let family = preset.parameters();
        let traits = family.traits.to_traits();
        let age = family.age.round().max(1.0) as u32;
        let mut session = EngineSession::begin(traits, mc, u64::from(family.skeleton.seed));
        session.try_grow_to(age).expect("step");
        let arena = session.arena();
        let light = session.last_light();
        let pose = session.try_sag().expect("sag");
        let mut deposits = Vec::new();
        collect_sagged_light_deposits(
            arena,
            &|i| Some((pose.bases[i], pose.tips[i])),
            &traits,
            &mc,
            1.0,
            &mut deposits,
        );

        let mut scratch = LightScratch::default();
        let t0 = std::time::Instant::now();
        let f9 = LightField::try_build_sky_visibility(
            &deposits,
            traits.extinction_k,
            &mut scratch,
            light.external(),
            light.occluders(),
            false,
        )
        .expect("9-ray");
        let ms9 = t0.elapsed().as_secs_f64() * 1000.0;

        let t1 = std::time::Instant::now();
        let f13 = LightField::try_build_sky_visibility(
            &deposits,
            traits.extinction_k,
            &mut scratch,
            light.external(),
            light.occluders(),
            true,
        )
        .expect("13-ray");
        let ms13 = t1.elapsed().as_secs_f64() * 1000.0;

        let mut sq = 0.0_f64;
        let mut max_d = 0.0_f64;
        let mut n = 0usize;
        for &(p, _) in &deposits {
            let d = (f9.sample(p) - f13.sample(p)).abs();
            sq += d * d;
            max_d = max_d.max(d);
            n += 1;
        }
        let rms = (sq / (n.max(1) as f64)).sqrt();
        eprintln!(
            "RAY_BENCH {preset:?}: nodes={}, 9-ray={ms9:.2} ms, 13-ray={ms13:.2} ms, rms_diff={rms:.4}, max_diff={max_d:.4}",
            f13.node_count
        );
        assert!(f13.node_count >= f9.node_count);
    }
}

#[test]
fn instances_mixed_push_and_push_with_sky_preserve_lockstep() {
    use crate::foliage::{Instances, Reference};
    let identity = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let mut a = Instances::new(Reference::default());
    a.push(&identity);
    a.push_with_sky(&identity, 42);
    a.push(&identity);
    assert_eq!(a.leaves.len(), 3);
    assert_eq!(a.sky_visibility, vec![255, 42, 255]);
    a.validate()
        .expect("mixed push -> push_with_sky -> push validates");

    let mut b = Instances::new(Reference::default());
    b.push_with_sky(&identity, 17);
    b.push(&identity);
    assert_eq!(b.leaves.len(), 2);
    assert_eq!(b.sky_visibility, vec![17, 255]);
    b.validate().expect("push_with_sky -> push validates");
}

#[test]
fn invalid_external_canopy_refused_without_polluting_committed_drawn_tree() {
    use crate::{CrownSummary, ExternalCanopy};
    let mut family = Preset::Ordinary.parameters();
    family.age = 4.0;
    let mut session = GrowthSession::begin(family).expect("session");
    session.grow_to(2.0).expect("grow to 2");
    let before = session.drawn(2.0).expect("before");

    let invalid = ExternalCanopy::from_world(
        [0.0; 3],
        0.0,
        [2.0, 0.0, 0.0],
        0.0,
        CrownSummary {
            center: [0.0, 0.0, f64::NAN],
            radius: 1.0,
            half_height: 1.0,
            leaf_area: 10.0,
            extinction_k: 0.5,
        },
    );
    session.set_external_canopies(vec![invalid]);
    // Must be refused even when target age equals already committed age.
    assert!(session.grow_to(2.0).is_err());
    assert!(session.grow_to(3.0).is_err());
    // Refusal must leave committed state and drawn output intact.
    let after = session.drawn(2.0).expect("after refusal");
    assert_eq!(after.curve, before.curve);
    assert_eq!(after.foliage.instances, before.foliage.instances);
}
