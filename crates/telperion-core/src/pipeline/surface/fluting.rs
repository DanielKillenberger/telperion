//! Organic multi-scale vascular cambial fluting and natural helical spiral grain.
//!
//! Shared identically across CPU surface sweep (`build.rs`), CPU curve
//! tessellation (`curve/tessellate.rs`), Hero GPU curve shaders
//! (`curve_walk.wgsl`, `curve_emit.wgsl`), and batched Forest GPU curve
//! shaders (`forest_curve.wgsl`).
use super::SurfaceParams;
use crate::math::Transcendental;
use std::f64::consts::TAU;

/// Maximum radial amplitude of organic cambial fluting at `cambial_fluting = 1.0`.
pub(crate) const MAX_FLUTE_AMP: f64 = 0.36;

/// Maximum full helical turns over tree height at `|spiral_grain| = 1.0`.
pub(crate) const MAX_SPIRAL_TURNS: f64 = 2.0;

/// Developmental thickening onset radius (m): slender branches and twigs at or
/// below `0.06 m` (12 cm diameter) receive zero cambial fluting.
pub(crate) const CAMBIAL_R_LO: f64 = 0.06;

/// Full developmental fluting radius (m): mature trunks and heavy lower
/// scaffolds at or above `0.24 m` (48 cm diameter) express full cambial sinew.
pub(crate) const CAMBIAL_R_HI: f64 = 0.24;

/// Internal material-driven bark furrow harmonic count when cambial fluting is
/// dormant (`cambial_fluting == 0.0` and `furrow_depth > 0.0`).
pub(crate) const FURROW_LOBES: f64 = 5.0;

/// Radius fade range (m) for internal material bark-furrow relief.
pub(crate) const FURROW_R_LO: f64 = 0.028;
pub(crate) const FURROW_R_HI: f64 = 0.115;

/// Angular sampling weight for a narrow crest (concentration through 40)
/// and its broader bed. Both terms share a denominator across all outlets.
const STRAND_CURVATURE: f64 = 60.0;
const SPIRAL_SAMPLING: f64 = 9.0;

/// Base sampling rate for axial variation between the two strand anchors.
pub(crate) const AXIAL_SAMPLING: f64 = 4.5;

/// Minimum CPU ring sides when organic cambial fluting is active.
pub(crate) const CAMBIAL_MIN_SIDES: u32 = 36;

/// Minimum CPU ring sides for grown trees (matches the legacy 5-ridge bark-furrow floor).
pub(crate) const GROWN_MIN_SIDES: u32 = 20;

/// Internal non-wire surface state carried from `Inputs::grown` into the sweep
/// and curve without polluting `SurfaceParams`.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) struct SurfaceExtra {
    /// Material-driven bark-furrow cross-section depth (`0.0..=0.072`),
    /// computed in `Inputs::grown` from `family.material`.
    pub(crate) furrow_depth: f64,
    /// The bark relief the mesh carries: `[young_furrow_gated, mature_furrow_gated,
    /// mature_radius, mature_span, upper_bark_height, upper_bark_span, ridge_scale]`,
    /// all zero for smooth or papery bark and where there is no wood.
    pub(crate) bark_relief: [f32; 7],
    /// The radius below which this bark shows a young shoot's colour, none at
    /// zero: only such a bark asks which wood is dead.
    pub(crate) shoot_radius: f64,
    /// Seed metadata included in the bit identity of dormant meshes.
    pub(crate) seed: u32,
    /// Minimum CPU ring side floor (`GROWN_MIN_SIDES` for grown pipelines, `0` for direct `build`).
    pub(crate) min_sides: u32,
    /// Optional upper bound on CPU wood ring sides (from `Request::wood_radial_cap`).
    pub(crate) max_sides: Option<u32>,
    /// The rows each vertex's bark ages are read from, where a caller wants
    /// them (`Request::bark_ages`).
    pub(crate) ages: Option<super::BarkAges>,
}

/// Developmental radial attenuation weight `w ∈ [0, 1]` and its radial
/// derivative `dw/dr` (`1/m`). Strictly `0.0` on slender branches (`r <= 0.06 m`)
/// and slender surface roots (`r <= 0.10 m`), relaxing gently to a subtle
/// `0.35×` organic gnarl on thick exposed root shoulders (`r > 0.10 m`).
#[inline]
pub(crate) fn cambial_weight_and_deriv(radius: f64, is_root: bool) -> (f64, f64) {
    if is_root {
        const ROOT_LO: f64 = 0.10;
        const ROOT_HI: f64 = 0.24;
        const ROOT_MAX: f64 = 0.35;
        if radius <= ROOT_LO {
            return (0.0, 0.0);
        }
        if radius >= ROOT_HI {
            return (ROOT_MAX, 0.0);
        }
        let span = ROOT_HI - ROOT_LO;
        let t = (radius - ROOT_LO) / span;
        let w = ROOT_MAX * t * t * (3.0 - 2.0 * t);
        let dw_dr = ROOT_MAX * 6.0 * t * (1.0 - t) / span;
        return (w, dw_dr);
    }
    if radius <= CAMBIAL_R_LO {
        return (0.0, 0.0);
    }
    if radius >= CAMBIAL_R_HI {
        return (1.0, 0.0);
    }
    let span = CAMBIAL_R_HI - CAMBIAL_R_LO;
    let t = (radius - CAMBIAL_R_LO) / span;
    let w = t * t * (3.0 - 2.0 * t);
    let dw_dr = 6.0 * t * (1.0 - t) / span;
    (w, dw_dr)
}

