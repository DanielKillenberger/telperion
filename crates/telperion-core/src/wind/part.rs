//! A cut tree goes on swaying: each half's solver starts from how the whole
//! tree stood and moved, so nothing jumps where the halves take its place.

use super::{
    body::INERTIAL_GAIN,
    contact::NEWTONS,
    math::{Quat, V3},
    Limb, WindSolver, WOOD_DENSITY,
};
use crate::{Error, Result};

/// Two limbs' feet nearer than this, in metres, are one.
const SAME: f32 = 1e-3;

pub(super) fn same(a: V3, b: V3) -> bool {
    a.sub(b).len() < SAME
}

/// How a half is turned and moved from where it was built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stance {
    pub shift: [f32; 3],
    /// A quaternion `(x, y, z, w)`, applied before the shift.
    pub turn: [f32; 4],
}

impl Stance {
    pub const STILL: Self = Self {
        shift: [0.0; 3],
        turn: [0.0, 0.0, 0.0, 1.0],
    };
}

impl Limb {
    /// Parts it from its foot. What it leaned on is gone: the whole piece moves
    /// as one body, and in that this stem bends only as its wood gives under
    /// its own weight, a bole by nothing the eye sees and a twig by much.
    pub(super) fn cut_loose(&mut self) {
        self.parent = u32::MAX;
        self.ground_anchor = false;
        let kg: f32 = self
            .profile
            .windows(2)
            .map(|p| {
                let r = 0.5 * (p[0].radius + p[1].radius);
                std::f32::consts::PI * r * r * p[1].pos.sub(p[0].pos).len() * WOOD_DENSITY
            })
            .sum();
        let sags = self.give * kg / (NEWTONS * INERTIAL_GAIN);
        self.compliance = self.compliance.min(sags);
    }
}

impl WindSolver {
    /// Goes on from how `whole` stands and moves, the solver of the tree this
    /// one's mesh was cut from. A half that kept no foot of the tree's own no
    /// longer leans with the wood below the cut: the stance returned puts it
    /// where that wood carried its thickest limb. Refuses another tree's
    /// solver, and then stays as it was.
    pub fn go_on_from(&mut self, whole: &WindSolver) -> Result<Stance> {
        if !self.is_part_of(whole) {
            return Err(Error::InvalidValue {
                field: "wind solver",
                value: "of another tree than the one that was cut".into(),
            });
        }
        if self.drop_from(whole) {
            return Ok(Stance::STILL);
        }
        let stance = self.stance_in(whole);
        self.sleep_past(self.own);
        for k in 0..self.order.len() {
            self.take_limb(self.order[k] as usize, whole);
        }
        self.ring = whole.ring.clone();
        self.last_time = whole.last_time;
        self.active = whole.active;
        self.contact_motion = whole.contact_motion;
        Ok(stance)
    }

    /// Whether every limb is one of `whole`: it ends where that one does, and
    /// starts there too unless a cut gave it a new foot.
    fn is_part_of(&self, whole: &WindSolver) -> bool {
        if let Some(loose) = &self.loose {
            return loose.is_of(whole);
        }
        self.own == whole.own
            && self.order.iter().all(|&i| {
                let (own, theirs) = (&self.limbs[i as usize], &whole.limbs[i as usize]);
                let ends = match (own.profile.last(), theirs.profile.last()) {
                    (Some(a), Some(b)) => same(a.pos, b.pos),
                    (a, b) => a.is_none() && b.is_none(),
                };
                ends && (own.parent == u32::MAX || same(own.pivot, theirs.pivot))
            })
    }

    fn stance_in(&self, whole: &WindSolver) -> Stance {
        let feet = self.order.iter().map(|&i| i as usize);
        let mut thickest: Option<usize> = None;
        for i in feet.filter(|&i| self.limbs[i].parent == u32::MAX) {
            let (own, theirs) = (&self.limbs[i], &whole.limbs[i]);
            if theirs.parent == u32::MAX && same(own.pivot, theirs.pivot) {
                return Stance::STILL;
            }
            if thickest.is_none_or(|k| self.limbs[k].radius < own.radius) {
                thickest = Some(i);
            }
        }
        let Some(foot) = thickest else {
            return Stance::STILL;
        };
        let rest = self.limbs[foot].pivot;
        let (at, turn) = whole.poses[foot].deform([rest.0, rest.1, rest.2]);
        let turned = Quat(turn[0], turn[1], turn[2], turn[3]).rotate(rest);
        let shift = V3(at[0], at[1], at[2]).sub(turned);
        Stance {
            shift: [shift.0, shift.1, shift.2],
            turn,
        }
    }

