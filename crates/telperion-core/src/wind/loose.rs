//! Twigs a cut let go of that are too light for a body of their own in an
//! engine. Each is a stiff limb that drops, tips over where it lands and lies
//! still. They fall through each other and through all but the ground.
use super::{
    math::{Quat, V3},
    part::same,
    GroundPlane, LimbPose, TwigPose, WindSolver,
};
use crate::math::{sort_by, Vec3};

const GRAVITY: f32 = 9.81;
/// How fast a leafy twig falls through still air at most, in metres a second.
/// Chosen by eye, not sourced.
const FASTEST: f32 = 6.0;
/// The share of its turning the air takes a second. Chosen by eye.
const AIR: f32 = 1.0;
/// Passes over the points that touch the ground a step.
const PASSES: usize = 4;
/// Slower than this for [`RESTS`] seconds, in metres a second, it lies.
const SLOW: f32 = 0.05;
const RESTS: f32 = 0.5;
/// So long after it touched the ground a twig lies, however it leans.
const SETTLED: f32 = 8.0;
/// A twig's own wood never flexes: its limb is stiffer than any reach.
const STIFF: f32 = 1e6;

/// One twig as it was built, in the tree's space.
#[derive(Clone, Debug)]
pub struct LooseTwig {
    /// Its foot and its farthest tip, each with the whole tree's limb there.
    pub ends: [(u32, Vec3); 2],
    /// The middle of its wood.
    pub centre: Vec3,
    /// Points along its wood and the radius there.
    pub wood: Vec<(Vec3, f64)>,
}

/// One twig as it falls.
#[derive(Clone, Debug)]
struct Falling {
    ends: [(u32, V3); 2],
    /// Where the limbs at its ends start and end, by which their tree is known.
    limbs: [Option<[V3; 2]>; 2],
    rest: V3,
    /// The outermost of its wood, from its middle, and the radius there.
    hull: Vec<(V3, f32)>,
    /// The mean square distance of its wood from its middle.
    spread: f32,
    at: V3,
    turn: Quat,
    vel: V3,
    spin: V3,
    /// Seconds since it touched the ground, and those it has been slow.
    landed: f32,
    slow: f32,
}

fn v3(p: Vec3) -> V3 {
    V3(p.x as f32, p.y as f32, p.z as f32)
}

/// The least turn that lays `from` along `to`, which is near it.
fn between(from: V3, to: V3) -> Quat {
    let V3(x, y, z) = from.cross(to);
    Quat(x, y, z, from.len() * to.len() + from.dot(to)).normalize()
}

fn span(tree: &WindSolver, limb: u32) -> Option<[V3; 2]> {
    let limb = tree.limbs.get(limb as usize)?;
    Some([limb.pivot, limb.profile.last()?.pos])
}

impl Falling {
    fn new(twig: &LooseTwig, whole: &WindSolver) -> Self {
        let rest = v3(twig.centre);
        let points = twig.wood.iter().map(|&(p, r)| (v3(p).sub(rest), r as f32));
        let points: Vec<_> = points.collect();
        let sum: f32 = points.iter().map(|(p, _)| p.len_sq()).sum();
        // Two steps either way of three: a twig lies on what sticks out of it.
        let step = |k: i32| (k % 5 - 2) as f32;
        let ways = (0..125).map(|k| V3(step(k), step(k / 5), step(k / 25)));
        let mut hull: Vec<usize> = ways
            .filter(|way| way.len_sq() > 0.0)
            .filter_map(|way| {
                let far = |k: usize| points[k].0.dot(way);
                (0..points.len()).max_by(|&a, &b| far(a).total_cmp(&far(b)))
            })
            .collect();
        sort_by(&mut hull, usize::cmp);
        hull.dedup();
        Self {
            ends: twig.ends.map(|(limb, end)| (limb, v3(end))),
            limbs: twig.ends.map(|(limb, _)| span(whole, limb)),
            rest,
            hull: hull.into_iter().map(|k| points[k]).collect(),
            // No wood is a point: that would spin without end.
            spread: (sum / points.len().max(1) as f32).max(1e-4),
            at: rest,
            turn: Quat::IDENTITY,
            vel: V3::ZERO,
            spin: V3::ZERO,
            landed: 0.0,
            slow: 0.0,
        }
    }

    fn lies(&self) -> bool {
        self.slow > RESTS || self.landed > SETTLED
    }

