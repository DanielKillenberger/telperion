//! A spruce's trunk among its neighbours, held to what foresters call straight.
use super::crown_tests::crown_stats;
use super::environment_tests::{height, session, traits_of};
use super::rng::{add, dot, norm, scale, sub, unit_or, V3};
use super::{ExternalCanopy, GrowthSession, Traits};
use crate::over_seeds::over_seeds;
use crate::presets::Preset;

/// The most one 0.4 m piece of trunk turns from the last, and the most a
/// piece leans off plumb, in degrees. Both are the host's judgment:
/// no published lean for Norway spruce could be read.
const TURN: f64 = 8.;
const LEAN: f64 = 8.;
/// The most any 4 m of trunk bows off its chord, in cm a metre: the limit of
/// the lowest class, D, for spruce logs of 35 cm and more in the German
/// roundwood agreement (RVR, Merkblatt Fichte/Tanne, 1 July 2023,
/// rvr-deutschland.de; A 1.0, B 1.5, C 2.0, D 3.0).
const SWEEP: f64 = 3.;
/// The trunk is read in pieces this long, and its bow over logs of ten.
const PIECE: f64 = 0.4;
const LOG: usize = 10;

/// The living trunk as it stands, root to a metre under its top, at every
/// `PIECE` along it.
fn trunk(tree: &GrowthSession) -> Vec<V3> {
    let (segs, pose) = (&tree.arena().segs, tree.try_sag().unwrap());
    let living = (0..segs.len()).filter(|&i| segs[i].alive());
    let top = living
        .max_by(|&a, &b| pose.tips[a][2].total_cmp(&pose.tips[b][2]))
        .unwrap();
    let mut path: Vec<V3> = std::iter::successors(Some(top), |&i| {
        let parent = segs[i].parent;
        (parent != u32::MAX).then_some(parent as usize)
    })
    .map(|i| pose.tips[i])
    .collect();
    path.push(pose.bases[0]);
    path.reverse();
    let (mut marks, mut left) = (vec![path[0]], PIECE);
    for shoot in path.windows(2) {
        let way = sub(shoot[1], shoot[0]);
        let length = norm(way);
        while left <= length {
            marks.push(add(shoot[0], scale(way, left / length)));
            left += PIECE;
        }
        left -= length;
    }
    marks.retain(|p| p[2] <= pose.tips[top][2] - 1.);
    marks
}

/// The trunk's sharpest turn and largest lean in degrees, and its largest
/// bow in cm a metre.
fn straightness(trunk: &[V3]) -> [f64; 3] {
    let up = [0., 0., 1.];
    let ways: Vec<V3> = trunk
        .windows(2)
        .map(|w| unit_or(sub(w[1], w[0]), up))
        .collect();
    let apart = |a: V3, b: V3| dot(a, b).clamp(-1., 1.).acos().to_degrees();
    let turn = ways
        .windows(2)
        .map(|w| apart(w[0], w[1]))
        .fold(0., f64::max);
    let lean = ways.iter().map(|&w| apart(w, up)).fold(0., f64::max);
    let mut bow = 0_f64;
    for log in trunk.windows(LOG + 1) {
        let (foot, chord) = (log[0], sub(log[LOG], log[0]));
        let (length, way) = (norm(chord), unit_or(chord, up));
        for &p in log {
            let from = sub(p, foot);
            let off = norm(sub(from, scale(way, dot(from, way))));
            bow = bow.max(100. * off / length);
        }
    }
    [turn, lean, bow]
}

#[test]
fn a_spruce_in_a_stand_keeps_a_straight_trunk() {
    // Two rows, 5 m apart: seeds of the landscape's worst trunks among them.
    let seeds = [10180, 10083, 10043, 10172, 42, 8];
    let at = |i: usize| [5. * (i % 3) as f64, 0., 5. * (i / 3) as f64];
    let mut stand: Vec<_> = seeds
        .iter()
        .map(|&seed| session(traits_of(Preset::NorwaySpruce), seed))
        .collect();
    for year in 1..=45 {
        let crowns: Vec<_> = stand.iter().map(GrowthSession::crown_summary).collect();
        for (i, tree) in stand.iter_mut().enumerate() {
            let others = (0..crowns.len()).filter(|&j| j != i && year > 1);
            tree.set_external_canopies(
                others
                    .map(|j| ExternalCanopy::from_world(at(i), 0., at(j), 0., crowns[j]))
                    .collect(),
            );
            tree.grow_to(year);
        }
    }
    let measured: Vec<_> = seeds
        .iter()
        .zip(&stand)
        .map(|(seed, tree)| (seed, straightness(&trunk(tree))))
        .collect();
    for (seed, [turn, lean, bow]) in &measured {
        assert!(
            *turn <= TURN && *lean <= LEAN && *bow <= SWEEP,
            "seed {seed} turns {turn:.1}°, leans {lean:.1}°, bows {bow:.1} cm/m: {measured:.1?}"
        );
        // A grown trunk is no ruled line either.
        assert!(*turn > 1., "seed {seed} is ruled: {measured:.1?}");
    }
}

