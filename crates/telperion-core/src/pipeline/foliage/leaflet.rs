//! A compound leaf's leaflets before any draw: where each leaves the rachis,
//! the way it points, the rachis's own direction there and the share of its
//! size it is drawn at, with the frame a leaf is turned in about its axis.
//! Placement draws each leaflet from these, and the leaf plan bounds them, so
//! the planned and the placed frond stand in the same place.
//!
//! One law draws the pinnate leaf, the costapalmate and the palmate
//! (palmate-compound-and-fan-fronds): `leafletFanSpread` gathers the
//! stations toward the rachis's last, the hastula (`gathered`), and turns
//! each leaflet from its pitch toward its place in a fan of `leafletFanArc`
//! (`place`). At no spread both are the pinnate leaf's own numbers.
use super::{course::Course, crown::Split, rosette::frame, CanopyParams};
use crate::{
    math::{Transcendental, Vec3},
    pipeline::FINEST,
    rng::Rng,
};
use std::{
    cmp::Ordering,
    f64::consts::{PI, TAU},
};

/// The stalk a frond's leaflets stand on: its radius where it leaves the
/// stem, and its own path where it takes one.
#[derive(Debug, Clone)]
pub(crate) struct Stalk {
    pub(crate) girth: f64,
    pub(crate) course: Option<Course>,
}

impl From<f64> for Stalk {
    fn from(girth: f64) -> Self {
        Self {
            girth,
            course: None,
        }
    }
}

/// One leaflet on its rachis, before its draws turn and scale it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Leaflet {
    pub(crate) at: Vec3,
    pub(crate) axis: Vec3,
    /// The rachis's direction where the leaflet leaves it.
    pub(super) run: Vec3,
    /// What its face is turned toward (`leaf_frame`).
    pub(crate) sky: Vec3,
    /// The frond's surface where the leaflet leaves it, which a fan opens
    /// about and its faces turn toward.
    pub(crate) surface: Vec3,
    /// The share of its size a basal leaflet borne as a spine is drawn at.
    pub(crate) share: Option<f64>,
}

/// The point `t` of the way along the rachis that leaves `point` on
/// `heading`, bent out of that line by its arch toward `lift`, and the
/// rachis's direction there.
///
/// A rachis whose bark, `girth` where it leaves the stem and tapering by
/// its station (`radius`), would pass below the ground meets it (fn-301
/// R2). From its first contact it lies along the ground, its centreline
/// at its radius, in the horizontal direction it met the ground on,
/// keeping its length: past contact `t` maps to the parabola's own arc
/// length (`along`). One that meets it straight down lies along its
/// frame's `lift`, the way its arch bends it (+`lift` with no arch; host,
/// 2026-10-21). A base at or under its radius rests from the base. A
/// rachis that never reaches the ground is the parabola, by today's
/// operations.
pub(crate) fn rachis(
    point: Vec3,
    heading: Vec3,
    lift: Vec3,
    p: &CanopyParams,
    girth: f64,
    t: f64,
) -> (Vec3, Vec3) {
    let (length, arch) = (p.rachis_length, p.rachis_arch);
    let at = |t: f64| point + heading * (length * t) + lift * (arch * length * t * t);
    let run = |t: f64| heading + lift * (2. * arch * t);
    let rests = contact(point.y, heading.y * length, lift.y * arch * length, girth);
    let Some(c) = rests.filter(|c| t >= *c) else {
        return (at(t), run(t).normalized());
    };
    let level = |v: Vec3| Vec3::new(v.x, 0., v.z);
    let met = level(run(c));
    let bends = if arch < 0. { -1. } else { 1. };
    let toward = match met.length_squared() > 1e-12 {
        true => met,
        false => level(lift) * bends,
    }
    .normalized();
    let lies = at(c) + toward * along(length, arch, girth, (c, t));
    (Vec3::new(lies.x, radius(girth, t), lies.z), toward)
}

/// How far a resting rachis runs along the ground from share `c` to `t`:
/// the parabola's arc length between them less what its centreline falls
/// as its radius tapers, by `girth` a share until the finest wood and not
/// past it, so the resting axis is as long as the parabola it replaces.
fn along(length: f64, arch: f64, girth: f64, (c, t): (f64, f64)) -> f64 {
    let thin = thin(girth);
    let tapered = match c < thin {
        true => ground(length, arch, girth, t.min(thin)) - ground(length, arch, girth, c),
        false => 0.,
    };
    tapered + ground(length, arch, 0., t.max(thin)) - ground(length, arch, 0., c.max(thin))
}

