//! What a photograph shows of a plant's form and a tape does not: how open
//! its crown stands, how far its leaves hang, and into how many nearly equal
//! stems it divides. Measurements only; nothing here says what is right.
use super::{missing, scalar};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use telperion_core::{foliage::Instances, math::Vec3, tree::Tree};

/// The cells along the longer side of the crown its outline is read in.
const CELLS: usize = 32;
/// A stem counts beside the widest from this share of its thickness.
const NEARLY: f64 = 0.5;
/// A stem at the foot this share as thick as the widest is one of a shrub's
/// canes, as somebody counting them sees it.
const CANE: f64 = 0.25;
/// The parts of the height the first fork is looked for in.
const LEVELS: usize = 20;

/// How far a leaf's axis points below level, in degrees; negative where it
/// stands.
pub fn hang(axis: Vec3) -> f64 {
    (-axis.y).clamp(-1., 1.).asin().to_degrees()
}

/// The share of the crown's outline no leaf stands in, seen from two sides.
/// A cell belongs to the outline when leaves stand on both sides of it, or
/// both above and below it.
pub fn open_share(leaves: &Instances) -> Value {
    // A leaf shrunk to nothing closes no gap.
    let drawn = |i: &usize| leaves.reference.scale(leaves.leaves[*i]) > 0.;
    let at: Vec<Vec3> = (0..leaves.len())
        .filter(drawn)
        .map(|i| leaves.position(i))
        .collect();
    let sides = [|p: &Vec3| p.x, |p: &Vec3| p.z];
    let seen: Vec<f64> = sides.iter().filter_map(|side| open(&at, *side)).collect();
    if seen.is_empty() {
        return missing("no crown with a width and a height");
    }
    scalar(seen.iter().sum::<f64>() / seen.len() as f64, "measured")
}

fn open(at: &[Vec3], side: fn(&Vec3) -> f64) -> Option<f64> {
    let ends = |of: &dyn Fn(&Vec3) -> f64| {
        at.iter()
            .map(of)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                (lo.min(v), hi.max(v))
            })
    };
    let (left, right) = ends(&side);
    let (foot, top) = ends(&|p| p.y);
    let cell = (right - left).max(top - foot) / CELLS as f64;
    if !cell.is_finite() || cell <= 0. {
        return None;
    }
    let index = |v: f64, from: f64| (((v - from) / cell) as usize).min(CELLS - 1);
    let mut held = [[false; CELLS]; CELLS];
    for p in at {
        held[index(p.y, foot)][index(side(p), left)] = true;
    }
    let (mut inside, mut empty) = (0usize, 0usize);
    for y in 0..CELLS {
        for x in 0..CELLS {
            let across = held[y][..x].contains(&true) && held[y][x + 1..].contains(&true);
            let along =
                held[..y].iter().any(|row| row[x]) && held[y + 1..].iter().any(|row| row[x]);
            let gap = !held[y][x] && (across || along);
            empty += usize::from(gap);
            inside += usize::from(gap || held[y][x]);
        }
    }
    Some(empty as f64 / inside as f64)
}

/// The nodes whose edge crosses `level` and is at least `share` as thick as
/// the widest there, one an axis: a limb that dips through it twice is one
/// stem.
fn crossing(tree: &Tree, axis: &[usize], level: f64, share: f64) -> Vec<usize> {
    let mut widest = BTreeMap::<usize, (f64, usize)>::new();
    for (i, n) in tree.nodes.iter().enumerate().skip(1) {
        let from = tree.nodes[n.parent.unwrap() as usize].position.y;
        let to = n.position.y;
        if (from <= level) == (to <= level) {
            continue;
        }
        let along = (level - from) / (to - from);
        let radius = n.start_radius + (n.radius - n.start_radius) * along;
        let held = widest.entry(axis[i]).or_insert((radius, i));
        if radius > held.0 {
            *held = (radius, i);
        }
    }
    let most = widest.values().map(|(r, _)| *r).fold(0., f64::max);
    let nearly = |(r, i): &(f64, usize)| (*r >= share * most).then_some(*i);
    widest.values().filter_map(nearly).collect()
}

/// How far the wood that ends in node `i` leans from upright, in degrees,
/// read over its last `reach` metres of height.
fn lean(tree: &Tree, i: usize, reach: f64) -> f64 {
    let end = tree.nodes[i].position;
    let mut from = i;
    while let Some(parent) = tree.nodes[from].parent {
        from = parent as usize;
        if end.y - tree.nodes[from].position.y >= reach {
            break;
        }
    }
    let run = end - tree.nodes[from].position;
    run.x.hypot(run.z).atan2(run.y).to_degrees()
}

/// The nearly equal stems at half the tree's height, with how far they lean
/// on average, those at its foot, all canes there, and the share of the height
/// from which there is more than one, 1 where there never is. `axis` names each node's own axis.
pub fn equal_stems(tree: &Tree, axis: &[usize], ground: f64, height: f64) -> Value {
    let half = crossing(tree, axis, ground + height / 2., NEARLY);
    if half.is_empty() {
        return missing("no stem reaches half the height");
    }
    let foot = |share| crossing(tree, axis, ground + (height / 10.).min(0.3), share).len();
    let leans = half.iter().map(|&i| lean(tree, i, height / 10.));
    let mut v = scalar(half.len(), "measured_proxy");
    v["lean_deg"] = json!(leans.sum::<f64>() / half.len() as f64);
    v["foot"] = json!(foot(NEARLY));
    v["canes"] = json!(foot(CANE));
    let share = |level: usize| level as f64 / LEVELS as f64;
    let parted =
        |level: &usize| crossing(tree, axis, ground + height * share(*level), NEARLY).len() > 1;
    v["from"] = json!(share((1..LEVELS).find(parted).unwrap_or(LEVELS)));
    v
}

