//! A leaf's own shape, and where one that stands for a group is placed.
use super::{cover::Cover, facing::lit, solid::Solid, spread::Spread};
use crate::math::{sort_by, Vec3};

/// A piece before it is placed.
pub(super) struct Own {
    pub(super) points: Vec<Vec3>,
    pub(super) spread: Spread,
    pub(super) axes: [Vec3; 3],
    pub(super) reach: [f64; 3],
    /// Where it ends along its first axis, from its middle.
    pub(super) ends: [f64; 2],
}

impl Own {
    pub(super) fn of(points: Vec<Vec3>) -> Self {
        let spread = Spread::of(&points);
        let (axes, reach) = spread.axes(Vec3::Y, Vec3::Z);
        Self::along(points, spread, axes, reach)
    }

    /// Stretched only along the axes the leaf itself is laid out on.
    pub(super) fn square(points: Vec<Vec3>) -> Self {
        let spread = Spread::of(&points);
        let mut axes = [Vec3::X, Vec3::Y, Vec3::Z];
        sort_by(&mut axes, |a, b| {
            spread.along(*b).total_cmp(&spread.along(*a))
        });
        axes[1] = axes[2].cross(axes[0]);
        let reach = axes.map(|a| spread.along(a));
        Self::along(points, spread, axes, reach)
    }

    fn along(points: Vec<Vec3>, spread: Spread, axes: [Vec3; 3], reach: [f64; 3]) -> Self {
        let along = |p: &Vec3| (*p - spread.middle).dot(axes[0]);
        let low = points.iter().map(along).fold(-1e-9, f64::min);
        let high = points.iter().map(along).fold(1e-9, f64::max);
        Self {
            spread,
            axes,
            reach: [reach[0].max(1e-9), reach[1], reach[2]],
            ends: [low, high],
            points,
        }
    }
}

/// A piece in its place: `p` goes to `middle + Σ turn[k] · (own[k] · (p − from))`.
pub(super) struct Fit {
    pub(super) from: Vec3,
    pub(super) middle: Vec3,
    pub(super) own: [Vec3; 3],
    pub(super) to: [Vec3; 3],
    pub(super) by: [f64; 3],
    /// What its leaves cover, each alone, over what it covers.
    pub(super) layers: f64,
}

impl Fit {
    /// The same piece, `wide` times as wide about the leaf's own origin.
    pub(super) fn widened(&self, wide: f64) -> Self {
        let [long, across, deep] = self.by;
        self.sized([long, wide * across, wide * deep], self.layers / wide)
    }

    /// The same piece, `large` times as large about the leaf's own origin.
    pub(super) fn scaled(&self, large: f64) -> Self {
        self.sized(self.by.map(|v| v * large), self.layers / (large * large))
    }

    fn sized(&self, by: [f64; 3], layers: f64) -> Self {
        let mut out = Self {
            by,
            layers,
            ..*self
        };
        out.middle += self.point(Vec3::ZERO) - out.point(Vec3::ZERO);
        out
    }

    /// Where the piece's own `p` goes, and back.
    pub(super) fn point(&self, p: Vec3) -> Vec3 {
        let p = p - self.from;
        (0..3).fold(self.middle, |at, k| {
            at + self.to[k] * (self.by[k] * self.own[k].dot(p))
        })
    }

    /// Covers what the piece covers whose own mesh is `solid` in the box
    /// `low` to `high`.
    pub(super) fn cover(&self, solid: &Solid, (low, high): (Vec3, Vec3), cover: &mut Cover) {
        let half = (high - low) * 0.5;
        let across = |k: usize| {
            let o = self.own[k];
            self.by[k] * (o.x.abs() * half.x + o.y.abs() * half.y + o.z.abs() * half.z)
        };
        let sides = [0, 1, 2].map(|k| self.to[k] * across(k));
        let back = |v: Vec3| {
            let part = |k: usize| self.own[k] * (self.to[k].dot(v) / self.by[k].max(1e-9));
            part(0) + part(1) + part(2)
        };
        cover.sights(self.point(low.lerp(high, 0.5)), sides, |to| {
            let (to, back) = (back(to), &back);
            move |from, past| solid.meets(back(from - self.middle) + self.from, to, past)
        });
    }

    /// The share of the sun behind it that reaches what is seen of `leaves`
    /// leaves in its place. One alone is that leaf.
    pub(super) fn lit(&self, leaves: usize) -> f64 {
        match leaves {
            0 | 1 => 1.0,
            _ => lit(self.layers),
        }
    }

    pub(super) fn normal(&self, n: Vec3) -> Vec3 {
        let turned = |at, k: usize| at + self.to[k] * (self.own[k].dot(n) / self.by[k].max(1e-9));
        (0..3).fold(Vec3::ZERO, turned).normalized()
    }

    /// The face `n` of a leaf turned as the piece is, not stretched with it.
    pub(super) fn face(&self, n: Vec3) -> Vec3 {
        (0..3).fold(Vec3::ZERO, |at, k| at + self.to[k] * self.own[k].dot(n))
    }
}
