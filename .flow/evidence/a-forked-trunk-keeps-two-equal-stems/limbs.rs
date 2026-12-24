//! The five thickest limbs of one tree: forks, wander, bare length, and where its leaves are.
//! `limbs PRESET SEED [FAMILY.json]` prints one JSON line.
use serde_json::{json, Value};
use std::collections::HashMap;
use telperion_core::{
    math::Vec3,
    params,
    pipeline::{self, Request},
    presets::Preset,
    tree::Node,
};

struct Wood<'a> {
    n: &'a [Node],
    kids: Vec<Vec<usize>>,
    /// Longest way from each node on to a tip.
    reach: Vec<f64>,
}

impl<'a> Wood<'a> {
    fn new(n: &'a [Node]) -> Self {
        let mut kids = vec![vec![]; n.len()];
        let mut reach = vec![0f64; n.len()];
        for i in (1..n.len()).rev() {
            let p = n[i].parent.unwrap() as usize;
            kids[p].push(i);
            reach[p] = reach[p].max(reach[i] + n[i].position.distance(n[p].position));
        }
        Self { n, kids, reach }
    }
    fn thickest(&self, i: usize) -> Option<usize> {
        let by = |a: &usize, b: &usize| self.n[*a].radius.total_cmp(&self.n[*b].radius);
        self.kids[i].iter().copied().max_by(by)
    }
    fn axis(&self, from: usize) -> Vec<usize> {
        let mut out = vec![from];
        while let Some(k) = self.thickest(*out.last().unwrap()) {
            out.push(k);
        }
        out
    }
    /// Radius a set way along the thickest wood from edge `i`; none if it ends before.
    fn along(&self, mut i: usize, way: f64) -> f64 {
        let mut left = way;
        loop {
            left -= self.n[i].position.distance(self.n[self.n[i].parent.unwrap() as usize].position);
            match (left <= 0., self.thickest(i)) {
                (true, _) => return self.n[i].radius,
                (_, Some(k)) => i = k,
                _ => return 0.,
            }
        }
    }
}

fn quantile(v: &[f64], q: f64) -> f64 {
    v.get(((v.len() as f64 - 1.) * q).round() as usize).copied().unwrap_or(1.)
}

