//! Consumer-owned physical wind solver and GPU limb pose buffer.
//!
//! Reads the tree's realized `Curve` hierarchy (`Curve::runs` + `Curve::points`)
//! and `MotionRig` metadata from `telperion-core`, integrates an underdamped
//! second-order spring-damper ODE per limb driven by asymmetric turbulent gusts
//! and quadratic aerodynamic drag (`F ∝ |V| V`), and composes parent-to-child
//! cantilever rotations top-down into one flat GPU storage buffer (`LimbPose`).
//!
//! Completely dormant at `wind_strength == 0.0` with no contact on the tree:
//! zero per-frame simulation, zero foliage mapping, and one 80-byte identity
//! fallback pose on the device. Contacts (`contact`) add their moment to the
//! limbs they reach, in wind or in calm.

use telperion_core::{
    foliage::Instances,
    motion::MotionRig,
    surface::{Bounds, Curve},
};

use crate::{
    buffer::{self, Held},
    device::Gpu,
};

mod contact;
#[cfg(test)]
mod tests;

pub use contact::Contact;

/// Per-limb deformed pose uploaded to the GPU (`80` bytes, `5 × vec4<f32>`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct LimbPose {
    /// Rest collar pivot (xyz) and `1.0 / length` (w).
    pub base_rest: [f32; 4],
    /// Deformed world collar pivot (xyz) and instantaneous local gust strength (w).
    pub base_world: [f32; 4],
    /// Inherited ancestor world rotation quaternion `(x, y, z, w)`.
    pub base_quat: [f32; 4],
    /// Unit rest axis along the limb (xyz) and normalized flexibility weight (w).
    pub dir: [f32; 4],
    /// Local cantilever bend rotation vector in radians (xyz, in rest-limb space).
    pub bend: [f32; 4],
}

impl LimbPose {
    pub const IDENTITY: Self = Self {
        base_rest: [0.0, 0.0, 0.0, 0.0],
        base_world: [0.0, 0.0, 0.0, 0.0],
        base_quat: [0.0, 0.0, 0.0, 1.0],
        dir: [0.0, 1.0, 0.0, 0.0],
        bend: [0.0, 0.0, 0.0, 0.0],
    };
}

#[derive(Clone, Copy, Debug, Default)]
struct V3(f32, f32, f32);

impl V3 {
    const ZERO: Self = Self(0.0, 0.0, 0.0);
    const Y: Self = Self(0.0, 1.0, 0.0);

