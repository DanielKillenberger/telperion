//! A solver on another thread: what of a tree's solver a step reads, as
//! bytes, and one frame of its sway as a caller asks for it. The solver read
//! back steps exactly as the one it was taken from; it carries no damage and
//! wakes no branch past the tree's own limbs.

use super::{
    math::{Quat, V3},
    twig::Twig,
    Contact, Limb, LimbPose, TwigPose, WindSolver,
};
use crate::{math::Vec3, surface::Bounds, Error, Result};

/// The longest gap one `advance` closes, in seconds.
const STEP: f32 = 0.1;
/// Words the header takes (the limbs' count, the twig ring's rate, the
/// tree's box), then each limb.
const HEAD: usize = 14;
const LIMB: usize = 41;

/// What drives a tree in one frame, in the tree's own space.
#[derive(Clone, Copy, Debug)]
pub struct Drive<'a> {
    /// The world clock, and how long after it the tree's gusts pass.
    pub seconds: f32,
    pub lag: f32,
    /// The ambient wind; none at a `strength` of zero.
    pub strength: f32,
    pub direction_rad: f32,
    pub gust: f32,
    pub contacts: &'a [Contact],
}

impl WindSolver {
    /// One frame of sway: steps the tree in wind or while a contact moves
    /// it, and lays it to rest otherwise. Whether its poses may have changed.
    pub fn drive(&mut self, now: Drive) -> bool {
        self.set_contacts(now.contacts);
        if now.strength > 0.0 {
            let Drive { seconds, lag, .. } = now;
            self.advance_lagged(seconds, lag, now.strength, now.direction_rad, now.gust);
        } else if self.touched() {
            self.advance_lagged(now.seconds, 0.0, 0.0, 0.0, 0.0);
        } else {
            return self.calm();
        }
        true
    }

    /// `drive` for a caller that may come late: the whole time since its last
    /// frame, at `since` on the world clock, is stepped through, and none is
    /// stepped while the clock stands where it stood.
    pub fn catch_up(&mut self, since: f32, now: Drive) {
        let gap = now.seconds - since;
        if !self.running() || gap < 0.0 {
            self.drive(now);
            return;
        }
        let steps = (gap / STEP).ceil() as u32;
        for left in (0..steps).rev() {
            let seconds = now.seconds - gap * left as f32 / steps as f32;
            self.drive(Drive { seconds, ..now });
        }
    }

