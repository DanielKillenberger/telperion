//! The physical wind solver every consumer shares: the renderer's storage
//! buffer, the Wasm binding's `TreeMotion` and a native caller all read the
//! poses this one solver writes.
//!
//! Reads the tree's realized `Curve` hierarchy (`Curve::runs` + `Curve::points`)
//! and `MotionRig` metadata, integrates an underdamped second-order
//! spring-damper ODE per limb driven by asymmetric turbulent gusts and
//! quadratic aerodynamic drag (`F ∝ |V| V`), and composes parent-to-child
//! cantilever rotations top-down into one flat array of `LimbPose`.
//!
//! Completely dormant at `wind_strength == 0.0` with no contact on the tree:
//! zero per-frame simulation and zero foliage mapping. Contacts (`contact`)
//! add their moment to the limbs they reach, in wind or in calm, and the
//! wood too fine to be a limb flexes on its limb (`twig`).

use crate::{
    foliage::{withered, Instances},
    surface::Bounds,
    Result,
};
use grid::SpatialGrid;
use gust::turbulent_wind;
use math::{clamp_vec, saturate_vec, Quat, V3};

mod body;
mod branch;
mod carry;
#[cfg(test)]
mod chain_tests;
mod contact;
mod damage;
mod grid;
mod ground;
mod gust;
mod loose;
mod math;
mod part;
#[cfg(test)]
mod physical_tests;
#[cfg(test)]
mod push_tests;
mod rig;
#[cfg(test)]
mod tests;
mod twig;
#[cfg(test)]
mod twig_flex_tests;
mod wake;
#[cfg(test)]
mod wood_tests;

pub use body::BodyMotion;
pub use carry::Drive;
pub use contact::Contact;
pub use damage::{
    FractureEvent, FractureKind, LimbDamage, LimbInfo, LimbSection, StrikeResult, TreeDamageState,
    WOOD_DENSITY,
};
pub use ground::GroundPlane;
pub use loose::LooseTwig;
pub use part::Stance;
pub use twig::{flex, TwigContactRing, TwigImpulseSlot, TwigPose, TWIG_SLOTS};

/// One limb's deformed pose as a shader reads it (`80` bytes, `5 × vec4<f32>`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "bytemuck", derive(bytemuck::Pod, bytemuck::Zeroable))]
pub struct LimbPose {
    /// Rest collar pivot (xyz) and `1.0 / length` (w).
    pub base_rest: [f32; 4],
    /// Deformed world collar pivot (xyz) and instantaneous local gust strength (w).
    pub base_world: [f32; 4],
    /// Inherited ancestor world rotation quaternion `(x, y, z, w)`.
    pub base_quat: [f32; 4],
    /// Unit rest axis along the limb (xyz) and signed flexibility weight (w):
    /// `|w|` is the normalized flexibility weight, and `w < 0` marks a
    /// ground-anchored surface-rooted trunk whose cantilever coordinate `s`
    /// uses `point.y` instead of `dot(rel, dir)` so `y <= 0` stays stationary.
    pub dir: [f32; 4],
    /// Local cantilever bend rotation vector in radians (xyz, in rest-limb space).
    /// The fourth word is the height above which grounded props fully follow this limb.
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

    /// Where this pose carries the rest point `point` of its limb, and the
    /// rotation it turns the wood there by, as a quaternion `(x, y, z, w)`:
    /// the rigid, length-preserving cantilever every shader draws
    /// (`eval_limb` in `wind.wgsl`) and `substep` composes children with.
    pub fn deform(&self, point: [f32; 3]) -> ([f32; 3], [f32; 4]) {
        self.anchor(point, self.bearer_pose(point))
    }

    fn bearer_pose(&self, point: [f32; 3]) -> ([f32; 3], [f32; 4]) {
        let v = |a: [f32; 4]| V3(a[0], a[1], a[2]);
        let [qx, qy, qz, qw] = self.base_quat;
        let (dir, bend, base_quat) = (v(self.dir), v(self.bend), Quat(qx, qy, qz, qw));
        let rel = V3(point[0], point[1], point[2]).sub(v(self.base_rest));
        let proj = rel.dot(dir);
        let s =
            (if self.dir[3] < 0.0 { point[1] } else { proj } * self.base_rest[3]).clamp(0.0, 1.0);
        let axial = dir.scale(proj);
        let off = rel.sub(axial);
        let q_chord = Quat::from_rotvec(bend.scale(0.5 * s));
        let q_tan = Quat::from_rotvec(bend.scale(s));
        let local = q_chord.rotate(axial).add(q_tan.rotate(off));
        let world = v(self.base_world).add(base_quat.rotate(local));
        let rot = base_quat.mul(q_tan).normalize();
        ([world.0, world.1, world.2], rot.arr())
    }

