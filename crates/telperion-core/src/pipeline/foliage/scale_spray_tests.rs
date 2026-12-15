//! Unit tests for the Flat-Scale / Awl Conifer Sprays capability (`scale-spray`):
//! `/element/scaleAppress` (wire 466) and `/canopy/sprayFlatten` (wire 467).

use crate::{
    blend,
    capability::{self, Support},
    envelope::Envelope,
    math::Vec3,
    pipeline::{
        self,
        foliage::{build_element, place, CanopyParams, Element, ElementParams, Reference},
        grow::spray::element_optical_area,
        Request,
    },
    presets::Preset,
    tree::{Node, NodeIdentity, NodeKind, Tree},
    Error, Family,
};

fn all_presets() -> [Preset; 12] {
    [
        Preset::Ordinary,
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
        Preset::ScotsPine,
        Preset::JapaneseMaple,
        Preset::EuropeanBeech,
        Preset::SilverBirch,
        Preset::WeepingWillow,
        Preset::DatePalm,
        Preset::YoshinoCherry,
        Preset::Telperion,
        Preset::Laurelin,
    ]
}

fn aabb(elem: &Element) -> (Vec3, Vec3) {
    let first = elem.positions[elem.indices[0] as usize];
    let (mut lo, mut hi) = (first, first);
    for &idx in &elem.indices {
        let p = elem.positions[idx as usize];
        lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
        hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
    }
    (lo, hi)
}

#[test]
fn capability_vocabulary_expresses_scale_spray() {
    assert_eq!(capability::support("scale-spray"), Support::Expressed);
    assert!(capability::EXPRESSED
        .iter()
        .any(|c| c.name == "scale-spray"));
}

#[test]
fn all_twelve_shipped_presets_keep_scale_spray_dormant_at_zero() {
    for preset in all_presets() {
        let f = preset.parameters();
        assert_eq!(f.element.scale_appress, 0.0, "{preset:?} scale_appress");
        assert_eq!(f.canopy.spray_flatten, 0.0, "{preset:?} spray_flatten");
        assert_eq!(f.validate(), Ok(()), "{preset:?} validates");
    }
    // Verify NorwaySpruce and ScotsPine element and full pipeline build are
    // deterministic and exact at default 0.0.
    for preset in [Preset::NorwaySpruce, Preset::ScotsPine] {
        let mut f = preset.parameters();
        f.age = 12.0;
        f.skeleton.seed = 42;
        let a = pipeline::build(&f, Request::drawn()).unwrap();
        let b = pipeline::build(&f, Request::drawn()).unwrap();
        assert_eq!(a.outputs.element, b.outputs.element, "{preset:?} element");
        assert_eq!(
            a.outputs.leaves.as_ref().unwrap().instances.leaves,
            b.outputs.leaves.as_ref().unwrap().instances.leaves,
            "{preset:?} leaves"
        );
    }
}

#[test]
fn bounds_refuse_out_of_range_values_by_name() {
    for bad in [-0.01, 1.01, f64::NAN, f64::INFINITY] {
        let mut p = ElementParams::default();
        p.scale_appress = bad;
        assert_eq!(
            build_element(p),
            Err(Error::InvalidInput("leaf scale appression")),
            "scale_appress={bad}"
        );
        let mut f = Family::default();
        f.canopy.spray_flatten = bad;
        assert_eq!(
            f.validate(),
            Err(Error::InvalidInput("spray flatten")),
            "spray_flatten={bad}"
        );
    }
}

