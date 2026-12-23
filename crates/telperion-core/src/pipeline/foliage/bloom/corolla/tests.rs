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
        .enumerate()
        .filter(|(i, (_, c))| c[0] == 1. && e.indices.contains(&(*i as u32)))
        .map(|(_, (v, _))| *v)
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
    let first = e.coords.chunks_exact(2).position(|v| v[0] < 0.).unwrap() - 24;
    for strip in e.positions[first..first + 24].chunks_exact(12) {
        let height = p.petal_length * p.corolla_fusion;
        assert!(strip[..4]
            .iter()
            .all(|v| v.x.hypot(v.z) < 0.22 * radius(&p)));
        assert!((strip[2].y - height).abs() < 1e-8);
        assert!(strip[6].y > height && strip[7].y > height);
        let mid = strip[6].lerp(strip[7], 0.5);
        let tip = strip[10].lerp(strip[11], 0.5);
        let start = strip[2].lerp(strip[3], 0.5);
        assert!(tip.y > mid.y && tip.x < 0.);
        assert!(mid.x < start.lerp(tip, 0.5).x);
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
fn curved_rows_face_the_blade_and_shrink_onto_the_rim() {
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
            let faces = 2 * SIDES * LENGTHS;
            for i in (0..faces).step_by(2) {
                assert!(
                    normal(i).dot(normal(i + 1)) > 0.,
                    "{petals} {corolla_fusion} cell {i}"
                );
                if i >= SIDES * 2 {
                    assert!(normal(i).dot(normal(i + 1 - SIDES * 2)) > 0.);
                }
            }
            let area: f64 = (0..faces).map(|i| normal(i).length() * 0.5).sum();
            assert!(area < 4.0 * p.petal_length * p.petal_width * (1.0 - corolla_fusion));
        }
    }
}

fn study(fusion: f64, redbud: bool) -> BloomParams {
    BloomParams {
        petals: 5.,
        corolla_fusion: fusion,
        bilateral_symmetry: if redbud { 0.95 } else { 1. },
        lower_lip_scale: if redbud { -0.43 } else { 0.72 },
        open: if redbud { 78. } else { 63. },
        petal_length: 0.032,
        petal_widest: 0.62,
        petal_width: if redbud { 0.025 } else { 0.018 },
        petal_cup: if redbud { 0.16 } else { 0.1 },
        petal_curl: 0.12,
        petal_notch: 0.055,
        ..Default::default()
    }
}

// An edge crosses the interior of the other blade. Shared vertices at
// the receptacle or a welded margin are contacts, not penetrations.
fn cuts(a: Vec3, b: Vec3, [p, q, r]: [Vec3; 3]) -> bool {
    let n = (q - p).cross(r - p);
    let u = (a - p).dot(n);
    let v = (b - p).dot(n);
    if u * v >= 0. {
        return false;
    }
    let x = a.lerp(b, u / (u - v));
    [(p, q), (q, r), (r, p)]
        .iter()
        .all(|&(l, h)| (h - l).cross(x - l).dot(n) > 1e-9 * n.length_squared())
}