    fn anchor(&self, point: [f32; 3], (at, rot): ([f32; 3], [f32; 4])) -> ([f32; 3], [f32; 4]) {
        let height = self.bend[3];
        if height > 0. && point[1] < height {
            let t = (point[1] / height).max(0.);
            let w = t * t * (3. - 2. * t);
            let rot = Quat(rot[0], rot[1], rot[2], rot[3]);
            let p = std::array::from_fn(|i| point[i] + w * (at[i] - point[i]));
            let q = Quat(w * rot.0, w * rot.1, w * rot.2, 1. + w * (rot.3 - 1.));
            return (p, q.normalize().arr());
        }
        (at, rot)
    }
}

#[derive(Clone, Debug)]
struct Limb {
    /// The branch it is the hinge of (`Branches::list`).
    branch: u32,
    parent: u32,
    /// Branching order: `0` the trunk, `1` a bough on it, and so on outward.
    order: u32,
    /// True for trunk runs (`order == 0` / stem runs).
    is_trunk: bool,
    pivot: V3,
    dir: V3,
    inv_len: f32,
    /// Largest cross-section radius of this structural run (metres).
    radius: f32,
    /// Actual sampled curve points & radii along the run for accurate strike section & cuts.
    profile: Vec<damage::LimbSample>,
    omega0: f32,
    zeta: f32,
    compliance: f32,
    /// Radians a unit of a contact's push at its midpoint turns it by: what
    /// its own wood gives, where `compliance` is its lean to the wind.
    give: f32,
    max_rad: f32,
    // Integrated 3D cantilever bend state (rad and rad/s) in rest-limb space.
    bend: V3,
    vel: V3,
    /// On a woken limb, the bend that leaves it where its bearer would draw
    /// it asleep; `bend` springs back to it. Zero on the tree's own limbs.
    ride: V3,
    /// How firmly a contact holds it, up to one.
    held: f32,
    // Composed world state at this limb's collar for child inheritance.
    base_world: V3,
    base_quat: Quat,
    /// True only on ground-rooted trunks of trees with surface roots so `y <= 0` stays fixed.
    ground_anchor: bool,
}

impl Limb {
    /// `branch::slack` of the wood it has.
    fn slack(&self) -> f32 {
        let wood = self.profile.iter().map(|s| (s.pos, s.radius));
        branch::slack(wood, self.pivot, self.dir, 1.0 / self.inv_len)
    }

    /// Writes where this limb stands into its `pose`, in a gust of strength
    /// `gust`.
    fn draw(&self, pose: &mut LimbPose, gust: f32) {
        let (at, bend) = (self.base_world, self.bend);
        pose.base_world = [at.0, at.1, at.2, gust];
        pose.base_quat = self.base_quat.arr();
        pose.bend = [bend.0, bend.1, bend.2, pose.bend[3]];
    }
}

/// Compact curve point sample kept for lazy foliage/organ limb assignment.
#[derive(Clone, Copy, Debug)]
struct SamplePoint {
    pos: [f32; 3],
    limb: u32,
}

/// The limb nearest to placement `i`.
fn limb(grid: &SpatialGrid, inst: &Instances, i: usize) -> u32 {
    let p = inst.position(i);
    grid.nearest([p.x as f32, p.y as f32, p.z as f32])
}

/// The limb of each floret. An inflorescence moves as one, with the limb at its
/// seat: a floret can hang nearer to another. Its rachis follows its florets.
fn seated(grid: &SpatialGrid, inst: &Instances) -> Vec<u32> {
    let mut seat = None;
    let mut limbs: Vec<u32> = (0..inst.len())
        .rev()
        .map(|i| {
            if withered(inst.leaves[i]) {
                seat = Some(limb(grid, inst, i));
            }
            seat.unwrap_or_else(|| limb(grid, inst, i))
        })
        .collect();
    limbs.reverse();
    limbs
}

/// Where each floret of `inst` is held: at the seat of its cluster, or where
/// its own stalk, `pedicel` metres at the longest, leaves the wood.
#[cfg(feature = "geometry")]
pub(crate) fn held(inst: &Instances, pedicel: f64) -> Vec<crate::math::Vec3> {
    let mut seat = None;
    let mut all: Vec<_> = (0..inst.len())
        .rev()
        .map(|i| {
            let at = inst.position(i);
            if withered(inst.leaves[i]) {
                seat = Some(at);
            }
            // A stalk is straight, along the floret's own axis.
            seat.unwrap_or_else(|| {
                let grown = inst.development.get(i).map_or(255, |stage| stage[3]);
                let m = inst.matrix(i);
                let axis = crate::math::Vec3::new(m[4].into(), m[5].into(), m[6].into());
                at - axis.normalized() * (pedicel * f64::from(grown) / 255.)
            })
        })
        .collect();
    all.reverse();
    all
}

