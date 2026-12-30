//! Trunk-to-root buttress sculpting shared across CPU and GPU wood emitters.
//!
//! When a tree grows primary lateral roots (`Tree::roots` with `collar: Some`),
//! the uniform circular base flare (`flareRadius`) recedes smoothly in the
//! valleys between roots while root-aligned buttress ribs swell outward from
//! the trunk along each primary root's exit azimuth, width, and collar height.
//! Dormant at `plate = 0` (empty collars): zero modulation, byte-identical trunk.
use super::SurfaceParams;
use crate::{
    math::{smoothstep, Transcendental, Vec3},
    tree::Tree,
};

/// Maximum primary root collars carried on a `Curve` (matches `/traits/roots/count <= 16`).
pub const MAX_TRUNK_COLLARS: usize = 16;

/// One primary root's buttress rib descriptor carried on `Curve` for CPU and GPU
/// trunk cross-section sculpting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrunkCollar {
    /// Unit horizontal exit direction X (`cos θ_exit`).
    pub dir_x: f32,
    /// Unit horizontal exit direction Z (`sin θ_exit`).
    pub dir_z: f32,
    /// Angular concentration `κ = 1 / σ²` for the periodic von Mises rib kernel `exp(κ (c - 1))`.
    pub sharpness: f32,
    /// Radial protrusion amplitude at ground level (`y = 0`), in metres.
    pub amplitude: f32,
    /// Vertical rise height above `y = 0` where the rib merges `C¹`-smoothly into the bole, in metres.
    pub rise: f32,
}

/// Smooth reach fade `∈ [0, 1]` so trunk buttresses and valley recession vanish
/// continuously as grown lateral reach approaches zero (`reach -> 0` or extreme
/// biomass caps), while staying identically `1.0` for established roots (`>= 0.25 r0`).
fn reach_fade(reach: f64, r0: f64) -> f64 {
    if r0 <= 0.0 || reach <= 0.0 {
        return 0.0;
    }
    smoothstep(0.0, 0.25 * r0, reach)
}

/// Effective plate share reconstructed continuously from grown primary root collars:
/// `Σ (a_k b_k² · reach_fade) / r_ref³ ∈ [0, 1]`. Zero when no primary roots exist.
fn plate_eff(tree: &Tree, r0: f64) -> f64 {
    if r0 <= 0.0 || tree.roots.is_empty() {
        return 0.0;
    }
    let r_ref = if tree.root_wood_radius > 0.0 {
        tree.root_wood_radius
    } else {
        r0
    };
    let inv_r_ref_3 = 1.0 / (r_ref * r_ref * r_ref);
    let sum: f64 = tree
        .roots
        .iter()
        .filter_map(|r| r.collar)
        .map(|c| c.width_a * c.height_b * c.height_b * reach_fade(c.reach, r_ref))
        .sum();
    (sum * inv_r_ref_3).clamp(0.0, 1.0)
}

/// How many times its solved girth a stem is drawn at, `y` over the soil:
/// `radius` at the foot, easing off over `falloff` metres.
#[cfg_attr(target_arch = "wasm32", inline(never))]
pub(crate) fn flared(radius: f64, falloff: f64, y: f64) -> f64 {
    1.0 + (radius - 1.0) * (-y.max(0.0) / falloff).exp_fixed()
}

/// Reduced uniform base flare radius in the valleys between roots.
///
/// Returns `params.flare_radius` identically when `tree.roots` has no primary
/// collars (exact dormancy at `plate = 0`), and transitions `C¹`-smoothly as
/// `plate_eff` rises so the circular drum skirt recedes into recessed valleys
/// while root-aligned buttress ribs carry the outward flare.
pub(crate) fn valley_flare_radius(tree: &Tree, params: &SurfaceParams) -> f64 {
    let Some(root) = tree.nodes.first() else {
        return params.flare_radius;
    };
    let p = plate_eff(tree, root.radius);
    if p <= 0.0 {
        return params.flare_radius;
    }
    let root_share = smoothstep(0.0, 0.60, p);
    1.0 + (params.flare_radius - 1.0) * (1.0 - 0.92 * root_share)
}

