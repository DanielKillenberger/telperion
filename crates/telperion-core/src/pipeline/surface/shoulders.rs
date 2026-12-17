//! Compact axial profile and periodic angular relief on a woody run.
//! The geometry and both derivatives are mirrored in cambium.wgsl.
use super::{
    paths::{Paths, Run},
    Sample,
};
use crate::{
    math::{smoothstep, Transcendental, Vec3},
    tree::Tree,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CambialSite {
    /// Path id during preparation, then first point of the Curve run.
    pub first: u32,
    pub direction: [f32; 3],
    pub along: f32,
    pub span: f32,
    pub amplitude: f32,
    pub sharpness: f32,
    pub fold: f32,
}
impl CambialSite {
    pub fn on(sites: &[Self], first: u32) -> &[Self] {
        let tail = &sites[sites.partition_point(|s| s.first < first)..];
        &tail[..tail.partition_point(|s| s.first == first)]
    }
    pub fn packed(self) -> [f32; 8] {
        let [x, y, z] = self.direction;
        [
            x,
            y,
            z,
            self.along,
            self.span,
            self.amplitude,
            self.sharpness,
            self.fold,
        ]
    }
    pub(crate) fn axial(self, along: f64) -> (f64, f64) {
        if self.strand() {
            return (0., 0.);
        }
        let x = (along - f64::from(self.along)) / f64::from(self.span);
        if x.abs() >= 1. {
            return (0., 0.);
        }
        let q = 1. - x * x;
        let u = (x + 0.68) * 3.125;
        let f = (1. - u * u).max(0.);
        let fold = f64::from(self.fold);
        let (body, slope) = if fold > 0. {
            (q.powi(5), -10. * x * q.powi(4))
        } else {
            (q * q * q, -6. * x * q * q)
        };
        (
            body - fold * f * f * f,
            (slope + 18.75 * fold * u * f * f) / f64::from(self.span),
        )
    }
    pub(crate) fn bound(sites: &[Self], along: f64) -> f64 {
        sites
            .iter()
            .map(|s| f64::from(s.amplitude) * s.axial(along).0.abs())
            .sum()
    }
    /// Displacement, azimuth derivative and along derivative.
    pub(super) fn eval(sites: &[Self], along: f64, radial: Vec3, around: Vec3) -> Vec3 {
        let mut sum = Vec3::ZERO;
        for s in sites {
            let (a, da) = s.axial(along);
            if a == 0. && da == 0. {
                continue;
            }
            let [x, y, z] = s.direction.map(f64::from);
            let dir = Vec3::new(x, y, z);
            let k = f64::from(s.sharpness);
            let w = f64::from(s.amplitude) * (k * (dir.dot(radial) - 1.)).exp_fixed();
            sum += Vec3::new(a, a * k * dir.dot(around), da) * w;
        }
        sum
    }
}

fn weight(tree: &Tree, node: usize) -> f64 {
    f64::from(tree.tissue.get(node).copied().unwrap_or_default())
        * smoothstep(0.035, 0.105, tree.nodes[node].radius)
}

pub(super) fn paths(tree: &Tree) -> crate::Result<Paths> {
    paths_with(tree, false)
}

pub(super) fn paths_with(tree: &Tree, track_nodes: bool) -> crate::Result<Paths> {
    let mut paths = super::paths::paths_with(tree, track_nodes)?;
    if !tree.tissue.is_empty() {
        paths.relief = prepare(tree, &paths)?;
    }
    Ok(paths)
}

fn prepare(tree: &Tree, paths: &Paths) -> crate::Result<Vec<CambialSite>> {
    let d = super::rings::distances(tree)?;
    let mut out = Vec::new();
    let mut add = |id: usize,
                   i: usize,
                   dir: Vec3,
                   height: f64,
                   span: f64,
                   k: f64,
                   fold: f64,
                   shift: f64,
                   turn: f64| {
        let run = &paths.runs[id];
        let path = &paths.nodes[run.start..run.end];
        let node = path[i];
        let pos = |j: usize| tree.nodes[path[j]].position;
        let axis = (pos((i + 1).min(path.len() - 1)) - pos(i - 1)).normalized();
        let projection = dir - axis * axis.dot(dir);
        let v = projection.normalized();
        let v = if turn == 0. {
            v
        } else {
            v * turn.cos_fixed() + axis.cross(v) * turn.sin_fixed()
        };
        let r = tree.nodes[node].radius;
        let above = (pos(i).y - tree.nodes[0].position.y) / r;
        let amplitude =
            height * smoothstep(0.85, 2.15, above) * smoothstep(0., 0.08, projection.length());
        if amplitude > 0. && v.length_squared() > 0. {
            out.push(CambialSite {
                first: id as u32,
                // The exit is higher than the socket on rising branches.
                along: (d[node]
                    + if fold == 0. {
                        r * dir.dot(axis)
                    } else {
                        r * shift
                    }) as f32,
                direction: [v.x as f32, v.y as f32, v.z as f32],
                span: span as f32,
                amplitude: amplitude as f32,
                sharpness: k as f32,
                fold: fold as f32,
            });
        }
    };
    for (id, run) in paths.runs.iter().enumerate() {
        let path = &paths.nodes[run.start..run.end];
        if !run.trunk {
            let node = path[0];
            let w = weight(tree, node);
            let first = &tree.nodes[path[1]];
            let r = tree.nodes[node].radius;
            let b = first.start_radius;
            let i = run.socket - paths.runs[run.parent].start;
            if w > 0. && b > 0. && i > 0 {
                let ratio = b / r;
                let dir = (first.position - tree.nodes[node].position).normalized();
                add(
                    run.parent,
                    i,
                    dir,
                    1.33 * w * b * smoothstep(0.02, 0.11, ratio),
                    1.5 * r + 2.4 * b,
                    2.5 / (ratio + 0.27),
                    0.,
                    0.,
                    0.,
                );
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
                add(
                    id,
                    i,
                    c.direction,
                    0.36 * w * c.healing * r * size,
                    r * (1.5 + size),
                    31. / (0.7 + size),
                    0.04,
                    0.,
                    0.,
                );
                // Uneven regrowth around the same wound. Keep the lineage
                // independent of traversal order and the growth RNG.
                let key = crate::tree::mix32(tree.key(node) ^ 0x6227_9a3b);
                let t = 0.45 + 0.55 * f64::from(key >> 1) / f64::from(u32::MAX >> 1);
                let side = if key & 1 == 0 { 1. } else { -1. };
                let extent = size + 0.12;
                let h =
                    0.78 * r * w * c.healing.sqrt() * extent / (1. + extent * extent).sqrt() * t;
                // The healing lip also carries tissue into cambium.wgsl.
                let lip = 0.06 + 0.04 * w;
                add(
                    id,
                    i,
                    c.direction,
                    h,
                    (0.65 + 0.55 * t) * r,
                    19. / t,
                    lip,
                    0.12,
                    side * 0.14,
                );
                add(
                    id,
                    i,
                    c.direction,
                    0.58 * h,
                    0.62 * r,
                    38. / t,
                    lip,
                    -0.20,
                    -side * 0.38,
                );
            }
        }
    }
    out.sort_unstable_by_key(|s| s.first);
    Ok(out)
}
pub(super) fn shape(tree: &Tree, paths: &Paths, run: &Run, samples: &mut [Sample]) {
    let path = &paths.nodes[run.start..run.end];
    let offset = samples.len() - path.len();
    let rings = &mut samples[offset..];
    if !run.trunk && tree.is_basal_reiter(path[1]) {
        // Grounded columns already have a continuous stool flare. Its
        // foot must track any additional callus on the first free ring.
        let w = weight(tree, path[1]);
        let foot = rings[0].r;
        let target = foot.max(rings[1].r * (1. + 0.02 * w));
        rings[0].r = foot + (target - foot) * smoothstep(0., 0.05, w);
    } else if !run.trunk {
        let w = weight(tree, path[0]);
        let r = tree.nodes[path[0]].radius;
        if w > 0. {
            let parent = &paths.runs[run.parent];
            let p = tree.nodes[path[0]].position;
            let prev =
                tree.nodes[paths.nodes[run.socket.saturating_sub(1).max(parent.start)]].position;
            let axis = (p - prev).normalized();
            let dir = (tree.nodes[path[1]].position - p).normalized();
            let radial = (dir - axis * dir.dot(axis)).normalized();
            let origin = rings[0].d;
            let sites = CambialSite::on(&paths.relief, run.parent as u32);
            let lift = CambialSite::eval(sites, origin, radial, Vec3::ZERO).x;
            // Carry the socket displacement out along the bough, letting
            // the first stations leave the bearer closer to its tangent.
            for (i, s) in rings.iter_mut().enumerate().skip(1) {
                if paths.pinned.get(path[i]) == Some(&true) {
                    continue;
                }
                let x = (s.d - origin) / r;
                s.p += radial * ((0.45 * lift - 0.24 * w * r * x) * (-0.85 * x).exp_fixed());
            }
        }
        flare(rings, w, r);
    }
    let id = paths.runs.partition_point(|r| r.start < run.start);
    let relief = CambialSite::on(&paths.relief, id as u32);
    relax(tree, paths, path, rings, run.trunk, relief);
    if offset == 1 && rings.len() > 1 {
        // Continue the first segment below grade. A vertical stub at
        // the foot of a leaning column would reverse its inner rings.
        let axis = rings[1].p - rings[0].p;
        let foot = rings[0].p;
        if axis.y > 0. {
            let buried = &mut samples[0];
            let d = (foot.y - buried.p.y) / axis.y;
            let aligned = foot - axis * d;
            buried.p = buried.p.lerp(
                aligned,
                smoothstep(0.5, 0.9, axis.normalized().y)
                    * smoothstep(0., 0.05, weight(tree, path[1])),
            );
        }
    }
}

// Distribute an abrupt bend over neighbouring free stations. Allow less
// curvature on the main column where the skin spans many short flushes.
fn relax(
    tree: &Tree,
    paths: &Paths,
    path: &[usize],
    rings: &mut [Sample],
    trunk: bool,
    relief: &[CambialSite],
) {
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
            let reach = s.r + CambialSite::bound(relief, s.d);
            let bend = (a / da - b / db).length() * reach / da.min(db);
            if bend > target {
                let alpha = (1. - target / bend)
                    * smoothstep(0.035, 0.055, s.r)
                    * smoothstep(0., 0.05, weight(tree, path[i]));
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
    // The buried cap sits inside the bearer. Share its remaining
    // clearance with all proximal rings, so a codominant limb cannot
    // expose a flat disk underneath its exit.
    let clearance = (0.80 * parent - rings[0].r).max(0.);
    let expansion = (strength * base * 0.82).min(clearance);
    let span = parent + 2. * base;
    let initial = rings[0].d;
    for s in rings.iter_mut() {
        let x = (s.d - initial) / span;
        s.r += expansion * (-x * 1.65).exp_fixed();
    }

    if strength > 0. {
        let blend = smoothstep(0., 0.05, strength);
        if rings.len() > 2 {
            rings[1].r += blend * (rings[1].r.max(rings[2].r) - rings[1].r);
        }
        rings[0].r += blend * (rings[0].r.max(rings[1].r + strength * base * 0.04) - rings[0].r);
    }
}
