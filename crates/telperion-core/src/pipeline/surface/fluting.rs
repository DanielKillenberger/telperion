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

/// Highest angular wavenumber in the organic cambial synthesis.
pub(crate) const MAX_HARMONIC: f64 = 9.0;

/// Musclewood nonlinear profile warp: broad rounded crests, crisply recessed valleys.
/// `g(q) = q - MUSCLE_WARP * (q^2 - MUSCLE_MEAN_SQ)` keeps the ring mean near 0.
const MUSCLE_WARP: f64 = 0.24;
const MUSCLE_MEAN_SQ: f64 = 0.14;

/// Conservative upper bound on `|g(q)|` for `q in [-1, 1]` (`1 + 0.24 * (1 - 0.14) < 1.21`).
pub(crate) const MAX_WARP_MAG: f64 = 1.21;

/// Weighted upper bound on the organic axial drift/swelling frequency (rad / height).
pub(crate) const MAX_AXIAL_DRIFT: f64 = 4.5;

/// Minimum CPU ring sides when organic cambial fluting is active.
pub(crate) const CAMBIAL_MIN_SIDES: u32 = 36;

/// Minimum CPU ring sides for grown trees (matches the legacy 5-ridge bark-furrow floor).
pub(crate) const GROWN_MIN_SIDES: u32 = 20;

const MODES_N: [f64; 4] = [3.0, 5.0, 7.0, 9.0];
const MODES_W0: [f64; 4] = [0.28, 0.32, 0.26, 0.14];
const MODES_OMEGA: [f64; 4] = [3.7, 5.1, 6.8, 8.9];
const MODES_BETA: [f64; 4] = [0.35, 0.42, 0.50, 0.55];
const MODES_NU: [f64; 4] = [2.9, 4.3, 5.7, 7.1];

/// Internal non-wire surface state carried from `Inputs::grown` into the sweep
/// and curve without polluting `SurfaceParams`.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) struct SurfaceExtra {
    /// Material-driven bark-furrow cross-section depth (`0.0..=0.072`),
    /// computed in `Inputs::grown` from `family.material`.
    pub(crate) furrow_depth: f64,
    /// Specimen seed driving deterministic organic cambial ridge patterns.
    pub(crate) seed: u32,
    /// Minimum CPU ring side floor (`GROWN_MIN_SIDES` for grown pipelines, `0` for direct `build`).
    pub(crate) min_sides: u32,
    /// Optional upper bound on CPU wood ring sides (from `Request::wood_radial_cap`).
    pub(crate) max_sides: Option<u32>,
}

/// Deterministic 32-bit mix identical in Rust and WGSL.
#[inline]
pub(crate) fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    x
}

/// Uniform `[0, 1)` value with exact 24-bit IEEE-754 mantissa so `f32` (WGSL)
/// and `f64` (CPU) hash identically.
#[inline]
pub(crate) fn hash_unit(seed: u32, salt: u32) -> f64 {
    let h = hash_u32(seed.wrapping_add(salt.wrapping_mul(0x9e37_79b9)));
    f64::from(h >> 8) * (1.0 / 16_777_216.0)
}

/// Seed-derived harmonic parameters for organic cambial fluting, computed once
/// per ring or sweep.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CambialBasis {
    pub(crate) w: [f64; 4],
    pub(crate) phi: [f64; 4],
    pub(crate) alpha: [f64; 4],
    pub(crate) gamma: [f64; 4],
}

impl CambialBasis {
    #[inline]
    pub(crate) fn from_seed(seed: u32) -> Self {
        let seed = seed & 0x3FFF;
        let mut w = [0.0; 4];
        let mut w_sum = 0.0;
        let mut phi = [0.0; 4];
        let mut alpha = [0.0; 4];
        let mut gamma = [0.0; 4];
        for k in 0..4 {
            let ku = k as u32;
            w[k] = MODES_W0[k] * (0.78 + 0.44 * hash_unit(seed, ku));
            w_sum += w[k];
            phi[k] = TAU * hash_unit(seed, 4 + ku);
            alpha[k] = TAU * hash_unit(seed, 8 + ku);
            gamma[k] = TAU * hash_unit(seed, 12 + ku);
        }
        let inv = 1.0 / w_sum;
        for wk in &mut w {
            *wk *= inv;
        }
        Self {
            w,
            phi,
            alpha,
            gamma,
        }
    }
}

/// Developmental radial attenuation weight `w ∈ [0, 1]` and its radial
/// derivative `dw/dr` (`1/m`). Strictly `0.0` on slender branches (`r <= 0.06 m`)
/// and on surface roots (`is_root == true`).
#[inline]
pub(crate) fn cambial_weight_and_deriv(radius: f64, is_root: bool) -> (f64, f64) {
    if is_root || radius <= CAMBIAL_R_LO {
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
        MAX_FLUTE_AMP * cambial_fluting * MAX_WARP_MAG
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
    let nc = MAX_HARMONIC + 1.0;
    let nf = FURROW_LOBES + 1.0;
    // Include muscle-warp slope amplification (`|g'(q)| <= 1.48`) on the cambial term.
    let bend = (1.0 + c * 1.48 * nc * nc + f * nf * nf) / (1.0 + depth);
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
        let spiral_rate = MAX_HARMONIC * TAU * MAX_SPIRAL_TURNS * spiral_grain.abs() * inv_h;
        let organic_rate = MAX_AXIAL_DRIFT * inv_h;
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
/// organic multi-scale seed-driven musclewood fluting attenuated by
/// `cambial_weight(radius, is_root)`.
#[allow(clippy::too_many_arguments)]
#[inline]
pub(crate) fn eval_profile(
    cambial_fluting: f64,
    spiral_grain: f64,
    furrow_depth: f64,
    basis: &CambialBasis,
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
            let inv_h = 1.0 / height.max(1e-6);
            let u = along * inv_h;
            let (psi, d_psi_ds) = spiral_phase(spiral_grain, along, height);
            let d_psi_du = d_psi_ds * height.max(1e-6);
            let mut q = 0.0;
            let mut dq_dtheta = 0.0;
            let mut dq_du = 0.0;
            for k in 0..4 {
                let nk = MODES_N[k];
                let wk = basis.w[k];
                let om = MODES_OMEGA[k];
                let (s_om, c_om) = (om * u + basis.alpha[k]).sin_cos_fixed();
                let ak = wk * (0.78 + 0.22 * c_om);
                let dak_du = -0.22 * wk * om * s_om;

                let nu = MODES_NU[k];
                let beta = MODES_BETA[k];
                let (s_nu, c_nu) = (nu * u + basis.gamma[k]).sin_cos_fixed();
                let theta_k = nk * (angle + psi) + basis.phi[k] + beta * s_nu;
                let dtheta_du = nk * d_psi_du + beta * nu * c_nu;

                let (s_th, c_th) = theta_k.sin_cos_fixed();
                q += ak * c_th;
                dq_dtheta -= ak * nk * s_th;
                dq_du += dak_du * c_th - ak * s_th * dtheta_du;
            }
            let g = q - MUSCLE_WARP * (q * q - MUSCLE_MEAN_SQ);
            let gp = 1.0 - 2.0 * MUSCLE_WARP * q;
            let amp = MAX_FLUTE_AMP * cambial_fluting;
            let d = amp * w;
            let dd_ds = amp * dw_dr * slope;
            profile += d * g;
            d_profile_dtheta += d * gp * dq_dtheta;
            d_profile_ds += dd_ds * g + d * gp * (dq_du * inv_h);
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