/// The run along the ground to share `t` of a rachis whose centreline
/// falls by `fall` a share, in closed form: each step keeps its path
/// length, so it advances `√max(0, length² − fall² + (2·arch·length·t)²)`
/// a share (its heading and lift square and of unit length). Where the
/// taper falls faster than the parabola runs, the step goes straight down
/// onto its own bark and advances nothing (host, 2026-10-21).
fn ground(length: f64, arch: f64, fall: f64, t: f64) -> f64 {
    let square = length * length - fall * fall;
    let b = (2. * arch * length).abs();
    let speed = square + b * b * t * t;
    if speed < 0. {
        return 0.;
    }
    let speed = speed.sqrt();
    if b == 0. {
        return speed * t;
    }
    let tail = match square.total_cmp(&0.) {
        Ordering::Greater => asinh(b * t / square.sqrt()),
        Ordering::Less => acosh(b * t / (-square).sqrt()),
        Ordering::Equal => 0.,
    };
    t / 2. * speed + square / (2. * b) * tail
}

fn asinh(x: f64) -> f64 {
    (x + x * x / (1. + (1. + x * x).sqrt())).ln_1p_fixed()
}

/// `acosh` at or past one, where the rachis lies.
fn acosh(x: f64) -> f64 {
    let over = x - 1.;
    (over + (over * (x + 1.)).max(0.).sqrt()).ln_1p_fixed()
}

/// The share where a rachis's taper meets the finest wood: over the taper
/// its radius falls by `girth` a share, past it it stands at `FINEST`.
fn thin(girth: f64) -> f64 {
    if girth > FINEST {
        1. - FINEST / girth
    } else {
        0.
    }
}

/// The rachis's radius at share `t`: its `girth` tapering to its tip, and
/// never below the finest wood.
pub(super) fn radius(girth: f64, t: f64) -> f64 {
    (girth * (1. - t)).max(FINEST)
}

/// The least share at which a centreline standing `base` high, rising by
/// `rise` a share and bending by `bend` a share squared, comes down to its
/// radius (`radius`); none where it never does.
pub(super) fn contact(base: f64, rise: f64, bend: f64, girth: f64) -> Option<f64> {
    if base <= radius(girth, 0.) {
        return Some(0.);
    }
    let thin = thin(girth);
    root(bend, rise + girth, base - girth, 0., thin)
        .or_else(|| root(bend, rise, base - FINEST, thin, 1.))
}

/// The least root of `a t² + b t + c` within `[lo, hi]`.
fn root(a: f64, b: f64, c: f64, lo: f64, hi: f64) -> Option<f64> {
    let within = |t: f64| (lo..=hi).contains(&t).then_some(t);
    if a == 0. {
        return (b != 0.).then(|| -c / b).and_then(within);
    }
    let discriminant = b * b - 4. * a * c;
    if discriminant < 0. {
        return None;
    }
    let q = -0.5 * (b + discriminant.sqrt().copysign(b));
    let (x, y) = (q / a, if q != 0. { c / q } else { q / a });
    within(x.min(y)).or_else(|| within(x.max(y)))
}

/// Where leaflet `leaf` of `count` leaves its rachis, as a share of the
/// rachis, and its length as a share of a mature leaflet's: evenly to the
/// rachis's end on a mature frond, and where its strip begins on a young
/// one (`Split::segment`), all past the stalk's bare foot (`petioleShare`)
/// and each gathered toward the last of them by the fan's spread
/// (`gathered`). The leaflets and the frond's axis both stand on these
/// stations.
pub(super) fn station(
    leaf: usize,
    count: usize,
    p: &CanopyParams,
    split: Option<Split>,
) -> (f64, f64) {
    let (t, length) = strung(leaf, count, p, split);
    let (end, _) = strung(count - 1, count, p, split);
    let t = gathered(t, end, p.petiole_share);
    (gathered(t, end, p.leaflet_fan_spread), length)
}

/// Leaflet `leaf`'s station and length strung along the rachis, before
/// any gathering: the pinnate leaf's.
fn strung(leaf: usize, count: usize, p: &CanopyParams, split: Option<Split>) -> (f64, f64) {
    let Some(s) = split else {
        return (laid((leaf + 1) as f64 / count as f64, p), 1.0);
    };
    let segment = |leaf| s.segment(leaf, count, p.rachis_length, p.size * s.unit);
    let ((t, length), (end, _)) = (segment(leaf), segment(count - 1));
    match end > 0. {
        true => (end * laid(t / end, p), length),
        false => (t, length),
    }
}

