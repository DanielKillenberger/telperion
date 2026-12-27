//! What makes a crown the crown it is, in numbers: how the tree forks, how its
//! limbs are set and spaced, their angles, and how the crown is filled. Two
//! trees are as alike as these are near (apps/studio/explore/likeness.ts).
use serde_json::{json, Value};
use std::collections::HashMap;
use telperion_core::{
    foliage::Instances,
    math::Vec3,
    tree::{NodeKind, Tree},
};

const SLICES: usize = 6;

fn ln(v: f64) -> f64 {
    v.max(1e-3).ln()
}
fn mean(v: &[f64]) -> f64 {
    if v.is_empty() {
        0.
    } else {
        v.iter().sum::<f64>() / v.len() as f64
    }
}
fn sd(v: &[f64]) -> f64 {
    let m = mean(v);
    mean(&v.iter().map(|x| (x - m).powi(2)).collect::<Vec<_>>()).sqrt()
}
fn quantile(v: &mut [f64], q: f64) -> f64 {
    if v.is_empty() {
        return 0.;
    }
    v.sort_by(f64::total_cmp);
    v[((v.len() - 1) as f64 * q).round() as usize]
}
fn elevation(run: Vec3) -> f64 {
    run.y.atan2(run.x.hypot(run.z)).to_degrees()
}

struct Axis {
    nodes: Vec<usize>,
    order: usize,
    length: f64,
}