/// Build trunk buttress rib descriptors from the tree's grown primary root collars.
/// Returns an empty vector when the tree has no primary roots (`plate = 0`).
pub(crate) fn trunk_collars(tree: &Tree, height: f64, params: &SurfaceParams) -> Vec<TrunkCollar> {
    let Some(root) = tree.nodes.first() else {
        return Vec::new();
    };
    let r0 = root.radius;
    if !r0.is_finite() || r0 <= 0.0 || tree.roots.is_empty() {
        return Vec::new();
    }
    let r_valley = valley_flare_radius(tree, params);
    let reclaimed = (params.flare_radius - r_valley).max(0.0);
    // Keep `flareFalloff` strictly dormant when `flareRadius == 1.0` (docs/parameters.md).
    let flare_active = smoothstep(0.0, 0.15, (params.flare_radius - 1.0).max(0.0));
    let l_flare = (params.flare_falloff * height).max(0.0) * flare_active;
    let trunk_h = tree
        .living()
        .map(|n| n.position.y - root.position.y)
        .fold(tree.stood.height - root.position.y, f64::max)
        .max(r0);

    let r_ref = if tree.root_wood_radius > 0.0 {
        tree.root_wood_radius
    } else {
        r0
    };
    let mut out = Vec::new();
    for run in &tree.roots {
        let Some(c) = run.collar else {
            continue;
        };
        if out.len() >= MAX_TRUNK_COLLARS {
            break;
        }
        let a = c.width_a;
        let b = c.height_b;
        if a <= 0.0 || b <= 0.0 {
            continue;
        }
        let fade = reach_fade(c.reach, r_ref);
        if fade <= 0.0 {
            continue;
        }
        let alpha = (b / a).max(1.0);
        let y_crest = b * (2.0 - 0.6 / alpha);
        // Cube root of bending share: linear in fractional presence `p_k` at integer crossings
        // and independent of `buttress` aspect ratio.
        let rel_size = libm::cbrt(a * b * b) / r_ref;
        let size_norm = (rel_size / 0.48).min(1.35);
        let buttress_boost = 1.0 + 0.18 * (alpha - 1.0) / (alpha + 1.0);
        let amp = r0 * fade * size_norm * (0.68 * reclaimed + 0.18 * rel_size * buttress_boost);
        if amp <= 1e-6 {
            continue;
        }
        let rise = (2.15 * y_crest + 0.50 * l_flare * size_norm)
            .clamp(0.40 * r0, (0.60 * trunk_h).max(0.40 * r0));
        let r_rib = r_valley * r0 + amp;
        let sigma = (1.65 * a / r_rib).clamp(0.17, 0.40);
        let sharpness = 1.0 / (sigma * sigma);
        let (sin_a, cos_a) = c.azimuth.sin_cos_fixed();
        out.push(TrunkCollar {
            dir_x: cos_a as f32,
            dir_z: sin_a as f32,
            sharpness: sharpness as f32,
            amplitude: amp as f32,
            rise: rise as f32,
        });
    }
    out
}

/// Evaluate the trunk buttress protrusion `M(y, θ)` (metres) and its exact
/// analytical derivatives `(M, ∂M/∂θ, ∂M/∂y)` for a trunk ring vertex.
/// Mirrored in `crates/telperion-render/src/shaders/collar.wgsl`.
pub(crate) fn eval(collars: &[TrunkCollar], y: f64, radial: Vec3, around: Vec3) -> (f64, f64, f64) {
    if collars.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    let h_len = radial.x.hypot(radial.z);
    if h_len <= 1e-6 {
        return (0.0, 0.0, 0.0);
    }
    let inv_h = 1.0 / h_len;
    let hx = radial.x * inv_h;
    let hz = radial.z * inv_h;
    let ha = hx * around.x + hz * around.z;

    let mut sum_sq = 0.0_f64;
    let mut sum_dtheta = 0.0_f64;
    let mut sum_dy = 0.0_f64;

    for c in collars {
        let rise = f64::from(c.rise);
        if rise <= 0.0 || y >= rise {
            continue;
        }
        let amp = f64::from(c.amplitude);
        if amp <= 0.0 {
            continue;
        }
        let t = (y / rise).clamp(0.0, 1.0);
        let om = 1.0 - t;
        let v = om * om;
        // Exact derivative of the clamped quadratic envelope: zero strictly below
        // grade (where `v ≡ 1`), preserving the above-ground one-sided slope at `y = 0`.
        let dv_dy = if y >= 0.0 { -2.0 * om / rise } else { 0.0 };

        let ux = f64::from(c.dir_x);
        let uz = f64::from(c.dir_z);
        let cos_d = (hx * ux + hz * uz).clamp(-1.0, 1.0);
        let d_cos = (around.x * ux + around.z * uz - cos_d * ha) * inv_h;
        let k = f64::from(c.sharpness);
        let arg = k * (cos_d - 1.0);
        if arg < -30.0 {
            continue;
        }
        let g = arg.exp_fixed();
        let u = amp * v * g;
        let u2 = u * u;
        sum_sq += u2;
        sum_dtheta += u2 * k * d_cos;
        sum_dy += u * (amp * dv_dy * g);
    }
    if sum_sq <= 1e-18 {
        return (0.0, 0.0, 0.0);
    }
    let m = sum_sq.sqrt();
    let inv_m = 1.0 / m;
    (m, sum_dtheta * inv_m, sum_dy * inv_m)
}

