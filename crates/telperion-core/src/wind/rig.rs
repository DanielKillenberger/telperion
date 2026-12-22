//! The limbs a tree's wind is solved on: its branches chosen by mechanical
//! prominence, each with the stiffness, damping and compliance of a
//! cantilever of its length and girth.
use super::{
    branch::{skin, Branch, Branches, NONE},
    contact::NEWTONS,
    math::{Quat, V3},
    twig::Twig,
    wake::Crown,
    Limb, LimbPose, SamplePoint, TwigPose, WindSolver, MAX_LIMBS,
};
use crate::{
    foliage::Instances,
    motion::MotionRig,
    surface::{Bounds, Curve},
};

fn deterministic_jitter(p: V3) -> (f32, f32) {
    let h1 = (p.0 * 12.9898 + p.1 * 78.233 + p.2 * 37.719).sin() * 43_758.547;
    let h2 = (p.0 * 41.131 + p.1 * 19.873 + p.2 * 93.417).sin() * 28_461.137;
    let f1 = h1 - h1.floor();
    let f2 = h2 - h2.floor();
    (0.88 + 0.24 * f1, 0.85 + 0.30 * f2)
}

/// How far from its chord a branch may bow, as a share of the chord's length,
/// before the wood past the bend is a branch of its own, where a tree's own
/// limbs are all that bends. Nothing flexes nearer the chord than a limb's own
/// wood (`twig`), so a deep bow would stiffen the twigs inside it. A `waking`
/// solver bends those twigs' branches themselves and keeps each branch whole.
const BOW: f32 = 0.05;

/// What a tree's wood shares: its height in metres and how stiff it is.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Wood {
    height: f32,
    /// Young's modulus, in pascals.
    pub(super) youngs: f32,
    /// Its stiffness against wood of middling stiffness (higher is stiffer).
    pub(super) scale: f32,
}

impl Wood {
    fn of(motion: MotionRig) -> Self {
        Self {
            height: motion.height.max(1.0),
            youngs: motion.youngs(),
            scale: (motion.branch_freq / 2.8).clamp(0.65, 1.6),
        }
    }
}

/// How a cantilever sways in wind.
struct Sway {
    omega0: f32,
    zeta: f32,
    compliance: f32,
    max_rad: f32,
    /// How freely a shader lets its leaves flutter, `1` on the finest wood.
    weight: f32,
}

/// Euler-Bernoulli cantilever scaling: ω0 ∝ sqrt(E) * r / L^2, compliance ∝ (L/r)^p / E.
/// Thick trunks/boughs have low ω0 (heavy, slow 4-9 s period) and controlled bend;
/// slender outer limbs have higher ω0 (quick 1-2 s whip) and larger compliance.
fn sway(b: &Branch, wood: Wood) -> Sway {
    let (r, l) = (b.radius, b.reach);
    let (j_freq, j_comp) = deterministic_jitter(b.pivot);
    let stiffness_scale = wood.scale;
    let (omega0, zeta, compliance, max_rad, weight) = match b.order {
        0 => {
            let h = l.max(wood.height);
            let w = (0.85 * stiffness_scale * (r / 0.20).powf(0.85) / (h / 14.0).powf(1.25))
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
            let w = (2.35 * stiffness_scale * (r / 0.035).powf(0.70) / (l / 1.8).powf(1.20))
                .clamp(1.80, 4.10)
                * j_freq;
            let sl = (l / (22.0 * r)).clamp(0.8, 8.0);
            let c = (0.17 * sl.powf(1.00) / stiffness_scale).clamp(0.12, 0.36) * j_comp;
            (w, 0.31, c, 0.42, 0.90)
        }
        _ => {
            let w = (3.40 * stiffness_scale * (r / 0.015).powf(0.60) / (l / 0.8).powf(1.10))
                .clamp(2.80, 5.50)
                * j_freq;
            let sl = (l / (20.0 * r)).clamp(0.8, 8.0);
            let c = (0.21 * sl.powf(0.95) / stiffness_scale).clamp(0.15, 0.42) * j_comp;
            (w, 0.36, c, 0.48, 1.0)
        }
    };
    Sway {
        omega0,
        zeta,
        compliance,
        max_rad,
        weight,
    }
}