#[test]
fn scale_appress_morphs_element_into_broad_based_keeled_scale_with_zero_gap() {
    // Check both flat blade (section_roundness = 0.0) and conifer shaft (1.0).
    for (roundness, cross_segments) in [(0.0, 2), (0.5, 4), (1.0, 4)] {
        let base_params = ElementParams {
            length: 0.014,
            width: 0.002,
            connector_length: 0.0015,
            widest_at: 0.45,
            base_fullness: 0.85,
            tip_sharpness: 1.2,
            cup: 0.12,
            curl: 0.15,
            section_roundness: roundness,
            axial_segments: 6,
            cross_segments,
            ..ElementParams::default()
        };
        let e0 = build_element(base_params).unwrap();
        let e_mid = build_element(ElementParams {
            scale_appress: 0.5,
            ..base_params
        })
        .unwrap();
        let e1 = build_element(ElementParams {
            scale_appress: 1.0,
            ..base_params
        })
        .unwrap();
        for e in [&e0, &e_mid, &e1] {
            assert_eq!(e.validate(), Ok(()));
        }

        // Base vertex slides smoothly from y = connector_length (0.0) -> 0.5x -> 0.0 (1.0).
        assert!(
            (e0.positions[0].y - base_params.connector_length).abs() < 1e-6,
            "round={roundness} base y at 0"
        );
        assert!(
            (e_mid.positions[0].y - 0.5 * base_params.connector_length).abs() < 1e-6,
            "round={roundness} base y at 0.5"
        );
        assert!(
            e1.positions[0].y.abs() < 1e-9,
            "round={roundness} scale_appress=1 must have zero bare petiole gap, got {}",
            e1.positions[0].y
        );

        // At scale_appress = 1.0, element is broad-based (first interior section
        // holds >= 75% of max width) and tapers smoothly to a pointed acute tip.
        let anatomy = e1.anatomy.as_ref().unwrap();
        let sec_width = |r: &std::ops::Range<usize>| -> f64 {
            let mut min_x = f64::INFINITY;
            let mut max_x = f64::NEG_INFINITY;
            for p in &e1.positions[r.clone()] {
                min_x = min_x.min(p.x);
                max_x = max_x.max(p.x);
            }
            max_x - min_x
        };
        let widths: Vec<f64> = anatomy.sections.iter().map(sec_width).collect();
        let max_w = widths.iter().copied().fold(0.0_f64, f64::max);
        let min_expected = if roundness == 0.5 {
            // `outline::section` rolls flat (-1..1) into closed loop (0..+1..-1..0),
            // halving lateral span at the midpoint r = 0.5.
            0.19 * base_params.length
        } else {
            0.38 * base_params.length
        };
        assert!(
            max_w >= min_expected,
            "round={roundness}: scale width {max_w} too narrow for length {} (expected >= {min_expected})",
            base_params.length
        );
        // First non-base section (t ~ 0.167) is broad and clasping.
        assert!(
            widths[1] >= 0.75 * max_w,
            "round={roundness}: base shoulder too narrow ({widths:?})"
        );
        // Width tapers monotonically from widest lower section to acute tip (0).
        for w in widths[1..].windows(2) {
            assert!(
                w[1] <= w[0] + 1e-6,
                "round={roundness}: scale must taper monotonically to tip ({widths:?})"
            );
        }
        assert!(widths.last().copied().unwrap() < 1e-9);

        // Dorsal keel check: for open blade, central midrib sits above margins;
        // for rounded shaft, dorsiventral keel is flattened (span_x > span_z)
        // with asymmetric outer (+Z) vs inner (-Z) profile.
        let r1 = &e1.positions[anatomy.sections[1].clone()];
        if roundness == 0.0 {
            let mid = r1[r1.len() / 2].z;
            let edge = r1[0].z;
            assert!(
                mid > edge + 1e-5,
                "flat scale must carry a raised dorsal keel: mid={mid}, edge={edge}"
            );
        } else if roundness == 1.0 {
            let (lo, hi) = aabb(&e1);
            let span_x = hi.x - lo.x;
            let span_z = hi.z - lo.z;
            assert!(
                span_x > span_z * 1.05,
                "keeled rounded scale must flatten dorsiventrally: span_x={span_x}, span_z={span_z}"
            );
        }
    }

    // Card mode ignores scale_appress cleanly without error.
    let card = build_element(ElementParams {
        card: true,
        scale_appress: 1.0,
        ..ElementParams::default()
    })
    .unwrap();
    assert_eq!(card.validate(), Ok(()));
}

