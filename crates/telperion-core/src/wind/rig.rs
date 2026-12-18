//! The limbs a tree's wind is solved on: its structural runs chosen by
//! mechanical prominence, each with the stiffness, damping and compliance of a
//! cantilever of its length and girth.
use super::{
    damage::LimbSample,
    math::{Quat, V3},
    twig::Twig,
    Limb, LimbPose, SamplePoint, TwigPose, WindSolver, MAX_LIMBS,
};
use crate::{
    foliage::Instances,
    motion::MotionRig,
    surface::{Bounds, Curve, CurvePoint, CurveRun, TrunkCollar},
};

fn deterministic_jitter(p: V3) -> (f32, f32) {
    let h1 = (p.0 * 12.9898 + p.1 * 78.233 + p.2 * 37.719).sin() * 43_758.547;
    let h2 = (p.0 * 41.131 + p.1 * 19.873 + p.2 * 93.417).sin() * 28_461.137;
    let f1 = h1 - h1.floor();
    let f2 = h2 - h2.floor();
    (0.88 + 0.24 * f1, 0.85 + 0.30 * f2)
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
        self.twigs.clear();
        self.twig_poses.clear();
        self.order.clear();
        self.run_to_limb.clear();
        self.samples.clear();
        self.bounds = bounds;
        self.pending_foliage = foliage.filter(|f| !f.is_empty()).cloned();
        self.pending_organ = organ.filter(|o| !o.is_empty()).cloned();
        self.contacts.clear();
        self.contact_motion = false;
        self.body_motion = super::body::BodyMotion::default();
        self.body_motion_active = false;
        self.ground_planes.clear();
        self.damage.reset(0);
        self.pending_fractures.clear();
        self.last_time = 0.0;
        self.active = false;

        let n = curve.runs.len();
        if n == 0 {
            self.poses.clear();
            self.poses.push(LimbPose::IDENTITY);
            self.twig_poses.push(TwigPose::default());
            self.ring.retune(1.0);
            return;
        }

        // First pass: extract rest geometry and sanitized parent links.
        let has_surface_roots = curve.runs.iter().any(|r| r.root && !r.aerial);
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
            if p != u32::MAX && !curve.runs[ui].aerial {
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

        // Grounded props are passive copies of their bearers. They need
        // independent pose rows so pinning them cannot pin shoots or leaves.
        for (i, run) in curve.runs.iter().enumerate() {
            if run.aerial
                && parents[i] != u32::MAX
                && curve
                    .run_points(run)
                    .last()
                    .is_some_and(|p| p.centre.y <= 0.)
            {
                selected[i] = true;
            }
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
        self.ring.retune(stiffness_scale);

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
            let ground_anchor = has_surface_roots
                && curve.runs[i].trunk
                && compact_parent == u32::MAX
                && raw_pivots[i].1 <= 0.001;
            let packed_weight = if ground_anchor {
                -depth_weight
            } else {
                depth_weight
            };
            let run_pts = curve.run_points(&curve.runs[i]);
            let mut profile = Vec::with_capacity(run_pts.len());
            let mut arc = 0.0f32;
            let mut prev_pos: Option<V3> = None;
            // The radius round the chord this run's own wood stays within.
            let mut core = 0.0f32;
            for pt in run_pts {
                let p = V3(pt.centre.x as f32, pt.centre.y as f32, pt.centre.z as f32);
                let rel = p.sub(raw_pivots[i]);
                let along = rel.dot(raw_dirs[i]).clamp(0.0, raw_lens[i]);
                let skin = skin(curve, &curve.runs[i], pt);
                core = core.max(rel.sub(raw_dirs[i].scale(along)).len() + skin);
                if let Some(prev) = prev_pos {
                    arc += p.sub(prev).len();
                }
                prev_pos = Some(p);
                profile.push(LimbSample {
                    pos: p,
                    radius: (pt.radius as f32).max(0.0005),
                    frac: arc,
                });
            }
            if arc > 1e-6 {
                let inv_arc = 1.0 / arc;
                for s in &mut profile {
                    s.frac *= inv_arc;
                }
            } else if profile.len() > 1 {
                let denom = (profile.len() - 1) as f32;
                for (k, s) in profile.iter_mut().enumerate() {
                    s.frac = k as f32 / denom;
                }
            }

            self.limbs.push(Limb {
                parent: compact_parent,
                order: d,
                is_trunk: is_trunk[i],
                pivot: raw_pivots[i],
                dir: raw_dirs[i],
                inv_len,
                radius: r,
                profile,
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
            self.twigs.push(Twig::new(omega0, stiffness_scale));
            self.twig_poses.push(TwigPose {
                core,
                ..TwigPose::default()
            });
        }
        self.damage.reset(self.limbs.len());

        // Save every run's points mapped to compact limb IDs for the lazy foliage
        // mapping, so a leaf rides the limb its own twig rides and flexes with it
        // (`twig`); long structural segments are subdivided. The same pass finds how
        // far each limb's twigs reach past its core.
        let span = ((bounds.max.x - bounds.min.x)
            .max(bounds.max.y - bounds.min.y)
            .max(bounds.max.z - bounds.min.z) as f32)
            .max(1.0);
        let max_seg = (span / 20.0).max(0.35);
        self.samples.reserve(curve.points.len());
        for (ri, run) in curve.runs.iter().enumerate() {
            let limb = self.run_to_limb[ri];
            let pts = curve.run_points(run);
            if pts.is_empty() {
                continue;
            }
            if run.aerial {
                if selected[ri] {
                    let i = limb as usize;
                    let parent = self.limbs[i].parent as usize;
                    self.poses[i] = self.poses[parent];
                    self.poses[i].bend[3] = (0.65 * pts[0].centre.y) as f32;
                    self.twig_poses[i] = self.twig_poses[parent];
                }
                continue;
            }
            let (pose, twig) = (
                &self.poses[limb as usize],
                &mut self.twig_poses[limb as usize],
            );
            for pt in pts {
                let p = [pt.centre.x as f32, pt.centre.y as f32, pt.centre.z as f32];
                let (along, out) = super::twig::lever(pose, p);
                if run.root {
                    // Root wood rides its trunk and is held by the ground.
                    twig.root = twig.root.max(along + skin(curve, run, pt));
                } else {
                    twig.reach = twig.reach.max(out.len() - twig.core);
                }
            }
            if run.root {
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
            } else {
                self.samples.extend(pts.iter().map(|pt| SamplePoint {
                    pos: [pt.centre.x as f32, pt.centre.y as f32, pt.centre.z as f32],
                    limb,
                }));
            }
        }
        // A quarter again for the leaves past the last wood.
        for twig in &mut self.twig_poses {
            twig.reach *= 1.25;
        }
    }
}

/// The most a point's wood stands out from its centre, never less than the
/// surface it is drawn with: its radius, on a trunk every buttress rib's
/// whole amplitude below its rise, and the lobes of its section.
fn skin(curve: &Curve, run: &CurveRun, pt: &CurvePoint) -> f32 {
    let ribs = if run.trunk {
        let below = |c: &&TrunkCollar| pt.centre.y < f64::from(c.rise);
        let squared = |c: &TrunkCollar| f64::from(c.amplitude).powi(2);
        curve.collars.iter().filter(below).map(squared).sum::<f64>()
    } else {
        0.0
    };
    ((pt.radius + ribs.sqrt()) * curve.lobe()) as f32
}
