//! The wood for a view in which an error of so many metres is too small to see.
use super::CoarseWood;
use crate::{math::Vec3, pipeline::surface::curve::Curve, Error, Result};

impl Curve {
    /// The wood within `error_m` metres of the curve, for an engine that shows
    /// it from where that error spans less than a pixel. Whatever the wood
    /// carries stays on it: a run is left out only where all of it stands that
    /// near to wood that is drawn. An end thinner than the error has no cap.
    pub fn wood_level(&self, error_m: f64) -> Result<CoarseWood> {
        if !(error_m.is_finite() && error_m > 0.0) {
            return Err(Error::InvalidInput("wood level error"));
        }
        let stubs = self.stubs(error_m);
        self.coarse(error_m, error_m, |run| stubs[run as usize].is_none())
    }

    /// For each run that stands within `reach` metres of the wood that bears
    /// it, where it leaves that wood; nothing for any other. A run on such a
    /// run is measured from the same point, so no chain of them adds up.
    fn stubs(&self, reach: f64) -> Vec<Option<Vec3>> {
        let mut stubs: Vec<Option<Vec3>> = Vec::with_capacity(self.runs.len());
        for run in &self.runs {
            // A run stands after the one that bears it; a trunk or root has none.
            let bearer = stubs.get(run.parent as usize).copied();
            let points = &self.points[run.first as usize..(run.first + run.count) as usize];
            stubs.push(bearer.and_then(|from| {
                let foot = from.or(points.first().map(|p| p.centre))?;
                points
                    .iter()
                    .all(|p| p.centre.distance(foot) + p.radius < reach)
                    .then_some(foot)
            }));
        }
        stubs
    }
}