#[test]
fn spray_flatten_collapses_station_axes_into_lateral_shoot_plane_and_conserves_area() {
    // Build a synthetic horizontal lateral shoot (+X) and an upright shoot (+Y).
    for (label, tip) in [
        ("horizontal_cedar_shoot", Vec3::new(1.0, 0.05, 0.0)),
        ("upright_cypress_shoot", Vec3::new(0.08, 1.0, 0.0)),
    ] {
        let mut tree = Tree::default();
        let mut root = Node::root();
        root.radius = 0.015;
        root.start_radius = 0.015;
        root.base_radius = 0.015;
        tree.nodes.push(root);
        let mut mid = Node::root();
        mid.identity = NodeIdentity::lineage(1);
        mid.position = tip * 0.5;
        mid.parent = Some(0);
        mid.radius = 0.010;
        mid.start_radius = 0.015;
        mid.base_radius = 0.015;
        mid.kind = NodeKind::Branch;
        tree.nodes.push(mid);
        let mut end_node = Node::root();
        end_node.identity = NodeIdentity::lineage(2);
        end_node.position = tip;
        end_node.parent = Some(1);
        end_node.radius = 0.005;
        end_node.start_radius = 0.010;
        end_node.base_radius = 0.015;
        end_node.kind = NodeKind::Twig;
        tree.nodes.push(end_node);
        let env = Envelope {
            height: 2.0,
            ..Envelope::default()
        };
        let base_canopy = CanopyParams {
            shoot_radius: 1.0,
            spacing: 0.02,
            clump: 4,
            divergence: 137.508,
            outward: 0.4,
            upward: 0.3,
            forward_lean: 0.2,
            scatter: 30.0,
            size: 1.0,
            size_variation: 0.2,
            ..CanopyParams::default()
        };
        let reference = Reference::spanning(Vec3::new(-2.0, -2.0, -2.0), Vec3::new(2.0, 2.0, 2.0));
        let inst0 = place(&tree, env, 7, base_canopy, None, reference).unwrap();
        let flat_canopy = CanopyParams {
            spray_flatten: 1.0,
            ..base_canopy
        };
        let inst1 = place(&tree, env, 7, flat_canopy, None, reference).unwrap();

        // Exact instance count & optical scale-squared area conservation!
        assert_eq!(inst0.len(), inst1.len(), "{label}: count conserved");
        assert!(inst1.len() >= 20, "{label}: enough stations");

        let shoot_dir = tip.normalized();
        let raw_lat = Vec3::Y.cross(shoot_dir);
        let shoot_lat = if raw_lat.length_squared() > 1e-12 {
            raw_lat.normalized()
        } else {
            shoot_dir.perpendicular()
        };
        let shoot_up = shoot_dir.cross(shoot_lat).normalized();

        let stats = |inst: &crate::pipeline::foliage::Instances| -> (f64, f64, f64, f64) {
            let mut sum_out_of_plane = 0.0;
            let mut sum_forward = 0.0;
            let mut sum_face_align = 0.0;
            let mut sum_area = 0.0;
            for i in 0..inst.len() {
                let m = inst.matrix(i);
                let ax = Vec3::new(m[4] as f64, m[5] as f64, m[6] as f64);
                let fc = Vec3::new(m[8] as f64, m[9] as f64, m[10] as f64);
                let sc = ax.length();
                let ax_u = ax / sc;
                let fc_u = fc.normalized();
                sum_out_of_plane += ax_u.dot(shoot_up).abs();
                sum_forward += ax_u.dot(shoot_dir);
                sum_face_align += fc_u.dot(shoot_up).abs();
                sum_area += sc * sc;
            }
            let n = inst.len() as f64;
            (
                sum_out_of_plane / n,
                sum_forward / n,
                sum_face_align / n,
                sum_area,
            )
        };
        let (oop0, fwd0, face0, area0) = stats(&inst0);
        let (oop1, fwd1, face1, area1) = stats(&inst1);

        // Optical area (sum of scale^2) is conserved identically (same RNG stream!).
        assert!(
            (area1 - area0).abs() / area0 < 1e-3,
            "{label}: optical area drifted: {area0} -> {area1}"
        );
        // Axes collapse into the lateral shoot plane with strong forward imbrication.
        assert!(
            oop1 < 0.12 && oop1 < oop0 * 0.5,
            "{label}: out-of-plane axis did not collapse: {oop0:.3} -> {oop1:.3}"
        );
        assert!(
            fwd1 > 0.78 && fwd1 > fwd0,
            "{label}: forward imbrication too weak: {fwd0:.3} -> {fwd1:.3}"
        );
        assert!(
            face1 > 0.90 && face1 >= face0,
            "{label}: face normals did not align to shoot plane: {face0:.3} -> {face1:.3}"
        );
    }
}

#[test]
fn conifer_shootlet_flattens_into_planar_imbricate_spray_with_valid_lods() {
    let mut base_f = Preset::NorwaySpruce.parameters();
    base_f.age = 15.0;
    base_f.skeleton.seed = 42;
    let built0 = pipeline::build(&base_f, Request::drawn()).unwrap();
    let elem0 = built0.outputs.element.unwrap();
    let (lo0, hi0) = aabb(&elem0);
    let aspect0 = (hi0.x - lo0.x) / (hi0.z - lo0.z).max(1e-6);

    // Cedar / Thuja style flat imbricate scale spray.
    let mut cedar_f = base_f.clone();
    cedar_f.element.length = 0.011;
    cedar_f.element.width = 0.0045;
    cedar_f.element.scale_appress = 0.85;
    cedar_f.canopy.spray_flatten = 0.95;
    let built1 = pipeline::build(&cedar_f, Request::drawn()).unwrap();
    let elem1 = built1.outputs.element.unwrap();
    assert_eq!(elem1.validate(), Ok(()));
    assert!(
        elem1.levels.len() >= 3,
        "flat scale spray should retain multi-level LOD ladder, got {}",
        elem1.levels.len()
    );
    let (lo1, hi1) = aabb(&elem1);
    let span_x1 = hi1.x - lo1.x;
    let span_z1 = hi1.z - lo1.z;
    let aspect1 = span_x1 / span_z1.max(1e-6);
    assert!(
        aspect1 >= 4.0 && aspect1 > aspect0 * 2.5,
        "scale-spray shootlet must flatten into a wide thin planar fan: aspect0={aspect0:.2}, aspect1={aspect1:.2} (span_x={span_x1:.4}, span_z={span_z1:.4})"
    );
    assert!(
        built1.outputs.leaves.as_ref().unwrap().retained > 0,
        "flat scale spray tree must place leaves"
    );

    // Optical area conservation across spray_flatten 0.0 -> 1.0 at fixed element.
    let mut comb0 = base_f.clone();
    comb0.canopy.spray_flatten = 0.0;
    let mut comb1 = base_f.clone();
    comb1.canopy.spray_flatten = 1.0;
    let area0 = element_optical_area(
        &pipeline::build(&comb0, Request::drawn())
            .unwrap()
            .outputs
            .element
            .unwrap(),
    );
    let area1 = element_optical_area(
        &pipeline::build(&comb1, Request::drawn())
            .unwrap()
            .outputs
            .element
            .unwrap(),
    );
    let rel_diff = (area1 - area0).abs() / area0;
    assert!(
        rel_diff < 0.02,
        "spray_flatten must conserve shootlet optical area: area0={area0:.6}, area1={area1:.6} (diff={rel_diff:.4})"
    );
}

