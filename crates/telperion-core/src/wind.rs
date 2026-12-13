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
//! add their moment to the limbs they reach, in wind or in calm.

use crate::{foliage::Instances, surface::Bounds};
use grid::SpatialGrid;
use gust::turbulent_wind;
use math::{clamp_vec, saturate_vec, Quat, V3};

mod contact;
mod grid;
mod gust;
mod math;
mod rig;
#[cfg(test)]
mod tests;

pub use contact::Contact;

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
        (
            [world.0, world.1, world.2],
            base_quat.mul(q_tan).normalize().arr(),
        )
    }
}

#[derive(Clone, Debug)]
struct Limb {
    parent: u32,
    /// Branching order: `0` the trunk, `1` a bough on it, and so on outward.
    order: u32,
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

/// Stateful per-tree physical wind solver, owned by whoever draws the tree.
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
                min: crate::math::Vec3::ZERO,
                max: crate::math::Vec3::ZERO,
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

impl WindSolver {
    /// Maps each `CurveRun` index to its compact simulated limb index (`0..poses.len()`).
    pub fn run_to_limb(&self) -> &[u32] {
        &self.run_to_limb
    }

    /// Each limb's parent limb (`u32::MAX` at a root) and its branching order
    /// (`0` the trunk), in limb order: with a rest pose's pivot, axis and
    /// length, the chord a consumer hangs something on or tests a hit against.
    pub fn links(&self) -> impl Iterator<Item = [u32; 2]> + '_ {
        self.limbs.iter().map(|l| [l.parent, l.order])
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
    pub fn advance_lagged(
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
    /// 5 m bough, so the snap to exact rest cannot be seen. True of a tree
    /// nothing has moved and of one a calm `advance` has returned to rest.
    pub fn settled(&self) -> bool {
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
                let along = if p.ground_anchor {
                    self.limbs[i].pivot.1
                } else {
                    proj
                };
                let s = (along * p.inv_len).clamp(0.0, 1.0);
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
