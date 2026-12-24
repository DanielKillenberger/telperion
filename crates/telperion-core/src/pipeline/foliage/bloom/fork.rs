//! Which stalk bears which (`stalkBranching`). Each side bud of a cluster
//! draws a vigour of its own. A bud weaker than the row leaves the axis and
//! grows from the stalk of its nearest stronger neighbour, which so becomes
//! an axis itself: it bears smaller stalks and ends in its own flower. The
//! rule repeats, so a cluster forks through several orders.
//!
//! Forking makes no flower. A smaller stalk leaves its bearer at half of
//! `spread`, leans towards the bearer's flower, so that a group draws
//! together, and is as long as the way from there to its own flower. A
//! bud takes only a bearer from which it still heads outwards, no farther off
//! its own way from the axis than that angle, on a stalk shorter than the rest
//! of the bearer; else it stays on the axis. Who bears whom is settled as if
//! every bud forked, and the row then slides each joint out from the axis
//! along the stalks, so nothing jumps. A stalk starts as long as it was on
//! the axis, so on its way out it may be longer than the rest of its bearer.
use super::{fruit, or, presence, Axis, BloomParams, Vec3};
use crate::math::Transcendental;

/// How far a smaller stalk leans, as a share of the way from its flower to its
/// bearer's. Fitted beside a rowan's head, whose groups stand apart.
const LEAN: f64 = 0.45;

/// One flower's stalk: before forking, straight from the axis.
#[derive(Clone, Copy)]
pub(super) struct Stalk {
    /// How far along the axis it leaves, as a share.
    pub t: f64,
    pub base: Vec3,
    pub toward: Vec3,
    /// Its length in metres.
    pub long: f64,
    /// The moment arm a metre of it gives its fruit: a whole pedicel for the
    /// stalk that leaves the axis, however short it grew (`fruit::sag`).
    pub lever: f64,
    pub vigour: f64,
    /// Its own fruit's load (`fruit::Ovary`).
    pub load: f64,
    /// The stalk its base stands on, and how far along that one.
    pub on: Option<(usize, f64)>,
}

impl Stalk {
    fn tip(&self) -> Vec3 {
        self.base + self.toward * self.long
    }

    fn stand(&mut self, base: Vec3, tip: Vec3) {
        (self.base, self.long) = (base, (tip - base).length());
        self.toward = or(tip - base, self.toward);
    }
}

/// Every stalk of the cluster with its joint, unloaded.
pub(super) fn join(stalks: &mut [Stalk], p: &BloomParams, axis: &Axis) {
    let order = by_vigour(stalks);
    let bearers = bearers(stalks, &order, (0.5 * p.spread).to_radians());
    // How far each base stands from the axis along the stalks, and which
    // stalk of its line leaves the axis.
    let mut out = vec![0.; stalks.len()];
    let mut first: Vec<usize> = (0..stalks.len()).collect();
    for j in order {
        let Some((bearer, short)) = bearers[j] else {
            continue;
        };
        let forked = presence(p.stalk_branching, stalks[j].vigour);
        if forked <= 0. {
            continue;
        }
        let (root, own) = (first[bearer], stalks[j]);
        let tip = own.tip().lerp(stalks[bearer].tip(), LEAN * forked);
        let aside = (stalks[root].t - own.t).abs() * p.rachis;
        let joint = out[bearer] + (stalks[bearer].long - short).max(0.);
        let way = forked * (aside + joint) - aside;
        if way <= 0. {
            if aside > 0. {
                let share = forked * (aside + joint) / aside;
                stalks[j].t += (stalks[root].t - own.t) * share;
                stalks[j].base = axis.at(stalks[j].t).0;
            }
            let base = stalks[j].base;
            stalks[j].stand(base, tip);
            continue;
        }
        let mut k = bearer;
        while let Some((next, _)) = stalks[k].on.filter(|_| way < out[k]) {
            k = next;
        }
        let along = way - out[k];
        let base = stalks[k].base + stalks[k].toward * along;
        stalks[j].stand(base, tip);
        stalks[j].on = Some((k, along));
        (out[j], first[j]) = (way, root);
    }
}

