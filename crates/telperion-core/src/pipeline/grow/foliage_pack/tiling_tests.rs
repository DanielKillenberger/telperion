use super::*;
use crate::{
    presets::Preset,
    tree::{Node, Tree},
};

const AXIS: f64 = 0.02;

fn place(round: f64, lengths: &[f64], count: usize, prefix: f64) -> (Vec<u32>, Instances) {
    specimen(round, lengths, count, prefix, 0., None, false)
}

/// The spruce with a needle shoot long enough, whatever the shipped one's,
/// that its seat moves by more than 10 cm over three years more of needles.
fn spruce() -> crate::presets::Family {
    let mut family = Preset::NorwaySpruce.parameters();
    family.traits.form.twig_reach_m = 0.9;
    family
}

/// How far up the twigs shoot `i` stands and how long it is, before both are
/// rounded and take the shoot's key.
fn seat(sites: &Instances, i: usize) -> (f64, f64) {
    let m = &sites.unquantised[i];
    (m[13].into(), m[5].into())
}

fn specimen(
    round: f64,
    lengths: &[f64],
    count: usize,
    prefix: f64,
    flat: f64,
    years: Option<f64>,
    sun: bool,
) -> (Vec<u32>, Instances) {
    limbs(123..124, round, lengths, count, prefix, flat, years, sun)
}

/// Limbs of so many `keys`, all alike but for their own chance.
#[allow(clippy::too_many_arguments)]
fn limbs(
    keys: std::ops::Range<u64>,
    round: f64,
    lengths: &[f64],
    count: usize,
    prefix: f64,
    flat: f64,
    years: Option<f64>,
    sun: bool,
) -> (Vec<u32>, Instances) {
    let mut traits = spruce().traits.to_traits();
    let axis = if let Some(years) = years {
        traits.leaf_years = years;
        super::super::spray::shootlet_spacing(&traits)
    } else {
        AXIS
    };
    let spray = Element {
        section_roundness: round,
        positions: vec![Vec3::ZERO, Vec3::X * 0.005, Vec3::Y * axis],
        indices: vec![0, 1, 2],
        ..Default::default()
    };
    let area = element_optical_area(&spray) * count as f64;
    let mut tree = Tree {
        nodes: vec![Node::root()],
        ..Default::default()
    };
    let mut spans = vec![];
    for (i, len) in lengths.iter().enumerate() {
        tree.nodes.push(Node {
            parent: Some(i as u32),
            position: tree.nodes[i].position + Vec3::Y * (*len * AXIS),
            ..Node::root()
        });
        spans.push(CarriedSpan {
            pair_retention: 1.,
            node: i as u32 + 1,
            weight: 1.,
        });
    }
    if sun {
        tree.sky_visibility = vec![255; tree.nodes.len()];
    }
    let crown = CarriedCrown {
        traits,
        total_leaf: area,
        scale: 1.,
        senescence: 0.,
        season_leaf_keep: 1.,
        season_leaf_scale: 1.,
        bearers: keys
            .map(|seg_key| CarriedBearer {
                whole: None,
                seg_key,
                node_idx: 0,
                pa: 0.5,
                eff_leaf: area,
                light: if sun { 1. } else { 0.5 },
                sd: [1., 0., 0.],
                spans: spans.clone(),
            })
            .collect(),
    };
    let mut owners = vec![];
    let place = || {
        place_carried_sprays(
            &tree,
            &crown,
            &spray,
            SprayAxis {
                shoot: Shoot::mesh(axis),
                ..Default::default()
            },
            (
                &CanopyParams {
                    spray_flatten: flat,
                    opposite_leaves: 0.,
                    scatter: 0.,
                    size_variation: 0.15,
                    max_instances: 1 << 22,
                    ..Default::default()
                },
                1.,
            ),
            Reference::spanning(-Vec3::Y, Vec3::Y),
            prefix,
            Some(&mut owners),
            None,
            None,
            None,
            None,
        )
    };
    let sites = crate::foliage::recorded(place).unwrap();
    (owners, sites)
}