#[test]
fn fixed_seed_continuous_walk_zero_to_one_has_zero_pops() {
    let mut start = Preset::NorwaySpruce.parameters();
    start.age = 12.0;
    start.skeleton.seed = 42;
    let mut end = start.clone();
    end.element.scale_appress = 1.0;
    end.canopy.spray_flatten = 1.0;

    let mut prev_area: Option<f64> = None;
    let mut prev_x: Option<f64> = None;
    let mut prev_z: Option<f64> = None;
    let mut prev_y0: Option<f64> = None;
    for step in 0..=10 {
        let t = step as f64 / 10.0;
        let f = blend::families(&start, &end, t).unwrap();
        assert!((f.element.scale_appress - t).abs() < 1e-12);
        assert!((f.canopy.spray_flatten - t).abs() < 1e-12);
        assert_eq!(f.validate(), Ok(()));

        let single = build_element(f.element).unwrap();
        assert_eq!(single.validate(), Ok(()));
        let y0 = single.positions[0].y;
        let area = element_optical_area(&single);
        assert!(area.is_finite() && area > 0.0);

        let built = pipeline::build(&f, Request::drawn()).unwrap();
        let composite = built.outputs.element.unwrap();
        assert_eq!(composite.validate(), Ok(()));
        let (lo, hi) = aabb(&composite);
        let sx = hi.x - lo.x;
        let sz = hi.z - lo.z;

        if let Some(pa) = prev_area {
            let ratio = area / pa;
            assert!(
                (0.70..=1.55).contains(&ratio),
                "step {step} ({t}): element optical area popped: {pa:.6} -> {area:.6}"
            );
        }
        if let Some(py0) = prev_y0 {
            assert!(
                y0 <= py0 + 1e-6,
                "step {step} ({t}): base gap must shrink monotonically: {py0} -> {y0}"
            );
        }
        if let (Some(px), Some(pz)) = (prev_x, prev_z) {
            assert!(
                (sx - px).abs() < 0.035,
                "step {step} ({t}): composite X span popped: {px:.4} -> {sx:.4}"
            );
            assert!(
                (sz - pz).abs() < 0.015,
                "step {step} ({t}): composite Z span popped: {pz:.4} -> {sz:.4}"
            );
        }
        prev_area = Some(area);
        prev_x = Some(sx);
        prev_z = Some(sz);
        prev_y0 = Some(y0);
    }

    // Blend centroid is linear and permutation-invariant for both rows.
    let mut a = Preset::NorwaySpruce.parameters();
    let mut b = a.clone();
    let mut c = a.clone();
    a.element.scale_appress = 0.0;
    a.canopy.spray_flatten = 0.0;
    b.element.scale_appress = 0.6;
    b.canopy.spray_flatten = 0.3;
    c.element.scale_appress = 0.9;
    c.canopy.spray_flatten = 0.9;
    for perm in [
        [&a, &b, &c],
        [&a, &c, &b],
        [&b, &a, &c],
        [&b, &c, &a],
        [&c, &a, &b],
        [&c, &b, &a],
    ] {
        let out = blend::centroid(&[(perm[0], 1.0), (perm[1], 1.0), (perm[2], 1.0)]).unwrap();
        assert!((out.element.scale_appress - 0.5).abs() < 1e-12);
        assert!((out.canopy.spray_flatten - 0.4).abs() < 1e-12);
    }
}