/// The run of `curve` each floret grows on, `held` where `held` says.
#[cfg(feature = "geometry")]
pub(crate) fn seats(curve: &crate::surface::Curve, held: &[crate::math::Vec3]) -> Vec<u32> {
    let sample = |(run, limb): (usize, &crate::surface::CurveRun)| {
        let points = &curve.points[limb.first as usize..][..limb.count as usize];
        points.iter().map(move |p| SamplePoint {
            pos: [p.centre.x as f32, p.centre.y as f32, p.centre.z as f32],
            limb: run as u32,
        })
    };
    let samples: Vec<_> = curve.runs.iter().enumerate().flat_map(sample).collect();
    curve.bounds().map_or(Vec::new(), |bounds| {
        let grid = SpatialGrid::build(&samples, bounds);
        let one = held.chunk_by(|a, b| a == b);
        one.flat_map(|c| {
            let limb = grid.nearest([c[0].x as f32, c[0].y as f32, c[0].z as f32]);
            std::iter::repeat_n(limb, c.len())
        })
        .collect()
    })
}

/// Cap on the limbs of its own a tree sways on in wind (trunk + primary
/// boughs + major secondary branches). Deeper branches inherit their nearest
/// simulated ancestor's rigid cantilever frame, keeping CPU stepping < 0.2 ms
/// and GPU uploads < 32 KB even on 44,000-run crowns like mature Laurelin. A
/// contact wakes the ones it reaches past the cap (`wake`).
const MAX_LIMBS: usize = 384;

/// Stateful per-tree physical wind solver, owned by whoever draws the tree.
pub struct WindSolver {
    /// The tree's `own` limbs, then the ones a contact woke (`wake`), each
    /// after its parent; `poses`, `twigs` and `twig_poses` run beside them.
    limbs: Vec<Limb>,
    own: usize,
    /// Whether branches past the tree's own limbs wake, and what they need to.
    waking: bool,
    crown: Option<Box<wake::Crown>>,
    /// Topological root-to-tip traversal order over the tree's own limbs.
    order: Vec<u32>,
    /// Maps every `CurveRun` index (`0..curve.runs.len()`) to its simulated limb
    /// index (`0..limbs.len()`).
    run_to_limb: Vec<u32>,
    poses: Vec<LimbPose>,
    /// Each limb's twigs: the lag the solver integrates and what a shader
    /// reads of it beside the limb's pose.
    twigs: Vec<twig::Twig>,
    twig_poses: Vec<TwigPose>,
    /// The contact impulses ringing in the twigs.
    ring: TwigContactRing,
    /// Cached curve samples + bounds for lazy spatial mapping when wind turns on.
    samples: Vec<SamplePoint>,
    bounds: Bounds,
    /// Cached placements waiting for lazy mapping on first windy frame.
    pending_foliage: Option<Instances>,
    pending_organ: Option<Instances>,
    /// The limbs of the last of those placements, where their runs are known.
    stood: Vec<u32>,
    /// Spheres pressing on the tree, in its own space.
    contacts: Vec<Contact>,
    /// A contact, body motion, ground plane, or strike moved limbs and motion has not settled.
    contact_motion: bool,
    /// Arbitrary rigid-body frame and acceleration (`R1`); inactive at stationary upright default.
    body_motion: BodyMotion,
    body_motion_active: bool,
    /// Local terrain / solid surface planes pushing back against penetrating limbs (`R2`).
    ground_planes: Vec<GroundPlane>,
    /// Per-limb chopping notch depth, stiffness weakening, and sever flags (`R3`).
    damage: TreeDamageState,
    /// Fracture events emitted by `apply_strike` awaiting consumer pickup.
    pending_fractures: Vec<FractureEvent>,
    last_time: f32,
    active: bool,
    /// Twigs that fall, instead of limbs that sway.
    loose: Option<loose::Loose>,
}

impl Default for WindSolver {
    fn default() -> Self {
        Self {
            limbs: Vec::new(),
            own: 0,
            waking: false,
            crown: None,
            order: Vec::new(),
            run_to_limb: Vec::new(),
            poses: vec![LimbPose::IDENTITY],
            twigs: Vec::new(),
            twig_poses: vec![TwigPose::default()],
            ring: TwigContactRing::default(),
            samples: Vec::new(),
            bounds: Bounds {
                min: crate::math::Vec3::ZERO,
                max: crate::math::Vec3::ZERO,
            },
            pending_foliage: None,
            pending_organ: None,
            stood: Vec::new(),
            contacts: Vec::new(),
            contact_motion: false,
            body_motion: BodyMotion::default(),
            body_motion_active: false,
            ground_planes: Vec::new(),
            damage: TreeDamageState::default(),
            pending_fractures: Vec::new(),
            last_time: 0.0,
            active: false,
            loose: None,
        }
    }
}

impl WindSolver {
    /// Maps each `CurveRun` index to its compact simulated limb index
    /// (`0..poses.len()`), as the tree stands at rest.
    pub fn run_to_limb(&self) -> &[u32] {
        &self.run_to_limb
    }

