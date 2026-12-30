//! Collar-driven surface roots, flare ridges, and buttresses (`visible-roots-flare-and-buttress`).
//!
//! Every tree passes through this single layout helper during Stage 2 conversion.
//! Primary laterals are sized each year from the trunk's grown collar radius `r0`
//! by the exact biomechanical section-modulus law `Σ a_k b_k² = plate · r0³`
//! inside `coarseRootRatio` shoot biomass. Where the wood ends, reach gives way,
//! then anchor length, then the plate itself (`Tree::root_plate`). They follow
//! space-locked plan paths keyed only by `(seed, k)` so growth across ages
//! thickens, raises, and extends the same roots with zero sliding.

pub(crate) mod aerial;

use crate::{
    math::{smoothstep, sort_by, Transcendental, Vec3},
    pipeline::grow::RootTraits,
    tree::{RootCollar, RootRun, RootSample, Tree},
    Error, Result,
};

const GOLDEN_ANGLE: f64 = 2.399_963_229_728_653;
const JITTER_RAD: f64 = 11.0 * std::f64::consts::PI / 180.0;
const FORK_SLOT_M: f64 = 0.40;
const MIN_FORK_D_M: f64 = 0.25;
const MIN_ROOT_RADIUS_M: f64 = 1e-5;
const STATION_EPS_M: f64 = 1e-5;
const ROOT_SALT_SEED: u64 = 0x524F_4F54_5345_4544;

/// Fixed age-independent metric step size used by both `PlanPath` integration and emitted
/// stations so every root polyline is an exact sub-curve of its plan path across all ages.
#[inline]
fn grid_step(d: f64) -> f64 {
    // Resolve the steepest part of a young collar before the broader
    // bends. These distances stay fixed when the trunk thickens.
    if d < 0.15 {
        0.01
    } else if d < 0.55 {
        0.025
    } else if d < 1.0 {
        0.05
    } else if d < 4.0 {
        0.10
    } else {
        0.18
    }
}

/// Continuous tip taper approaching the buried terminal station (`1.0` for `u <= 0.70`,
/// tapering smoothly to `0.10` at `u = 1.0`) so crossing fixed-grid stations produces zero jump.
#[inline]
fn tip_taper(u: f64) -> f64 {
    1.0 - 0.90 * smoothstep(0.70, 1.0, u)
}

/// Collar section dimensions of one primary lateral root.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CollarSection {
    pub azimuth: f64,
    pub presence: f64,
    pub width_a: f64,
    pub height_b: f64,
}