/// The share of the leaves that lie in the outer third of the way from the crown's
/// foot to its edge, the edge read in each of 96 directions.
fn outer(leaves: &[Vec3], foot: Vec3) -> f64 {
    let seen: Vec<(usize, f64)> = leaves
        .iter()
        .map(|p| {
            let d = *p - foot;
            let turn = (d.z.atan2(d.x) / std::f64::consts::TAU + 0.5).clamp(0., 0.999);
            let up = (d.y / d.length().max(1e-9) * 0.5 + 0.5).clamp(0., 0.999);
            ((turn * 12.) as usize * 8 + (up * 8.) as usize, d.length())
        })
        .collect();
    let mut by = vec![vec![]; 96];
    seen.iter().for_each(|(c, d)| by[*c].push(*d));
    by.iter_mut().for_each(|v| v.sort_by(f64::total_cmp));
    let edge: Vec<f64> = by.iter().map(|v| quantile(v, 0.98)).collect();
    seen.iter().filter(|(c, d)| *d > edge[*c] * 2. / 3.).count() as f64 / seen.len().max(1) as f64
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let family: Value = a.get(2).map_or(json!({}), |f| {
        serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap()
    });
    let mut f = params::overlay(&Preset::from_id(&a[0]).unwrap().parameters(), &family).unwrap();
    f.skeleton.seed = a[1].parse().unwrap();
    let built = pipeline::build(&f, Request::mesh()).unwrap();
    let tree = &built.skeleton.tree;
    let bare = tree.clothing.unwrap_or(tree.nodes.len());
    let w = Wood::new(&tree.nodes[..bare]);
    let n = w.n;
    let height = n.iter().map(|n| n.position.y).fold(0., f64::max);
    let trunk = w.axis(0);
    // Every axis that leaves the thickest way up, by its thickness 3 % of the height out.
    let mut limbs: Vec<(f64, usize)> = trunk
        .windows(2)
        .flat_map(|e| w.kids[e[0]].iter().copied().filter(move |k| *k != e[1]))
        .map(|k| (w.along(k, 0.03 * height), k))
        .collect();
    limbs.sort_by(|a, b| b.0.total_cmp(&a.0));
    limbs.truncate(5);
    let outs = built.outputs;
    let kept = outs.leaves.unwrap().instances;
    // One side of every blade, by its drawn size.
    let e = outs.element.unwrap();
    let corner = |i: u32| e.positions[i as usize];
    let blade: f64 = e.indices.chunks(3).map(|t| (corner(t[1]) - corner(t[0])).cross(corner(t[2]) - corner(t[0])).length() / 2.).sum();
    let size = |m: [f32; 16]| {
        let c = |k: usize| Vec3::new(m[k].into(), m[k + 1].into(), m[k + 2].into());
        c(0).cross(c(4)).dot(c(8)).abs().powf(2. / 3.)
    };
    let leaf_m2: f64 = (0..kept.len()).map(|i| blade * size(kept.matrix(i))).sum();
    let leaves: Vec<Vec3> = (0..kept.len())
        .map(|i| {
            let m = kept.matrix(i);
            Vec3::new(m[12].into(), m[13].into(), m[14].into())
        })
        .collect();
    // Each leaf's wood is the nearest node; a node stands for the wood below it.
    let cell = |p: Vec3| [p.x, p.y, p.z].map(|v| (v / 0.5).floor() as i32);
    let mut grid: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    (1..n.len()).for_each(|i| grid.entry(cell(n[i].position)).or_default().push(i));
    let near = |p: Vec3| {
        let c = cell(p);
        let mut best = (f64::MAX, 0);
        for k in 0..27 {
            let q = [c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1];
            for &i in grid.get(&q).into_iter().flatten() {
                let d = n[i].position.distance_squared(p);
                best = if d < best.0 { (d, i) } else { best };
            }
        }
        best.1
    };
    let mut held = vec![0u32; n.len()];
    leaves.iter().for_each(|p| held[near(*p)] += 1);
    let mut above = held.clone();
    for i in (1..n.len()).rev() {
        above[n[i].parent.unwrap() as usize] += above[i];
    }
    let read = |&(_, base): &(f64, usize)| {
        let axis = w.axis(base);
        let foot = n[n[base].parent.unwrap() as usize].position;
        let (mut way, mut at, mut forks, mut fork_at) = (0., foot, 0, vec![]);
        let all = above[base];
        // The way from the trunk to every leaf of the limb, along the wood that bears it.
        let mut ways = vec![];
        let mut open = vec![(base, n[base].position.distance(foot))];
        while let Some((i, d)) = open.pop() {
            ways.extend(std::iter::repeat_n(d, held[i] as usize));
            open.extend(w.kids[i].iter().map(|k| (*k, d + n[*k].position.distance(n[i].position))));
        }
        ways.sort_by(f64::total_cmp);
        let length = w.reach[n[base].parent.unwrap() as usize]
            .min(axis.iter().scan(foot, |p, i| {
                let d = n[*i].position.distance(*p);
                *p = n[*i].position;
                Some(d)
            }).sum());
        for (k, &i) in axis.iter().enumerate() {
            way += n[i].position.distance(at);
            at = n[i].position;
            let on = axis.get(k + 1);
            let Some(&j) = on else { break };
            // A real fork: a second axis half as thick a fiftieth of the height on,
            // and at least a twentieth of the height long.
            let main = w.along(j, 0.02 * height);
            let real = |c: &&usize| **c != j && w.along(**c, 0.02 * height) >= 0.5 * main
                && main > 0. && w.reach[**c] >= 0.05 * height;
            let here = w.kids[i].iter().filter(real).count();
            forks += here;
            if here > 0 { fork_at.push(way / length); }
        }
        let lean = { let d = at - foot; d.x.hypot(d.z).atan2(d.y).to_degrees() };
        json!({"forks": forks, "fork_at": fork_at, "wander": way / at.distance(foot).max(1e-9), "first_leaf": quantile(&ways, 0.) / length,
            "leafy": quantile(&ways, 0.05) / length, "length_m": way, "lean": lean, "cm": n[base].radius * 200., "from": foot.y / height, "leaves": all})
    };
    // Thin axes of more than a metre off the trunk and off the inner half of the five limbs.
    let trunk_r = n[*trunk.iter().find(|i| n[**i].position.y > 1.3).unwrap()].radius;
    let thin = |axis: &[usize], far: f64| {
        let (mut way, mut out) = (0., 0);
        for e in axis.windows(2) {
            out += w.kids[e[0]].iter().filter(|k| **k != e[1] && n[**k].radius < 0.1 * trunk_r && w.reach[**k] > 1.).count();
            way += n[e[1]].position.distance(n[e[0]].position);
            if way > far { break }
        }
        out
    };
    let on_trunk = thin(&trunk, f64::MAX);
    let on_limbs: usize = limbs.iter().map(|l| thin(&w.axis(l.1), 0.5 * w.reach[l.1])).sum();
    let strong = trunk.windows(2).flat_map(|e| w.kids[e[0]].iter().filter(move |k| **k != e[1]))
        .filter(|k| w.along(**k, 0.03 * height) >= trunk_r / 3.).count();
    // The ground under the crown's outline: the edge read in 36 directions about its middle.
    let mid = leaves.iter().fold(Vec3::ZERO, |a, p| a + *p) / leaves.len().max(1) as f64;
    let mut round = vec![vec![]; 36];
    for p in &leaves {
        let d = *p - mid;
        round[((d.z.atan2(d.x) / std::f64::consts::TAU + 0.5).clamp(0., 0.999) * 36.) as usize].push(d.x.hypot(d.z));
    }
    let ground: f64 = round.iter_mut().map(|v| { v.sort_by(f64::total_cmp); quantile(v, 0.98).powi(2) * std::f64::consts::PI / 36. }).sum();
    let read: Vec<Value> = limbs.iter().map(read).collect();
    let low = limbs.iter().map(|l| n[n[l.1].parent.unwrap() as usize].position.y).fold(f64::MAX, f64::min);
    let foot = trunk.iter().map(|i| n[*i].position).find(|p| p.y >= low).unwrap_or(Vec3::ZERO);
    let wide = |k: fn(Vec3) -> f64| leaves.iter().map(|p| k(*p)).fold(f64::MIN, f64::max) - leaves.iter().map(|p| k(*p)).fold(f64::MAX, f64::min);
    println!("{}", json!({"height": height, "width": wide(|p| p.x).max(wide(|p| p.z)), "trunk_cm": n[*trunk.iter().find(|i| n[**i].position.y > 1.3).unwrap()].radius * 200.,
        "leaves": leaves.len(), "leaf_m2": leaf_m2, "ground_m2": ground, "lai": leaf_m2 / ground, "blade_cm2": blade * 1e4, "thin_trunk": on_trunk, "thin_limbs": on_limbs, "strong": strong, "outer": outer(&leaves, foot), "limbs": read}));
}