    #[inline]
    fn add(self, o: Self) -> Self {
        Self(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
    #[inline]
    fn sub(self, o: Self) -> Self {
        Self(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
    #[inline]
    fn scale(self, s: f32) -> Self {
        Self(self.0 * s, self.1 * s, self.2 * s)
    }
    #[inline]
    fn dot(self, o: Self) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    #[inline]
    fn cross(self, o: Self) -> Self {
        Self(
            self.1 * o.2 - self.2 * o.1,
            self.2 * o.0 - self.0 * o.2,
            self.0 * o.1 - self.1 * o.0,
        )
    }
    #[inline]
    fn len_sq(self) -> f32 {
        self.dot(self)
    }
    #[inline]
    fn len(self) -> f32 {
        self.len_sq().sqrt()
    }
}

#[derive(Clone, Copy, Debug)]
struct Quat(f32, f32, f32, f32);

impl Quat {
    const IDENTITY: Self = Self(0.0, 0.0, 0.0, 1.0);

    #[inline]
    fn from_rotvec(r: V3) -> Self {
        let angle = r.len();
        if angle < 1e-6 {
            return Self(0.5 * r.0, 0.5 * r.1, 0.5 * r.2, 1.0).normalize();
        }
        let half = 0.5 * angle;
        let s = half.sin() / angle;
        Self(r.0 * s, r.1 * s, r.2 * s, half.cos())
    }

    #[inline]
    fn normalize(self) -> Self {
        let n = (self.0 * self.0 + self.1 * self.1 + self.2 * self.2 + self.3 * self.3).sqrt();
        if n > 1e-8 {
            let inv = 1.0 / n;
            Self(self.0 * inv, self.1 * inv, self.2 * inv, self.3 * inv)
        } else {
            Self::IDENTITY
        }
    }

    #[inline]
    fn conj(self) -> Self {
        Self(-self.0, -self.1, -self.2, self.3)
    }

    #[inline]
    fn mul(self, b: Self) -> Self {
        Self(
            self.3 * b.0 + self.0 * b.3 + self.1 * b.2 - self.2 * b.1,
            self.3 * b.1 - self.0 * b.2 + self.1 * b.3 + self.2 * b.0,
            self.3 * b.2 + self.0 * b.1 - self.1 * b.0 + self.2 * b.3,
            self.3 * b.3 - self.0 * b.0 - self.1 * b.1 - self.2 * b.2,
        )
    }

    #[inline]
    fn rotate(self, v: V3) -> V3 {
        let qv = V3(self.0, self.1, self.2);
        let t = qv.cross(v).scale(2.0);
        v.add(t.scale(self.3)).add(qv.cross(t))
    }

    #[inline]
    fn arr(self) -> [f32; 4] {
        [self.0, self.1, self.2, self.3]
    }
}

#[derive(Clone, Debug)]
struct Limb {
    parent: u32,
    pivot: V3,
    dir: V3,
    inv_len: f32,
    omega0: f32,
    zeta: f32,
    compliance: f32,
    max_rad: f32,
    // Integrated 3D cantilever bend state (rad and rad/s) in rest-limb space.
    bend: V3,
    vel: V3,
    // Composed world state at this limb's collar for child inheritance.
    base_world: V3,
    base_quat: Quat,
    /// True only on ground-rooted trunks of trees with surface roots so `y <= 0` stays fixed.
    ground_anchor: bool,
}

/// Compact curve point sample kept for lazy foliage/organ limb assignment.
#[derive(Clone, Copy, Debug)]
struct SamplePoint {
    pos: [f32; 3],
    limb: u32,
}

/// Cap on independently simulated structural limbs per tree (trunk + primary
/// boughs + major secondary branches). Deeper twigs inherit their nearest
/// simulated ancestor's rigid cantilever frame, keeping CPU stepping < 0.2 ms
/// and GPU uploads < 32 KB even on 44,000-run crowns like mature Laurelin.
const MAX_LIMBS: usize = 384;

/// Stateful per-tree physical wind solver (owned by `Renderer`).
pub struct WindSolver {
    limbs: Vec<Limb>,
    /// Topological root-to-tip traversal order over `limbs`.
    order: Vec<u32>,
    /// Maps every `CurveRun` index (`0..curve.runs.len()`) to its simulated limb
    /// index (`0..limbs.len()`).
    run_to_limb: Vec<u32>,
    poses: Vec<LimbPose>,
    /// Cached curve samples + bounds for lazy spatial mapping when wind turns on.
    samples: Vec<SamplePoint>,
    bounds: Bounds,
    /// Cached placements waiting for lazy mapping on first windy frame.
    pending_foliage: Option<Instances>,
    pending_organ: Option<Instances>,
    /// Spheres pressing on the tree, in its own space.
    contacts: Vec<Contact>,
    /// A contact reached a limb and the motion it left has not settled.
    contact_motion: bool,
    last_time: f32,
    active: bool,
}

impl Default for WindSolver {
    fn default() -> Self {
        Self {
            limbs: Vec::new(),
            order: Vec::new(),
            run_to_limb: Vec::new(),
            poses: vec![LimbPose::IDENTITY],
            samples: Vec::new(),
            bounds: Bounds {
                min: telperion_core::math::Vec3::ZERO,
                max: telperion_core::math::Vec3::ZERO,
            },
            pending_foliage: None,
            pending_organ: None,
            contacts: Vec::new(),
            contact_motion: false,
            last_time: 0.0,
            active: false,
        }
    }
}

fn deterministic_jitter(p: V3) -> (f32, f32) {
    let h1 = (p.0 * 12.9898 + p.1 * 78.233 + p.2 * 37.719).sin() * 43_758.547;
    let h2 = (p.0 * 41.131 + p.1 * 19.873 + p.2 * 93.417).sin() * 28_461.137;
    let f1 = h1 - h1.floor();
    let f2 = h2 - h2.floor();
    (0.88 + 0.24 * f1, 0.85 + 0.30 * f2)
}

/// Evaluate asymmetric turbulent wind force vector `(fx, fy, fz)` and scalar
/// instantaneous local gust intensity at world position `pos` and elapsed `t`.
fn turbulent_wind(pos: V3, t: f32, strength: f32, dir: (f32, f32), gust: f32) -> (V3, f32) {
    let (dx, dz) = dir;
    let (px, pz) = (-dz, dx);
    // Gust fronts travel across the crown at physical wind convection speed (m/s).
    let advect = 3.5 + 8.5 * strength;
    let xi = t - (pos.0 * dx + pos.2 * dz) / advect;
    let eta = (pos.0 * px + pos.2 * pz) / 10.0;
    let h_phase = pos.1 * 0.09;

    // Asymmetric macro gust wave (~7-10 s irregular fronts): quiet lulls,
    // steep rising gust fronts, slower trailing decay (fast multiply, no powf).
    let macro_raw = 0.5 + 0.5 * (0.68 * xi + 0.55 * (0.29 * xi + 1.3).sin()).sin();
    let macro_front = macro_raw * macro_raw;
    // Secondary rolling eddies at incommensurate ratios (never loops periodically).
    let mid_raw = 0.5 + 0.5 * (1.23 * xi + 1.3 * eta + 0.5 * (0.53 * xi - 0.8 * eta).sin()).sin();
    let mid_front = mid_raw * mid_raw.sqrt();
    // Fine canopy-scale eddy turbulence.
    let eddy =
        0.55 * (2.13 * xi + 2.1 * eta + h_phase).sin() + 0.45 * (3.37 * xi - 1.7 * eta + 0.7).sin();

    // Wind speed along prevailing direction: strictly >= 0 (never reverses upwind).
    let g = 0.45 + 0.95 * gust;
    let base_speed = strength * 0.52;
    let gust_surge = strength * g * (1.25 * macro_front + 0.58 * mid_front + 0.18 * eddy);
    let v_along = (base_speed + gust_surge).max(0.0);

    // Crosswind vortex shedding and buffeting (zero-mean lateral eddies).
    let cross_eddy = 0.58 * (1.03 * xi + 1.7 * eta + 2.4).sin()
        + 0.42 * (1.97 * xi - 2.1 * eta + 0.5 + h_phase).sin();
    let v_perp = strength * (0.28 + 0.48 * gust) * (0.45 + 0.85 * macro_front) * cross_eddy;

    // Aerodynamic drag F ∝ |V|^0.5 * V (~V^1.5): strong gusts slam heavily into
    // trunk and boughs, then drop cleanly in lulls so timber swings back with weight.
    let v_mag = (v_along * v_along + v_perp * v_perp).sqrt();
    let drag_scale = 1.65 * v_mag.sqrt();
    let drag_along = drag_scale * v_along;
    let drag_perp = drag_scale * v_perp;

    // Vertical aerodynamic down-push + turbulent buffeting so boughs aligned
    // directly with or against the wind visibly dip and bob in 3D.
    let vert_eddy = 0.6 * (1.47 * xi - 1.5 * eta + 1.7).sin() + 0.4 * (2.61 * xi + 2.1 * eta).sin();
    let f_y = -0.28 * drag_along + 0.30 * drag_scale * strength * g * vert_eddy;

    let force = V3(
        dx * drag_along + px * drag_perp,
        f_y,
        dz * drag_along + pz * drag_perp,
    );
    let local_gust = (v_along + 0.4 * v_perp.abs()).clamp(0.0, 2.8);
    (force, local_gust)
}

fn clamp_vec(v: V3, cap: f32) -> V3 {
    let m = v.len();
    if m > cap && m > 1e-6 {
        v.scale(cap / m)
    } else {
        v
    }
}

fn saturate_vec(v: V3, cap: f32) -> V3 {
    let m = v.len();
    if m <= 1e-6 || cap <= 1e-6 {
        return V3::ZERO;
    }
    v.scale((m / (1.0 + m / cap)) / m)
}

impl WindSolver {
    /// Captures the tree's realized structural runs and lazy placement sources.
    /// Does zero spatial hashing until wind is actually turned on.
    pub fn set_tree(
        &mut self,
        curve: &Curve,
        motion: MotionRig,
        bounds: Bounds,
        foliage: Option<&Instances>,
        organ: Option<&Instances>,
    ) {
        self.limbs.clear();
        self.order.clear();
        self.run_to_limb.clear();
        self.samples.clear();
        self.bounds = bounds;
        self.pending_foliage = foliage.filter(|f| !f.is_empty()).cloned();
        self.pending_organ = organ.filter(|o| !o.is_empty()).cloned();
        self.contacts.clear();
        self.contact_motion = false;
        self.last_time = 0.0;
        self.active = false;

        let n = curve.runs.len();
        if n == 0 {
            self.poses.clear();
            self.poses.push(LimbPose::IDENTITY);
            return;
        }

        // First pass: extract rest geometry and sanitized parent links.
        let has_surface_roots = curve.runs.iter().any(|r| r.root);
        let mut raw_pivots = Vec::with_capacity(n);
        let mut raw_dirs = Vec::with_capacity(n);
        let mut raw_lens = Vec::with_capacity(n);
        let mut raw_radii = Vec::with_capacity(n);
        let mut parents = Vec::with_capacity(n);
        let mut is_trunk = Vec::with_capacity(n);
        let mut is_root = Vec::with_capacity(n);
        for (ri, run) in curve.runs.iter().enumerate() {
            let a = run.first as usize;
            let b = a + (run.count as usize).saturating_sub(1);
            let mut p0 = curve.points.get(a).map_or(V3::ZERO, |p| {
                V3(p.centre.x as f32, p.centre.y as f32, p.centre.z as f32)
            });
            // Keep the trunk cantilever hinge at ground level (y >= 0) only on trees with
            // surface roots so dormant trees (`plate = 0`, e.g. date-palm) stay bit-identical.
            if has_surface_roots && run.trunk && p0.1 < 0.0 {
                p0.1 = 0.0;
            }
            let p1 = curve.points.get(b).map_or(p0, |p| {
                V3(p.centre.x as f32, p.centre.y as f32, p.centre.z as f32)
            });
            let chord = p1.sub(p0);
            let chord_len = chord.len();
            let dir = if chord_len > 1e-4 {
                chord.scale(1.0 / chord_len)
            } else {
                V3::Y
            };
            let len = chord_len.max(0.08);
            let r = (run.largest_radius as f32).max(0.001);
            let par = if run.parent == u32::MAX
                || (run.parent as usize) >= n
                || run.parent == ri as u32
            {
                u32::MAX
            } else {
                run.parent
            };
            raw_pivots.push(p0);
            raw_dirs.push(dir);
            raw_lens.push(len);
            raw_radii.push(r);
            parents.push(par);
            is_trunk.push(run.trunk || (!run.root && par == u32::MAX));
            is_root.push(run.root);
        }

        // Topological root-to-tip order + depth over all runs (cycle-safe).
        let mut depth = vec![0u32; n];
        let mut children: Vec<Vec<u32>> = vec![Vec::new(); n];
        let mut queue = std::collections::VecDeque::new();
        let mut visited = vec![false; n];
        let mut full_order = Vec::with_capacity(n);
        for i in 0..n {
            if parents[i] == u32::MAX {
                visited[i] = true;
                queue.push_back(i as u32);
            } else {
                children[parents[i] as usize].push(i as u32);
            }
        }
        while let Some(u) = queue.pop_front() {
            full_order.push(u);
            let d = depth[u as usize];
            for &c in &children[u as usize] {
                if !visited[c as usize] {
                    visited[c as usize] = true;
                    depth[c as usize] = if is_trunk[c as usize] { 0 } else { d + 1 };
                    queue.push_back(c);
                }
            }
        }
        for i in 0..n {
            if !visited[i] {
                parents[i] = u32::MAX;
                depth[i] = 0;
                full_order.push(i as u32);
            }
        }

        // Bottom-up subtree reach (actual mechanical lever arm including child limbs).
        let mut sub_reach = raw_lens.clone();
        for &u in full_order.iter().rev() {
            let ui = u as usize;
            let p = parents[ui];
            if p != u32::MAX {
                let pi = p as usize;
                let dist = raw_pivots[ui].sub(raw_pivots[pi]).len() + sub_reach[ui];
                if dist > sub_reach[pi] {
                    sub_reach[pi] = dist;
                }
            }
        }

        // Select up to MAX_LIMBS structural runs top-down by depth and mechanical
        // prominence (`sub_reach * sqrt(radius)`), guaranteeing every selected
        // limb's parent is also selected. Deeper twigs inherit their nearest
        // selected ancestor rigidly.
        let mut selected = vec![false; n];
        let mut selected_count = 0usize;
        let max_depth = depth.iter().copied().max().unwrap_or(0).min(4);
        for d in 0..=max_depth {
            if selected_count >= MAX_LIMBS {
                break;
            }
            let mut candidates: Vec<(usize, f32)> = (0..n)
                .filter(|&i| {
                    !is_root[i]
                        && depth[i] == d
                        && (parents[i] == u32::MAX || selected[parents[i] as usize])
                })
                .map(|i| (i, sub_reach[i] * raw_radii[i].sqrt()))
                .collect();
            let room = MAX_LIMBS - selected_count;
            if candidates.len() > room {
                candidates.sort_by(|a, b| b.1.total_cmp(&a.1));
                candidates.truncate(room);
            }
            for (i, _) in candidates {
                selected[i] = true;
                selected_count += 1;
            }
        }
        if selected_count == 0 {
            selected[0] = true;
        }

        // Assign compact limb IDs (in topological order!) and map every CurveRun.
        self.run_to_limb = vec![0u32; n];
        let mut compact_runs = Vec::with_capacity(selected_count);
        for &u in &full_order {
            let ui = u as usize;
            if selected[ui] {
                let lid = compact_runs.len() as u32;
                self.run_to_limb[ui] = lid;
                compact_runs.push(ui);
            } else {
                let p = parents[ui];
                self.run_to_limb[ui] = if p == u32::MAX {
                    0
                } else {
                    self.run_to_limb[p as usize]
                };
            }
        }
        let m = compact_runs.len();
        self.order = (0..m as u32).collect();

        // Wood stiffness modulation inferred smoothly from MotionRig (higher freq -> stiffer).
        let stiffness_scale = (motion.branch_freq / 2.8).clamp(0.65, 1.6);

        self.limbs.reserve(m);
        self.poses.clear();
        self.poses.reserve(m);
        for &i in &compact_runs {
            let d = depth[i];
            let r = raw_radii[i];
            let l = sub_reach[i].max(raw_lens[i]);
            let (j_freq, j_comp) = deterministic_jitter(raw_pivots[i]);

            // Euler-Bernoulli cantilever scaling: ω0 ∝ sqrt(E) * r / L^2, compliance ∝ (L/r)^p / E.
            // Thick trunks/boughs have low ω0 (heavy, slow 4-9 s period) and controlled bend;
            // slender outer limbs have higher ω0 (quick 1-2 s whip) and larger compliance.
            let (omega0, zeta, compliance, max_rad, depth_weight) = match d {
                0 => {
                    let h = l.max(motion.height.max(1.0));
                    let w = (0.85 * stiffness_scale * (r / 0.20).powf(0.85)
                        / (h / 14.0).powf(1.25))
                    .clamp(0.55, 1.35);
                    let sl = (h / (20.0 * r)).clamp(1.0, 8.0);
                    let c = (0.11 * sl.powf(1.05) / stiffness_scale).clamp(0.08, 0.28);
                    let cap = (0.18 + 0.03 * sl).clamp(0.20, 0.36);
                    (w, 0.24, c, cap, 0.25)
                }
                1 => {
                    let w = (1.55 * stiffness_scale * (r / 0.08).powf(0.75) / (l / 4.0).powf(1.25))
                        .clamp(1.05, 2.75)
                        * j_freq;
                    let sl = (l / (22.0 * r)).clamp(0.8, 8.0);
                    let c = (0.13 * sl.powf(1.00) / stiffness_scale).clamp(0.09, 0.30) * j_comp;
                    (w, 0.27, c, 0.34, 0.65)
                }
                2 => {
                    let w = (2.35 * stiffness_scale * (r / 0.035).powf(0.70)
                        / (l / 1.8).powf(1.20))
                    .clamp(1.80, 4.10)
                        * j_freq;
                    let sl = (l / (22.0 * r)).clamp(0.8, 8.0);
                    let c = (0.17 * sl.powf(1.00) / stiffness_scale).clamp(0.12, 0.36) * j_comp;
                    (w, 0.31, c, 0.42, 0.90)
                }
                _ => {
                    let w = (3.40 * stiffness_scale * (r / 0.015).powf(0.60)
                        / (l / 0.8).powf(1.10))
                    .clamp(2.80, 5.50)
                        * j_freq;
                    let sl = (l / (20.0 * r)).clamp(0.8, 8.0);
                    let c = (0.21 * sl.powf(0.95) / stiffness_scale).clamp(0.15, 0.42) * j_comp;
                    (w, 0.36, c, 0.48, 1.0)
                }
            };

            let compact_parent = if parents[i] == u32::MAX {
                u32::MAX
            } else {
                self.run_to_limb[parents[i] as usize]
            };
            let inv_len = 1.0 / raw_lens[i];
            let ground_anchor =
                has_surface_roots && compact_parent == u32::MAX && raw_pivots[i].1 <= 0.001;
            let packed_weight = if ground_anchor {
                -depth_weight
            } else {
                depth_weight
            };
            self.limbs.push(Limb {
                parent: compact_parent,
                pivot: raw_pivots[i],
                dir: raw_dirs[i],
                inv_len,
                omega0,
                zeta,
                compliance,
                max_rad,
                bend: V3::ZERO,
                vel: V3::ZERO,
                base_world: raw_pivots[i],
                base_quat: Quat::IDENTITY,
                ground_anchor,
            });
            self.poses.push(LimbPose {
                base_rest: [raw_pivots[i].0, raw_pivots[i].1, raw_pivots[i].2, inv_len],
                base_world: [raw_pivots[i].0, raw_pivots[i].1, raw_pivots[i].2, 0.0],
                base_quat: Quat::IDENTITY.arr(),
                dir: [raw_dirs[i].0, raw_dirs[i].1, raw_dirs[i].2, packed_weight],
                bend: [0.0; 4],
            });
        }

        // Save sparse point samples mapped to compact limb IDs for fast lazy foliage mapping.
        // For huge twiggy crowns (e.g. 44k-run Laurelin), take start+end of each run
        // and subdivide only long structural runs so mapping completes in a few ms.
        let span = ((bounds.max.x - bounds.min.x)
            .max(bounds.max.y - bounds.min.y)
            .max(bounds.max.z - bounds.min.z) as f32)
            .max(1.0);
        let max_seg = (span / 20.0).max(0.35);
        let stride = (n / 6000).max(1);
        self.samples.reserve(n.min(16_000));
        for (ri, run) in curve.runs.iter().enumerate() {
            if run.root {
                continue;
            }
            let limb = self.run_to_limb[ri];
            let pts = curve.run_points(run);
            if pts.is_empty() {
                continue;
            }
            if selected[ri] {
                for (k, pt) in pts.iter().enumerate() {
                    let p = [pt.centre.x as f32, pt.centre.y as f32, pt.centre.z as f32];
                    self.samples.push(SamplePoint { pos: p, limb });
                    if let Some(next) = pts.get(k + 1) {
                        let q = [
                            next.centre.x as f32,
                            next.centre.y as f32,
                            next.centre.z as f32,
                        ];
                        let d =
                            ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2))
                                .sqrt();
                        if d > max_seg {
                            let steps = ((d / max_seg).ceil() as usize).min(8);
                            for s in 1..steps {
                                let f = s as f32 / steps as f32;
                                self.samples.push(SamplePoint {
                                    pos: [
                                        p[0] + (q[0] - p[0]) * f,
                                        p[1] + (q[1] - p[1]) * f,
                                        p[2] + (q[2] - p[2]) * f,
                                    ],
                                    limb,
                                });
                            }
                        }
                    }
                }
            } else if ri % stride == 0 {
                let pt = pts.last().unwrap();
                self.samples.push(SamplePoint {
                    pos: [pt.centre.x as f32, pt.centre.y as f32, pt.centre.z as f32],
                    limb,
                });
            }
        }
    }

    /// Maps each `CurveRun` index to its compact simulated limb index (`0..poses.len()`).
    pub fn run_to_limb(&self) -> &[u32] {
        &self.run_to_limb
    }

    /// Lazily resolves per-placement limb indices on the first windy frame.
    /// Returns `(foliage_limbs, organ_limbs)` only once per submitted tree.
    pub fn take_lazy_maps(&mut self) -> (Option<Vec<u32>>, Option<Vec<u32>>) {
        if self.pending_foliage.is_none() && self.pending_organ.is_none() {
            return (None, None);
        }
        let foliage = self.pending_foliage.take();
        let organ = self.pending_organ.take();
        if self.samples.is_empty() || self.limbs.is_empty() {
            return (
                foliage.map(|f| vec![0u32; f.len()]),
                organ.map(|o| vec![0u32; o.len()]),
            );
        }
        let grid = SpatialGrid::build(&self.samples, self.bounds);
        let map_one = |inst: Instances| -> Vec<u32> {
            (0..inst.len())
                .map(|i| {
                    let p = inst.position(i);
                    grid.nearest([p.x as f32, p.y as f32, p.z as f32])
                })
                .collect()
        };
        (foliage.map(map_one), organ.map(map_one))
    }

    /// Replaces the spheres pressing on the tree (in its own space). They act
    /// from the next `advance`; an empty set releases the limbs to spring back.
    pub fn set_contacts(&mut self, contacts: &[Contact]) {
        self.contacts.clear();
        self.contacts.extend_from_slice(contacts);
    }

    /// Whether contacts are set or the motion they left is still settling,
    /// so a calm tree must keep advancing.
    pub fn touched(&self) -> bool {
        !self.contacts.is_empty() || self.contact_motion
    }

    /// Whether a contact has moved the limbs and they have not settled, so
    /// their poses are off rest even in calm.
    pub fn contact_moved(&self) -> bool {
        self.contact_motion
    }

    /// Wind returned to zero: back to exact rest poses, unless a contact is
    /// moving the limbs, whose motion then settles to rest by itself.
    pub fn calm(&mut self) -> bool {
        !self.contact_motion && self.reset()
    }

    /// Resets the solver back to exact rest poses when wind returns to zero.
    pub fn reset(&mut self) -> bool {
        self.last_time = 0.0;
        self.contact_motion = false;
        if !self.active {
            return false;
        }
        self.active = false;
        for (limb, pose) in self.limbs.iter_mut().zip(self.poses.iter_mut()) {
            limb.bend = V3::ZERO;
            limb.vel = V3::ZERO;
            limb.base_world = limb.pivot;
            limb.base_quat = Quat::IDENTITY;
            pose.base_world = [limb.pivot.0, limb.pivot.1, limb.pivot.2, 0.0];
            pose.base_quat = Quat::IDENTITY.arr();
            pose.bend = [0.0; 4];
        }
        true
    }

    /// Advances the spring-damper simulation to elapsed time `seconds`.
    pub fn advance(&mut self, seconds: f32, strength: f32, direction_rad: f32, gust: f32) {
        self.advance_lagged(seconds, 0.0, strength, direction_rad, gust);
    }

    /// Advances the spring-damper simulation to world clock `seconds` shifted by
    /// spatial gust `lag` (`t_local = seconds - lag`), so trees at different
    /// downwind positions warm-start and step smoothly along the travelling wave.
    pub(crate) fn advance_lagged(
        &mut self,
        seconds: f32,
        lag: f32,
        strength: f32,
        direction_rad: f32,
        gust: f32,
    ) {
        let calm = strength <= 0.0;
        if self.limbs.is_empty() || (calm && !self.contact_motion && !self.contact_reaches()) {
            return;
        }
        let t_local = seconds - lag;
        let dir = (direction_rad.cos(), direction_rad.sin());
        let first_jump = !calm && !self.active && seconds > 0.1;
        let mut reached = false;
        let was_active = self.active;
        self.active = true;

        if first_jump {
            // Headless / one-shot jump from calm to `seconds`: warm-integrate so
            // inertia and downwind lean settle naturally at the target timestamp.
            let span = seconds.min(4.0);
            let start = t_local - span;
            let steps = ((span * 30.0).ceil() as u32).max(1);
            let dt = span / steps as f32;
            for k in 1..=steps {
                reached |= self.substep(dt, start + dt * k as f32, strength, dir, gust);
            }
        } else {
            let mut dt = if was_active {
                (t_local - self.last_time).clamp(0.0, 0.1)
            } else {
                seconds.clamp(0.0, 0.1)
            };
            if dt <= 0.0 {
                dt = 1.0 / 60.0;
            }
            let steps = ((dt * 60.0).ceil() as u32).clamp(1, 6);
            let sub_dt = dt / steps as f32;
            let t0 = if lag == 0.0 {
                (t_local - dt).max(0.0)
            } else {
                t_local - dt
            };
            for k in 1..=steps {
                reached |= self.substep(sub_dt, t0 + sub_dt * k as f32, strength, dir, gust);
            }
        }
        self.last_time = t_local;
        if reached {
            self.contact_motion = true;
        } else if !calm {
            self.contact_motion = false;
        } else if self.settled() {
            self.reset();
        }
    }

    /// Whether any contact reaches a limb where it stands now.
    fn contact_reaches(&self) -> bool {
        !self.contacts.is_empty()
            && self.limbs.iter().any(|l| {
                let len = 1.0 / l.inv_len;
                contact::moment(
                    &self.contacts,
                    l.base_world,
                    l.base_quat,
                    l.dir,
                    l.bend,
                    len,
                    1.0,
                )
                .is_some()
            })
    }

    /// Whether every limb is within a tenth of a milliradian of rest and
    /// slower than a milliradian a second: half a millimetre at the tip of a
    /// 5 m bough, so the snap to exact rest cannot be seen.
    fn settled(&self) -> bool {
        self.limbs
            .iter()
            .all(|l| l.bend.len_sq() < 1e-8 && l.vel.len_sq() < 1e-6)
    }

    /// One integration step; returns whether a contact reached any limb.
    fn substep(&mut self, dt: f32, t: f32, strength: f32, dir: (f32, f32), gust: f32) -> bool {
        let mut reached = false;
        for &idx in &self.order {
            let i = idx as usize;
            let parent = self.limbs[i].parent;
            let (base_world, base_quat) = if parent == u32::MAX {
                (self.limbs[i].pivot, Quat::IDENTITY)
            } else {
                let p = &self.limbs[parent as usize];
                let rel = self.limbs[i].pivot.sub(p.pivot);
                let proj = rel.dot(p.dir);
                let s = if p.ground_anchor {
                    (self.limbs[i].pivot.1 * p.inv_len).clamp(0.0, 1.0)
                } else {
                    (proj * p.inv_len).clamp(0.0, 1.0)
                };
                let axial = p.dir.scale(proj);
                let off = rel.sub(axial);
                let q_chord = Quat::from_rotvec(p.bend.scale(0.5 * s));
                let q_tan = Quat::from_rotvec(p.bend.scale(s));
                let world = p.base_world.add(
                    p.base_quat
                        .rotate(q_chord.rotate(axial).add(q_tan.rotate(off))),
                );
                let quat = p.base_quat.mul(q_tan).normalize();
                (world, quat)
            };

            let limb = &mut self.limbs[i];
            limb.base_world = base_world;
            limb.base_quat = base_quat;

            // Evaluate local wind drag at the limb's world midpoint and convert into rest space.
            let mid_world = base_world.add(base_quat.rotate(limb.dir.scale(0.5 / limb.inv_len)));
            let (force_world, local_gust) = if strength > 0.0 {
                turbulent_wind(mid_world, t, strength, dir, gust)
            } else {
                (V3::ZERO, 0.0)
            };
            let force_local = base_quat.conj().rotate(force_world);

            // Torque axis `dir × F` bends the limb strictly downwind without stretch.
            let torque = limb.dir.cross(force_local).scale(limb.compliance);
            let len = 1.0 / limb.inv_len;
            let pushed = contact::moment(
                &self.contacts,
                base_world,
                base_quat,
                limb.dir,
                limb.bend,
                len,
                limb.compliance,
            );
            let target = match pushed {
                Some(m) => {
                    reached = true;
                    contact::saturate(torque, m, limb.max_rad)
                }
                None => saturate_vec(torque, limb.max_rad),
            };

            // Semi-implicit Euler on underdamped second-order spring-damper ODE:
            //   θ'' = ω0^2 * (target - θ) - 2 ζ ω0 θ'
            // Use a pure hard safety clamp (never iterative rational shrinkage,
            // which adds huge dt-dependent artificial drag and causes stutter).
            let w0 = limb.omega0;
            let acc = target
                .sub(limb.bend)
                .scale(w0 * w0)
                .sub(limb.vel.scale(2.0 * limb.zeta * w0));
            limb.vel = limb.vel.add(acc.scale(dt));
            limb.bend = clamp_vec(limb.bend.add(limb.vel.scale(dt)), limb.max_rad * 1.25);

            let pose = &mut self.poses[i];
            pose.base_world = [base_world.0, base_world.1, base_world.2, local_gust];
            pose.base_quat = base_quat.arr();
            pose.bend = [limb.bend.0, limb.bend.1, limb.bend.2, 0.0];
        }
        reached
    }

    pub fn poses(&self) -> &[LimbPose] {
        if self.poses.is_empty() {
            std::slice::from_ref(&LimbPose::IDENTITY)
        } else {
            &self.poses
        }
    }
}

/// Fast uniform 3D spatial grid mapping foliage/organ seats to their nearest `CurveRun`.
struct SpatialGrid {
    origin: [f32; 3],
    inv_cell: f32,
    dim: usize,
    offsets: Vec<u32>,
    entries: Vec<SamplePoint>,
}

impl SpatialGrid {
    const DIM: usize = 24;

    fn build(samples: &[SamplePoint], bounds: Bounds) -> Self {
        let dim = Self::DIM;
        let min = [
            bounds.min.x as f32 - 0.1,
            bounds.min.y as f32 - 0.1,
            bounds.min.z as f32 - 0.1,
        ];
        let span = ((bounds.max.x - bounds.min.x)
            .max(bounds.max.y - bounds.min.y)
            .max(bounds.max.z - bounds.min.z) as f32
            + 0.2)
            .max(0.5);
        let inv_cell = dim as f32 / span;
        let cells = dim * dim * dim;
        let mut counts = vec![0u32; cells];
        let cell_of = |p: [f32; 3]| -> usize {
            let ix =
                (((p[0] - min[0]) * inv_cell).floor() as isize).clamp(0, dim as isize - 1) as usize;
            let iy =
                (((p[1] - min[1]) * inv_cell).floor() as isize).clamp(0, dim as isize - 1) as usize;
            let iz =
                (((p[2] - min[2]) * inv_cell).floor() as isize).clamp(0, dim as isize - 1) as usize;
            ix + dim * (iy + dim * iz)
        };
        for s in samples {
            counts[cell_of(s.pos)] += 1;
        }
        let mut offsets = vec![0u32; cells + 1];
        for i in 0..cells {
            offsets[i + 1] = offsets[i] + counts[i];
        }
        let mut cursor = offsets[..cells].to_vec();
        let mut entries = vec![
            SamplePoint {
                pos: [0.0; 3],
                limb: 0,
            };
            samples.len()
        ];
        for &s in samples {
            let c = cell_of(s.pos);
            entries[cursor[c] as usize] = s;
            cursor[c] += 1;
        }
        Self {
            origin: min,
            inv_cell,
            dim,
            offsets,
            entries,
        }
    }

    fn nearest(&self, p: [f32; 3]) -> u32 {
        let dim = self.dim as isize;
        let cx = (((p[0] - self.origin[0]) * self.inv_cell).floor() as isize).clamp(0, dim - 1);
        let cy = (((p[1] - self.origin[1]) * self.inv_cell).floor() as isize).clamp(0, dim - 1);
        let cz = (((p[2] - self.origin[2]) * self.inv_cell).floor() as isize).clamp(0, dim - 1);

        let mut best_d2 = f32::INFINITY;
        let mut best_limb = 0u32;
        for radius in [0isize, 1isize, 3isize] {
            for dz in -radius..=radius {
                let z = cz + dz;
                if z < 0 || z >= dim {
                    continue;
                }
                for dy in -radius..=radius {
                    let y = cy + dy;
                    if y < 0 || y >= dim {
                        continue;
                    }
                    for dx in -radius..=radius {
                        let x = cx + dx;
                        if x < 0 || x >= dim {
                            continue;
                        }
                        let c = x as usize + self.dim * (y as usize + self.dim * z as usize);
                        let a = self.offsets[c] as usize;
                        let b = self.offsets[c + 1] as usize;
                        for e in &self.entries[a..b] {
                            let d2 = (e.pos[0] - p[0]).powi(2)
                                + (e.pos[1] - p[1]).powi(2)
                                + (e.pos[2] - p[2]).powi(2);
                            if d2 < best_d2 {
                                best_d2 = d2;
                                best_limb = e.limb;
                            }
                        }
                    }
                }
            }
            if best_d2.is_finite() {
                return best_limb;
            }
        }
        // Final fallback for outlier placements far from any branch sample.
        for e in &self.entries {
            let d2 =
                (e.pos[0] - p[0]).powi(2) + (e.pos[1] - p[1]).powi(2) + (e.pos[2] - p[2]).powi(2);
            if d2 < best_d2 {
                best_d2 = d2;
                best_limb = e.limb;
            }
        }
        best_limb
    }
}

/// Shared GPU limb pose storage buffer and bind group (`@binding(0)`).
pub struct WindGpu {
    layout: wgpu::BindGroupLayout,
    limbs: Option<Held>,
    group: wgpu::BindGroup,
}

impl WindGpu {
    pub(crate) fn make_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
        gpu.device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("wind limbs"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            })
    }