/// Nine trees in a planted wood `spacing` metres apart that never ends: the
/// ninth's neighbour is the first again, so each of them stands in the middle.
/// Their mean height, bare share of it and crown width. `first` is the first
/// of their nine seeds.
fn planted(preset: Preset, closeness: f64, spacing: f64, years: u32, first: u64) -> [f64; 3] {
    let mut traits = traits_of(preset);
    traits.neighbour_closeness = closeness;
    let mut wood: Vec<_> = (first..first + 9)
        .map(|seed| session(traits, seed))
        .collect();
    for year in 1..=years {
        let crowns: Vec<_> = wood.iter().map(GrowthSession::crown_summary).collect();
        for (i, tree) in wood.iter_mut().enumerate() {
            let around = (0..9).filter(|&n| n != 4 && year > 1).map(|n| {
                let (dx, dz) = (n % 3, n / 3);
                let other = (i % 3 + dx + 2) % 3 + 3 * ((i / 3 + dz + 2) % 3);
                let at = [spacing * (dx as f64 - 1.), 0., spacing * (dz as f64 - 1.)];
                ExternalCanopy::from_world([0.; 3], 0., at, 0., crowns[other])
            });
            tree.set_external_canopies(around.collect());
            tree.grow_to(year);
        }
    }
    wood.iter().fold([0.; 3], |[h, b, w], tree| {
        let ((bare, wide, _), tall) = (crown_stats(tree), height(tree));
        [h + tall / 9., b + bare / tall / 9., w + wide / 9.]
    })
}

/// Trees planted around it and the wood it grew up in never add up: each ray
/// pays for the darker of the two. In a wood as close as its own a tree is
/// hardly barer for having the parameter. Four woods, 36 trees, answer: of nine
/// alone the bare share differs by 0.01 to 0.09 by chance in a cherry's wood.
#[test]
fn a_planted_wood_and_the_parameters_wood_are_not_counted_twice() {
    for (preset, closeness, spacing) in [
        (Preset::ScotsPine, 0.33, 4.),
        (Preset::SilverBirch, 0.23, 5.),
        (Preset::YoshinoCherry, 0.2, 5.),
    ] {
        let mean = |closeness| {
            [1, 10, 19, 28].into_iter().fold([0.; 3], |sum, first| {
                let wood = planted(preset, closeness, spacing, 40, first);
                [0, 1, 2].map(|k| sum[k] + wood[k] / 4.)
            })
        };
        let (without, with) = (mean(0.), mean(closeness));
        eprintln!("{preset:?}: height, bare, width {without:.2?}, {with:.2?}");
        assert!((with[1] - without[1]).abs() < 0.08, "{preset:?}");
        assert!((with[0] / without[0] - 1.).abs() < 0.15, "{preset:?}");
    }
}

/// A seedling is as small as a cell of the light: the wood it stands in must
/// not bury it. Every species lives through the closest wood.
#[test]
fn a_seedling_lives_in_the_closest_wood() {
    for (_, id, ..) in crate::presets::CATALOGUE {
        let mut traits = traits_of(Preset::from_id(id).unwrap());
        traits.neighbour_closeness = 1.;
        for seed in 1..=8 {
            let mut tree = session(traits, seed);
            tree.grow_to(15);
            let tall = height(&tree);
            let leaf = (0..tree.arena().segs.len()).any(|i| tree.arena().seg_leaf_area(i) > 0.);
            assert!(
                leaf && tall > 1.,
                "{id} {seed}: {tall:.2} m at 15 years, in leaf: {leaf}"
            );
        }
    }
}

