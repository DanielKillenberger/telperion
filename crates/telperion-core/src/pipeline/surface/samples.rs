//! Seeding one run of the sweep: the ring centres, radii and path distances a
//! run is swept over. A trunk run starts at the root it stands on — buried by
//! the flare's own depth and widened by it — and every other run starts sunk
//! into the socket of the wood it forks off. Wherever a run's wood thins, at
//! a fork of stems or anywhere else, the drawn girth eases into it.
use super::{
    paths::{Paths, Run},
    Sample, SurfaceParams,
};
use crate::{
    math::{smoothstep, Transcendental, Vec3},
    tree::Tree,
};

pub(super) fn sample_path(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    paths: &Paths,
    run: &Run,
    distance: &[f64],
    samples: &mut Vec<Sample>,
) {
    samples.clear();
    let path_nodes = &paths.nodes[run.start..run.end];
    let burial = params.flare_depth * height;
    let flare_radius = super::buttress::valley_flare_radius(tree, params);
    let flare = |y: f64| {
        1.0 + (flare_radius - 1.0) * (-y.max(0.0) / (params.flare_falloff * height)).exp_fixed()
    };
    let girths = girths(tree, (path_nodes, run.trunk), distance);
    if run.trunk {
        trunk_run(tree, path_nodes, girths, distance, burial, &flare, samples);
    } else {
        let parent = &paths.runs[run.parent];
        let offset = if parent.trunk {
            Vec3::ZERO
        } else {
            let bearer = &paths.nodes[parent.start..parent.end];
            relief(
                tree,
                &paths.pinned,
                bearer,
                distance,
                params.fork_swell,
                run.socket - parent.start,
            )
            .0
        };
        branch_run(
            tree,
            params,
            path_nodes,
            girths,
            distance,
            &flare,
            samples,
            offset,
            &paths.pinned,
        );
    }
    smooth_thick_centerline(tree, path_nodes, run.trunk, &paths.pinned, samples);
    if let Some(section) = super::section::of(tree, paths, run) {
        super::section::reshape(section, samples);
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

fn branch_run(
    tree: &Tree,
    params: &SurfaceParams,
    path_nodes: &[usize],
    girths: impl Iterator<Item = f64>,
    distance: &[f64],
    flare: &impl Fn(f64) -> f64,
    samples: &mut Vec<Sample>,
    offset: Vec3,
    pinned: &[bool],
) {
    let nodes = &tree.nodes;
    let depth = params.lobe_depth;
    let segments = params.radial_segments.max(params.lobes * 4) as usize;
    let swell = params.fork_swell;
    let attach = path_nodes[0];
    let first = path_nodes[1];
    let is_basal_stem = tree.is_basal_reiter(first);
    let pr = nodes[attach].radius;
    let away = (nodes[first].position - nodes[attach].position).normalized();
    // Allow for the narrow side of a loaded parent at any inclination.
    let narrow = super::section::oval(pr, depth, 0.0, 1.0).0;
    let inscribed =
        pr * narrow * (1.0 - depth) * (std::f64::consts::PI / segments as f64).cos_fixed();
    let attach_pos = nodes[attach].position + offset;
    let (p0, r0) = if is_basal_stem {
        // Upright basal clump stems rise vertically out of the shared root stool
        // and peel tangentially away from the narrowing bole: anchor the socket
        // straight down along the stool axis (never below ground) and flare
        // smoothly within the inscribed trunk core so the front face merges
        // continuously with zero hanging lower lip or overhang shadow.
        let sink_down = (1.25 * pr).min(attach_pos.y.max(0.0));
        let p0 = Vec3::new(attach_pos.x, attach_pos.y - sink_down, attach_pos.z);
        let contained = 0.94 * inscribed / (1.0 + depth);
        let stem_swell = 1.0 + 1.8 * (swell - 1.0);
        let r0 = (nodes[first].start_radius * stem_swell).min(contained) * flare(p0.y);
        (p0, r0)
    } else {
        let sink = (params.fork_socket * pr).min(params.socket_containment * inscribed);
        let contained = (inscribed * inscribed - sink * sink).max(0.0).sqrt() / (1.0 + depth);
        (
            attach_pos + away * (-sink),
            (nodes[first].start_radius * swell).min(contained) * flare(nodes[attach].position.y),
        )
    };
    samples.push(Sample {
        p: p0,
        r: r0,
        d: distance[attach],
        sky_vis: tree.node_sky_visibility(attach) as f32,
    });
    for (k, (&i, girth)) in path_nodes.iter().zip(girths).enumerate().skip(1) {
        let swelling =
            1.0 + (swell - 1.0) * (-(distance[i] - distance[attach]) / pr.max(1e-9)).exp_fixed();
        let (shift, extra) = relief(tree, pinned, path_nodes, distance, swell, k);
        let mut r_k = (girth * swelling + extra) * flare(nodes[i].position.y);
        if is_basal_stem && k == 1 && r_k > r0 {
            r_k = r0;
        }
        samples.push(Sample {
            p: nodes[i].position + shift,
            r: r_k,
            d: distance[i],
            sky_vis: tree.node_sky_visibility(i) as f32,
        });
    }
}

/// A bearer and every child socket read the same displacement at their
/// shared node. Use solved radii so no socket needs to resweep its parent.
fn relief(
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
    let weight = strength * smoothstep(0.011, 0.024, r);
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

/// Smooth sub-diameter juvenile centerline jogs on thick stems (`basitony > 0`)
/// over a symmetric arc-length window `±1.8 r` so cambial thickening never folds
/// the outer wood surface back across short collar flushes (`R · Δθ < Δs`).
/// Strictly dormant (zero work, zero allocation) when `tree.basal_reiters.is_empty()`.
fn smooth_thick_centerline(
    tree: &Tree,
    path_nodes: &[usize],
    trunk: bool,
    pinned: &[bool],
    samples: &mut [Sample],
) {
    if tree.basal_reiters.is_empty() || samples.len() < 4 {
        return;
    }
    let start = if trunk && samples.len() > path_nodes.len() {
        2
    } else {
        1
    };
    let end = samples.len() - 1;
    if start >= end {
        return;
    }
    if !samples[start..end].iter().any(|s| s.r > 0.035) {
        return;
    }
    let s_lo = samples[start - 1].d;
    let s_hi = samples[end].d;
    if s_hi <= s_lo + 1e-6 {
        return;
    }
    let node_offset = samples.len() - path_nodes.len();
    let mut orig: Vec<(f64, Vec3)> = Vec::with_capacity(samples.len() - (start - 1));
    for _ in 0..2 {
        orig.clear();
        orig.extend(samples[start - 1..].iter().map(|s| (s.d, s.p)));
        let sample_at = |s_q: f64| -> Vec3 {
            let j = orig.partition_point(|&(d, _)| d < s_q);
            if j == 0 {
                return orig[0].1;
            }
            if j >= orig.len() {
                return orig[orig.len() - 1].1;
            }
            let (d0, p0) = orig[j - 1];
            let (d1, p1) = orig[j];
            let span = d1 - d0;
            if span <= 1e-9 {
                p1
            } else {
                let t = (s_q - d0) / span;
                Vec3::new(
                    p0.x + (p1.x - p0.x) * t,
                    p0.y + (p1.y - p0.y) * t,
                    p0.z + (p1.z - p0.z) * t,
                )
            }
        };
        for i in start..end {
            let node = path_nodes[i - node_offset];
            if pinned.get(node).copied().unwrap_or(false) {
                continue;
            }
            let alpha = smoothstep(0.035, 0.085, samples[i].r);
            if alpha <= 0.0 {
                continue;
            }
            let s_i = orig[i - (start - 1)].0;
            let avail = (s_i - s_lo).min(s_hi - s_i);
            let h = (1.8 * samples[i].r).min(avail);
            if h <= 1e-5 {
                continue;
            }
            let p_m2 = sample_at(s_i - h);
            let p_m1 = sample_at(s_i - 0.5 * h);
            let p_0 = orig[i - (start - 1)].1;
            let p_p1 = sample_at(s_i + 0.5 * h);
            let p_p2 = sample_at(s_i + h);
            let avg = (p_m2 + p_m1 * 2.0 + p_0 * 4.0 + p_p1 * 2.0 + p_p2) * 0.1;
            samples[i].p = p_0 + (avg - p_0) * alpha;
        }
    }
}
