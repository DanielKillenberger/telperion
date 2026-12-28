//! Shaped runs: a run the tree keeps a section for is swept on the rings of
//! its cell rather than on round ones. A tree that shapes no run never reaches
//! past the first check here, so its sweep is the one it always was.
use super::{
    paths::{Paths, Run},
    samples::{flare, grade},
    Sample, SurfaceParams,
};
use crate::{
    math::Vec3,
    tree::{Section, Tree},
};

/// The section a run is drawn as, if the tree shapes it.
pub(super) fn of<'a>(tree: &'a Tree, paths: &Paths, run: &Run) -> Option<&'a Section> {
    if tree.sections.is_empty() {
        return None;
    }
    tree.section(paths.nodes[run.end - 1])
}

/// The section a run is drawn as on the trunk as it is drawn: the surface
/// widens the wood toward the ground, and a run borne there stands out by what
/// the flare adds under it.
pub(super) fn standing(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    paths: &Paths,
    run: &Run,
) -> Option<Section> {
    let mut section = *of(tree, paths, run)?;
    let node = &tree.nodes[section.node as usize];
    let from = node
        .parent
        .map_or(node.position, |p| tree.nodes[p as usize].position);
    let bearer = tree.nodes[paths.nodes[run.start]].radius;
    // A cane that stands on ground of its own flares from there.
    let first = paths.runs.get(run.parent).map(|r| paths.nodes[r.start + 1]);
    let ground = first.map_or(0., |first| grade(tree, first));
    let flare = flare(tree, height, params);
    section.widen(from, |y| bearer * (flare(y - ground) - 1.));
    Some(section)
}

/// Stand a sampled run's rings on its cell: each centre on the radial at the
/// ring's reach, each radius the ring's extent. Distances along the wood are
/// the run's own, so the bark is laid on a base as on any wood.
pub(super) fn reshape(section: &Section, samples: &mut [Sample]) {
    let count = samples.len();
    for (k, sample) in samples.iter_mut().enumerate() {
        let ring = section.ring(k, count);
        sample.p = section.centre(ring);
        sample.r = section.extent(ring);
    }
}

/// Square a shaped run's frames to its cell: across the stem and along it, so
/// a ring runs round the radial and the outer cap faces out along it.
pub(super) fn square(section: &Section, frame: &mut [(Vec3, Vec3)]) {
    frame.fill((section.across, section.axis));
}

/// Maximum buttress aspect ratio (`1 + max(buttress) = 31` with headroom).
pub(super) const MAX_ROOT_ASPECT: f64 = 32.0;

/// Polar radius and angular derivative of an ellipse with its major axis
/// along gravity projected into the ring. The azimuthal tangent's vertical
/// component is sin(inclination) * sin(angle from that axis), so no choice
/// of axis is needed on an upright stem. Stay inside the curve's bounds.
/// Mirrored in curve_emit and forest_curve.
pub(super) fn oval(radius: f64, depth: f64, radial_y: f64, around_y: f64) -> (f64, f64) {
    oval_with_load(oval_load(radius, depth), radial_y, around_y)
}

pub(super) fn oval_with_load(load: f64, radial_y: f64, around_y: f64) -> (f64, f64) {
    let scale = 1.0 / (1.0 + load * around_y * around_y).sqrt();
    (scale, load * around_y * radial_y * scale * scale * scale)
}

pub(super) fn oval_load(radius: f64, depth: f64) -> f64 {
    0.20 * crate::math::smoothstep(0.014, 0.075, radius)
        + 0.36
            * crate::math::smoothstep(0.0, 0.04, depth)
            * crate::math::smoothstep(0.01, 0.04, radius)
}

/// Oval load for a root-flagged ring whose vertical half-height is `radius` at
/// local elevation `y`: half-width `a = clamp((r - y) / 0.6, r / 32, r)` and
/// load `(r / a)² - 1`. Mirrored in `curve_walk.wgsl`, `curve_emit.wgsl`, and
/// `forest_curve.wgsl`.
pub(crate) fn root_oval_load(radius: f64, y: f64) -> f64 {
    if radius <= 0.0 {
        return 0.0;
    }
    let a = ((radius - y) / 0.6).clamp(radius / MAX_ROOT_ASPECT, radius);
    let ratio = radius / a;
    (ratio * ratio - 1.0).max(0.0)
}

/// 4-point Gauss-Legendre arc integral `∫_0^upper √(a² cos² t + sin² t) dt` on `[0, π/2]`.
#[inline]
fn ellipse_gl4(upper: f64, a2: f64) -> f64 {
    use crate::math::Transcendental;
    const X: [f64; 4] = [
        0.069_431_844_202_973_71,
        0.330_009_478_207_571_87,
        0.669_990_521_792_428_1,
        0.930_568_155_797_026_3,
    ];
    const W: [f64; 4] = [
        0.173_927_422_568_726_92,
        0.326_072_577_431_273_1,
        0.326_072_577_431_273_1,
        0.173_927_422_568_726_92,
    ];
    let mut sum = 0.0;
    for k in 0..4 {
        let (s, c) = (upper * X[k]).sin_cos_fixed();
        sum += W[k] * (a2 * c * c + s * s).sqrt();
    }
    upper * sum
}

/// Arc-length UV re-parameterization for an elliptical surface-root cross-section
/// (`scale(θ) = 1 / √(1 + load · around_y²)`). Returns `(arc_angle, perimeter_radius_scale)`
/// so bark ridges maintain uniform physical width across elliptical root flanks instead of
/// stretching up to `2.6×`. Bit-identical `(angle, 1.0)` when `load * tilt <= 1e-4`.
/// Mirrored in `collar.wgsl`.
#[inline]
pub(crate) fn ellipse_arc_uv(angle: f64, load: f64, normal_y: f64, binormal_y: f64) -> (f64, f64) {
    use crate::math::Transcendental;
    let tilt = normal_y * normal_y + binormal_y * binormal_y;
    let e2 = load * tilt;
    if e2 <= 1e-4 {
        return (angle, 1.0);
    }
    let a2 = 1.0 / (1.0 + e2);
    let a = a2.sqrt();
    let phi_up = binormal_y.atan2_fixed(normal_y);
    let phi = angle - phi_up;
    let (sp, cp) = phi.sin_cos_fixed();
    let u = sp.atan2_fixed(a * cp);
    let half_pi = std::f64::consts::FRAC_PI_2;
    let pi = std::f64::consts::PI;
    let total_q = ellipse_gl4(half_pi, a2);
    let abs_u = u.abs();
    let arc_abs = if abs_u <= half_pi {
        half_pi * (ellipse_gl4(abs_u, a2) / total_q.max(1e-9))
    } else {
        pi - half_pi * (ellipse_gl4((pi - abs_u).max(0.0), a2) / total_q.max(1e-9))
    };
    let arc_phi = if u < 0.0 { -arc_abs } else { arc_abs };
    let perim_scale = (4.0 * total_q) / std::f64::consts::TAU;
    (phi_up + arc_phi, perim_scale)
}