    pub fn new(gpu: &Gpu) -> Self {
        Self::with_layout(gpu, Self::make_layout(gpu))
    }

    pub(crate) fn with_layout(gpu: &Gpu, layout: wgpu::BindGroupLayout) -> Self {
        let mut limbs = None;
        buffer::write(
            gpu,
            &mut limbs,
            "wind limb poses",
            wgpu::BufferUsages::STORAGE,
            bytemuck::bytes_of(&LimbPose::IDENTITY),
        );
        let group = make_group(gpu, &layout, limbs.as_ref().unwrap().buffer());
        Self {
            layout,
            limbs,
            group,
        }
    }

    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    pub fn group(&self) -> &wgpu::BindGroup {
        &self.group
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.limbs.as_ref().map_or(0, |h| h.buffer().size())
    }

    pub fn upload(&mut self, gpu: &Gpu, poses: &[LimbPose]) {
        let slice = if poses.is_empty() {
            std::slice::from_ref(&LimbPose::IDENTITY)
        } else {
            poses
        };
        let prev_size = self.limbs.as_ref().map(|h| h.buffer().size());
        buffer::write(
            gpu,
            &mut self.limbs,
            "wind limb poses",
            wgpu::BufferUsages::STORAGE,
            bytemuck::cast_slice(slice),
        );
        if self.limbs.as_ref().map(|h| h.buffer().size()) != prev_size {
            self.group = make_group(gpu, &self.layout, self.limbs.as_ref().unwrap().buffer());
        }
    }
}

fn make_group(gpu: &Gpu, layout: &wgpu::BindGroupLayout, buffer: &wgpu::Buffer) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("wind limbs"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    })
}
