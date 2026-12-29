//! Canonical CPU 4-pass directional stress-field bark synthesizer matching `bark_bake.wgsl`.
//!
//! Pass 1: dense craggy axial/helical circumferential-tension fissures, sharp
//!         ridge-bounded cross-cracks, asymmetric lifted flake edges & micro-undercuts,
//!         healed branch-whorl knot deflection, ragged horizontally-taut torn lenticels,
//!         and rough cork grain.
//! Pass 2: directional slope-blur erosion, multi-scale Laplacian curvature,
//!         and 8-direction multi-radius horizon cavity AO.
//! Pass 3: Scharr normal, eroded height, cavity AO, biological roughness,
//!         crustose lichen rosettes, plate/fibre contrast, and flecking.
//! Pass 4: periodic 4×4 symmetric tent mip chain with Toksvig normal-variance
//!         roughness preservation.

use super::strips::torn_strips;
use super::threads::*;
use super::{clamp01, dequantize_unorm8, fract, mix, pack_rgba8, smoothstep, BakedMapPair};
use crate::inputs::{bark_papery, BarkBakeInputs};

const TAU: f32 = 6.28318530718;

/// `bark_bake.wgsl::COURSE`: the share of the map's height each repeat around
/// the stem starts above the one before, as bricks are laid.
const COURSE: f32 = 0.38;

/// The whole rows a layer of `rows` climbs from one repeat to the next.
#[inline]
fn climb(rows: f32) -> f32 {
    (COURSE * rows + 0.5).floor()
}

/// A point of the map in a layer's own cells, upright on the wood to within
/// half a row.
#[inline]
pub(super) fn laid(ux: f32, uy: f32, cx: f32, cy: f32) -> [f32; 2] {
    [ux * cx, uy * cy - climb(cy) * ux]
}

/// `laid`, back.
#[inline]
pub(super) fn unlaid(px: f32, py: f32, cx: f32, cy: f32) -> [f32; 2] {
    let x = px / cx;
    [x, (py + climb(cy) * x) / cy]
}

#[inline]
pub(super) fn site(cx: f32, cy: f32, px: f32, py: f32) -> f32 {
    let pi_x = px.round() as i32;
    let pi_y = py.round() as i32;
    let ci_x = cx.round() as i32;
    let ci_y = cy.round() as i32 + ci_x.div_euclid(pi_x) * climb(py) as i32;
    let qx = (((ci_x % pi_x) + pi_x) % pi_x) as u32;
    let qy = (((ci_y % pi_y) + pi_y) % pi_y) as u32;
    let mut h = qx
        .wrapping_mul(0x9e3779b9u32)
        .wrapping_add(qy.wrapping_mul(0x85ebca6bu32))
        .wrapping_add(0x68bc21ebu32);
    h = (h ^ (h >> 16)).wrapping_mul(0x7feb352du32);
    h = (h ^ (h >> 15)).wrapping_mul(0x846ca68bu32);
    (h ^ (h >> 16)) as f32 * (2.0 / 4294967296.0) - 1.0
}

#[inline]
pub(super) fn site01(cx: f32, cy: f32, px: f32, py: f32) -> f32 {
    0.5 + 0.5 * site(cx, cy, px, py)
}

#[inline]
fn retained(pixel: f32) -> f32 {
    1.0 - smoothstep(0.27, 0.86, pixel)
}

#[inline]
pub(super) fn band(ux: f32, uy: f32, cx: f32, cy: f32, px: f32, py: f32) -> f32 {
    let keep = retained((px * cx).max(py * cy));
    if keep <= 0.0 {
        return 0.0;
    }
    let [qx, qy] = laid(ux, uy, cx, cy);
    let ix = qx.floor();
    let iy = qy.floor();
    let fx = qx - ix;
    let fy = qy - iy;
    let tx = fx * fx * (3.0 - 2.0 * fx);
    let ty = fy * fy * (3.0 - 2.0 * fy);
    let a = site(ix, iy, cx, cy);
    let b = site(ix + 1.0, iy, cx, cy);
    let c = site(ix, iy + 1.0, cx, cy);
    let d = site(ix + 1.0, iy + 1.0, cx, cy);
    keep * mix(mix(a, b, tx), mix(c, d, tx), ty)
}

/// `bark_bake.wgsl::start`: the height a column starts at, in rows.
#[inline]
fn start(column: f32, columns: f32, salt: f32) -> f32 {
    let own = column - columns * (column / columns).floor();
    fract(0.618034 * own + 0.15 * site(own + salt, 0.0, columns, 1.0))
}

/// `bark_bake.wgsl::swell`: a slow swell whose columns share no rows.
#[inline]
fn swell(ux: f32, uy: f32, cx: f32, cy: f32, px: f32, py: f32) -> f32 {
    let keep = retained((px * cx).max(py * cy));
    if keep <= 0.0 {
        return 0.0;
    }
    let [qx, qy] = laid(ux, uy, cx, cy);
    let column = qx.floor();
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let [a, b] = [column, column + 1.0].map(|c| {
        let y = qy - start(c, cx, 61.0 + cy);
        let row = y.floor();
        let (low, high) = (site(c, row, cx, cy), site(c, row + 1.0, cx, cy));
        mix(low, high, ease(y - row))
    });
    keep * mix(a, b, ease(qx - column))
}

#[inline]
fn stress_knot_warp(ux: f32, uy: f32) -> [f32; 3] {
    let cx = 2.0f32;
    let cy = 2.0f32;
    let [px, py] = laid(ux, uy, cx, cy);
    let bx = px.floor();
    let by = py.floor();
    let mut wx = 0.0f32;
    let mut wy = 0.0f32;
    let mut callus = 0.0f32;
    for y in -1..=1 {
        for x in -1..=1 {
            let ix = bx + x as f32;
            let iy = by + y as f32;
            let live = smoothstep(0.42, 0.78, site01(ix + 41.0, iy + 13.0, cx, cy));
            if live <= 0.001 {
                continue;
            }
            let jx = site(ix + 7.0, iy + 19.0, cx, cy);
            let jy = site(ix + 23.0, iy + 3.0, cx, cy);
            let dx = px - ix - 0.5 - 0.28 * jx;
            let dy = py - iy - 0.5 - 0.28 * jy;
            let ex = dx * 1.25;
            let ey = dy * 1.85;
            let r2 = ex * ex + ey * ey;
            if r2 < 0.56 {
                let r = (r2 + 0.0025).sqrt();
                let env = (-5.8 * r2).exp() * live;
                wx += (dx / r.max(0.08)) * env * 0.026;
                wy += -dy * env * 0.020;
                let eye_pit = (-22.0 * r2).exp();
                callus -= live * 0.065 * eye_pit;
            }
        }
    }
    [wx, wy, callus]
}

/// Physical bark atlas tile dimensions (metres), matching `material_math.wgsl::bark_tile_size`.
#[inline]
pub fn bark_tile_size(ridge: f32, elongation: f32) -> [f32; 2] {
    bake_tile_size(ridge, (1.0 + elongation) / 4.44)
}

/// `bark_bake.wgsl::bake_tile_size`: `stretch` is the map's height on the wood
/// over the 4:3 it is baked for.
#[inline]
fn bake_tile_size(ridge: f32, stretch: f32) -> [f32; 2] {
    let tile_x = (ridge * 12.0).clamp(0.36, 1.44);
    [tile_x, tile_x * (4.0 / 3.0) * stretch]
}

