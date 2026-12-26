//! A spruce's trunk among its neighbours, held to what foresters call straight.
use super::environment_tests::{session, traits_of};
use super::rng::{add, dot, norm, scale, sub, unit_or, V3};
use super::{ExternalCanopy, GrowthSession};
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