#[inline]
fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[cfg_attr(target_arch = "wasm32", inline(never))]
fn root_unit(seed: u32, root_idx: u64, slot: u64) -> f64 {
    let key = u64::from(seed).wrapping_mul(0xd6e8_feb8_6659_fd93)
        ^ root_idx.wrapping_mul(0xa076_1d64_78bd_642f)
        ^ slot.wrapping_mul(0xe703_7ed1_a0b4_28db)
        ^ ROOT_SALT_SEED;
    ((splitmix64(key) >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
}

#[inline]
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// What the grower knows of the collar's tissue and a `Tree` does not carry
/// (`cambial-storage-parenchyma`). Roots are of the collar's tissue: they
/// reach as far as its structural wood is wide, and fill the volume the
/// grower's coarse-root carbon builds in that tissue.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Collar {
    /// Radius of the collar's structural wood, as a share of its radius.
    pub wood_radius: f64,
    /// Root volume the coarse-root carbon builds in the collar's tissue, as
    /// a multiple of what it builds in the shoot's own mix of tissues.
    pub volume: f64,
}

impl Collar {
    /// A collar of wood alone, as every tree without parenchyma has.
    pub(crate) const WOOD: Self = Self {
        wood_radius: 1.0,
        volume: 1.0,
    };
}

/// Above-ground woody shoot volume of `tree` in cubic metres (sum of frustum segments).
pub(crate) fn shoot_volume(tree: &Tree) -> f64 {
    let mut vol = 0.0_f64;
    for (i, node) in tree.nodes.iter().enumerate().skip(1) {
        let Some(p) = node.parent.filter(|_| !node.dead) else {
            continue;
        };
        let start = tree.cane_foot(i).unwrap_or(tree.nodes[p as usize].position);
        let len = start.distance(node.position);
        if len <= 0.0 {
            continue;
        }
        let r0 = node.start_radius;
        let r1 = node.radius;
        vol += (std::f64::consts::PI / 3.0) * len * (r0 * r0 + r0 * r1 + r1 * r1);
    }
    vol
}

/// The shoot volume a tree's roots were paid from: a cut takes none back.
fn rooted_volume(tree: &Tree) -> f64 {
    shoot_volume(tree).max(tree.stood.volume)
}

/// Drawn root volume in cubic metres, using the exact root-emitter ellipse area `π · a · b`.
pub(crate) fn roots_volume(runs: &[RootRun], ground_y: &impl Fn(f64, f64) -> f64) -> f64 {
    let mut vol = 0.0_f64;
    for run in runs {
        for pair in run.samples.windows(2) {
            let (s0, s1) = (&pair[0], &pair[1]);
            let len = s0.position.distance(s1.position);
            if len <= 0.0 {
                continue;
            }
            let area = |s: &RootSample| {
                let height = s.position.y - ground_y(s.position.x, s.position.z);
                std::f64::consts::PI * run.half_width(s, height) * s.radius
            };
            let a0 = area(s0);
            let a1 = area(s1);
            vol += (len / 3.0) * (a0 + (a0 * a1).sqrt() + a1);
        }
    }
    vol
}

/// Relative collar elevation `q = y_rel / b` so the root emitter's oval rule
/// `a = clamp((b - y) / 0.6, b / 32, b)` reconstructs the prescribed collar aspect
/// `α = 1 + buttress` identically across the entire supported `(buttress, exposure)` range.
#[inline]
fn collar_elevation_ratio(roots: &RootTraits) -> f64 {
    1.0 - 0.6 / (1.0 + roots.buttress)
}

/// Exact aspect ratio `b / a_emitted` reconstructed by the root emitter at elevation ratio `q = y / b`.
#[inline]
fn emitted_aspect(q: f64) -> f64 {
    1.0 / ((1.0 - q) / 0.6).clamp(1.0 / 32.0, 1.0)
}

/// Exact collar section dimensions for every primary lateral root under `Σ a_k b_k² = plate_eff · r0³`,
/// with `b_k / a_k = 1 + buttress` preserved identically through CPU and GPU emission.
/// For `count >= 1`, `plate_eff == roots.plate`, holding the identity to floating-point precision.
pub(crate) fn collar_sections(r0: f64, roots: &RootTraits, seed: u32) -> Vec<CollarSection> {
    if roots.plate <= 0.0 || roots.count <= 0.0 || r0 <= 0.0 {
        return Vec::new();
    }
    let n = roots.count.ceil() as usize;
    let theta_seed = root_unit(seed, 0, 0) * std::f64::consts::TAU;
    let mut raw_weights = Vec::with_capacity(n);
    let mut azimuths = Vec::with_capacity(n);
    let mut presences = Vec::with_capacity(n);
    let mut sum_w = 0.0_f64;
    for k in 0..n {
        let p_k = (roots.count - k as f64).clamp(0.0, 1.0);
        let jitter = (root_unit(seed, k as u64, 1) * 2.0 - 1.0) * JITTER_RAD;
        let theta_k = theta_seed + (k as f64) * GOLDEN_ANGLE + jitter;
        let u_k = 0.50 + root_unit(seed, k as u64, 2);
        let w = p_k * p_k * p_k * u_k;
        sum_w += w;
        raw_weights.push(w);
        azimuths.push(theta_k);
        presences.push(p_k);
    }
    if sum_w <= 0.0 {
        return Vec::new();
    }
    let first_p = roots.count.min(1.0);
    let plate_eff = roots.plate * first_p * first_p * first_p;
    let alpha = 1.0 + roots.buttress;
    let alpha_sq = alpha * alpha;
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let w_k = raw_weights[k] / sum_w;
        let a_k = r0 * libm::cbrt(plate_eff * w_k / alpha_sq);
        let b_k = alpha * a_k;
        out.push(CollarSection {
            azimuth: azimuths[k],
            presence: presences[k],
            width_a: a_k,
            height_b: b_k,
        });
    }
    out
}

/// Space-locked horizontal plan path integrated directly on the fixed `grid_step(d)` stations
/// so every emitted polyline — including young terminal endpoints and forks — lies exactly
/// on the older tree's polyline with zero chord drift across ages.
struct PlanPath {
    origin_x: f64,
    origin_z: f64,
    pts: Vec<(f64, f64, f64, f64)>, // (d, x, z, heading)
}

impl PlanPath {
    fn build(
        origin_x: f64,
        origin_z: f64,
        theta0: f64,
        sinuosity: f64,
        phi1: f64,
        phi2: f64,
        phi3: f64,
        max_dist: f64,
    ) -> Result<Self> {
        let est_steps =
            ((max_dist / 0.05).ceil() as usize).min(64) + ((max_dist / 0.18).ceil() as usize) + 4;
        let mut pts = Vec::new();
        pts.try_reserve(est_steps).map_err(|_| Error::Memory {
            store: "root plan path",
            needed: (est_steps as u64).saturating_mul(32),
        })?;
        let heading = |d: f64| {
            if sinuosity <= 0.0 {
                theta0
            } else {
                let ramp = 1.0 - (-d / 0.10).exp_fixed();
                let wave = 0.40 * (1.55 * d + phi1).sin_fixed()
                    + 0.36 * (4.15 * d + phi2).sin_fixed()
                    + 0.24 * (8.20 * d + phi3).sin_fixed() / (1.0 + d);
                // Tight turns near the seed spread out into broad bends at distance.
                let curl = (21.0 * d + phi3).sin_fixed();
                let wave = lerp(wave, curl, (-d / 0.30).exp_fixed());
                theta0 + sinuosity * wave * ramp
            }
        };
        let (mut d, mut x, mut z) = (0.0_f64, origin_x, origin_z);
        pts.push((d, x, z, heading(0.0)));
        let target = max_dist.max(0.0) + 0.05;
        while d < target {
            let step = grid_step(d);
            let h_mid = heading(d + 0.5 * step);
            x += step * h_mid.cos_fixed();
            z += step * h_mid.sin_fixed();
            d += step;
            pts.try_reserve(1).map_err(|_| Error::Memory {
                store: "root plan path",
                needed: ((pts.len() + 1) as u64).saturating_mul(32),
            })?;
            pts.push((d, x, z, heading(d)));
        }
        Ok(Self {
            origin_x,
            origin_z,
            pts,
        })
    }