impl Limb {
    /// The hinge of branch `id` at rest, on limb `parent`, and its pose. It
    /// has no `profile` yet, and gives a contact nothing.
    pub(super) fn hinge(id: usize, b: &Branch, parent: u32, wood: Wood) -> (Self, LimbPose) {
        let sway = sway(b, wood);
        let inv_len = 1.0 / b.len;
        let limb = Self {
            branch: id as u32,
            parent,
            order: b.order,
            is_trunk: b.trunk,
            pivot: b.pivot,
            dir: b.dir,
            inv_len,
            radius: b.radius,
            profile: Vec::new(),
            omega0: sway.omega0,
            zeta: sway.zeta,
            compliance: sway.compliance,
            give: 0.0,
            max_rad: sway.max_rad,
            bend: V3::ZERO,
            vel: V3::ZERO,
            ride: V3::ZERO,
            held: 0.0,
            base_world: b.pivot,
            base_quat: Quat::IDENTITY,
            ground_anchor: false,
        };
        let pose = LimbPose {
            base_rest: [b.pivot.0, b.pivot.1, b.pivot.2, inv_len],
            base_world: [b.pivot.0, b.pivot.1, b.pivot.2, 0.0],
            base_quat: Quat::IDENTITY.arr(),
            dir: [b.dir.0, b.dir.1, b.dir.2, sway.weight],
            bend: [0.0; 4],
        };
        (limb, pose)
    }
}