#[inline]
pub(crate) fn anastomosing_ridge_field(
    qx: f32,
    qy: f32,
    cx: f32,
    cy: f32,
    aniso: f32,
    seed_off: f32,
) -> ([f32; 4], f32) {
    let [px, py] = laid(qx, qy, cx, cy);
    // Each column's own cell and the place in it, left to right.
    let columns = [-1.0f32, 0.0, 1.0].map(|x| {
        let bx = px.floor() + x;
        let y = py - start(bx, cx, seed_off + 43.0);
        (bx, y.floor(), px - bx, y - y.floor())
    });

    let mut best_d2 = 1e9f32;
    let mut best_rx = 0.0f32;
    let mut best_ry = 0.0f32;
    let mut best_ix = 0.0f32;
    let mut best_iy = 0.0f32;

    for y in -2..=2 {
        for (ix, by, fx, fy) in columns {
            let oy = y as f32;
            let iy = by + oy;
            let jx = 0.38 * site(ix + seed_off + 3.0, iy + 11.0, cx, cy);
            let jy = 0.38 * site(ix + 17.0, iy + seed_off + 29.0, cx, cy);
            let rx = 0.5 + jx - fx;
            let ry = oy + 0.5 + jy - fy;
            let rmx = rx;
            let rmy = ry * aniso;
            let d2 = rmx * rmx + rmy * rmy;
            if d2 < best_d2 {
                best_d2 = d2;
                best_rx = rx;
                best_ry = ry;
                best_ix = ix;
                best_iy = iy;
            }
        }
    }

    let mut edge_dist = 1e9f32;
    let mut across = 0.0f32;
    let mrx = best_rx;
    let mry = best_ry * aniso;
    for y in -2..=2 {
        for (ix, by, fx, fy) in columns {
            let oy = y as f32;
            let iy = by + oy;
            let dx_id = ix - best_ix;
            let dy_id = iy - best_iy;
            if dx_id * dx_id + dy_id * dy_id < 0.5 {
                continue;
            }
            let jx = 0.38 * site(ix + seed_off + 3.0, iy + 11.0, cx, cy);
            let jy = 0.38 * site(ix + 17.0, iy + seed_off + 29.0, cx, cy);
            let rx = 0.5 + jx - fx;
            let ry = oy + 0.5 + jy - fy;
            let rmx = rx;
            let rmy = ry * aniso;
            let diff_x = rmx - mrx;
            let diff_y = rmy - mry;
            let diff_len = (diff_x * diff_x + diff_y * diff_y).sqrt();
            if diff_len > 1e-5 {
                let d = (0.5 * (mrx + rmx) * diff_x + 0.5 * (mry + rmy) * diff_y) / diff_len;
                if d < edge_dist {
                    edge_dist = d;
                    across = diff_x.abs() / diff_len;
                }
            }
        }
    }

    let cell_seed = site(best_ix + seed_off + 71.0, best_iy + 37.0, cx, cy);
    let cell = [
        edge_dist.max(0.0),
        (-best_rx).clamp(-0.5, 0.5),
        (-best_ry).clamp(-0.5, 0.5),
        cell_seed,
    ];
    (cell, across)
}

#[inline]
pub(crate) fn cross_check_field(
    cell_u: f32,
    cell_v: f32,
    cell_seed: f32,
    edge_dist: f32,
    warp_y: f32,
) -> [f32; 3] {
    let slant = 0.44 * cell_seed;
    let y_line = cell_v + slant * cell_u + warp_y;
    let c1 = -0.19 + 0.15 * (cell_seed * 11.3).sin();
    let c2 = 0.23 + 0.14 * (cell_seed * 7.9).cos();
    let d1 = (y_line - c1).abs();
    let d2 = (y_line - c2).abs();
    let best_d = d1.min(d2);
    let (signed_d, idx_bias) = if d1 <= d2 {
        (y_line - c1, 0.0)
    } else {
        (y_line - c2, 1.7)
    };
    let presence = smoothstep(-0.62, 0.20, (cell_seed * 19.7 + idx_bias).sin());
    let full_cut = smoothstep(-0.35, 0.25, (cell_seed * 13.1 + idx_bias).cos());
    let blind_reach = smoothstep(0.46, 0.06, edge_dist);
    let edge_guard = smoothstep(0.025, 0.11, edge_dist);
    let taper = presence * mix(blind_reach, 1.0, full_cut) * edge_guard;
    [best_d, signed_d, taper]
}

#[inline]
fn ridge_plateau(edge: f32) -> f32 {
    let cliff = smoothstep(0.025, 0.14, edge);
    let shoulder = smoothstep(0.11, 0.30, edge);
    let crown = smoothstep(0.24, 0.52, edge);
    0.54 * cliff + 0.27 * shoulder + 0.19 * crown - 0.52
}

#[inline]
fn terrace_steps(edge: f32, strata_seed: f32) -> f32 {
    let base = smoothstep(0.012, 0.26, edge);
    let levels = 3.6 + 0.7 * strata_seed;
    let scaled = base * levels;
    let step_h = (scaled.floor() + smoothstep(0.0, 0.24, fract(scaled))) / levels;
    let flank = smoothstep(0.012, 0.065, edge) * (1.0 - smoothstep(0.16, 0.38, edge));
    (step_h - base) * flank
}

#[inline]
fn torn_lenticels(
    ux: f32,
    uy: f32,
    med: f32,
    chips: f32,
    splinters: f32,
    grit: f32,
    px: f32,
    py: f32,
) -> [f32; 3] {
    let mut slit_sum = 0.0f32;
    let mut rim_sum = 0.0f32;
    let mut mask_sum = 0.0f32;

    {
        let (rx, ry) = (5.0f32, 31.0f32);
        let [p_x, p_y] = laid(ux, uy, rx, ry);
        let p_x = p_x + 0.025 * med;
        let p_y = p_y + 0.045 * chips + 0.035 * splinters;
        let bx = p_x.floor();
        let by = p_y.floor();
        let fx = p_x - bx;
        let fy = p_y - by;
        let live = smoothstep(0.36, 0.62, site01(bx + 3.0, by + 7.0, rx, ry));
        let half_len = mix(0.22, 0.46, site01(bx + 11.0, by + 17.0, rx, ry));
        let cx = 0.5 + 0.18 * site(bx + 19.0, by + 29.0, rx, ry);
        let cy = 0.5 + 0.24 * site(bx + 31.0, by + 5.0, rx, ry);
        let dx = (fx - cx).abs() / half_len.max(0.08);
        let end_tear = 1.0 - smoothstep(0.46, 0.98, dx + 0.26 * chips + 0.18 * grit);
        let half_thick = mix(0.055, 0.150, end_tear) * (1.0 + 0.38 * splinters);
        let dy = fy - cy;
        let ady = dy.abs();
        let slit = live * end_tear * (1.0 - smoothstep(0.20 * half_thick, 0.88 * half_thick, ady));
        let rim_band = smoothstep(0.65 * half_thick, 1.35 * half_thick, ady)
            * (1.0 - smoothstep(1.35 * half_thick, 2.55 * half_thick, ady));
        let lip_asym = mix(0.45, 1.15, smoothstep(-0.07, 0.07, dy));
        slit_sum += slit;
        rim_sum += live * end_tear * rim_band * lip_asym;
        mask_sum += slit * (0.82 + 0.18 * end_tear);
    }

    {
        let (rx, ry) = (9.0f32, 67.0f32);
        let [p_x, p_y] = laid(ux, uy, rx, ry);
        let p_x = p_x + 0.02 * chips;
        let p_y = p_y + 0.04 * splinters + 0.03 * grit;
        let bx = p_x.floor();
        let by = p_y.floor();
        let fx = p_x - bx;
        let fy = p_y - by;
        let live = smoothstep(0.42, 0.68, site01(bx + 13.0, by + 23.0, rx, ry));
        let half_len = mix(0.18, 0.44, site01(bx + 37.0, by + 41.0, rx, ry));
        let cx = 0.5 + 0.20 * site(bx + 43.0, by + 11.0, rx, ry);
        let cy = 0.5 + 0.22 * site(bx + 53.0, by + 17.0, rx, ry);
        let dx = (fx - cx).abs() / half_len.max(0.08);
        let end_tear = 1.0 - smoothstep(0.40, 0.96, dx + 0.30 * splinters + 0.20 * grit);
        let half_thick = mix(0.045, 0.135, end_tear);
        let ady = (fy - cy).abs();
        let slit = live * end_tear * (1.0 - smoothstep(0.20 * half_thick, 0.85 * half_thick, ady));
        let rim = live
            * end_tear
            * smoothstep(0.68 * half_thick, 1.35 * half_thick, ady)
            * (1.0 - smoothstep(1.35 * half_thick, 2.50 * half_thick, ady));
        slit_sum += 0.72 * slit;
        rim_sum += 0.55 * rim;
        mask_sum += 0.70 * slit;
    }

    let keep = retained((px * 9.0).max(py * 67.0));
    [
        clamp01(slit_sum) * keep,
        clamp01(rim_sum) * keep,
        clamp01(mask_sum) * keep,
    ]
}

