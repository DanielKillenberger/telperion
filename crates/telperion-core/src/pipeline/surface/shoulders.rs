//! A local outward shift plus the same gain in radius raises one side
//! of a section while leaving the opposite wall in place. Both sweep
//! executors receive ordinary rings, with the original bark distances.
use super::{
    paths::{Paths, Run},
    Sample,
};
use crate::{
    math::{smoothstep, Transcendental, Vec3},
    tree::Tree,
};

#[derive(Default, Clone, Copy)]
pub(super) struct Relief {
    shift: Vec3,
    gain: f64,
}

fn weight(tree: &Tree, node: usize) -> f64 {
    f64::from(tree.tissue.get(node).copied().unwrap_or_default())
        * smoothstep(0.035, 0.105, tree.nodes[node].radius)
}

/// Compact C² bump. Two shallower satellite depressions crease the
/// skin where the callus meets the surrounding bark.
fn bump(x: f64) -> f64 {
    let q = (1. - x * x).max(0.);
    q * q * q
}

struct Site {
    at: usize,
    direction: Vec3,
    height: f64,
    span: f64,
    fold: f64,
}

impl Site {
    fn spread(&self, tree: &Tree, path: &[usize], out: &mut [Relief]) {
        let i = self.at;
        let pos = |k: usize| tree.nodes[path[k]].position;
        let axis = (pos((i + 1).min(path.len() - 1)) - pos(i - 1)).normalized();
        let outward = self.direction - axis * self.direction.dot(axis);
        let radial = outward.normalized();
        let mut add = |k: usize, x: f64| {
            let amount = self.height * (bump(x) - self.fold * bump((x.abs() - 0.79) * 3.0));
            let delta = &mut out[path[k]];
            delta.gain += amount;
            delta.shift += radial * amount;
        };
        add(i, 0.);
        let mut d = 0.;
        for j in (1..i).rev() {
            d += pos(j).distance(pos(j + 1));
            if d >= 1.1 * self.span {
                break;
            }
            add(j, d / self.span);
        }
        d = 0.;
        for j in i + 1..path.len() {
            d += pos(j).distance(pos(j - 1));
            if d >= 1.1 * self.span {
                break;
            }
            add(j, d / self.span);
        }
    }
}

/// Accumulate once per tree so every child reads the same parent offset.
pub(super) fn prepare(tree: &Tree, paths: &Paths) -> Vec<Relief> {
    let mut out = vec![Relief::default(); tree.nodes.len()];
    for run in &paths.runs {
        let path = &paths.nodes[run.start..run.end];
        if !run.trunk {
            let node = path[0];
            let w = weight(tree, node);
            let first = &tree.nodes[path[1]];
            let r = tree.nodes[node].radius;
            let b = first.start_radius;
            if w > 0. && b > 0. && run.socket > paths.runs[run.parent].start {
                let parent = &paths.runs[run.parent];
                let branch = Site {
                    at: run.socket - parent.start,
                    direction: first.position - tree.nodes[node].position,
                    height: 0.48 * w * b * smoothstep(0.02, 0.11, b / r),
                    span: 1.35 * r + 2.2 * b,
                    fold: 0.,
                };
                branch.spread(tree, &paths.nodes[parent.start..parent.end], &mut out);
            }
        }
        for (i, &node) in path.iter().enumerate().skip(1) {
            let w = weight(tree, node);
            if w <= 0. {
                continue;
            }
            let r = tree.nodes[node].radius;
            let start = tree.callus.partition_point(|s| (s.node as usize) < node);
            for c in tree.callus[start..]
                .iter()
                .take_while(|s| s.node as usize == node)
            {
                let size = (c.radius / r).sqrt();
                Site {
                    at: i,
                    direction: c.direction,
                    height: 0.16 * w * c.healing * r * size,
                    span: r * (1.25 + size),
                    fold: 0.065,
                }
                .spread(tree, path, &mut out);
            }
        }
    }
    for (i, d) in out.iter_mut().enumerate() {
        let r = tree.nodes[i].radius;
        if r <= 0. || paths.pinned.get(i) == Some(&true) {
            *d = Relief::default();
        } else {
            // The ground stool already carries the merged bases of
            // reiterations. Fade the added tissue out inside the stool.
            let above = (tree.nodes[i].position.y - tree.nodes[0].position.y) / r;
            let factor =
                smoothstep(0.85, 2.15, above) / (1. + (d.gain / (0.30 * r)).powi(2)).sqrt();
            d.gain *= factor;
            d.shift = d.shift * factor;
        }
    }
    out
}

