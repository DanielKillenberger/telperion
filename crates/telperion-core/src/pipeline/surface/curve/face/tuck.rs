//! Keeps a face within bark that was meshed before it was cut. The face's own
//! edge is as round as its limb; a furrow, or the flat side of a coarse bark,
//! runs inside it, and wood that stood out over one would gape from beside it.
use super::{axes, CutShape, FaceMesh, Vec3};
use crate::math::Transcendental;
use std::f64::consts::TAU;

/// The face's edge lies this much inside the bark's.
const INSIDE: f64 = 0.98;
/// The outer share of the way out that gives way, where that is enough.
const GIVES: f64 = 0.3;

/// The way round a face in steps, and a distance from its middle at each.
struct Around {
    middle: Vec3,
    axes: [Vec3; 2],
    far: Vec<f64>,
}

impl Around {
    fn of(shape: &CutShape, steps: usize) -> Self {
        Self {
            middle: shape.centre,
            axes: axes(shape.normal),
            far: vec![f64::INFINITY; steps],
        }
    }

    /// Where `at` lies, in steps round the middle.
    fn step(&self, at: Vec3) -> f64 {
        let [x, y] = self.axes.map(|axis| axis.dot(at - self.middle));
        let turn = y.atan2_fixed(x) / TAU;
        (turn + 1.0).fract() * self.far.len() as f64
    }

    /// No farther out at any step than the straight way from `a` to `b`.
    fn within(&mut self, a: Vec3, b: Vec3) {
        let steps = self.far.len() as f64;
        let (from, to) = (self.step(a), self.step(b));
        // The shorter way round.
        let way = (to - from + 1.5 * steps) % steps - 0.5 * steps;
        let (low, wide) = if way < 0.0 { (to, -way) } else { (from, way) };
        let [p, q] = [a, b].map(|at| at - self.middle);
        let along = q - p;
        let own = |k: usize| {
            let (sin, cos) = (TAU * k as f64 / steps).sin_cos_fixed();
            self.axes[0] * cos + self.axes[1] * sin
        };
        let normal = self.axes[0].cross(self.axes[1]);
        let first = low.ceil() as usize;
        let mut far = Vec::new();
        for k in first..=(low + wide).floor() as usize {
            let k = k % self.far.len();
            // Where the ray of this step meets it.
            let out = own(k);
            let beside = out.cross(along).dot(normal);
            if beside.abs() > f64::MIN_POSITIVE {
                far.push((k, p.cross(along).dot(normal) / beside));
            }
        }
        for (k, at) in far {
            self.far[k] = self.far[k].min(at);
        }
    }
}

impl CutShape {
    /// Draws the outer wood of `mesh` in where the bark whose end goes `round`
    /// runs inside it.
    pub(super) fn tuck(&self, mesh: &mut FaceMesh, round: &[Vec3]) {
        let steps = mesh.ring.max(round.len());
        let level = |out: &mut Around, points: &mut dyn Iterator<Item = Vec3>| {
            let points: Vec<_> = points.map(|at| self.level(at)).collect();
            for [a, b] in super::strip::sides(&points) {
                out.within(a, b);
            }
        };
        let [mut own, mut bark] = [(); 2].map(|()| Around::of(self, steps));
        let edge = mesh.vertices[..mesh.ring].iter();
        level(&mut own, &mut edge.map(super::strip::place));
        level(&mut bark, &mut round.iter().copied());
        // How far the edge has to come in at each step, and the share that is.
        let over = |k: usize| {
            let near = [k + steps - 1, k, k + 1].map(|k| bark.far[k % steps]);
            let most = INSIDE * near.into_iter().fold(f64::INFINITY, f64::min);
            let share = 1.0 - most / own.far[k];
            if share > 0.0 {
                [share * own.far[k], share]
            } else {
                [0.0; 2]
            }
        };
        let over: Vec<_> = (0..steps).map(over).collect();
        if over.iter().all(|o| o[1] == 0.0) {
            return;
        }
        for v in &mut mesh.vertices {
            let share = f64::from(v.share);
            let at = super::strip::place(v);
            let on = self.level(at);
            let step = own.step(on);
            let (k, part) = (step as usize % steps, step.fract());
            let [a, b] = [over[k], over[(k + 1) % steps]];
            let [come, of] = [0, 1].map(|i| a[i] + (b[i] - a[i]) * part);
            let gives = GIVES.max(2.0 * of).min(1.0);
            let by = come * (share - 1.0 + gives) / gives;
            if by > 0.0 {
                let to = at - (on - self.centre).normalized() * by;
                v.position = [to.x, to.y, to.z].map(|c| c as f32);
            }
        }
    }
}