/// Developmental weight alone (`w ∈ [0, 1]`).
#[inline]
pub(crate) fn cambial_weight(radius: f64, is_root: bool) -> f64 {
    cambial_weight_and_deriv(radius, is_root).0
}

/// Internal bark-furrow radial attenuation (`r ∈ [0.028, 0.115] m`) and its
/// radial derivative `dw/dr` (`1/m`).
#[inline]
pub(crate) fn furrow_weight_and_deriv(radius: f64) -> (f64, f64) {
    if radius <= FURROW_R_LO {
        return (0.0, 0.0);
    }
    if radius >= FURROW_R_HI {
        return (1.0, 0.0);
    }
    let span = FURROW_R_HI - FURROW_R_LO;
    let t = (radius - FURROW_R_LO) / span;
    let w = t * t * (3.0 - 2.0 * t);
    let dw_dr = 6.0 * t * (1.0 - t) / span;
    (w, dw_dr)
}

/// Internal bark-furrow radial attenuation (`r ∈ [0.028, 0.115] m`).
#[inline]
pub(crate) fn furrow_weight(radius: f64) -> f64 {
    crate::math::smoothstep(FURROW_R_LO, FURROW_R_HI, radius)
}

/// Helical spiral grain phase `psi(along)` in radians and axial derivative `d(psi)/ds`.
#[inline]
pub(crate) fn spiral_phase(spiral_grain: f64, along: f64, height: f64) -> (f64, f64) {
    if spiral_grain == 0.0 || height <= 0.0 {
        return (0.0, 0.0);
    }
    let d_psi_ds = TAU * MAX_SPIRAL_TURNS * spiral_grain / height;
    (d_psi_ds * along, d_psi_ds)
}

/// Bark texture angle coordinate shifted coherently with helical spiral grain.
/// Bit-identical to `angle` when `spiral_grain == 0.0` or on surface roots.
#[inline]
pub(crate) fn grain_angle(
    spiral_grain: f64,
    along: f64,
    height: f64,
    angle: f64,
    is_root: bool,
) -> f64 {
    if spiral_grain == 0.0 || is_root || height <= 0.0 {
        return angle;
    }
    angle + spiral_phase(spiral_grain, along, height).0
}

/// Effective cambial and faded-furrow depth bounds `(cambial_depth, furrow_depth)`.
#[inline]
pub(crate) fn component_depths(cambial_fluting: f64, furrow_depth: f64) -> (f64, f64) {
    let cambial = if cambial_fluting > 0.0 {
        MAX_FLUTE_AMP * cambial_fluting
    } else {
        0.0
    };
    let furrow = furrow_depth.abs() * (1.0 - cambial_fluting).max(0.0);
    (cambial, furrow)
}

/// Maximum radial protrusion/trough fraction for bounds, fork sockets, and leaf seating.
#[inline]
pub(crate) fn max_flute_depth(cambial_fluting: f64, furrow_depth: f64) -> f64 {
    let (cambial, furrow) = component_depths(cambial_fluting, furrow_depth);
    cambial + furrow
}

/// Maximum effective depth used for `foliage::plan::seating`, `samples::branch_run`,
/// and `stool::column_shift_for_bearer`.
#[inline]
pub(crate) fn skin_depth(params: &SurfaceParams, furrow_depth: f64) -> f64 {
    max_flute_depth(params.cambial_fluting, furrow_depth)
}

/// Maximum CPU ring sides used by grown-tree CPU sweeps for `params`.
#[inline]
pub(crate) fn grown_segments(params: &SurfaceParams) -> usize {
    let floor = if params.cambial_fluting > 0.0 {
        CAMBIAL_MIN_SIDES
    } else {
        GROWN_MIN_SIDES
    };
    params.radial_segments.max(floor) as usize
}

/// Maximum CPU ring sides for a sweep.
#[inline]
pub(crate) fn ring_segments(params: &SurfaceParams, extra: SurfaceExtra) -> usize {
    let base = params.radial_segments.max(extra.min_sides);
    let sides = if params.cambial_fluting > 0.0 {
        base.max(CAMBIAL_MIN_SIDES)
    } else if extra.furrow_depth > 0.0 {
        base.max(GROWN_MIN_SIDES)
    } else {
        base
    };
    extra.max_sides.map_or(sides, |cap| sides.min(cap)) as usize
}

