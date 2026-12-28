//! How high the wood of a cut tree stands.
use super::face::onto;
use super::{Curve, CurvePoint, CurveRun, Saw};

impl Curve {
    /// The height of a face's highest edge: a slanting one's is far above its
    /// middle, and a fluted limb's further than a round one's.
    pub(crate) fn cut_top(&self, saw: &Saw) -> f64 {
        let ring = self.end_ring(saw.run, 96);
        let high = ring
            .into_iter()
            .map(|at| onto(at, saw.plane.normal, saw.plane.offset, saw.axis).y);
        high.fold(f64::MIN, f64::max)
    }

    /// How high the wood no saw ends reaches: a lying bough's flank stands over
    /// its middle. A limb a saw met is taken by its middle, for `cut_top`
    /// answers for its end.
    pub(crate) fn top_beside_cuts(&self) -> f64 {
        let mut met = vec![false; self.runs.len()];
        for saw in &self.saws {
            met[saw.run as usize] = true;
        }
        let top = |(run, met): (&CurveRun, bool)| {
            let first = run.first as usize;
            let points = &self.points[first..first + run.count as usize];
            let flank = |p: &CurvePoint| p.radius * p.normal.y.hypot(p.binormal.y);
            let high = |p: &CurvePoint| p.centre.y + if met { 0.0 } else { flank(p) };
            points.iter().map(high).fold(f64::MIN, f64::max)
        };
        let runs = self.runs.iter().zip(met);
        runs.map(top).fold(f64::MIN, f64::max)
    }
}
