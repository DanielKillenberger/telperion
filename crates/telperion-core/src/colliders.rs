//! Collision capsules fitted to the wood's curve: a query on a `Curve` the
//! caller already holds, so no build pays for it unless it is asked. Every
//! capsule contains the rings it covers and stands at most `segment_error`
//! outside the thinnest of them; the runs kept are the scaffold a `Fit`
//! selects by girth and branching order, with no count of its own.
use crate::{
    math::Vec3,
    surface::{Curve, CurvePoint, CurveRun},
    Error, Result,
};

mod apart;
pub use apart::apart;

/// Which runs carry capsules and how closely they fit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    /// Metres: a run whose widest ring is thinner carries none, and a kept
    /// run is cut where its rings first fall below it.
    pub min_radius: f64,
    /// Parent hops from a root run: the trunk is 0, its limbs 1.
    pub max_order: u32,
    /// Metres a capsule may stand outside the thinnest ring it covers.
    pub segment_error: f64,
}
impl Default for Fit {
    fn default() -> Self {
        Self {
            min_radius: 0.03,
            max_order: 2,
            segment_error: 0.02,
        }
    }
}
impl Fit {
    pub fn validate(self) -> Result<()> {
        let bad = |field, value: f64| Error::InvalidValue {
            field,
            value: format!("{value}"),
        };
        if !self.min_radius.is_finite() || self.min_radius < 0.0 {
            return Err(bad("fit.min_radius", self.min_radius));
        }
        if !self.segment_error.is_finite() || self.segment_error <= 0.0 {
            return Err(bad("fit.segment_error", self.segment_error));
        }
        Ok(())
    }
}

/// A capsule: the segment `a` to `b` swept by `radius`, in tree-local Y-up
/// metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capsule {
    pub a: Vec3,
    pub b: Vec3,
    pub radius: f64,
    /// The `Curve::runs` index it lies along.
    pub run: u32,
    /// The capsule it hangs from, or `u32::MAX` for a root.
    pub parent: u32,
    /// Its run's parent hops from a root run.
    pub order: u32,
}

/// Every run's parent hops from a root run; a run whose points lie past the
/// curve's, or a parent link out of range or in a loop, is refused.
pub fn orders(curve: &Curve) -> Result<Vec<u32>> {
    let n = curve.runs.len();
    let points = curve.points.len();
    let inside = |r: &CurveRun| {
        r.first
            .checked_add(r.count)
            .is_some_and(|end| end as usize <= points)
    };
    if !curve.runs.iter().all(inside) {
        return Err(Error::InvalidInput("curve run points"));
    }
    let broken = || Error::InvalidInput("curve run parents");
    let mut order = vec![u32::MAX; n];
    let mut chain = Vec::new();
    for start in 0..n {
        let mut at = start;
        while order[at] == u32::MAX {
            chain.push(at);
            if chain.len() > n {
                return Err(broken());
            }
            match curve.runs[at].parent {
                u32::MAX => break,
                p if (p as usize) < n => at = p as usize,
                _ => return Err(broken()),
            }
        }
        let mut hops = match order[at] {
            u32::MAX => 0,
            known => known + 1,
        };
        while let Some(run) = chain.pop() {
            order[run] = hops;
            hops += 1;
        }
    }
    Ok(order)
}

/// The runs a fit keeps: within its order and reaching its radius, and
/// always the widest run, the first.
pub fn scaffold(curve: &Curve, fit: Fit) -> Result<Vec<bool>> {
    fit.validate()?;
    Ok(kept(curve, fit, &orders(curve)?))
}

fn kept(curve: &Curve, fit: Fit, order: &[u32]) -> Vec<bool> {
    let keeps = |(i, (run, &o)): (usize, (&CurveRun, &u32))| {
        i == 0 || (o <= fit.max_order && run.largest_radius >= fit.min_radius)
    };
    curve
        .runs
        .iter()
        .zip(order)
        .enumerate()
        .map(keeps)
        .collect()
}

/// The nearest run at or above `run` that `kept` holds, or `u32::MAX`.
pub fn kept_ancestor(curve: &Curve, kept: &[bool], run: u32) -> u32 {
    let mut at = run;
    for _ in 0..=curve.runs.len() {
        if at == u32::MAX || kept[at as usize] {
            return at;
        }
        at = curve.runs[at as usize].parent;
    }
    u32::MAX
}

/// Fitted capsules and the worst radial excess measured across their covered
/// rings. `max_fit_error` is `None` when `capsules` is empty.
#[derive(Debug, Clone, PartialEq)]
pub struct FitResult {
    pub capsules: Vec<Capsule>,
    /// Maximum `capsule.radius - min_covered_ring_radius` across emitted
    /// capsules, in metres. Includes initial two-ring spans and is `0.0` for
    /// single-ring spheres.
    pub max_fit_error: Option<f64>,
}