    fn step(&mut self, dt: f32, down: V3, ground: Option<&GroundPlane>) {
        if self.lies() {
            return;
        }
        let drag = GRAVITY * self.vel.len() / (FASTEST * FASTEST);
        self.vel = self.vel.add(down.scale(GRAVITY * dt));
        self.vel = self.vel.scale(1.0 / (1.0 + drag * dt));
        self.spin = self.spin.scale(1.0 / (1.0 + AIR * dt));
        if let Some(plane) = ground {
            for _ in 0..PASSES {
                self.press(dt, plane);
            }
        }
        self.at = self.at.add(self.vel.scale(dt));
        self.turn = Quat::from_rotvec(self.spin.scale(dt))
            .mul(self.turn)
            .normalize();
        let speed = self.vel.len() + self.spin.len() * self.spread.sqrt();
        // One that stands on its tip is slow too, but its middle is high.
        let low = ground.is_some_and(|plane| self.above(plane, V3::ZERO, 0.0) < self.spread.sqrt());
        self.slow = if self.landed > 0.0 && low && speed < SLOW {
            self.slow + dt
        } else {
            0.0
        };
        self.landed += if self.landed > 0.0 { dt } else { 0.0 };
    }

    /// How high the round of `radius` at `rel` from its middle is, that as it
    /// is turned now.
    fn above(&self, plane: &GroundPlane, rel: V3, radius: f32) -> f32 {
        self.at.add(rel).sub(plane.at()).dot(plane.up()) - radius
    }

    /// Stops each point of it that would be in the ground after `dt`.
    fn press(&mut self, dt: f32, plane: &GroundPlane) {
        let up = plane.up();
        for k in 0..self.hull.len() {
            let (rel, radius) = self.hull[k];
            let rel = self.turn.rotate(rel);
            let above = self.above(plane, rel, radius);
            let arm = rel.sub(up.scale(radius));
            let speed = self.vel.add(self.spin.cross(arm));
            // Down to the ground it may go, and out of it by a fifth a step.
            let allowed = if above > 0.0 {
                -above / dt
            } else {
                (-0.2 * above / dt).min(1.0)
            };
            let lacks = allowed - speed.dot(up);
            if lacks <= 0.0 {
                continue;
            }
            self.landed = self.landed.max(dt);
            let push = self.push(arm, up, lacks);
            let along = speed.sub(up.scale(speed.dot(up)));
            let slides = along.len();
            if slides > 1e-6 {
                let way = along.scale(-1.0 / slides);
                let most = plane.friction() * push;
                self.shove(arm, way, most.min(slides / self.gives(arm, way)));
            }
        }
    }

    /// How much faster a point at `arm` gets by a push of one along `way`.
    fn gives(&self, arm: V3, way: V3) -> f32 {
        1.0 + arm.cross(way).len_sq() / self.spread
    }

    fn push(&mut self, arm: V3, way: V3, faster: f32) -> f32 {
        let push = faster / self.gives(arm, way);
        self.shove(arm, way, push);
        push
    }

    fn shove(&mut self, arm: V3, way: V3, push: f32) {
        self.vel = self.vel.add(way.scale(push));
        self.spin = self.spin.add(arm.cross(way).scale(push / self.spread));
    }

    fn pose(&self) -> LimbPose {
        let xyz = |v: V3, w: f32| [v.0, v.1, v.2, w];
        LimbPose {
            base_rest: xyz(self.rest, 1.0),
            base_world: xyz(self.at, 0.0),
            base_quat: self.turn.arr(),
            ..LimbPose::IDENTITY
        }
    }
}

/// The twigs of one cut.
#[derive(Clone, Debug)]
pub(super) struct Loose(Vec<Falling>);

impl Loose {
    /// Whether they hung on the limbs of `whole`. One that a cut parted from
    /// its foot since is known by its end alone.
    pub(super) fn is_of(&self, whole: &WindSolver) -> bool {
        let known = |(limb, _): (u32, V3), was: Option<[V3; 2]>| {
            let parted = |limb: u32| whole.limbs[limb as usize].parent == u32::MAX;
            match (was, span(whole, limb)) {
                (Some([foot, tip]), Some([at, end])) => {
                    same(tip, end) && (parted(limb) || same(foot, at))
                }
                (was, is) => was.is_none() && is.is_none(),
            }
        };
        self.0
            .iter()
            .all(|twig| (0..2).all(|k| known(twig.ends[k], twig.limbs[k])))
    }
}

impl WindSolver {
    /// A solver whose limbs are `twigs` of the tree `whole` moves, each its
    /// own, that fall as it advances. No wind moves them. Of its ground planes
    /// each is under the twig of the same place in the row; one without falls
    /// on.
    pub fn loose(twigs: &[LooseTwig], whole: &WindSolver) -> Self {
        let loose = twigs.iter().map(|twig| Falling::new(twig, whole));
        let loose = Loose(loose.collect());
        let stiff = TwigPose {
            core: STIFF,
            ..TwigPose::default()
        };
        Self {
            poses: loose.0.iter().map(Falling::pose).collect(),
            twig_poses: vec![stiff; twigs.len()],
            loose: Some(loose),
            ..Self::default()
        }
    }

    /// Whether every twig of a `loose` solver lies. True of any other.
    pub fn lies(&self) -> bool {
        let loose = self.loose.as_ref();
        loose.is_none_or(|loose| loose.0.iter().all(Falling::lies))
    }