#[inline]
fn rosette_field(ux: f32, uy: f32, cx: f32, cy: f32, micro_warp: f32) -> f32 {
    let [px, py] = laid(ux, uy, cx, cy);
    let bx = px.floor();
    let by = py.floor();
    let mut best = 0.0f32;
    for y in -1..=1 {
        for x in -1..=1 {
            let ix = bx + x as f32;
            let iy = by + y as f32;
            let jx = site(ix + 19.0, iy + 7.0, cx, cy);
            let jy = site(ix + 5.0, iy + 23.0, cx, cy);
            let phase = site(ix + 31.0, iy + 17.0, cx, cy) * TAU;
            let radius_bias = site01(ix + 13.0, iy + 29.0, cx, cy);
            let dx = px - ix - 0.5 - 0.38 * jx;
            let dy = py - iy - 0.5 - 0.38 * jy;
            let dist = (dx * dx + dy * dy).sqrt();
            let ang = dy.atan2(dx);
            let lobes = 1.0
                + 0.20 * (5.0 * ang + phase).cos()
                + 0.13 * (8.0 * ang - 1.7 * phase).sin()
                + 0.08 * micro_warp;
            let r_norm = dist / (0.32 * lobes * (0.65 + 0.65 * radius_bias)).max(0.05);
            let score = (1.0 - r_norm.clamp(0.0, 1.5)) * (0.55 + 0.45 * radius_bias);
            best = best.max(score);
        }
    }
    best
}

#[inline]
fn colony(field: f32, coverage: f32, keep: f32) -> f32 {
    let mask = mix(
        smoothstep(0.58, 0.80, field),
        smoothstep(0.10, 0.34, field),
        coverage,
    );
    mix(mix(0.034, 0.33, coverage), mask, keep)
}

