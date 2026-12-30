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
/// An overlap this small a share of that room is let be: the flowers still
/// clear each other by three quarters of the margin, and a cluster does not go
/// on closing ever smaller ones.
const CLOSE: f64 = 1e-2;

/// The sizes a growing fruit is asked at whether it is clear of the others.
/// Its middle moves out along the stalk as it swells, so two that are clear
/// full grown may meet on the way. From ten sizes on, none of a coconut's do.
pub(super) const SIZES: usize = 12;

/// The pairs listed for each fruit of a cluster, on average. Where more stand
/// near each other, as on one point, each pair is asked anew instead.
const LISTED: usize = 64;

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
///
/// A round asks the same questions in the same order as the one before it.
/// One about flowers that have not moved since keeps its answer, which was
/// to stay, so only the others are asked again.
pub(super) fn settle(flowers: &mut [Flower], shoot: &[Vec3]) {
    let count = flowers.len();
    let round = count * count.saturating_sub(1) / 2 + count * shoot.len();
    // When each flower last moved, counted in questions.
    let mut stirred = vec![0; count];
    // The rim's own half angle, seen from the seat.
    let least: Vec<f64> = flowers
        .iter()
        .map(|f| f.radius / (f.rim * f.rim + f.radius * f.radius).sqrt())
        .collect();
    // Where each rim's middle stands: all that most questions read.
    let mut middles: Vec<Vec3> = flowers.iter().map(Flower::middle).collect();
    let mut now = 0;
    for _ in 0..ROUNDS {
        let mut moved = false;
        for i in 0..count {
            for j in i + 1..count {
                now += 1;
                if stirred[i].max(stirred[j]) + round < now {
                    continue;
                }
                let (a, b) = (&flowers[i], &flowers[j]);
                let apart = middles[i] - middles[j];
                let Some((way, [back, on])) = overlap(a, b, apart) else {
                    continue;
                };
                flowers[i].push(way, back);
                flowers[j].push(-way, on);
                (middles[i], middles[j]) = (flowers[i].middle(), flowers[j].middle());
                (stirred[i], stirred[j], moved) = (now, now, true);
            }
            for line in shoot {
                now += 1;
                if stirred[i] + round < now {
                    continue;
                }
                let f = flowers[i];
                let along = f.toward.dot(*line);
                let short = f.rim * (least[i] - (1. - along * along).max(0.).sqrt());
                if along > 0. && short > CLOSE * f.radius {
                    flowers[i].push(or(f.toward - *line * along, line.perpendicular()), short);
                    middles[i] = flowers[i].middle();
                    (stirred[i], moved) = (now, true);
                }
            }
        }
        if !moved {
            break;
        }
    }
}

/// A fruit at one size: where its stalk leaves the axis, how far along the
/// stalk its middle stands, and its radius.
pub(super) struct Fruit {
    pub at: Vec3,
    pub rim: f64,
    pub radius: f64,
}

impl Fruit {
    fn on(&self, toward: Vec3) -> Flower {
        let Self { at, rim, radius } = *self;
        Flower {
            at,
            toward,
            rim,
            radius,
        }
    }
}

