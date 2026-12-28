//! How high the wood of a cut tree stands.
use super::face::onto;
use super::{Curve, CurveRun, Saw};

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
            let middles = points.iter().map(|p| p.centre.y);
            let flanks = points.windows(2).filter(|_| !met).map(|ab| {
                let up = (ab[1].centre - ab[0].centre).normalized().y;
                let lying = (1.0 - up * up).max(0.0).sqrt();
                let [a, b] = [&ab[0], &ab[1]].map(|p| p.centre.y + p.radius * lying);
                a.max(b)
            });
            middles.chain(flanks).fold(f64::MIN, f64::max)
        };
        let runs = self.runs.iter().zip(met);
        runs.map(top).fold(f64::MIN, f64::max)
    }
}
