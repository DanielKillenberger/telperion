//! How the leaves of a group lie together, and the piece that lies as they do.
use super::*;

/// The leaves of a group together.
#[derive(Clone, Copy)]
pub(super) struct Sum {
    pub(super) whole: Spread,
    /// Where their own long axes point, added up.
    pub(super) along: Vec3,
    pub(super) largest: u32,
}

/// How the leaves of a group lie together, whatever is drawn for them.
pub(in super::super) struct Lie {
    pub(super) sum: Sum,
    /// The leaf whose face its piece takes.
    pub(super) face: u32,
    /// The way it is longest, the way it is flattest, and its spread along
    /// the first.
    pub(super) first: Vec3,
    pub(super) third: Vec3,
    pub(super) spread: f64,
    /// Where it begins and ends along the first, from its middle.
    ends: [f64; 2],
}

impl Lie {
    /// Takes in how far a leaf of it, which lies as `one`, reaches.
    pub(super) fn reach(&mut self, one: &Spread, own: &Own) {
        let at = (one.middle - self.sum.whole.middle).dot(self.first);
        let size = one.along(self.first) / own.reach[0];
        self.ends = [
            self.ends[0].min(at + own.ends[0] * size),
            self.ends[1].max(at + own.ends[1] * size),
        ];
    }
}

impl Crown<'_> {
    /// All of a group's leaves together, whose own first axis is `long`.
    pub(super) fn sum(&self, group: &[u32], long: Vec3) -> Sum {
        let one = |&i: &u32| {
            let m = &self.matrix(i);
            Sum {
                whole: self.spread(i, m),
                along: transform_point(m, long) - transform_point(m, Vec3::ZERO),
                largest: i,
            }
        };
        let all = group.iter().map(one).reduce(|a, b| self.both(a, b));
        all.expect("a group holds a leaf")
    }

    pub(super) fn both(&self, a: Sum, b: Sum) -> Sum {
        let amount = |s: &Sum| self.amount(s.largest);
        Sum {
            whole: a.whole.with(&b.whole),
            along: a.along + b.along,
            largest: if amount(&b) > amount(&a) {
                b.largest
            } else {
                a.largest
            },
        }
    }

    /// Where leaf `i` turns the direction `v` of the element.
    pub(super) fn turned(&self, i: u32, v: Vec3) -> Vec3 {
        let m = &self.matrix(i);
        transform_point(m, v) - transform_point(m, Vec3::ZERO)
    }

    /// How `group` lies, of that `sum`, for a piece of that `own` shape.
    pub(super) fn lie(&self, group: &[u32], sum: Sum, own: &Own) -> Lie {
        let mut lie = self.laid(sum, own);
        for &i in group {
            lie.reach(&self.spread(i, &self.matrix(i)), own);
        }
        lie
    }

    /// The same before any of its leaves has said how far it reaches.
    pub(super) fn laid(&self, sum: Sum, own: &Own) -> Lie {
        let facing = self.turned(sum.largest, own.axes[2]);
        let ([first, _, third], [spread, ..]) = sum.whole.axes(sum.along, facing);
        Lie {
            sum,
            face: sum.largest,
            first,
            third,
            spread,
            ends: [f64::MAX, f64::MIN],
        }
    }

    /// The piece that stands for a group: as long as the group from end to
    /// end, so a tip keeps its height, and `wide` times as wide as the leaves
    /// of it cover, at most as the group is. It has `share` of a leaf's area.
    pub(super) fn fit(&self, lie: &Lie, own: &Own, share: f64, wide: f64) -> Fit {
        let (axes, reach, [low, high]) = (own.axes, own.reach, lie.ends);
        // How many times longer than the element it is.
        let long = (high - low) / (own.ends[1] - own.ends[0]);
        let whole = &lie.sum.whole;
        let facing = self.turned(lie.face, axes[2]);
        let mut to = [lie.first, Vec3::ZERO, lie.third];
        // It lies as its leaves lie: the light falls on it as it does on them.
        let across = facing - to[0] * facing.dot(to[0]);
        if across.length() > 1e-3 * facing.length() {
            to[2] = across.normalized();
        }
        to[1] = to[2].cross(to[0]);
        let spread = [lie.spread, whole.along(to[1]), whole.along(to[2])];
        // A flat leaf has no depth to stretch: it keeps its length's measure.
        let by = |k: usize| match reach[k] > 0.02 * reach[0] {
            true => spread[k] / reach[k],
            false => spread[0] / reach[0],
        };
        // A few leaves far apart cover little of the group they span, and the
        // piece no more: it is as wide as their area makes it.
        let wide = wide * (whole.amount / (long * by(1)).max(1e-12)).min(1.0);
        Fit {
            from: own.spread.middle,
            middle: whole.middle + to[0] * (low - own.ends[0] * long),
            own: axes,
            to,
            by: [long, wide * by(1), wide * by(2).min(by(1))],
            layers: whole.amount / (share * long * wide * by(1)).max(1e-12),
        }
    }
}