/// The capsules along every run the fit keeps, run by run in curve order.
pub fn fit(curve: &Curve, fit: Fit) -> Result<Vec<Capsule>> {
    Ok(fit_diagnosed(curve, fit)?.capsules)
}

/// Like `fit`, returning the fitted capsules alongside the measured maximum
/// radial excess across all emitted segments.
pub fn fit_diagnosed(curve: &Curve, fit: Fit) -> Result<FitResult> {
    fit.validate()?;
    let order = orders(curve)?;
    let kept = kept(curve, fit, &order);
    let mut out = Vec::new();
    let mut max_fit_error: Option<f64> = None;
    let mut spans = vec![0..0; curve.runs.len()];
    for (i, run) in curve.runs.iter().enumerate() {
        if !kept[i] {
            continue;
        }
        let rings = reaching(curve.run_points(run), fit.min_radius, i == 0);
        if rings.is_empty() {
            continue;
        }
        let start = out.len();
        for (a, b, radius, excess) in segments(rings, fit.segment_error) {
            max_fit_error = Some(max_fit_error.map_or(excess, |m| m.max(excess)));
            let parent = match out.len() > start {
                true => (out.len() - 1) as u32,
                false => u32::MAX,
            };
            out.push(Capsule {
                a,
                b,
                radius,
                run: i as u32,
                parent,
                order: order[i],
            });
        }
        spans[i] = start..out.len();
    }
    for (i, run) in curve.runs.iter().enumerate() {
        let Some(first) = spans[i].clone().next() else {
            continue;
        };
        let mut up = kept_ancestor(curve, &kept, run.parent);
        while up != u32::MAX && spans[up as usize].is_empty() {
            up = kept_ancestor(curve, &kept, curve.runs[up as usize].parent);
        }
        if up == u32::MAX {
            continue;
        }
        let pivot = out[first].a;
        let nearest = spans[up as usize].clone().min_by(|&x, &y| {
            let d = |c: usize| off_segment(pivot, out[c].a, out[c].b);
            d(x).total_cmp(&d(y))
        });
        out[first].parent = nearest.map_or(u32::MAX, |c| c as u32);
    }
    Ok(FitResult {
        capsules: out,
        max_fit_error,
    })
}

/// The rings a run's capsules cover: from its first ring that reaches
/// `min_radius` to the next that falls below it, one ring standing as a
/// sphere. The widest run with none reaching it keeps its first two.
fn reaching(points: &[CurvePoint], min_radius: f64, widest: bool) -> &[CurvePoint] {
    let Some(from) = points.iter().position(|p| p.radius >= min_radius) else {
        return &points[..points.len().min(if widest { 2 } else { 0 })];
    };
    let rest = &points[from..];
    &rest[..rest.iter().take_while(|p| p.radius >= min_radius).count()]
}

/// The greedy chain of capsules along `points`: each extended ring by ring
/// while it stays within `error` of the thinnest ring it covers, paired with
/// its measured radial excess (`radius - thinnest`).
fn segments(points: &[CurvePoint], error: f64) -> Vec<(Vec3, Vec3, f64, f64)> {
    if points.len() == 1 {
        let p = points[0];
        return vec![(p.centre, p.centre, p.radius, 0.0)];
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i + 1 < points.len() {
        let initial = &points[i..=i + 1];
        let initial_radius = covering(initial);
        let initial_thinnest = initial.iter().map(|p| p.radius).fold(f64::MAX, f64::min);
        let initial_excess = if initial_radius > initial_thinnest {
            initial_radius - initial_thinnest
        } else {
            0.0
        };
        let mut end = (i + 1, initial_radius, initial_excess);
        for k in i + 2..points.len() {
            let covered = &points[i..=k];
            let radius = covering(covered);
            let thinnest = covered.iter().map(|p| p.radius).fold(f64::MAX, f64::min);
            let excess = if radius > thinnest {
                radius - thinnest
            } else {
                0.0
            };
            if radius - thinnest > error {
                break;
            }
            end = (k, radius, excess);
        }
        out.push((points[i].centre, points[end.0].centre, end.1, end.2));
        i = end.0;
    }
    out
}

/// The least radius about the segment between the first and last ring's
/// centres that holds every ring of `covered`.
fn covering(covered: &[CurvePoint]) -> f64 {
    let (a, b) = (covered[0].centre, covered[covered.len() - 1].centre);
    covered
        .iter()
        .map(|p| off_segment(p.centre, a, b) + p.radius)
        .fold(0.0, f64::max)
}

/// The distance from `p` to the segment `a` to `b`.
pub fn off_segment(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let ab = b - a;
    let len2 = ab.length_squared();
    let t = match len2 > 0.0 {
        true => ((p - a).dot(ab) / len2).clamp(0.0, 1.0),
        false => 0.0,
    };
    p.distance(a + ab * t)
}

#[cfg(test)]
mod tests;