#[test]
fn neighbouring_lips_never_cut_through_one_another() {
    for redbud in [true, false] {
        for fusion in [0., 0.05, 0.09, 0.25, 0.49, 0.5, 0.75, 0.9, 0.95, 0.99] {
            let e = element(&study(fusion, redbud)).unwrap();
            let first = if fusion == 0. {
                0
            } else {
                (ROWS + 1) * 5 * SIDES + 1
            };
            let petals = e.indices.iter().filter(|i| e.coords[2 * **i as usize] > 0.);
            let last = *petals.max().unwrap() as usize + 1;
            let stride = (last - first) / 5;
            assert_eq!(stride * 5, last - first);
            let mut petals = vec![Vec::new(); 5];
            for tri in e.indices.as_chunks::<3>().0 {
                let i = *tri.iter().max().unwrap() as usize;
                if i >= first && i < last && e.coords[2 * i] > 0. {
                    petals[(i - first) / stride].push(tri.map(|v| e.positions[v as usize]));
                }
            }
            let start = if fusion > 0. {
                (2 * ROWS + 1) * 5 * SIDES
            } else {
                0
            };
            let count = petals.iter().map(Vec::len).sum::<usize>();
            check_curvature(
                &e,
                &e.indices.as_chunks::<3>().0[start..start + count],
                fusion,
            );
            for (j, blade) in petals.iter().enumerate() {
                assert!(!blade.is_empty());
                for (k, other) in petals.iter().enumerate().skip(j + 1) {
                    for &[a, b, c] in blade {
                        for &[p, q, r] in other {
                            for (x, y, z) in [
                                (a, b, [p, q, r]),
                                (b, c, [p, q, r]),
                                (c, a, [p, q, r]),
                                (p, q, [a, b, c]),
                                (q, r, [a, b, c]),
                                (r, p, [a, b, c]),
                            ] {
                                assert!(
                                    !cuts(x, y, z),
                                    "redbud {redbud} fusion {fusion} petals {j} {k}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

fn check_curvature(e: &Element, tris: &[[u32; 3]], fusion: f64) {
    let mut adjacent = std::collections::HashMap::new();
    for tri in tris {
        let [a, b, c] = tri.map(|v| e.positions[v as usize]);
        let face = (b - a).cross(c - a).normalized();
        for k in 0..3 {
            let edge = (tri[k], tri[(k + 1) % 3]);
            if let Some(&other) = adjacent.get(&(edge.1, edge.0)) {
                assert!(face.dot(other) > 0., "fold at {fusion} {edge:?}");
            }
            adjacent.insert(edge, face);
        }
    }
}

#[test]
fn trumpet_has_a_smooth_transition_and_a_sampled_rim() {
    for fusion in [0.74, 0.75, 0.90, 0.95, 0.99, 1.] {
        let p = BloomParams {
            bilateral_symmetry: 0.42,
            open: 54.,
            petal_curl: 0.25,
            lower_lip_scale: 0.28,
            ..study(fusion, false)
        };
        let e = element(&p).unwrap();
        let n = 5 * SIDES;
        let tris = e.indices.as_chunks::<3>().0;
        if fusion == 1. {
            let ring = &e.positions[ROWS * n..(ROWS + 1) * n];
            assert!(ring
                .windows(2)
                .all(|w| w[0].distance(w[1]) < 0.18 * radius(&p)));
            continue;
        }
        check_curvature(
            &e,
            &tris[n * (2 * ROWS + 1)..][..5 * 2 * SIDES * LENGTHS],
            fusion,
        );
        for i in 0..n {
            let a = (ROWS * n + i) as u32;
            let b = (ROWS * n + (i + 1) % n) as u32;
            let normal = |t: [u32; 3]| {
                let [x, y, z] = t.map(|v| e.positions[v as usize]);
                (y - x).cross(z - x).normalized()
            };
            let wall = normal(tris[2 * ((ROWS - 1) * n + i) + 1]);
            let lip = normal(
                *tris[n * (2 * ROWS + 1)..]
                    .iter()
                    .find(|t| t.contains(&a) && t.contains(&b))
                    .unwrap(),
            );
            assert!(
                wall.dot(lip) > 0.90,
                "fusion {fusion} edge {i} dot {}",
                wall.dot(lip)
            );
        }
    }
}

#[test]
fn free_blade_landmarks_survive_the_first_grid_step() {
    for petal_notch in [0., 0.055] {
        let p = BloomParams {
            petal_notch,
            ..Default::default()
        };
        let base = element(&p).unwrap();
        for (corolla_fusion, bilateral_symmetry) in [(0., 1e-5), (1e-5, 0.)] {
            let e = element(&BloomParams {
                corolla_fusion,
                bilateral_symmetry,
                ..p
            })
            .unwrap();
            let petal = petal::sheet(&blade(&p), petal_notch).positions.len();
            for i in 1..petal {
                assert!(
                    e.positions
                        .iter()
                        .any(|v| v.distance(base.positions[i]) < 1e-4 * p.petal_length),
                    "lost landmark {i}"
                );
            }
        }
    }
}
