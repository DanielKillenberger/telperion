//! The path a frond's stalk takes through space, from three causes. It grew
//! unevenly, more on one side than the other and turning as it went
//! (`frondWander`), its cells grew askew and twist it about its own length
//! (`frondTwist`), and it bends under the weight of the blade it carries
//! (`frondSag`). With none it is the arch `leaflet::rachis` draws in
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
//! As the causes go to nothing the course goes to the arch: the pieces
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
    /// How far along its rachis the stalk reaches: all of it, or a young
    /// split blade's last station.
    end: f64,
    grounded: Option<Grounded>,
    furl: Option<Furl>,
}

/// A stalk whose arch meets the ground. `leaflet::rachis` lays the arch down
/// where it touches and the solve a piece at a time, so the pieces are the
/// arch's own, each turned as the solve turned it.
#[derive(Debug, Clone)]
struct Grounded {
    /// The solve without the causes, whose frames the turns are from.
    still: Way,
    /// The arch as it lies, and the same pieces turned.
    arch: Way,
    path: Way,
}

/// A point, a direction there and the blade's upper side.
type Frame = (Vec3, Vec3, Vec3);

/// The path at each end of its pieces: the point, how far it runs in a
/// piece's share there, and its blade's upper side.
#[derive(Debug, Clone)]
struct Way(Vec<[Vec3; 3]>);

/// A stalk laid out piece by piece: where each ends, its direction, its
/// blade's upper side, whether the ground carries it and its length.
struct Laid {
    points: Vec<Vec3>,
    pieces: Vec<(Vec3, Vec3, bool, f64)>,
}

/// The stalk as it is solved: its rows over the part it reaches, the radius
/// it starts at, the share of the rachis it covers and how it is rolled.
#[derive(Clone, Copy)]
struct Stem {
    p: CanopyParams,
    girth: f64,
    end: f64,
    furl: Option<Furl>,
}

impl Stem {
    /// Its radius at share `x` of itself.
    fn radius(&self, x: f64) -> f64 {
        radius(self.girth, x * self.end)
    }

    /// The size of piece `i` over what it will have.
    fn size(&self, i: usize) -> f64 {
        self.furl.map_or(1., |f| f.size(middle(i)))
    }
}

/// `v` turned by the vector `by`: about it, through its length in radians.
fn turned(v: Vec3, by: Vec3) -> Vec3 {
    let angle = by.length();
    match angle > 1e-12 {
        true => v.rotate_sin_cos(by * (1. / angle), angle.sin_cos_fixed()),
        false => v,
    }
}

/// How the stalk keyed `key` grew at share `t` in what `row` draws, from -1
/// to 1: one draw a spurt, eased between.
fn grew(key: u32, row: u32, t: f64) -> f64 {
    let x = t * SPURTS as f64;
    let from = (x as usize).min(SPURTS - 1);
    let f = x - from as f64;
    let ease = f * f * (3. - 2. * f);
    let draw = |spurt: usize| evenly(placement_key(key, spurt as u32), row);
    draw(from) * (1. - ease) + draw(from + 1) * ease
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
    stem: &Stem,
    mut more: impl FnMut(usize, [Vec3; 3]) -> [f64; 3],
) -> Laid {
    let (mut points, mut pieces) = (vec![at], Vec::with_capacity(STEPS));
    for i in 0..STEPS {
        let (whole, arched) = chord(&stem.p, i);
        let length = whole * stem.size(i);
        let own = [run.cross(face), face, run];
        let [side, up, roll] = more(i, own);
        let by = own[0] * (side + arched) + own[1] * up + own[2] * roll;
        run = turned(run, by).normalized();
        face = turned(face, by);
        let low = stem.radius((i + 1) as f64 * SHARE);
        let lies = at.y + run.y * length < low;
        if lies {
            let bends = if stem.p.rachis_arch < 0. { -1. } else { 1. };
            let onto = resting(run, face * bends, (low - at.y) / length);
            face = turned(face, arc(run, onto));
            run = onto;
        }
        face = (face - run * run.dot(face)).normalized();
        at += run * length;
        points.push(at);
        pieces.push((run, face, lies, length));
    }
    Laid { points, pieces }
}

impl Laid {
    /// Each piece of the arch `on` as it lies, turned as this solve is turned
    /// from the one without its causes, and as long as it has grown.
    fn turning(&self, still: &Self, on: &[Vec3], stem: &Stem) -> Way {
        let (mut points, mut runs) = (vec![on[0]], Vec::with_capacity(STEPS));
        for i in 0..STEPS {
            // The least turn: what rolls the stalk about itself moves no piece.
            let by = arc(still.pieces[i].0, self.pieces[i].0);
            let mut run = turned(on[i + 1] - on[i], by) * stem.size(i);
            let low = stem.radius((i + 1) as f64 * SHARE) - points[i].y;
            let length = run.length();
            if run.y < low && length > 0. {
                run = resting(run * (1. / length), self.pieces[i].1, low / length) * length;
            }
            points.push(points[i] + run);
            runs.push(run);
        }
        self.through(&points, &runs)
    }

    fn way(&self) -> Way {
        let runs: Vec<Vec3> = self.pieces.iter().map(|p| p.0 * p.3).collect();
        self.through(&self.points, &runs)
    }