pub(super) fn shape(tree: &Tree, paths: &Paths, run: &Run, samples: &mut [Sample]) {
    let path = &paths.nodes[run.start..run.end];
    let offset = samples.len() - path.len();
    let rings = &mut samples[offset..];
    for (i, (&node, s)) in path.iter().zip(rings.iter_mut()).enumerate() {
        if let Some(delta) = paths.relief.get(node) {
            if i > 0 {
                s.p += delta.shift;
                s.r += delta.gain;
            }
        }
    }
    if !run.trunk && tree.is_basal_reiter(path[1]) {
        // Grounded columns already have a continuous stool flare. Its
        // foot must track any additional callus on the first free ring.
        rings[0].r = rings[0]
            .r
            .max(rings[1].r * (1. + 0.02 * weight(tree, path[1])));
    } else if !run.trunk {
        flare(rings, weight(tree, path[0]), tree.nodes[path[0]].radius);
    }
    relax(paths, path, rings, run.trunk);
    if offset == 1 && rings.len() > 1 {
        // Continue the first segment below grade. A vertical stub at
        // the foot of a leaning column would reverse its inner rings.
        let axis = rings[1].p - rings[0].p;
        let foot = rings[0].p;
        if axis.y > 0. {
            let buried = &mut samples[0];
            let d = (foot.y - buried.p.y) / axis.y;
            let aligned = foot - axis * d;
            buried.p = buried
                .p
                .lerp(aligned, smoothstep(0.5, 0.9, axis.normalized().y));
        }
    }
}

// Distribute an abrupt bend over neighbouring free stations. Allow less
// curvature on the main column where the skin spans many short flushes.
fn relax(paths: &Paths, path: &[usize], rings: &mut [Sample], trunk: bool) {
    let target = if trunk { 0.35 } else { 0.78 };
    for _ in 0..12 {
        let mut changed = false;
        for i in 1..rings.len() - 1 {
            let s = rings[i];
            if s.r <= 0.035 || paths.pinned.get(path[i]) == Some(&true) {
                continue;
            }
            let a = s.p - rings[i - 1].p;
            let b = rings[i + 1].p - s.p;
            let (da, db) = (a.length(), b.length());
            if da.min(db) < 1e-9 {
                continue;
            }
            let bend = (a / da - b / db).length() * s.r / da.min(db);
            if bend > target {
                let alpha = (1. - target / bend) * smoothstep(0.035, 0.055, s.r);
                rings[i].p += (b * da - a * db) * (alpha / (da + db));
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

fn flare(rings: &mut [Sample], w: f64, parent: f64) {
    if w <= 0. || rings.len() < 2 {
        return;
    }
    let base = rings[1].r;
    let strength = w * smoothstep(0.015, 0.08, base / parent);
    let span = parent + 2. * base;
    let initial = rings[0].d;
    for s in rings.iter_mut() {
        let x = (s.d - initial) / span;
        s.r += strength * base * 0.82 * (-x * 1.65).exp_fixed();
    }

    if strength > 0. {
        if rings.len() > 2 {
            rings[1].r = rings[1].r.max(rings[2].r);
        }
        rings[0].r = rings[0].r.max(rings[1].r + strength * base * 0.04);
    }
}
