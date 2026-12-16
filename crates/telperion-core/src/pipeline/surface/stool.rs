//! Compound-stool basal column geometry and thick-stem centerline smoothing
//! for multi-stem clumps (`basitony > 0`).
//!
//! Thick codominant basal stems and low steep codominant trunk forks coalesce
//! continuously down into the shared ground-level root stool (`y = root.y`)
//! instead of terminating mid-air against the trunk flare skirt. Strictly
//! dormant (zero work, zero allocation) when `tree.basal_reiters.is_empty()`.
use super::{buttress, fluting, Sample, SurfaceExtra, SurfaceParams};
use crate::{
    math::{smoothstep, Transcendental, Vec3},
    tree::{Node, Tree},
};

fn wood_ref_radius(tree: &Tree) -> f64 {
    if tree.root_wood_radius > 0.0 {
        tree.root_wood_radius
    } else {
        tree.nodes[0].radius
    }
}

/// Fade clump-level stool smoothing and non-basal low-fork grounding smoothly
/// in with actual basal stem development (spring-weighted and scale-invariant
/// when set by `convert.rs`).
fn basal_maturity(tree: &Tree, r_ref: f64) -> f64 {
    tree.basal_maturity.unwrap_or_else(|| {
        let max_basal_r = tree
            .basal_reiters
            .iter()
            .filter_map(|&idx| tree.nodes.get(idx as usize))
            .map(|n| n.radius)
            .fold(0.0_f64, f64::max);
        smoothstep(0.04, 0.20, max_basal_r / r_ref.max(1e-6))
    })
}

/// Continuous weight `∈ [0, 1]` for grounding a trunk-attached stem as a
/// coalesced compound-stool column down to `root.position.y`.
/// Always `0.0` when `tree.basal_reiters.is_empty()` or `!parent_trunk`.
pub(super) fn column_weight(
    tree: &Tree,
    trunk_nodes: &[usize],
    parent_trunk: bool,
    attach: usize,
    first: usize,
    attach_pos: Vec3,
    away: Vec3,
) -> f64 {
    if !parent_trunk || tree.basal_reiters.is_empty() {
        return 0.0;
    }
    let root = &tree.nodes[0];
    let r_ref = wood_ref_radius(tree);
    if tree.is_basal_reiter(first) {
        smoothstep(0.14, 0.28, tree.nodes[first].start_radius / r_ref.max(1e-6))
    } else {
        let trunk_h = trunk_nodes.last().map_or(0.0, |&i| {
            (tree.nodes[i].position.y - root.position.y).max(0.0)
        });
        if trunk_h <= 1e-4 {
            return 0.0;
        }
        let maturity = basal_maturity(tree, r_ref);
        if maturity <= 0.0 {
            return 0.0;
        }
        let pr = tree.nodes[attach].radius;
        let rel_h = (attach_pos.y - root.position.y).max(0.0) / trunk_h;
        let low = 1.0 - smoothstep(0.24, 0.34, rel_h);
        let thick = smoothstep(0.30, 0.44, tree.nodes[first].radius / r_ref.max(1e-6));
        let codom = smoothstep(0.38, 0.54, tree.nodes[first].radius / pr.max(1e-6));
        let steep = smoothstep(0.55, 0.72, away.y);
        low * thick * codom * steep * maturity
    }
}

/// Continuous parenchyma-swell weight `∈ [0, 1]` derived from `tree.root_wood_radius`.
/// Strictly `0.0` (zero work, bit-identical surface) whenever `storage_parenchyma == 0.0`
/// (`root_wood_radius == 0.0` or `nodes[0].radius <= root_wood_radius`). Scale-invariant
/// because it depends only on the dimensionless ratio `r0 / r_wood`.
pub(super) fn parenchyma_swell_weight(tree: &Tree) -> f64 {
    if tree.root_wood_radius <= 0.0 || tree.nodes.is_empty() {
        return 0.0;
    }
    let r0 = tree.nodes[0].radius;
    if r0 <= tree.root_wood_radius {
        return 0.0;
    }
    smoothstep(1.02, 1.50, r0 / tree.root_wood_radius)
}