    /// This tree's own limbs at rest, as `from_rig` reads them.
    pub fn rig(&self) -> Vec<u8> {
        let mut words = Vec::with_capacity(HEAD + self.own * LIMB);
        words.extend([self.own as u32, self.ring.omega().to_bits()]);
        let Bounds { min, max } = self.bounds;
        for side in [min.x, min.y, min.z, max.x, max.y, max.z] {
            let bits = side.to_bits();
            words.extend([bits as u32, (bits >> 32) as u32]);
        }
        for i in 0..self.own {
            let (l, pose, twig) = (&self.limbs[i], &self.poses[i], &self.twig_poses[i]);
            let kind = u32::from(l.is_trunk) | (u32::from(l.ground_anchor) << 1);
            words.extend([l.branch, l.parent, l.order, kind]);
            let (p, d) = (l.pivot, l.dir);
            let wood = [p.0, p.1, p.2, d.0, d.1, d.2, l.inv_len, l.radius];
            let sway = [l.omega0, l.zeta, l.compliance, l.give, l.max_rad];
            let at = [pose.base_rest, pose.base_world, pose.base_quat, pose.dir];
            let twigs = [self.twigs[i].omega(), twig.core, twig.reach, twig.root];
            let floats = wood
                .into_iter()
                .chain(sway)
                .chain(at.into_iter().flatten())
                .chain(pose.bend)
                .chain(twigs);
            words.extend(floats.map(f32::to_bits));
        }
        let mut bytes = Vec::with_capacity(4 * words.len());
        for word in words {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        bytes
    }

    /// The solver `rig` was taken from, at rest.
    pub fn from_rig(rig: &[u8]) -> Result<Self> {
        let words: Vec<u32> = rig
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        let count = words.first().map_or(0, |&n| n as usize);
        let whole = count.checked_mul(LIMB).and_then(|n| n.checked_add(HEAD));
        if rig.len() % 4 != 0 || whole != Some(words.len()) {
            return Err(refused("not the length its limbs take"));
        }
        let side = |k: usize| {
            f64::from_bits(u64::from(words[2 + 2 * k]) | (u64::from(words[3 + 2 * k]) << 32))
        };
        let mut solver = Self {
            own: count,
            order: (0..count as u32).collect(),
            bounds: Bounds {
                min: Vec3::new(side(0), side(1), side(2)),
                max: Vec3::new(side(3), side(4), side(5)),
            },
            ..Self::default()
        };
        solver.ring.set_omega(f32::from_bits(words[1]));
        solver.damage.reset(count);
        if count > 0 {
            solver.poses.clear();
            solver.twig_poses.clear();
        }
        for limb in words[HEAD..].chunks_exact(LIMB) {
            solver.add_carried(limb)?;
        }
        Ok(solver)
    }

    /// Adds the limb `rig` wrote as `words`.
    fn add_carried(&mut self, words: &[u32]) -> Result<()> {
        let f = |k: usize| f32::from_bits(words[k]);
        let three = |k: usize| V3(f(k), f(k + 1), f(k + 2));
        let four = |k: usize| [f(k), f(k + 1), f(k + 2), f(k + 3)];
        let (parent, kind) = (words[1], words[3]);
        if parent != u32::MAX && parent as usize >= self.limbs.len() {
            return Err(refused("a limb before its parent"));
        }
        if !(4..LIMB).all(|k| f(k).is_finite()) || f(10) <= 0.0 {
            return Err(refused("a limb of no finite measure"));
        }
        self.limbs.push(Limb {
            branch: words[0],
            parent,
            order: words[2],
            is_trunk: kind & 1 != 0,
            pivot: three(4),
            dir: three(7),
            inv_len: f(10),
            radius: f(11),
            profile: Vec::new(),
            omega0: f(12),
            zeta: f(13),
            compliance: f(14),
            give: f(15),
            max_rad: f(16),
            bend: V3::ZERO,
            vel: V3::ZERO,
            ride: V3::ZERO,
            held: 0.0,
            base_world: three(4),
            base_quat: Quat::IDENTITY,
            ground_anchor: kind & 2 != 0,
        });
        self.poses.push(LimbPose {
            base_rest: four(17),
            base_world: four(21),
            base_quat: four(25),
            dir: four(29),
            bend: four(33),
        });
        self.twigs.push(Twig::at(f(37)));
        self.twig_poses.push(TwigPose {
            core: f(38),
            reach: f(39),
            root: f(40),
            ..TwigPose::default()
        });
        Ok(())
    }
}

fn refused(value: &str) -> Error {
    Error::InvalidValue {
        field: "wind rig",
        value: value.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mesh, presets::Preset};

    fn solver(preset: Preset) -> WindSolver {
        let mut family = preset.parameters();
        family.age = 14.0;
        let tree = mesh::drawn(&family).unwrap();
        let mut solver = WindSolver::default();
        solver.set_tree(&tree.curve, tree.motion, tree.bounds, None, None);
        solver
    }

    fn drive(seconds: f32, contacts: &[Contact]) -> Drive<'_> {
        Drive {
            seconds,
            lag: 0.7,
            strength: 0.6,
            direction_rad: 0.8,
            gust: 0.5,
            contacts,
        }
    }

    fn agree(a: &WindSolver, b: &WindSolver) {
        assert_eq!(a.poses(), b.poses());
        assert_eq!(a.twigs(), b.twigs());
        assert_eq!(a.touched(), b.touched());
    }

    #[test]
    fn a_carried_solver_sways_exactly_as_its_own() {
        let push = [Contact::new([0.4, 2.0, 0.0], 1.0, [3.0, 0.0, 1.0]).unwrap()];
        for preset in [
            Preset::OregonWhiteOak,
            Preset::NorwaySpruce,
            Preset::DatePalm,
        ] {
            let mut here = solver(preset);
            let mut there = WindSolver::from_rig(&here.rig()).unwrap();
            agree(&here, &there);
            let mut since = 0.0;
            for frame in 1..90 {
                let pressed: &[Contact] = if (40..60).contains(&frame) {
                    &push
                } else {
                    &[]
                };
                let mut now = drive(5.0 + frame as f32 / 60.0, pressed);
                // The last frames are calm: what the contact left settles.
                if frame > 55 {
                    now.strength = 0.0;
                }
                here.drive(now);
                there.catch_up(since, now);
                since = now.seconds;
                agree(&here, &there);
            }
        }
    }