    fn at(&self, dist: f64) -> (f64, f64, f64) {
        if dist <= 0.0 || self.pts.len() < 2 {
            return self
                .pts
                .first()
                .map_or((self.origin_x, self.origin_z, 0.0), |&(_, x, z, h)| {
                    (x, z, h)
                });
        }
        let hi = self.pts.partition_point(|p| p.0 < dist);
        if hi == 0 {
            let (_, x, z, h) = self.pts[0];
            return (x, z, h);
        }
        if hi >= self.pts.len() {
            let (_, x, z, h) = *self.pts.last().unwrap();
            return (x, z, h);
        }
        let (d0, x0, z0, h0) = self.pts[hi - 1];
        let (d1, x1, z1, h1) = self.pts[hi];
        let t = ((dist - d0) / (d1 - d0).max(1e-12)).clamp(0.0, 1.0);
        (lerp(x0, x1, t), lerp(z0, z1, t), lerp(h0, h1, t))
    }

    fn grid_stations(&self, d_lo: f64, d_hi: f64, out: &mut Vec<f64>) {
        for &(d, ..) in &self.pts {
            if d > d_lo + STATION_EPS_M && d < d_hi - STATION_EPS_M {
                out.push(d);
            }
        }
    }
}

/// Homogeneous relative elevation `q = y_rel / b` along a root run.
///
/// - At `s = 0, u = 0` (collar): lands identically on `1 - 0.6 / alpha_collar` so CPU/GPU
///   emission reconstructs `b / a_emitted == alpha_collar` across every `exposure in [0, 1]`.
/// - Because `emitted_width(k * b, k * y) == k * emitted_width(b, y)` is degree-1 homogeneous,
///   keeping `q` independent of `area_keep` preserves exact fork area conservation
///   `a_parent² + a_child² == a_before²` through vertical undulation and emission.
/// - At `u = 1` (tip): plunges to `-2.25` so every terminal cap and lobe crest (even at
///   `lobeDepth = 0.9`, max radial reach `1.9 * b`) stays strictly below ground.
fn root_q_rel(
    s: f64,
    u: f64,
    d: f64,
    zrt_scale: f64,
    alpha_collar: f64,
    roots: &RootTraits,
    phi_y: f64,
) -> f64 {
    let e = roots.exposure;
    let q_round = -1.0 + 2.6 * e - 1.2 * e * e;
    let ridge_scale = zrt_scale * (0.20 + 0.80 * e);
    // Descend as the section rounds out. A horizontal shelf here makes a
    // shoulder where the lateral crosses the trunk wall.
    let descent = s * (1.0 - (-s / (0.30 * zrt_scale)).exp_fixed());
    let w_ridge = (-descent / ridge_scale).exp_fixed();
    let alpha_local = 1.0 + (alpha_collar - 1.0) * w_ridge;
    let q_ridge = 1.0 - 0.6 / alpha_local;
    let q_base = lerp(q_round, q_ridge, w_ridge);
    let und_env = smoothstep(0.0, 0.15, u) * (1.0 - smoothstep(0.60, 0.85, u));
    let q_und = (0.64 * roots.sinuosity / alpha_local) * (3.60 * d + phi_y).sin_fixed() * und_env;
    // Ease the elevation separately from the height taper. The shoulder's
    // ridge can be narrower here, but undulation never narrows it further.
    let q_surf = (q_base + q_und).min(q_ridge);
    // Enter the soil while still substantial. The narrow terminal cone is buried.
    let dive = smoothstep(
        0.22 + 0.18 * e + 0.13 * phi_y.cos_fixed(),
        0.69 + 0.21 * phi_y.cos_fixed(),
        u,
    );
    lerp(q_surf, -2.25, dive)
}

struct ForkSpawn {
    parent_run: u32,
    fork_idx: u64,
    root_idx: u64,
    x: f64,
    z: f64,
    heading: f64,
    a_child: f64,
    alpha_start: f64,
    parent_q: f64,
    along_start: f64,
    reach_m: f64,
}