/// Smooth sub-diameter juvenile centerline jogs on thick stems (`basitony > 0` or
/// cambial parenchyma-swollen stems with `root_wood_radius > 0`) over a symmetric
/// arc-length window so cambial thickening never folds the outer wood surface back
/// across short flushes (`R · Δθ < Δs`) or creases thick swollen trunks into dark
/// circumferential bands. Strictly dormant (zero work, zero allocation) when both
/// `tree.basal_reiters.is_empty()` and `parenchyma_swell_weight(tree) == 0.0`.
pub(super) fn smooth_thick_centerline(
    tree: &Tree,
    path_nodes: &[usize],
    trunk: bool,
    pinned: &[bool],
    samples: &mut [Sample],
) {
    if tree.nodes.is_empty() || samples.len() < 4 {
        return;
    }
    let pw = parenchyma_swell_weight(tree);
    let basal_m = if tree.basal_reiters.is_empty() {
        0.0
    } else {
        basal_maturity(tree, wood_ref_radius(tree))
    };
    let maturity = basal_m.max(pw);
    if maturity <= 0.0 {
        return;
    }
    let start = if trunk && samples.len() > path_nodes.len() {
        2
    } else {
        1
    };
    let end = samples.len() - 1;
    if start >= end || !samples[start..end].iter().any(|s| s.r > 0.035) {
        return;
    }
    let s_lo = samples[start - 1].d;
    let s_hi = samples[end].d;
    if s_hi <= s_lo + 1e-6 {
        return;
    }
    let node_offset = samples.len() - path_nodes.len();
    let exit_cap = if !trunk && pw > 0.0 && !tree.is_basal_reiter(path_nodes[1]) {
        Some(samples[1].r)
    } else {
        None
    };
    let mut orig: Vec<(f64, Vec3, f64)> = Vec::with_capacity(samples.len() - (start - 1));
    // Keep 2 passes when only basal_maturity is active (bit-identical to prior basitony);
    // add 2 extra passes smoothly weighted by `pw` on massively swollen parenchyma columns
    // where `R = 0.5–0.75 m` spans 8–15 short annual flushes.
    let passes = if pw > 0.0 { 4 } else { 2 };
    let win_scale = 1.8 + 0.4 * pw;
    for pass in 0..passes {
        orig.clear();
        orig.extend(samples[start - 1..].iter().map(|s| (s.d, s.p, s.r)));
        let sample_at = |s_q: f64| -> (Vec3, f64) {
            let j = orig.partition_point(|&(d, _, _)| d < s_q);
            if j == 0 {
                return (orig[0].1, orig[0].2);
            }
            if j >= orig.len() {
                return (orig[orig.len() - 1].1, orig[orig.len() - 1].2);
            }
            let (d0, p0, r0) = orig[j - 1];
            let (d1, p1, r1) = orig[j];
            let span = d1 - d0;
            if span <= 1e-9 {
                (p1, r1)
            } else {
                let t = (s_q - d0) / span;
                (p0 + (p1 - p0) * t, r0 + (r1 - r0) * t)
            }
        };
        let pass_w = if pass < 2 { maturity } else { pw };
        for i in start..end {
            let node = path_nodes[i - node_offset];
            let is_pinned = pinned.get(node).copied().unwrap_or(false);
            let s_i = orig[i - (start - 1)].0;
            let p_0 = orig[i - (start - 1)].1;
            let r_0 = orig[i - (start - 1)].2;
            let avail = (s_i - s_lo).min(s_hi - s_i);
            let alpha_p = smoothstep(0.035, 0.085, r_0) * pass_w;
            if !is_pinned && alpha_p > 0.0 {
                let h = (win_scale * r_0).min(avail);
                if h > 1e-5 {
                    let p_m2 = sample_at(s_i - h).0;
                    let p_m1 = sample_at(s_i - 0.5 * h).0;
                    let p_p1 = sample_at(s_i + 0.5 * h).0;
                    let p_p2 = sample_at(s_i + h).0;
                    let avg = (p_m2 + p_m1 * 2.0 + p_0 * 4.0 + p_p1 * 2.0 + p_p2) * 0.1;
                    samples[i].p = p_0 + (avg - p_0) * alpha_p;
                }
            }
            // Smooth axial radius-slope corners (`d²R/ds²`) on thick parenchyma-swollen
            // stems so `socket_contact` never paints dark circumferential rings along
            // smooth swollen boles or primary boughs. Dormant (`pw == 0`) otherwise.
            if pw > 0.0 {
                let alpha_r = smoothstep(0.045, 0.12, r_0) * pw;
                if alpha_r > 0.0 {
                    let h_r = (1.6 * r_0).min(avail);
                    if h_r > 1e-5 {
                        let r_m2 = sample_at(s_i - h_r).1;
                        let r_m1 = sample_at(s_i - 0.5 * h_r).1;
                        let r_p1 = sample_at(s_i + 0.5 * h_r).1;
                        let r_p2 = sample_at(s_i + h_r).1;
                        let avg_r = (r_m2 + r_m1 * 2.0 + r_0 * 4.0 + r_p1 * 2.0 + r_p2) * 0.1;
                        samples[i].r = r_0 + (avg_r - r_0) * alpha_r;
                    }
                }
            }
        }
        // Preserve the pre-smoothing branch-exit ceiling through every radius-smoothing
        // pass so filtering never re-inflates `samples[1].r` above what `branch_run`
        // blended, while staying strictly continuous across the 0.035 m smoothing onset.
        if let Some(cap) = exit_cap {
            if samples[1].r > cap {
                samples[1].r = cap;
            }
        }
    }
}