/// What an axis's own growth has lost by its end (`rachisDecline`).
fn tires(p: &CanopyParams) -> f64 {
    p.rachis_decline * p.leaflet_decline
}

/// Where the blade that is share `u` of the way along by number stands on
/// its axis. The stalk between two blades is laid with what strength the axis
/// has left there, `1 - tires * u^2` as the blades are, and the whole keeps
/// its length: the integral of that over its end.
pub(super) fn laid(u: f64, p: &CanopyParams) -> f64 {
    let c = tires(p) / 3.;
    match c > 0. {
        true => u * (1. - c * u * u) / (1. - c),
        false => u,
    }
}

/// How much further apart blades stand at an axis's base than evenly.
pub(super) fn spaced(p: &CanopyParams) -> f64 {
    1. / (1. - tires(p) / 3.)
}

/// The room between the blades at number `u`, as a share of that at the base.
pub(super) fn room(u: f64, p: &CanopyParams) -> f64 {
    1. - tires(p) * u * u
}

/// The share by number of the blade that would stand at `t`: `laid` undone,
/// halved in on, as it rises all the way.
pub(super) fn number(t: f64, p: &CanopyParams) -> f64 {
    if tires(p) <= 0. {
        return t;
    }
    let halve = |(low, high): (f64, f64), _| match 0.5 * (low + high) {
        u if laid(u, p) < t => (u, high),
        u => (low, u),
    };
    (0..40).fold((0., 1.), halve).1
}

/// The share `t` moved toward the rachis's last station `end`, the
/// hastula, by `spread`: itself at none, `end` at one, both to the bit.
fn gathered(t: f64, end: f64, spread: f64) -> f64 {
    t * (1. - spread) + end * spread
}

/// The shares of its rachis a frond's axis is drawn through, base to
/// hastula: where it leaves the stem, then every station its `count`
/// leaflets stand at, each once. A petiole, bare below its first
/// gathered leaflet, keeps the stations the pinnate leaf had there, so it
/// follows the rachis's arch and its rest on the ground as the rachis did.
pub(super) fn shares(count: usize, p: &CanopyParams, split: Option<Split>) -> Vec<f64> {
    let first = station(0, count, p, split).0;
    let bare = (0..count)
        .map(|k| strung(k, count, p, split).0)
        .take_while(|t| *t < first);
    let borne = (0..count).map(|k| station(k, count, p, split).0);
    let mut shares = vec![0.];
    for t in bare.chain(borne) {
        if shares.last().is_some_and(|last| t > *last) {
            shares.push(t);
        }
    }
    shares
}

/// The radians leaflet `leaf` of `count` stands off its rachis in the fan:
/// the arc is shared evenly among the leaflets and each stands at the
/// middle of its own share, so a whole turn is filled once and no two
/// leaflets share a line. The basal pair is outermost, each next pair a
/// step in, and the last leaflet of an odd count on the rachis's own line.
fn place(leaf: usize, count: usize, p: &CanopyParams) -> f64 {
    let rank = ((leaf / 2) as f64 + 0.5) / count as f64;
    p.leaflet_fan_arc.to_radians() * (0.5 - rank)
}

/// The share of its size leaflet `leaf` of `count` keeps under the leaf's
/// taper and decline (`strength`). None where the leaf states neither, so
/// such a leaf is scaled by nothing.
fn graded(leaf: usize, count: usize, p: &CanopyParams) -> Option<f64> {
    ((p.leaflet_taper > 0. || p.leaflet_decline > 0.) && count > 1).then(|| {
        let (n, rank) = (count as f64, (2 * (leaf / 2) + 1) as f64);
        // The axis ends a step past its last leaflet, so none is lost whole.
        strength(p, (1. - rank / n, 1. - 1. / n), 0., rank / (n + 1.))
    })
}

/// How strong an axis's tip is where it lays a blade. It starts weak by
/// `leafletTaper` and gains the rest evenly over the first
/// `leafletEstablishment` of the blades, `left` of them still to come out of
/// `all`; and it has lost `leafletDecline` of it, by the square of the way
/// `t`, at its end. The longest blade stands where the gain and the loss
/// balance. `lost` is what an axis loses beside. The frond and each leaflet
/// that divides again (`pinna`) follow it alike.
pub(super) fn strength(p: &CanopyParams, from: (f64, f64), lost: f64, t: f64) -> f64 {
    gained(p, from) * (1. - lost - p.leaflet_decline * t * t)
}