#[inline]
fn synthesize_height(ux: f32, uy: f32, px: f32, py: f32, v: &[f32; 16]) -> [f32; 4] {
    let px_x = v[0];
    let px_y = v[1];
    let px_z = v[2];
    let py_w = v[7];
    let pz_x = v[8];
    let pz_w = v[11];

    let ridged = smoothstep(0.0, 0.02, px_x);
    let broad = px_x / (0.026 + px_x);
    let long_plate = px_y / (0.065 + px_y);
    let scales = px_y / (0.018 + px_y);
    let wide = smoothstep(0.010, 0.044, px_x);
    let loose = bark_papery(pz_w, px_z);
    let skin = loose * long_plate * smoothstep(0.0, 0.002, px_x);

    let coarse = swell(ux, uy, 5.0, 3.0, px, py);
    let med = swell(ux, uy, 17.0, 11.0, px, py);
    let chips = band(ux, uy, 47.0, 41.0, px, py);
    let splinters = band(ux, uy, 127.0, 59.0, px, py);
    let grit = band(ux, uy, 223.0, 197.0, px, py);
    let oblique = band(ux + uy, 2.0 * uy, 11.0, 4.0, px, py);
    let knot = stress_knot_warp(ux, uy);

    let weave = 0.040 * swell(ux + 0.37, uy, 5.0, 2.0, px, py);
    let sway = v[12].min(1.0);
    let drift_x = sway
        * (weave * (1.0 - 0.65 * loose)
            + 0.022 * coarse
            + 0.013 * med
            + 0.009 * oblique
            + knot[0] * (1.0 - 0.65 * loose));
    let drift_y =
        0.026 * swell(ux, uy, 6.0, 4.0, px, py) + 0.007 * med + knot[1] * (1.0 - 0.65 * loose);
    let qx = ux + drift_x;
    let qy = uy + drift_y;

    let aniso_pri = mix(1.08, 0.80, long_plate);
    let aniso_sec = mix(1.18, 0.88, long_plate);
    let primary = anastomosing_ridge_field(qx, qy, 10.0, 3.0, aniso_pri, 0.0).0;
    let secondary = anastomosing_ridge_field(qx + 0.17, qy + 0.31, 16.0, 7.0, aniso_sec, 53.0).0;

    let pri_open = mix(0.72, 1.28, 0.5 + 0.5 * swell(qx, qy, 7.0, 5.0, px, py));
    let sec_open = mix(
        0.76,
        1.24,
        0.5 + 0.5 * swell(qx + 0.31, qy + 0.13, 11.0, 7.0, px, py),
    );

    let edge_tear = 0.020 * med + 0.012 * oblique;
    let pri_edge = (primary[0] / pri_open + edge_tear).max(0.0);
    let sec_edge = (secondary[0] / sec_open + 0.016 * med).max(0.0);

    let sec_gate = smoothstep(0.08, 0.26, primary[0])
        * smoothstep(-0.42, 0.34, swell(qx, qy, 9.0, 5.0, px, py) + 0.22 * med);

    let cross_warp_pri = 0.16 * oblique + 0.11 * med + 0.05 * chips;
    let cross_warp_sub = 0.14 * oblique + 0.10 * med + 0.04 * chips;
    let cross_pri = cross_check_field(primary[1], primary[2], primary[3], pri_edge, cross_warp_pri);
    let cross_sub = cross_check_field(
        secondary[1],
        secondary[2],
        secondary[3],
        sec_edge,
        cross_warp_sub,
    );

    let pri_cross_edge = (cross_pri[0] + 0.018 * med + 0.010 * oblique).max(0.0);
    let sub_cross_edge = (cross_sub[0] + 0.014 * med + 0.008 * oblique).max(0.0);

    let pri_plateau = ridge_plateau(pri_edge) * smoothstep(0.0, 0.012, px_y);
    let sec_plateau = ridge_plateau(sec_edge) * sec_gate;

    let pri_slit = 1.0 - smoothstep(0.012, 0.125, pri_edge);
    let sec_slit = (1.0 - smoothstep(0.010, 0.100, sec_edge)) * sec_gate;
    let cross_pri_slit = (1.0 - smoothstep(0.010, 0.095, pri_cross_edge)) * cross_pri[2];
    let cross_sub_slit = (1.0 - smoothstep(0.010, 0.085, sub_cross_edge)) * cross_sub[2] * sec_gate;

    let ridge_seed = primary[3];
    let peel_sign = if ridge_seed >= 0.0 { 1.0 } else { -1.0 };
    let peel_polarity = smoothstep(-0.10, 0.10, primary[1] * peel_sign)
        * smoothstep(0.05, 0.35, ridge_seed.abs())
        * smoothstep(0.012, 0.075, pri_edge);
    let lifted_flank =
        (smoothstep(0.022, 0.078, pri_edge) - smoothstep(0.085, 0.22, pri_edge)) * peel_polarity;
    let undercut_pocket = (1.0 - smoothstep(0.0, 0.050, pri_edge)) * peel_polarity;
    let strata_detail = terrace_steps(pri_edge, ridge_seed)
        * (1.0 - 0.55 * peel_polarity)
        * smoothstep(0.0, 0.012, px_y)
        + 0.78 * scales * terrace_steps(sec_edge, 0.5 * med) * sec_gate;

    let shingle_lip = (smoothstep(0.016, 0.080, pri_cross_edge)
        - smoothstep(0.080, 0.21, pri_cross_edge))
        * smoothstep(-0.06, 0.16, cross_pri[1])
        * cross_pri[2];
    let sub_shingle = (smoothstep(0.014, 0.070, sub_cross_edge)
        - smoothstep(0.070, 0.19, sub_cross_edge))
        * smoothstep(-0.06, 0.16, cross_sub[1])
        * cross_sub[2]
        * sec_gate;
    let ridge_undul = swell(qx, qy, 9.0, 4.0, px, py);
    let plate_proud = (0.06 * ridge_seed + 0.10 * ridge_undul + 0.07 * oblique)
        * smoothstep(0.025, 0.12, pri_edge);

    let spine = swell(qx, qy, 10.0, 3.0, px, py);
    let forks_meso = swell(qx, qy, 19.0, 7.0, px, py);
    let forks = band(qx, qy, 47.0, 13.0, px, py);
    let oblique_crack = band(qx + qy, 2.0 * qy, 10.0, 3.0, px, py);

    let tension_line = (spine + 0.26 * forks_meso + 0.18 * oblique_crack).abs();
    let v_fissure =
        (1.0 - smoothstep(0.008, 0.14, tension_line)) * smoothstep(0.04, 0.15, pri_edge);
    let fracture_var = smoothstep(-0.50, 0.40, forks_meso + 0.35 * med);

    let bridge_zone =
        smoothstep(0.004, 0.028, pri_edge) * (1.0 - smoothstep(0.032, 0.13, pri_edge));
    let bridge_fine = smoothstep(
        0.02,
        0.56,
        0.55 * (1.0 - band(qx, qy, 173.0, 17.0, px, py).abs())
            + 0.45 * (1.0 - band(qx, qy, 311.0, 29.0, px, py).abs())
            - 0.34,
    );
    let craze_a = 1.0
        - smoothstep(
            0.012,
            0.115,
            band(qx + 0.04 * splinters, qy, 79.0, 19.0, px, py).abs(),
        );
    let craze_b = 1.0
        - smoothstep(
            0.010,
            0.095,
            band(qx, qy + 0.04 * chips, 23.0, 83.0, px, py).abs(),
        );
    let plate_craze = smoothstep(0.05, 0.16, pri_edge) * (0.58 * craze_a + 0.42 * craze_b);
    let rough_cork = 0.55 * (1.0 - band(qx, qy, 157.0, 37.0, px, py).abs())
        + 0.45 * band(qx, qy, 277.0, 109.0, px, py);

    let eff_grain = pz_x * py_w / (0.001 + py_w);
    let fibrous = smoothstep(0.0, 0.10, eff_grain);
    let oak_furrow = fibrous.max(smoothstep(0.052, 0.14, px_y));

    let meso_steps_h = mix(0.55, 1.0, oak_furrow)
        * (0.135 * strata_detail
            + 0.105 * lifted_flank
            + 0.075 * shingle_lip
            + 0.055 * scales * sub_shingle);
    let ridge_h = mix(0.24, 0.34 + 0.18 * broad, oak_furrow) * pri_plateau
        + plate_proud * mix(0.55, 0.92, oak_furrow)
        + 0.09 * coarse * mix(0.45, 1.0, oak_furrow)
        + 0.10 * spine * oak_furrow
        + knot[2] * mix(0.45, 1.0, oak_furrow)
        + meso_steps_h
        - (0.11 + 0.11 * wide) * oak_furrow * v_fissure
        - mix(0.06, 0.22, oak_furrow) * pri_slit * (0.52 + 0.48 * fracture_var)
        - mix(0.04, 0.11, oak_furrow) * undercut_pocket
        - mix(0.07, 0.20, oak_furrow) * cross_pri_slit;

    let plate_h = mix(0.68 * scales, scales, oak_furrow)
        * (mix(0.28, 0.34 - 0.16 * long_plate, oak_furrow) * sec_plateau
            - mix(0.07, 0.14, oak_furrow) * sec_slit
            - mix(0.08, 0.14, oak_furrow) * cross_sub_slit);

    let lent = torn_lenticels(ux, uy, med, chips, splinters, grit, px, py);
    let peel_band = band(
        ux + 0.006 * med,
        uy + 0.004 * coarse + 0.002 * chips,
        5.0,
        27.0,
        px,
        py,
    );
    let peel_edge = peel_band + 0.14 * splinters + 0.08 * grit;
    let paper_curl = smoothstep(0.16, 0.42, peel_edge) - 1.60 * smoothstep(0.42, 0.62, peel_edge);
    let paper_fine = band(ux, uy + 0.002 * med, 13.0, 149.0, px, py);
    let paper_tear = smoothstep(0.30, 0.65, peel_edge);

    let bark_h = ridged * ((ridge_h + plate_h) * (1.0 - loose) + skin * paper_curl * 0.030);

    let grain_on = eff_grain;
    let fibre = mix(
        band(qx, qy, 237.0, 53.0, px, py),
        band(qx, qy, 127.0, 29.0, px, py),
        py_w / (0.005 + py_w),
    );
    let rx = ux + 0.012 * coarse;
    let ry = uy + 0.004 * chips;
    let bundles = swell(rx, ry, 48.0, 12.0, px, py);
    let folds = swell(rx, ry, 18.0, 6.0, px, py);
    let creases = band(rx, ry, 7.0, 38.0, px, py);
    let strand = band(rx + 0.0012 * forks, ry, 383.0, 71.0, px, py);
    let amount = grain_on * (1.0 - 0.50 * wide);
    let grain =
        amount * (0.38 * fibre + 0.20 * grit + 1.25 * bundles + 1.08 * folds + 0.48 * creases);
    let threads = amount * (0.88 * fibre + 0.96 * strand + 0.34 * splinters);

    let split_line = (forks + 0.25 * splinters + 0.15 * strand).abs();
    let split_mask = (1.0 - smoothstep(0.01, 0.15, split_line)) * smoothstep(-0.45, 0.40, chips);
    let dry = scales * ridged * (1.0 - loose);
    let fray = dry * (0.32 * strand + 0.20 * grit + 0.04 - 0.85 * split_mask);

    let mut total_h = bark_h + 0.060 * grain + 0.022 * loose * (0.75 * lent[1] - 1.40 * lent[0]);
    let micro_relief = ridged
        * (1.0 - loose)
        * (0.50 * bridge_zone * bridge_fine
            + 0.65 * strata_detail
            + 0.44 * lifted_flank
            + 0.16 * shingle_lip
            + 0.26 * scales * sub_shingle
            - 0.40 * plate_craze
            + 0.28 * (rough_cork - 0.25));
    let mut fibre_signal = grain
        + threads
        + fray
        + loose
            * (0.34 * lent[1] - 0.78 * lent[2] + 0.24 * skin * paper_curl + 0.14 * paper_fine
                - 0.34 * skin * paper_tear)
        + 0.48 * micro_relief;

    let mut plate_tone = ridged
        * (1.0 - loose)
        * (0.06 * ridge_seed * smoothstep(0.02, 0.12, pri_edge)
            + 0.09 * swell(qx, qy, 9.0, 5.0, px, py)
            + 0.06 * med);

    let share = v[13] * ridged * (1.0 - loose);
    let mut hairs = 0.0;
    if v[13] > 0.0 {
        let strips = torn_strips([ux, uy], [px, py], v[13], v[12]);
        total_h = mix(total_h, strips[0], share);
        fibre_signal = mix(fibre_signal, 0.6 * strips[1], share);
        plate_tone = mix(plate_tone, 0.22 * strips[2], share);
        hairs = strips[3];
    }

    let fleck_hi = band(ux, uy, 317.0, 293.0, px, py);
    let fleck_pin = band(ux + 0.13, uy + 0.29, 461.0, 419.0, px, py);
    let mut micro_fleck =
        (0.34 * chips + 0.34 * grit + 0.24 * fleck_hi + 0.18 * fleck_pin + 0.22 * fibre * grain_on)
            * smoothstep(0.0, 0.002, px_x + py_w * pz_x);

    micro_fleck = mix(micro_fleck, hairs, share);

    [total_h, fibre_signal, plate_tone, micro_fleck]
}