/// Smooth exponential centerline shift and basal flare parameters for a
/// grounded compound-stool column. Computed solely from immutable tree nodes
/// so a bearer and every child run attached to it read the bit-identical shift.
struct ColumnShift {
    u_h: Vec3,
    y1: f64,
    push_1: f64,
    l_shift: f64,
    d_foot: f64,
    extra_r_0: f64,
    r_col_0: f64,
    l_flare: f64,
}

impl ColumnShift {
    fn offset_at(&self, y: f64) -> Vec3 {
        if self.push_1 <= 0.0 {
            return Vec3::ZERO;
        }
        let dy = (y - self.y1).max(0.0);
        let mag = self.push_1 * (-dy / self.l_shift).exp_fixed();
        Vec3::new(self.u_h.x * mag, 0.0, self.u_h.z * mag)
    }
}

/// Single canonical `ColumnShift` derivation shared by both `ground_column`
/// and `bearer_shift_at` so parent stations and child sockets always match
/// identically, even when centerline smoothing moves interior stations.
#[allow(clippy::too_many_arguments)]
fn column_shift_for_bearer(
    tree: &Tree,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    collars: &[buttress::TrunkCollar],
    bearer: &[usize],
    trunk_nodes: &[usize],
    flare: &impl Fn(f64) -> f64,
    stool_w: f64,
) -> ColumnShift {
    let nodes = &tree.nodes;
    let root = &nodes[0];
    let b_att = bearer[0];
    let b_first = bearer[1];
    let p1 = nodes[b_first].position;
    let pr = nodes[b_att].radius;
    let swelling = 1.0
        + (params.fork_swell - 1.0)
            * (-p1.distance(nodes[b_att].position) / pr.max(1e-9)).exp_fixed();
    let r1 = nodes[b_first].radius * swelling * flare(p1.y);
    let p2 = bearer.get(2).map(|&i| nodes[i].position);
    let u_h = horizontal_dir(
        nodes,
        trunk_nodes,
        bearer.iter().skip(1).take(4).map(|&i| nodes[i].position),
    );

    let depth = fluting::skin_depth(params, extra.furrow_depth);
    let trough = (1.0 - depth).max(0.25);
    let r_core_0 = root.radius * flare(root.position.y);
    let trunk_outer_0 = trunk_outer_radius(collars, r_core_0, root.position.y, u_h, depth);

    let y1_rel = (p1.y - root.position.y).max(0.0);
    let h1_nat = (p1.x - root.position.x) * u_h.x + (p1.z - root.position.z) * u_h.z;
    // Match the natural outward lean of `p1 -> p2` down to `y = root.y` so
    // `tangent(0) ≈ tangent(1)` and ring `0` never bends underneath ring `1`
    // into a ground-clamped rim ledge.
    let slope = p2.map_or(0.0, |q| {
        let dy = (q.y - p1.y).max(0.05);
        let h2 = (q.x - root.position.x) * u_h.x + (q.z - root.position.z) * u_h.z;
        ((h2 - h1_nat) / dy).clamp(0.0, 0.65)
    });
    let cos_tilt = 1.0 / (1.0 + slope * slope).sqrt();
    let r_nat_0 = (r1 * (flare(root.position.y) / flare(p1.y).max(1e-6)))
        .max(r1)
        .min(0.92 * r_core_0);
    let (_, trunk_core_1) = trunk_section_at_y(nodes, trunk_nodes, p1.y, flare);
    let h1_need = (trunk_outer_0 + 0.05 * r_nat_0 - r_nat_0 * cos_tilt * trough)
        .clamp(0.0, 0.86 * trunk_core_1);
    let stool_h = (3.2 * root.radius).max(0.45);
    // C¹ smooth attenuation across `stool_h` so elongation or parameter walks
    // never jump when `y1_rel` crosses the stool-zone transition.
    let in_stool = 1.0 - smoothstep(0.75 * stool_h, 1.25 * stool_h, y1_rel);
    let push_1 = stool_w * in_stool * (h1_need - h1_nat).max(0.0);
    let h1_after = h1_nat + push_1;
    // Place `p0` along the backward ray of `p1 -> p2` so `h0 <= h1`, clamped
    // inside `[0, 0.86 * r_core_0]`, keeping `h_front(0) <= h_front(1)`.
    let back_step = (slope * y1_rel).min(0.45 * r_core_0);
    let d_foot = (h1_after - back_step)
        .clamp(0.0, 0.86 * r_core_0)
        .min(h1_after.max(0.0));
    let r_need_1 = ((trunk_outer_0 + 0.05 * r_nat_0 - h1_after) / (cos_tilt * trough)).max(r_nat_0);
    let r_col_0 = r_need_1.min(0.98 * r_core_0);
    let extra_r_0 = (r_col_0 - r_nat_0).max(0.0);
    ColumnShift {
        u_h,
        y1: p1.y,
        push_1,
        l_shift: (3.6 * root.radius).max(0.90),
        d_foot,
        extra_r_0,
        r_col_0,
        l_flare: (2.2 * root.radius).max(0.65),
    }
}

