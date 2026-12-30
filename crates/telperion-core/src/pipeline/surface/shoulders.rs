//! Compact axial profile and periodic angular relief on a woody run.
//! The geometry and both derivatives are mirrored in cambium.wgsl.
use super::{
    paths::{Paths, Run},
    Sample,
};
use crate::{
    math::{smoothstep, sort_by, Transcendental, Vec3},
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
    #[cfg_attr(target_arch = "wasm32", inline(never))]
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

/// Whether `run` is a dead limb on living wood, whose bark no longer feels it.
pub(super) fn dies_off(tree: &Tree, paths: &Paths, run: &Run) -> bool {
    let bearer = &paths.runs[run.parent];
    tree.nodes[paths.nodes[run.start + 1]].dead && !tree.nodes[paths.nodes[bearer.end - 1]].dead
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
            let w = weight(tree, node) * tree.socket_share(path[1]);
            let first = &tree.nodes[path[1]];
            let r = tree.nodes[node].radius;
            let b = first.start_radius;
            let i = run.socket - paths.runs[run.parent].start;
            if w > 0. && b > 0. && i > 0 && !dies_off(tree, paths, run) {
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
                // Uneven regrowth around the same wound. Keep the lineage
                // independent of traversal order and the growth RNG.
                let key = crate::tree::mix32(tree.key(node) ^ 0x6227_9a3b);
                let t = 0.45 + 0.55 * f64::from(key >> 1) / f64::from(u32::MAX >> 1);
                let side = if key & 1 == 0 { 1. } else { -1. };
                let extent = size + 0.12;
                let h =
                    0.75 * r * w * c.healing.sqrt() * extent / (1. + extent * extent).sqrt() * t;
                // The healing lip also carries tissue into cambium.wgsl.
                let lip = 0.005 + 0.02 * w;
                add(
                    id,
                    i,
                    c.direction,
                    h,
                    (1.10 + 0.45 * t) * r,
                    14. / t,
                    lip,
                    0.12,
                    side * 0.14,
                );
                add(
                    id,
                    i,
                    c.direction,
                    0.55 * h * smoothstep(0.55, 0.85, c.healing),
                    0.88 * r,
                    26. / t,
                    lip,
                    -0.20,
                    -side * 0.38,
                );
            }
        }
    }
    sort_by(&mut out, |a, b| a.first.cmp(&b.first));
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
}

/// The sharpest a stout trunk and a stout limb may bend at a ring: the turn
/// there times the ring's reach, over the mean of the two pieces that meet in
/// it. A ring lies between its pieces by their lengths (`frames`), so under 1
/// at every ring each one's inner side stays ahead of the ring before, and no
/// bark folds. A trunk tapers fast at its foot, where a ring that is merely
/// ahead still leaves a level edge to see: it bends less (host, 28 Dec 2026).
const SHARPEST: [f64; 2] = [0.2, 0.78];

/// The turn at `s` between pieces `h` and `k` long, and the share of it to take
/// out, 2 % more than the limit asks. None where it bends no sharper than wood
/// so stout may: the limit is `sharpest` from 55 mm on and gone at 35 mm.
fn too_sharp(
    sharpest: f64,
    [before, s, after]: [Vec3; 3],
    r: f64,
    reach: f64,
    [h, k]: [f64; 2],
) -> Option<(Vec3, f64)> {
    // Shorter pieces hold no direction a float can tell.
    if h.min(k) < 1e-6 * reach {
        return None;
    }
    let (into, out) = ((s - before) * (1. / h), (after - s) * (1. / k));
    let turn = out - into;
    // Twice the tangent of half the angle: a ring that turns far also gains
    // less height on the one before.
    let angle = 2. * turn.length() / (out + into).length();
    let bend = 2. * angle * reach / (h + k);
    let limit = sharpest / smoothstep(0.035, 0.055, r);
    (bend > limit).then(|| (turn, 1. - 0.98 * limit / bend))
}

/// Spreads every bend that is too sharp over the rings beside it, until none
/// is. Leaf bases and fronds keep the line they were laid on.
///
/// It ends. A round measures the pieces, `h`, and moves rings one by one. Let
/// `E = sum |p[i+1] - p[i]|^2 / h[i]`, which is the run's length `L` as the
/// round opens. A move takes ring `i` the share `s` of the way to where `E` is
/// least for it, and lowers `E` by `s (2 - s) |turn|^2 h k / (h + k)`. A move
/// that counts is longer than a fixed step, `s |turn| h k / (h + k)`, so that
/// is at least some fixed `e`. The run's new length is at most `sqrt(E L)`,
/// which is under `L - e / 2`: every round that counts shortens the run by a
/// fixed amount, and its ends hold it apart.
pub(super) fn relax(tree: &Tree, paths: &Paths, run: &Run, samples: &mut [Sample]) {
    let path = &paths.nodes[run.start..run.end];
    let offset = samples.len() - path.len();
    let rings = &mut samples[offset..];
    if rings.iter().all(|s| s.r <= 0.035) {
        return;
    }
    let id = paths.runs.partition_point(|r| r.start < run.start);
    let relief = CambialSite::on(&paths.relief, id as u32);
    let sharpest = SHARPEST[usize::from(!run.trunk)];
    let held = |i: usize| paths.pinned.get(path[i]) == Some(&true) || tree.in_clothing(path[i]);
    let mut pieces = Vec::with_capacity(rings.len() - 1);
    let mut moved = true;
    while moved {
        moved = false;
        pieces.clear();
        pieces.extend(rings.windows(2).map(|w| w[0].p.distance(w[1].p)));
        for i in 1..rings.len() - 1 {
            let s = rings[i];
            if s.r <= 0.035 || held(i) {
                continue;
            }
            let (h, k) = (pieces[i - 1], pieces[i]);
            let reach = s.r + CambialSite::bound(relief, s.d);
            let line = [rings[i - 1].p, s.p, rings[i + 1].p];
            if let Some((turn, share)) = too_sharp(sharpest, line, s.r, reach, [h, k]) {
                rings[i].p += turn * (share * h * k / (h + k));
                // As stored: a step may be lost in a float's own rounding.
                moved |= rings[i].p.distance(s.p) > 1e-12 * reach;
            }
        }
    }
    if let ([buried, foot, next, ..], 1) = (samples, offset) {
        seat(weight(tree, path[1]), buried, foot, next);
    }
}

/// Continues the first piece of a leaning column below grade, on one that
/// stores water as the column stands upright. Then a stub that would still turn
/// the foot's ring into the next swings over, as far as keeps the bark from
/// folding, which is all that shows at the ground.
fn seat(stores: f64, buried: &mut Sample, foot: &Sample, next: &Sample) {
    let axis = next.p - foot.p;
    if axis.y <= 0. {
        return;
    }
    let aligned = foot.p - axis * ((foot.p.y - buried.p.y) / axis.y);
    let upright = smoothstep(0.5, 0.9, axis.normalized().y) * smoothstep(0., 0.05, stores);
    buried.p = buried.p.lerp(aligned, upright);
    let (h, k) = (foot.p.distance(buried.p), axis.length());
    let line = [buried.p, foot.p, next.p];
    if let Some((_, share)) = too_sharp(SHARPEST[1], line, foot.r, foot.r, [h, k]) {
        let up = (foot.p - buried.p) * (1. / h);
        buried.p = foot.p - up.lerp(axis * (1. / k), share).normalized() * h;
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
