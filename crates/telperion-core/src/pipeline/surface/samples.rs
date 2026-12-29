//! Seeding one run of the sweep: the ring centres, radii and path distances a
//! run is swept over. A trunk run starts at the root it stands on — buried by
//! the flare's own depth and widened by it — and every other run starts sunk
//! into the socket of the wood it forks off. Wherever a run's wood thins, at
//! a fork of stems or anywhere else, the drawn girth eases into it.
use super::{
    fluting,
    paths::{Paths, Run},
    stool, Sample, SurfaceExtra, SurfaceParams,
};
use crate::{
    math::{smoothstep, Transcendental, Vec3},
    tree::Tree,
};

#[cfg(test)]
thread_local! {
    /// How many runs this thread has sampled.
    pub(super) static SAMPLED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sample_path(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    paths: &Paths,
    run: &Run,
    distance: &[f64],
    samples: &mut Vec<Sample>,
) {
    let on = Standing {
        tree,
        height,
        params,
        extra,
        paths,
        distance,
    };
    on.sample(run, on.shift(run), samples);
    if let Some(section) = super::section::standing(tree, height, params, paths, run) {
        super::section::reshape(&section, samples);
    }
    end_as_drawn(tree, params, on.nodes(run), samples);
}

/// The middle and the radius the whole limb was drawn with where a cut ended
/// the run through `path`.
pub(super) fn drawn_end(tree: &Tree, path: &[usize]) -> Option<(Vec3, f64)> {
    let &end = path.last().filter(|&&end| tree.nodes[end].cut)?;
    let at = tree.faces.binary_search_by_key(&(end as u32), |f| f.at);
    let (node, drawn) = (&tree.nodes[end], tree.faces[at.ok()?].drawn);
    let [x, y, z] = drawn.aside;
    let middle = node.position + Vec3::new(x, y, z);
    (drawn.girth > 0.0).then_some((middle, node.radius * drawn.girth))
}

/// A twig is drawn from ring to ring, and so is a shoot that still opens: where
/// a cut gave it a ring, that lies as wide and where it was drawn between the
/// ring before and the one it went on to.
fn twig_as_drawn(tree: &Tree, params: &SurfaceParams, path: &[usize], samples: &mut [Sample]) {
    if tree.past.is_empty() {
        return;
    }
    let from = samples.len() - path.len();
    let foot = samples[from].d;
    let mut before = (samples[from], tree.nodes[path[0]].position);
    let (bearer, mut last) = (tree.nodes[path[0]].radius, 0.0);
    for (ring, &node) in samples[from..].iter_mut().zip(path).skip(1) {
        let place = tree.nodes[node].position;
        let known = tree.past.binary_search_by_key(&(node as u32), |p| p.0);
        if let Ok(at) = known {
            let ([on, radius], (was, stood)) = (tree.past[at].1, before);
            let radius = radius * swelling(params, ring.d + on - foot, bearer);
            // Its foot follows the bearer's bark, so it is drawn from there to
            // the next ring, and ends where the saw goes through that line, but
            // never before the ring before it.
            let way = (place - stood).normalized();
            let next = place + way * on;
            let across = |n: Vec3| (place - was.p).dot(n) / (next - was.p).dot(n);
            let face = tree.faces.binary_search_by_key(&(node as u32), |f| f.at);
            let sawn = face.map(|k| across(tree.faces[k].plane.normal));
            let share = sawn
                .ok()
                .filter(|share| (last..=1.0).contains(share))
                .unwrap_or_else(|| across(way));
            ring.r = was.r + (radius - was.r) * share;
            ring.p = was.p.lerp(next, share);
            last = share;
        } else {
            (before, last) = ((*ring, place), 0.0);
        }
    }
}

/// How many times its girth a run is drawn `along` metres from the middle of its
/// bearer, `bearer` thick.
fn swelling(params: &SurfaceParams, along: f64, bearer: f64) -> f64 {
    1.0 + (params.fork_swell - 1.0) * (-along / bearer.max(1e-9)).exp_fixed()
}

/// A cut run ends where and as wide as the whole limb was drawn there. What
/// thickens a limb and moves its middle is read from the wood on both sides,
/// and one side is gone.
pub(super) fn end_as_drawn(
    tree: &Tree,
    params: &SurfaceParams,
    path: &[usize],
    samples: &mut [Sample],
) {
    let Some((middle, radius)) = drawn_end(tree, path) else {
        twig_as_drawn(tree, params, path, samples);
        return;
    };
    let (first, last) = (samples[0].d, samples[samples.len() - 1]);
    let (by, wider) = (middle - last.p, radius - last.r);
    // The rings before it come along, over thrice the way: a last ring moved
    // alone would bend the limb back on itself under its face.
    let reach = (3.0 * by.length()).max(2.0 * radius).min(last.d - first);
    for ring in samples.iter_mut() {
        let share = 1.0 - (last.d - ring.d) / reach;
        if share > 0.0 {
            ring.p += by * share;
            ring.r += wider * share;
        }
    }
    let last = samples.last_mut().expect("a run has two rings");
    (last.p, last.r) = (middle, radius);
}

/// How many times its own radius wood is drawn at a height over the ground.
pub(super) fn flare(tree: &Tree, height: f64, params: &SurfaceParams) -> impl Fn(f64) -> f64 {
    let radius = super::buttress::valley_flare_radius(tree, params);
    let falloff = params.flare_falloff * height;
    move |y: f64| super::buttress::flared(radius, falloff, y)
}

/// The share a stool's canes stand on their own feet, by how far it spreads.
fn own_foot(tree: &Tree) -> f64 {
    smoothstep(0., 0.5, tree.stool_spread)
}

/// The height of the ground under a run whose first own node is `first`.
pub(super) fn grade(tree: &Tree, first: usize) -> f64 {
    tree.cane_foot(first)
        .map_or(0., |foot| foot.y * own_foot(tree))
}

/// What a run is sampled from, beside the runs it stands on.
#[derive(Clone, Copy)]
pub(super) struct Standing<'a> {
    pub(super) tree: &'a Tree,
    pub(super) height: f64,
    pub(super) params: &'a SurfaceParams,
    pub(super) extra: SurfaceExtra,
    pub(super) paths: &'a Paths,
    pub(super) distance: &'a [f64],
}
impl<'a> Standing<'a> {
    pub(super) fn nodes(self, run: &Run) -> &'a [usize] {
        &self.paths.nodes[run.start..run.end]
    }

    pub(super) fn burial(self) -> f64 {
        self.params.flare_depth * self.height
    }

    pub(super) fn flare(self) -> impl Fn(f64) -> f64 {
        flare(self.tree, self.height, self.params)
    }

    /// Samples `run`, whose first node is drawn `shift` from where it grew.
    pub(super) fn sample(self, run: &Run, shift: Vec3, samples: &mut Vec<Sample>) {
        #[cfg(test)]
        SAMPLED.set(SAMPLED.get() + 1);
        samples.clear();
        let Self {
            tree,
            height,
            params,
            extra,
            paths,
            distance,
        } = self;
        let path_nodes = self.nodes(run);
        let flare = self.flare();
        let girths = girths(tree, (path_nodes, run.trunk), distance);
        if run.trunk {
            let burial = self.burial();
            trunk_run(tree, path_nodes, girths, distance, burial, &flare, samples);
            stool::smooth_thick_centerline(tree, path_nodes, true, &paths.pinned, samples);
        } else {
            let parent = &paths.runs[run.parent];
            let bearer = self.nodes(parent);
            let stool_w = branch_run(
                tree,
                params,
                extra,
                path_nodes,
                parent.trunk,
                bearer,
                girths,
                distance,
                &flare,
                samples,
                shift,
                &paths.pinned,
            );
            stool::smooth_thick_centerline(tree, path_nodes, false, &paths.pinned, samples);
            if stool_w > 0.0 {
                stool::ground_column(
                    tree, height, params, extra, path_nodes, bearer, &flare, stool_w, samples,
                );
            }
        }
        if !tree.tissue.is_empty() {
            super::shoulders::shape(tree, paths, run, samples);
        }
        super::shoulders::relax(tree, paths, run, samples);
    }
}

