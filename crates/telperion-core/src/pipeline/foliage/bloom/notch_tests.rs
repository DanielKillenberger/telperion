use super::*;

/// The levels seen from close by.
const NEAR: usize = 1;

/// FNV-1a over the corners and coordinates of what `levels` draw of a
/// flower, including signed zero, its stalks left out.
fn drawn(e: &Element, levels: &[crate::pipeline::foliage::Level]) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    let mut add = |word: u64| {
        for byte in word.to_le_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
        }
    };
    for level in levels {
        let range = level.indices.start as usize..level.indices.end as usize;
        for i in e.level_indices[range].iter().map(|i| *i as usize) {
            let coord = [e.coords[2 * i], e.coords[2 * i + 1]];
            if coord[0] >= 0. {
                let v = e.positions[i];
                [v.x, v.y, v.z].map(|x| add(x.to_bits()));
                coord.map(|x| add(u64::from(x.to_bits())));
            }
        }
        add(u64::MAX);
    }
    hash
}

/// Every level but the one seen from close by draws the triangles it drew
/// before that one stood in front of it.
#[test]
fn the_far_levels_keep_their_petals() {
    let shipped = |id| crate::presets::by_identity(id).unwrap().applied().bloom;
    for (name, p, expected) in [
        ("telperion", shipped("telperion"), 0xede9797f1beb0a5),
        ("laurelin", shipped("laurelin"), 0x48923eba828327b6),
        ("plain", BloomParams::default(), 0x4124062b1b69dca1),
        ("notched", yoshino(0.15), 0xb86edb779f4a93f4),
    ] {
        let e = element(&p).unwrap();
        let far = &e.levels[RACHIS_LEVELS..e.levels.len() - NEAR];
        assert_eq!(drawn(&e, far), expected, "{name} {:#x}", drawn(&e, far));
    }
}

fn yoshino(petal_notch: f64) -> BloomParams {
    BloomParams {
        petal_notch,
        petal_widest: 0.95,
        petal_width: 0.015,
        open: 65.,
        petal_cup: 0.49,
        petal_curl: 0.2,
        droop: 0.72,
        spread: 48.,
        ..BloomParams::default()
    }
}

#[test]
fn shoulders_recede_to_a_central_cleft_by_the_requested_depth() {
    let mut last = -1.;
    for depth in [0., 0.05, 0.15, 0.30, 0.5] {
        let p = yoshino(depth);
        let e = element(&p).unwrap();
        e.validate().unwrap();
        // First petal opens towards +X. Project out the cup and curl.
        let (s, c) = p.open.to_radians().sin_cos_fixed();
        let axis = Vec3::new(s, c, 0.);
        let face = Vec3::new(-c, s, 0.);
        let blade = if depth == 0. { 12 } else { 26 };
        let mut peaks = [0.0_f64; 3];
        let mut previous = None;
        // The finest level before the one seen from close by.
        let far = &e.levels[e.levels.len() - NEAR - 1];
        let far = &e.level_indices[far.indices.start as usize..];
        for tri in &far.as_chunks::<3>().0[..blade] {
            let [a, b, c] = tri.map(|i| e.positions[i as usize]);
            let n = (b - a).cross(c - a).normalized();
            assert!(n.is_finite() && n.dot(face) > 0.);
            if tri[0] == 8 {
                if let Some(before) = previous {
                    assert!(n.dot(before) > 0.);
                }
                previous = Some(n);
            }
            for v in [a, b, c] {
                let side = if v.z < 0. {
                    0
                } else if v.z > 0. {
                    2
                } else {
                    1
                };
                peaks[side] = peaks[side].max(v.dot(axis));
            }
        }
        let measured = if depth == 0. {
            0.
        } else {
            (peaks[0] - peaks[1]) / p.petal_length
        };
        assert!(measured > last);
        assert!((measured - depth).abs() < 1e-6);
        assert_eq!(peaks[0], peaks[2]);
        last = measured;
    }
}

