//! The path a frond's stalk takes through space, from two causes. It grew
//! unevenly, more on one side than the other and turning as it went
//! (`frondWander`), and it bends under the weight of the blade it carries
//! (`frondSag`). With neither it is the arch `leaflet::rachis` draws in
//! closed form, and no course is made.
//!
//! The stalk is `STEPS` straight pieces, each turned from the one before by
//! its arch, by what it grew and by the weight past it over its own
//! stiffness. The weight's arm follows from the shape it bends the stalk
//! into, so the two are solved in turn, from the foot out: each piece takes
//! the bend that holds the weight past it as the pieces below now stand. A
//! piece on the ground is carried by it and weighs on nothing.
//!
//! A young frond's stalk is rolled up besides, and opens from its foot
//! (`furl`).
//!
//! As the two causes go to nothing the course goes to the arch: the pieces
//! are the arch's own chords and `Way::at` draws it through them exactly.
use super::{
    leaflet::{contact, rachis, radius, strength},
    CanopyParams,
};
use crate::{
    math::{Transcendental, Vec3},
    support::{evenly, organ, placement_key},
};
use furl::Furl;

mod furl;

/// Pieces a stalk is solved in, and the turns the solve takes: at the
/// heaviest blade the rows allow, the tip has settled to a thousandth of the
/// stalk's length by then.
const STEPS: usize = 32;
const TURNS: usize = 16;
const SHARE: f64 = 1. / STEPS as f64;
/// The growth's spurts along one stalk: it leans one way over a quarter of
/// its length, then another.
const SPURTS: usize = 4;
/// A stalk's path from foot to tip.
#[derive(Debug, Clone)]
pub(crate) struct Course {
    way: Way,
    girth: f64,
    /// The foot and the rows, whose arch alone the course is measured from.
    foot: Frame,
    rows: CanopyParams,
    /// The same solve without the two causes, where the arch meets the
    /// ground: `leaflet::rachis` lays the arch down where it touches and the
    /// solve a piece at a time, so the course is moved by what is between.
    solved: Option<Way>,
    furl: Option<Furl>,
}

/// A point, a direction there and the blade's upper side.
type Frame = (Vec3, Vec3, Vec3);

/// The path at each end of its pieces: the point, how far it runs in a
/// piece's share there, and its blade's upper side.
#[derive(Debug, Clone)]
struct Way(Vec<[Vec3; 3]>);