/// Neighbours nobody placed have no height: a tree alone grows the same
/// whatever the row says.
#[test]
fn a_tree_alone_has_no_neighbours_height() {
    let tree = |neighbour_height| {
        let alone = Traits {
            neighbour_closeness: 0.,
            neighbour_height,
            ..traits_of(Preset::EuropeanBeech)
        };
        let mut tree = session(alone, 3);
        tree.grow_to(20);
        let segs = &tree.arena().segs;
        segs.iter().map(|s| (s.base, s.tip)).collect::<Vec<_>>()
    };
    let [low, high] = [0., 1.].map(tree);
    assert!(low == high && !low.is_empty());
}

/// Where the wood stands higher the light begins higher: the crown begins
/// further up and stays narrower, in a tree that bears shade as in ones that
/// do not. Of 12 beeches, pines and birches the bare trunk was 1.44 to 1.73
/// times as long and the crown .52 to .79 as wide.
#[test]
fn a_taller_wood_lifts_the_crown_and_draws_it_in() {
    for preset in [
        Preset::EuropeanBeech,
        Preset::ScotsPine,
        Preset::SilverBirch,
    ] {
        let crown = |neighbour_height| {
            let among = Traits {
                neighbour_closeness: 0.7,
                neighbour_height,
                ..traits_of(preset)
            };
            (1..=12).fold([0.; 2], |[bare, wide], seed| {
                let mut tree = session(among, seed);
                tree.grow_to(40);
                let (b, w, _) = crown_stats(&tree);
                [bare + b, wide + w]
            })
        };
        let [low, high] = [0.4, 0.7].map(crown);
        let [bare, wide] = [high[0] / low[0], high[1] / low[1]];
        assert!(bare > 1.2 && wide < 0.9, "{preset:?}: {bare:.2} {wide:.2}");
    }
}

/// The longest stretch of trunk that bears no leafy limb while under a tenth of the leaf hangs below it, as a share of the height:
/// what makes a low tuft stand alone.
fn bare_above_a_tuft(tree: &GrowthSession) -> f64 {
    let (arena, tall) = (tree.arena(), height(tree));
    let segs = &arena.segs;
    let living = (0..segs.len()).filter(|&i| segs[i].alive());
    let mut leaf = vec![0.; segs.len()];
    living.for_each(|i| leaf[i] = arena.seg_leaf_area(i));
    let stem = (0..segs.len()).filter(|&i| segs[i].alive() && segs[i].order == 0);
    let top = stem.max_by(|&a, &b| segs[a].tip[2].total_cmp(&segs[b].tip[2]));
    let mut trunk = vec![false; segs.len()];
    let mut at = top.unwrap() as u32;
    while at != u32::MAX {
        trunk[at as usize] = true;
        at = segs[at as usize].parent;
    }
    let mut limbs = Vec::new();
    for i in (1..segs.len()).rev().filter(|&i| !trunk[i]) {
        let on = segs[i].parent as usize;
        if !trunk[on] {
            leaf[on] += leaf[i];
        } else if leaf[i] > 0. {
            limbs.push((f64::from(segs[i].base[2]) / tall, leaf[i]));
        }
    }
    limbs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let few = 0.1 * limbs.iter().map(|limb| limb.1).sum::<f64>();
    let (mut below, mut longest) = (0., 0f64);
    for pair in limbs.windows(2) {
        below += pair[0].1;
        if below < few {
            longest = longest.max(pair[1].0 - pair[0].0);
        }
    }
    longest
}

/// In a wood nearly as tall as the tree every common limb below its top starved,
/// and one from the first years, that had climbed to the light, was left alone at
/// the foot of nearly every other cherry and Telperion. In a wood half as tall as
/// the tree, as here, it is so on 7 of 48 and 11 of 48. A false red in 25.
#[test]
fn no_tuft_is_left_alone_at_the_foot_of_a_clear_trunk() {
    for (preset, years, worst) in [
        (Preset::YoshinoCherry, 40, 0.3),
        (Preset::Telperion, 80, 0.3),
    ] {
        let gap = |seed: u32| {
            let mut traits = traits_of(preset);
            traits.neighbour_closeness = 0.7;
            let mut tree = session(traits, u64::from(seed));
            tree.grow_to(years);
            bare_above_a_tuft(&tree)
        };
        over_seeds(&format!("{preset:?}'s lone tuft"), 48, 0.1, gap).holds(34, worst);
    }
}
