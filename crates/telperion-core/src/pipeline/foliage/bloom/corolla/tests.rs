use super::*;

const WALK: [f64; 6] = [0., 0.05, 0.25, 0.5, 0.75, 1.];

#[test]
fn welded_edges_have_opposite_uses_and_a_single_coordinate() {
    for petals in [1., 2., 4.999, 5., 5.001, 5.5, 12.] {
        let n = petals as usize;
        let n = (n + usize::from(petals > n as f64)) * SIDES;
        for corolla_fusion in WALK.into_iter().skip(1) {
            for bilateral_symmetry in WALK {
                let p = BloomParams {
                    corolla_fusion,
                    bilateral_symmetry,
                    petals,
                    lower_lip_scale: 0.8,
                    petal_notch: 0.14,
                    stamens: 2.,
                    ..Default::default()
                };
                let e = element(&p).unwrap();
                e.validate().unwrap();
                let mut edges = std::collections::HashMap::new();
                for t in e.indices.as_chunks::<3>().0 {
                    for [a, b] in [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]] {
                        *edges.entry((a as usize, b as usize)).or_insert(0) += 1;
                    }
                }
                for row in 0..=ROWS {
                    for side in 0..n {
                        let i = row * n + side;
                        let j = row * n + (side + 1) % n;
                        let both = |a, b| {
                            assert_eq!(edges.get(&(a, b)), Some(&1));
                            assert_eq!(edges.get(&(b, a)), Some(&1));
                        };
                        if row < ROWS {
                            both(i, i + n);
                        }
                        if row < ROWS || corolla_fusion < 1. {
                            both(i, j);
                        }
                        let t = corolla_fusion * row as f64 / ROWS as f64;
                        assert_eq!(e.coords[2 * i], t as f32);
                        if side % SIDES == 0 {
                            assert_eq!(e.coords[2 * i + 1], 1.);
                        }
                    }
                }
                for tri in e.indices.as_chunks::<3>().0.iter().take(2 * n * ROWS) {
                    let [a, b, c] = tri.map(|i| e.positions[i as usize]);
                    assert!((b - a).cross(c - a).dot(Vec3::new(a.x, 0., a.z)) < 0.);
                }
            }
        }
    }
}

#[test]
fn lip_emphasis_is_dormant_until_the_flower_becomes_bilateral() {
    for corolla_fusion in WALK {
        let p = BloomParams {
            corolla_fusion,
            ..Default::default()
        };
        let e = element(&p).unwrap();
        for lower_lip_scale in [-0.5, 1.5] {
            let q = BloomParams {
                lower_lip_scale,
                ..p
            };
            let same = element(&q).unwrap();
            assert_eq!(same.positions, e.positions);
            assert_eq!(same.level_indices, e.level_indices);
            assert_eq!(same.coords, e.coords);
        }
    }
}

#[test]
fn two_upright_lobes_three_spreading_and_a_longer_centre() {
    let p = BloomParams {
        corolla_fusion: 0.5,
        bilateral_symmetry: 1.,
        lower_lip_scale: 0.8,
        ..Default::default()
    };
    let e = element(&p).unwrap();
    let tips: Vec<_> = e
        .positions
        .iter()
        .zip(e.coords.chunks_exact(2))
        .filter(|(_, c)| c[0] == 1.)
        .map(|(v, _)| *v)
        .collect();
    assert_eq!(tips.len(), 5);
    assert!(tips[2].y > tips[1].y && tips[3].y > tips[4].y);
    assert!(tips[0].y < tips[1].y && tips[0].x > tips[1].length());
    assert_eq!(tips[2].y, tips[3].y);
    assert_eq!(tips[1].z, -tips[4].z);
}

