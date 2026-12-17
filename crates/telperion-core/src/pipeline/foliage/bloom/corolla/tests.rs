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
                        if row > 0 && (row < ROWS || corolla_fusion < 1.) {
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
