//! Which way each stalk of one cluster leaves its axis (`spreadVariation`).
//! The flowers of an umbel open from its rim inward, so the first stand
//! widest and the last nearest the axis, each a little off by its own draw.
//! The row moves each stalk from the cluster's one spread toward that place.
//! Open petals then need room: two flowers whose rims would meet push their
//! stalks apart, and none lies on the shoot that bears it.
use super::{or, unit, BloomParams, Vec3};
use crate::math::Transcendental;
use crate::support::lineage_keys::{FLORET_LEAN, FLORET_TURN};

/// The rounds the stalks lean apart in. Five open cherries settle in ten.
const ROUNDS: usize = 24;
/// The room a flower keeps past its own rim, as a share of the rim.
const ROOM: f64 = 1.04;

/// One flower of the cluster: where its stalk leaves the axis, the way it
/// points, and how far along it the petals' rim stands and how wide.
#[derive(Clone, Copy)]
pub(super) struct Flower {
    pub at: Vec3,
    pub toward: Vec3,
    pub rim: f64,
    pub radius: f64,
}

/// The petals' rim at full size: its height over the flower's base and its
/// radius about the stalk.
pub(super) fn rim(p: &BloomParams) -> (f64, f64) {
    let reach = 1.05 * p.petal_length;
    let (s, c) = p.open.to_radians().sin_cos_fixed();
    (reach * c, reach * s)
}

/// The degrees stalk `i` of `count` leaves the axis and how far it is turned
/// off its place round it, by its own draws under `key`.
pub(super) fn lean(p: &BloomParams, key: u64, i: usize) -> (f64, f64) {
    let rank = ((p.florets - 1. - i as f64).max(0.) + unit(key, FLORET_LEAN)) / p.florets;
    (p.spread * rank.min(1.).sqrt(), unit(key, FLORET_TURN) - 0.5)
}

/// Lean the stalks apart. `shoot` runs through the seat both ways where the
/// cluster stands on its side, and back from it where it ends in one.
pub(super) fn settle(flowers: &mut [Flower], shoot: &[Vec3]) {
    for _ in 0..ROUNDS {
        let mut moved = false;
        for i in 0..flowers.len() {
            for j in i + 1..flowers.len() {
                let (a, b) = (flowers[i], flowers[j]);
                let apart = (a.at + a.toward * a.rim) - (b.at + b.toward * b.rim);
                // Rims that lean together meet nearer than their radii.
                let half = (0.5 * (1. + a.toward.dot(b.toward))).max(0.).sqrt();
                let short = ROOM * (a.radius + b.radius) * half - apart.length();
                if short > 0. {
                    let way = or(apart, a.toward.perpendicular());
                    // The smaller gives way, so one just begun moves no other.
                    let yields = b.radius / (a.radius + b.radius);
                    flowers[i].push(way, yields * short);
                    flowers[j].push(-way, (1. - yields) * short);
                    moved = true;
                }
            }
            for line in shoot {
                let f = flowers[i];
                // The rim's own half angle, seen from the seat.
                let along = f.toward.dot(*line);
                let least = f.radius / f.rim.hypot(f.radius);
                let short = f.rim * (least - (1. - along * along).max(0.).sqrt());
                if along > 0. && short > 0. {
                    flowers[i].push(or(f.toward - *line * along, line.perpendicular()), short);
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
}

impl Flower {
    /// Lean the stalk so that its flower's rim moves `by` toward `way`. Petals
    /// bent far back stand their rim at the seat or behind it, where a lean
    /// moves it little, or the other way.
    fn push(&mut self, way: Vec3, by: f64) {
        let lever = self.rim.abs().max(self.radius);
        let lean = way * (by * (self.rim / lever));
        self.toward = or(self.toward * lever + lean, self.toward);
    }
}
