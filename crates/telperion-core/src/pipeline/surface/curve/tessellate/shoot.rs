//! Topological metadata shared by the two uploads. References are one-based
//! point offsets. Bit 31 marks a living end. Bit 30 marks a reversed
//! continuation. GPU point addresses need at most 29 bits (8 words each).
use super::super::super::twig_joint::{self, Joints, Shoot, LONGEST};
use super::{plan::hermite, tangent, Curve, CurvePoint, Ring, Vec3};
use crate::math::{smoothstep, Transcendental};

pub(super) const REVERSE: u32 = 1 << 30;
pub(super) const TIP: u32 = 1 << 31;
/// An end a cut left: a flat face. No free end is also a reversal.
pub(super) const FACE: u32 = TIP | REVERSE;
impl Curve {
    /// A parent span and end status per run, before view simplification.
    pub fn shoot_links(&self) -> Vec<u32> {
        let mut links = vec![0; self.runs.len()];
        let mut continues = vec![false; self.runs.len()];
        for (i, r) in self.runs.iter().enumerate() {
            let Some(b) = self.runs.get(r.parent as usize) else {
                continue;
            };
            if r.count < 2
                || b.count < 2
                || b.first == r.first
                || r.root
                || r.trunk
                || r.section.is_some()
                || r.dead
            {
                continue;
            }
            let cap = self.run_points(r)[0].along;
            let bearer = self.run_points(b);
            let end = bearer.last().unwrap().along;
            if cap as f32 >= end as f32 {
                // A continuation bends away from the last ring. The
                // infinite extension of its bearer has no wall to weld.
                continues[r.parent as usize] = true;
                // Reserve the outward dome for a child starting more than
                // one cap depth (15% of 1.8 radii) beyond the seat. A
                // shallow crossing otherwise puts a lip on the next axis.
                let tip = bearer.last().unwrap();
                if !b.root
                    && b.section.is_none()
                    && b.largest_radius <= 0.025
                    && (self.run_points(r)[0].centre - tip.centre).dot(tangent(tip))
                        > 0.27 * tip.radius
                {
                    links[r.parent as usize] |= REVERSE;
                }
                continue;
            }
            if r.largest_radius > 0.025 || b.root || b.section.is_some() || cap < bearer[0].along {
                continue;
            }
            let j = bearer
                .partition_point(|p| p.along < cap)
                .clamp(1, bearer.len() - 1);
            links[i] |= b.first + j as u32;
        }
        for ((link, connected), run) in links.iter_mut().zip(continues).zip(&self.runs) {
            // A thick leader can end in a fine bud. Standalone
            // reference curves have no biological termination to infer.
            // A cut shows its face beside a shoot that stands on it.
            if (run.cut || !connected)
                && !run.root
                && run.section.is_none()
                && !run.dead
                && run.count >= 2
                && (run.trunk || run.parent != u32::MAX || run.independent_stem())
                && self.run_points(run).last().unwrap().radius <= 0.025
            {
                *link |= if run.cut { FACE } else { TIP };
            }
        }
        links
    }
}