/// `bark_bake.wgsl::fissures`: the map of bark that is a stack of layers.
fn fissures(ux: f32, uy: f32, px: f32) -> [f32; 4] {
    let slow = |x: f32, y: f32, cx: f32, cy: f32| swell(x, y, cx, cy, px, px);
    let coarse = slow(ux, uy, 5.0, 3.0);
    let med = slow(ux, uy, 17.0, 11.0);
    let chips = band(ux, uy, 47.0, 41.0, px, px);
    let oblique = band(ux + uy, 2.0 * uy, 11.0, 4.0, px, px);
    let qx = ux + 0.030 * coarse + 0.016 * med + 0.004 * chips;
    let qy = uy + 0.030 * slow(ux, uy, 6.0, 4.0) + 0.012 * med;
    let (net, across) = anastomosing_ridge_field(qx, qy, 10.0, 3.0, 0.80, 0.0);
    let upright = smoothstep(0.35, 0.95, across);
    let gape = slow(ux + 0.21, uy + 0.43, 7.0, 4.0) + 0.35 * oblique;
    let open = upright * smoothstep(-0.75, 0.35, gape);
    let wide = mix(0.22, 1.0, open);
    let edge = (net[0] + 0.016 * med + 0.010 * chips).max(0.0);
    let reach = wide * (0.20 + 0.20 * smoothstep(-0.6, 0.7, coarse + 0.5 * med));
    let slit = 1.0 - smoothstep(0.25, 1.0, edge / (0.055 * wide + 0.008));
    let bank = 1.0 - smoothstep(0.12, 1.0, edge / reach);
    let deep = mix(mix(0.08, 0.35, upright), 1.0, open);
    let crown = 0.10 + 0.05 * net[3] * smoothstep(0.05, 0.3, net[0]);
    [
        crown - deep * (0.24 * slit + 0.30 * bank),
        0.0,
        0.05 * coarse,
        0.0,
    ]
}

/// `bark_bake.wgsl::bark_field`.
fn bark_field(ux: f32, uy: f32, px: f32, v: &[f32; 16]) -> [f32; 4] {
    let layered = v[14];
    if layered <= 0.0 {
        return synthesize_height(ux, uy, px, px, v);
    }
    let cut = fissures(ux, uy, px);
    if layered >= 1.0 {
        return cut;
    }
    let whole = synthesize_height(ux, uy, px, px, v);
    std::array::from_fn(|k| mix(whole[k], cut[k], layered))
}

#[inline]
fn wrap_idx(x: i32, y: i32, e: i32) -> usize {
    let wx = ((x % e) + e) % e;
    let wy = ((y % e) + e) % e;
    (wy * e + wx) as usize
}

#[inline]
fn sample_wrap_h(buf: &[[f32; 4]], px: f32, py: f32, e: i32) -> f32 {
    let fx = px.floor();
    let fy = py.floor();
    let tx = px - fx;
    let ty = py - fy;
    let ix = fx as i32;
    let iy = fy as i32;
    let a = buf[wrap_idx(ix, iy, e)][0];
    let b = buf[wrap_idx(ix + 1, iy, e)][0];
    let c = buf[wrap_idx(ix, iy + 1, e)][0];
    let d = buf[wrap_idx(ix + 1, iy + 1, e)][0];
    mix(mix(a, b, tx), mix(c, d, tx), ty)
}