#[test]
fn the_distant_floret_pays_no_extra_triangles() {
    let counts = |d| {
        let e = element(&yoshino(d)).unwrap();
        let count = |l: &crate::pipeline::foliage::Level| l.indices.len() / 3;
        let near = e.levels.len() - NEAR;
        assert_eq!(count(&e.levels[near]), 5 * 150 + 72, "five petals, a stalk");
        let far = &e.levels[RACHIS_LEVELS..near];
        far.iter().map(count).collect::<Vec<_>>()
    };
    let plain = counts(0.);
    for depth in [0.05, 0.15, 0.30, 0.5] {
        let levels = counts(depth);

        assert_eq!(&levels[..levels.len() - 1], plain);
        assert_eq!(*levels.last().unwrap(), plain.last().unwrap() + 14 * 5);
        assert!(levels.windows(2).all(|w| w[0] < w[1]));
    }
}

#[test]
fn tiny_cleft_keeps_valid_faces() {
    for depth in [f64::EPSILON, 1e-8, 3e-8, 1e-7, 2e-7, 1e-6, 1e-4] {
        for width in [0.015, 0.002, 0.001, 0.0001] {
            let p = BloomParams {
                petal_width: width,
                petal_notch: depth,
                ..BloomParams::default()
            };
            element(&p)
                .unwrap_or_else(|e| panic!("{width} {depth}: {e:?}"))
                .validate()
                .unwrap();
        }
        element(&yoshino(depth)).unwrap().validate().unwrap();
    }
}

#[test]
fn the_shallow_notch_switches_below_half_a_pixel() {
    // select.wgsl picks the first deviation projecting below half a pixel.
    // Issue 214's six metre tree fills 900 px at 150 px/m.
    let e = element(&yoshino(0.05)).unwrap();
    let selected = |pixels: f64| {
        let level = e.levels[RACHIS_LEVELS..]
            .iter()
            .find(|l| l.deviation * pixels < 0.5)
            .unwrap();
        level.indices.len() / 3
    };
    assert_eq!(selected(150.), 26);
    assert_eq!(selected(10_000.), 5 * 150 + 72);
}

/// The petal's faces in the level seen from close by, the first of five,
/// and in the finest level before it.
fn faces(e: &Element) -> [Vec<[u32; 3]>; 2] {
    let near = &e.indices.as_chunks::<3>().0[..150];
    let far = &e.levels[e.levels.len() - NEAR - 1];
    let far = e.level_indices[far.indices.start as usize..far.indices.end as usize]
        .as_chunks::<3>()
        .0;
    let one = far
        .iter()
        .take_while(|t| t.iter().all(|i| *i < far[0][0] + 13));
    [near.to_vec(), one.copied().collect()]
}

/// The widest turn between two faces that share an edge, in degrees.
fn sharpest(e: &Element, faces: &[[u32; 3]]) -> f64 {
    let mut edges = std::collections::HashMap::new();
    let mut sharpest = 0.0_f64;
    for t in faces {
        let [a, b, c] = t.map(|i| e.positions[i as usize]);
        let n = (b - a).cross(c - a).normalized();
        for k in 0..3 {
            let (i, j) = (t[k], t[(k + 1) % 3]);
            if let Some(m) = edges.insert((i.min(j), i.max(j)), n) {
                sharpest = sharpest.max(n.dot(m).clamp(-1., 1.).acos().to_degrees());
            }
        }
    }
    sharpest
}

/// Seen from close by a petal is one curved sheet: the fold the far levels
/// carry down its middle is gone, and its cleft is as deep as they cut it.
#[test]
fn the_near_petal_has_no_fold() {
    let cherry = crate::presets::by_identity("yoshino-cherry").unwrap().bloom;
    for p in [cherry, yoshino(0.), yoshino(0.15)] {
        let e = element(&p).unwrap();
        let [near, far] = faces(&e);
        let (smooth, folded) = (sharpest(&e, &near), sharpest(&e, &far));
        assert!(
            smooth < 0.5 * folded && smooth < 14.,
            "{smooth} of {folded}"
        );
        let along = |i: u32| f64::from(e.coords[2 * i as usize]);
        let tips = near.iter().flatten().map(|i| along(*i));
        let middle = near
            .iter()
            .flatten()
            .filter(|i| e.coords[2 * **i as usize + 1] == 0.);
        let cleft = tips.fold(0., f64::max) - middle.map(|i| along(*i)).fold(0., f64::max);
        assert!((cleft - p.petal_notch).abs() < 0.02, "cleft {cleft}");
    }
}
