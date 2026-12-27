//! The path a frond's stalk takes through space, from two causes. It grew
//! unevenly, more on one side than the other and turning as it went
//! (`frondWander`), and it bends under the weight of the blade it carries
//! (`frondSag`). With neither it is the arch `leaflet::rachis` draws in
//! closed form, and no course is made.
//!
//! The stalk is `STEPS` straight pieces, each turned from the one before by
//! what it grew and by the weight past it over its own stiffness. The
//! weight's arm follows from the shape it bends the stalk into, so the two
//! are solved in turn, the load let on by degree. A piece on the ground is
//! carried by it and weighs on nothing.
use super::{
    leaflet::{radius, strength},
    CanopyParams,
};
use crate::{
    math::{Transcendental, Vec3},
    support::{evenly, organ, placement_key},
};

/// Pieces a stalk is solved in, and the turns the solve takes: the load is
/// whole after the first eight and settles over the rest.
const STEPS: usize = 32;
const TURNS: usize = 16;
const LOADED: f64 = 8.;
/// The growth's spurts along one stalk: it leans one way over a quarter of
/// its length, then another.
const SPURTS: usize = 4;
/// The most a stalk bends in a whole length, in radians: past this its own
/// thickness is in the way. Only the thin tip comes near it.
const TIGHTEST: f64 = 12.;

/// A stalk's points from foot to tip, with its direction and its blade's
/// upper side at each.
#[derive(Debug, Clone)]
pub(crate) struct Course {
    nodes: Vec<[Vec3; 3]>,
    length: f64,
    girth: f64,
}

/// `v` turned by the vector `by`: about it, through its length in radians.
fn turned(v: Vec3, by: Vec3) -> Vec3 {
    let angle = by.length();
    match angle > 1e-12 {
        true => v.rotate_sin_cos(by * (1. / angle), angle.sin_cos_fixed()),
        false => v,
    }
}

/// What the stalk keyed `key` turned by as it grew at share `t`, about its
/// side, its upper face and itself: one draw a spurt, eased between.
fn grew(key: u32, t: f64) -> [f64; 3] {
    let x = t * SPURTS as f64;
    let from = (x as usize).min(SPURTS - 1);
    let f = x - from as f64;
    let ease = f * f * (3. - 2. * f);
    let draw =
        |spurt: usize, about: u32| evenly(placement_key(key, spurt as u32), organ::WANDER + about);
    [0, 1, 2].map(|about| draw(from, about) * (1. - ease) + draw(from + 1, about) * ease)
}

impl Course {
    /// The course of a frond that leaves `point` on `heading`, its blade's
    /// upper side toward `lift`, `girth` its radius there. None where it
    /// neither wandered nor sags.
    pub(super) fn of(
        (point, heading, lift): (Vec3, Vec3, Vec3),
        p: &CanopyParams,
        girth: f64,
        key: u32,
    ) -> Option<Self> {
        let length = p.rachis_length;
        if (p.frond_wander <= 0. && p.frond_sag <= 0.) || length <= 0. {
            return None;
        }
        let share = 1. / STEPS as f64;
        let middle = |i: usize| (i as f64 + 0.5) * share;
        // A piece weighs as the blades it carries, by their area.
        let weight: Vec<f64> = (0..STEPS)
            .map(|i| strength(p, (1. - middle(i), 1.), 0., middle(i)).powi(2))
            .collect();
        let all: f64 = weight.iter().sum();
        let growth: Vec<_> = (0..STEPS)
            .map(|i| grew(key, middle(i)).map(|g| g * p.frond_wander))
            .collect();
        let mut bent = vec![Vec3::ZERO; STEPS];
        let mut points = vec![point; STEPS + 1];
        let mut frames = vec![(heading, lift); STEPS];
        for turn in 1..=TURNS {
            let (mut run, mut face) = (heading, lift);
            let mut lies = [false; STEPS];
            for i in 0..STEPS {
                let [side, up, roll] = growth[i];
                let by = run.cross(face) * (side + 2. * p.rachis_arch) + face * up + run * roll;
                let by = (by + bent[i]) * share;
                run = turned(run, by).normalized();
                face = turned(face, by);
                let low = radius(girth, (i + 1) as f64 * share);
                if points[i].y + run.y * length * share < low {
                    let onto = resting(run, (low - points[i].y) / (length * share));
                    face = turned(face, arc(run, onto));
                    run = onto;
                    lies[i] = true;
                }
                face = (face - run * run.dot(face)).normalized();
                points[i + 1] = points[i] + run * (length * share);
                frames[i] = (run, face);
            }
            // The weight past each piece and its arm, from the tip down.
            let load = p.frond_sag * (turn as f64 / LOADED).min(1.) / (all * length);
            let (mut past, mut arm) = (0., Vec3::ZERO);
            for i in (0..STEPS).rev() {
                if !lies[i] {
                    past += weight[i];
                    arm += (points[i] + points[i + 1]) * (0.5 * weight[i]);
                }
                let pull = (arm - points[i] * past).cross(-Vec3::Y) * load;
                let stiff = (radius(girth, middle(i)) / girth.max(crate::pipeline::FINEST)).powi(4);
                let by = pull * (1. / stiff);
                let most = (TIGHTEST / by.length().max(TIGHTEST)).min(1.);
                bent[i] = (bent[i] + by * most) * 0.5;
            }
        }
        let nodes = (0..=STEPS).map(|i| {
            let (a, b) = (frames[i.max(1) - 1], frames[i.min(STEPS - 1)]);
            [points[i], (a.0 + b.0).normalized(), a.1 + b.1]
        });
        Some(Self {
            nodes: nodes.collect(),
            length,
            girth,
        })
    }

    /// Share `t`: the point, the stalk's direction and its blade's upper side.
    pub(super) fn at(&self, t: f64) -> [Vec3; 3] {
        let x = t.clamp(0., 1.) * STEPS as f64;
        let i = (x as usize).min(STEPS - 1);
        let f = x - i as f64;
        let ([p, u, a], [q, v, b]) = (self.nodes[i], self.nodes[i + 1]);
        let step = self.length / STEPS as f64;
        let (g, ease) = (1. - f, f * f * (3. - 2. * f));
        let mut at = p * (1. - ease) + q * ease + (u * (f * g * g) - v * (f * f * g)) * step;
        // Between two pieces that lie the ease would dip into the ground.
        at.y = at.y.max(radius(self.girth, t));
        let run = (u * g + v * f).normalized();
        let face = a * g + b * f;
        [at, run, (face - run * run.dot(face)).normalized()]
    }
}

/// `run` laid along the ground, rising by `rise` of its length: the way it
/// met it, or its own way where it came straight down.
fn resting(run: Vec3, rise: f64) -> Vec3 {
    let level = Vec3::new(run.x, 0., run.z);
    let level = match level.length_squared() > 1e-12 {
        true => level.normalized(),
        false => Vec3::X,
    };
    let rise = rise.clamp(-1., 1.);
    level * (1. - rise * rise).sqrt() + Vec3::Y * rise
}

/// The turn that carries `from` onto `to`, both of unit length.
fn arc(from: Vec3, to: Vec3) -> Vec3 {
    let axis = from.cross(to);
    let sin = axis.length();
    match sin > 1e-12 {
        true => axis * (sin.atan2_fixed(from.dot(to)) / sin),
        false => Vec3::ZERO,
    }
}