#[test]
fn round_sprays_stand_on_every_twig_then_by_length_and_reach_the_last_peg() {
    // One shoot each, and the four left over by length: 4.2 and 1.8.
    let lengths = [4.8, 1.2];
    let (owners, sites) = place(1., &lengths, 6, 1.);
    assert_eq!(owners, [1, 1, 1, 1, 2, 2]);
    let seats = [
        (0., 4.8, 0.),
        (0., 4.8, 1. / 3.),
        (0., 4.8, 2. / 3.),
        (0., 4.8, 1.),
        (4.8, 1.2, 0.),
        (4.8, 1.2, 1.),
    ];
    for (i, (from, wood, along)) in seats.into_iter().enumerate() {
        let (start, length) = seat(&sites, i);
        let start = start / AXIS;
        assert!(length > 0.7 && length <= 1.2 + 1e-6);
        assert!((start - from - along * (wood - length)).abs() < 1e-5);
    }
    let (_, thin) = place(1., &lengths, 6, 0.6);
    assert!(thin.len() > 0 && thin.len() < 6);
    for i in 0..thin.len() {
        assert!((0..6).any(|j| thin.matrix(i) == sites.matrix(j)));
    }
}

#[test]
fn fixed_slot_transforms_move_continuously_with_roundness() {
    // Fix the number of slots and their parent so discrete reallocations
    // cannot mask a jump in scale or seating.
    let (_, mut prior) = place(0., &[4.], 4, 1.);
    for step in 1..=100 {
        let (_, next) = place(step as f64 / 100., &[4.], 4, 1.);
        assert_eq!(next.len(), 4);
        for i in 0..4 {
            assert!((prior.position(i) - next.position(i)).length() < 0.04 * 4. * AXIS);
            let scale = |s: &Instances| {
                let m = s.matrix(i);
                Vec3::new(m[4].into(), m[5].into(), m[6].into()).length()
            };
            assert!((scale(&prior) - scale(&next)).abs() < 0.02);
        }
        prior = next;
    }
}

/// The leaf that such a limb draws, in shoots, and that of one of its shoots,
/// each on the mean of many limbs.
fn mean_leaf(many: u64, round: f64, lengths: &[f64], leaf: usize, flat: f64) -> [f64; 2] {
    let (_, sites) = limbs(0..many, round, lengths, leaf, 1., flat, None, false);
    let scales = (0..sites.len()).map(|i| seat(&sites, i).1);
    let drawn = scales.map(|s| s * s).sum::<f64>();
    [drawn / many as f64, drawn / sites.len() as f64]
}

#[test]
fn a_poor_twig_bears_shorter_shoots_before_it_stands_bare() {
    for (leaf, shoots) in [(2, 4), (3, 5), (4, 4), (6, 6)] {
        for key in 0..40 {
            let (_, sites) = limbs(key..key + 1, 1., &[4.], leaf, 1., 0., None, false);
            assert!(
                (shoots..=shoots + 1).contains(&sites.len()),
                "{leaf} shoots' leaf on a twig for four: {}",
                sites.len()
            );
        }
        let [drawn, _] = mean_leaf(80_000, 1., &[4.], leaf, 0.);
        assert!((drawn / leaf as f64 - 1.).abs() < 1e-3, "drawn {drawn}");
    }
}

#[test]
fn shingled_sprays_keep_scale_and_distinct_seats() {
    for len in [4.8, 4.16] {
        let (_, sites) = specimen(1., &[len], 8, 1., 0.95, None, false);
        assert_eq!(sites.len(), 8);
        let mut leaf = 0.;
        for i in 0..8 {
            let (start, scale) = seat(&sites, i);
            let step = (len - scale) * AXIS / 7.;
            assert!(step + 0.00004 >= 0.15 * scale * AXIS);
            assert!((start - step * i as f64).abs() < 0.00004);
            leaf += scale * scale;
        }
        // Eight shoots' leaf, but for each one's own size.
        assert!((leaf / 8. - 1.).abs() < 0.1, "leaf {leaf}");
    }
}