#[test]
fn raising_fusion_keeps_tips_continuous_at_both_ends() {
    let p = BloomParams {
        bilateral_symmetry: 0.7,
        lower_lip_scale: 0.5,
        stamens: 2.,
        ..Default::default()
    };
    let mut last = None;
    for k in 0..=256 {
        let e = element(&BloomParams {
            corolla_fusion: k as f64 / 256.,
            ..p
        })
        .unwrap();
        let tip = e
            .positions
            .iter()
            .zip(e.coords.chunks_exact(2))
            .find(|(_, c)| *c == [1., 0.])
            .unwrap()
            .0;
        if let Some(before) = last {
            assert!(tip.distance(before) < 0.02 * p.petal_length, "step {k}");
        }
        last = Some(*tip);
    }
}

#[test]
fn filament_bends_inside_the_throat_then_emerges() {
    let p = BloomParams {
        corolla_fusion: 0.6,
        bilateral_symmetry: 1.,
        stamens: 2.,
        stamen_length: 0.016,
        open: 90.,
        ..Default::default()
    };
    let e = element(&p).unwrap();
    let first = e.coords.chunks_exact(2).position(|v| v[0] < 0.).unwrap() - 16;
    for strip in e.positions[first..first + 16].chunks_exact(8) {
        let height = p.petal_length * p.corolla_fusion;
        assert!(strip[..4]
            .iter()
            .all(|v| v.x.hypot(v.z) < 0.22 * radius(&p)));
        assert!((strip[2].y - height).abs() < 1e-8);
        assert!(strip[6].y > height && strip[7].y > height);
        assert!(strip[6].x + strip[7].x < 0.0);
    }
}

#[test]
fn both_sides_of_a_fractional_petals_birth_keep_valid_levels() {
    for petals in [1.00001, 2.99999, 3.00001, 5.00001, 11.99999] {
        for corolla_fusion in [1e-6, 0.049, 0.05, 0.051, 0.99, 0.99999, 1.] {
            let p = BloomParams {
                petals,
                corolla_fusion,
                bilateral_symmetry: 1.,
                stamens: 2.,
                lower_lip_scale: -0.5,
                ..Default::default()
            };
            element(&p).unwrap_or_else(|err| panic!("{petals} {corolla_fusion}: {err:?}"));
        }
    }
}

#[test]
fn packed_connectors_notches_and_filament_ends_remain_valid() {
    for (corolla_fusion, petal_width, petal_length) in [
        (1e-9, 0.009, 0.012),
        (1e-5, 1e-4, 1.0),
        (0.04995, 0.001, 0.012),
        (0.049989, 0.009, 0.012),
        (0.99999, 0.009, 0.012),
        (0.666666666, 0.009, 0.012),
    ] {
        let p = BloomParams {
            petal_length,
            petal_width,
            corolla_fusion,
            petal_notch: 0.01,
            stamens: 2.,
            stamen_length: 0.008,
            ..Default::default()
        };
        for open in [p.open, 0.] {
            element(&BloomParams { open, ..p })
                .unwrap_or_else(|err| panic!("{corolla_fusion} {open}: {err:?}"));
        }
    }
}

#[test]
fn rim_fans_face_the_blade_and_shrink_onto_the_rim() {
    for petals in [4., 5.] {
        for corolla_fusion in [0.85, 0.9, 0.9999] {
            let p = BloomParams {
                petals,
                corolla_fusion,
                ..Default::default()
            };
            let n = petals as usize * SIDES;
            let e = element(&p).unwrap();
            let tris = &e.indices.as_chunks::<3>().0[n * (2 * ROWS + 1)..];
            let normal = |i: usize| {
                let [a, b, c] = tris[i].map(|v| e.positions[v as usize]);
                (b - a).cross(c - a)
            };
            assert!(normal(1).dot(normal(4)) > 0., "{petals} {corolla_fusion}");
            assert!(normal(2).dot(normal(5)) > 0.);
            let area: f64 = (0..16).map(|i| normal(i).length() * 0.5).sum();
            assert!(area < 4.0 * p.petal_length * p.petal_width * (1.0 - corolla_fusion));
        }
    }
}