/// A stalk laid out piece by piece: where each ends, its direction, its
/// blade's upper side and whether the ground carries it.
struct Laid {
    points: Vec<Vec3>,
    pieces: Vec<(Vec3, Vec3, bool)>,
    lengths: Vec<f64>,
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

/// The length of the arch's piece `i`, and how far it is turned from the
/// piece before it: the parabola's own chord, which runs as the parabola
/// does at the piece's middle.
fn chord(p: &CanopyParams, i: usize) -> (f64, f64) {
    let rise = |i: usize| 2. * p.rachis_arch * middle(i);
    let before = if i == 0 { 0. } else { rise(i - 1) };
    let own = rise(i);
    (
        p.rachis_length * SHARE * (1. + own * own).sqrt(),
        (own - before).atan2_fixed(1. + own * before),
    )
}

/// The middle of piece `i`, as a share of the stalk.
fn middle(i: usize) -> f64 {
    (i as f64 + 0.5) * SHARE
}

/// The stalk from `foot`, each piece turned by its arch and by what `more`
/// adds about its side, its upper side and itself, given the frame the
/// piece before it left.
fn lay(
    (mut at, mut run, mut face): Frame,
    p: &CanopyParams,
    girth: f64,
    furl: Option<Furl>,
    mut more: impl FnMut(usize, [Vec3; 3]) -> [f64; 3],
) -> Laid {
    let (mut points, mut pieces) = (vec![at], Vec::with_capacity(STEPS));
    let mut lengths = Vec::with_capacity(STEPS);
    for i in 0..STEPS {
        let (whole, arched) = chord(p, i);
        let length = whole * furl.map_or(1., |f| f.size(middle(i)));
        let own = [run.cross(face), face, run];
        let [side, up, roll] = more(i, own);
        let by = own[0] * (side + arched) + own[1] * up + own[2] * roll;
        run = turned(run, by).normalized();
        face = turned(face, by);
        let low = radius(girth, (i + 1) as f64 * SHARE);
        let lies = at.y + run.y * length < low;
        if lies {
            let bends = if p.rachis_arch < 0. { -1. } else { 1. };
            let onto = resting(run, face * bends, (low - at.y) / length);
            face = turned(face, arc(run, onto));
            run = onto;
        }
        face = (face - run * run.dot(face)).normalized();
        at += run * length;
        points.push(at);
        pieces.push((run, face, lies));
        lengths.push(length);
    }
    Laid {
        points,
        pieces,
        lengths,
    }
}

impl Laid {
    fn way(&self) -> Way {
        let runs: Vec<Vec3> = (0..STEPS)
            .map(|i| self.pieces[i].0 * self.lengths[i])
            .collect();
        let run = |i: usize| match i {
            0 => runs[0] * 1.5 - runs[1] * 0.5,
            STEPS => runs[STEPS - 1] * 1.5 - runs[STEPS - 2] * 0.5,
            _ => (runs[i - 1] + runs[i]) * 0.5,
        };
        let face = |i: usize| self.pieces[i.max(1) - 1].1 + self.pieces[i.min(STEPS - 1)].1;
        let nodes = (0..=STEPS).map(|i| [self.points[i], run(i), face(i)]);
        Way(nodes.collect())
    }
}

impl Way {
    /// Share `t`: the point, the direction and the blade's upper side.
    fn at(&self, t: f64) -> [Vec3; 3] {
        let x = t.clamp(0., 1.) * STEPS as f64;
        let i = (x as usize).min(STEPS - 1);
        let f = x - i as f64;
        let ([p, u, a], [q, v, b]) = (self.0[i], self.0[i + 1]);
        let (g, ease) = (1. - f, f * f * (3. - 2. * f));
        let at = p * (1. - ease) + q * ease + u * (f * g * g) - v * (f * f * g);
        [at, (u * g + v * f).normalized(), a * g + b * f]
    }
}

impl Course {
    /// The course of a frond that leaves `foot`, `girth` its radius there.
    /// `age` how far it is through its life. None where it is unrolled and
    /// neither wandered nor sags.
    pub(super) fn of(
        foot: Frame,
        p: &CanopyParams,
        girth: f64,
        (key, age): (u32, f64),
    ) -> Option<Self> {
        let furl = Furl::of(p, age);
        let straight = p.frond_wander <= 0. && p.frond_sag <= 0. && furl.is_none();
        if straight || p.rachis_length <= 0. {
            return None;
        }
        // A piece weighs as the blades it carries, by their area.
        let weight: Vec<f64> = (0..STEPS)
            .map(|i| strength(p, (1. - middle(i), 1.), 0., middle(i)).powi(2))
            .collect();
        let load = p.frond_sag / (weight.iter().sum::<f64>() * p.rachis_length.powi(2));
        let open = |i| furl.map_or(1., |f| f.size(middle(i)));
        let coil = furl.map_or([0.; STEPS], Furl::coil);
        // How far each piece gives, and what it turned by as it grew.
        let give: Vec<f64> = (0..STEPS)
            .map(|i| {
                let thick = radius(girth, middle(i)) / girth.max(crate::pipeline::FINEST);
                load * chord(p, i).0 * open(i) / thick.powi(4)
            })
            .collect();
        let growth: Vec<_> = (0..STEPS)
            .map(|i| {
                let [side, up, roll] = grew(key, middle(i)).map(|g| g * p.frond_wander * SHARE);
                [side + coil[i], up, roll]
            })
            .collect();
        // Each piece's bend, the weight past it times its arm, both in the
        // frame the piece before it left, and the share the ground carries.
        let mut bent = [[0.; 3]; STEPS];
        let mut arms = [[0.; 3]; STEPS];
        let mut carried = [0.; STEPS];
        let mut laid = None;
        for _ in 0..=TURNS {
            let now = lay(foot, p, girth, furl, |i, own| {
                let arm = own[0] * arms[i][0] + own[1] * arms[i][1] + own[2] * arms[i][2];
                let pull = arm.cross(-Vec3::Y) * give[i];
                // The further it bends the less the weight pulls.
                let eases = 1. + arm.length() * give[i];
                [0, 1, 2].map(|k| {
                    bent[i][k] += (pull.dot(own[k]) - bent[i][k]) / eases;
                    bent[i][k] + growth[i][k]
                })
            });
            let (mut past, mut arm) = (0., Vec3::ZERO);
            for i in (0..STEPS).rev() {
                carried[i] += 0.5 * (f64::from(u8::from(now.pieces[i].2)) - carried[i]);
                let own = weight[i] * open(i).powi(2) * (1. - carried[i]);
                past += own;
                arm += (now.points[i] + now.points[i + 1]) * (0.5 * own);
                let (run, face) = match i {
                    0 => (foot.1, foot.2),
                    _ => (now.pieces[i - 1].0, now.pieces[i - 1].1),
                };
                let off = arm - now.points[i] * past;
                arms[i] = [run.cross(face), face, run].map(|own| off.dot(own));
            }
            laid = Some(now);
        }
        let (length, bend) = (p.rachis_length, p.rachis_arch * p.rachis_length);
        let meets = contact(foot.0.y, foot.1.y * length, foot.2.y * bend, girth);
        Some(Self {
            way: laid?.way(),
            girth,
            foot,
            rows: *p,
            solved: meets.map(|_| lay(foot, p, girth, None, |_, _| [0.; 3]).way()),
            furl,
        })
    }