    #[test]
    fn a_late_frame_covers_the_whole_time_and_a_standing_clock_none() {
        let mut steady = solver(Preset::OregonWhiteOak);
        let mut late = WindSolver::from_rig(&steady.rig()).unwrap();
        steady.drive(drive(5.0, &[]));
        late.drive(drive(5.0, &[]));
        for frame in 1..=70 {
            steady.drive(drive(5.0 + frame as f32 * 0.1, &[]));
        }
        late.catch_up(5.0, drive(12.0, &[]));
        let far = steady
            .poses()
            .iter()
            .zip(late.poses())
            .flat_map(|(p, q)| (0..3).map(move |k| (p.bend[k] - q.bend[k]).abs()))
            .fold(0.0, f32::max);
        assert!(far < 1e-3, "{far}");
        let stood = late.poses().to_vec();
        late.catch_up(12.0, drive(12.0, &[]));
        assert_eq!(stood, late.poses());
    }

    #[test]
    fn a_step_leaves_a_limbs_own_measures_as_they_rest() {
        let mut family = Preset::OregonWhiteOak.parameters();
        family.age = 28.0;
        family.traits.roots.adventitious_rooting = 1.0;
        family.traits.roots.aerial_persistence = 1.0;
        let mesh::TreeMesh {
            mut curve,
            motion,
            bounds,
            ..
        } = mesh::drawn(&family).unwrap();
        // Roots rank by width: a prop on the trunk comes before thinner ones
        // of the trunk's own.
        let first = |aerial| (curve.runs.iter()).position(|r| r.root && r.aerial == aerial);
        let (own, prop) = (first(false).unwrap(), first(true).unwrap());
        curve.runs[prop].parent = 0;
        curve.runs.swap(own, prop);
        let mut solver = WindSolver::default();
        solver.set_tree(&curve, motion, bounds, None, None);
        let measures = |solver: &WindSolver| -> Vec<_> {
            let limbs = solver.poses().iter().zip(solver.twigs());
            limbs
                .map(|(p, t)| (p.base_rest, p.dir, p.bend[3], [t.core, t.reach, t.root]))
                .collect()
        };
        let rest = measures(&solver);
        let passive =
            |&&(_, _, anchor, twig): &&(_, _, f32, [f32; 3])| anchor > 0.0 && twig[2] > 0.0;
        assert!(
            rest.iter().filter(passive).count() > 0,
            "a prop on a rooted limb"
        );
        solver.drive(drive(5.0, &[]));
        assert!(rest == measures(&solver));
    }

    #[test]
    fn a_contact_goes_across_whole() {
        let push = Contact::new([0.1, 2.0, -0.3], 0.7, [3.0, 0.0, 1.0]).unwrap();
        assert_eq!(Contact::from_parts(push.parts()).unwrap(), push);
        let mut bad = push.parts();
        bad[3] = 0.0;
        assert!(Contact::from_parts(bad).is_err());
        bad[3] = f64::NAN;
        assert!(Contact::from_parts(bad).is_err());
    }

    #[test]
    fn a_rig_it_did_not_write_is_refused() {
        let rig = solver(Preset::SilverBirch).rig();
        assert!(WindSolver::from_rig(&[]).is_err());
        assert!(WindSolver::from_rig(&rig[..rig.len() - 4]).is_err());
        let mut orphan = rig.clone();
        orphan[4 * (HEAD + 1)..][..4].copy_from_slice(&7u32.to_le_bytes());
        assert!(WindSolver::from_rig(&orphan).is_err());
        let bare = WindSolver::from_rig(&WindSolver::default().rig()).unwrap();
        assert_eq!(bare.poses(), WindSolver::default().poses());
    }
}