/// What an axis's tip has gained of its strength (`strength`).
pub(super) fn gained(p: &CanopyParams, (left, all): (f64, f64)) -> f64 {
    let e = p.leaflet_establishment;
    let young = ((left - (1. - e) * all) / e).max(0.);
    1. - p.leaflet_taper * young / all
}

/// A leaflet's share of its size under both what it is borne as and the
/// leaf's taper: either alone where the other states none.
fn tapered(share: Option<f64>, graded: Option<f64>) -> Option<f64> {
    match (share, graded) {
        (share, None) => share,
        (None, graded) => graded,
        (Some(share), Some(graded)) => Some(share * graded),
    }
}

/// The `count` leaflets of the rachis that leaves `point` on `heading`,
/// `girth` its radius there (`rachis`): a frond's own, or none for a
/// placement on wood, which draws no rachis, so its leaflets stand at
/// `point` as one tuft, each on the heading it would leave the rachis by
/// (fn-309 R1).
///
/// The rachis runs a `rachis_length` from the station, bending out of that
/// straight line by its arch as it goes, and each leaflet leaves it by
/// `leaflet_pitch` to alternating sides. The last of them closes the rachis's
/// end as `terminal_leaflet` blends its pitch back toward the rachis itself.
/// A young frond's (`split`) are strips of one blade (`Split::segment`):
/// each stands where its strip begins and runs toward the blade's tip.
/// The fan's spread gathers the stations (`station`), turns each leaflet
/// from its pitch to its place in the fan (`place`), about the frond's own
/// surface there, and turns its face from the sky toward that surface, so
/// a fan is one blade's surface. A rachis lying on the ground fans on it.
pub(crate) fn leaflets(
    point: Vec3,
    heading: Vec3,
    (p, stalk): (CanopyParams, Option<Stalk>),
    count: usize,
    split: Option<Split>,
) -> impl Iterator<Item = Leaflet> {
    // The frond's own plane: the rachis runs along `heading`, the leaflets
    // leave it to either side, and the arch lifts it out of the line between.
    let (lift, _) = frame(heading);
    let pitch = p.leaflet_pitch.to_radians();
    let spread = p.leaflet_fan_spread;
    // A blade that turned about its stalk as it grew faces its own way.
    let own = match stalk.as_ref().is_some_and(|s| s.course.is_some()) {
        true => p.frond_wander.max(p.frond_twist).min(1.).max(spread),
        false => spread,
    };
    (0..count).map(move |leaf| {
        let (t, length) = station(leaf, count, &p, split);
        let (mut lift, mut own, mut open) = (lift, own, None);
        let (at, run) = match &stalk {
            Some(Stalk {
                course: Some(course),
                ..
            }) => {
                let [at, run, turned] = course.at(t);
                lift = turned;
                if let Some((rolled, size)) = course.furled(t) {
                    // A coil's blades face its middle, wherever the sky is.
                    (own, open) = (own.max(rolled), Some(size));
                }
                (at, run)
            }
            Some(Stalk { girth, .. }) => rachis(point, heading, lift, &p, *girth, t),
            // No rachis is drawn, so none rests on any ground: the leaflet
            // leaves on the heading the free rachis has there.
            None => (
                point,
                (heading + lift * (2. * p.rachis_arch * t)).normalized(),
            ),
        };
        let closing = if leaf + 1 == count {
            1. - p.terminal_leaflet
        } else {
            1.
        };
        let hand = if leaf % 2 == 0 { 1. } else { -1. };
        // A basal leaflet borne as a spine leaves the rachis at its own pitch
        // and is drawn at its own share of the size the leaflet would have
        // had. No draw moves: the spine is the same instance, scaled.
        let borne = spine(leaf, &p, pitch);
        let pitch = borne.map_or(pitch, |(_, steeper)| steeper);
        // The frond's surface where the leaflet leaves it: its lift, square
        // to the rachis there, and the sky's side of a rachis that lies
        // along its lift, which is one resting where it met the ground
        // straight down.
        let square = |v: Vec3| v - run * run.dot(v);
        let surface = match square(lift) {
            n if n.length_squared() > 1e-12 => n,
            _ => square(Vec3::Y),
        }
        .normalized();
        Leaflet {
            at,
            axis: run
                .rotate(lift, hand * (pitch * closing * (1. - spread)))
                .rotate(surface, hand * (place(leaf, count, &p) * spread)),
            run,
            sky: Vec3::Y * (1. - own) + surface * own,
            surface,
            share: tapered(
                match (borne, split) {
                    (_, None) => borne.map(|(share, _)| share),
                    (b, Some(_)) => Some(b.map_or(1.0, |(share, _)| share) * length),
                },
                tapered(open, graded(leaf, count, &p)),
            ),
        }
    })
}