/// Up to `MAX_LIMBS` branches top-down by order and mechanical prominence
/// (`reach * sqrt(radius)`), each on one that is chosen too, and every
/// grounded prop: a passive copy of its bearer that needs its own pose row,
/// so pinning it cannot pin shoots or leaves.
fn chosen(curve: &Curve, all: &Branches) -> Vec<bool> {
    let list = &all.list;
    let mut chosen = vec![false; list.len()];
    let mut room = MAX_LIMBS;
    let deepest = list.iter().map(|b| b.order).max().unwrap_or(0).min(4);
    for order in 0..=deepest {
        let stands = |b: &Branch| b.parent == NONE || chosen[b.parent as usize];
        let mut next: Vec<(usize, f32)> = (0..list.len())
            .filter(|&i| !list[i].root && list[i].order == order && stands(&list[i]))
            .map(|i| (i, list[i].reach * list[i].radius.sqrt()))
            .collect();
        if next.len() > room {
            next.sort_by(|a, b| b.1.total_cmp(&a.1));
            next.truncate(room);
        }
        room -= next.len();
        next.iter().for_each(|&(i, _)| chosen[i] = true);
    }
    if room == MAX_LIMBS {
        chosen[0] = true;
    }
    for (i, b) in list.iter().enumerate() {
        let foot = || all.pieces(i).last().map(|run| &curve.runs[run]);
        let end = |run| curve.run_points(run).last();
        if b.aerial && b.parent != NONE {
            chosen[i] |= foot().and_then(end).is_some_and(|p| p.centre.y <= 0.);
        }
    }
    chosen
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
        *self = Self {
            waking: self.waking,
            bounds,
            pending_foliage: foliage.filter(|f| !f.is_empty()).cloned(),
            pending_organ: organ.filter(|o| !o.is_empty()).cloned(),
            ..Self::default()
        };
        if curve.runs.is_empty() {
            self.ring.retune(1.0);
            return;
        }
        self.poses.clear();
        self.twig_poses.clear();

        let all = Branches::read(curve, (!self.waking).then_some(BOW));
        let chosen = chosen(curve, &all);
        let wood = Wood::of(motion);
        self.ring.retune(wood.scale);

        // Compact limb ids, a limb after its parent, for every branch: its
        // own, or its nearest chosen ancestor's.
        let grounded = curve.runs.iter().any(|r| r.root && !r.aerial);
        let mut limb_of = vec![0u32; all.list.len()];
        for (i, b) in all.list.iter().enumerate() {
            let bearer = match b.parent {
                NONE => NONE,
                p => limb_of[p as usize],
            };
            if !chosen[i] {
                limb_of[i] = if bearer == NONE { 0 } else { bearer };
                continue;
            }
            limb_of[i] = self.limbs.len() as u32;
            let (mut limb, mut pose) = Limb::hinge(i, b, bearer, wood);
            limb.profile = all.profile(curve, i);
            limb.give = NEWTONS * all.give(curve, i, wood.youngs);
            limb.ground_anchor =
                grounded && curve.runs[all.pieces(i).next().unwrap()].trunk && bearer == NONE;
            limb.ground_anchor &= b.pivot.1 <= 0.001;
            if limb.ground_anchor {
                pose.dir[3] = -pose.dir[3];
            }
            self.twigs.push(Twig::new(limb.omega0, wood.scale));
            self.twig_poses.push(TwigPose {
                core: all.core(curve, i),
                ..TwigPose::default()
            });
            self.limbs.push(limb);
            self.poses.push(pose);
        }
        self.own = self.limbs.len();
        self.order = (0..self.own as u32).collect();
        self.run_to_limb = all.of_run.iter().map(|&b| limb_of[b as usize]).collect();
        self.damage.reset(self.limbs.len());
        self.map_samples(curve, &all, &chosen);
        if self.waking {
            self.crown = Some(Box::new(Crown::new(curve, all, limb_of, wood)));
        }
    }

    /// Save every run's points under the id its wood is drawn with, for the lazy
    /// foliage mapping, so a leaf rides the limb its own twig rides and flexes
    /// with it (`twig`); long structural segments are subdivided. The same pass
    /// finds how far each limb's twigs reach past its core.
    fn map_samples(&mut self, curve: &Curve, all: &Branches, chosen: &[bool]) {
        let bounds = self.bounds;
        let span = ((bounds.max.x - bounds.min.x)
            .max(bounds.max.y - bounds.min.y)
            .max(bounds.max.z - bounds.min.z) as f32)
            .max(1.0);
        let max_seg = (span / 20.0).max(0.35);
        self.samples.reserve(curve.points.len());
        for (ri, run) in curve.runs.iter().enumerate() {
            let branch = all.of_run[ri];
            let own = chosen[branch as usize];
            let limb = self.run_to_limb[ri];
            let id = if self.waking { branch } else { limb };
            let pts = curve.run_points(run);
            if pts.is_empty() {
                continue;
            }
            if run.aerial {
                if own {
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
            for (k, pt) in pts.iter().enumerate() {
                let p = [pt.centre.x as f32, pt.centre.y as f32, pt.centre.z as f32];
                self.samples.push(SamplePoint { pos: p, limb: id });
                let Some(next) = pts.get(k + 1).filter(|_| own) else {
                    continue;
                };
                let q = [
                    next.centre.x as f32,
                    next.centre.y as f32,
                    next.centre.z as f32,
                ];
                let d =
                    ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2)).sqrt();
                if d > max_seg {
                    let steps = ((d / max_seg).ceil() as usize).min(8);
                    for s in 1..steps {
                        let f = s as f32 / steps as f32;
                        self.samples.push(SamplePoint {
                            pos: std::array::from_fn(|i| p[i] + (q[i] - p[i]) * f),
                            limb: id,
                        });
                    }
                }
            }
        }
        // A quarter again for the leaves past the last wood.
        for twig in &mut self.twig_poses {
            twig.reach *= 1.25;
        }
    }
}
