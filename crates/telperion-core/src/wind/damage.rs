//! Progressive chopping, structural notch weakening, and fracture events (`R3`).
//!
//! Each axe swing injects a physical angular-velocity shockwave into the struck
//! limb and coupled intact subtree, accumulates normalized cut depth `0.0 -> 1.0`
//! scaled by the real curve cross-section diameter `2 * r(s)`, weakens local
//! cantilever flexural rigidity `EI` as `(1 - d)^3`, and emits a structured
//! `FractureEvent` with the attachment-filtered severed limb set and exact
//! `Solid` cut region when `cut_depth >= 1.0`.

use super::{
    math::{clamp_vec, V3},
    Limb,
};
use crate::{Error, Result, Solid};

/// Floor on remaining flexural rigidity `EI_eff / EI_0` just prior to sever,
/// keeping the spring-damper ODE numerically well-conditioned.
const MIN_STIFFNESS_FACTOR: f32 = 0.08;
/// Assumed green-wood density (kg/m³) for rotational impulse scaling.
const WOOD_DENSITY: f32 = 720.0;
/// Cap on single-strike angular velocity impulse (rad/s) for thin twigs.
const MAX_STRIKE_OMEGA: f32 = 14.0;
/// Minimum trunk stump height above ground (metres) for a clean fell cut plane.
const MIN_STUMP_HEIGHT_M: f32 = 0.15;

/// One sampled curve ring stored along a simulated limb (`centre`, `radius`, `arc_frac`).
#[derive(Clone, Copy, Debug)]
pub(super) struct LimbSample {
    pub pos: V3,
    pub radius: f32,
    /// Normalized arc-length coordinate in `[0.0, 1.0]` along the curve run.
    pub frac: f32,
}

/// Read-only geometric metadata for one simulated limb in `WindSolver`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimbInfo {
    pub limb_id: u32,
    pub parent: u32,
    pub order: u32,
    pub is_trunk: bool,
    pub pivot: [f32; 3],
    pub dir: [f32; 3],
    pub length: f32,
    pub radius: f32,
}

/// Real interpolated curve geometry at fraction `s` along a simulated limb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimbSection {
    pub position: [f32; 3],
    pub tangent: [f32; 3],
    pub radius: f32,
}

/// Structural damage state for one limb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimbDamage {
    pub limb_id: u32,
    /// Accumulated normalized cut depth in `[0.0, 1.0]` (`1.0` = fractured).
    pub cut_depth: f32,
    /// Arc/chord fraction along the limb where the deepest notch sits.
    pub cut_chord_s: f32,
    /// Remaining flexural rigidity fraction `EI_eff / EI_0` in `[0.08, 1.0]`.
    pub stiffness_factor: f32,
    /// Unit direction of the notch blow in tree-local space (droop bias).
    pub notch_dir: [f32; 3],
    /// True once this limb (or an ancestor above its attachment) has fractured.
    pub severed: bool,
}

impl LimbDamage {
    fn intact(limb_id: u32) -> Self {
        Self {
            limb_id,
            cut_depth: 0.0,
            cut_chord_s: 0.0,
            stiffness_factor: 1.0,
            notch_dir: [0.0; 3],
            severed: false,
        }
    }
}

/// Per-tree damage tracker owned by `WindSolver`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeDamageState {
    limbs: Vec<LimbDamage>,
    total_strikes: u32,
    any_damage: bool,
}

impl TreeDamageState {
    pub(super) fn reset(&mut self, limb_count: usize) {
        self.limbs.clear();
        self.limbs
            .extend((0..limb_count as u32).map(LimbDamage::intact));
        self.total_strikes = 0;
        self.any_damage = false;
    }

    pub fn is_damaged(&self) -> bool {
        self.any_damage
    }

    pub fn total_strikes(&self) -> u32 {
        self.total_strikes
    }

    pub fn limb_damage(&self, limb_id: u32) -> Option<LimbDamage> {
        self.limbs.get(limb_id as usize).copied()
    }

    pub fn cut_depth(&self, limb_id: u32) -> f32 {
        self.limbs
            .get(limb_id as usize)
            .map_or(0.0, |d| d.cut_depth)
    }