pub(super) fn taper(a: &CurvePoint, b: &CurvePoint, sa: f64, sb: f64, t: f64) -> (CurvePoint, f64) {
    let mut p = hermite(a, b, t);
    let ds = (b.along - a.along).max(1e-9);
    let dr = b.radius - a.radius;
    if dr.abs() < 1e-9 {
        return (p, 0.);
    }
    let d = dr / ds;
    let x = (sa / d).clamp(0., 2.);
    let y = (sb / d).clamp(0., 2.);
    let c = 3. - 2. * x - y;
    let h = x + y - 2.;
    p.radius = a.radius + dr * t * (x + t * (c + t * h));
    (p, d * (x + t * (2. * c + t * 3. * h)))
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Socket {
    pub parent: CurvePoint,
    pub weight: f64,
    pub at: f64,
    pub step: f64,
}
impl Socket {
    pub fn new(a: &CurvePoint, b: &CurvePoint, lo: &CurvePoint, hi: &CurvePoint, rho: f64) -> Self {
        let t = ((a.along - lo.along) / (hi.along - lo.along).max(1e-9)).clamp(0., 1.);
        let parent = if t == 1. { *hi } else { hermite(lo, hi, t) };
        let axis = tangent(&parent);
        let planar = |v: Vec3| v - axis * v.dot(axis);
        let dir = planar(tangent(a));
        let sin = dir.length().max(1e-6);
        let delta = planar(a.centre - parent.centre);
        let u = dir / sin;
        let f = delta.dot(u);
        let x = ((parent.radius.powi(2) - delta.length_squared() + f * f)
            .max(0.)
            .sqrt()
            - f)
            / sin;
        let len = b.centre.distance(a.centre).max(1e-8);
        let step = a.radius / sin;
        let weight = smoothstep(2., 5., rho)
            * smoothstep(0.16, 0.48, sin)
            * (1. - smoothstep(0.018, 0.025, a.radius))
            * smoothstep(0., step, x)
            * smoothstep(3.2 * step, 4.2 * step, len - x);
        Self {
            parent,
            weight,
            at: x / len,
            step: step / len,
        }
    }
    pub fn weld(&self, p: &CurvePoint, pos: Vec3, n: Vec3, curve: &Curve) -> (Vec3, Vec3) {
        let b = &self.parent;
        let d = pos - b.centre;
        let axis = tangent(b);
        let v = d - axis * d.dot(axis);
        let len = v.length();
        if len < 1e-8 {
            return (pos, n);
        }
        let radial = v / len;
        let around = axis.cross(radial);
        let load = super::super::super::section::oval_load(b.radius, curve.furrow_depth);
        let oval = 1. / (1. + load * around.y * around.y).sqrt();
        let theta = radial.dot(b.binormal).atan2_fixed(radial.dot(b.normal));
        let (profile, angle, axial) = super::super::super::fluting::contact_profile(
            None,
            curve.cambial_fluting,
            curve.spiral_grain,
            curve.furrow_depth,
            &[],
            curve.height,
            b.radius,
            b.along + d.dot(axis),
            0.,
            theta,
            false,
        );
        let h = (len - b.radius * profile * oval) / p.radius.max(1e-9);
        let w = self.weight * (1. - smoothstep(0., 1.8, h.abs()));
        if w <= 0. {
            return (pos, n);
        }
        let turn = load * around.y * radial.y * oval * oval + angle / profile;
        let wall = (radial - around * turn - axis * (b.radius * oval * axial)).normalized();
        let shoulder = n - wall * n.dot(wall);
        (
            pos + shoulder * (0.40 * p.radius * w) - wall * (0.7 * h * p.radius * w),
            n.lerp(wall, w).normalized(),
        )
    }
}

// Reserve space inside the span. A negative sign selects the rounded
// shoulder of a continuation. Detail controls sampling, never aspect.
pub(super) fn length(a: &CurvePoint, b: &CurvePoint, bud: bool, start: f64) -> f64 {
    let clear = 0.6 * a.centre.distance(b.centre) * (1. - start).max(0.);
    if bud {
        (6. * b.radius).min(clear)
    } else {
        -(1.8 * b.radius).min(clear)
    }
}

pub(super) fn crown(
    rings: &mut Vec<Ring>,
    a: &CurvePoint,
    sa: f64,
    tapered: bool,
    rho: f64,
    len: f64,
    reverse: bool,
) {
    if len.abs() < 1e-8 || rings.len() < 2 || !rings[rings.len() - 2].tube {
        return;
    }
    let end = rings.pop().unwrap();
    let p = end.point;
    let bud = len > 0.;
    let len = len.abs();
    let bands = if bud {
        (3. * rho.sqrt()).ceil().clamp(9., 32.) as usize
    } else {
        (1.5 * rho.sqrt()).ceil().clamp(6., 32.) as usize
    };
    let split = bands / 3;
    // Short spans lose the constriction rather than squashing a full bud.
    let gain = smoothstep(2., 5., len / p.radius);
    let width = if bud { 1. + 0.08 * gain } else { 0.70 };
    let cap = if bud { 1. - 0.7 * gain } else { 0.15 };
    for k in 0..bands {
        let mut ring = end;
        let (back, factor, slope) = if reverse {
            let u = k as f64 / bands as f64;
            let (s, c) = (std::f64::consts::FRAC_PI_2 * u).sin_cos_fixed();
            (-len * s, c, -s / (len * c))
        } else if k < 2 * split && cap < 1. {
            let (u, x, span, base, dr) = if !bud {
                (k as f64 / (2 * split) as f64, 0., 0.85, 1., -0.30)
            } else if k < split {
                (k as f64 / split as f64, 0., 0.4 * gain, 1., -0.26 * gain)
            } else {
                (
                    (k - split) as f64 / split as f64,
                    0.4 * gain,
                    0.3 * gain,
                    1. - 0.26 * gain,
                    0.34 * gain,
                )
            };
            (
                len * (1. - x - span * u),
                base + dr * u * u * (3. - 2. * u),
                dr * 6. * u * (1. - u) / (len * span),
            )
        } else {
            let first = if cap < 1. { 2 * split } else { 0 };
            let u = (k - first) as f64 / (bands - first) as f64;
            let (s, c) = (std::f64::consts::FRAC_PI_2 * u).sin_cos_fixed();
            let height = cap * len;
            (height * (1. - s), width * c, -width * s / (height * c))
        };
        // Keep the neck on the shaft's curve. The fan's last ring
        // uses the terminal frame so adding back its offset lands
        // exactly on the leaf seat.
        if !reverse && k + 1 < bands {
            let span = a.centre.distance(p.centre);
            let t = 1. - back / span;
            let (base, dr) = if tapered {
                taper(a, &p, sa, end.slope, t)
            } else {
                (hermite(a, &p, t), sa + (end.slope - sa) * t)
            };
            ring.point = base;
            ring.slope = dr * factor + base.radius * slope * span / (p.along - a.along).max(1e-9);
        } else {
            ring.point.centre = p.centre - tangent(&p) * back;
            ring.point.along -= back;
            ring.slope = p.radius * slope;
        }
        ring.point.radius *= factor;
        if k + 1 == bands {
            ring.pole = if reverse { len + back } else { back };
        }
        rings.push(ring);
    }
}
// The available length excludes the contact patch and terminal neck.
// Each retained station has zero offset and zero derivative.
pub(super) fn strength(a: &CurvePoint, b: &CurvePoint, rho: f64) -> f64 {
    let r = a.radius.max(b.radius);
    if r >= 0.018 || rho <= 2. {
        return 0.;
    }
    a.radius.min(b.radius) * smoothstep(2., 16., rho) * (1. - smoothstep(0.014, 0.018, r))
}

// Bound the second derivative of 16 t²(1-t)² (32), its first derivative
// (3.08), and the lobes. Short windows attenuate
// quadratically to cover the cost of compressing the envelope.
pub(super) fn sag(a: &CurvePoint, b: &CurvePoint, rho: f64) -> f64 {
    let x = 125. * (b.along - a.along).abs();
    strength(a, b, rho) * (31. + 0.2 * x + 0.004 * x * x)
}

pub(super) fn shape(
    a: &CurvePoint,
    b: &CurvePoint,
    t: f64,
    start: f64,
    end: f64,
    amp: f64,
    r: &mut Ring,
) {
    if amp <= 0. || t <= start || t >= end {
        return;
    }
    let p = &mut r.point;
    let ds = (b.along - a.along).max(1e-9);
    let span = end - start;
    let u = (t - start) / span;
    let x = 4. * u * (1. - u);
    let gain = amp * (1. / (span * span)).min(4.) * smoothstep(0., 5. * amp, span * ds);
    let w = gain * span * span * x * x;
    let dw = gain * span * 8. * x * (1. - 2. * u) / ds;
    let (s, c) = (a.along * 53.).sin_cos_fixed();
    let lateral = a.normal * c + a.binormal * s;
    p.centre += lateral * (0.19 * w);
    let axis = (tangent(p) + lateral * (0.19 * dw)).normalized();
    p.normal = (p.normal - axis * p.normal.dot(axis)).normalized();
    p.binormal = axis.cross(p.normal);
    r.form = [w, dw];
}

/// Which of the places of a joint's rings a shoot takes whose radius is `rho`
/// errors: each so-manieth.
fn every(rho: f64) -> usize {
    1 + usize::from(rho <= twig_joint::FINE)
}

/// The rings each joint takes there.
pub(super) fn rings(rho: f64) -> u64 {
    twig_joint::MARKS.len().div_ceil(every(rho)) as u64
}

/// The joints of one shoot, and the stretch of a span, in metres along the
/// wood, on which they show.
#[derive(Clone, Copy)]
pub(super) struct Marked {
    pub law: Joints,
    pub shoot: Shoot,
    pub from: f64,
    pub to: f64,
}

impl Marked {
    /// The place `along` the wood as the card has it, a 32-bit float. By it
    /// both cut the same rings.
    pub fn held(along: f64) -> f64 {
        f64::from(along as f32)
    }

    /// The rings the near mesh is given so that each joint shows its own, on a
    /// span whose thicker end is `rho` errors in radius.
    pub fn marks(self, a: &CurvePoint, b: &CurvePoint, rho: f64) -> Vec<f64> {
        let [start, end] = [a.along, b.along].map(Self::held);
        let ds = (end - start).max(1e-9);
        let (from, to) = (self.from.max(start - LONGEST), self.to.min(end + LONGEST));
        let mut marks = Vec::new();
        self.law.between(self.shoot, from, to, &mut |joint| {
            let share = ((joint.at - start) / ds).clamp(0., 1.);
            let radius = a.radius + (b.radius - a.radius) * share;
            if joint.shows(radius) {
                let half = joint.half(radius);
                let places = twig_joint::MARKS.iter().step_by(every(rho));
                marks.extend(places.map(|mark| (joint.at + mark * half - start) / ds));
            }
        });
        marks
    }

    /// Raises the mark of the joint next to `r`, as far as its pixels show it.
    /// A leaf's scar stands on one side, which is a ring wider by half its
    /// height and moved by as much. The ring stays level: tilted with the scar's
    /// flank it would run through the next one.
    pub fn raise(self, r: &mut Ring, rho: f64) {
        let p = &mut r.point;
        let (from, to) = (p.along - LONGEST, p.along + LONGEST);
        let off = |j: &twig_joint::Joint| (j.at - p.along).abs();
        let mut near = None;
        self.law.between(self.shoot, from, to, &mut |joint| {
            if near.is_none_or(|last| off(&joint) < off(&last)) {
                near = Some(joint);
            }
        });
        let Some(joint) = near else {
            return;
        };
        let half = joint.half(p.radius);
        if joint.at - half < self.from || joint.at + half > self.to {
            return;
        }
        let shown = smoothstep(2., 8., rho);
        let rise = joint.rise(&self.law, p.radius, p.along).map(|v| v * shown);
        let around = if joint.ring { 1. } else { self.law.paired };
        let [all, one] = [0.5 + 0.5 * around, 0.5 - 0.5 * around];
        p.radius += all * rise[0];
        r.slope += all * rise[1];
        let (sin, cos) = joint.side.sin_cos_fixed();
        let side = p.normal * cos + p.binormal * sin;
        p.centre += side * (one * rise[0]);
        r.lean = [cos, sin].map(|v| v * one * rise[1]);
    }
}

/// How fast a ring moves out at `angle` along the shoot, where its outline
/// turns by `turn`.
pub(super) fn leaning(r: &Ring, angle: f64, turn: f64) -> f64 {
    if r.lean == [0.; 2] {
        return 0.;
    }
    let (s, c) = angle.sin_cos_fixed();
    r.lean[0] * (c + s * turn) + r.lean[1] * (s - c * turn)
}

pub(super) fn vertex(r: &Ring, angle: f64, depth: f64) -> (Vec3, Vec3) {
    let p = &r.point;
    let (s, c) = angle.sin_cos_fixed();
    let radial = p.normal * c + p.binormal * s;
    let around = p.binormal * c - p.normal * s;
    let load = super::super::super::section::oval_load(p.radius, depth);
    let (oval, deriv) = super::super::super::section::oval_with_load(load, radial.y, around.y);
    let (s2, c2) = (2. * angle + 17. * p.along).sin_cos_fixed();
    let (s3, c3) = (3. * angle - 9. * p.along).sin_cos_fixed();
    let [w, dw] = r.form;
    let f = 0.032 * c2 + 0.016 * s3;
    let radius = p.radius + w * f;
    let width = radius * oval;
    let turn = deriv / oval + w * (-0.064 * s2 + 0.048 * c3) / radius;
    let slope = (r.slope + dw * f - w * (0.544 * s2 + 0.144 * c3)) * oval;
    let slope = slope + leaning(r, angle, turn);
    (
        p.centre + radial * width,
        (radial - around * turn - tangent(p) * slope).normalized(),
    )
}