#[test]
fn spruce_leaf_retention_preserves_fixed_bearing_seats() {
    let mut f = spruce();
    f.age = 12.;
    f.skeleton.seed = 42;
    let mut traits = f.traits.to_traits();
    let mut previous: Option<Instances> = None;
    let mut first = 0.;
    for step in 0..=120 {
        let years = 1. + step as f64 / 40.;
        traits.leaf_years = years;
        let spacing = super::super::spray::shootlet_spacing(&traits);
        let (_, sites) = specimen(1., &[48.], 3, 1., 0., Some(years), false);
        // Three shoots' leaf on a long twig is six shorter ones.
        assert_eq!(sites.len(), 6);
        let (base, scale) = seat(&sites, 5);
        assert!((base + spacing * scale - 48. * AXIS).abs() < 0.00015);
        if let Some(prior) = previous {
            for i in 0..6 {
                assert!((prior.position(i) - sites.position(i)).length() < 0.006);
            }
        } else {
            first = base;
        }
        if step == 120 {
            assert!((base - first).abs() > 0.1);
        }
        previous = Some(sites);
    }
    // Integer growth can change twig populations. Compare adjacent builds
    // against the size of the complete evergreen cohort, on the control's
    // growth: which of a young crown's few shoots live turns on its rows.
    f.traits = crate::controls::family(Preset::NorwaySpruce).traits;
    let mut count = |years| {
        f.traits.wood.leaf_years = years;
        crate::mesh::drawn(&f).unwrap().foliage.instances.len()
    };
    let evergreen = count(4.);
    assert!(evergreen > 0);
    for step in 0..=12 {
        let years = 1. + step as f64 / 4.;
        let next = if step == 12 {
            years - 1e-9
        } else {
            years + 1e-9
        };
        assert!(count(years).abs_diff(count(next)) * 20 < evergreen);
    }
}

#[test]
fn a_first_hint_of_roundness_leaves_the_size_alone() {
    // The short span holds its shoot back, and more of them make up for it.
    let mut both = 0;
    for key in 0..40 {
        let grown = |round| limbs(key..key + 1, round, &[4., 0.5], 1, 1., 0., None, true);
        let ((on, flat), (still_on, almost)) = (grown(0.), grown(1e-9));
        assert_eq!(on, still_on);
        both += usize::from(on == [1, 2]);
        for i in 0..on.len() {
            let (flat, almost) = (flat.matrix(i)[5], almost.matrix(i)[5]);
            assert!((flat - almost).abs() < 0.001, "{flat} vs {almost}");
        }
    }
    assert!(both > 10, "both spans bear on {both} limbs of 40");
}

#[test]
fn no_twig_is_too_short_or_too_flat_for_its_whole_leaf() {
    let limbs_of: [&[f64]; 7] = [
        &[0.625],
        &[1.],
        &[0.5],
        &[1.3],
        &[0.75, 1.25],
        &[0.2, 0.3],
        &[0.5, 2.],
    ];
    for lengths in limbs_of {
        for (round, leaf, flat) in [
            (1., 1, 0.),
            (1., 4, 0.),
            // Where a golden turn and an alternate bank once cancelled out.
            (1., 10, 0.8225435020578458),
            (1., 1, 0.9515385400963885),
            (1., 2, 1.),
            (0.5, 2, 1.),
            (0., 2, 1.),
        ] {
            let told = format!("{leaf} shoots' leaf on {lengths:?}, round {round}, flat {flat}");
            let [drawn, mean] = mean_leaf(80_000 / leaf as u64, round, lengths, leaf, flat);
            assert!((drawn / leaf as f64 - 1.).abs() < 0.005, "{told}: {drawn}");
            assert!(
                mean < 1. + 0.15 * 0.15 / 3. + 0.005,
                "{told}: they grew to {mean}"
            );
            for key in 0..20 {
                let (_, sites) = limbs(key..key + 1, round, lengths, leaf, 1., flat, None, false);
                let scales = (0..sites.len()).map(|i| seat(&sites, i).1);
                let most = scales.fold(0., f64::max);
                assert!(most < 1.15 + 0.005, "{told}: one grew to {most}");
                for i in 0..sites.len() {
                    let twin = (0..i).any(|j| sites.matrix(i) == sites.matrix(j));
                    assert!(!twin, "{told}: shoot {i} hides another");
                }
            }
        }
    }
}