/// Synthesizes canonical 4-pass stress-field bark RGBA8 maps at `edge` (power of two,
/// e.g. 1024), optionally including the full periodic 4×4 tent Toksvig mip chain.
pub fn bake_bark_maps(inputs: &BarkBakeInputs, edge: u32, include_mips: bool) -> BakedMapPair {
    assert!(
        edge >= 4 && edge.is_power_of_two(),
        "edge must be power-of-two >= 4"
    );
    let e = edge as usize;
    let ei = edge as i32;
    let footprint = 1.0 / (edge as f32);
    let v = &inputs.values;

    let mut height_buf = vec![[0.0f32; 4]; e * e];
    height_buf
        .par_chunks_mut(e)
        .enumerate()
        .for_each(|(y, row)| {
            let uy = (y as f32 + 0.5) * footprint;
            for (x, dst) in row.iter_mut().enumerate() {
                let ux = (x as f32 + 0.5) * footprint;
                *dst = bark_field(ux, uy, footprint, v);
            }
        });

    let ridged = smoothstep(0.0, 0.02, v[0]);
    let loose = bark_papery(v[11], v[2]);
    let eff_grain = v[8] * v[7] / (0.001 + v[7]);
    let oak_furrow = smoothstep(0.0, 0.10, eff_grain).max(smoothstep(0.052, 0.14, v[1]));
    let fracture_amt = ridged * (1.0 - loose) * mix(0.32, 1.0, oak_furrow);
    let cavity_strength = v[6];

    const DIRS: [(i32, i32, f32); 8] = [
        (1, 0, 1.0),
        (-1, 0, 1.0),
        (0, 1, 1.0),
        (0, -1, 1.0),
        (1, 1, 0.7071),
        (-1, 1, 0.7071),
        (1, -1, 0.7071),
        (-1, -1, 0.7071),
    ];

    let mut curv_buf = vec![[0.0f32; 4]; e * e];
    curv_buf.par_chunks_mut(e).enumerate().for_each(|(y, row)| {
        let yi = y as i32;
        for (x, dst) in row.iter_mut().enumerate() {
            let xi = x as i32;
            let center = height_buf[y * e + x];
            let h0 = center[0];

            let h_tl = height_buf[wrap_idx(xi - 1, yi - 1, ei)][0];
            let h_t = height_buf[wrap_idx(xi, yi - 1, ei)][0];
            let h_tr = height_buf[wrap_idx(xi + 1, yi - 1, ei)][0];
            let h_l = height_buf[wrap_idx(xi - 1, yi, ei)][0];
            let h_r = height_buf[wrap_idx(xi + 1, yi, ei)][0];
            let h_bl = height_buf[wrap_idx(xi - 1, yi + 1, ei)][0];
            let h_b = height_buf[wrap_idx(xi, yi + 1, ei)][0];
            let h_br = height_buf[wrap_idx(xi + 1, yi + 1, ei)][0];
            let gx =
                (3.0 * (h_tr - h_tl) + 10.0 * (h_r - h_l) + 3.0 * (h_br - h_bl)) * (1.0 / 32.0);
            let gy =
                (3.0 * (h_bl - h_tl) + 10.0 * (h_b - h_t) + 3.0 * (h_br - h_tr)) * (1.0 / 32.0);
            let g_len = (gx * gx + gy * gy).sqrt();

            let mut eroded = h0;
            if fracture_amt > 0.001 && g_len > 1e-4 {
                let dx = gx / g_len;
                let dy = gy / g_len;
                let jitter = 0.82 + 0.36 * clamp01(0.5 + 0.8 * center[2]);
                let mut min_h = h0;
                let radii = [1.5f32, 3.5, 6.0];
                for (i, &rad) in radii.iter().enumerate() {
                    let s = sample_wrap_h(
                        &height_buf,
                        xi as f32 - dx * (rad * jitter),
                        yi as f32 - dy * (rad * jitter),
                        ei,
                    );
                    min_h = min_h.min(mix(h0, s, 0.60 - 0.12 * i as f32));
                }
                let slope_weight = smoothstep(0.004, 0.045, g_len) * fracture_amt;
                eroded = mix(h0, min_h, 0.48 * slope_weight);
            }

            let avg1 = 0.25 * (h_l + h_r + h_t + h_b);
            let avg3 = 0.25
                * (height_buf[wrap_idx(xi - 3, yi, ei)][0]
                    + height_buf[wrap_idx(xi + 3, yi, ei)][0]
                    + height_buf[wrap_idx(xi, yi - 3, ei)][0]
                    + height_buf[wrap_idx(xi, yi + 3, ei)][0]);
            let avg8 = 0.25
                * (height_buf[wrap_idx(xi - 8, yi, ei)][0]
                    + height_buf[wrap_idx(xi + 8, yi, ei)][0]
                    + height_buf[wrap_idx(xi, yi - 8, ei)][0]
                    + height_buf[wrap_idx(xi, yi + 8, ei)][0]);
            let curv = 0.45 * (eroded - avg1) + 0.35 * (eroded - avg3) + 0.20 * (eroded - avg8);

            let mut horizon_occ = 0.0f32;
            for &(dx, dy, inv) in &DIRS {
                let s2 =
                    (height_buf[wrap_idx(xi + dx * 2, yi + dy * 2, ei)][0] - eroded) * (inv * 1.65);
                let s6 =
                    (height_buf[wrap_idx(xi + dx * 6, yi + dy * 6, ei)][0] - eroded) * (inv * 0.95);
                let s14 = (height_buf[wrap_idx(xi + dx * 14, yi + dy * 14, ei)][0] - eroded)
                    * (inv * 0.52);
                let max_tan = 0.0f32.max(s2.max(s6.max(s14)));
                horizon_occ += clamp01(max_tan * 2.8);
            }
            horizon_occ *= 0.125;

            let recess = smoothstep(0.03, 0.48, -eroded);
            let pocket = recess * (1.0 - recess);
            let combined_occ = clamp01(0.55 * horizon_occ + 0.45 * (recess + 0.42 * pocket));
            let cavity = 1.0 - cavity_strength * combined_occ;
            let fissure_mask =
                smoothstep(0.06, 0.34, -eroded) * smoothstep(0.01, -0.055, curv) * fracture_amt;

            *dst = [eroded, curv, cavity, fissure_mask];
        }
    });

    let mip_count = if include_mips { edge.ilog2() + 1 } else { 1 };
    let total_bytes = BakedMapPair::total_bytes(edge, mip_count);
    let mut atlas_a = vec![0u8; total_bytes];
    let mut atlas_b = vec![0u8; total_bytes];

    let mip0_len = e * e * 4;
    let (a0, a_rest) = atlas_a.split_at_mut(mip0_len);
    let (b0, b_rest) = atlas_b.split_at_mut(mip0_len);

    let coverage = v[10] * v[9] / (0.008 + v[9]);
    let lichen_mix = v[9] / (0.035 + v[9]);
    let lichen_gate = smoothstep(0.0, 0.08, coverage);
    let ridge_gate = smoothstep(0.0, 0.002, v[0]);
    let centre = 128.0 / 255.0;
    let n_scale = 127.0 / 255.0;

    a0.par_chunks_mut(e * 4)
        .zip(b0.par_chunks_mut(e * 4))
        .enumerate()
        .for_each(|(y, (row_a, row_b))| {
            let yi = y as i32;
            let uy = (y as f32 + 0.5) * footprint;
            for x in 0..e {
                let xi = x as i32;
                let ux = (x as f32 + 0.5) * footprint;
                let h_rec = height_buf[y * e + x];
                let c_rec = curv_buf[y * e + x];
                let eroded = c_rec[0];
                let curv = c_rec[1];
                let cavity = c_rec[2];
                let fissure_mask = c_rec[3];

                let tl = curv_buf[wrap_idx(xi - 1, yi - 1, ei)][0];
                let t = curv_buf[wrap_idx(xi, yi - 1, ei)][0];
                let tr = curv_buf[wrap_idx(xi + 1, yi - 1, ei)][0];
                let l = curv_buf[wrap_idx(xi - 1, yi, ei)][0];
                let r = curv_buf[wrap_idx(xi + 1, yi, ei)][0];
                let bl = curv_buf[wrap_idx(xi - 1, yi + 1, ei)][0];
                let b = curv_buf[wrap_idx(xi, yi + 1, ei)][0];
                let br = curv_buf[wrap_idx(xi + 1, yi + 1, ei)][0];
                let gx = (3.0 * (tr - tl) + 10.0 * (r - l) + 3.0 * (br - bl)) * (1.0 / 16.0);
                let gy = (3.0 * (bl - tl) + 10.0 * (b - t) + 3.0 * (br - tr)) * (1.0 / 16.0);
                let fl = height_buf[wrap_idx(xi - 1, yi, ei)][1];
                let fr = height_buf[wrap_idx(xi + 1, yi, ei)][1];
                let ft = height_buf[wrap_idx(xi, yi - 1, ei)][1];
                let fb = height_buf[wrap_idx(xi, yi + 1, ei)][1];
                let up = gy + 0.070 * (fb - ft);
                let across = gx + 0.070 * (fr - fl) + COURSE * up;

                let tile = bake_tile_size(v[0], v[12]);
                let relief_depth = 0.0066f32.max(0.45 * v[0]);
                let nx_raw = -relief_depth * across / (footprint * tile[0]);
                let ny_raw = -relief_depth * up / (footprint * tile[1]);
                let inv_len = 1.0 / (nx_raw * nx_raw + ny_raw * ny_raw + 1.0).sqrt();
                let nx = nx_raw * inv_len;
                let ny = ny_raw * inv_len;

                let ridge_bias =
                    0.24 * (curv * 4.5).clamp(-0.35, 0.55) + 0.14 * eroded.clamp(-0.35, 0.35);
                let lichen = if lichen_gate > 0.0 {
                    let small_ros = rosette_field(ux, uy, 22.0, 28.0, h_rec[3]) + ridge_bias;
                    let large_ros = rosette_field(ux, uy, 7.0, 9.0, h_rec[3]) + ridge_bias;
                    let cover = mix(
                        colony(small_ros, coverage, 1.0),
                        colony(large_ros, coverage, 1.0),
                        lichen_mix,
                    );
                    cover * lichen_gate
                } else {
                    0.0
                };

                let recess = smoothstep(0.04, 0.53, -eroded);
                let pocket = recess * (1.0 - recess);
                let convex_wear = smoothstep(0.006, 0.065, curv);
                let base_rough = v[4]
                    + v[5]
                        * (recess * (0.5 + 0.5 * v[3] * ridge_gate) - 1.35 * eroded
                            + 0.34 * h_rec[1]
                            + 0.35 * pocket
                            + 0.38 * convex_wear);
                let rough = clamp01(mix(base_rough, 0.95, 0.65 * lichen));

                let broad_var = 0.28 * swell(ux, uy, 5.0, 6.0, footprint, footprint);
                let detail_z = h_rec[1] + h_rec[2] + 0.30 * convex_wear - 0.14 * fissure_mask;
                let detail_w = 0.85 * h_rec[3] + broad_var + 0.42 * (curv * 4.5).clamp(-0.38, 0.55);

                let pa = pack_rgba8([
                    centre + nx * n_scale,
                    centre + ny * n_scale,
                    clamp01(centre + eroded),
                    cavity,
                ]);
                let pb = pack_rgba8([
                    rough,
                    lichen,
                    clamp01(centre + 0.5 * detail_z),
                    clamp01(centre + 0.5 * detail_w),
                ]);
                row_a[x * 4..x * 4 + 4].copy_from_slice(&pa);
                row_b[x * 4..x * 4 + 4].copy_from_slice(&pb);
            }
        });

    if include_mips {
        let mut src_a: &[u8] = a0;
        let mut src_b: &[u8] = b0;
        let mut src_e = edge;
        let mut dst_a_slice = a_rest;
        let mut dst_b_slice = b_rest;

        const W: [f32; 4] = [0.125, 0.375, 0.375, 0.125];
        const OFF: [i32; 4] = [-1, 0, 1, 2];
        let inv = 255.0 / 127.0;

        for _mip in 1..mip_count {
            let dst_e = (src_e >> 1).max(1);
            let dst_len = (dst_e as usize) * (dst_e as usize) * 4;
            let (cur_a, next_a) = dst_a_slice.split_at_mut(dst_len);
            let (cur_b, next_b) = dst_b_slice.split_at_mut(dst_len);

            let se = src_e as i32;
            let de = dst_e as usize;

            cur_a
                .par_chunks_mut(de * 4)
                .zip(cur_b.par_chunks_mut(de * 4))
                .enumerate()
                .for_each(|(y, (row_a, row_b))| {
                    let by = (y as i32) * 2;
                    for x in 0..de {
                        let bx = (x as i32) * 2;
                        let mut a_avg = [0.0f32; 4];
                        let mut b_avg = [0.0f32; 4];
                        let mut n_mean = [0.0f32; 2];
                        let mut n_sq = 0.0f32;
                        for (j, &oy) in OFF.iter().enumerate() {
                            let sy = (((by + oy) % se) + se) % se;
                            let row_off = (sy as usize) * (se as usize) * 4;
                            for (i, &ox) in OFF.iter().enumerate() {
                                let wt = W[i] * W[j];
                                let sx = (((bx + ox) % se) + se) % se;
                                let idx = row_off + (sx as usize) * 4;
                                let a = [
                                    dequantize_unorm8(src_a[idx]),
                                    dequantize_unorm8(src_a[idx + 1]),
                                    dequantize_unorm8(src_a[idx + 2]),
                                    dequantize_unorm8(src_a[idx + 3]),
                                ];
                                let b = [
                                    dequantize_unorm8(src_b[idx]),
                                    dequantize_unorm8(src_b[idx + 1]),
                                    dequantize_unorm8(src_b[idx + 2]),
                                    dequantize_unorm8(src_b[idx + 3]),
                                ];
                                for c in 0..4 {
                                    a_avg[c] += wt * a[c];
                                    b_avg[c] += wt * b[c];
                                }
                                let nx = (a[0] - centre) * inv;
                                let ny = (a[1] - centre) * inv;
                                n_mean[0] += wt * nx;
                                n_mean[1] += wt * ny;
                                n_sq += wt * (nx * nx + ny * ny);
                            }
                        }
                        let n_var =
                            (n_sq - (n_mean[0] * n_mean[0] + n_mean[1] * n_mean[1])).max(0.0);
                        b_avg[0] = clamp01(b_avg[0] + (0.34 * n_var).min(0.14));
                        let slope_keep = 1.0 / (1.0 + 0.60 * n_var);
                        a_avg[0] = centre + (a_avg[0] - centre) * slope_keep;
                        a_avg[1] = centre + (a_avg[1] - centre) * slope_keep;
                        if dst_e <= 2 {
                            a_avg[0] = centre;
                            a_avg[1] = centre;
                        }
                        row_a[x * 4..x * 4 + 4].copy_from_slice(&pack_rgba8(a_avg));
                        row_b[x * 4..x * 4 + 4].copy_from_slice(&pack_rgba8(b_avg));
                    }
                });

            src_a = cur_a;
            src_b = cur_b;
            src_e = dst_e;
            dst_a_slice = next_a;
            dst_b_slice = next_b;
        }
    }

    BakedMapPair {
        edge,
        mip_count,
        param_hash: inputs.param_hash(),
        atlas_a,
        atlas_b,
    }
}

