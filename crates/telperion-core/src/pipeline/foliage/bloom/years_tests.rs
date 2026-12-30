use super::{fruit, scales_tests::cone, season, years, BloomParams, WoodBloom};
use crate::{
    pipeline::{build, grow, Request},
    presets::Preset,
    tree::{LimbEnd, Tree},
};
use std::collections::BTreeMap;

/// Up to a year, past it, two, past them, and long.
const STAYS: [f64; 6] = [0.5, 1., 1.3, 2., 2.3, 5.];

/// How large the fruit on a limb's end is and how far open, over eight years
/// of `steps`, its flower opening at `opening` of the spread: the limb goes on
/// in year `went`, which none knows before.
fn life(p: &BloomParams, (key, opening): (u64, f64), went: u32, steps: u32) -> Vec<[f64; 3]> {
    let step = |k: u32| {
        let (year, since) = (k / steps, f64::from(k % steps) / f64::from(steps));
        let last = if year >= went { went - 1 } else { u32::MAX };
        let end = LimbEnd {
            node: 0,
            share: 1.,
            key,
            born: 0,
            last,
        };
        years::stay(p, &end, year.into(), since).map_or([0.; 3], |stay| {
            let fruit = fruit::develop(p, (7, opening), (0., Some(stay)), 1.);
            let petals = season(p, 0., opening, Some(stay));
            [fruit.scale, fruit.open * fruit.scale, petals]
        })
    };
    (0..8 * steps).map(step).collect()
}

#[test]
fn fruit_on_a_limb_grows_and_falls_without_a_jump() {
    for persistence in [1.001, 1.3, 1.9, 2., 2.3, 3., 5.] {
        let p = BloomParams {
            persistence,
            fruit_ripening: 0.4,
            fruit_hang: 0.6,
            lasts: 0.2,
            ..cone()
        };
        for key in 0..12 {
            for went in [1, 2, 3, 99] {
                let life = life(&p, (key, 0.), went, 200);
                for (k, w) in life.windows(2).enumerate() {
                    let jump = (0..3).map(|i| (w[1][i] - w[0][i]).abs()).fold(0., f64::max);
                    assert!(jump < 0.16, "{persistence} {key} {went}: {jump} at {k}");
                }
                // It flowers in its first spring and hangs for its own years.
                let hangs = life.iter().position(|s| s[0] == 1.).unwrap();
                let gone = hangs + life[hangs..].iter().position(|s| s[0] == 0.).unwrap();
                let years = gone as f64 / 200.;
                let least = if went == 1 {
                    persistence
                } else {
                    persistence.floor()
                };
                assert!(
                    (least - 0.02..persistence + 0.02).contains(&years),
                    "{years}"
                );
                // A tip that grew no further flowers again, once that is gone.
                let opens = |w: &&[[f64; 3]]| w[0][2] == 0. && w[1][2] > 0.;
                let flowers: Vec<_> = life.windows(2).filter(opens).collect();
                assert!(flowers.iter().all(|w| w[0][0] == 0.));
                assert!(went == 3 || (flowers.len() > 1) == (went == 99));
            }
        }
    }
}

/// A flower that opens late in the season stands in its tree's next year still
/// where the last one's cone does: that one falls by degree all the same.
#[test]
fn a_late_flower_lets_its_last_cone_fall_first() {
    for persistence in [1.3, 2., 2.3, 3.] {
        let p = BloomParams {
            persistence,
            fruit_ripening: 0.6,
            fruit_hang: 0.04,
            lasts: 0.4,
            stagger: 1.,
            ..cone()
        };
        for opening in [0., 0.3, 0.8, 1.] {
            for key in 0..6 {
                for went in [1, 2, 3, 99] {
                    let life = life(&p, (key, opening), went, 4000);
                    for (k, w) in life.windows(2).enumerate() {
                        let jump = (0..3).map(|i| (w[1][i] - w[0][i]).abs()).fold(0., f64::max);
                        assert!(
                            jump < 0.05,
                            "{persistence} {opening} {key} {went}: {jump} at {k}"
                        );
                    }
                    let opens = |w: &&[[f64; 3]]| w[0][2] == 0. && w[1][2] > 0.;
                    let flowers: Vec<_> = life.windows(2).filter(opens).collect();
                    assert!(flowers.iter().all(|w| w[0][0] == 0.));
                }
            }
        }
    }
}

fn pine(age: f64, persistence: f64, since: f64) -> (Tree, BloomParams) {
    let mut f = Preset::ScotsPine.parameters();
    f.age = age;
    f.supernatural.enabled = false;
    f.bloom = BloomParams {
        flowering: 1.,
        florets: 1.,
        rachis: 0.,
        persistence,
        ..cone()
    };
    let request = Request {
        season: Some(f.bloom.opens + since),
        ..Request::drawn()
    };
    (build(&f, request).unwrap().skeleton.tree, f.bloom)
}

fn on_limbs(tree: &Tree) -> BTreeMap<u64, &WoodBloom> {
    let stays = tree.wood_blooms.iter().filter(|b| b.stay.is_some());
    stays.map(|b| (b.key, b)).collect()
}