/// Evaluate the horizontal centerline shift applied to a trunk-attached
/// compound-stool bearer at height `y`, so child runs attached to that bearer
/// remain centered on its swept wood. Returns `Vec3::ZERO` when dormant.
#[allow(clippy::too_many_arguments)]
pub(super) fn bearer_shift_at(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    bearer: &[usize],
    trunk_nodes: &[usize],
    flare: &impl Fn(f64) -> f64,
    stool_w: f64,
    y: f64,
) -> Vec3 {
    if stool_w <= 0.0 || tree.basal_reiters.is_empty() || bearer.len() < 2 {
        return Vec3::ZERO;
    }
    let collars = buttress::trunk_collars(tree, height, params);
    let cs = column_shift_for_bearer(
        tree,
        params,
        extra,
        &collars,
        bearer,
        trunk_nodes,
        flare,
        stool_w,
    );
    cs.offset_at(y)
}

/// Project a codominant basal or low-fork stem onto a grounded compound-stool
/// column after centerline smoothing using `C^∞` exponential horizontal shift
/// and basal flare decay so:
/// 1. Its outer face clears the trunk's flared, lobed, and buttressed skirt at
///    every height down to `y = root.y` (no mid-air semicircular cutout).
/// 2. Its basal tangent aligns with `p1 -> p2` (`h0 <= h1`, `h_front(0) <= h_front(1)`)
///    and upper stations never fold inward (no ground-clamped rim ledge).
/// 3. Its centerline stays deeply fused inside the shared root stool (`<= 0.86 r_core_0`).
#[allow(clippy::too_many_arguments)]
pub(super) fn ground_column(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    path_nodes: &[usize],
    parent_nodes: &[usize],
    flare: &impl Fn(f64) -> f64,
    stool_w: f64,
    samples: &mut [Sample],
) {
    if stool_w <= 0.0 || samples.len() < 2 || path_nodes.len() != samples.len() {
        return;
    }
    let nodes = &tree.nodes;
    let root = &nodes[0];
    let collars = buttress::trunk_collars(tree, height, params);
    let mut cs = column_shift_for_bearer(
        tree,
        params,
        extra,
        &collars,
        path_nodes,
        parent_nodes,
        flare,
        stool_w,
    );

    // Ensure intermediate stations in the lower buttress zone also clear the
    // trunk skirt smoothly by raising `extra_r_0` with C¹ zone attenuation.
    let depth = fluting::skin_depth(params, extra.furrow_depth);
    let trough = (1.0 - depth).max(0.25);
    let stool_h = (3.2 * root.radius).max(0.45);
    let stool_hi = 1.25 * stool_h;
    let r_core_0 = root.radius * flare(root.position.y);
    for (&node_idx, s) in path_nodes.iter().zip(samples.iter()).skip(1) {
        let dy = (s.p.y - root.position.y).max(0.0);
        if dy >= stool_hi {
            break;
        }
        let in_zone = 1.0 - smoothstep(0.75 * stool_h, stool_hi, dy);
        let p_shifted = s.p + cs.offset_at(nodes[node_idx].position.y);
        let (trunk_c, trunk_core_r) = trunk_section_at_y(nodes, parent_nodes, p_shifted.y, flare);
        let trunk_outer = trunk_outer_radius(&collars, trunk_core_r, p_shifted.y, cs.u_h, depth);
        let h_k = (p_shifted.x - trunk_c.x) * cs.u_h.x + (p_shifted.z - trunk_c.z) * cs.u_h.z;
        let decay = (-dy / cs.l_flare).exp_fixed();
        let w_st = in_zone * smoothstep(0.10, 0.25, decay);
        let r_curr = s.r + stool_w * cs.extra_r_0 * decay;
        let deficit = (trunk_outer + 0.03 * r_curr) - (h_k + r_curr * trough);
        if deficit > 0.0 && w_st > 0.0 {
            let add_0 = w_st * deficit / (trough * decay * stool_w);
            let max_extra = (0.98 * r_core_0 - (cs.r_col_0 - cs.extra_r_0)).max(0.0);
            cs.extra_r_0 = (cs.extra_r_0 + add_0).min(max_extra);
            cs.r_col_0 = (cs.r_col_0 + add_0).min(0.98 * r_core_0);
        }
    }

    // Apply smooth exponential horizontal shift (keyed on canonical node height
    // to match `bearer_shift_at` bit-for-bit) and smooth basal flare to `k >= 1`.
    for (&node_idx, s) in path_nodes.iter().zip(samples.iter_mut()).skip(1) {
        let dy = (s.p.y - root.position.y).max(0.0);
        s.p += cs.offset_at(nodes[node_idx].position.y);
        if cs.extra_r_0 > 0.0 {
            s.r += stool_w * cs.extra_r_0 * (-dy / cs.l_flare).exp_fixed();
        }
    }

    let h1_actual = (samples[1].p.x - root.position.x) * cs.u_h.x
        + (samples[1].p.z - root.position.z) * cs.u_h.z;
    let d_foot = cs.d_foot.min(h1_actual.max(0.0));
    let p_ground = Vec3::new(
        root.position.x + cs.u_h.x * d_foot,
        root.position.y,
        root.position.z + cs.u_h.z * d_foot,
    );
    // Keep `r_col_0` flush with `samples[1].r` so ring `0` never overhangs
    // ring `1` into a horizontal skirt rim when `samples[1]` approaches grade.
    let r_foot = cs.r_col_0.min(samples[1].r * 1.06).max(samples[1].r);
    let s0 = &mut samples[0];
    s0.p = s0.p + (p_ground - s0.p) * stool_w;
    s0.r = s0.r + (r_foot - s0.r) * stool_w;
    s0.d *= 1.0 - stool_w;
    if samples[1].r > samples[0].r {
        if tree.is_basal_reiter(path_nodes[1]) {
            samples[1].r = samples[0].r;
        } else {
            samples[1].r += (samples[0].r - samples[1].r) * stool_w;
        }
    }
}

