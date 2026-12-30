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

mod near;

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
    fitted(curve, fit, |_, covers| covers)
}

/// Like `fit`, and where two limbs pass close by each other their capsules are
/// short enough to keep clear of each other as the wood does. A cut can make
/// two bodies of the limbs, and two that start in each other are thrown apart.
pub fn fit_apart(curve: &Curve, fit: Fit) -> Result<Vec<Capsule>> {
    Ok(fitted(curve, fit, near::part)?.capsules)
}

fn fitted(
    curve: &Curve,
    fit: Fit,
    part: impl Fn(&[Limb], Vec<Cover>) -> Vec<Cover>,
) -> Result<FitResult> {
    fit.validate()?;
    let order = orders(curve)?;
    let kept = kept(curve, fit, &order);
    let limb = |(i, run): (usize, &CurveRun)| Limb {
        rings: match kept[i] {
            true => reaching(curve.run_points(run), fit.min_radius, i == 0),
            false => &[],
        },
        bearer: run.parent,
    };
    let limbs: Vec<_> = curve.runs.iter().enumerate().map(limb).collect();
    let along = |i: usize| {
        let spans = segments(limbs[i].rings, fit.segment_error);
        let limbs = &limbs;
        spans.into_iter().map(move |span| Cover::of(limbs, i, span))
    };
    let covers = part(&limbs, (0..limbs.len()).flat_map(along).collect());
    let mut out: Vec<Capsule> = Vec::with_capacity(covers.len());
    let mut max_fit_error: Option<f64> = None;
    let mut spans = vec![0..0; curve.runs.len()];
    for cover in covers {
        let excess = cover.excess(&limbs);
        max_fit_error = Some(max_fit_error.map_or(excess, |m| m.max(excess)));
        let [i, at] = [cover.limb, out.len()];
        let parent = match spans[i].is_empty() {
            true => {
                spans[i] = at..at;
                u32::MAX
            }
            false => at as u32 - 1,
        };
        spans[i].end = at + 1;
        let [a, b] = cover.ends;
        out.push(Capsule {
            a,
            b,
            radius: cover.radius,
            run: i as u32,
            parent,
            order: order[i],
        });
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

/// The rings of a run that its capsules cover, none of one the fit leaves out,
/// and the run it grows on.
struct Limb<'a> {
    rings: &'a [CurvePoint],
    bearer: u32,
}

/// The wood one capsule covers: a limb from one of its rings to another.
struct Cover {
    limb: usize,
    span: [usize; 2],
    ends: [Vec3; 2],
    radius: f64,
}

impl Cover {
    fn of(limbs: &[Limb], limb: usize, span: [usize; 2]) -> Self {
        let rings = &limbs[limb].rings[span[0]..=span[1]];
        Self {
            limb,
            span,
            ends: [rings[0].centre, rings[rings.len() - 1].centre],
            radius: covering(rings),
        }
    }

    /// How far it stands outside the thinnest ring it covers.
    fn excess(&self, limbs: &[Limb]) -> f64 {
        let rings = &limbs[self.limb].rings[self.span[0]..=self.span[1]];
        self.radius - thinnest(rings)
    }
}

/// The greedy chain of capsules along `points`, by the first and the last ring
/// of each: extended ring by ring while it stays within `error` of the thinnest
/// ring it covers. One ring alone is a sphere.
fn segments(points: &[CurvePoint], error: f64) -> Vec<[usize; 2]> {
    if points.len() == 1 {
        return vec![[0, 0]];
    }
    let mut out = Vec::new();
    let mut from = 0;
    while from + 1 < points.len() {
        let fits = |&to: &usize| {
            let covered = &points[from..=to];
            covering(covered) - thinnest(covered) <= error
        };
        let to = (from + 2..points.len()).take_while(fits).last();
        out.push([from, to.unwrap_or(from + 1)]);
        from = out[out.len() - 1][1];
    }
    out
}

fn thinnest(covered: &[CurvePoint]) -> f64 {
    covered.iter().map(|p| p.radius).fold(f64::MAX, f64::min)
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