/// A pine at three ages: a cone keeps its piece of limb, its size and its turn
/// from one year's wood to the next's, when the buds open, and goes when its
/// own time is over.
#[test]
fn a_cone_keeps_its_place_from_year_to_year() {
    for persistence in STAYS {
        let bursts = grow::opening(&cone()) - cone().opens;
        let [end, spring] = [-1e-9, 1e-9].map(|to| (bursts + to).rem_euclid(1.));
        for age in [14., 15.] {
            let (old, p) = pine(age, persistence, end);
            let (new, _) = pine(age + 1., persistence, spring);
            let (was, is) = (on_limbs(&old), on_limbs(&new));
            assert_eq!(persistence > 1., !was.is_empty());
            let grows = |tree: &Tree| -> usize {
                let tips = tree.blooms.iter().map(|b| {
                    let key = tree.nodes[b.node as usize].identity.birth_order();
                    crate::pipeline::foliage::bloom_params::twig_share(p.stay(), key)
                });
                tips.filter(|&share| share > 0.).count()
            };
            assert_eq!(persistence < 2., grows(&new) > 0);
            let mut followed = 0;
            for (key, a) in was {
                let stay = a.stay.unwrap();
                // One in a tip that has darkened since may go early.
                let lit = new.limb_ends.iter().any(|e| e.key == key && e.share == 1.);
                if !lit || a.bloom.share < 1. || stay.age + 0.01 > stay.falls {
                    continue;
                }
                followed += 1;
                let b = is[&key];
                let next = b.stay.unwrap();
                assert!((next.age - stay.age).abs() < 1e-6, "{stay:?} {next:?}");
                let size = |tree: &Tree, b: &WoodBloom| {
                    let mut out = Vec::new();
                    let mut data = Vec::new();
                    let site = Some((b, None));
                    super::inflorescence(tree, &b.bloom, &p, 0., None, &mut out, site, &mut data)
                        .unwrap();
                    let [x, y, z] = [0, 1, 2].map(|i| f64::from(out[0].0[i]));
                    ((x * x + y * y + z * z).sqrt(), data[0])
                };
                let (one, two) = (size(&old, a), size(&new, b));
                assert!((one.0 - two.0).abs() < 1e-6 && one.1 == two.1);
                let piece = |t: &Tree, b: &WoodBloom| t.nodes[b.bloom.node as usize].identity;
                assert_eq!(piece(&old, a), piece(&new, b));
                assert!(
                    a.outward.dot(b.outward) > 0.97,
                    "{:?} {:?}",
                    a.outward,
                    b.outward
                );
                assert!(a.seat.distance(b.seat) < 0.1);
            }
            assert_eq!(
                persistence > 1.,
                followed > 20,
                "{followed} at {persistence}"
            );
        }
    }
}

/// Between one year and two the cones pass from the twigs to the limbs one by
/// one, and a hair past either changes nothing.
#[test]
fn cones_move_to_the_limbs_by_degree() {
    let count = |persistence: f64| {
        let (tree, p) = pine(16., persistence, 0.9);
        let tips = tree
            .blooms
            .iter()
            .map(|b| tree.nodes[b.node as usize].identity.birth_order());
        let twigs = tips
            .filter(|&key| crate::pipeline::foliage::bloom_params::twig_share(p.stay(), key) > 0.)
            .count();
        [twigs as f64, on_limbs(&tree).len() as f64]
    };
    let [all, none] = count(1.);
    let [_, limbs] = count(2.);
    assert_eq!(none, 0.);
    for persistence in [1.05, 1.5, 1.95] {
        let [twigs, some] = count(persistence);
        let share = persistence - 1.;
        assert!(
            (twigs / all - (1. - share)).abs() < 0.08,
            "{twigs} of {all}"
        );
        // Of its two years' wood, all but the first is bare again within the year.
        assert!(some <= share * limbs * 1.2 + 5., "{some} of {limbs}");
    }
    let [twigs, some] = count(2.001);
    assert!(
        twigs == 0. && (some / limbs - 1.).abs() < 0.03,
        "{some} of {limbs}"
    );
}

/// Dead limbs that still stand bear no cones, and move none of the living.
#[test]
fn dead_wood_leaves_the_cones_where_they_are() {
    let grown = |dead: f64| {
        let mut f = Preset::ScotsPine.parameters();
        f.age = 24.;
        f.supernatural.enabled = false;
        f.traits.form.dead_wood_years_per_cm = dead;
        f.bloom = BloomParams {
            flowering: 1.,
            florets: 1.,
            rachis: 0.,
            persistence: 5.,
            ..cone()
        };
        build(&f, Request::drawn()).unwrap().skeleton.tree
    };
    let (bare, dead) = (grown(0.), grown(8.));
    assert!(dead.nodes.iter().filter(|n| n.dead).count() > 20);
    let seats = |tree: &Tree| -> Vec<_> {
        let at = on_limbs(tree).into_iter();
        at.map(|(key, b)| {
            assert!(!tree.nodes[b.bloom.node as usize].dead);
            (key, tree.nodes[b.bloom.node as usize].position, b.stay)
        })
        .collect()
    };
    assert!(seats(&bare).len() > 100);
    assert_eq!(seats(&bare), seats(&dead));
}