    /// Bends limb `i` as in `whole`, and stands it on its parent, which is done.
    fn take_limb(&mut self, i: usize, whole: &WindSolver) {
        self.twigs[i] = whole.twigs[i];
        self.twig_poses[i].whip = whole.twig_poses[i].whip;
        let theirs = &whole.limbs[i];
        // A limb turns evenly along its length: what a cut left of it keeps its share.
        let own = &self.limbs[i];
        let left = if own.pivot.sub(theirs.pivot).len() < SAME {
            1.0
        } else {
            let tip = own.pivot.add(own.dir.scale(1.0 / own.inv_len));
            theirs.carry(tip).2 - theirs.carry(own.pivot).2
        };
        let limb = &mut self.limbs[i];
        (limb.bend, limb.vel) = (theirs.bend.scale(left), theirs.vel.scale(left));
        limb.held = theirs.held;
        self.twigs[i].bend_rate = self.twigs[i].bend_rate.scale(left);
        let parent = self.limbs[i].parent;
        if self.poses[i].bend[3] > 0.0 && parent != u32::MAX {
            self.lean_on(i, parent as usize);
            return;
        }
        let (at, turn, spin) = self.foot(i);
        let limb = &mut self.limbs[i];
        (limb.base_world, limb.base_quat) = (at, turn);
        limb.draw(&mut self.poses[i], whole.poses[i].base_world[3]);
        self.twigs[i].ride(spin, turn);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{math::Vec3, mesh, presets::Preset};

    /// An oak in a gale.
    fn blown() -> (WindSolver, mesh::TreeMesh) {
        let mut family = Preset::OregonWhiteOak.parameters();
        family.age = 30.0;
        let tree = mesh::drawn(&family).unwrap();
        let mut solver = still(&tree);
        for frame in 0..240 {
            solver.advance(5.0 + frame as f32 / 60.0, 0.9, 0.6, 0.6);
        }
        (solver, tree)
    }

    fn still(tree: &mesh::TreeMesh) -> WindSolver {
        let mut solver = WindSolver::default();
        solver.set_tree(&tree.curve, tree.motion, tree.bounds, None, None);
        solver
    }

    fn placed(stance: Stance, p: [f32; 3]) -> V3 {
        let [x, y, z, w] = stance.turn;
        let turned = Quat(x, y, z, w).rotate(V3(p[0], p[1], p[2]));
        turned.add(V3(stance.shift[0], stance.shift[1], stance.shift[2]))
    }

    /// How far the wood of `half` that `whole` had too jumps, and how far that
    /// wood stood from its rest, both at most.
    fn jump(
        half: &WindSolver,
        stance: Stance,
        whole: &WindSolver,
        tree: &mesh::TreeMesh,
        there: impl Fn(Vec3, u32) -> bool,
    ) -> (f32, f32) {
        let mut most = (0.0f32, 0.0f32);
        for (run, limb) in tree.curve.runs.iter().zip(whole.run_to_limb()) {
            for p in tree.curve.run_points(run) {
                if !half.order.contains(limb) || !there(p.centre, *limb) {
                    continue;
                }
                let rest = [p.centre.x, p.centre.y, p.centre.z].map(|v| v as f32);
                let (was, _) = whole.deform(*limb, rest).unwrap();
                let was = V3(was[0], was[1], was[2]);
                let now = placed(stance, half.deform(*limb, rest).unwrap().0);
                most.0 = most.0.max(now.sub(was).len());
                most.1 = most.1.max(was.sub(V3(rest[0], rest[1], rest[2])).len());
            }
        }
        most
    }

    #[test]
    fn a_felled_crown_starts_where_the_wind_held_it() {
        let (whole, tree) = blown();
        let mut piece = still(&tree);
        let all: Vec<u32> = (0..whole.own as u32).collect();
        let (_, along) = piece.pick_limb([0.0, 1.3, 0.0], Some(&[0])).unwrap();
        piece.isolate_parted(&all, &[(0, along)]).unwrap();
        let stance = piece.go_on_from(&whole).unwrap();
        let above = |p: Vec3, limb| limb != 0 || p.y > 1.4;
        let (jumps, stood) = jump(&piece, stance, &whole, &tree, above);
        let (before, _) = jump(&still(&tree), Stance::STILL, &whole, &tree, above);
        assert!(stood > 0.1, "{stood}");
        // What was left of a crooked trunk leans about another line than the whole did.
        assert!(jumps < 0.04 * before, "{jumps} of {before}");
    }

    #[test]
    fn a_severed_bough_starts_where_the_tree_carried_it() {
        let (whole, tree) = blown();
        let boughs = (0..whole.own).filter(|&i| whole.limbs[i].parent == 0);
        let bough = boughs
            .max_by(|&a, &b| whole.limbs[a].radius.total_cmp(&whole.limbs[b].radius))
            .unwrap();
        let mut on_it = vec![bough as u32];
        for &i in &whole.order {
            if on_it.contains(&whole.limbs[i as usize].parent) {
                on_it.push(i);
            }
        }
        let mut piece = still(&tree);
        piece.isolate_parted(&on_it, &[]).unwrap();
        let stance = piece.go_on_from(&whole).unwrap();
        let (jumps, stood) = jump(&piece, stance, &whole, &tree, |_, _| true);
        assert!(stood > 0.1 && jumps < 1e-3, "{jumps} of {stood}");
    }

    /// An oak of sixty years topples over its stump and hits the ground.
    #[test]
    fn a_felled_trunk_stays_straight_through_its_fall() {
        let mut family = Preset::OregonWhiteOak.parameters();
        (family.age, family.skeleton.seed) = (60.0, 42);
        let mut piece = still(&mesh::drawn(&family).unwrap());
        let all: Vec<u32> = (0..piece.own as u32).collect();
        let (_, along) = piece.pick_limb([0.0, 1.3, 0.0], Some(&[0])).unwrap();
        piece.isolate_parted(&all, &[(0, along)]).unwrap();
        let foot = piece.limbs[0].pivot;
        let dt = 1.0 / 60.0;
        let (mut tilt, mut turning, mut was) = (0.05f32, 0.0f32, V3::ZERO);
        let (mut trunk, mut boughs) = (0.0f32, 0.0f32);
        for frame in 1..600 {
            let before = turning;
            let lies = tilt > std::f32::consts::FRAC_PI_2;
            turning = if lies {
                0.0
            } else {
                turning + 0.9 * tilt.sin() * dt
            };
            tilt += turning * dt;
            let to_world = Quat::from_rotvec(V3(0.0, 0.0, -tilt));
            let to_tree = to_world.conj();
            let spin = V3(0.0, 0.0, -turning);
            let speed = spin.cross(to_world.rotate(foot.scale(-1.0)));
            let pull = to_tree.rotate(speed.sub(was).scale(1.0 / dt));
            was = speed;
            piece
                .set_body_motion(
                    to_tree.arr(),
                    [pull.0, pull.1, pull.2],
                    [spin.0, spin.1, spin.2],
                    [0.0, 0.0, (before - turning) / dt],
                )
                .unwrap();
            piece.advance(frame as f32 * dt, 0.6, 0.3, 0.6);
            trunk = trunk.max(piece.limbs[0].bend.len());
            let bends = piece.limbs[1..].iter().map(|l| l.bend.len());
            boughs = bends.fold(boughs, f32::max);
        }
        // Two degrees over ten metres of trunk are not seen; its boughs whip.
        assert!(trunk < 0.035 && boughs > 0.2, "{trunk} and {boughs} rad");
    }

    /// What stands goes on to the bit, through the steps after the cut too.
    #[test]
    fn a_stump_sways_on_as_the_tree_did() {
        let (mut whole, tree) = blown();
        let mut stump = still(&tree);
        assert_eq!(stump.go_on_from(&whole).unwrap(), Stance::STILL);
        for frame in 0..60 {
            assert_eq!(stump.poses(), whole.poses());
            assert_eq!(stump.twigs(), whole.twigs());
            for solver in [&mut stump, &mut whole] {
                solver.advance(9.0 + frame as f32 / 60.0, 0.9, 0.6, 0.6);
            }
        }
    }

    #[test]
    fn another_trees_solver_is_refused() {
        let (whole, _) = blown();
        let mut family = Preset::SilverBirch.parameters();
        family.age = 20.0;
        let mut birch = still(&mesh::drawn(&family).unwrap());
        let before = birch.poses().to_vec();
        assert!(birch.go_on_from(&whole).is_err());
        assert_eq!(birch.poses(), before);
    }

    /// Two saplings of one limb each differ only in where that limb goes.
    #[test]
    fn another_tree_with_as_many_limbs_is_refused() {
        let (whole, tree) = blown();
        let mut piece = still(&tree);
        let (_, along) = piece.pick_limb([0.0, 1.3, 0.0], Some(&[0])).unwrap();
        piece.isolate_parted(&[0], &[(0, along)]).unwrap();
        let mut other = still(&tree);
        for sample in &mut other.limbs[0].profile {
            sample.pos.0 *= 1.5;
        }
        assert!(piece.go_on_from(&other).is_err());
        assert!(piece.go_on_from(&whole).is_ok());
    }
}