/// Each node's girth along a run, from its first node (fn-360, host): every
/// segment across which the wood falls lays a hold of that fall, fading
/// from the ring it fell from over twice the radius it fell from or over
/// what is left of the run, whichever is shorter, and the holds add, `g(s) =
/// r(s) + Σ δ_j · w((s − s_(j−1)) / ℓ_j)`, `ℓ_j = min(2a_j, S_end −
/// s_(j−1))`, with `w` the ease curve. So a fall eases out after the segment
/// it happens across, and a run's last ring carries no hold. One rule for
/// every drop, a fork's, a growth unit's or a relay's, across a lateral that
/// takes over a bearer that ends too. Each girth reads only the run's radii
/// and distances up to it and where the run ends, and it never falls faster
/// than 1 in 1; the floor outranks the run's end. It is never below the
/// node's radius, and is the radius where no drop lies within reach. A
/// branch run's first node past where it attaches starts its own run, at
/// its own base.
fn girths<'a>(
    tree: &'a Tree,
    (path_nodes, trunk): (&'a [usize], bool),
    distance: &'a [f64],
) -> impl Iterator<Item = f64> + 'a {
    let radius = move |k: usize| tree.nodes[path_nodes[k]].radius;
    let at = move |k: usize| distance[path_nodes[k]];
    let end = at(path_nodes.len() - 1);
    // Twice the widest radius from the run's base: no fall further back
    // than that holds anything.
    let mut reach = 0.0_f64;
    // The girth drawn at the ring before, for the 1-in-1 floor.
    let mut below = 0.0_f64;
    (0..path_nodes.len()).map(move |k| {
        let base = if trunk || k == 0 { 0 } else { 1 };
        if k == base {
            reach = 0.0;
            below = 0.0;
        }
        let own = radius(k);
        reach = reach.max(2.0 * own);
        let mut girth = own;
        for j in (base + 1..=k).rev() {
            let gap = at(k) - at(j - 1);
            if gap >= reach {
                break;
            }
            let (from, to) = (radius(j - 1), radius(j));
            if from > to {
                let fade = (2.0 * from).min(end - at(j - 1));
                girth += (from - to) * ease(gap / fade);
            }
        }
        // The 1-in-1 floor (fn-354, host): kept, since without it a twig of
        // the oak at 200 falls 1.57 in 1 between two close rings (fn-360).
        if k > base {
            girth = girth.max(below - (at(k) - at(k - 1)));
        }
        below = girth;
        girth
    })
}