    /// How far share `t` is still rolled, and the size of a leaflet there
    /// over what it will have; none on an open frond.
    pub(super) fn furled(&self, t: f64) -> Option<(f64, f64)> {
        self.furl.map(|f| (f.rolled(t), f.size(t)))
    }

    /// Share `t`: the point, the stalk's direction, and the frond's own lift
    /// (`rosette::frame`), both turned from where the arch alone has them as
    /// the stalk is turned from the arch.
    pub(super) fn at(&self, t: f64) -> [Vec3; 3] {
        let [mut at, run, face] = self.way.at(t);
        let (point, heading, lift) = self.foot;
        let (on, along) = rachis(point, heading, lift, &self.rows, self.girth, t);
        let still = match &self.solved {
            Some(solved) => {
                let [from, was, face] = solved.at(t);
                at += on - from;
                axes(was, face)
            }
            None => axes(along, lift),
        };
        // Between two pieces that lie the ease would dip into the ground.
        at.y = at.y.max(radius(self.girth, t));
        let now = axes(run, face);
        let turned = |v: Vec3| (0..3).fold(Vec3::ZERO, |sum, k| sum + now[k] * still[k].dot(v));
        [at, turned(along), turned(lift)]
    }
}

/// The three axes square to each other of a stalk on `run`, its blade's
/// upper side toward `face`.
fn axes(run: Vec3, face: Vec3) -> [Vec3; 3] {
    let face = (face - run * run.dot(face)).normalized();
    [run, face, run.cross(face)]
}

/// `run` laid along the ground, rising by `rise` of its length: the way it
/// met it, or toward `bends` where it came straight down.
fn resting(run: Vec3, bends: Vec3, rise: f64) -> Vec3 {
    let level = |v: Vec3| Vec3::new(v.x, 0., v.z);
    let toward = match level(run) {
        n if n.length_squared() > 1e-12 => n,
        _ => level(bends),
    };
    let rise = rise.clamp(-1., 1.);
    toward.normalized() * (1. - rise * rise).sqrt() + Vec3::Y * rise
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

#[cfg(test)]
mod tests;