fn build_with_reach_scale(
    origin: Vec3,
    r0: f64,
    r_wood: f64,
    trunk_height: f64,
    sections: &[CollarSection],
    roots: &RootTraits,
    seed: u32,
    reach_scale: f64,
    anchor_scale: f64,
    ground_y: &impl Fn(f64, f64) -> f64,
) -> Result<Vec<RootRun>> {
    let mut runs = Vec::new();
    let mut forks = Vec::new();
    let r_ref = if (r_wood - r0).abs() == 0.0 {
        r0
    } else {
        r_wood
    };
    let zrt_scale = (2.5 * r_ref).max(1e-6);
    let ridge_scale = zrt_scale * (0.20 + 0.80 * roots.exposure);
    let d_collar = 0.90 * r0;
    let d_anchor = if (r_wood - r0).abs() == 0.0 {
        0.14 * r0
    } else {
        (d_collar - 0.76 * r_wood).max(0.14 * r0)
    };
    let d_in_default = lerp(d_collar - 1e-4, d_anchor, anchor_scale).max(0.0);
    let q_collar = collar_elevation_ratio(roots);
    let alpha_collar = 1.0 + roots.buttress;

    for (k, sec) in sections.iter().enumerate() {
        let ku = k as u64;
        if sec.height_b < MIN_ROOT_RADIUS_M {
            continue;
        }
        // Seed-locked per-root reach variation breaks symmetrical starburst silhouettes
        // while staying strictly monotonic as `r0` grows with age.
        let reach_var = 0.72 + 0.56 * root_unit(seed, ku, 7);
        let reach_m = roots.reach * r_wood * sec.presence * reach_var * reach_scale;
        if reach_m <= 0.0 {
            continue;
        }
        let phi1 = root_unit(seed, ku, 3) * std::f64::consts::TAU;
        let phi2 = root_unit(seed, ku, 4) * std::f64::consts::TAU;
        let phi_y = root_unit(seed, ku, 5) * std::f64::consts::TAU;
        let phi3 = root_unit(seed, ku, 6) * std::f64::consts::TAU;
        let d_end = d_collar + reach_m;
        let plan = PlanPath::build(
            origin.x,
            origin.z,
            sec.azimuth,
            roots.sinuosity,
            phi1,
            phi2,
            phi3,
            d_end,
        )?;

        // Collect active space-locked fork sites along this primary root.
        // Minimum fork distance is a fixed spatial constant so established forks
        // never disappear as the trunk collar widens with age.
        let fork_blend = (0.45 * r_ref).max(0.06);
        let mut site_forks: Vec<(f64, u64, f64, f64)> = Vec::new(); // (d_f, j, p_f, rho_f)
        if roots.forking > 0.0 {
            let max_slots = ((d_end / FORK_SLOT_M).ceil() as u64).saturating_add(1);
            let max_fork_d = d_collar + 0.65 * reach_m;
            for j in 0..max_slots {
                let jitter = (root_unit(seed, ku, 100 + j) * 2.0 - 1.0) * (0.20 * FORK_SLOT_M);
                let d_f = 0.30 + (j as f64) * FORK_SLOT_M + jitter;
                if d_f < MIN_FORK_D_M || d_f > max_fork_d {
                    continue;
                }
                let q = 3.0 * root_unit(seed, ku, 200 + j);
                if roots.forking <= q {
                    continue;
                }
                let p_fork = ((roots.forking - q) / 0.30).clamp(0.0, 1.0);
                // Fixed spatial ramp (0.35 m) stays strictly non-decreasing as max_fork_d grows.
                let p_reach = ((max_fork_d - d_f) / 0.35).clamp(0.0, 1.0);
                let p_f = p_fork * p_reach;
                let s_f = 0.24 + 0.18 * root_unit(seed, ku, 300 + j);
                let rho_f = p_f * p_f * s_f;
                if rho_f > 1e-6 {
                    site_forks.push((d_f, j, p_f, rho_f));
                }
            }
            sort_by(&mut site_forks, |a, b| a.0.total_cmp(&b.0));
        }

        // Pre-resolve ALL qualifying forks (both engulfed `d_f <= d_collar` and distal
        // `d_f > d_collar`) in two deterministic non-oscillating passes:
        // 1) Decide fork eligibility once against `sec.width_a` and compute closed-form
        //    `keep_at_collar` with strictly disjoint taper windows `[d_f - blend, d_f]`.
        // 2) Set `a_base = sec.width_a / keep_at_collar` and compute every child's exact
        //    emitter-consistent width from that final `a_base`, so BOTH collar modulus
        //    `Σ a_k b_k² = plate · r0³` AND fork area conservation `a_parent² + a_child² == a_before²`
        //    with exact seeded split `rho_f` hold identically everywhere.
        let primary_run_id = runs.len() as u32;
        let mut qualifying: Vec<(f64, u64, f64, f64, f64)> = Vec::new();
        // (d_f, j, rho_f, blend, child_reach)
        let mut keep_at_collar = 1.0_f64;
        {
            let mut running_keep = 1.0_f64;
            let mut prev_taper_end = 0.0_f64;
            for &(d_f, j, p_f, rho_f) in &site_forks {
                let s_f = (d_f - d_collar).max(0.0);
                let u_f = (s_f / reach_m).clamp(0.0, 1.0);
                let zrt_f = 0.3 + 0.7 * (-s_f / zrt_scale).exp_fixed();
                let alpha_f = 1.0 + (alpha_collar - 1.0) * (-s_f / ridge_scale).exp_fixed();
                let taper_f = tip_taper(u_f);
                let b_ref =
                    (alpha_f * sec.width_a * zrt_f * running_keep * taper_f).max(MIN_ROOT_RADIUS_M);
                let q_f = if d_f <= d_collar {
                    q_collar
                } else {
                    root_q_rel(s_f, u_f, d_f, zrt_scale, alpha_collar, roots, phi_y)
                };
                let a_ref_child = (b_ref / emitted_aspect(q_f)) * rho_f.sqrt();
                let child_reach = (d_end - d_f).max(0.0) * p_f * (0.55 + 0.30 * p_f);
                if a_ref_child >= 1e-4 && child_reach >= 2.0 * a_ref_child {
                    let blend = fork_blend.min((d_f - prev_taper_end).max(STATION_EPS_M));
                    let target = (1.0 - rho_f).sqrt();
                    let w_c = if d_collar >= d_f - 1e-9 {
                        1.0
                    } else {
                        smoothstep(d_f - blend, d_f, d_collar)
                    };
                    keep_at_collar *= lerp(1.0, target, w_c);
                    qualifying.push((d_f, j, rho_f, blend, child_reach));
                    running_keep *= target;
                    prev_taper_end = d_f;
                }
            }
        }
        let a_base = sec.width_a / keep_at_collar;

        let mut parent_tapers: Vec<(f64, f64, f64)> = Vec::with_capacity(qualifying.len());
        let mut running_keep = 1.0_f64;
        for &(d_f, j, rho_f, blend, child_reach) in &qualifying {
            let s_f = (d_f - d_collar).max(0.0);
            let u_f = (s_f / reach_m).clamp(0.0, 1.0);
            let zrt_f = 0.3 + 0.7 * (-s_f / zrt_scale).exp_fixed();
            let alpha_f = 1.0 + (alpha_collar - 1.0) * (-s_f / ridge_scale).exp_fixed();
            let taper_f = tip_taper(u_f);
            let b_before =
                (alpha_f * a_base * zrt_f * running_keep * taper_f).max(MIN_ROOT_RADIUS_M);
            let q_f = if d_f <= d_collar {
                q_collar
            } else {
                root_q_rel(s_f, u_f, d_f, zrt_scale, alpha_collar, roots, phi_y)
            };
            let aspect_emit = emitted_aspect(q_f);
            let a_child = (b_before / aspect_emit) * rho_f.sqrt();
            let (xf, zf, heading_f) = plan.at(d_f);
            let side = if j % 2 == 0 { 1.0 } else { -1.0 };
            let angle = 0.44 + 0.34 * root_unit(seed, ku, 400 + j);
            forks.push(ForkSpawn {
                parent_run: primary_run_id,
                fork_idx: j,
                root_idx: ku,
                x: xf,
                z: zf,
                heading: heading_f + side * angle,
                a_child,
                // Secondary forked roots are rounder than primary buttresses.
                alpha_start: 1.0 + 0.35 * (aspect_emit - 1.0),
                parent_q: q_f,
                along_start: d_f,
                reach_m: child_reach,
            });
            parent_tapers.push((d_f, rho_f, blend));
            running_keep *= (1.0 - rho_f).sqrt();
        }

        // Engulfed fork stations strictly inside `d_collar` are emitted monotonically before
        // `d_collar` so every fork — inside or outside the collar — has an exact parent ring.
        let engulfed_forks: Vec<f64> = parent_tapers
            .iter()
            .map(|&(df, ..)| df)
            .filter(|&df| df < d_collar - 1e-9)
            .collect();
        let d_in = match engulfed_forks.first() {
            Some(&first_df) => d_in_default.min(first_df - 1e-4).max(0.0),
            None => d_in_default,
        };
        // Spread the turn over the buried depth of the oval. Retain a
        // fifth below grade at the inset so the first ring still meets
        // the soil, with room to descend steeply before the collar.
        let inset = sec.height_b.min(0.80 * r0);
        let lift = (0.8 * (1.0 - q_collar) * inset).min(0.30 * trunk_height) * anchor_scale;
        let d_mid = d_in + 0.60 * lift + 5e-5 * (1.0 - anchor_scale);
        let emit_mid = match engulfed_forks.first() {
            Some(&first_df) => d_mid < first_df - STATION_EPS_M,
            None => true,
        };

        // Build monotonic station distances: engulfed forks, explicit `d_collar`, fixed
        // plan-path breakpoints merged with distal fork stations, and explicit `d_end`.
        let mut grid_pts = Vec::new();
        plan.grid_stations(d_collar, d_end, &mut grid_pts);
        let mut distal = Vec::with_capacity(grid_pts.len() + parent_tapers.len());
        for &d in &grid_pts {
            if parent_tapers
                .iter()
                .all(|&(df, ..)| (d - df).abs() >= STATION_EPS_M)
            {
                distal.push(d);
            }
        }
        for &(d_f, ..) in &parent_tapers {
            if d_f > d_collar + 1e-9 && d_f < d_end - 1e-9 {
                distal.push(d_f);
            }
        }
        sort_by(&mut distal, f64::total_cmp);

        let mut stations = Vec::with_capacity(engulfed_forks.len() + distal.len() + 2);
        // A fork swallowed by an older collar still follows the same
        // plan. Retain the bends between it and the new collar station.
        for (i, &fork) in engulfed_forks.iter().enumerate() {
            stations.push(fork);
            let next = engulfed_forks.get(i + 1).copied().unwrap_or(d_collar);
            plan.grid_stations(fork, next, &mut stations);
        }
        let collar_idx = stations.len();
        stations.push(d_collar);
        stations.extend(distal);
        stations.push(d_end);

        let mut samples = Vec::with_capacity(stations.len() + 2);

        // Begin inside the stem with a descending tangent. The two inset
        // rings turn along the actual primary's plan towards its collar.
        let y_collar_ref = q_collar * inset;
        let (x_in, z_in, _) = plan.at(d_in);
        let y_in_rel = y_collar_ref + lift;
        let g_in = ground_y(x_in, z_in);
        let p_in = Vec3::new(x_in, origin.y + g_in + y_in_rel, z_in);
        samples.push(RootSample {
            position: p_in,
            radius: inset.max(MIN_ROOT_RADIUS_M),
            along: 0.0,
        });

        if emit_mid {
            let (x_mid, z_mid, _) = plan.at(d_mid);
            let y_mid_rel = y_collar_ref + 0.10 * lift;
            let g_mid = ground_y(x_mid, z_mid);
            let p_mid = Vec3::new(x_mid, origin.y + g_mid + y_mid_rel, z_mid);
            let along = p_mid.distance(p_in);
            samples.push(RootSample {
                position: p_mid,
                radius: inset.max(MIN_ROOT_RADIUS_M),
                along,
            });
        }

        let last_idx = stations.len() - 1;
        for (idx, &d) in stations.iter().enumerate() {
            let is_collar = idx == collar_idx;
            let is_last = idx == last_idx;
            let is_fork = parent_tapers.iter().any(|&(df, ..)| (d - df).abs() < 1e-9);
            let s = (d - d_collar).max(0.0);
            let u = if is_last {
                1.0
            } else {
                (s / reach_m).clamp(0.0, 1.0)
            };
            let (x, z, _) = plan.at(d);
            let g = ground_y(x, z);
            let zrt = 0.3 + 0.7 * (-s / zrt_scale).exp_fixed();
            let alpha = 1.0 + (alpha_collar - 1.0) * (-s / ridge_scale).exp_fixed();
            let taper = tip_taper(u);

            let mut area_keep = 1.0_f64;
            for &(df, rho, blend) in &parent_tapers {
                let target = (1.0 - rho).sqrt();
                let w = if d >= df - 1e-9 {
                    1.0
                } else {
                    smoothstep(df - blend, df, d)
                };
                area_keep *= lerp(1.0, target, w);
            }

            let a_post = a_base * zrt * area_keep;
            let b_post = (alpha * a_post * taper).max(MIN_ROOT_RADIUS_M);
            let q_post = if d <= d_collar {
                q_collar
            } else {
                root_q_rel(s, u, d, zrt_scale, alpha_collar, roots, phi_y)
            };
            let y_post = q_post * b_post;
            let pos_post = Vec3::new(x, origin.y + g + y_post, z);
            let keep = is_collar
                || is_last
                || is_fork
                || samples
                    .last()
                    .is_none_or(|prev| prev.position.distance(pos_post) > 1e-6);
            if keep {
                let along = samples
                    .last()
                    .map_or(0.0, |prev| prev.along + prev.position.distance(pos_post));
                samples.push(RootSample {
                    position: pos_post,
                    radius: b_post,
                    along,
                });
            }
        }

        if samples.len() >= 2 {
            // Aim the trunk buttress rib dead-center along the root's actual exit
            // direction where it emerges from the trunk wall (accounting for early
            // plan-path sinuosity, continuous as reach -> 0).
            let d_align = d_collar + (0.18 * r0).min(0.5 * reach_m);
            let (x_al, z_al, _) = plan.at(d_align);
            let dx = x_al - origin.x;
            let dz = z_al - origin.z;
            let exit_azimuth = if dx.hypot(dz) > 1e-9 {
                dz.atan2_fixed(dx)
            } else {
                sec.azimuth
            };
            runs.push(RootRun {
                bearer: None,
                parent: None,
                collar: Some(RootCollar {
                    azimuth: exit_azimuth,
                    presence: sec.presence,
                    width_a: sec.width_a,
                    height_b: sec.height_b,
                    reach: reach_m,
                }),
                samples,
            });
        }
    }

    // A fork inherits its parent's burial. Below q = 0.4 both sections are
    // round, so lowering the centre preserves the exact child width.
    // Above it the rounder child's own aspect sets the lower elevation.
    for f in forks {
        let salt = f.root_idx.wrapping_mul(1024).wrapping_add(f.fork_idx);
        let phi1 = root_unit(seed, salt, 501) * std::f64::consts::TAU;
        let phi2 = root_unit(seed, salt, 502) * std::f64::consts::TAU;
        let phi_y = root_unit(seed, salt, 503) * std::f64::consts::TAU;
        let phi3 = root_unit(seed, salt, 504) * std::f64::consts::TAU;
        let plan = PlanPath::build(
            f.x,
            f.z,
            f.heading,
            roots.sinuosity,
            phi1,
            phi2,
            phi3,
            f.reach_m,
        )?;
        let mut fork_stations = Vec::new();
        plan.grid_stations(0.0, f.reach_m, &mut fork_stations);
        fork_stations.push(f.reach_m);

        let mut samples = Vec::with_capacity(fork_stations.len() + 1);
        let g0 = ground_y(f.x, f.z);
        let b0 = (f.alpha_start * f.a_child).max(MIN_ROOT_RADIUS_M);
        let q0 = 1.0 - 0.6 / f.alpha_start.max(1.0);
        let y0 = q0.min(f.parent_q) * b0;
        let p0 = Vec3::new(f.x, origin.y + g0 + y0, f.z);
        samples.push(RootSample {
            position: p0,
            radius: b0,
            along: f.along_start,
        });
        let mut prev = p0;
        let mut along = f.along_start;
        let last_idx = fork_stations.len() - 1;
        for (idx, &s) in fork_stations.iter().enumerate() {
            let is_last = idx == last_idx;
            let u = if is_last {
                1.0
            } else {
                (s / f.reach_m).clamp(0.0, 1.0)
            };
            let (x, z, _) = plan.at(s);
            let g = ground_y(x, z);
            let zrt = 0.3 + 0.7 * (-s / zrt_scale).exp_fixed();
            let alpha = 1.0 + (f.alpha_start - 1.0) * (-s / ridge_scale).exp_fixed();
            let taper = tip_taper(u);
            let a = f.a_child * zrt * taper;
            let b = (alpha * a).max(MIN_ROOT_RADIUS_M);
            let q = root_q_rel(s, u, s, zrt_scale, f.alpha_start, roots, phi_y);
            let y_rel = q.min(f.parent_q) * b;
            let pos = Vec3::new(x, origin.y + g + y_rel, z);
            let step = pos.distance(prev);
            if is_last || step > 1e-6 {
                along += step;
                samples.push(RootSample {
                    position: pos,
                    radius: b,
                    along,
                });
                prev = pos;
            }
        }
        if samples.len() >= 2 {
            runs.push(RootRun {
                bearer: None,
                parent: Some(f.parent_run),
                collar: None,
                samples,
            });
        }
    }
    Ok(runs)
}