/// Conservative upper bound on radial buttress protrusion (metres) at height `y`.
/// Mirrored in `collar.wgsl`.
pub(crate) fn max_reach_at(collars: &[TrunkCollar], y: f64) -> f64 {
    if collars.is_empty() {
        return 0.0;
    }
    let mut sum_sq = 0.0_f64;
    for c in collars {
        let rise = f64::from(c.rise);
        if rise <= 0.0 || y >= rise {
            continue;
        }
        let om = 1.0 - (y / rise).clamp(0.0, 1.0);
        let u = f64::from(c.amplitude) * om * om;
        sum_sq += u * u;
    }
    sum_sq.sqrt()
}

/// Single-rib peak radial protrusion (metres) at height `y`, used for screen-space
/// polygon side sizing without over-inflating with root count. Mirrored in `collar.wgsl`.
pub(crate) fn max_amp_at(collars: &[TrunkCollar], y: f64) -> f64 {
    if collars.is_empty() {
        return 0.0;
    }
    let mut best = 0.0_f64;
    for c in collars {
        let rise = f64::from(c.rise);
        if rise <= 0.0 || y >= rise {
            continue;
        }
        let om = 1.0 - (y / rise).clamp(0.0, 1.0);
        best = best.max(f64::from(c.amplitude) * om * om);
    }
    best
}

/// Conservative angular curvature multiplier for polygon side selection on trunk
/// rings in the buttress zone. Returns `1.0` above the buttress zone or when dormant.
/// Mirrored in `collar.wgsl`.
pub(crate) fn bend_factor(collars: &[TrunkCollar], y: f64, radius: f64) -> f64 {
    if collars.is_empty() || radius <= 0.0 {
        return 1.0;
    }
    let mut max_curv = 0.0_f64;
    let mut max_amp = 0.0_f64;
    for c in collars {
        let rise = f64::from(c.rise);
        if rise <= 0.0 || y >= rise {
            continue;
        }
        let om = 1.0 - (y / rise).clamp(0.0, 1.0);
        let a = f64::from(c.amplitude) * om * om;
        max_amp = max_amp.max(a);
        max_curv = max_curv.max(a * f64::from(c.sharpness));
    }
    if max_curv <= 0.0 {
        return 1.0;
    }
    1.0 + max_curv / (radius + max_amp)
}

/// Eight times the vertical chord sag of the trunk buttress profile across a
/// stretch `[y0, y1]` (in metres), for Hermite stretch subdivision in `plan.rs`
/// and `curve_walk.wgsl`. Zero above the buttress zone or when dormant.
pub(crate) fn vertical_sag_8x(collars: &[TrunkCollar], y0: f64, y1: f64) -> f64 {
    if collars.is_empty() {
        return 0.0;
    }
    let lo = y0.min(y1);
    let hi = y0.max(y1);
    let dy = hi - lo;
    if dy <= 0.0 {
        return 0.0;
    }
    let mut sum_sq = 0.0_f64;
    for c in collars {
        let rise = f64::from(c.rise);
        if rise <= 0.0 || lo >= rise || hi <= 0.0 {
            continue;
        }
        // Subdivision splits `[lo, hi]` uniformly into pieces of vertical span `dy / pieces`.
        // Each rib `u_k(y) = c_k (1 - clamp(y / rise_k, 0, 1))²` satisfies `u_k'² = 2 u_k u_k''`
        // on `[0, ∞)` with `u_k'' <= 2 amp_k / rise_k²`, so the L₂ combined profile
        // `M(y) = ||u(y)||₂` satisfies `M'' <= √2 · ||u''||₂` for any overlapping ribs.
        let term = dy * dy * (2.0 * f64::from(c.amplitude) / (rise * rise));
        sum_sq += term * term;
    }
    std::f64::consts::SQRT_2 * sum_sq.sqrt()
}

/// Gentle collar-directed azimuth fanning (radians) pulling bark grain smoothly into
/// adjacent root exits as `y -> 0`. Strictly `0.0` when `buttress_m <= 0.01 m`.
/// Mirrored in `collar.wgsl`.
#[inline]
pub(crate) fn azimuth_fan(buttress_m: f64, buttress_dtheta: f64, r_eff: f64) -> f64 {
    let gate = smoothstep(0.01, 0.12, buttress_m);
    if gate <= 0.0 {
        return 0.0;
    }
    (0.18 * (buttress_dtheta / r_eff.max(0.05))).clamp(-0.22, 0.22) * gate
}

/// Continuous root-buttress valley concavity in `[0, 1]`: peaks inside recessed valleys
/// between adjacent root collars and vanishes (`0.0`) on rib crests, above `rise`, or when
/// collars are absent. Mirrored in `collar.wgsl`.
#[cfg(not(target_arch = "wasm32"))]
#[inline]
pub(crate) fn valley_concavity(collars: &[TrunkCollar], y: f64, buttress_m: f64) -> f64 {
    let max_amp = max_amp_at(collars, y);
    if max_amp <= 0.02 {
        return 0.0;
    }
    smoothstep(0.02, 0.18, max_amp) * (1.0 - (buttress_m / max_amp.max(1e-4)).clamp(0.0, 1.0))
}
