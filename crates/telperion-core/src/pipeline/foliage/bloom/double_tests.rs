use super::{blade, double, element, BloomParams, Element};
use std::f64::consts::TAU;

fn flower(petals: f64, stamens: f64, petalody: f64) -> BloomParams {
    BloomParams {
        petals,
        stamens,
        petalody,
        stamen_length: 0.006,
        ..Default::default()
    }
}

/// The triangles of every level that draws the flower.
fn costs(e: &Element) -> Vec<usize> {
    let florets = e.levels.iter().filter(|l| l.deviation < 1.);
    florets.map(|l| l.indices.len() / 3).collect()
}

#[test]
fn stamens_become_petals_one_after_another() {
    let far = |share: f64| {
        let e = element(&flower(5., 20., share)).unwrap();
        let area: f64 = (e.indices.as_chunks::<3>().0.iter())
            .map(|t| {
                let [a, b, c] = t.map(|i| e.positions[i as usize]);
                (b - a).cross(c - a).length()
            })
            .sum();
        area
    };
    let steps: Vec<f64> = (0..=40).map(|k| far(k as f64 / 40.)).collect();
    assert!(steps.windows(2).all(|w| w[1] > w[0]), "{steps:?}");
    // No petal comes at once: none adds more than its share of the whole.
    let most = steps.windows(2).map(|w| w[1] - w[0]).fold(0., f64::max);
    assert!(most < 0.08 * (steps[40] - steps[0]), "{most} {steps:?}");
    assert!(
        steps[40] > 2. * steps[0],
        "a double flower is full of petals"
    );
    let whole = element(&flower(5., 0., 1.)).unwrap();
    assert_eq!(whole, element(&flower(5., 0., 0.)).unwrap());
}

#[test]
fn the_inner_rings_are_smaller_and_more_upright() {
    let e = element(&flower(5., 15., 1.)).unwrap();
    // Every petal is one sheet of 73 corners, the first ring's first.
    let tip = |ring: usize| e.positions[73 * 5 * ring + 72 - 4];
    let long = |ring| tip(ring).length();
    let upright = |ring| tip(ring).y / long(ring);
    for ring in 0..3 {
        assert!(long(ring + 1) < long(ring) && upright(ring + 1) > upright(ring));
    }
    assert!(long(3) > 0.006, "and none is shorter than a stamen");
}

/// The fullest double flower costs half again as much as the fullest single
/// one near by, and no more than it far off.
#[test]
fn a_double_flower_is_as_cheap_far_off_as_a_single_one() {
    for corolla_fusion in [0., 0.4] {
        let at = |petalody| BloomParams {
            corolla_fusion,
            fruit_set: 1.,
            ..flower(12., 64., petalody)
        };
        let single = costs(&element(&at(0.)).unwrap());
        for petalody in [0.3, 1.] {
            let double = costs(&element(&at(petalody)).unwrap());
            assert!(2 * double.last().unwrap() <= 3 * single.last().unwrap());
            let far = |k: usize| double[k] <= single[k];
            assert!(
                far(0) && (far(1) || corolla_fusion > 0.),
                "{double:?} beside {single:?}"
            );
        }
    }
}

/// The dearest flower the rows allow: twelve petals, every one of 64 stamens
/// a petal, and a fruit of two parts. Today's largest has one part and none.
/// A fused flower costs more than that by its wall and is held to its own.
#[test]
fn the_fullest_flower_with_a_paired_fruit_keeps_the_budget() {
    let at = |petalody, carpels, corolla_fusion| {
        let p = BloomParams {
            fruit_set: 1.,
            carpels,
            corolla_fusion,
            ..flower(12., 64., petalody)
        };
        *costs(&element(&p).unwrap()).last().unwrap()
    };
    assert_eq!(at(0., 1., 0.), 2198);
    for corolla_fusion in [0., 0.4, 1.] {
        let today = at(0., 1., corolla_fusion);
        for petalody in [0., 0.3, 0.7, 1.] {
            let cost = at(petalody, 2., corolla_fusion);
            assert!(2 * cost <= 3 * today, "{petalody} {corolla_fusion}: {cost}");
        }
    }
}

/// What a level shows from above: the area its petals' corners span.
fn shown(e: &Element, level: usize) -> f64 {
    let florets: Vec<_> = e.levels.iter().filter(|l| l.deviation < 1.).collect();
    let l = &florets[level].indices;
    let drawn = &e.level_indices[l.start as usize..l.end as usize];
    let of = |t: &[u32; 3]| {
        let [a, b, c] = t.map(|i| e.positions[i as usize]);
        (b - a).cross(c - a).length()
    };
    drawn.as_chunks::<3>().0.iter().map(of).sum()
}

/// No level gains or loses a petal at once, wherever a count passes a whole
/// number: a hair more of either row changes what it shows by a hair.
#[test]
fn a_far_flower_fills_by_degree() {
    let hair = 1e-6;
    let mut most = (0., String::new());
    for level in 0..4 {
        for k in 1..20 {
            let share = k as f64 / 20.;
            for petals in [5., 6., 11.] {
                let area = |p: f64, s: f64| shown(&element(&flower(p, 20., s)).unwrap(), level);
                let here = area(petals, share);
                for (what, there) in [
                    ("petalody", area(petals, share + hair)),
                    ("petals", area(petals + hair, share)),
                ] {
                    let step = (there / here - 1.).abs();
                    if step > most.0 {
                        most = (step, format!("{what} {petals} {share} level {level}"));
                    }
                }
            }
        }
    }
    assert!(most.0 < 0.01, "{most:?}");
}

/// Whatever the counts, the inner petals a level draws stand round the whole
/// flower: no gap is twice their even share, and no two lie on each other.
#[test]
fn inner_petals_spread_round_the_flower() {
    let shares = (1..=20).map(|k| k as f64 / 20.);
    let shares: Vec<_> = shares.chain([7500. / 7532., 0.351]).collect();
    for petals in [1., 1.293, 2.4, 5., 5.5, 6., 8., 11.] {
        for stamens in [20., 25., 28., 64.] {
            for &share in &shares {
                let p = flower(petals, stamens, share);
                let mut e = Element::default();
                let drawn = double::append(&p, &blade(&p), &mut e);
                for (level, triangles) in drawn.iter().enumerate() {
                    // One petal is one sheet of 73 corners.
                    let mut tips = std::collections::BTreeMap::new();
                    for i in triangles {
                        let at = e.positions[*i as usize];
                        let sum = tips.entry(i / 73).or_insert(super::Vec3::ZERO);
                        *sum = *sum + at;
                    }
                    let mut round: Vec<_> = tips.values().map(|v| v.z.atan2(v.x)).collect();
                    if round.len() < 3 {
                        continue;
                    }
                    round.sort_by(f64::total_cmp);
                    let even = TAU / round.len() as f64;
                    round.push(round[0] + TAU);
                    for w in round.windows(2) {
                        let gap = (w[1] - w[0]) / even;
                        assert!(
                            (0.3..2.).contains(&gap),
                            "{petals} {stamens} {share} level {level}: {gap}"
                        );
                    }
                }
            }
        }
    }
}