pub(crate) fn flat_ground(_: f64, _: f64) -> f64 {
    0.
}

/// Lay out surface roots, flare ridges, and buttresses on flat ground (`y = 0`).
pub(crate) fn layout_roots(
    tree: &Tree,
    roots: &RootTraits,
    coarse_root_ratio: f64,
    collar: &Collar,
    seed: u32,
) -> Result<Vec<RootRun>> {
    layout_roots_on_ground(tree, roots, coarse_root_ratio, collar, seed, flat_ground)
}

/// Lay out surface roots against an arbitrary terrain-height callback `ground_y(x, z)`.
/// Standalone trees pass `flat_ground`; terrain-conforming builds supply the ground mesh height.
pub(crate) fn layout_roots_on_ground(
    tree: &Tree,
    roots: &RootTraits,
    coarse_root_ratio: f64,
    collar: &Collar,
    seed: u32,
    ground_y: impl Fn(f64, f64) -> f64,
) -> Result<Vec<RootRun>> {
    if roots.plate <= 0.0
        || roots.count <= 0.0
        || roots.reach <= 0.0
        || coarse_root_ratio <= 0.0
        || tree.nodes.is_empty()
    {
        return Ok(Vec::new());
    }
    let origin = tree.nodes[0].position;
    let r0 = tree.nodes[0].radius;
    if !r0.is_finite() || r0 <= 0.0 {
        return Ok(Vec::new());
    }
    let v_cap = coarse_root_ratio * rooted_volume(tree) * collar.volume;
    let r_wood = r0 * collar.wood_radius;
    if !v_cap.is_finite() || v_cap <= 0.0 {
        return Ok(Vec::new());
    }
    let trunk_height = tree
        .living()
        .map(|n| n.position.y - origin.y)
        .fold(tree.stood.height - origin.y, f64::max)
        .max(r0);
    let r_section = if collar.wood_radius == 1.0 {
        r0
    } else {
        r_wood
    };
    let sections = collar_sections(r_section, roots, seed);
    if sections.is_empty() {
        return Ok(Vec::new());
    }
    let expected_primaries = sections
        .iter()
        .filter(|s| s.height_b >= MIN_ROOT_RADIUS_M)
        .count();
    let fits = |cand: &[RootRun], wood: f64| -> bool {
        cand.iter().filter(|r| r.parent.is_none()).count() == expected_primaries
            && roots_volume(cand, &ground_y) <= wood
    };
    let fits_budget = |cand: &[RootRun]| fits(cand, v_cap);

    let build = |roots: &RootTraits, reach_scale, anchor_scale| {
        build_with_reach_scale(
            origin,
            r0,
            r_wood,
            trunk_height,
            &sections,
            roots,
            seed,
            reach_scale,
            anchor_scale,
            &ground_y,
        )
    };

    let runs = build(roots, 1.0, 1.0)?;
    if fits_budget(&runs) {
        return Ok(runs);
    }

    // Biomass cap binds: smoothly retract distal reach over (0, 1] while keeping every
    // primary root present and collar `Σ a_k b_k² = plate · r0³` exact.
    let tiny_reach = 1e-4_f64;
    let min_distal = build(roots, tiny_reach, 1.0)?;
    if fits_budget(&min_distal) {
        return most(tiny_reach, min_distal, &fits_budget, &|reach| {
            build(roots, reach, 1.0)
        });
    }

    // Extreme tiny `coarseRootRatio`: retract trunk-core anchor length so collar modulus
    // stays exact whenever geometrically feasible (`v_cap >= minimal collar cone volume`).
    let min_anchor = build(roots, tiny_reach, 0.0)?;
    if fits_budget(&min_anchor) {
        return most(0.0, min_anchor, &fits_budget, &|anchor| {
            build(roots, tiny_reach, anchor)
        });
    }

    // Bare collars, with no fork and too short for a station of the plan. Either
    // one multiplies the volume of so short a root the moment it enters, and the
    // plate would jump with it.
    let bare = RootTraits {
        forking: 0.0,
        reach: roots.reach.max(1e-300),
        ..*roots
    };
    let collars = build(&bare, 1e-8, 0.0)?;

    // The roots of the least wood that pays for a reach draw in to those collars.
    let distal_wood = roots_volume(&min_distal, &ground_y);
    let least = if distal_wood <= roots_volume(&min_anchor, &ground_y) {
        let fits_least = |cand: &[RootRun]| fits(cand, distal_wood);
        most(tiny_reach, min_distal, &fits_least, &|reach| {
            build(roots, reach, 1.0)
        })?
    } else {
        min_anchor
    };
    if fits_budget(&collars) {
        return most(0.0, collars.clone(), &fits_budget, &|size| {
            Ok(drawn_in(&least, &collars, size))
        });
    }

    // The wood cannot pay for the collars asked for, so the plate stops where the
    // wood ends: one size thins every collar, and they carry `size³` of the plate.
    most(
        0.0,
        Vec::new(),
        &|cand| roots_volume(cand, &ground_y) <= v_cap,
        &|size| Ok(thinned(&collars, size, origin.y, &ground_y)),
    )
}