/// Conservative outer trunk radius in the stem's front sector (`0°, ±18°, ±34°`),
/// accounting for primary root buttress ribs and outer lobe crests.
fn trunk_outer_radius(
    collars: &[buttress::TrunkCollar],
    trunk_core_r: f64,
    y: f64,
    u_h: Vec3,
    depth: f64,
) -> f64 {
    let mut max_m = 0.0_f64;
    if !collars.is_empty() {
        const SECTOR: [(f64, f64); 5] = [
            (1.0, 0.0),
            (0.951_056_5, 0.309_017_0),
            (0.951_056_5, -0.309_017_0),
            (0.829_037_6, 0.559_192_9),
            (0.829_037_6, -0.559_192_9),
        ];
        for &(c, s) in &SECTOR {
            let dir = Vec3::new(u_h.x * c - u_h.z * s, 0.0, u_h.x * s + u_h.z * c);
            let m = buttress::eval(collars, y, dir, Vec3::ZERO).0;
            max_m = max_m.max(m);
        }
    }
    (trunk_core_r + max_m) * (1.0 + depth)
}

fn horizontal_dir(
    nodes: &[Node],
    trunk_nodes: &[usize],
    positions: impl Iterator<Item = Vec3>,
) -> Vec3 {
    let dummy_flare = |_: f64| 1.0;
    for p in positions {
        let (tc, _) = trunk_section_at_y(nodes, trunk_nodes, p.y, &dummy_flare);
        let dx = p.x - tc.x;
        let dz = p.z - tc.z;
        let h = dx.hypot(dz);
        if h > 1e-4 {
            return Vec3::new(dx / h, 0.0, dz / h);
        }
    }
    Vec3::X
}

/// Linearly interpolate the trunk centerline and flared core radius at height `y`.
fn trunk_section_at_y(
    nodes: &[Node],
    trunk_nodes: &[usize],
    y: f64,
    flare: &impl Fn(f64) -> f64,
) -> (Vec3, f64) {
    if trunk_nodes.is_empty() {
        return (Vec3::ZERO, 0.0);
    }
    let first = &nodes[trunk_nodes[0]];
    if y <= first.position.y || trunk_nodes.len() == 1 {
        return (first.position, first.radius * flare(y));
    }
    for pair in trunk_nodes.windows(2) {
        let a = &nodes[pair[0]];
        let b = &nodes[pair[1]];
        if y <= b.position.y {
            let dy = b.position.y - a.position.y;
            let t = if dy > 1e-9 {
                ((y - a.position.y) / dy).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let pos = a.position + (b.position - a.position) * t;
            let r = (a.radius + (b.radius - a.radius) * t) * flare(y);
            return (pos, r);
        }
    }
    let last = &nodes[*trunk_nodes.last().unwrap()];
    (last.position, last.radius * flare(y))
}