pub fn read(tree: &Tree, leaves: &Instances, height: f64, leaf_area: f64) -> Value {
    let n = tree.nodes.len();
    let ground = tree.nodes[0].position.y;
    let at = |i: usize| tree.nodes[i].position;
    let parent = |i: usize| tree.nodes[i].parent.unwrap() as usize;
    // Axes: at a fork the thickest child carries its parent's axis on.
    let wood: Vec<bool> = tree
        .nodes
        .iter()
        .map(|n| n.kind == NodeKind::Structural)
        .collect();
    let mut dominant = vec![usize::MAX; n];
    let mut stout: f64 = 0.;
    for i in (1..n).filter(|&i| wood[i]) {
        let r = tree.nodes[i].start_radius;
        stout = stout.max(r);
        let d = &mut dominant[parent(i)];
        if *d == usize::MAX || r > tree.nodes[*d].start_radius {
            *d = i;
        }
    }
    let mut axis = vec![usize::MAX; n];
    let mut axes = vec![Axis {
        nodes: vec![0],
        order: 0,
        length: 0.,
    }];
    axis[0] = 0;
    let mut forks = Vec::new();
    for i in (1..n).filter(|&i| wood[i]) {
        let p = parent(i);
        if axis[p] == usize::MAX {
            continue;
        }
        if dominant[p] == i {
            axis[i] = axis[p];
        } else {
            axis[i] = axes.len();
            axes.push(Axis {
                nodes: vec![p],
                order: axes[axis[p]].order + 1,
                length: 0.,
            });
            let main = tree.nodes[dominant[p]].start_radius;
            if main > 0.12 * stout {
                forks.push((tree.nodes[i].start_radius / main, main));
            }
        }
        axes[axis[i]].nodes.push(i);
        axes[axis[i]].length += (at(i) - at(p)).length();
    }
    let crossing = |share: f64| {
        let level = ground + height * share;
        (1..n)
            .filter(|&i| wood[i] && (at(parent(i)).y <= level) != (at(i).y <= level))
            .map(|i| tree.nodes[i].start_radius)
            .collect::<Vec<_>>()
    };
    // Among how many stems a level shares its wood.
    let stems = |share: f64| {
        let areas: Vec<f64> = crossing(share).iter().map(|r| r * r).collect();
        let square: f64 = areas.iter().map(|a| a * a).sum();
        if square > 0. {
            areas.iter().sum::<f64>().powi(2) / square
        } else {
            1.
        }
    };
    let weight: f64 = forks.iter().map(|f| f.1).sum();
    let even = forks.iter().map(|f| f.0 * f.1).sum::<f64>() / weight.max(1e-9);
    let bend = |a: &Axis| {
        let chord = (at(*a.nodes.last().unwrap()) - at(a.nodes[0])).length();
        (a.length / chord.max(1e-6)).min(3.) - 1.
    };
    // Limbs: what springs from the stem and is long enough to be seen as one.
    let limbs: Vec<&Axis> = axes
        .iter()
        .filter(|a| a.order == 1 && a.length > 0.07 * height)
        .collect();
    let part = |a: &Axis, from: f64, to: f64| {
        let m = a.nodes.len() - 1;
        let i = ((m as f64 * from).floor() as usize).min(m);
        let j = ((m as f64 * to).ceil() as usize).min(m);
        elevation(at(a.nodes[j]) - at(a.nodes[i]))
    };
    let angles = |of: &[&Axis], from: f64, to: f64| -> Vec<f64> {
        of.iter().map(|a| part(a, from, to)).collect()
    };
    let (base, tip) = (angles(&limbs, 0., 0.25), angles(&limbs, 0.7, 1.));
    let whole = angles(&limbs, 0., 1.);
    let foot = |a: &Axis| (at(a.nodes[0]).y - ground) / height;
    let mut set: Vec<f64> = limbs.iter().map(|a| foot(a)).collect();
    set.sort_by(f64::total_cmp);
    let gaps: Vec<f64> = set.windows(2).map(|w| w[1] - w[0]).collect();
    let uneven = if gaps.len() > 2 {
        sd(&gaps) / mean(&gaps).max(1e-6)
    } else {
        0.
    };
    let reach = |lo: f64, hi: f64| {
        let within = |a: &&&Axis| foot(a) >= lo && foot(a) < hi;
        mean(
            &limbs
                .iter()
                .filter(within)
                .map(|a| a.length / height)
                .collect::<Vec<_>>(),
        )
    };
    let strength: f64 = limbs.iter().map(|a| a.length.powi(2)).sum();
    let bearing = if strength > 0. {
        limbs
            .iter()
            .map(|a| a.length.powi(2) * foot(a))
            .sum::<f64>()
            / strength
    } else {
        1.
    };
    let twigs: Vec<&Axis> = axes
        .iter()
        .filter(|a| a.order >= 2 && a.length > 0.02 * height)
        .collect();
    let twig = angles(&twigs, 0., 1.);
    let run: f64 = axes.iter().map(|a| a.length).sum();
    let order = axes.iter().map(|a| a.length * a.order as f64).sum::<f64>() / run.max(1e-6);
    let bends: Vec<f64> = limbs.iter().map(|a| bend(a)).collect();

    // The crown, from where its leaves stand.
    let step = (leaves.len() / 60_000).max(1);
    let spots: Vec<Vec3> = (0..leaves.len())
        .step_by(step)
        .filter(|&i| leaves.reference.scale(leaves.leaves[i]) > 0.)
        .map(|i| leaves.position(i))
        .collect();
    let rise = |p: &Vec3| (p.y - ground) / height;
    let mut up: Vec<f64> = spots.iter().map(rise).collect();
    let low = quantile(&mut up, 0.05);
    let mid = quantile(&mut up, 0.5);
    let high = quantile(&mut up, 0.95);
    let cx = mean(&spots.iter().map(|p| p.x).collect::<Vec<_>>());
    let cz = mean(&spots.iter().map(|p| p.z).collect::<Vec<_>>());
    let far = |p: &Vec3| (p.x - cx).hypot(p.z - cz);
    let radius = quantile(&mut spots.iter().map(far).collect::<Vec<_>>(), 0.95).max(1e-3);
    let (mut outline, mut shell) = (vec![], vec![]);
    for s in 0..SLICES {
        let edge = |s: usize| low + (high - low) * s as f64 / SLICES as f64;
        let mut v: Vec<f64> = spots
            .iter()
            .filter(|p| rise(p) >= edge(s) && rise(p) <= edge(s + 1))
            .map(far)
            .collect();
        let rim = quantile(&mut v, 0.92);
        outline.push(rim / radius);
        if rim > 0. {
            shell.push(quantile(&mut v, 0.5) / rim);
        }
    }
    // Clumps: how much of the crown's own room holds leaves at all.
    let tall = height * (high - low);
    let cell = ((2. * radius).max(tall) / 14.).max(1e-3);
    let mut held = HashMap::<(i32, i32, i32), usize>::new();
    for p in &spots {
        let index = |v: f64| (v / cell).floor() as i32;
        *held
            .entry((index(p.x), index(p.y), index(p.z)))
            .or_default() += 1;
    }
    let slab = std::f64::consts::PI * radius * radius * tall / SLICES as f64;
    let room: f64 = outline.iter().map(|o| o * o * slab).sum();
    let filled = (held.len() as f64 * cell.powi(3) / room.max(1e-6)).min(3.);
    let counts: Vec<f64> = held.values().map(|&c| c as f64).collect();
    let clump = sd(&counts) / mean(&counts).max(1e-6);
    let girth = 2. * crossing(0.06).into_iter().fold(0., f64::max);
    let main = &axes[0];
    json!({
        "size": [ln(height), ln(2. * radius / height), ln(girth / height)],
        "fork": [ln(stems(0.12)), ln(stems(0.3)), ln(stems(0.5)), ln(stems(0.7)), even, bend(main),
            elevation(at(*main.nodes.last().unwrap()) - at(0))],
        "limb": [ln(limbs.len() as f64 + 1.), uneven, reach(0., 0.35), reach(0.35, 0.65), reach(0.65, 1.01),
            bearing, set.first().copied().unwrap_or(1.), order, ln(run / height), mean(&bends)],
        "angle": [mean(&base), mean(&tip), mean(&whole), sd(&whole), mean(&twig), sd(&twig)],
        "crown": [low, mid, outline[0], outline[1], outline[2], outline[3], outline[4], outline[5],
            mean(&shell), ln(filled), clump, cx.hypot(cz) / radius,
            ln(leaf_area / (std::f64::consts::PI * radius * radius))],
    })
}