/// Turns each fruit's stalk out of the way it hangs until no two meet at any
/// of the sizes they grow through.
pub(super) fn swell(ways: &mut [Vec3], fruits: &[[Fruit; SIZES]]) {
    // Where each middle stands at every size: all that most questions read.
    let stand = |fruit: &[Fruit; SIZES], way| fruit.each_ref().map(|f| f.on(way).middle());
    let mut middles: Vec<_> = (fruits.iter().zip(&*ways))
        .map(|(fruit, way)| stand(fruit, *way))
        .collect();
    let (mut near, mut listed, mut stood) = (None, vec![], vec![]);
    for _ in 0..ROUNDS {
        // Only stalks within a radius of each other's fruit are asked, until
        // one has gone as far as that.
        let far = |(i, was): (usize, &Vec3)| {
            let full = &fruits[i][SIZES - 1];
            (ways[i] - *was).length() * full.rim > full.radius
        };
        if listed.is_empty() || listed.iter().enumerate().any(far) {
            (listed, stood) = (ways.to_vec(), middles.clone());
            near = neighbours(fruits, &stood);
        }
        let mut moved = false;
        let mut part = |i: usize, j: usize| {
            for k in 0..SIZES {
                let [mut a, mut b] = [i, j].map(|f| fruits[f][k].on(ways[f]));
                let apart = middles[i][k] - middles[j][k];
                if let Some((way, [back, on])) = overlap(&a, &b, apart) {
                    a.push(way, back);
                    b.push(-way, on);
                    (ways[i], ways[j], moved) = (a.toward, b.toward, true);
                    (middles[i], middles[j]) =
                        (stand(&fruits[i], ways[i]), stand(&fruits[j], ways[j]));
                }
            }
        };
        match &near {
            Some(near) => near.iter().for_each(|&(i, j)| part(i, j)),
            None => pairs(fruits.len())
                .filter(|&(i, j)| meet(fruits, &stood, i, j))
                .for_each(|(i, j)| part(i, j)),
        }
        if !moved {
            break;
        }
    }
}

fn pairs(count: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..count).flat_map(move |i| (i + 1..count).map(move |j| (i, j)))
}

/// The pairs that `meet`, or none where they are too many to list.
pub(super) fn neighbours(
    fruits: &[[Fruit; SIZES]],
    middles: &[[Vec3; SIZES]],
) -> Option<Vec<(usize, usize)>> {
    let mut near = vec![];
    for (i, j) in pairs(fruits.len()).filter(|&(i, j)| meet(fruits, middles, i, j)) {
        if near.len() == LISTED * fruits.len() {
            return None;
        }
        near.push((i, j));
    }
    Some(near)
}

/// Whether two fruits at some size stand no more than their full radii
/// farther apart than they need.
fn meet(fruits: &[[Fruit; SIZES]], middles: &[[Vec3; SIZES]], i: usize, j: usize) -> bool {
    let spare = fruits[i][SIZES - 1].radius + fruits[j][SIZES - 1].radius;
    (0..SIZES).any(|k| {
        let room = ROOM * (fruits[i][k].radius + fruits[j][k].radius) + spare;
        (middles[i][k] - middles[j][k]).length_squared() < room * room
    })
}

/// Which way the first of two flowers whose middles stand `apart` gives the
/// other room, and how far each goes, where they need more than is let be.
fn overlap(a: &Flower, b: &Flower, apart: Vec3) -> Option<(Vec3, [f64; 2])> {
    let room = ROOM * (a.radius + b.radius);
    // Clear by their radii alone, as most are.
    if apart.length_squared() > room * room * (1. + 1e-9) {
        return None;
    }
    // Rims that lean together meet nearer than their radii.
    let half = (0.5 * (1. + a.toward.dot(b.toward))).max(0.).sqrt();
    let short = room * half - apart.length();
    if short <= CLOSE * room {
        return None;
    }
    // The smaller gives way, so one just begun moves no other.
    let yields = b.radius / (a.radius + b.radius);
    let way = or(apart, a.toward.perpendicular());
    Some((way, [yields * short, (1. - yields) * short]))
}

impl Flower {
    fn middle(&self) -> Vec3 {
        self.at + self.toward * self.rim
    }

    /// Lean the stalk so that its flower's rim moves `by` toward `way`. Petals
    /// bent far back stand their rim at the seat or behind it, where a lean
    /// moves it little, or the other way.
    fn push(&mut self, way: Vec3, by: f64) {
        let lever = self.rim.abs().max(self.radius);
        let lean = way * (by * (self.rim / lever));
        self.toward = or(self.toward * lever + lean, self.toward);
    }
}