    pub fn stiffness_factor(&self, limb_id: u32) -> f32 {
        self.limbs
            .get(limb_id as usize)
            .map_or(1.0, |d| d.stiffness_factor)
    }

    pub fn is_severed(&self, limb_id: u32) -> bool {
        self.limbs.get(limb_id as usize).is_some_and(|d| d.severed)
    }

    pub fn all(&self) -> &[LimbDamage] {
        &self.limbs
    }
}

/// Whether a fracture severed a branch (pruning) or felled the trunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FractureKind {
    BranchSever,
    TrunkFell,
}

/// Emitted when a limb's accumulated cut depth reaches `>= 1.0`.
#[derive(Clone, Debug, PartialEq)]
pub struct FractureEvent {
    pub kind: FractureKind,
    pub limb_id: u32,
    pub chord_s: f32,
    /// Cut origin in tree-local Y-up metres (above buttress stump for `TrunkFell`).
    pub cut_point: [f32; 3],
    /// Unit normal along the severed axis pointing toward the detached side.
    pub cut_normal: [f32; 3],
    /// Real cross-section radius at the cut plane in metres.
    pub cut_radius: f32,
    /// Normalized strike direction in tree-local space (fell / throw direction).
    pub impulse_dir: [f32; 3],
    /// Struck limb and intact descendants attached beyond the cut, in topological order.
    pub severed_limbs: Vec<u32>,
    /// Exact `Solid` cut region to pass to `GrowthSession::cut` for epicormic regrowth.
    pub cut_region: Solid,
}

/// Summary returned immediately by `WindSolver::apply_strike`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StrikeResult {
    pub limb_id: u32,
    pub cut_depth: f32,
    pub stiffness_factor: f32,
    pub fractured: bool,
}

/// Remaining flexural rigidity ratio for a notched circular section:
/// `I_rem / I_0 ≈ (1 - d)^3`, floored at `MIN_STIFFNESS_FACTOR`.
#[inline]
pub(super) fn stiffness_from_cut(cut_depth: f32) -> f32 {
    let rem = if cut_depth >= 1.0 {
        0.0
    } else if cut_depth <= 0.0 {
        1.0
    } else {
        1.0 - cut_depth
    };
    let raw = rem * rem * rem;
    if raw < MIN_STIFFNESS_FACTOR {
        MIN_STIFFNESS_FACTOR
    } else {
        raw
    }
}

