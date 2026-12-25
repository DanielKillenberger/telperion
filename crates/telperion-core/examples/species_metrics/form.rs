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

/// The nodes whose edge crosses `level` and is nearly as thick as the
/// widest there, one an axis: a limb that dips through it twice is one stem.
fn crossing(tree: &Tree, axis: &[usize], level: f64) -> Vec<usize> {
    let mut widest = BTreeMap::<usize, (f64, usize)>::new();
    for (i, n) in tree.nodes.iter().enumerate().skip(1) {
        let from = tree.nodes[n.parent.unwrap() as usize].position.y;
        let to = n.position.y;
        if (from <= level) == (to <= level) {
            continue;
        }
        let share = (level - from) / (to - from);
        let radius = n.start_radius + (n.radius - n.start_radius) * share;
        let held = widest.entry(axis[i]).or_insert((radius, i));
        if radius > held.0 {
            *held = (radius, i);
        }
    }
    let most = widest.values().map(|(r, _)| *r).fold(0., f64::max);
    let nearly = |(r, i): &(f64, usize)| (*r >= NEARLY * most).then_some(*i);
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
/// on average, those at its foot, and the share of the height from which there
/// is more than one, 1 where there never is. `axis` names each node's own axis.
pub fn equal_stems(tree: &Tree, axis: &[usize], ground: f64, height: f64) -> Value {
    let half = crossing(tree, axis, ground + height / 2.);
    if half.is_empty() {
        return missing("no stem reaches half the height");
    }
    let foot = crossing(tree, axis, ground + (height / 10.).min(0.3));
    let leans = half.iter().map(|&i| lean(tree, i, height / 10.));
    let mut v = scalar(half.len(), "measured_proxy");
    v["lean_deg"] = json!(leans.sum::<f64>() / half.len() as f64);
    v["foot"] = json!(foot.len());
    let share = |level: usize| level as f64 / LEVELS as f64;
    let parted = |level: &usize| crossing(tree, axis, ground + height * share(*level)).len() > 1;
    v["from"] = json!(share((1..LEVELS).find(parted).unwrap_or(LEVELS)));
    v
}