/// The parts of the crown a limb's angle is read in, from its foot up.
const THIRDS: [&str; 3] = ["low", "middle", "high"];
/// An axis is a limb from this share of the tree's height in length, or of the
/// longest axis: a tall palm's fronds are short beside its trunk.
const LIMB: f64 = 0.08;
const LONGEST: f64 = 0.5;
/// A limb's angle is read from its foot to this share of its length, so a tip
/// that hangs or turns up does not decide it.
const READ: f64 = 0.6;

/// The sides a limb is looked at from.
const SIDES: usize = 8;

/// How far a limb that runs `out` and `up` stands from upright in a picture of
/// the tree, in degrees: the mean over the sides it is seen from, weighed by
/// the length it is drawn at. A limb that comes towards the eye is drawn steeper
/// than it stands, so one at 55 degrees reads 42, and one that is level stays so.
fn pictured([out, up]: [f64; 2]) -> f64 {
    let sides = (0..SIDES).map(|side| {
        let turn = (side as f64 + 0.5) / SIDES as f64 * std::f64::consts::PI;
        let across = out * turn.cos().abs();
        (across.atan2(up).to_degrees(), across.hypot(up))
    });
    let (sum, weight) = sides.fold((0., 0.), |(s, w), (angle, drawn)| {
        (s + angle * drawn, w + drawn)
    });
    sum / f64::max(weight, f64::MIN_POSITIVE)
}

/// How far the limbs stand from upright in a picture, in degrees, in the lower, middle and
/// upper third of the heights they leave the stem at: 0 is upright, 90 level,
/// more hangs. Longer limbs weigh more. An axis is a limb when it leaves the
/// trunk, or is an equal stem of a fork.
pub fn limb_angle(tree: &Tree, axis: &[usize], order: &[usize], height: f64) -> Value {
    let mut limbs = BTreeMap::<usize, Vec<usize>>::new();
    for i in 1..tree.nodes.len() {
        if axis[i] != 0 && order[i] <= 1 {
            limbs.entry(axis[i]).or_default().push(i);
        }
    }
    let mut read = Vec::new();
    for nodes in limbs.values() {
        let foot = tree.nodes[tree.nodes[nodes[0]].parent.unwrap() as usize].position;
        let mut along = vec![0.];
        for &i in nodes {
            let from = tree.nodes[tree.nodes[i].parent.unwrap() as usize].position;
            along.push(along[along.len() - 1] + (tree.nodes[i].position - from).length());
        }
        let length = along[along.len() - 1];
        let end = (along.iter().skip(1).position(|l| *l >= READ * length)).unwrap_or(0);
        let run = tree.nodes[nodes[end]].position - foot;
        read.push((foot.y, pictured([run.x.hypot(run.z), run.y]), length));
    }
    let longest = read.iter().map(|l| l.2).fold(0., f64::max);
    read.retain(|l| l.2 >= (LIMB * height).min(LONGEST * longest));
    let foot = read.iter().map(|l| l.0).fold(f64::INFINITY, f64::min);
    let top = read.iter().map(|l| l.0).fold(f64::NEG_INFINITY, f64::max);
    if read.is_empty() {
        return missing("no limb leaves the trunk");
    }
    let mut out = json!({"status": "measured_proxy", "limbs": read.len()});
    for (third, name) in THIRDS.iter().enumerate() {
        let within = |l: &&(f64, f64, f64)| {
            let share = if top > foot {
                (l.0 - foot) / (top - foot)
            } else {
                0.
            };
            ((share * 3.) as usize).min(2) == third
        };
        let held: Vec<_> = read.iter().filter(within).collect();
        let weight: f64 = held.iter().map(|l| l.2).sum();
        if weight > 0. {
            let sum: f64 = held.iter().map(|l| l.1 * l.2).sum();
            out[*name] = json!(sum / weight);
        }
    }
    out
}

/// Wood thinner than this, in metres of radius, is a twig.
const TWIG: f64 = 0.006;

/// How far the twigs point below level, in degrees, the longer counting more:
/// a weeping tree's hang near straight down, a poplar's stand up below nothing.
pub fn twig_hang(tree: &Tree) -> Value {
    let twigs = tree.nodes.iter().filter(|n| n.radius < TWIG);
    let runs = twigs.filter_map(|n| Some(n.position - tree.nodes[n.parent? as usize].position));
    let (down, length) = runs.fold((0., 0.), |(d, l), run| (d - run.y, l + run.length()));
    if length <= 0. {
        return missing("no wood as thin as a twig");
    }
    scalar((down / length).asin().to_degrees(), "measured")
}

/// The share of the leaves that may stand below the crown's foot.
const STRAY: f64 = 0.02;

/// The height above `ground` the crown begins at: all but a fiftieth of the
/// leaves stand above it, so one shoot at the trunk's foot is no crown.
pub fn clear_trunk(leaves: &Instances, ground: f64) -> Value {
    let mut at: Vec<f64> = (0..leaves.len()).map(|i| leaves.position(i).y).collect();
    if at.is_empty() {
        return missing("no retained foliage");
    }
    let nth = (at.len() as f64 * STRAY) as usize;
    let (_, y, _) = at.select_nth_unstable_by(nth, f64::total_cmp);
    scalar((*y - ground).max(0.), "measured")
}
