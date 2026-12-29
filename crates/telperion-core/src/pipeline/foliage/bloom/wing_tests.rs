use super::{element, fruit, tests::assert_closed_skin, BloomParams, Element, Vec3};

fn seed() -> BloomParams {
    BloomParams {
        fruit_set: 1.,
        petal_length: 0.004,
        ovary_expansion: 1.,
        axial_expansion: 1.1,
        ..Default::default()
    }
}

fn skin(p: &BloomParams) -> (Element, Vec<Vec3>) {
    let e = element(p).unwrap();
    let first = first(&e);
    let mut drawn: Vec<_> = e.indices.iter().filter(|i| **i >= first).collect();
    drawn.sort_unstable();
    drawn.dedup();
    let at = drawn.iter().map(|i| e.positions[**i as usize]).collect();
    (e, at)
}

fn first(e: &Element) -> u32 {
    e.coords.chunks_exact(2).position(|c| c[0] == 2.).unwrap() as u32
}

/// The farthest a skin goes along -X, +X, +Y and Z.
fn spans(p: &BloomParams) -> [f64; 4] {
    let (_, at) = skin(p);
    let most = |f: fn(&Vec3) -> f64| at.iter().map(f).fold(f64::MIN, f64::max);
    [
        most(|v| -v.x),
        most(|v| v.x),
        most(|v| v.y),
        most(|v| v.z.abs()),
    ]
}

#[test]
fn a_wing_grows_where_its_rows_put_it() {
    let bare = spans(&seed());
    let r = 0.004;
    let with = |wing_at, wing_spread, wing_asymmetry| {
        let p = BloomParams {
            wing: 5.,
            wing_at,
            wing_spread,
            wing_asymmetry,
            ..seed()
        };
        let grown = spans(&p);
        // It is a blade: no thicker than the fruit was.
        assert!(grown[3] < 1.1 * bare[3], "{grown:?}");
        [0, 1, 2].map(|k| (grown[k] - bare[k]) / r)
    };
    let tip = with(0., 0.35, 0.);
    assert!(tip[2] > 4.5 && tip[0] < 2. && tip[1] < 2., "{tip:?}");
    let sides = with(90., 0.3, 0.);
    assert!(
        sides[2] < 1. && sides[0] > 4.5 && sides[1] > 4.5,
        "{sides:?}"
    );
    let one = with(90., 0.3, 1.);
    assert!(one[0] < 0.2 && one[1] > 4.5, "{one:?}");
    let round = with(0., 1., 0.);
    assert!(round.iter().all(|out| *out > 3.5), "{round:?}");
}

#[test]
fn a_flat_fruit_loses_only_its_thickness() {
    let bare = spans(&seed());
    let flat = spans(&BloomParams {
        ovary_flattening: 0.8,
        ..seed()
    });
    assert!(flat[3] < 0.25 * bare[3] && flat[1] > 0.9 * bare[1] && flat[2] > 0.95 * bare[2]);
}

#[test]
fn a_pod_grows_longer_and_no_wider() {
    let bare = spans(&seed());
    for ovary_elongation in [0.5, 14., 80.] {
        let pod = spans(&BloomParams {
            ovary_elongation,
            ..seed()
        });
        assert!((pod[2] - bare[2] - 0.004 * ovary_elongation).abs() < 0.003);
        assert!([0, 1, 3].iter().all(|k| pod[*k] < 1.05 * bare[*k]));
    }
    // A long one keeps its width along most of it.
    let (_, at) = skin(&BloomParams {
        ovary_elongation: 60.,
        ..seed()
    });
    let wide: Vec<_> = at.iter().filter(|v| v.x.abs() > 0.75 * 0.004).collect();
    let most = wide.iter().map(|v| v.y).fold(0., f64::max);
    let least = wide.iter().map(|v| v.y).fold(1., f64::min);
    assert!(most - least > 0.6 * 60. * 0.004, "{least} {most}");
}

#[test]
fn a_second_part_grows_in_from_nothing_and_the_two_lean_apart() {
    let at = |carpels, carpel_spread| {
        spans(&BloomParams {
            wing: 6.,
            wing_spread: 0.35,
            carpels,
            carpel_spread,
            ..seed()
        })
    };
    let one = at(1., 90.);
    let budding = at(1.0001, 90.);
    assert!(
        (0..4).all(|k| (one[k] - budding[k]).abs() < 1e-5),
        "{one:?} {budding:?}"
    );
    let pair = at(2., 90.);
    // A right angle between them: each goes as far aside as it goes along.
    assert!((pair[0] - pair[1]).abs() < 1e-4 && pair[0] > 0.6 * one[2]);
    assert!(at(2., 180.)[2] < pair[2] && pair[2] < at(2., 0.)[2]);
}