/// Samples the actual curve centreline position, unit tangent, and real radius
/// at normalized fraction `s` in `[0.0, 1.0]` along `limb`.
pub(super) fn sample_limb(limb: &Limb, s: f32) -> LimbSection {
    let s = if s < 0.0 {
        0.0
    } else if s > 1.0 {
        1.0
    } else {
        s
    };
    let pts = &limb.profile;
    if pts.len() < 2 {
        let len = 1.0 / limb.inv_len;
        let pos = limb.pivot.add(limb.dir.scale(s * len));
        return LimbSection {
            position: [pos.0, pos.1, pos.2],
            tangent: [limb.dir.0, limb.dir.1, limb.dir.2],
            radius: limb.radius,
        };
    }
    let mut seg = pts.len() - 2;
    for k in 0..pts.len() - 1 {
        if s <= pts[k + 1].frac {
            seg = k;
            break;
        }
    }
    let a = pts[seg];
    let b = pts[seg + 1];
    let span = b.frac - a.frac;
    let t = if span > 1e-6 {
        ((s - a.frac) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let pos = a.pos.add(b.pos.sub(a.pos).scale(t));
    let radius = a.radius + (b.radius - a.radius) * t;
    let diff = b.pos.sub(a.pos);
    let dlen = diff.len();
    let tan = if dlen > 1e-6 {
        diff.scale(1.0 / dlen)
    } else {
        limb.dir
    };
    LimbSection {
        position: [pos.0, pos.1, pos.2],
        tangent: [tan.0, tan.1, tan.2],
        radius: radius.max(0.0005),
    }
}

/// Nearest normalized curve fraction `s` along `parent` where `point` attaches.
fn nearest_curve_frac(parent: &Limb, point: V3) -> f32 {
    let pts = &parent.profile;
    if pts.len() < 2 {
        let proj = point.sub(parent.pivot).dot(parent.dir);
        return (proj * parent.inv_len).clamp(0.0, 1.0);
    }
    let mut best_d2 = f32::INFINITY;
    let mut best_s = 0.0f32;
    for k in 0..pts.len() - 1 {
        let a = pts[k];
        let b = pts[k + 1];
        let ab = b.pos.sub(a.pos);
        let ab2 = ab.len_sq();
        let t = if ab2 > 1e-10 {
            (point.sub(a.pos).dot(ab) / ab2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let q = a.pos.add(ab.scale(t));
        let d2 = point.sub(q).len_sq();
        if d2 < best_d2 {
            best_d2 = d2;
            best_s = a.frac + (b.frac - a.frac) * t;
        }
    }
    best_s
}

/// Applies one physical axe/pruning strike, returning the updated strike state
/// and an optional `FractureEvent` when `cut_depth` reaches `1.0`.
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_strike(
    limbs: &mut [Limb],
    order: &[u32],
    damage: &mut TreeDamageState,
    limb_id: u32,
    chord_s: f32,
    local_dir: [f32; 3],
    impulse_ns: f32,
    cut_depth_m: f32,
) -> Result<(StrikeResult, Option<FractureEvent>)> {
    let idx = limb_id as usize;
    if idx >= limbs.len() {
        return Err(Error::InvalidValue {
            field: "strike.limb_id",
            value: format!("{limb_id}"),
        });
    }
    if !chord_s.is_finite() || !(0.0..=1.0).contains(&chord_s) {
        return Err(Error::InvalidValue {
            field: "strike.chord_s",
            value: format!("{chord_s}"),
        });
    }
    if !local_dir.iter().all(|v| v.is_finite()) {
        return Err(Error::InvalidValue {
            field: "strike.local_dir",
            value: format!("{local_dir:?}"),
        });
    }
    let dlen =
        (local_dir[0] * local_dir[0] + local_dir[1] * local_dir[1] + local_dir[2] * local_dir[2])
            .sqrt();
    if !dlen.is_finite() || dlen <= 1e-8 {
        return Err(Error::InvalidValue {
            field: "strike.local_dir",
            value: format!("{local_dir:?}"),
        });
    }
    if !impulse_ns.is_finite() || impulse_ns < 0.0 {
        return Err(Error::InvalidValue {
            field: "strike.impulse_ns",
            value: format!("{impulse_ns}"),
        });
    }
    if !cut_depth_m.is_finite() || cut_depth_m < 0.0 {
        return Err(Error::InvalidValue {
            field: "strike.cut_depth",
            value: format!("{cut_depth_m}"),
        });
    }

    if damage.limbs.len() != limbs.len() {
        damage.reset(limbs.len());
    }

    let existing = damage.limbs[idx];
    if existing.severed {
        return Ok((
            StrikeResult {
                limb_id,
                cut_depth: existing.cut_depth,
                stiffness_factor: existing.stiffness_factor,
                fractured: false,
            },
            None,
        ));
    }

    let dir_unit = V3(
        local_dir[0] / dlen,
        local_dir[1] / dlen,
        local_dir[2] / dlen,
    );
    let len = 1.0 / limbs[idx].inv_len;
    let is_trunk = limbs[idx].is_trunk || limbs[idx].order == 0;
    let stump_min = (0.5 * limbs[idx].radius).max(MIN_STUMP_HEIGHT_M);
    let parent_idx = limbs[idx].parent as usize;
    let effective_s = {
        let parent_prof = if !is_trunk && parent_idx < limbs.len() {
            Some(&limbs[parent_idx])
        } else {
            None
        };
        let trunk_prof = if !is_trunk { limbs.first() } else { None };
        resolve_effective_s(
            &limbs[idx],
            chord_s,
            is_trunk,
            stump_min,
            parent_prof,
            trunk_prof,
        )
    };
    let section = sample_limb(&limbs[idx], effective_s);
    let r_seg = section.radius;
    let trunk_cut_y = section.position[1].max(stump_min);

    // Collect struck limb + intact descendants attached BEYOND the effective cut position
    // (excluding any limb that was already severed earlier!).
    let mut detached = vec![false; limbs.len()];
    let mut depth_from_hit = vec![0u32; limbs.len()];
    detached[idx] = true;
    let mut severed_limbs = vec![limb_id];
    for &u in order {
        let ui = u as usize;
        if ui == idx || damage.limbs[ui].severed {
            continue;
        }
        let p = limbs[ui].parent;
        if p == u32::MAX || !detached[p as usize] {
            continue;
        }
        if p == limb_id {
            // Direct child of the struck limb: include only if attached on the detached side.
            let attached_beyond = if is_trunk {
                limbs[ui].pivot.1 >= trunk_cut_y - 1e-3
            } else {
                nearest_curve_frac(&limbs[idx], limbs[ui].pivot) >= effective_s - 1e-3
            };
            if !attached_beyond {
                continue;
            }
        }
        detached[ui] = true;
        depth_from_hit[ui] = depth_from_hit[p as usize] + 1;
        severed_limbs.push(u);
    }

    // 1. Inject localized physical angular-velocity impulse + coupled shockwave
    //    into intact descendants beyond the strike.
    if impulse_ns > 0.0 {
        let r_inertia = r_seg.max(0.005);
        let mass = WOOD_DENSITY * std::f32::consts::PI * r_inertia * r_inertia * len;
        let inertia = ((1.0 / 3.0) * mass * len * len).max(0.05);
        let lever = (chord_s * len).max(0.15 * len);
        let dir_rest = limbs[idx].base_quat.conj().rotate(dir_unit);
        let axis = limbs[idx].dir.cross(dir_rest);
        let axis = if axis.len_sq() < 1e-6 {
            let perp = if limbs[idx].dir.1.abs() < 0.9 {
                limbs[idx].dir.cross(V3::Y)
            } else {
                limbs[idx].dir.cross(V3(1.0, 0.0, 0.0))
            };
            perp.scale(1.0 / perp.len().max(1e-6))
        } else {
            axis
        };
        let d_omega_mag = (impulse_ns * lever / inertia).min(MAX_STRIKE_OMEGA);
        let direct_kick = clamp_vec(
            axis.scale(d_omega_mag.max(impulse_ns * 0.004 * limbs[idx].compliance)),
            MAX_STRIKE_OMEGA,
        );
        limbs[idx].vel = limbs[idx].vel.add(direct_kick);

        for &u in &severed_limbs[1..] {
            let ui = u as usize;
            let hop = depth_from_hit[ui] as f32;
            let child_len = 1.0 / limbs[ui].inv_len;
            let child_r = limbs[ui].radius.max(0.005);
            let child_mass = WOOD_DENSITY * std::f32::consts::PI * child_r * child_r * child_len;
            let child_inertia = ((1.0 / 3.0) * child_mass * child_len * child_len).max(0.02);
            let attenuation = 1.0 / (1.0 + 0.35 * hop);
            let child_dir_rest = limbs[ui].base_quat.conj().rotate(dir_unit);
            let mut child_axis = limbs[ui].dir.cross(child_dir_rest);
            if child_axis.len_sq() < 1e-6 {
                child_axis = limbs[ui].dir.cross(V3::Y);
            }
            let shock = (impulse_ns * 0.18 * attenuation * (r_inertia / child_r).sqrt()
                / child_inertia.sqrt())
            .min(MAX_STRIKE_OMEGA);
            let kick = clamp_vec(child_axis.scale(shock), MAX_STRIKE_OMEGA);
            limbs[ui].vel = limbs[ui].vel.add(kick);
        }

        // Transmit a damped reaction impulse to an intact parent bough.
        let parent = limbs[idx].parent;
        if parent != u32::MAX && !damage.limbs[parent as usize].severed {
            let pi = parent as usize;
            let p_dir_rest = limbs[pi].base_quat.conj().rotate(dir_unit);
            let p_axis = limbs[pi].dir.cross(p_dir_rest);
            let reaction = clamp_vec(
                p_axis.scale(0.25 * direct_kick.len() * (r_inertia / limbs[pi].radius.max(0.005))),
                MAX_STRIKE_OMEGA * 0.5,
            );
            limbs[pi].vel = limbs[pi].vel.add(reaction);
        }
    }

    // 2. Accumulate structural cut depth scaled by the real curve diameter `2 * r_seg`.
    damage.total_strikes = damage.total_strikes.saturating_add(1);
    let delta_norm = cut_depth_m / (2.0 * r_seg);
    let new_depth = (existing.cut_depth + delta_norm).min(1.0);
    let new_stiffness = stiffness_from_cut(new_depth);
    let fractured = new_depth >= 1.0;

    if delta_norm > 0.0 {
        damage.any_damage = true;
    }

    let entry = &mut damage.limbs[idx];
    entry.cut_depth = new_depth;
    entry.cut_chord_s = effective_s;
    entry.stiffness_factor = new_stiffness;
    entry.notch_dir = [dir_unit.0, dir_unit.1, dir_unit.2];

    let event = if fractured {
        for &u in &severed_limbs {
            damage.limbs[u as usize].severed = true;
            damage.limbs[u as usize].stiffness_factor = MIN_STIFFNESS_FACTOR;
        }
        let raw_pt = V3(
            section.position[0],
            section.position[1],
            section.position[2],
        );
        let tan_v = V3(section.tangent[0], section.tangent[1], section.tangent[2]);
        let (kind, cut_point, cut_normal, cut_region) = if is_trunk {
            let cut_pt = [raw_pt.0, trunk_cut_y, raw_pt.2];
            let region = Solid::from_world(
                [0.0; 3],
                0.0,
                &[(
                    [cut_pt[0] as f64, cut_pt[1] as f64, cut_pt[2] as f64],
                    [0.0, -1.0, 0.0],
                )],
            );
            (FractureKind::TrunkFell, cut_pt, [0.0, 1.0, 0.0], region)
        } else {
            let parent_prof = if parent_idx < limbs.len() {
                Some(&limbs[parent_idx])
            } else {
                None
            };
            let trunk_prof = limbs.first();
            let region = branch_cut_solid(raw_pt, tan_v, r_seg, parent_prof, trunk_prof);
            (
                FractureKind::BranchSever,
                [raw_pt.0, raw_pt.1, raw_pt.2],
                [tan_v.0, tan_v.1, tan_v.2],
                region,
            )
        };
        Some(FractureEvent {
            kind,
            limb_id,
            chord_s: effective_s,
            cut_point,
            cut_normal,
            cut_radius: r_seg,
            impulse_dir: [dir_unit.0, dir_unit.1, dir_unit.2],
            severed_limbs,
            cut_region,
        })
    } else {
        None
    };

    Ok((
        StrikeResult {
            limb_id,
            cut_depth: new_depth,
            stiffness_factor: new_stiffness,
            fractured,
        },
        event,
    ))
}

/// Computes the tight oriented-box half-extents `(half_along, half_across)` for
/// a branch cut at cross-section `radius`, kept small on thin twigs so it severs
/// only the struck branch without clipping the trunk or distant boughs.
fn branch_cut_extents(radius: f32) -> (f32, f32) {
    let half_along = (radius * 1.6).max(0.025);
    let half_across = (radius * 1.8).max(0.025);
    (half_along, half_across)
}

/// Nearest point and interpolated radius on `limb`'s polyline to `point`.
fn nearest_on_limb(limb: &Limb, point: V3) -> (V3, f32) {
    let pts = &limb.profile;
    if pts.len() < 2 {
        let len = 1.0 / limb.inv_len;
        let s = (point.sub(limb.pivot).dot(limb.dir) * limb.inv_len).clamp(0.0, 1.0);
        return (limb.pivot.add(limb.dir.scale(s * len)), limb.radius);
    }
    let mut best_d2 = f32::INFINITY;
    let mut best_q = pts[0].pos;
    let mut best_r = pts[0].radius;
    for k in 0..pts.len() - 1 {
        let a = pts[k];
        let b = pts[k + 1];
        let ab = b.pos.sub(a.pos);
        let ab2 = ab.len_sq();
        let t = if ab2 > 1e-10 {
            (point.sub(a.pos).dot(ab) / ab2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let q = a.pos.add(ab.scale(t));
        let d2 = point.sub(q).len_sq();
        if d2 < best_d2 {
            best_d2 = d2;
            best_q = q;
            best_r = a.radius + (b.radius - a.radius) * t;
        }
    }
    (best_q, best_r)
}

/// Finds the nearest simulated limb and exact arc fraction `s` in `[0, 1]` to
/// `local_point` by testing every deformed segment of each limb's retained
/// curve polyline and ranking by signed bark-surface distance (`dist - radius`).
pub(super) fn pick_limb(
    limbs: &[Limb],
    poses: &[super::LimbPose],
    local_point: [f32; 3],
    allowed_limbs: Option<&[u32]>,
) -> Option<(u32, f32)> {
    let q = V3(local_point[0], local_point[1], local_point[2]);
    let mut best_score = f32::INFINITY;
    let mut best: Option<(u32, f32)> = None;

    let mut check_one = |i: usize| {
        let Some(limb) = limbs.get(i) else { return };
        let pose = poses.get(i);
        let deform = |p: V3| -> V3 {
            if let Some(lp) = pose {
                let (d, _) = lp.deform([p.0, p.1, p.2]);
                V3(d[0], d[1], d[2])
            } else {
                p
            }
        };
        let pts = &limb.profile;
        if pts.len() < 2 {
            let len = 1.0 / limb.inv_len;
            let a = deform(limb.pivot);
            let b = deform(limb.pivot.add(limb.dir.scale(len)));
            let ab = b.sub(a);
            let ab2 = ab.len_sq();
            let t = if ab2 > 1e-10 {
                (q.sub(a).dot(ab) / ab2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let dist = q.sub(a.add(ab.scale(t))).len();
            let score = dist - limb.radius;
            if score < best_score {
                best_score = score;
                best = Some((i as u32, t));
            }
            return;
        }
        let mut prev_p = deform(pts[0].pos);
        let mut prev_f = pts[0].frac;
        let mut prev_r = pts[0].radius;
        for sample in &pts[1..] {
            let cur_p = deform(sample.pos);
            let ab = cur_p.sub(prev_p);
            let ab2 = ab.len_sq();
            let t = if ab2 > 1e-10 {
                (q.sub(prev_p).dot(ab) / ab2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let dist = q.sub(prev_p.add(ab.scale(t))).len();
            let seg_r = prev_r + (sample.radius - prev_r) * t;
            let score = dist - seg_r;
            if score < best_score {
                best_score = score;
                best = Some((
                    i as u32,
                    (prev_f + (sample.frac - prev_f) * t).clamp(0.0, 1.0),
                ));
            }
            prev_p = cur_p;
            prev_f = sample.frac;
            prev_r = sample.radius;
        }
    };

    if let Some(allowed) = allowed_limbs {
        for &id in allowed {
            check_one(id as usize);
        }
    } else {
        for i in 0..limbs.len() {
            check_one(i);
        }
    }
    best
}

/// Resolves the single effective arc-length fraction `s` for a strike:
/// - On a trunk, lifts low buttress strikes (`y < stump_min`) to the exact
///   profile station where `y == stump_min`.
/// - On a branch, advances collar strikes inside the parent/trunk bark radius
///   to the exposed collar station just outside the parent bark.
fn resolve_effective_s(
    limb: &Limb,
    chord_s: f32,
    is_trunk: bool,
    stump_min: f32,
    parent: Option<&Limb>,
    trunk: Option<&Limb>,
) -> f32 {
    let raw = sample_limb(limb, chord_s);
    if is_trunk {
        if raw.position[1] >= stump_min {
            return chord_s;
        }
        let pts = &limb.profile;
        if pts.len() >= 2 {
            for k in 0..pts.len() - 1 {
                let a = pts[k];
                let b = pts[k + 1];
                if b.frac < chord_s {
                    continue;
                }
                if a.pos.1 >= stump_min {
                    return a.frac.max(chord_s);
                }
                if b.pos.1 >= stump_min {
                    let dy = b.pos.1 - a.pos.1;
                    let t = if dy > 1e-6 {
                        ((stump_min - a.pos.1) / dy).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    return (a.frac + (b.frac - a.frac) * t).max(chord_s);
                }
            }
        }
        return chord_s;
    }

    let clears = |p: V3| -> bool {
        let ok = |avoid: Option<&Limb>| -> bool {
            let Some(av) = avoid else { return true };
            let (q, r_av) = nearest_on_limb(av, p);
            p.sub(q).len() >= r_av + 0.015
        };
        ok(trunk) && ok(parent)
    };
    let raw_pt = V3(raw.position[0], raw.position[1], raw.position[2]);
    if clears(raw_pt) {
        return chord_s;
    }
    if let Some(sample) = limb
        .profile
        .iter()
        .find(|pt| pt.frac >= chord_s && clears(pt.pos))
    {
        return sample.frac;
    }
    chord_s
}

/// Builds a tight oriented-box `Solid` at the resolved curve `cut_point` along
/// `axis`, clipped by parent and trunk exclusion planes so a `BranchSever` cut
/// never accidentally severs the trunk or parent bough.
fn branch_cut_solid(
    cut_point: V3,
    axis: V3,
    radius: f32,
    parent: Option<&Limb>,
    trunk: Option<&Limb>,
) -> Solid {
    let a = [axis.0 as f64, axis.1 as f64, axis.2 as f64];
    let alen = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-12);
    let u = [a[0] / alen, a[1] / alen, a[2] / alen];
    let up = if u[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let cross = |p: [f64; 3], q: [f64; 3]| {
        [
            p[1] * q[2] - p[2] * q[1],
            p[2] * q[0] - p[0] * q[2],
            p[0] * q[1] - p[1] * q[0],
        ]
    };
    let norm = |v: [f64; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-12);
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let v = norm(cross(u, up));
    let w = norm(cross(u, v));

    let (ha_f32, hc_f32) = branch_cut_extents(radius);
    let distal_along = f64::from((radius * 3.5).max(0.14)).max(f64::from(ha_f32));
    let proximal_along = f64::from(ha_f32).min(0.03);
    let half_along = 0.5 * (distal_along + proximal_along);
    let center_shift = 0.5 * (distal_along - proximal_along);
    let half_across = f64::from(hc_f32);
    let mut c = [
        cut_point.0 as f64 + u[0] * center_shift,
        cut_point.1 as f64 + u[1] * center_shift,
        cut_point.2 as f64 + u[2] * center_shift,
    ];

    let mut planes = Vec::with_capacity(8);
    let mut exclude = |avoid: &Limb| {
        let (q, r_av) = nearest_on_limb(avoid, V3(c[0] as f32, c[1] as f32, c[2] as f32));
        let sep = [c[0] - q.0 as f64, c[1] - q.1 as f64, c[2] - q.2 as f64];
        let d = (sep[0] * sep[0] + sep[1] * sep[1] + sep[2] * sep[2]).sqrt();
        if d > 1e-3 {
            // Keep `q` (and the avoid limb's bark core) strictly outside the cut region.
            let out_n = [-sep[0] / d, -sep[1] / d, -sep[2] / d];
            let clear_d = (f64::from(r_av) + 0.006).min(0.5 * d);
            let pt = [
                q.0 as f64 + (sep[0] / d) * clear_d,
                q.1 as f64 + (sep[1] / d) * clear_d,
                q.2 as f64 + (sep[2] / d) * clear_d,
            ];
            planes.push((pt, out_n));
        } else {
            // Coincident with trunk/parent centerline: shift box outside avoid's wood radius
            // so a branch cut never chops through the parent trunk centerline.
            let push = f64::from(r_av) + half_across + 0.02;
            c[0] += v[0] * push;
            c[1] += v[1] * push;
            c[2] += v[2] * push;
        }
    };
    if let Some(t) = trunk {
        exclude(t);
    }
    if let Some(p) = parent {
        exclude(p);
    }

    let plane = |ax: [f64; 3], extent: f64, sign: f64| {
        let n = [ax[0] * sign, ax[1] * sign, ax[2] * sign];
        let pt = [
            c[0] + n[0] * extent,
            c[1] + n[1] * extent,
            c[2] + n[2] * extent,
        ];
        (pt, n)
    };
    planes.push(plane(u, half_along, 1.0));
    planes.push(plane(u, half_along, -1.0));
    planes.push(plane(v, half_across, 1.0));
    planes.push(plane(v, half_across, -1.0));
    planes.push(plane(w, half_across, 1.0));
    planes.push(plane(w, half_across, -1.0));
    Solid::from_world([0.0; 3], 0.0, &planes)
}
