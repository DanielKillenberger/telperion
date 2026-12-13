//! Shaped runs: a run the tree keeps a section for is swept on the rings of
//! its cell rather than on round ones. A tree that shapes no run never reaches
//! past the first check here, so its sweep is the one it always was.
use super::{
    paths::{Paths, Run},
    Sample,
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

/// Ease in above the forest's fine shoot range. All lengths are metres.
pub(super) fn fluting(radius: f64, depth: f64) -> f64 {
    // Keep deliberately deep, authored sections on fine runs too.
    let authored = crate::math::smoothstep(0.075, 0.15, depth);
    authored + (1.0 - authored) * crate::math::smoothstep(0.028, 0.115, radius)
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
