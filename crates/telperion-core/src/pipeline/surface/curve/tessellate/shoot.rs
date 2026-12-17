//! Topological metadata shared by the two uploads. References are one-based
//! point offsets. Bit 31 marks a living end, never a cluster boundary.
use super::{plan::hermite, tangent, Curve, CurvePoint, Ring, Vec3};
use crate::math::{smoothstep, Transcendental};

pub(super) const TIP: u32 = 1 << 31;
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
                continue;
            }
            if r.largest_radius > 0.025 || b.root || b.section.is_some() || cap < bearer[0].along {
                continue;
            }
            let j = bearer
                .partition_point(|p| p.along < cap)
                .clamp(1, bearer.len() - 1);
            links[i] = b.first + j as u32;
        }
        for ((link, connected), run) in links.iter_mut().zip(continues).zip(&self.runs) {
            // A thick leader can end in a fine bud. Standalone
            // reference curves have no biological termination to infer.
            if !connected
                && !run.root
                && run.section.is_none()
                && run.count >= 2
                && (run.trunk || run.parent != u32::MAX)
                && self.run_points(run).last().unwrap().radius <= 0.025
            {
                *link |= TIP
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
            * smoothstep(step, 2. * step, len - x);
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
        let w = self.weight * (1. - smoothstep(0., 1., h.abs()));
        if w <= 0. {
            return (pos, n);
        }
        let turn = load * around.y * radial.y * oval * oval + angle / profile;
        let wall = (radial - around * turn - axis * (b.radius * oval * axial)).normalized();
        let shoulder = n - wall * n.dot(wall);
        (
            pos + shoulder * (0.20 * p.radius * w) - wall * (0.7 * h * p.radius * w),
            n.lerp(wall, w).normalized(),
        )
    }
}

// A tapered bud terminating at the actual seat, including when the
// last source span is shorter than a diameter.
pub(super) fn crown(rings: &mut Vec<Ring>, rho: f64) {
    if rho <= 2. || rings.len() < 2 || !rings[rings.len() - 2].tube {
        return;
    }
    let end = rings.pop().unwrap();
    let p = end.point;
    let len = (3.0 * p.radius).min(0.6 * p.centre.distance(rings.last().unwrap().point.centre))
        * smoothstep(2., 4., rho);
    if len < 1e-8 {
        rings.push(end);
        return;
    }
    let bands = (1.5 * rho.sqrt()).ceil().min(32.) as usize;
    for k in 0..bands {
        let (s, c) = (std::f64::consts::FRAC_PI_2 * k as f64 / bands as f64).sin_cos_fixed();
        let back = len * (1. - s);
        let mut ring = end;
        ring.point.centre = p.centre - tangent(&p) * back;
        ring.point.along -= back;
        let taper = 0.72 * c * c;
        ring.point.radius *= c * (0.28 + taper);
        ring.slope = -p.radius * s * (0.28 + 3.0 * taper) / (len * c);
        if k + 1 == bands {
            ring.pole = back;
        }
        rings.push(ring);
    }
}