/// The share of its own size a basal leaflet is drawn at and the radians it
/// leaves the rachis at, in place of `pitch`, where the rows bear it as a spine:
/// one that a count between two whole ones ends in is as much of a spine. None
/// everywhere else, so a frond that bears none is scaled by nothing at all.
fn spine(index: usize, p: &CanopyParams, pitch: f64) -> Option<(f64, f64)> {
    let grown = (p.acanthophylls - index as f64).min(1.);
    let by = |leaflet: f64, spine: f64| match grown < 1. {
        true => leaflet + (spine - leaflet) * grown,
        false => spine,
    };
    let borne = grown > 0. && p.acanthophyll_length > 0.;
    borne.then(|| {
        (
            by(1., p.acanthophyll_length),
            by(pitch, p.acanthophyll_pitch.to_radians()),
        )
    })
}

/// Whether the rows bear leaflet `index` as a spine.
pub(super) fn borne_as_spine(index: usize, p: &CanopyParams) -> bool {
    (index as f64) < p.acanthophylls && p.acanthophyll_length > 0.
}

/// A leaf's frame after its draws, side, axis and face, and its scale, its
/// face turned toward `sky` before them (`leaf_frame`): the
/// scatter turns the whole frame by up to `scatter` degrees about a random
/// axis, and the size varies by up to `size_variation` either way. Four
/// draws where the leaf scatters, one where it does not.
pub(crate) fn drawn(
    axis: Vec3,
    [sky, tangent, normal]: [Vec3; 3],
    p: &CanopyParams,
    rng: &mut Rng,
) -> ([Vec3; 3], f64) {
    let (mut face, mut side) = leaf_frame(axis, sky, tangent, normal);
    if p.spray_flatten > 0.0 {
        // Align the foliage face normal perpendicular to the lateral shoot
        // plane as `spray_flatten` approaches 1.
        let raw_lat = Vec3::Y.cross(tangent);
        let shoot_lat = if raw_lat.length_squared() > 1e-12 {
            raw_lat.normalized()
        } else {
            normal
        };
        let shoot_up = tangent.cross(shoot_lat).normalized();
        let mut flat_face = shoot_up - axis * shoot_up.dot(axis);
        if flat_face.length_squared() > 1e-12 {
            flat_face = flat_face.normalized();
            if flat_face.dot(face) < 0.0 {
                flat_face = -flat_face;
            }
            let blended = face * (1.0 - p.spray_flatten) + flat_face * p.spray_flatten;
            if blended.length_squared() > 1e-12 {
                face = blended.normalized();
                side = axis.cross(face).normalized();
            }
        }
    }
    let mut axis = axis;
    if p.scatter > 0. {
        let z = rng.range(-1., 1.);
        let phi = rng.range(0., TAU);
        let ring = (1. - z * z).max(0.).sqrt();
        let jitter = Vec3::new(ring * phi.cos_fixed(), z, ring * phi.sin_fixed());
        let damp = if p.spray_flatten == 0.0 {
            1.0
        } else {
            1.0 - 0.85 * p.spray_flatten
        };
        let angle = p.scatter * PI / 180. * rng.next_f64() * damp;
        let sin_cos = angle.sin_cos_fixed();
        axis = axis.rotate_sin_cos(jitter, sin_cos);
        face = face.rotate_sin_cos(jitter, sin_cos);
        side = side.rotate_sin_cos(jitter, sin_cos);
    }
    let scale = p.size * (1. + p.size_variation * rng.range(-1., 1.));
    ([side, axis, face], scale)
}

/// The face and the side a leaf pointing along `axis` is turned to before
/// its scatter: the face toward `sky` (straight up, but for a fan's leaflet)
/// where the axis leaves any, else toward `tangent`, else `normal`, and the
/// side square to both.
pub(super) fn leaf_frame(axis: Vec3, sky: Vec3, tangent: Vec3, normal: Vec3) -> (Vec3, Vec3) {
    let mut face = sky - axis * axis.dot(sky);
    if face.length_squared() <= 1e-12 {
        face = tangent - axis * tangent.dot(axis);
    }
    if face.length_squared() <= 1e-12 {
        face = normal - axis * normal.dot(axis);
    }
    let face = face.normalized();
    (face, axis.cross(face).normalized())
}