/// The roots of the largest share in `(lo, 1]` that still fit, `best` being those of `lo`.
fn most(
    mut lo: f64,
    mut best: Vec<RootRun>,
    fits: &dyn Fn(&[RootRun]) -> bool,
    roots_at: &dyn Fn(f64) -> Result<Vec<RootRun>>,
) -> Result<Vec<RootRun>> {
    let mut hi = 1.0_f64;
    for _ in 0..16 {
        let mid = 0.5 * (lo + hi);
        let cand = roots_at(mid)?;
        if fits(&cand) {
            lo = mid;
            best = cand;
        } else {
            hi = mid;
        }
    }
    Ok(best)
}

/// `runs` on the same plan with every section, and its height over the soil,
/// `size` times as large.
fn thinned(
    runs: &[RootRun],
    size: f64,
    origin_y: f64,
    ground_y: &impl Fn(f64, f64) -> f64,
) -> Vec<RootRun> {
    let mut runs = runs.to_vec();
    for run in &mut runs {
        if let Some(collar) = &mut run.collar {
            collar.width_a *= size;
            collar.height_b *= size;
        }
        for s in &mut run.samples {
            let soil = origin_y + ground_y(s.position.x, s.position.z);
            s.position.y = lerp(soil, s.position.y, size);
            s.radius *= size;
        }
        measure_along(run);
    }
    runs
}