#[test]
fn a_pair_of_leaves_is_sized_for_the_twig_it_stands_on() {
    let tree = Tree::default();
    for (pair, count) in [(0., 5), (0.4, 7), (1., 2), (1., 9)] {
        let (unit, one, axis, tile, vary) = (1., 1., 0., 0., 0.);
        let law = limb::Law {
            tree: &tree,
            unit,
            one,
            axis,
            tile,
            vary,
            pair,
        };
        let mut pieces = [0.3, 0.2, 0.5].map(|share| limb::Piece {
            span: None,
            stands: 1.,
            along: [0., 1.],
            weight: 1.,
            wood: share,
            hold: 1.,
            first: 0,
            last: 0,
            bears: 0.,
            from: 0.,
            to: share * count as f64,
        });
        for i in 1..3 {
            pieces[i].from = pieces[i - 1].to;
            pieces[i].to += pieces[i].from;
        }
        law.seat(count as f64, &mut pieces);
        for slot in 0..count {
            let on = &pieces[limb::under(&pieces, law.station(slot, count as f64))];
            assert!((on.first..on.last).contains(&slot), "{slot} of {count}");
        }
    }
}

/// The two leaves of a pair stand at one place on their twig, while the second
/// grows in and whatever their sizes, on blades that are partly round as well.
#[test]
fn a_pair_of_leaves_stands_at_one_place() {
    let foot = Node::root();
    let end = Node {
        parent: Some(0),
        position: Vec3::Y * 0.1,
        ..Node::root()
    };
    let tree = Tree {
        nodes: vec![foot, end],
        ..Default::default()
    };
    for round in [0., 0.05, 0.5, 1.] {
        let blade = Element {
            section_roundness: round,
            positions: vec![Vec3::ZERO, Vec3::X * 0.005, Vec3::Y * 0.02],
            indices: vec![0, 1, 2],
            ..Default::default()
        };
        let one = element_optical_area(&blade);
        let limb = |seg_key| CarriedBearer {
            whole: None,
            seg_key,
            node_idx: 0,
            pa: 0.5,
            eff_leaf: 3.4 * one,
            light: 0.5,
            sd: [1., 0., 0.],
            spans: vec![CarriedSpan {
                pair_retention: 1.,
                node: 1,
                weight: 1.,
            }],
        };
        let crown = CarriedCrown {
            traits: Preset::JapaneseMaple.parameters().traits.to_traits(),
            total_leaf: one,
            scale: 1.,
            senescence: 0.,
            season_leaf_keep: 1.,
            season_leaf_scale: 1.,
            bearers: (0..200).map(limb).collect(),
        };
        let canopy = CanopyParams {
            opposite_leaves: 1.,
            size_variation: 0.15,
            max_instances: 1 << 22,
            ..Default::default()
        };
        let (mut keys, mut laid) = (vec![], vec![]);
        place_carried_sprays(
            &tree,
            &crown,
            &blade,
            SprayAxis::default(),
            (&canopy, 1.),
            Reference::spanning(-Vec3::Y, Vec3::Y),
            1.,
            None,
            None,
            None,
            Some(&mut keys),
            Some(&mut laid),
        )
        .unwrap();
        let at: std::collections::HashMap<_, _> = keys.into_iter().zip(laid).collect();
        let mut pairs = 0;
        for limb in 0..200 {
            let leaf = |slot| at.get(&key_mix(limb, TAG_LEAF, slot, 0));
            for first in [0, 2] {
                if let (Some(a), Some(b)) = (leaf(first), leaf(first + 1)) {
                    let apart = (a[1] - b[1]).abs();
                    assert!(apart < 1e-6, "{round}: a pair stands {apart} m apart");
                    pairs += 1;
                }
            }
        }
        assert!(pairs > 200, "{pairs} pairs");
    }
}
