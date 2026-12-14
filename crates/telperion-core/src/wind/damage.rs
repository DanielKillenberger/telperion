//! Progressive chopping, structural notch weakening, and fracture events (`R3`).
//!
//! Each axe swing injects a physical angular-velocity shockwave into the struck
//! limb and coupled crown subtree, accumulates normalized cut depth `0.0 -> 1.0`
//! scaled by the real segment cross-section diameter `2 * r`, weakens local
//! cantilever flexural rigidity `EI` as `(1 - d)^3`, and emits a structured
//! `FractureEvent` with the severed limb set and exact `Solid` cut region when
//! `cut_depth >= 1.0`.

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

/// Structural damage state for one limb.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimbDamage {
    pub limb_id: u32,
    /// Accumulated normalized cut depth in `[0.0, 1.0]` (`1.0` = fractured).
    pub cut_depth: f32,
    /// Chord fraction along the limb where the deepest notch sits.
    pub cut_chord_s: f32,
    /// Remaining flexural rigidity fraction `EI_eff / EI_0` in `[0.08, 1.0]`.
    pub stiffness_factor: f32,
    /// Unit direction of the notch blow in tree-local space (droop bias).
    pub notch_dir: [f32; 3],
    /// True once this limb (or an ancestor) has fractured.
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
    /// Cross-section radius at the cut plane in metres.
    pub cut_radius: f32,
    /// Normalized strike direction in tree-local space (fell / throw direction).
    pub impulse_dir: [f32; 3],
    /// Struck limb and every descendant limb in topological order.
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
    let r_base = limbs[idx].radius;
    // Tapered cross-section radius along the limb chord.
    let r_seg = (r_base * (1.0 - 0.35 * chord_s)).max(0.005);

    // Collect struck limb + all topological descendants for coupled shockwave & severing.
    let mut subtree = vec![false; limbs.len()];
    let mut depth_from_hit = vec![0u32; limbs.len()];
    subtree[idx] = true;
    let mut severed_limbs = vec![limb_id];
    for &u in order {
        let ui = u as usize;
        if ui == idx {
            continue;
        }
        let p = limbs[ui].parent;
        if p != u32::MAX && subtree[p as usize] {
            subtree[ui] = true;
            depth_from_hit[ui] = depth_from_hit[p as usize] + 1;
            severed_limbs.push(u);
        }
    }

    // 1. Inject localized physical angular-velocity impulse + coupled crown shockwave.
    if impulse_ns > 0.0 {
        // Effective rotational inertia of a wooden cylinder: I ≈ (1/3) * rho * pi * r^2 * L^3.
        let mass = WOOD_DENSITY * std::f32::consts::PI * r_seg * r_seg * len;
        let inertia = ((1.0 / 3.0) * mass * len * len).max(0.05);
        let lever = (chord_s * len).max(0.15 * len);
        let dir_rest = limbs[idx].base_quat.conj().rotate(dir_unit);
        let axis = limbs[idx].dir.cross(dir_rest);
        // If blow is nearly coaxial with limb, still excite lateral shudder perpendicular to limb.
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
        // Scale up subtle shockwave transfer so even a heavy trunk chop shudders upper twigs.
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
            // Lighter twigs amplify base shock acceleration (whip effect).
            let attenuation = 1.0 / (1.0 + 0.35 * hop);
            let child_dir_rest = limbs[ui].base_quat.conj().rotate(dir_unit);
            let mut child_axis = limbs[ui].dir.cross(child_dir_rest);
            if child_axis.len_sq() < 1e-6 {
                child_axis = limbs[ui].dir.cross(V3::Y);
            }
            let shock = (impulse_ns * 0.18 * attenuation * (r_seg / child_r).sqrt()
                / child_inertia.sqrt())
            .min(MAX_STRIKE_OMEGA);
            let kick = clamp_vec(child_axis.scale(shock), MAX_STRIKE_OMEGA);
            limbs[ui].vel = limbs[ui].vel.add(kick);
        }

        // Also transmit a damped reaction impulse up to the immediate parent bough.
        let parent = limbs[idx].parent;
        if parent != u32::MAX {
            let pi = parent as usize;
            let p_dir_rest = limbs[pi].base_quat.conj().rotate(dir_unit);
            let p_axis = limbs[pi].dir.cross(p_dir_rest);
            let reaction = clamp_vec(
                p_axis.scale(0.25 * direct_kick.len() * (r_seg / limbs[pi].radius.max(0.005))),
                MAX_STRIKE_OMEGA * 0.5,
            );
            limbs[pi].vel = limbs[pi].vel.add(reaction);
        }
    }

    // 2. Accumulate structural cut depth scaled by real segment diameter `2 * r_seg`.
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
    entry.cut_chord_s = chord_s;
    entry.stiffness_factor = new_stiffness;
    entry.notch_dir = [dir_unit.0, dir_unit.1, dir_unit.2];

    let event = if fractured {
        for &u in &severed_limbs {
            damage.limbs[u as usize].severed = true;
            damage.limbs[u as usize].stiffness_factor = MIN_STIFFNESS_FACTOR;
        }
        let limb = &limbs[idx];
        let is_trunk = limb.is_trunk || limb.order == 0;
        let raw_pt = limb.pivot.add(limb.dir.scale(chord_s * len));
        let (kind, cut_point, cut_normal, cut_region) = if is_trunk {
            let stump_min = (0.5 * limb.radius).max(MIN_STUMP_HEIGHT_M);
            let pt = V3(raw_pt.0, raw_pt.1.max(stump_min), raw_pt.2);
            let cut_pt = [pt.0, pt.1, pt.2];
            // Half-space: outward normal (0, -1, 0) removes everything at y >= pt.y,
            // leaving the rooted buttress stump intact.
            let region = Solid::from_world(
                [0.0; 3],
                0.0,
                &[([pt.0 as f64, pt.1 as f64, pt.2 as f64], [0.0, -1.0, 0.0])],
            );
            (FractureKind::TrunkFell, cut_pt, [0.0, 1.0, 0.0], region)
        } else {
            let cut_pt = [raw_pt.0, raw_pt.1, raw_pt.2];
            let normal = [limb.dir.0, limb.dir.1, limb.dir.2];
            let region = branch_cut_solid(raw_pt, limb.dir, r_seg);
            (FractureKind::BranchSever, cut_pt, normal, region)
        };
        Some(FractureEvent {
            kind,
            limb_id,
            chord_s,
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

/// Builds a tight 6-plane oriented box at `cut_point` along `axis` that severs
/// the struck branch in `GrowthSession::cut` without clipping distant boughs.
fn branch_cut_solid(cut_point: V3, axis: V3, radius: f32) -> Solid {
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

    let half_along = (2.0 * radius as f64).max(0.15);
    let half_across = (2.5 * radius as f64).max(0.12);
    let c = [
        cut_point.0 as f64 + u[0] * half_along,
        cut_point.1 as f64 + u[1] * half_along,
        cut_point.2 as f64 + u[2] * half_along,
    ];

    let plane = |ax: [f64; 3], extent: f64, sign: f64| {
        let n = [ax[0] * sign, ax[1] * sign, ax[2] * sign];
        let pt = [
            c[0] + n[0] * extent,
            c[1] + n[1] * extent,
            c[2] + n[2] * extent,
        ];
        (pt, n)
    };
    let planes = [
        plane(u, half_along, 1.0),
        plane(u, half_along, -1.0),
        plane(v, half_across, 1.0),
        plane(v, half_across, -1.0),
        plane(w, half_across, 1.0),
        plane(w, half_across, -1.0),
    ];
    Solid::from_world([0.0; 3], 0.0, &planes)
}