// ---- Canonical CPU parity helpers for rest-pose LOD0 macro silhouette relief ----

#[inline]
fn bark_hash_cpu(px: f32, py: f32) -> f32 {
    let mut qx = fract(px * 0.1031);
    let mut qy = fract(py * 0.1031);
    let mut qz = fract(px * 0.1031);
    let d = qx * (qy + 33.33) + qy * (qz + 33.33) + qz * (qx + 33.33);
    qx += d;
    qy += d;
    qz += d;
    fract((qx + qy) * qz)
}

#[inline]
fn bark_noise2_cpu(px: f32, py: f32) -> f32 {
    let cx = px.floor();
    let cy = py.floor();
    let fx = px - cx;
    let fy = py - cy;
    let wx = fx * fx * (3.0 - 2.0 * fx);
    let wy = fy * fy * (3.0 - 2.0 * fy);
    let a = bark_hash_cpu(cx, cy);
    let b = bark_hash_cpu(cx + 1.0, cy);
    let c = bark_hash_cpu(cx, cy + 1.0);
    let d = bark_hash_cpu(cx + 1.0, cy + 1.0);
    mix(mix(a, b, wx), mix(c, d, wx), wy)
}

/// CPU parity mirror of `material_math.wgsl::bark_blend`, `shuts` being its
/// `bark_shuts`: how far the bark is a stack of layers.
#[inline]
pub fn bark_blend_cpu(circle: [f32; 2], shuts: f32) -> f32 {
    let across = circle[0] * circle[0];
    let long = ((across - 0.27) / 0.46).clamp(0.0, 1.0);
    mix(smoothstep(0.36, 0.64, across), long, shuts)
}

/// CPU mirror of `bark.wgsl::bark_met` and of `layers.wgsl::bark_join`: the
/// height where the charts meet, from each one's. They are signed about the
/// map's middle, as `sample_bark_height_bilinear` gives them.
pub fn bark_met_cpu([a, b]: [f32; 2], blend: f32, along: f32, shuts: f32) -> f32 {
    let level = mix(a, b, blend);
    if shuts <= 0.0 || blend <= 0.0 || blend >= 1.0 {
        return level;
    }
    let turn = std::f32::consts::TAU * along;
    let waver = 0.55 * (3.0 * turn).sin()
        + 0.33 * (7.0 * turn + 1.3).sin()
        + 0.12 * (16.0 * turn + 4.1).sin();
    let way = blend + 1.1 * waver * blend * (1.0 - blend);
    let middle = 128.0 / 255.0;
    let first = (a + middle).max(way * way);
    let second = (b + middle).max((1.0 - way) * (1.0 - way));
    let joined = mix(first, second, smoothstep(-0.05, 0.05, first - second));
    mix(level, joined - middle, shuts)
}

/// CPU mirror of `material_math.wgsl::bark_layer_share`.
#[inline]
pub fn bark_layer_share_cpu(furrow: f32, shedding: f32, curl: f32) -> f32 {
    bark_furrowed_cpu(furrow) * smoothstep(0.0, 0.1, shedding) * (1.0 - smoothstep(0.0, 0.08, curl))
}

/// CPU mirror of `material_math.wgsl::bark_furrowed`.
#[inline]
fn bark_furrowed_cpu(furrow: f32) -> f32 {
    smoothstep(0.14, 0.24, furrow)
}