/// The stalks from the strongest bud to the weakest: a bearer always stands
/// before those it bears.
pub(super) fn by_vigour(stalks: &[Stalk]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..stalks.len()).collect();
    order.sort_by(|a, b| stalks[*b].vigour.total_cmp(&stalks[*a].vigour));
    order
}

/// Each bud's bearer where every bud forks, and how far short of the
/// bearer's flower the joint stands.
fn bearers(stalks: &[Stalk], order: &[usize], angle: f64) -> Vec<Option<(usize, f64)>> {
    let mut bearers = vec![None; stalks.len()];
    let (sin, cos) = angle.sin_cos_fixed();
    if sin <= 1e-9 {
        return bearers;
    }
    let mut whole = stalks.to_vec();
    for (rank, &j) in order.iter().enumerate() {
        let (tip, outwards) = (stalks[j].tip(), stalks[j].toward);
        let mut nearest = f64::INFINITY;
        let (mut base, mut end) = (Vec3::ZERO, tip);
        for &k in &order[..rank] {
            let bearer = whole[k];
            let apart = (stalks[k].tip() - tip).length_squared();
            if apart >= nearest {
                continue;
            }
            let from = tip - bearer.base;
            let level = from.dot(bearer.toward);
            let aside = (from - bearer.toward * level).length();
            let along = level - aside * cos / sin;
            if along <= 0. || along >= bearer.long {
                continue;
            }
            let joint = bearer.base + bearer.toward * along;
            if or(tip - joint, outwards).dot(outwards) < cos {
                continue;
            }
            let (rest, leant) = (bearer.long - along, tip.lerp(bearer.tip(), LEAN));
            if (leant - joint).length() >= rest {
                continue;
            }
            (nearest, base, end) = (apart, joint, leant);
            bearers[j] = Some((k, rest));
        }
        if bearers[j].is_some() {
            whole[j].stand(base, end);
        }
    }
    bearers
}

/// The stalks bent by their fruit. `hang` turns a stalk that leaves on its
/// own way under a moment; each bears the fruit of the stalks on it as far
/// out as they stand, and takes them along as it turns. `kept` is the
/// length the organ's state holds.
pub(super) fn bend(
    stalks: &mut [Stalk],
    p: &BloomParams,
    kept: impl Fn(f64) -> f64,
    hang: impl Fn(usize, Vec3, f64) -> Vec3,
) {
    let order = by_vigour(stalks);
    let mut carried: Vec<f64> = stalks.iter().map(|s| s.load).collect();
    let mut moment: Vec<f64> = stalks.iter().map(|s| s.load * s.long * s.lever).collect();
    for &j in order.iter().rev() {
        if let Some((k, along)) = stalks[j].on {
            carried[k] += carried[j];
            moment[k] += carried[j] * along;
        }
    }
    let straight: Vec<Vec3> = stalks.iter().map(|s| s.toward).collect();
    for j in order {
        let mut way = straight[j];
        if let Some((k, along)) = stalks[j].on {
            let bearer = stalks[k];
            way = turned(way, straight[k], bearer.toward);
            let along = along.min(bearer.long);
            stalks[j].base = bearer.base + bearer.toward * along + arch(&bearer, along, p);
        }
        stalks[j].toward = hang(j, way, moment[j]);
        stalks[j].long = kept(stalks[j].long);
    }
}

/// `v` turned as `from` turns to `to`.
fn turned(v: Vec3, from: Vec3, to: Vec3) -> Vec3 {
    let cross = from.cross(to);
    if cross.length_squared() < 1e-24 {
        return v;
    }
    let angle = cross.length().atan2_fixed(from.dot(to));
    v.rotate(cross.normalized(), angle)
}

/// How far a stalk drawn under its own fruit stands off its straight line
/// `along` it (`organ.wgsl`'s `fruit_stalk`).
fn arch(s: &Stalk, along: f64, p: &BloomParams) -> Vec3 {
    if s.load <= 0. || s.long <= 0. {
        return Vec3::ZERO;
    }
    let t = along / s.long;
    let up = Vec3::Y - s.toward * s.toward.y;
    let up = up * (1. / up.length_squared().max(1e-4).sqrt());
    up * (0.58 * t * (1. - t) * s.long * fruit::flex(s.load * p.pedicel))
}
