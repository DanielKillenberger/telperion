use super::*;

/// The triangles a flower of five petals takes at each level, its stalk
/// with it, coarsest first. A far one spends nine on its calyx: without it
/// the crown is up to 8 % too bright.
const FIVE: [usize; 6] = [
    5 * 2 + 15,
    5 * 4 + 15,
    5 * 6 + 15,
    5 * 8 + 21,
    5 * 18 + 66,
    5 * 120 + 66,
];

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

/// Every level's triangles, coarsest first, the rachis's left out.
fn levels(e: &Element) -> Vec<(f64, &[[u32; 3]])> {
    let own = |l: &crate::pipeline::foliage::Level| {
        let at = l.indices.start as usize..l.indices.end as usize;
        (l.deviation, e.level_indices[at].as_chunks::<3>().0)
    };
    e.levels[RACHIS_LEVELS..].iter().map(own).collect()
}

/// The first petal's among `faces`: the flower's first of `petals`.
fn first(e: &Element, petals: f64, faces: &[[u32; 3]]) -> Vec<[u32; 3]> {
    let petal = |t: &&[u32; 3]| t.iter().any(|i| e.coords[2 * *i as usize] > 0.);
    let all: Vec<_> = faces.iter().filter(petal).copied().collect();
    all[..all.len() / petals.ceil() as usize].to_vec()
}

#[test]
fn the_shoulders_recede_to_a_central_cleft_at_every_level() {
    let mut last = -1.;
    for depth in [0., 0.05, 0.15, 0.30, 0.5] {
        let p = yoshino(depth);
        let e = element(&p).unwrap();
        e.validate().unwrap();
        // First petal opens towards +X. Project out the cup and curl.
        let (s, c) = p.open.to_radians().sin_cos_fixed();
        let axis = Vec3::new(s, c, 0.);
        let face = Vec3::new(-c, s, 0.);
        let mut measured = 0.;
        for (deviation, faces) in levels(&e) {
            // The left shoulder, the cleft and the right one.
            let mut peaks = [0.0_f64; 3];
            for tri in first(&e, p.petals, faces) {
                let [a, b, c] = tri.map(|i| e.positions[i as usize]);
                let n = (b - a).cross(c - a).normalized();
                assert!(n.is_finite() && n.dot(face) > 0., "folded at {deviation}");
                for v in [a, b, c] {
                    let side = usize::from(v.z >= 0.) + usize::from(v.z > 0.);
                    peaks[side] = peaks[side].max(v.dot(axis));
                }
            }
            assert!((peaks[0] - peaks[2]).abs() < 1e-8);
            // The cleft's floor is on every level, and where a level leaves
            // its shoulders out or stands wider, its error holds that.
            measured = ((peaks[0] - peaks[1]) / p.petal_length).max(0.);
            let most = depth + deviation / p.petal_length + 1e-6;
            assert!(measured <= most, "{measured} at {deviation}");
        }
        assert!(measured > last);
        last = measured;
    }
}

/// A flower's cost is its own, whatever its cleft, and each level stands no
/// farther off the petal's curve than it says.
#[test]
fn a_level_costs_what_it_did_and_stands_as_near_as_it_says() {
    let shipped = |id| crate::presets::by_identity(id).unwrap().applied().bloom;
    let notched = [0., 0.05, 0.15, 0.30, 0.5].map(yoshino);
    let trees = ["yoshino-cherry", "telperion", "laurelin"].map(shipped);
    for p in notched.into_iter().chain(trees) {
        let e = element(&BloomParams { stamens: 0., ..p }).unwrap();
        let levels = levels(&e);
        // A deep cleft leaves out a level no nearer than a cheaper one.
        let known = |(_, faces): &(f64, &[_])| p.petals != 5. || FIVE.contains(&faces.len());
        assert!(levels.iter().all(known));
        assert!(levels.len() >= 4 || p.petal_notch > 0.2);
        assert!(levels.windows(2).all(|w| w[0].0 > w[1].0));
        let blade = blade(&p);
        let (s, c) = p.open.to_radians().sin_cos_fixed();
        let sheet = petal::sheet(&blade, p.petal_notch);
        // The curve between the sheet's own corners, the last level's error.
        let chord = 0.03 * p.petal_length;
        for (deviation, faces) in levels {
            let petal = first(&e, p.petals, faces);
            for (row, column) in (0..=24).flat_map(|r| (0..=24).map(move |c| (r, c))) {
                let (v, u) = (f64::from(row) / 24., f64::from(column) / 12. - 1.);
                let at = petal::point(&blade, p.petal_notch, v, u).0;
                let at = if row == 0 { sheet.positions[0] } else { at };
                // The first petal's frame, opened toward +X.
                let (along, face) = (Vec3::new(s, c, 0.), Vec3::new(-c, s, 0.));
                let at = along.cross(face) * at.x + along * at.y + face * at.z;
                let off = petal.iter().fold(f64::INFINITY, |least, t| {
                    let [a, b, c] = t.map(|i| e.positions[i as usize]);
                    let off = crate::pipeline::foliage::levels::distance_to_triangle(at, a, b, c);
                    least.min(off)
                });
                assert!(off < deviation + chord, "{off} at {deviation}: {v} {u}");
            }
        }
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
fn a_flower_is_whole_only_from_close_by() {
    // select.wgsl picks the first deviation projecting below half a pixel.
    // Issue 214's six metre tree fills 900 px at 150 px/m.
    let e = element(&yoshino(0.05)).unwrap();
    let selected = |pixels: f64| {
        let levels = levels(&e);
        let level = levels.iter().find(|(off, _)| off * pixels < 0.5);
        level.unwrap().1.len()
    };
    assert_eq!(selected(150.), FIVE[0]);
    assert_eq!(selected(10_000.), FIVE[5]);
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

/// A petal is one curved sheet with no fold down its middle: no two faces
/// of the level seen from close by meet at more than a few degrees.
#[test]
fn the_petal_has_no_fold() {
    let cherry = crate::presets::by_identity("yoshino-cherry").unwrap().bloom;
    for p in [cherry, yoshino(0.), yoshino(0.15)] {
        let e = element(&p).unwrap();
        let turn = sharpest(&e, &first(&e, 5., e.indices.as_chunks::<3>().0));
        assert!(turn < 15., "{turn} degrees");
    }
}