    /// Lets each twig start where `whole` held its foot. False where this is
    /// not `loose`.
    pub(super) fn drop_from(&mut self, whole: &WindSolver) -> bool {
        let Some(loose) = self.loose.as_mut() else {
            return false;
        };
        for (twig, pose) in loose.0.iter_mut().zip(&mut self.poses) {
            let held = |(limb, V3(x, y, z)): (u32, V3)| whole.deform(limb, [x, y, z]);
            let [foot, tip] = twig.ends;
            let (Some((at, [i, j, k, w])), Some((far, _))) = (held(foot), held(tip)) else {
                continue;
            };
            let at = V3(at[0], at[1], at[2]);
            let turn = Quat(i, j, k, w);
            // Stiff from now on, it keeps the way from its foot to its tip.
            let way = V3(far[0], far[1], far[2]).sub(at);
            let turned = between(turn.rotate(tip.1.sub(foot.1)), way);
            twig.turn = turned.mul(turn).normalize();
            twig.at = at.add(twig.turn.rotate(twig.rest.sub(foot.1)));
            *pose = twig.pose();
        }
        self.last_time = whole.last_time;
        true
    }

    /// Lets the twigs fall on to `seconds`. False where this is not `loose`.
    pub(super) fn fall_on(&mut self, seconds: f32) -> bool {
        let Some(loose) = self.loose.as_mut() else {
            return false;
        };
        let dt = (seconds - self.last_time).clamp(0.0, 0.1);
        self.last_time = seconds;
        let steps = (dt * 120.0).ceil();
        let down = self.body_motion.quat().rotate(V3(0.0, -1.0, 0.0));
        for (k, (twig, pose)) in loose.0.iter_mut().zip(&mut self.poses).enumerate() {
            for _ in 0..steps as u32 {
                twig.step(dt / steps, down, self.ground_planes.get(k));
            }
            *pose = twig.pose();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A rod a metre long and a centimetre thick, held by its lower end.
    fn rod(foot: Vec3, way: Vec3) -> LooseTwig {
        let wood = (0..=10).map(|k| (foot + way * (0.1 * f64::from(k)), 0.005));
        LooseTwig {
            ends: [(0, foot), (0, foot + way)],
            centre: foot + way * 0.5,
            wood: wood.collect(),
        }
    }

    fn ends(solver: &WindSolver, k: u32, twig: &LooseTwig) -> [[f32; 3]; 2] {
        [twig.wood[0].0, twig.wood[10].0].map(|p| {
            let p = v3(p);
            solver.deform(k, [p.0, p.1, p.2]).unwrap().0
        })
    }

    #[test]
    fn a_twig_falls_by_itself_and_lies_down() {
        let flat = GroundPlane::new([0.0; 3], [0.0, 1.0, 0.0], 1.0, 0.6).unwrap();
        let slope = GroundPlane::new([0.0; 3], [0.3, 1.0, 0.0], 1.0, 0.6).unwrap();
        let twigs = [
            rod(
                Vec3::new(0.0, 6.0, 0.0),
                Vec3::new(0.05, 1.0, 0.0).normalized(),
            ),
            rod(Vec3::new(2.0, 3.0, 0.0), Vec3::new(0.0, 0.6, 0.8)),
            rod(Vec3::new(-2.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
        ];
        let mut solver = WindSolver::loose(&twigs, &WindSolver::default());
        let planes = [flat, flat, slope];
        solver.apply_ground_planes(&planes);
        let mut fastest = 0.0f32;
        for frame in 1..=600 {
            let before: Vec<_> = solver.poses().iter().map(|p| p.base_world[1]).collect();
            solver.advance(frame as f32 / 60.0, 0.5, 0.0, 0.5);
            for (k, was) in before.into_iter().enumerate() {
                let rose = (solver.poses()[k].base_world[1] - was) * 60.0;
                assert!(rose < 1.0, "twig {k} jumps up at {rose} m/s");
                fastest = fastest.max(-rose);
            }
        }
        assert!(solver.lies() && (4.0..=6.0).contains(&fastest), "{fastest}");
        for (k, (twig, plane)) in twigs.iter().zip(&planes).enumerate() {
            for end in ends(&solver, k as u32, twig) {
                let off = V3(end[0], end[1], end[2]).sub(plane.at()).dot(plane.up());
                assert!((-0.01..0.03).contains(&off), "twig {k} ends {off} m off");
            }
        }
        let lying = solver.poses().to_vec();
        solver.advance(20.0, 0.9, 0.0, 0.9);
        assert_eq!(solver.poses(), lying);
    }

    /// Without a ground under it a twig keeps on falling.
    #[test]
    fn a_twig_without_ground_falls_on() {
        let twig = rod(Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let mut solver = WindSolver::loose(&[twig], &WindSolver::default());
        (1..=300).for_each(|f| solver.advance(f as f32 / 60.0, 0.0, 0.0, 0.0));
        assert!(!solver.lies() && solver.poses()[0].base_world[1] < -20.0);
    }
}