    /// Each limb's parent limb (`u32::MAX` at a root) and its branching order
    /// (`0` the trunk), in limb order: with a rest pose's pivot, axis and
    /// length, the chord a consumer hangs something on or tests a hit against.
    pub fn links(&self) -> impl Iterator<Item = [u32; 2]> + '_ {
        self.limbs.iter().map(|l| [l.parent, l.order])
    }

    /// Map a resident prefix to its nearest above-ground curve samples,
    /// using the caller's per-run motion owners independently of Hero physics.
    pub fn leaf_limb_map(
        curve: &crate::surface::Curve,
        bounds: Bounds,
        foliage: &Instances,
        resident: usize,
        run_to_limb: &[u32],
    ) -> Vec<u32> {
        let count = resident.min(foliage.len());
        let mut samples = Vec::with_capacity(curve.points.len());
        for (run, &limb) in curve.runs.iter().zip(run_to_limb) {
            if !run.root {
                samples.extend(curve.run_points(run).iter().map(|point| {
                    let p = point.centre;
                    SamplePoint {
                        pos: [p.x as f32, p.y as f32, p.z as f32],
                        limb,
                    }
                }));
            }
        }
        if samples.is_empty() {
            return vec![0; count];
        }
        let grid = SpatialGrid::build(&samples, bounds);
        (0..count)
            .map(|i| {
                let p = foliage.position(i);
                grid.nearest([p.x as f32, p.y as f32, p.z as f32])
            })
            .collect()
    }

    /// Lazily resolves per-placement limb indices on the first windy frame.
    /// Returns `(foliage_limbs, organ_limbs)` only once per submitted tree; on a
    /// `waking` solver they name branches (`take_rides`).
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
        let leaves = |inst: Instances| (0..inst.len()).map(|i| limb(&grid, &inst, i)).collect();
        let mut organ = organ.map(|inst| seated(&grid, &inst));
        if let Some(limbs) = &mut organ {
            let first = limbs.len().saturating_sub(self.stood.len());
            limbs.splice(first.., std::mem::take(&mut self.stood));
        }
        (foliage.map(leaves), organ)
    }

    /// Has the last of the organs `set_tree` was given move with the runs of
    /// the curve they stand on, `runs`, one each: on the bark of a thick limb
    /// the middle of a thinner one can be nearer than its own.
    pub fn stand_on(&mut self, runs: &[u32]) {
        let of_run = match self.waking {
            true => self.run_to_branch(),
            false => self.run_to_limb(),
        };
        let limb = |run: &u32| of_run.get(*run as usize).copied().unwrap_or(0);
        self.stood = runs.iter().map(limb).collect();
    }

    /// Number of simulated structural limbs.
    pub fn limb_count(&self) -> usize {
        self.limbs.len()
    }

    /// Read-only geometric metadata for one simulated limb.
    pub fn limb_info(&self, limb_id: u32) -> Option<LimbInfo> {
        let l = self.limbs.get(limb_id as usize)?;
        Some(LimbInfo {
            limb_id,
            parent: l.parent,
            order: l.order,
            is_trunk: l.is_trunk,
            pivot: [l.pivot.0, l.pivot.1, l.pivot.2],
            dir: [l.dir.0, l.dir.1, l.dir.2],
            length: 1.0 / l.inv_len,
            radius: l.radius,
        })
    }

    /// Samples the real curve position, unit tangent, and cross-section radius
    /// at normalized arc fraction `s` in `[0.0, 1.0]` along `limb_id`.
    pub fn limb_section(&self, limb_id: u32, s: f32) -> Option<LimbSection> {
        let l = self.limbs.get(limb_id as usize)?;
        Some(damage::sample_limb(l, s))
    }

    /// Sets the tree body's world-to-local orientation and local linear/angular
    /// motion (`R1`). Defaults to stationary upright (`[0,0,0,1]`, zero accel/vel),
    /// which stays bit-identical to the unmodified wind solver.
    pub fn set_body_motion(
        &mut self,
        world_to_local_quat: [f32; 4],
        linear_accel_local: [f32; 3],
        angular_vel_local: [f32; 3],
        angular_accel_local: [f32; 3],
    ) -> Result<()> {
        let motion = BodyMotion::new(
            world_to_local_quat,
            linear_accel_local,
            angular_vel_local,
            angular_accel_local,
        )?;
        self.body_motion_active = motion.is_active();
        self.body_motion = motion;
        Ok(())
    }

    /// Current rigid-body motion state.
    pub fn body_motion(&self) -> BodyMotion {
        self.body_motion
    }

    /// Replaces the local terrain / solid surface planes pressing back against
    /// penetrating limbs (`R2`). An empty slice releases terrain contact.
    pub fn apply_ground_planes(&mut self, planes: &[GroundPlane]) {
        self.ground_planes.clear();
        self.ground_planes.extend_from_slice(planes);
    }

    /// Injects a physical axe or pruning strike (`R3`): imparts localized +
    /// coupled crown angular velocity shudder, accumulates cut depth scaled by
    /// segment diameter `2 * r`, weakens local cantilever stiffness `EI`, and
    /// queues a `FractureEvent` when `cut_depth >= 1.0`.
    pub fn apply_strike(
        &mut self,
        limb_id: u32,
        chord_s: f32,
        local_dir: [f32; 3],
        impulse_ns: f32,
        cut_depth: f32,
    ) -> Result<StrikeResult> {
        let (result, event) = damage::apply_strike(
            &mut self.limbs,
            &self.order,
            &mut self.damage,
            limb_id,
            chord_s,
            local_dir,
            impulse_ns,
            cut_depth,
        )?;
        if impulse_ns > 0.0 || cut_depth > 0.0 {
            self.active = true;
            self.contact_motion = true;
        }
        if let Some(ev) = event {
            self.pending_fractures.push(ev);
        }
        Ok(result)
    }

    /// Drains all fracture events emitted since the previous call.
    pub fn take_fractures(&mut self) -> Vec<FractureEvent> {
        std::mem::take(&mut self.pending_fractures)
    }

    /// Picks the nearest simulated limb and exact arc fraction `s` in `[0, 1]`
    /// to `local_point` by projecting onto every deformed segment of each
    /// limb's retained curve profile (optionally restricted to `allowed_limbs`).
    /// A limb that `isolate_parted` left out is not there to be picked.
    pub fn pick_limb(
        &self,
        local_point: [f32; 3],
        allowed_limbs: Option<&[u32]>,
    ) -> Option<(u32, f32)> {
        let pick = |among: &mut dyn Iterator<Item = u32>| {
            damage::pick_limb(&self.limbs, &self.poses, local_point, among)
        };
        match allowed_limbs {
            Some(allowed) => pick(&mut allowed.iter().copied()),
            None => {
                let woken = self.own as u32..self.limbs.len() as u32;
                pick(&mut self.order.iter().copied().chain(woken))
            }
        }
    }

    /// Isolates simulation to `active_limbs` for a detached branch or felled
    /// upper trunk: any active limb whose parent is outside `active_limbs`
    /// becomes an independent root (`parent = u32::MAX`) so it inherits zero
    /// motion from removed ancestors, while inactive limbs stay frozen at rest
    /// and all `limb_id` indices remain aligned with the source mesh.
    ///
    /// When `cut_root` is `Some((root_limb_id, cut_s))`, the struck root limb's
    /// simulated pivot, length, axis, profile, and pose anchor are truncated at
    /// `cut_s` so removed proximal wood behind the cut plane cannot receive
    /// contacts or transmit forces.
    pub fn isolate_limbs(
        &mut self,
        active_limbs: &[u32],
        cut_root: Option<(u32, f32)>,
    ) -> Result<()> {
        self.isolate_parted(active_limbs, cut_root.as_slice())
    }

    /// The same where a cut parted any number of limbs from their feet.
    pub fn isolate_parted(&mut self, active_limbs: &[u32], cut_roots: &[(u32, f32)]) -> Result<()> {
        if active_limbs.is_empty() {
            return Err(crate::Error::InvalidValue {
                field: "isolate_limbs",
                value: "empty".into(),
            });
        }
        let mut keep = vec![false; self.limbs.len()];
        for &id in active_limbs {
            let idx = id as usize;
            if idx >= self.limbs.len() {
                return Err(crate::Error::InvalidValue {
                    field: "isolate_limbs.limb_id",
                    value: format!("{id}"),
                });
            }
            keep[idx] = true;
        }
        for &(root_id, cut_s) in cut_roots {
            let ridx = root_id as usize;
            if ridx >= self.limbs.len() || !keep[ridx] {
                return Err(crate::Error::InvalidValue {
                    field: "isolate_limbs.cut_root",
                    value: format!("{root_id}"),
                });
            }
            if !cut_s.is_finite() || !(0.0..=1.0).contains(&cut_s) {
                return Err(crate::Error::InvalidValue {
                    field: "isolate_limbs.cut_s",
                    value: format!("{cut_s}"),
                });
            }
            if cut_s > 0.0 {
                let cut_sec = damage::sample_limb(&self.limbs[ridx], cut_s);
                let tip_sec = damage::sample_limb(&self.limbs[ridx], 1.0);
                let new_pivot = V3(
                    cut_sec.position[0],
                    cut_sec.position[1],
                    cut_sec.position[2],
                );
                let tip_v = V3(
                    tip_sec.position[0],
                    tip_sec.position[1],
                    tip_sec.position[2],
                );
                let chord = tip_v.sub(new_pivot);
                let chord_len = chord.len();
                let new_len = chord_len.max(0.05);
                let new_dir = if chord_len > 1e-4 {
                    chord.scale(1.0 / chord_len)
                } else {
                    V3(cut_sec.tangent[0], cut_sec.tangent[1], cut_sec.tangent[2])
                };

                let limb = &mut self.limbs[ridx];
                let slack = limb.slack();
                limb.pivot = new_pivot;
                limb.base_world = new_pivot;
                limb.dir = new_dir;
                limb.inv_len = 1.0 / new_len;
                limb.radius = cut_sec.radius;
                let rem = (1.0 - cut_s).max(1e-4);
                let mut truncated = Vec::with_capacity(limb.profile.len());
                truncated.push(damage::LimbSample {
                    frac: 0.0,
                    pos: new_pivot,
                    radius: cut_sec.radius,
                });
                for pt in &limb.profile {
                    if pt.frac > cut_s {
                        truncated.push(damage::LimbSample {
                            frac: ((pt.frac - cut_s) / rem).clamp(0.0, 1.0),
                            pos: pt.pos,
                            radius: pt.radius,
                        });
                    }
                }
                if truncated.len() < 2 {
                    truncated.push(damage::LimbSample {
                        frac: 1.0,
                        pos: tip_v,
                        radius: tip_sec.radius,
                    });
                }
                limb.profile = truncated;
                if slack > 0.0 {
                    limb.give *= limb.slack() / slack;
                }
                limb.cut_loose();
                if let Some(pose) = self.poses.get_mut(ridx) {
                    pose.base_rest = [new_pivot.0, new_pivot.1, new_pivot.2, limb.inv_len];
                    pose.base_world = [new_pivot.0, new_pivot.1, new_pivot.2, 0.0];
                    pose.base_quat = [0.0, 0.0, 0.0, 1.0];
                    // Clear negative ground-anchor marker so LimbPose::deform uses the new
                    // pivot-relative chord coordinate matching child substep kinematics.
                    pose.dir = [new_dir.0, new_dir.1, new_dir.2, pose.dir[3].abs()];
                    pose.bend[..3].fill(0.);
                }
            }
        }
        for (i, limb) in self.limbs.iter_mut().enumerate() {
            if keep[i] {
                // A detached prop no longer borrows the bearer's pivot or
                // ground reference. Its own profile is now an ordinary limb.
                if self.poses[i].bend[3] > 0. {
                    self.poses[i] = LimbPose {
                        base_rest: [limb.pivot.0, limb.pivot.1, limb.pivot.2, limb.inv_len],
                        base_world: [limb.pivot.0, limb.pivot.1, limb.pivot.2, 0.],
                        dir: [
                            limb.dir.0,
                            limb.dir.1,
                            limb.dir.2,
                            self.poses[i].dir[3].abs(),
                        ],
                        ..LimbPose::IDENTITY
                    };
                }
                if limb.parent != u32::MAX && !keep[limb.parent as usize] {
                    limb.cut_loose();
                    if let Some(pose) = self.poses.get_mut(i) {
                        pose.dir[3] = pose.dir[3].abs();
                    }
                }
            } else {
                limb.bend = V3::ZERO;
                limb.vel = V3::ZERO;
                limb.base_world = limb.pivot;
                limb.base_quat = Quat::IDENTITY;
                if let Some(pose) = self.poses.get_mut(i) {
                    pose.base_world =
                        [pose.base_rest[0], pose.base_rest[1], pose.base_rest[2], 0.0];
                    pose.base_quat = [0.0, 0.0, 0.0, 1.0];
                    pose.bend[..3].fill(0.);
                }
                self.twigs[i].rest();
                self.twig_poses[i].whip = [0.0; 3];
            }
        }
        self.order.retain(|&idx| keep[idx as usize]);
        Ok(())
    }

    /// Current structural damage state across all simulated limbs.
    pub fn damage_state(&self) -> &TreeDamageState {
        &self.damage
    }

    /// Replaces the spheres pressing on the tree (in its own space). They act
    /// from the next `advance`; an empty set releases the limbs to spring back.
    pub fn set_contacts(&mut self, contacts: &[Contact]) {
        self.contacts.clear();
        self.contacts.extend_from_slice(contacts);
    }

    /// Whether contacts, body motion, terrain planes, damage, or settling
    /// impulse motion are active, so a calm tree must keep advancing.
    pub fn touched(&self) -> bool {
        !self.contacts.is_empty()
            || self.contact_motion
            || self.body_motion_active
            || !self.ground_planes.is_empty()
            || self.damage.is_damaged()
    }

    /// Whether the poses are the last step's: not on a tree just set, nor on
    /// one back at rest, whose next step starts it from its rest poses.
    pub fn running(&self) -> bool {
        self.active
    }

    /// Whether a contact has moved the limbs or their twigs and they have
    /// not settled, so the tree is drawn off rest even in calm.
    pub fn contact_moved(&self) -> bool {
        self.contact_motion
    }

    /// Each limb's twigs as a shader reads them, in limb order beside `poses`.
    pub fn twigs(&self) -> &[TwigPose] {
        &self.twig_poses
    }

    /// The contact impulses ringing in the twigs, in the tree's own space.
    pub fn twig_contacts(&self) -> &TwigContactRing {
        &self.ring
    }

    /// Where the tree draws the rest point `point` that limb `limb_id`
    /// poses, and the rotation it turns it by: the limb's pose, then its
    /// twigs' flex (`flex`). None past the rows of `poses`.
    pub fn deform(&self, limb_id: u32, point: [f32; 3]) -> Option<([f32; 3], [f32; 4])> {
        let (pose, twig) = (
            self.poses.get(limb_id as usize)?,
            self.twig_poses.get(limb_id as usize)?,
        );
        Some(flex(
            pose,
            twig,
            &self.ring.slots()[..self.ring.count()],
            point,
        ))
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
        self.sleep_past(self.own);
        for (limb, pose) in self.limbs.iter_mut().zip(self.poses.iter_mut()) {
            limb.bend = V3::ZERO;
            limb.vel = V3::ZERO;
            limb.base_world = limb.pivot;
            limb.base_quat = Quat::IDENTITY;
            pose.base_world = [pose.base_rest[0], pose.base_rest[1], pose.base_rest[2], 0.0];
            pose.base_quat = Quat::IDENTITY.arr();
            pose.bend[..3].fill(0.);
        }
        self.still_twigs();
        self.ring.clear();
        true
    }

    /// The twigs back on their limbs, with no lag behind them.
    fn still_twigs(&mut self) {
        for (twig, pose) in self.twigs.iter_mut().zip(self.twig_poses.iter_mut()) {
            twig.rest();
            pose.whip = [0.0; 3];
        }
    }

    /// Advances the spring-damper simulation to elapsed time `seconds`.
    pub fn advance(&mut self, seconds: f32, strength: f32, direction_rad: f32, gust: f32) {
        self.advance_lagged(seconds, 0.0, strength, direction_rad, gust);
    }

    /// Advances the spring-damper simulation to world clock `seconds` shifted by
    /// spatial gust `lag` (`t_local = seconds - lag`), so trees at different
    /// downwind positions warm-start and step smoothly along the travelling wave.
    pub fn advance_lagged(
        &mut self,
        seconds: f32,
        lag: f32,
        strength: f32,
        direction_rad: f32,
        gust: f32,
    ) {
        if self.fall_on(seconds) {
            return;
        }
        self.wake();
        let calm = strength <= 0.0;
        let physical_active = self.body_motion_active || self.damage.is_damaged();
        if self.limbs.is_empty()
            || (calm
                && !self.contact_motion
                && !physical_active
                && !self.contact_reaches()
                && !self.ground_reaches()
                && !TwigContactRing::reached(&self.contacts, self.bounds))
        {
            // Nothing drives the limbs, so nothing whips their twigs.
            self.still_twigs();
            return;
        }
        self.ring.press(&self.contacts, self.bounds);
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
        self.lull();
        if reached || physical_active || self.ring.count() > 0 {
            self.contact_motion = true;
        } else if !calm {
            self.contact_motion = false;
        } else if self.settled() {
            self.reset();
        }
    }

    /// Whether any ground plane penetrates a limb it bends where that stands now.
    fn ground_reaches(&self) -> bool {
        !self.ground_planes.is_empty()
            && self.limbs.iter().filter(|l| l.parent != u32::MAX).any(|l| {
                let len = 1.0 / l.inv_len;
                ground::moment(
                    &self.ground_planes,
                    l.base_world,
                    l.base_quat,
                    l.dir,
                    l.bend,
                    l.vel,
                    len,
                    l.radius,
                    1.0,
                )
                .is_some()
            })
    }

    /// Whether any contact reaches a limb where it stands now.
    fn contact_reaches(&self) -> bool {
        !self.contacts.is_empty()
            && self
                .limbs
                .iter()
                .any(|l| contact::near(&self.contacts, l.base_world, l.chord(), 0.0))
    }

    /// Whether every limb, and its twigs' lag behind it, is within a tenth
    /// of a milliradian of rest and slower than a milliradian a second, and
    /// no contact impulse rings in the twigs: half a millimetre at the tip
    /// of a 5 m bough, so the snap to exact rest cannot be seen. True of a
    /// tree nothing has moved and of one a calm `advance` has returned to rest.
    pub fn settled(&self) -> bool {
        self.limbs
            .iter()
            .all(|l| l.bend.len_sq() < 1e-8 && l.vel.len_sq() < 1e-6)
            && self.twigs.iter().all(twig::Twig::quiet)
            && self.ring.count() == 0
    }

    /// One integration step; returns whether a contact reached any limb.
    fn substep(&mut self, dt: f32, t: f32, strength: f32, dir: (f32, f32), gust: f32) -> bool {
        let mut reached = false;
        self.ring.step(dt);
        for k in 0..self.order.len() {
            let i = self.order[k] as usize;
            let parent = self.limbs[i].parent;
            let anchor = self.poses[i].bend[3];
            if anchor > 0. && parent != u32::MAX {
                // Strike propagation visits the whole subtree. Passive
                // supports have no independent oscillator to dissipate it.
                self.limbs[i].bend = V3::ZERO;
                self.limbs[i].vel = V3::ZERO;
                self.lean_on(i, parent as usize);
                continue;
            }
            let (base_world, base_quat, base_spin) = self.foot(i);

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

            let len = 1.0 / limb.inv_len;
            // What stands on no other limb is the body itself, which its owner lays on
            // the ground: the ground bends what hangs on it.
            let planes = match parent {
                u32::MAX => &[],
                _ => &self.ground_planes[..],
            };
            let extended = self.body_motion_active
                || !self.ground_planes.is_empty()
                || self.damage.is_damaged();

            let (target, w0, bend_cap) = if !extended {
                let force_local = base_quat.conj().rotate(force_world);
                // Torque axis `dir × F` bends the limb strictly downwind without stretch.
                let torque = limb.dir.cross(force_local).scale(limb.compliance);
                let pushed = limb.pressed(&self.contacts, limb.give);
                let target = match pushed {
                    Some(m) => {
                        reached = true;
                        contact::saturate(torque, m, limb.max_rad)
                    }
                    None => saturate_vec(torque, limb.max_rad),
                };
                (target, limb.omega0, limb.max_rad * 1.25)
            } else {
                let dmg = self.damage.limb_damage(i as u32);
                let stiffness = dmg.map_or(1.0, |d| d.stiffness_factor);
                let eff_w0 = limb.omega0 * stiffness.sqrt();
                let comp_scale = if stiffness < 0.15 { 0.15 } else { stiffness };
                let eff_compliance = limb.compliance / comp_scale;

                let wind_in_tree = if self.body_motion_active {
                    self.body_motion.quat().rotate(force_world)
                } else {
                    force_world
                };
                let force_local = base_quat.conj().rotate(wind_in_tree);
                let mut torque = limb.dir.cross(force_local).scale(eff_compliance);

                if self.body_motion_active {
                    torque = torque.add(self.body_motion.torque(
                        mid_world,
                        base_quat,
                        limb.dir,
                        eff_compliance,
                        len,
                    ));
                }

                if let Some(d) = dmg {
                    if d.cut_depth > 0.0 && !d.severed {
                        let droop_f = V3(d.notch_dir[0], d.notch_dir[1] - 0.6, d.notch_dir[2])
                            .scale(0.35 * d.cut_depth * d.cut_depth);
                        let droop_rest = base_quat.conj().rotate(droop_f);
                        torque = torque.add(limb.dir.cross(droop_rest).scale(eff_compliance));
                    }
                }

                let pushed = limb.pressed(&self.contacts, limb.give / comp_scale);
                let ground_m = ground::moment(
                    planes,
                    base_world,
                    base_quat,
                    limb.dir,
                    limb.bend,
                    limb.vel,
                    len,
                    limb.radius,
                    eff_compliance,
                );

                let cap = if ground_m.is_some() {
                    limb.ground_cap()
                } else {
                    limb.max_rad
                };
                if let Some(gm) = ground_m {
                    reached = true;
                    torque = torque.add(gm);
                }
                let target = match pushed {
                    Some(m) => {
                        reached = true;
                        contact::saturate(torque, m, cap)
                    }
                    None => saturate_vec(torque, cap),
                };
                (target, eff_w0, cap * 1.25)
            };

            // A pure hard safety clamp (never iterative rational shrinkage,
            // which adds huge dt-dependent artificial drag and causes stutter).
            let bend_before = limb.bend;
            limb.swing(target, w0, dt);
            limb.bend = clamp_vec(limb.bend, bend_cap);

            if !planes.is_empty() {
                if ground::project_clearance(
                    planes,
                    base_world,
                    base_quat,
                    limb.dir,
                    len,
                    limb.radius,
                    limb.ground_cap() * 1.25,
                    &mut limb.bend,
                    &mut limb.vel,
                ) {
                    reached = true;
                }
            }

            limb.draw(&mut self.poses[i], local_gust);

            // The twigs lag the frame their limb's tip turns with.
            let twig = &mut self.twigs[i];
            twig.base_spin = base_spin;
            twig.bend_rate = twig::rate(limb.bend.sub(bend_before), dt);
            let whip = twig.step(base_quat.conj().rotate(base_spin).add(twig.bend_rate), dt);
            self.twig_poses[i].whip = [whip.0, whip.1, whip.2];
        }
        for i in self.own..self.limbs.len() {
            reached |= self.step_woken(i, dt);
        }
        reached
    }

    /// Limb `i`, a prop, drawn with the limb it bears.
    fn lean_on(&mut self, i: usize, parent: usize) {
        let anchor = self.poses[i].bend[3];
        self.poses[i] = self.poses[parent];
        self.poses[i].bend[3] = anchor;
        self.twig_poses[i] = self.twig_poses[parent];
    }

    /// Where limb `i` stands on its parent as that is bent, how it is turned
    /// there, and how fast it turns.
    fn foot(&self, i: usize) -> (V3, Quat, V3) {
        let limb = &self.limbs[i];
        if limb.parent == u32::MAX {
            return (limb.pivot, Quat::IDENTITY, V3::ZERO);
        }
        let parent = &self.limbs[limb.parent as usize];
        let (world, quat, s) = parent.carry(limb.pivot);
        let turning = &self.twigs[limb.parent as usize];
        let spin = parent.base_quat.rotate(turning.bend_rate.scale(s));
        (world, quat, turning.base_spin.add(spin))
    }

    pub fn poses(&self) -> &[LimbPose] {
        if self.poses.is_empty() {
            std::slice::from_ref(&LimbPose::IDENTITY)
        } else {
            &self.poses
        }
    }
}