/// CPU parity mirror of `material_math.wgsl::bark_relief`.
#[inline]
pub fn bark_relief_cpu(radius: f32, ridge: f32) -> f32 {
    let ratio = radius / ridge.max(0.0001);
    smoothstep(0.0, 0.0001, ridge)
        * smoothstep(1.0, 2.5, ratio)
        * (0.67 + 0.33 * smoothstep(2.5, 20.0, ratio))
}

/// `bark_bend` of `material_math.wgsl`.
fn bark_bend_cpu([ax, ay, bx, by]: [f32; 4]) -> [f32; 4] {
    let k = 8.377_58;
    let bent = |s: f32, z: f32, o: f32| {
        [
            s + 0.02 * (k * (z + 0.31 * s) + o).sin(),
            z - 0.015 * (k * (s - 0.41 * z) + o).sin(),
        ]
    };
    let ([ax, ay], [bx, by]) = (bent(ax, ay, 0.3), bent(bx, by, 2.1));
    [ax, ay, bx, by]
}

/// CPU parity mirror of `material_math.wgsl::bark_coords_collar`.
#[inline]
pub fn bark_coords_collar_cpu(
    circle: [f32; 2],
    along: f32,
    radius: f32,
    tile: [f32; 2],
    flow: f32,
) -> [f32; 4] {
    // `bark_askew` of `material_math.wgsl`.
    let askew = |x: f32, y: f32| bark_noise2_cpu(0.8 * x - 0.6 * y, 0.6 * x + 0.8 * y);
    let arc_x = circle[0] * radius;
    let arc_y = circle[1] * radius;
    let macro_gate = smoothstep(0.08, 0.28, radius);
    let macro_u = askew(arc_x * 0.62 - arc_y * 0.48, along * 0.58 + 11.3) - 0.5;
    let macro_v = askew(-arc_x * 0.44 + arc_y * 0.66 + 7.1, along * 0.52) - 0.5;
    let macro_wx = 0.24 * macro_u * macro_gate;
    let macro_wy = 0.22 * macro_v * macro_gate;
    let drift = askew(arc_x * 5.1 + arc_y * 3.7, along * 2.3) - 0.5;
    let around_x = arc_x / tile[0] + 0.114 * drift + macro_wx;
    let around_y = arc_y / tile[0] + 0.114 * drift + macro_wx;
    // `bark_slip` of `material_math.wgsl`.
    let slip = (0.48 / tile[1]).min(1.0);
    let run = along / tile[1] + (0.19 * drift + macro_wy) * slip;
    let skew = 0.32 * (0.36 / tile[0]);
    let mut uv = bark_bend_cpu([
        around_x,
        run + skew * arc_y,
        around_y + 0.37,
        run - skew * arc_x + 0.57,
    ]);
    let warp = clamp01(flow) * smoothstep(0.035, 0.12, radius);
    if warp > 0.001 {
        let phase_a = arc_x * 3.4 - arc_y * 2.6 + along * 1.9;
        let phase_b = arc_x * 2.1 + arc_y * 3.1 - along * 1.35;
        let site_w = smoothstep(0.28, 0.92, phase_b.sin() * (phase_a * 0.65 + 1.1).sin());
        let deflect = 0.105 * warp * site_w * phase_a.cos();
        let compress = -0.072 * slip * warp * site_w * phase_b.sin();
        let phase_c = -arc_x * 2.8 + arc_y * 3.6 + along * 1.15;
        let eye = smoothstep(
            0.42,
            0.96,
            phase_c.cos() * (along * 2.4 - phase_a * 0.4).sin(),
        );
        let eye_deflect = 0.068 * warp * eye * phase_c.sin();
        let d = deflect + eye_deflect;
        uv[0] += d;
        uv[1] += compress;
        uv[2] -= d;
        uv[3] += compress;
    }
    uv
}

/// CPU mirror of `material_math.wgsl::bark_relief_metres`, through its
/// `bark_depth`.
#[inline]
pub fn bark_relief_metres_cpu(radius: f32, ridge: f32, furrow: f32, strength: f32) -> f32 {
    let coarse = smoothstep(0.032, 0.085, ridge) * smoothstep(0.08, 0.28, radius);
    let depth = (0.003 + (0.031 + 0.021 * coarse) * furrow).min(0.055);
    1.8 * strength * bark_relief_cpu(radius, ridge) * smoothstep(0.0, 0.02, ridge) * depth
}

/// CPU mirror of `skin.wgsl::plate_proud`: how much deeper raised plates stand
/// where the mesh takes none of the relief, by their size, dome and edge.
#[inline]
pub fn plate_proud_cpu(cell: f32, dome: f32, edge: f32) -> f32 {
    0.2 * smoothstep(0.0, 0.01, cell) * (dome + edge)
}

/// CPU mirror of `material_math.wgsl::bark_mesh_share`, `shuts` being its
/// `bark_shuts`.
#[inline]
pub fn bark_mesh_share_cpu(radius: f32, ridge: f32, furrow: f32, shuts: f32) -> f32 {
    let carried = bark_furrowed_cpu(furrow);
    (carried - shuts * (1.0 - carried))
        * smoothstep(0.025, 0.065, radius)
        * smoothstep(0.005, 0.01, ridge)
}

/// CPU mirror of `material_math.wgsl::bark_skirt_proud`.
#[inline]
pub fn bark_skirt_proud_cpu(share: f32) -> f32 {
    if share > 0.0 {
        0.4 - 0.25 * smoothstep(0.85, 1.0, share)
    } else {
        0.0
    }
}

/// CPU mirror of `material_math.wgsl::bark_skirt_lift`.
#[inline]
pub fn bark_skirt_lift_cpu(own: f32, bearer: f32, share: f32) -> f32 {
    let level = own + (bearer - own) * share;
    level + (level.max(bearer) - level) * smoothstep(0.0, 0.5, share)
}

/// CPU mirror of `material_math.wgsl::bark_mesh_lod`.
#[inline]
pub fn bark_mesh_lod_cpu(spacing: f32, tile: [f32; 2], edge: u32) -> f32 {
    (0.75 * spacing * edge as f32 / tile[0].min(tile[1]))
        .max(1.0)
        .log2()
}

/// Bilinearly samples signed height (`z - 128/255`) from a periodic RGBA8 `BarkAtlasA` mip
/// at a place on the chart, as `material_math.wgsl::bark_lay` lays the map there.
#[inline]
pub fn sample_bark_height_bilinear(atlas_a_mip: &[u8], edge: u32, uv: [f32; 4], blend: f32) -> f32 {
    let e = edge as i32;
    let ef = edge as f32;
    let sample_one = |u: f32, v: f32| -> f32 {
        let px = fract(u) * ef - 0.5;
        let py = fract(v + COURSE * u) * ef - 0.5;
        let x0 = px.floor() as i32;
        let y0 = py.floor() as i32;
        let tx = px - x0 as f32;
        let ty = py - y0 as f32;
        let load_z = |x: i32, y: i32| -> f32 {
            let wx = ((x % e) + e) % e;
            let wy = ((y % e) + e) % e;
            let idx = ((wy * e + wx) as usize) * 4 + 2;
            dequantize_unorm8(atlas_a_mip[idx])
        };
        let a = load_z(x0, y0);
        let b = load_z(x0 + 1, y0);
        let c = load_z(x0, y0 + 1);
        let d = load_z(x0 + 1, y0 + 1);
        mix(mix(a, b, tx), mix(c, d, tx), ty)
    };
    let mut h = 0.0f32;
    if blend < 1.0 {
        h = sample_one(uv[0], uv[1]);
    }
    if blend > 0.0 {
        h = mix(h, sample_one(uv[2], uv[3]), blend);
    }
    h - 128.0 / 255.0
}
