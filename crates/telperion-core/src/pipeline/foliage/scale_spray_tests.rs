//! Unit tests for the Flat-Scale / Awl Conifer Sprays capability (`scale-spray`):
//! `/element/scaleAppress` (wire 466) and `/canopy/sprayFlatten` (wire 467).

use crate::{
    blend,
    capability::{self, Support},
    envelope::Envelope,
    math::Vec3,
    pipeline::{
        self,
        foliage::{
            build_element, place, steps::sky::Sky, CanopyParams, Element, ElementParams, Reference,
        },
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
            0.14 * base_params.length
        } else {
            0.27 * base_params.length
        };
        assert!(
            max_w >= min_expected,
            "round={roundness}: scale width {max_w} too narrow for length {} (expected >= {min_expected})",
            base_params.length
        );
        // First non-base section (t ~ 0.167) is smoothly decurrent and clasping.
        assert!(
            widths[1] >= 0.70 * max_w,
            "round={roundness}: base shoulder too narrow ({widths:?})"
        );
        // Width tapers monotonically from widest lower section to rounded-acute tip (0).
        let peak_idx = widths
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.total_cmp(b.1))
            .unwrap()
            .0;
        for w in widths[peak_idx..].windows(2) {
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

/// How many leaves a shoot draws, each a copy of `stride` vertices: those whose
/// triangles repeat the second leaf's. Its green cores follow them.
fn leaves(shoot: &Element, stride: usize) -> usize {
    let first = shoot.indices.iter().take_while(|&&i| (i as usize) < stride);
    let rest = &shoot.indices[first.count()..];
    let of = |i: &u32| *i as usize / stride;
    let pattern: Vec<u32> = rest.iter().copied().take_while(|i| of(i) == 1).collect();
    1 + rest
        .chunks(pattern.len())
        .enumerate()
        .take_while(|(k, leaf)| {
            let on = pattern.iter().map(|i| i + (k * stride) as u32);
            leaf.iter().copied().eq(on)
        })
        .count()
}

#[test]
fn conifer_shootlet_flattens_into_planar_imbricate_spray_with_valid_lods() {
    let mut base_f = crate::controls::family(Preset::NorwaySpruce);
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
    // A shoot forks over a fifth of the walk, so its steps are short.
    for step in 0..=40 {
        let t = step as f64 / 40.0;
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

#[test]
fn spray_flatten_conserves_optical_area_and_mid_lod_at_nonzero_scale_appress() {
    for scale_appress in [0.0, 0.5, 1.0] {
        let mut f0 = Preset::NorwaySpruce.parameters();
        f0.age = 12.0;
        f0.skeleton.seed = 42;
        f0.element.scale_appress = scale_appress;
        f0.canopy.spray_flatten = 0.0;
        let e0 = pipeline::build(&f0, Request::drawn())
            .unwrap()
            .outputs
            .element
            .unwrap();
        let area0 = element_optical_area(&e0);

        for sf in [0.5, 1.0] {
            let mut f1 = f0.clone();
            f1.canopy.spray_flatten = sf;
            let e1 = pipeline::build(&f1, Request::drawn())
                .unwrap()
                .outputs
                .element
                .unwrap();
            assert_eq!(e1.validate(), Ok(()));
            let area1 = element_optical_area(&e1);
            let rel = (area1 - area0).abs() / area0;
            // At `scale_appress == 0` no lateral shoot-core sheath exists so
            // optical area is conserved to floating-point precision; at
            // `scale_appress > 0` the slim green pinna sheaths add a small
            // bounded share (< 12%) to physically connect branched pinnae.
            let tol = if scale_appress == 0.0 { 1e-6 } else { 0.12 };
            assert!(
                rel < tol,
                "scale_appress={scale_appress} sf={sf}: optical area drifted {area0:.8} -> {area1:.8} (rel={rel:.2e}, tol={tol})"
            );
            // Every level hides the sky the finest does.
            let sky = Sky::over(&e1.positions, &e1.indices);
            let finest = sky.hidden(&e1.positions, &e1.indices);
            for l in &e1.levels {
                let drawn = &e1.level_indices[l.indices.start as usize..l.indices.end as usize];
                let hidden = sky.hidden(&e1.positions, drawn) / finest;
                assert!(
                    (0.9..=1.1).contains(&hidden),
                    "scale_appress={scale_appress} sf={sf}: {hidden:.3} of the sky at {l:?}"
                );
            }
        }
    }
}

#[test]
fn scale_appress_walk_keeps_stable_grouping_across_scots_pine_and_threshold_blade() {
    // 1. Scots Pine walk: needle count and per-vertex trajectories must stay
    // invariant and smooth (no discrete count jump or RNG reseed).
    let mut pine = Preset::ScotsPine.parameters();
    pine.age = 14.0;
    pine.skeleton.seed = 42;
    let base_elem = pipeline::build(&pine, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    // Across all `scale_appress` steps (0.0 -> 1.0), grouping and needle count
    // stay 100% invariant (no discrete count jump or RNG reseed), and every
    // fine scale vertex moves smoothly without abrupt pops.
    let base_raw = build_element(pine.element).unwrap();
    // Count complete fascicles. A rounded-up single-blade stride also
    // picked up proxy vertices that follow the optional scale sheath.
    let hand = super::hand(&pine.canopy, &pine.element).unwrap();
    let count = hand.0.leaflet_count as usize;
    let unit = super::compound(base_raw, &pine.element, &pine.canopy, count).unwrap();
    let stride = unit.positions.len();
    let fine_scale_verts = 1 + *base_elem.indices.iter().max().unwrap() as usize;
    assert_eq!(fine_scale_verts % stride, 0);
    let mut prev_pos = base_elem.positions;
    for step in 1..=10 {
        let s = step as f64 / 10.0;
        let mut f = pine.clone();
        f.element.scale_appress = s;
        let elem = pipeline::build(&f, Request::drawn())
            .unwrap()
            .outputs
            .element
            .unwrap();
        assert_eq!(elem.validate(), Ok(()));
        assert!(
            elem.positions.len() >= fine_scale_verts,
            "ScotsPine step {step} ({s}): fine scale vertex buffer shrank"
        );
        // Verify scale-count stability via every scale's base vertex trajectory.
        let max_move = (0..fine_scale_verts)
            .map(|i| elem.positions[i].distance(prev_pos[i]))
            .fold(0.0_f64, f64::max);
        assert!(
            max_move < 0.015,
            "ScotsPine step {step} ({s}): abrupt per-vertex jump {max_move:.5} m"
        );
        prev_pos = elem.positions;
    }

    // 2. Threshold-crossing flat blade (0.1 x 0.001 m) around s = 0.820349:
    // must keep stable conifer grouping without switching to 5 broadleaf blades.
    let mut blade_f = Preset::NorwaySpruce.parameters();
    blade_f.age = 10.0;
    blade_f.skeleton.seed = 7;
    blade_f.element = ElementParams {
        length: 0.1,
        width: 0.001,
        connector_length: 0.001,
        widest_at: 0.5,
        base_fullness: 0.85,
        tip_sharpness: 1.0,
        cup: 0.0,
        curl: 0.0,
        section_roundness: 0.0,
        axial_segments: 2,
        cross_segments: 2,
        ..ElementParams::default()
    };
    let elem0 = pipeline::build(&blade_f, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    assert_eq!(elem0.validate(), Ok(()));
    let mut ref_indices = None;
    for s in [0.81, 0.82, 0.821, 0.83, 1.0] {
        let mut f = blade_f.clone();
        f.element.scale_appress = s;
        let elem = pipeline::build(&f, Request::drawn())
            .unwrap()
            .outputs
            .element
            .unwrap();
        assert_eq!(elem.validate(), Ok(()));
        if let Some(expected) = ref_indices {
            assert_eq!(
                elem.indices.len(),
                expected,
                "threshold blade switched topology at scale_appress={s}"
            );
        } else {
            ref_indices = Some(elem.indices.len());
        }
    }
}

#[test]
fn pinna_partition_roots_every_pinna_at_rachis_with_scale_relative_overlap() {
    // Verify the forked shoot, flat, at both 15 mm Cedar scale and tiny 1 mm
    // allowed element length:
    // 1. Genuine wide 2D flat-fan silhouette (span_x > 0.55 * span_y at 15 mm).
    // 2. Continuous green shoot-core sheath present with valid triangles.
    // 3. No scale base detaches beyond 0.45 * scale_len from its nearest
    //    preceding scale along the frond, and crown density never drops below
    //    the 0.0 baseline.
    for (len, width, conn) in [(0.015, 0.0018, 0.001), (0.001, 0.0005, 0.0001)] {
        let mut f0 = crate::controls::family(Preset::NorwaySpruce);
        f0.age = 10.0;
        f0.skeleton.seed = 1;
        f0.element.length = len;
        f0.element.width = width;
        f0.element.connector_length = conn;
        f0.element.scale_appress = 0.0;
        f0.canopy.spray_flatten = 0.0;

        let mut f1 = f0.clone();
        f1.element.scale_appress = 1.0;
        f1.canopy.spray_flatten = 1.0;
        let base = build_element(f1.element).unwrap();
        let built1 = pipeline::build(&f1, Request::drawn()).unwrap();
        let composite = built1.outputs.element.as_ref().unwrap();
        // A frond of scales has more leaf than a shoot of needles, so fewer
        // of them carry what the tree grew: all of it, and no more.
        for f in [&f0, &f1] {
            let grown = pipeline::executor::grow(f).unwrap();
            let leaf = grown.expansion().unwrap().leaf_area().unwrap().unwrap();
            let share = leaf.drawn * leaf.cover / (leaf.carried * leaf.share);
            assert!(
                (share - 1.).abs() < 0.03,
                "len={len}: draws {share} of its leaf"
            );
        }
        assert_eq!(composite.validate(), Ok(()));

        let (lo, hi) = aabb(composite);
        let span_x = hi.x - lo.x;
        let span_y = hi.y - lo.y;
        let span_z = hi.z - lo.z;
        assert!(
            span_z < span_x,
            "len={len}: flat scale frond must be thinner in Z ({span_z:.5}) than X ({span_x:.5})"
        );
        if len >= 0.010 {
            assert!(
                span_x > 0.55 * span_y,
                "len={len}: 2D cedar frond too narrow (span_x={span_x:.4} vs span_y={span_y:.4})"
            );
        }

        // First scale (index 0, anatomy) sits directly on the central rachis.
        let root0 = composite.positions[0];
        assert!(
            root0.x.abs() < 1e-6,
            "len={len}: base scale 0 detached from rachis x={}",
            root0.x
        );

        // Verify consecutive scales along the frond have >= 50% overlap (nearest
        // neighbor root within 0.50 * local scale length).
        let stride = base.positions.len();
        let tip_local = base.anatomy.as_ref().unwrap().vertices.end - 1;
        let n_scales = leaves(composite, stride);
        assert!(
            n_scales >= 100,
            "expected full conifer shootlet, got {n_scales}"
        );
        let roots: Vec<(Vec3, f64)> = (0..n_scales)
            .map(|i| {
                let r = composite.positions[i * stride];
                let t = composite.positions[i * stride + tip_local];
                (r, (t - r).length())
            })
            .collect();
        for i in 1..n_scales {
            let (r_i, len_i) = roots[i];
            let mut min_dist = f64::INFINITY;
            for j in 0..n_scales {
                if i == j {
                    continue;
                }
                let d = r_i.distance(roots[j].0);
                if d < min_dist {
                    min_dist = d;
                }
            }
            assert!(
                min_dist <= 0.50 * len_i,
                "len={len} scale {i}: nearest neighbor root dist {min_dist:.6} > 0.50 * scale_len ({:.6})",
                0.50 * len_i
            );
        }
    }
}

#[test]
fn shaped_blade_margin_cuts_fade_continuously_with_scale_appress() {
    let maple = Preset::JapaneseMaple.parameters().element;
    let e0 = build_element(maple).unwrap();
    let e_mid = build_element(ElementParams {
        scale_appress: 0.5,
        ..maple
    })
    .unwrap();
    let e_hi = build_element(ElementParams {
        scale_appress: 0.9,
        ..maple
    })
    .unwrap();
    let e1 = build_element(ElementParams {
        scale_appress: 1.0,
        ..maple
    })
    .unwrap();
    let o0 = e0.anatomy.as_ref().unwrap().outline;
    let o_mid = e_mid.anatomy.as_ref().unwrap().outline;
    let o_hi = e_hi.anatomy.as_ref().unwrap().outline;
    let o1 = e1.anatomy.as_ref().unwrap().outline;
    // Palmate (index 5) and serration_depth (index 6) fade smoothly to 0 at scale_appress = 1.
    assert!(o0[5] > 0.9 && o0[6] > 0.3);
    assert!((o_mid[5] - 0.5 * o0[5]).abs() < 1e-5);
    assert!((o_mid[6] - 0.5 * o0[6]).abs() < 1e-5);
    assert_eq!(o1[4], 0.0, "lobe_depth must vanish at scale_appress=1");
    assert_eq!(o1[5], 0.0, "palmate must vanish at scale_appress=1");
    assert_eq!(o1[6], 0.0, "serration_depth must vanish at scale_appress=1");
    // Geometry carrier and Path B shader carrier (`min(1, 10 * max(fan, lobes, teeth))`)
    // must agree identically at intermediate appression (e.g., 0.9 and 0.95).
    for (s, elem, out) in [(0.5, &e_mid, o_mid), (0.9, &e_hi, o_hi), (1.0, &e1, o1)] {
        let p = ElementParams {
            scale_appress: s,
            ..maple
        };
        let geom_carrier = super::outline::carrier(&p);
        let n = f64::from(out[3]);
        let lobes = f64::from(out[4]) * n.min(1.0);
        let fan = f64::from(out[5]);
        let teeth = f64::from(out[6]) * f64::from(out[7]).min(1.0);
        let path_b_carrier = (10.0 * fan.max(lobes).max(teeth)).min(1.0)
            * (1.0 - 2.0 * p.section_roundness).max(0.0);
        assert!(
            (geom_carrier - path_b_carrier).abs() < 1e-6,
            "s={s}: geometry carrier ({geom_carrier}) != Path B carrier ({path_b_carrier})"
        );
        assert_eq!(elem.validate(), Ok(()));
    }
    assert_eq!(e0.validate(), Ok(()));
}

#[test]
fn card_and_rosette_dormancy_hold_through_full_pipeline() {
    // 1. Small card on a carried crown keeps scale_appress dormant through composite assembly.
    let mut card0 = Preset::NorwaySpruce.parameters();
    card0.age = 8.0;
    card0.skeleton.seed = 42;
    card0.element = ElementParams {
        length: 0.018,
        width: 0.0015,
        connector_length: 0.001,
        section_roundness: 0.0,
        lobe_count: 0,
        card: true,
        scale_appress: 0.0,
        ..ElementParams::default()
    };
    let mut card1 = card0.clone();
    card1.element.scale_appress = 1.0;
    let built0 = pipeline::build(&card0, Request::drawn()).unwrap();
    let built1 = pipeline::build(&card1, Request::drawn()).unwrap();
    assert_eq!(
        built0.outputs.element, built1.outputs.element,
        "card composite element must stay dormant across scale_appress"
    );

    // 2. DatePalm apical rosette crown keeps spray_flatten dormant across BOTH
    // drawn placement and field planning.
    let mut palm0 = Preset::DatePalm.parameters();
    palm0.age = 10.0;
    palm0.skeleton.seed = 42;
    palm0.canopy.spray_flatten = 0.0;
    let mut palm1 = palm0.clone();
    palm1.canopy.spray_flatten = 1.0;
    let req = Request {
        field: Some(pipeline::FieldRequest {
            n: 16,
            limb_order: None,
        }),
        ..Request::drawn()
    };
    let p0 = pipeline::build(&palm0, req).unwrap();
    let p1 = pipeline::build(&palm1, req).unwrap();
    assert_eq!(
        p0.outputs.leaves.as_ref().unwrap().instances.leaves,
        p1.outputs.leaves.as_ref().unwrap().instances.leaves,
        "rosette crown drawn leaves must keep spray_flatten dormant"
    );
    assert_eq!(
        p0.outputs.plan, p1.outputs.plan,
        "rosette crown leaf plan must keep spray_flatten dormant"
    );
    assert_eq!(
        p0.outputs.field, p1.outputs.field,
        "rosette crown field grid must keep spray_flatten dormant"
    );
}

#[test]
fn round4_continuity_slot_order_sheath_contact_and_activation_boundaries() {
    // S6: Slot ordering must remain invariant across `scale_appress = 0.815 -> 0.816`
    // at `spray_flatten = 1.0` on NorwaySpruce (zero cross-fan index swaps).
    let mut sp = crate::controls::family(Preset::NorwaySpruce);
    sp.age = 12.0;
    sp.skeleton.seed = 42;
    sp.canopy.spray_flatten = 1.0;
    let raw_stride = build_element(sp.element).unwrap().positions.len();
    let mut sp_a = sp.clone();
    sp_a.element.scale_appress = 0.815;
    let mut sp_b = sp.clone();
    sp_b.element.scale_appress = 0.816;
    let ea = pipeline::build(&sp_a, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    let eb = pipeline::build(&sp_b, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    let base_zero = pipeline::build(
        &crate::controls::family(Preset::NorwaySpruce),
        Request::drawn(),
    )
    .unwrap()
    .outputs
    .element
    .unwrap();
    let n_scales = 1 + (*base_zero.indices.iter().max().unwrap() as usize) / raw_stride;
    // Leaves are alike, so it is the shoot that keeps its shape, whatever
    // number a leaf goes by.
    let feet = |e: &Element| -> Vec<Vec3> {
        let n = leaves(e, raw_stride);
        (0..n).map(|i| e.positions[i * raw_stride]).collect()
    };
    let (fa, fb) = (feet(&ea), feet(&eb));
    for (from, to) in [(&fa, &fb), (&fb, &fa)] {
        for a in from {
            let move_m = to.iter().map(|b| a.distance(*b)).fold(f64::MAX, f64::min);
            assert!(
                move_m < 0.002,
                "S6: a leaf jumped {move_m:.5} m across scale_appress 0.815 -> 0.816 ({a:?})"
            );
        }
    }

    // S7: Short 1 mm element at intermediate flattening (`scaleAppress = 1, sprayFlatten = 0.5`)
    // must keep consecutive scales overlapping (>= 50%) and seated directly on the sheath
    // right through the terminal scale (no detached distal scale).
    let mut short_f = crate::controls::family(Preset::NorwaySpruce);
    short_f.age = 10.0;
    short_f.skeleton.seed = 1;
    short_f.element.length = 0.001;
    short_f.element.width = 0.0005;
    short_f.element.connector_length = 0.0001;
    short_f.element.scale_appress = 1.0;
    short_f.canopy.spray_flatten = 0.5;
    let short_base = build_element(short_f.element).unwrap();
    let short_elem = pipeline::build(&short_f, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    assert_eq!(short_elem.validate(), Ok(()));
    let short_stride = short_base.positions.len();
    let short_tip = short_base.anatomy.as_ref().unwrap().vertices.end - 1;
    let of_needles = n_scales;
    let n_scales = leaves(&short_elem, short_stride);
    let fine_end = n_scales * short_stride;
    let max_scale_y = (0..n_scales)
        .map(|i| short_elem.positions[i * short_stride].y)
        .fold(0.0_f64, f64::max);
    // Every scale root on the 1 mm intermediate frond must overlap its nearest
    // neighbor by >= 50% (dist <= 0.50 * local scale length).
    let short_roots: Vec<(Vec3, f64)> = (0..n_scales)
        .map(|i| {
            let r = short_elem.positions[i * short_stride];
            let t = short_elem.positions[i * short_stride + short_tip];
            (r, (t - r).length())
        })
        .collect();
    for i in 1..n_scales {
        let (r_i, len_i) = short_roots[i];
        let min_d = (0..n_scales)
            .filter(|&j| j != i)
            .map(|j| r_i.distance(short_roots[j].0))
            .fold(f64::INFINITY, f64::min);
        assert!(
            min_d <= 0.50 * len_i,
            "S7: 1 mm sf=0.5 scale {i} detached (min_d={min_d:.6} > 0.50 * len={:.6})",
            0.50 * len_i
        );
    }
    // Sheath reaches the terminal scale root (`u = 1.0`), within 0.2 mm on 1 mm scale.
    let max_fine_idx = *short_elem.indices.iter().max().unwrap() as usize;
    assert!(
        max_fine_idx >= fine_end,
        "S7: expected shoot-core sheath vertices after scale vertices"
    );
    let max_sheath_y = short_elem.positions[fine_end..=max_fine_idx]
        .iter()
        .map(|p| p.y)
        .fold(0.0_f64, f64::max);
    assert!(
        (max_scale_y - max_sheath_y).abs() < 0.0003,
        "S7: 1 mm sf=0.5 sheath tip (max_y={max_sheath_y:.6}) detached from terminal scale (max_y={max_scale_y:.6})"
    );

    let n_scales = of_needles;

    // S8: Zero-endpoint directional convergence (`scaleAppress = 0.0` vs `1e-9`, `sprayFlatten = 0.0`).
    let mut z0 = crate::controls::family(Preset::NorwaySpruce);
    z0.age = 10.0;
    z0.skeleton.seed = 42;
    let mut z_eps = z0.clone();
    z_eps.element.scale_appress = 1e-9;
    let ez0 = pipeline::build(&z0, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    let ez1 = pipeline::build(&z_eps, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    let max_eps_move = (0..n_scales * raw_stride)
        .map(|i| ez0.positions[i].distance(ez1.positions[i]))
        .fold(0.0_f64, f64::max);
    assert!(
        max_eps_move < 1e-6,
        "S8: zero-endpoint discontinuity at scale_appress=1e-9: max vertex move {max_eps_move:.3e} m"
    );

    // S9: Fine sweep across BOTH exact sheath activation thresholds AND through
    // the full rachis length ramp (`sa = 0.0005..0.040`, covering `base_r = 1e-5`
    // around `sa = 0.029`) and lateral activation (`sa = 0.050..0.060`), proving
    // zero discrete optical-area or sheath-length jump anywhere in the ramp.
    let mut saw_rachis_activation = false;
    let mut prev_e = ez0.clone();
    for step in 1..=80 {
        let sa = step as f64 * 0.0005; // 0.0005 .. 0.0400
        let mut f = z0.clone();
        f.element.scale_appress = sa;
        let e = pipeline::build(&f, Request::drawn())
            .unwrap()
            .outputs
            .element
            .unwrap();
        assert_eq!(e.validate(), Ok(()));
        let a_prev = element_optical_area(&prev_e);
        let a_curr = element_optical_area(&e);
        let rel = (a_curr - a_prev).abs() / a_prev;
        if e.indices.len() > prev_e.indices.len() {
            saw_rachis_activation = true;
        }
        assert!(
            rel < 0.005,
            "S9 rachis ramp at sa={sa:.4}: optical area jumped {a_prev:.8} -> {a_curr:.8} (rel={rel:.3e})"
        );
        prev_e = e;
    }
    assert!(
        saw_rachis_activation,
        "S9: test sweep did not cross rachis sheath activation"
    );
    // Explicitly check the `base_r = 1e-5` boundary (`sa = 0.02900286 -> 0.02900486`).
    let mut f_b0 = z0.clone();
    f_b0.element.scale_appress = 0.02900286;
    let mut f_b1 = z0.clone();
    f_b1.element.scale_appress = 0.02900486;
    let eb0 = pipeline::build(&f_b0, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    let eb1 = pipeline::build(&f_b1, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    let fine_verts_z = n_scales * raw_stride;
    let sheath_max_y = |e: &Element| -> f64 {
        let max_i = *e.indices.iter().max().unwrap() as usize;
        e.positions[fine_verts_z..=max_i]
            .iter()
            .map(|p| p.y)
            .fold(0.0_f64, f64::max)
    };
    let dy_boundary = (sheath_max_y(&eb1) - sheath_max_y(&eb0)).abs();
    let da_boundary = (element_optical_area(&eb1) - element_optical_area(&eb0)).abs()
        / element_optical_area(&eb0);
    assert!(
        dy_boundary < 1e-4 && da_boundary < 1e-4,
        "S9 base_r=1e-5 boundary jump: dy={dy_boundary:.6} m, rel_area={da_boundary:.3e}"
    );

    let mut saw_lateral_activation = false;
    let mut f_lat0 = z0.clone();
    f_lat0.element.scale_appress = 0.049;
    f_lat0.canopy.spray_flatten = 0.5;
    let mut prev_lat = pipeline::build(&f_lat0, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    for step in 0..=20 {
        let sa = 0.050 + step as f64 * 0.0005; // 0.0500 .. 0.0600
        let mut f = f_lat0.clone();
        f.element.scale_appress = sa;
        let e = pipeline::build(&f, Request::drawn())
            .unwrap()
            .outputs
            .element
            .unwrap();
        assert_eq!(e.validate(), Ok(()));
        if e.indices.len() > prev_lat.indices.len() {
            saw_lateral_activation = true;
            let a_prev = element_optical_area(&prev_lat);
            let a_curr = element_optical_area(&e);
            let rel = (a_curr - a_prev).abs() / a_prev;
            assert!(
                rel < 0.001,
                "S9 lateral activation at sa={sa:.4}: optical area jumped {a_prev:.8} -> {a_curr:.8} (rel={rel:.3e})"
            );
        }
        prev_lat = e;
    }
    assert!(
        saw_lateral_activation,
        "S9: test sweep did not cross lateral pinna sheath activation"
    );

    // Every morph step (`0.20, 0.40, 0.60, 0.80, 1.00`) must seat EVERY scale
    // root directly on an active shoot-core sheath triangle (zero floating scales).
    let pt_seg_dist = |p: Vec3, a: Vec3, b: Vec3| -> f64 {
        let ab = b - a;
        let l2 = ab.length_squared();
        if l2 <= 1e-18 {
            return p.distance(a);
        }
        let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
        p.distance(a + ab * t)
    };
    for t in [0.20, 0.40, 0.60, 0.80, 1.00] {
        let mut fm = z0.clone();
        fm.age = 20.0;
        fm.element.scale_appress = t;
        fm.canopy.spray_flatten = t;
        let em = pipeline::build(&fm, Request::drawn())
            .unwrap()
            .outputs
            .element
            .unwrap();
        assert_eq!(em.validate(), Ok(()));
        // Collect all sheath triangle edges (indices >= fine_verts_z).
        let mut sheath_edges: Vec<(Vec3, Vec3)> = Vec::new();
        for tri in em.indices.chunks_exact(3) {
            if (tri[0] as usize) >= fine_verts_z
                && (tri[1] as usize) >= fine_verts_z
                && (tri[2] as usize) >= fine_verts_z
            {
                let a = em.positions[tri[0] as usize];
                let b = em.positions[tri[1] as usize];
                let c = em.positions[tri[2] as usize];
                sheath_edges.push((a, b));
                sheath_edges.push((b, c));
                sheath_edges.push((c, a));
            }
        }
        assert!(
            !sheath_edges.is_empty(),
            "morph t={t:.2}: expected active shoot-core sheath triangles"
        );
        for i in 0..n_scales {
            let root = em.positions[i * raw_stride];
            let min_d = sheath_edges
                .iter()
                .map(|&(a, b)| pt_seg_dist(root, a, b))
                .fold(f64::INFINITY, f64::min);
            assert!(
                min_d < 0.0015,
                "morph t={t:.2}: scale {i} root {root:?} detached from sheath (min_d={min_d:.6} m)"
            );
        }
    }
}

#[test]
fn upright_and_near_vertical_carried_shoots_bank_continuously_and_bounded() {
    use crate::pipeline::foliage::Reference;
    use crate::pipeline::grow::foliage_pack::{
        place_carried_sprays, CarriedBearer, CarriedCrown, CarriedSpan, SprayAxis,
    };
    use crate::pipeline::grow::spray::Shoot;
    use crate::tree::{Node, Tree};

    let mut sp = Preset::NorwaySpruce.parameters();
    sp.age = 12.0;
    sp.skeleton.seed = 42;
    let elem = pipeline::build(&sp, Request::drawn())
        .unwrap()
        .outputs
        .element
        .unwrap();
    let axis_length = 0.14;

    // Test both exact vertical (0 deg) and near-vertical (1 deg from vertical)
    // composite conifer shoots with `section_roundness = 1.0`.
    for (label, tip_pos) in [
        ("exact_vertical", Vec3::new(0.0, 0.50, 0.0)),
        (
            "one_deg_from_vertical",
            Vec3::new(
                0.50 * (1.0_f64.to_radians()).sin(),
                0.50 * (1.0_f64.to_radians()).cos(),
                0.0,
            ),
        ),
    ] {
        let mut root = Node::root();
        root.position = Vec3::ZERO;
        let mut tip = Node::root();
        tip.parent = Some(0);
        tip.position = tip_pos;
        let tree = Tree {
            nodes: vec![root, tip],
            ..Tree::default()
        };
        let crown = CarriedCrown {
            traits: sp.traits.to_traits(),
            bearers: vec![CarriedBearer {
                whole: None,
                seg_key: 12345,
                node_idx: 1,
                pa: 0.0,
                eff_leaf: 0.05,
                light: 0.5,
                sd: [0.0, 0.0, 1.0],
                spans: vec![CarriedSpan {
                    pair_retention: 1.,
                    node: 1,
                    weight: 1.0,
                }],
            }],
            total_leaf: 0.05,
            scale: 1.0,
            senescence: 0.,
            season_leaf_keep: 1.0,
            season_leaf_scale: 1.0,
        };
        let rf = Reference::spanning(Vec3::new(-1.0, -1.0, -1.0), Vec3::new(1.0, 1.0, 1.0));
        let inst0 = place_carried_sprays(
            &tree,
            &crown,
            &elem,
            SprayAxis {
                shoot: Shoot::mesh(axis_length),
                ..Default::default()
            },
            (
                &CanopyParams {
                    spray_flatten: 0.0,
                    opposite_leaves: 0.0,
                    scatter: 0.,
                    size_variation: 0.15,
                    max_instances: 4096,
                    ..Default::default()
                },
                1.,
            ),
            rf,
            1.0,
            None,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let inst_eps = place_carried_sprays(
            &tree,
            &crown,
            &elem,
            SprayAxis {
                shoot: Shoot::mesh(axis_length),
                ..Default::default()
            },
            (
                &CanopyParams {
                    spray_flatten: 1e-9,
                    opposite_leaves: 0.0,
                    scatter: 0.,
                    size_variation: 0.15,
                    max_instances: 4096,
                    ..Default::default()
                },
                1.,
            ),
            rf,
            1.0,
            None,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let inst1 = place_carried_sprays(
            &tree,
            &crown,
            &elem,
            SprayAxis {
                shoot: Shoot::mesh(axis_length),
                ..Default::default()
            },
            (
                &CanopyParams {
                    spray_flatten: 1.0,
                    opposite_leaves: 0.0,
                    scatter: 0.,
                    size_variation: 0.15,
                    max_instances: 4096,
                    ..Default::default()
                },
                1.,
            ),
            rf,
            1.0,
            None,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        assert!(!inst0.is_empty() && !inst_eps.is_empty() && !inst1.is_empty());

        let x_unit = |m: [f32; 16]| Vec3::new(m[0] as f64, m[1] as f64, m[2] as f64).normalized();
        let y_unit = |m: [f32; 16]| Vec3::new(m[4] as f64, m[5] as f64, m[6] as f64).normalized();
        let z_unit = |m: [f32; 16]| Vec3::new(m[8] as f64, m[9] as f64, m[10] as f64).normalized();

        // 1. Exact zero-endpoint continuity (`sf = 0` vs `1e-9`): zero 90-deg jump.
        let m0 = inst0.matrix(0);
        let me = inst_eps.matrix(0);
        let ang_eps = x_unit(m0).dot(x_unit(me)).clamp(-1.0, 1.0).acos();
        assert!(
            ang_eps < 0.01,
            "S10 {label}: banking jumped {ang_eps:.4} rad at sf=1e-9"
        );

        // 2. Bounded banking at full `sf = 1.0`: rotation around `y_ax` must stay
        // near `0.32 rad` (~18.3 deg) instead of blowing up to 87 deg near vertical.
        let m1 = inst1.matrix(0);
        let ang_full = x_unit(m0).dot(x_unit(m1)).clamp(-1.0, 1.0).acos();
        assert!(
            (ang_full - 0.32).abs() < 0.03,
            "S10 {label}: full bank angle {ang_full:.4} rad outside bounded 0.32 +/- 0.03 rad"
        );
        // Basis stays right-handed orthonormal with `y_ax` preserved.
        assert!(y_unit(m0).dot(y_unit(m1)) > 0.999);
        assert!(x_unit(m1).dot(y_unit(m1)).abs() < 1e-2);
        assert!(z_unit(m1).dot(y_unit(m1)).abs() < 1e-2);
        assert!(x_unit(m1).dot(z_unit(m1)).abs() < 1e-2);
    }
}

#[test]
fn splayed_needles_keep_their_roll_as_scales_begin_to_close() {
    for (flat, opposite) in [(0.5, 0.), (0., 0.5)] {
        let mut f = Preset::ScotsPine.parameters();
        f.age = 14.;
        f.canopy.spray_flatten = flat;
        f.canopy.opposite_leaves = opposite;
        let mut spray = |scale| {
            f.element.scale_appress = scale;
            pipeline::build(&f, Request::drawn())
                .unwrap()
                .outputs
                .element
                .unwrap()
        };
        let open = spray(0.);
        let closing = spray(1e-6);
        let peak = open
            .indices
            .iter()
            .map(|&k| open.positions[k as usize].distance(closing.positions[k as usize]))
            .fold(0., f64::max);
        assert!(peak < 1e-5, "flat {flat}, opposite {opposite}: {peak} m");
    }
}