/// Effective angular curvature multiplier (`bend`) for a ring at `radius`.
#[inline]
pub(crate) fn ring_depth_and_bend(
    cambial_fluting: f64,
    furrow_depth: f64,
    radius: f64,
    is_root: bool,
) -> (f64, f64) {
    let (c_max, f_max) = component_depths(cambial_fluting, furrow_depth);
    let c = if c_max > 0.0 {
        c_max * cambial_weight(radius, is_root)
    } else {
        0.0
    };
    let f = if f_max > 0.0 {
        f_max * furrow_weight(radius)
    } else {
        0.0
    };
    let depth = c + f;
    if depth == 0.0 {
        return (0.0, 1.0);
    }
    let nf = FURROW_LOBES + 1.0;
    let bend = (1.0 + c * STRAND_CURVATURE + f * nf * nf) / (1.0 + depth);
    (depth, bend)
}

/// Effective axial phase rate (rad/m) and max depth for `Curve::twisting` and
/// `Curve::outline` / `ladder`.
#[inline]
pub(crate) fn twisting_bounds(
    cambial_fluting: f64,
    spiral_grain: f64,
    furrow_depth: f64,
    height: f64,
) -> (f64, f64) {
    let inv_h = if height > 0.0 { 1.0 / height } else { 0.0 };
    let (c_max, f_max) = component_depths(cambial_fluting, furrow_depth);
    let depth = c_max + f_max;
    if c_max > 0.0 {
        let spiral_rate = SPIRAL_SAMPLING * TAU * MAX_SPIRAL_TURNS * spiral_grain.abs() * inv_h;
        let organic_rate = AXIAL_SAMPLING * inv_h;
        return (spiral_rate + organic_rate, depth);
    }
    if f_max > 0.0 {
        let rate = FURROW_LOBES * TAU * MAX_SPIRAL_TURNS * spiral_grain.abs() * inv_h;
        return (rate, depth);
    }
    (0.0, 0.0)
}

/// Evaluate cross-section profile multiplier and its exact analytical
/// derivatives `(profile, d_profile_dtheta, d_profile_ds)`.
///
/// Blends continuously from internal material bark-furrow relief at
/// `cambial_fluting == 0.0` (bit-identical when `spiral_grain == 0.0`) into
/// anatomical musclewood fluting attenuated by
/// `cambial_weight(radius, is_root)`.
#[cfg(feature = "geometry")]
#[allow(clippy::too_many_arguments)]
#[inline]
pub(crate) fn eval_profile(
    cambial_fluting: f64,
    spiral_grain: f64,
    furrow_depth: f64,
    sites: &[super::CambialSite],
    height: f64,
    radius: f64,
    along: f64,
    slope: f64,
    angle: f64,
    is_root: bool,
) -> (f64, f64, f64) {
    contact_profile(
        None,
        cambial_fluting,
        spiral_grain,
        furrow_depth,
        sites,
        height,
        radius,
        along,
        slope,
        angle,
        is_root,
    )
}

#[allow(clippy::too_many_arguments)]
#[cfg(feature = "geometry")]
pub(crate) fn contact_profile(
    signal: Option<(crate::math::Vec3, crate::math::Vec3)>,
    cambial_fluting: f64,
    spiral_grain: f64,
    furrow_depth: f64,
    sites: &[super::CambialSite],
    height: f64,
    radius: f64,
    along: f64,
    slope: f64,
    angle: f64,
    is_root: bool,
) -> (f64, f64, f64) {
    let mut profile = 1.0;
    let mut d_profile_dtheta = 0.0;
    let mut d_profile_ds = 0.0;
    if cambial_fluting > 0.0 {
        let (w, dw_dr) = cambial_weight_and_deriv(radius, is_root);
        if w != 0.0 || dw_dr != 0.0 {
            let rate = spiral_phase(spiral_grain, along, height).1;
            let g = super::vascular::transfer(
                super::vascular::profile(sites, along, angle, rate),
                signal,
            );
            let amp = MAX_FLUTE_AMP * cambial_fluting;
            profile += amp * w * g.x;
            d_profile_dtheta += amp * w * g.y;
            d_profile_ds += amp * (dw_dr * slope * g.x + w * g.z);
        }
    }
    if furrow_depth != 0.0 && cambial_fluting < 1.0 {
        let f_scale = (1.0 - cambial_fluting).max(0.0);
        let (fw, dfw_dr) = if cambial_fluting > 0.0 || spiral_grain != 0.0 {
            furrow_weight_and_deriv(radius)
        } else {
            (furrow_weight(radius), 0.0)
        };
        let depth = furrow_depth * f_scale * fw;
        let dd_ds = furrow_depth * f_scale * dfw_dr * slope;
        if depth != 0.0 || dd_ds != 0.0 {
            let (psi, d_psi_ds) = spiral_phase(spiral_grain, along, height);
            let a = FURROW_LOBES * (angle + psi);
            let (s_a, c_a) = a.sin_cos_fixed();
            let d_th = -depth * FURROW_LOBES * s_a;
            profile += depth * c_a;
            d_profile_dtheta += d_th;
            d_profile_ds += dd_ds * c_a + d_th * d_psi_ds;
        }
    }
    (profile, d_profile_dtheta, d_profile_ds)
}
