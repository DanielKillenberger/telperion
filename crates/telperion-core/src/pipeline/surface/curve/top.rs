//! How high the wood of a cut tree stands.
use super::face::onto;
use super::{Curve, Saw};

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
}
