//! How high the wood of a cut tree stands.
use super::face::onto;
use super::saw::FLATTEST;
use super::{Curve, Saw};
use crate::math::Vec3;

impl Curve {
    /// The middle of every ring, where it is drawn: a face holds some down.
    pub(crate) fn middles(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.runs.iter().enumerate().flat_map(|(run, limb)| {
            let holder = self.holder(run as u32);
            let points = self.run_points(limb).iter();
            points.map(move |p| holder.map_or(p.centre, |saw| saw.hold(p.centre)))
        })
    }

    /// The height of a face's highest edge: a slanting one's is far above its
    /// middle, and a fluted limb's further than a round one's. A limb lying
    /// along the saw ends askew to it (`FLATTEST`), and its flank stood over
    /// the plane before the cut: it counts by its middle, as wood beside a cut.
    pub(crate) fn cut_top(&self, saw: &Saw) -> f64 {
        if saw.axis.dot(saw.plane.normal) < 1.001 * FLATTEST {
            return saw.centre.y;
        }
        let ring = self.end_ring(saw.run, 96);
        let high = ring
            .into_iter()
            .map(|at| onto(at, saw.plane.normal, saw.plane.offset, saw.axis).y);
        high.fold(f64::MIN, f64::max)
    }
}