#[test]
fn every_level_of_a_winged_pair_is_closed_and_as_cheap_far_off() {
    let plain = element(&seed()).unwrap();
    let count = |e: &Element| -> Vec<usize> {
        let first = first(e);
        let of = |l: &super::super::Level| {
            let drawn = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
            drawn
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|t| e.coords[2 * t[0] as usize] == 2.)
                .count()
        };
        assert!(first > 0);
        e.levels.iter().map(of).collect()
    };
    for wing_spread in [0.1, 0.35, 1.] {
        for wing_at in [0., 90., 180.] {
            for (carpels, near) in [(1., 528), (1.5, 1056), (2., 1056)] {
                let p = BloomParams {
                    wing: 7.,
                    wing_at,
                    wing_spread,
                    carpels,
                    ovary_flattening: 0.5,
                    ovary_elongation: 3.,
                    ..seed()
                };
                let (e, _) = skin(&p);
                assert_closed_skin(&e, first(&e));
                let all = count(&e);
                assert_eq!(*all.last().unwrap(), near);
                let florets: Vec<_> = all.iter().filter(|n| **n > 0).collect();
                assert_eq!(
                    *florets[0], 8,
                    "the farthest costs what a round fruit's does"
                );
                assert!(florets.len() <= count(&plain).iter().filter(|n| **n > 0).count() + 1);
            }
        }
    }
}

#[test]
fn rows_of_a_wing_that_is_not_there_change_nothing() {
    let p = seed();
    let idle = BloomParams {
        wing_at: 90.,
        wing_spread: 1.,
        wing_asymmetry: 1.,
        carpel_spread: 20.,
        ..p
    };
    assert_eq!(element(&p).unwrap(), element(&idle).unwrap());
    assert_eq!(p.solid(), p.axial_expansion);
    let pair = BloomParams {
        carpels: 2.,
        wing: 9.,
        ..p
    };
    assert_eq!(pair.solid(), 2. * p.solid());
    assert!(fruit::active(&pair));
}

/// Two sides of a sheet on the same corners cancel each other's normals, and
/// the renderer has nothing left to light it by.
#[test]
fn no_corner_of_a_far_pair_faces_both_ways() {
    let (e, _) = skin(&BloomParams {
        wing: 7.5,
        wing_spread: 0.42,
        wing_asymmetry: 0.6,
        ovary_flattening: 0.3,
        carpels: 2.,
        ..seed()
    });
    for level in &e.levels {
        let drawn = &e.level_indices[level.indices.start as usize..level.indices.end as usize];
        let mut facing = std::collections::BTreeMap::new();
        for t in drawn.as_chunks::<3>().0 {
            if e.coords[2 * t[0] as usize] != 2. {
                continue;
            }
            let [a, b, c] = t.map(|i| e.positions[i as usize]);
            let face = (b - a).cross(c - a);
            for i in t {
                let sum = facing.entry(*i).or_insert((Vec3::ZERO, 0.));
                *sum = (sum.0 + face, sum.1 + face.length());
            }
        }
        for (i, (sum, all)) in facing {
            assert!(sum.length() > 1e-3 * all, "corner {i} faces both ways");
        }
    }
}

/// The two keys of a maple hang from one stalk: each begins at its end, and
/// their walls meet above it unless they point apart.
#[test]
fn two_parts_are_joined_at_the_stalk() {
    for carpel_spread in [0., 15., 45., 90., 120., 180.] {
        let winged = |wing_at| [(0.1, wing_at), (0.42, wing_at), (1., wing_at)];
        let winged = [0., 45., 90., 135., 170., 180.]
            .into_iter()
            .flat_map(winged);
        let forms = winged.map(|(spread, at)| (7.5, 0.3, spread, at));
        for (wing, ovary_flattening, wing_spread, wing_at) in forms.chain([(0., 0., 0.4, 0.)]) {
            for carpels in [1.3, 2.] {
                let p = BloomParams {
                    wing,
                    wing_spread,
                    wing_at,
                    wing_asymmetry: 0.6,
                    ovary_flattening,
                    carpels,
                    carpel_spread,
                    ..seed()
                };
                let (e, at) = skin(&p);
                let near = |v: &&Vec3| v.length() < 1e-9;
                let (one, two) = at.split_at(at.len() / 2);
                assert!(one.iter().any(|v| near(&v)) && two.iter().any(|v| near(&v)));
                assert_closed_skin(&e, first(&e));
                if carpel_spread > 90. || carpels < 2. {
                    continue;
                }
                let inner = one.iter().map(|v| v.x).fold(f64::MIN, f64::max);
                let depth = inner / p.petal_length;
                // Wings may pass each other; the seeds only just meet.
                assert!(depth > 0.03, "{carpel_spread}: {depth}");
                assert!(wing > 0. || depth < 0.5, "{carpel_spread}: {depth}");
            }
        }
    }
}

/// The foot stays on its stalk, so a wing there is drawn by the ring beside it;
/// the narrowest one still reaches that far, and so between any two rings.
#[test]
fn the_narrowest_wing_shows_wherever_it_stands() {
    let bare = skin(&seed()).1;
    for step in 0..=72 {
        let wing_at = 2.5 * f64::from(step);
        let p = BloomParams {
            wing: 5.,
            wing_at,
            wing_spread: 0.1,
            ..seed()
        };
        let grown = skin(&p).1;
        let moved = grown.iter().zip(&bare).map(|(a, b)| (*a - *b).length());
        let out = moved.fold(0., f64::max) / (p.wing * p.petal_length);
        assert!(out > 0.3, "at {wing_at} only {out} of the wing shows");
    }
}