/// `runs` on the way to the same roots bare, `collars`, which they are at a `size`
/// of zero. The collar stays, what lies inside it draws in to the bare root's
/// start, and what lies past it to the bare root's buried end. A fork thins away
/// on the station it leaves from.
fn drawn_in(runs: &[RootRun], collars: &[RootRun], size: f64) -> Vec<RootRun> {
    // The station over the same spot of the plan: its height differs with the section.
    let nearest = |samples: &[RootSample], to: Vec3| -> usize {
        let at = |i: usize| samples[i].position;
        let off = |i: usize| (at(i).x - to.x).hypot(at(i).z - to.z);
        let all = 0..samples.len();
        all.min_by(|&a, &b| off(a).total_cmp(&off(b))).unwrap_or(0)
    };
    let mut drawn = runs.to_vec();
    for (i, run) in drawn.iter_mut().enumerate() {
        let root = run.parent.map_or(i, |p| p as usize);
        let (whole, bare) = (&runs[root].samples, &collars[root]);
        let [start, .., station, end] = bare.samples[..] else {
            continue;
        };
        let collar = nearest(whole, station.position);
        let fork = run.parent.is_some();
        let from = nearest(whole, run.samples[0].position);
        for (j, s) in run.samples.iter_mut().enumerate() {
            let at = match (fork, j) {
                (true, 0) => from,
                (true, _) => whole.len(),
                (false, _) => j,
            };
            let to = if at < collar { start } else { end };
            if at != collar {
                s.position = to.position + (s.position - to.position) * size;
            }
            if fork {
                s.radius *= size;
            } else if at != collar {
                s.radius = lerp(to.radius, s.radius, size);
            }
        }
        if let (Some(collar), Some(bare)) = (&mut run.collar, bare.collar) {
            collar.reach = lerp(bare.reach, collar.reach, size);
        }
        // As in the layout: stations that meet are one.
        let meet =
            |s: &mut RootSample, kept: &mut RootSample| s.position.distance(kept.position) <= 1e-6;
        run.samples.dedup_by(meet);
        measure_along(run);
    }
    drawn.retain(|run| run.samples.len() >= 2 && run.samples[0].radius >= MIN_ROOT_RADIUS_M);
    drawn
}

/// Sets each sample's way along the run anew from the first one's.
fn measure_along(run: &mut RootRun) {
    for i in 1..run.samples.len() {
        let before = run.samples[i - 1];
        run.samples[i].along = before.along + before.position.distance(run.samples[i].position);
    }
}

#[cfg(test)]
#[path = "roots_tests.rs"]
mod tests;

#[cfg(all(test, feature = "geometry", feature = "json"))]
mod plate_tests;
