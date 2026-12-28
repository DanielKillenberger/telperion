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

    /// Whether wood stands higher than `height`: each ring no saw met by its
    /// highest point as it is drawn. A limb a saw met is taken by its middle,
    /// for `cut_top` answers for its end.
    pub(crate) fn stands_over(&self, height: f64) -> bool {
        /// No ring reaches this many of its radii above its middle.
        const FAR: f64 = 3.0;
        let mut met = vec![false; self.runs.len()];
        for saw in &self.saws {
            met[saw.run as usize] = true;
        }
        self.runs
            .iter()
            .zip(met)
            .enumerate()
            .any(|(index, (run, met))| {
                (0..run.count).any(|k| {
                    let p = &self.points[(run.first + k) as usize];
                    let near = !met && p.centre.y + FAR * p.radius > height;
                    p.centre.y > height
                        || near
                            && self
                                .ring_at(index as u32, k, 48)
                                .iter()
                                .any(|at| at.y > height)
                })
            })
    }
}