/// The ease curve: 1 at 0, 0 from 1 on, flat at both ends.
fn ease(t: f64) -> f64 {
    if t < 1.0 {
        (1.0 - t) * (1.0 - t) * (1.0 + 2.0 * t)
    } else {
        0.0
    }
}

fn trunk_run(
    tree: &Tree,
    path_nodes: &[usize],
    girths: impl Iterator<Item = f64>,
    distance: &[f64],
    burial: f64,
    flare: &impl Fn(f64) -> f64,
    samples: &mut Vec<Sample>,
) {
    let nodes = &tree.nodes;
    let root = &nodes[path_nodes[0]];
    if burial > 0.0 {
        samples.push(Sample {
            p: Vec3::new(root.position.x, root.position.y - burial, root.position.z),
            r: root.radius * flare(root.position.y),
            d: 0.0,
            sky_vis: tree.node_sky_visibility(path_nodes[0]) as f32,
        });
    }
    for (&i, girth) in path_nodes.iter().zip(girths) {
        samples.push(Sample {
            p: nodes[i].position,
            r: girth * flare(nodes[i].position.y),
            d: distance[i],
            sky_vis: tree.node_sky_visibility(i) as f32,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn branch_run(
    tree: &Tree,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    path_nodes: &[usize],
    parent_trunk: bool,
    parent_nodes: &[usize],
    girths: impl Iterator<Item = f64>,
    distance: &[f64],
    flare: &impl Fn(f64) -> f64,
    samples: &mut Vec<Sample>,
    offset: Vec3,
    pinned: &[bool],
) -> f64 {
    let nodes = &tree.nodes;
    let depth = fluting::skin_depth(params, extra.furrow_depth);
    let segments = fluting::ring_segments(params, extra);
    let swell = params.fork_swell;
    let attach = path_nodes[0];
    let first = path_nodes[1];
    let is_basal_stem = tree.is_basal_reiter(first);
    let pr = nodes[attach].radius;
    let away = (nodes[first].position - nodes[attach].position).normalized();
    // Allow for the narrow side of a loaded parent at any inclination.
    let narrow = super::section::oval(pr, extra.furrow_depth, 0.0, 1.0).0;
    let inscribed =
        pr * narrow * (1.0 - depth) * (std::f64::consts::PI / segments as f64).cos_fixed();
    let attach_pos = nodes[attach].position + offset;
    let stem_swell = 1.0 + 1.8 * (swell - 1.0);
    let stool_w = stool::column_weight(
        tree,
        parent_nodes,
        parent_trunk,
        attach,
        first,
        attach_pos,
        away,
    );
    let pw = stool::parenchyma_swell_weight(tree);
    let foot = tree.cane_foot(first);
    let w = foot.map_or(0., |_| own_foot(tree));
    let base_d = distance[attach] * (1. - w);
    let grade = grade(tree, first);
    let (p0, r0) = if is_basal_stem {
        let sink_down = (1.25 * pr).min(attach_pos.y.max(0.0));
        let p_sink = Vec3::new(attach_pos.x, attach_pos.y - sink_down, attach_pos.z);
        let contained = 0.94 * inscribed / (1.0 + depth);
        let r_sink = (nodes[first].start_radius * stem_swell).min(contained) * flare(p_sink.y);
        if let Some(foot) = foot {
            // The shared skirt gives way to each cane's own section at grade.
            let radius = nodes[first].start_radius * flare(foot.y - grade);
            (p_sink + (foot - p_sink) * w, r_sink + (radius - r_sink) * w)
        } else {
            (p_sink, r_sink)
        }
    } else {
        let mut sink = (params.fork_socket * pr).min(params.socket_containment * inscribed);
        let [.., below, end] = *parent_nodes else {
            unreachable!("a run has two nodes")
        };
        if nodes[end].cut {
            // The bearer's wood stops at its cut face, and the foot with it.
            let grown = nodes[end].position;
            let out = (grown - nodes[below].position).normalized();
            let end = drawn_end(tree, parent_nodes).map_or(grown, |(middle, _)| middle);
            let back = -away.dot(out);
            // From the foot at the joint to the face, less the foot's rim.
            let room =
                (end - attach_pos).dot(out) - nodes[first].start_radius * away.cross(out).length();
            if back > 0.0 && sink * back > room {
                sink = if room > 0.0 { room / back } else { 0.0 };
            }
        }
        let contained = (inscribed * inscribed - sink * sink).max(0.0).sqrt() / (1.0 + depth);
        let p_ord = attach_pos + away * (-sink);
        let swell_eff = if pw > 0.0 { swell + 0.16 * pw } else { swell };
        let r_ord = (nodes[first].start_radius * swell_eff).min(contained)
            * flare(nodes[attach].position.y);
        (p_ord, r_ord)
    };
    samples.push(Sample {
        p: p0,
        r: r0,
        d: base_d,
        sky_vis: tree.node_sky_visibility(attach) as f32,
    });
    for (k, (&i, girth)) in path_nodes.iter().zip(girths).enumerate().skip(1) {
        let swelling = swelling(params, distance[i] - base_d, pr);
        let (mut shift, mut extra) = relief(tree, pinned, path_nodes, distance, swell, k);
        if stool_w > 0.0 {
            let keep = 1.0 - stool_w;
            shift = shift * keep;
            extra *= keep;
        }
        let mut r_k = (girth * swelling + extra) * flare(nodes[i].position.y - grade);
        if is_basal_stem && stool_w == 0.0 && k == 1 && r_k > r0 {
            r_k = r0;
        } else if !is_basal_stem && pw > 0.0 && k == 1 && r_k > r0 {
            // Prevent a parenchyma-swollen branch exit from ballooning wider than its
            // buried collar ring (which reads as a protruding cylindrical cap lip).
            r_k += pw * (r0 - r_k);
        }
        samples.push(Sample {
            p: nodes[i].position + shift,
            r: r_k,
            d: distance[i],
            sky_vis: tree.node_sky_visibility(i) as f32,
        });
    }
    stool_w
}

/// A bearer and every child socket read the same displacement at their
/// shared node. Use solved radii so no socket needs to resweep its parent.
// Inlined: it is asked of every ring of every branch.
#[inline(always)]
pub(super) fn relief(
    tree: &Tree,
    pinned: &[bool],
    path: &[usize],
    d: &[f64],
    swell: f64,
    k: usize,
) -> (Vec3, f64) {
    let nodes = &tree.nodes;
    let (base, first, i) = (path[0], path[1], path[k]);
    if tree.is_basal_reiter(first) {
        // Basal clump stems stand in axial compression like `trunk_run`, without
        // cantilevered lower-lip collars or lateral elbow warts.
        return (Vec3::ZERO, 0.0);
    }
    let r = nodes[i].radius;
    let strength = (swell - 1.0) / (swell - 1.0 + 0.48);
    let pw = stool::parenchyma_swell_weight(tree);
    let weight = if pw > 0.0 {
        strength * smoothstep(0.011, 0.024, r) * (1.0 - pw)
    } else {
        strength * smoothstep(0.011, 0.024, r)
    };
    if weight == 0.0 || tree.in_clothing(first) {
        return (Vec3::ZERO, 0.0);
    }
    let along = d[i] - d[base];
    let pr = nodes[base].radius;
    let away = (nodes[first].position - nodes[base].position).normalized();
    let down = away * away.y - Vec3::Y;
    // A loaded lower lip around the exit, easing back into the shaft.
    let reach = pr + 3.0 * nodes[first].start_radius;
    let lip = 1.0 - smoothstep(0.0, reach, (along - pr).abs());
    let collar = r * weight * (0.42 + 0.42 * down.length_squared()) * lip;
    let mut shift = down * (0.65 * collar * smoothstep(0.0, pr, along));
    let mut extra = collar;
    if let Some(&next) = path.get(k + 1) {
        let prev = path[k - 1];
        let incoming = (nodes[i].position - nodes[prev].position).normalized();
        let outgoing = (nodes[next].position - nodes[i].position).normalized();
        let elbow = incoming - outgoing;
        let span = (d[i] - d[prev]).min(d[next] - d[i]);
        let key = f64::from(crate::tree::mix32(tree.key(i))) / f64::from(u32::MAX);
        let bend = elbow.length();
        let drop = (1.0 - nodes[next].radius / r).abs();
        // Follow the outside of the grown bend. A short edge limits its
        // lever arm, a straight subdivision contributes no displacement.
        let arm = 0.32 * span;
        let lever = r * arm / (r * r + arm * arm).sqrt() * weight * (0.48 + 2.25 * key * key);
        shift += elbow * (lever / (0.045 + bend));
        let scar = smoothstep(0.035, 0.16, bend + drop);
        extra += 0.35 * lever * scar;
    }
    if pinned.get(i) == Some(&true) {
        shift = Vec3::ZERO;
    }
    (shift, extra)
}