    /// The way through `points`, `runs` between them.
    fn through(&self, points: &[Vec3], runs: &[Vec3]) -> Way {
        let run = |i: usize| match i {
            0 => runs[0] * 1.5 - runs[1] * 0.5,
            STEPS => runs[STEPS - 1] * 1.5 - runs[STEPS - 2] * 0.5,
            _ => (runs[i - 1] + runs[i]) * 0.5,
        };
        let face = |i: usize| self.pieces[i.max(1) - 1].1 + self.pieces[i.min(STEPS - 1)].1;
        let nodes = (0..=STEPS).map(|i| [points[i], run(i), face(i)]);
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
    /// `age` the share of its life since it emerged and `end` how far along
    /// its rachis it reaches. None where it is unrolled and neither wandered,
    /// twisted nor sags.
    pub(super) fn of(
        foot: Frame,
        p: &CanopyParams,
        girth: f64,
        (key, age, end): (u32, f64, f64),
    ) -> Option<Self> {
        let rows = *p;
        let furl = Furl::of(p, age);
        // The arch over a part of its length bends by that part as much.
        let p = &CanopyParams {
            rachis_length: p.rachis_length * end,
            rachis_arch: p.rachis_arch * end,
            ..rows
        };
        let stem = Stem {
            p: *p,
            girth,
            end,
            furl,
        };
        let straight = p.frond_wander.max(p.frond_twist).max(p.frond_sag) <= 0. && furl.is_none();
        if straight || p.rachis_length <= 0. {
            return None;
        }
        // A piece weighs as the blades it carries, by their area; the bare
        // foot carries none.
        let weight: Vec<f64> = (0..STEPS)
            .map(|i| (middle(i) - p.petiole_share) / (1. - p.petiole_share))
            .map(|u| match u > 0. {
                true => strength(p, (1. - u * end, 1.), 0., u * end).powi(2),
                false => 0.,
            })
            .collect();
        let load = p.frond_sag / (weight.iter().sum::<f64>() * p.rachis_length.powi(2));
        let coil = furl.map_or([0.; STEPS], Furl::coil);
        // How far each piece gives, and what it turned by as it grew.
        let give: Vec<f64> = (0..STEPS)
            .map(|i| {
                let thick = stem.radius(middle(i)) / girth.max(crate::pipeline::FINEST);
                load * chord(p, i).0 * stem.size(i) / thick.powi(4)
            })
            .collect();
        let growth: Vec<_> = (0..STEPS)
            .map(|i| {
                let turn = |row, most: f64| grew(key, row, middle(i)) * most * SHARE;
                let [side, up, roll] = [0, 1, 2].map(|k| turn(organ::WANDER + k, p.frond_wander));
                let twist = turn(organ::TWIST, p.frond_twist);
                [side + coil[i], up, roll + twist]
            })
            .collect();
        // Each piece's bend, the weight past it times its arm, both in the
        // frame the piece before it left, and the share the ground carries.
        let mut bent = [[0.; 3]; STEPS];
        let mut arms = [[0.; 3]; STEPS];
        let mut carried = [0.; STEPS];
        let mut laid = None;
        for _ in 0..=TURNS {
            let now = lay(foot, &stem, |i, own| {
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
                let own = weight[i] * stem.size(i).powi(2) * (1. - carried[i]);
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
        let laid = laid?;
        let grounded = meets.map(|_| {
            let open = Stem { furl: None, ..stem };
            let still = lay(foot, &open, |_, _| [0.; 3]);
            let share = |i: usize| i as f64 * SHARE * end;
            let on = |i| rachis(foot.0, foot.1, foot.2, &rows, girth, share(i)).0;
            let on: Vec<Vec3> = (0..=STEPS).map(on).collect();
            Grounded {
                arch: still.turning(&still, &on, &open),
                path: laid.turning(&still, &on, &stem),
                still: still.way(),
            }
        });
        Some(Self {
            way: laid.way(),
            girth,
            foot,
            rows,
            end,
            grounded,
            furl,
        })
    }

    /// How far share `t` is still rolled, and the size of a leaflet there
    /// over what it will have; none on an open frond.
    pub(super) fn furled(&self, t: f64) -> Option<(f64, f64)> {
        let x = t / self.end;
        self.furl.map(|f| (f.rolled(x), f.size(x)))
    }

    /// Share `t`: the point, the stalk's direction, and the frond's own lift
    /// (`rosette::frame`), both turned from where the arch alone has them as
    /// the stalk is turned from the arch.
    pub(super) fn at(&self, t: f64) -> [Vec3; 3] {
        let x = t / self.end;
        let [mut at, run, face] = self.way.at(x);
        let (point, heading, lift) = self.foot;
        let (on, along) = rachis(point, heading, lift, &self.rows, self.girth, t);
        let still = match &self.grounded {
            Some(ground) => {
                let [_, was, face] = ground.still.at(x);
                axes(was, face)
            }
            None => axes(along, lift),
        };
        let now = axes(run, face);
        let (mut way, mut up) = (moved(still, now, along), moved(still, now, lift));
        if let Some(ground) = &self.grounded {
            let size = self.furl.map_or(1., |f| f.size(x));
            let ([lies, runs, _], [arch, ran, _]) = (ground.path.at(x), ground.arch.at(x));
            // The arch itself but for what its pieces leave out.
            at = lies + (on - arch) * size;
            // A piece the ground lays down turns its blade with it.
            let drawn = turned(runs, arc(ran, along));
            up = turned(up, arc(way, drawn));
            way = drawn;
        }
        // Between two pieces that lie the ease would dip into the ground.
        at.y = at.y.max(radius(self.girth, t));
        [at, way, up]
    }
}

/// `v` turned as the axes `from` are turned to the axes `to`.
fn moved(from: [Vec3; 3], to: [Vec3; 3], v: Vec3) -> Vec3 {
    (0..3).fold(Vec3::ZERO, |sum, k| sum + to[k] * from[k].dot(v))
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
