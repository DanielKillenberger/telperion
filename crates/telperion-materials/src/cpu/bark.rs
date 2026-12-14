//! Canonical CPU 4-pass fracture-mechanics bark synthesizer matching `bark_bake.wgsl`.
//!
//! Pass 1: sheared flat-topped stepped fracture plates, hoop-tension fissures,
//!         torn fibrous bridges, peeling paper lips, and cork micro-flecking.
//! Pass 2: directional slope-blur erosion, multi-scale Laplacian curvature,
//!         and 8-direction multi-radius horizon cavity AO.
//! Pass 3: Scharr normal, eroded height, cavity AO, biological roughness,
//!         radial/Voronoi chalky lichen rosettes, fibrous contrast, and flecking.
//! Pass 4: periodic 4×4 symmetric tent mip chain with Toksvig normal-variance
//!         roughness preservation.

use super::{clamp01, dequantize_unorm8, fract, mix, pack_rgba8, smoothstep, BakedMapPair};
use crate::inputs::BarkBakeInputs;
use rayon::prelude::*;

#[inline]
fn site(cx: f32, cy: f32, px: f32, py: f32) -> f32 {
    let ci_x = cx.round() as i32;
    let ci_y = cy.round() as i32;
    let pi_x = px.round() as i32;
    let pi_y = py.round() as i32;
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
fn site01(cx: f32, cy: f32, px: f32, py: f32) -> f32 {
    0.5 + 0.5 * site(cx, cy, px, py)
}

#[inline]
fn retained(pixel: f32) -> f32 {
    1.0 - smoothstep(0.27, 0.86, pixel)
}

#[inline]
fn band(ux: f32, uy: f32, cx: f32, cy: f32, px: f32, py: f32) -> f32 {
    let keep = retained((px * cx).max(py * cy));
    if keep <= 0.0 {
        return 0.0;
    }
    let qx = ux * cx;
    let qy = uy * cy;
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

#[inline]
fn fracture_plate(ux: f32, uy: f32, cx: f32, cy: f32) -> [f32; 4] {
    let px = ux * cx;
    let py = uy * cy;
    let bx = px.floor();
    let by = py.floor();
    let mut first = 16.0f32;
    let mut second = 16.0f32;
    let mut axial = 0.0f32;
    let mut plate_seed = 0.0f32;
    for y in -1..=1 {
        for x in -1..=1 {
            let ix = bx + x as f32;
            let iy = by + y as f32;
            let jx = site(ix, iy, cx, cy);
            let jy = site(ix + 3.0, iy + 2.0, cx, cy);
            let weight = mix(0.76, 1.24, site01(ix + 7.0, iy + 5.0, cx, cy));
            let inv_w = 1.0 / weight;
            let dx = (px - ix - 0.5 - 0.41 * jx) * inv_w;
            let dy = (py - iy - 0.5 - 0.41 * jy) * inv_w;
            let d = dx * dx + dy * dy;
            if d < first {
                second = first;
                first = d;
                axial = dy;
                plate_seed = site(ix + 11.0, iy + 13.0, cx, cy);
            } else if d < second {
                second = d;
            }
        }
    }
    let f1 = first.sqrt();
    let f2 = second.sqrt();
    [f2 - f1, axial, plate_seed, f1]
}

#[inline]
fn fracture_plateau(edge: f32) -> f32 {
    let cliff = smoothstep(0.016, 0.10, edge);
    let shoulder = smoothstep(0.075, 0.28, edge);
    let crown = smoothstep(0.20, 0.62, edge);
    0.54 * cliff + 0.27 * shoulder + 0.19 * crown - 0.68
}

#[inline]
fn terrace_steps(edge: f32, strata_seed: f32) -> f32 {
    let base = smoothstep(0.012, 0.34, edge);
    let levels = 3.5 + 0.6 * strata_seed;
    let scaled = base * levels;
    let step_h = (scaled.floor() + smoothstep(0.0, 0.28, fract(scaled))) / levels;
    let flank = smoothstep(0.015, 0.08, edge) * (1.0 - smoothstep(0.18, 0.44, edge));
    (step_h - base) * flank
}

#[inline]
fn rosette_field(ux: f32, uy: f32, cx: f32, cy: f32, micro_warp: f32) -> f32 {
    let px = ux * cx;
    let py = uy * cy;
    let bx = px.floor();
    let by = py.floor();
    let mut best = 0.0f32;
    for y in -1..=1 {
        for x in -1..=1 {
            let ix = bx + x as f32;
            let iy = by + y as f32;
            let jx = site(ix + 19.0, iy + 7.0, cx, cy);
            let jy = site(ix + 5.0, iy + 23.0, cx, cy);
            let phase = site(ix + 31.0, iy + 17.0, cx, cy) * 6.2831853;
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
fn synthesize_height(ux: f32, uy: f32, px: f32, py: f32, v: &[f32; 12]) -> [f32; 4] {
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
    let peel_skin = smoothstep(0.0, 0.08, pz_w);
    let pore_skin = smoothstep(0.0, 0.35, px_z);
    let loose = 1.0 - (1.0 - peel_skin) * (1.0 - pore_skin);
    let skin = loose * long_plate * smoothstep(0.0, 0.002, px_x);

    let coarse = band(ux, uy, 5.0, 4.0, px, py);
    let med = band(ux, uy, 15.0, 10.0, px, py);
    let chips = band(ux, uy, 41.0, 43.0, px, py);
    let splinters = band(ux, uy, 119.0, 61.0, px, py);
    let grit = band(ux, uy, 223.0, 197.0, px, py);
    let oblique = band(ux + uy, 2.0 * uy, 8.0, 3.0, px, py);
    let drift_x =
        0.030 * coarse + 0.012 * med + 0.007 * oblique + 0.0030 * chips + 0.0018 * splinters;
    let drift_y = 0.036 * band(ux, uy, 6.0, 4.0, px, py) + 0.004 * chips + 0.002 * grit;
    let qx = ux + drift_x;
    let qy = uy + drift_y;

    let spine = band(qx, qy, 12.0, 4.0, px, py);
    let forks_meso = band(qx, qy, 26.0, 9.0, px, py);
    let forks = band(qx, qy, 47.0, 13.0, px, py);
    let oblique_crack = band(qx + qy, 2.0 * qy, 12.0, 3.0, px, py);

    let main = fracture_plate(qx, qy, 8.0, 3.0);
    let split = fracture_plate(qx + 0.17, qy + 0.23, 14.0, 7.0);
    let sub_flake = fracture_plate(qx + 0.41, qy + 0.13, 29.0, 13.0);

    let edge_tear = 0.016 * med + 0.008 * oblique;
    let main_edge = (main[0] + edge_tear).max(0.0);
    let split_edge = (split[0] + 0.014 * med).max(0.0);

    let main_plateau = fracture_plateau(main_edge) * smoothstep(0.0, 0.012, px_y);
    let split_plateau = fracture_plateau(split_edge);
    let strata_detail = terrace_steps(main_edge, main[2]) * smoothstep(0.0, 0.012, px_y)
        + 0.75 * scales * terrace_steps(split_edge, split[2]);

    let main_proud = 0.12 * main[2] * smoothstep(0.02, 0.10, main_edge);
    let overlap = split[1] * smoothstep(0.0, 0.12, split_edge) * 0.24;

    let tension_line = (spine + 0.24 * forks_meso + 0.16 * oblique_crack).abs();
    let v_fissure = 1.0 - smoothstep(0.008, 0.19, tension_line);
    let main_slit = 1.0 - smoothstep(0.010, 0.10, main_edge);
    let split_slit = 1.0 - smoothstep(0.010, 0.085, split_edge);
    let fracture_var = smoothstep(-0.55, 0.35, forks_meso + 0.35 * med);

    let bridge_zone =
        smoothstep(0.004, 0.032, main_edge) * (1.0 - smoothstep(0.038, 0.155, main_edge));
    let bridge_fine = smoothstep(
        0.02,
        0.58,
        0.55 * (1.0 - band(qx, qy, 173.0, 19.0, px, py).abs())
            + 0.45 * (1.0 - band(qx, qy, 311.0, 31.0, px, py).abs())
            - 0.35,
    );
    let craze_a = 1.0
        - smoothstep(
            0.015,
            0.13,
            band(qx + 0.05 * splinters, qy, 67.0, 17.0, px, py).abs(),
        );
    let craze_b = 1.0
        - smoothstep(
            0.012,
            0.11,
            band(qx, qy + 0.04 * chips, 19.0, 73.0, px, py).abs(),
        );
    let plate_craze = smoothstep(0.06, 0.18, main_edge) * (0.58 * craze_a + 0.42 * craze_b);
    let rough_cork = 0.55 * (1.0 - band(qx, qy, 157.0, 41.0, px, py).abs())
        + 0.45 * band(qx, qy, 277.0, 113.0, px, py);

    let crosscut = band(qx, qy, 8.0, 32.0, px, py) + 0.12 * med;
    let tear = smoothstep(0.32, 0.68, crosscut);

    let flake_lip = (smoothstep(0.018, 0.075, split_edge) - smoothstep(0.075, 0.21, split_edge))
        * (0.45 + 0.55 * split[1]);

    let eff_grain = pz_x * py_w / (0.001 + py_w);
    let fibrous = smoothstep(0.0, 0.10, eff_grain);
    let oak_furrow = fibrous.max(smoothstep(0.052, 0.14, px_y));

    let ridge_h = mix(0.28, 0.36 + 0.24 * broad, oak_furrow) * main_plateau
        + main_proud * mix(0.55, 1.0, oak_furrow)
        + 0.12 * coarse * mix(0.45, 1.0, oak_furrow)
        + 0.14 * spine * oak_furrow
        - (0.14 + 0.15 * wide) * oak_furrow * v_fissure
        - mix(0.05, 0.24, oak_furrow) * main_slit * (0.45 + 0.55 * fracture_var);

    let plate_h = mix(0.65 * scales, scales, oak_furrow)
        * (mix(0.32, 0.42 - 0.24 * long_plate, oak_furrow) * split_plateau
            + overlap * mix(0.75, 1.0, oak_furrow)
            - mix(0.045, 0.14, oak_furrow) * split_slit
            - mix(0.04, 0.13, oak_furrow) * tear);

    let paper_curl = smoothstep(0.18, 0.46, crosscut) - 1.50 * smoothstep(0.43, 0.66, crosscut);
    let paper_strata = band(ux, uy + 0.005 * coarse, 7.0, 33.0, px, py);
    let paper_fine = band(ux, uy + 0.002 * med, 13.0, 149.0, px, py);
    let stripe = band(ux, uy + 0.0012 * chips, 11.0, 93.0, px, py);
    let pore = stripe + 0.12 * grit;
    let rim = smoothstep(0.22, 0.39, pore) - 1.65 * smoothstep(0.39, 0.56, pore);
    let dashes = loose
        * (0.68 * smoothstep(0.26, 0.78, stripe) + 1.38 * smoothstep(0.24, 0.66, paper_strata));

    let bark_h = ridged * ((ridge_h + plate_h) * (1.0 - loose) + skin * paper_curl * 0.024);

    let grain_on = eff_grain;
    let fibre = mix(
        band(qx, qy, 237.0, 53.0, px, py),
        band(qx, qy, 127.0, 29.0, px, py),
        py_w / (0.005 + py_w),
    );
    let rx = ux + 0.012 * coarse;
    let ry = uy + 0.004 * chips;
    let bundles = band(rx, ry, 48.0, 12.0, px, py);
    let folds = band(rx, ry, 18.0, 6.0, px, py);
    let creases = band(rx, ry, 7.0, 38.0, px, py);
    let strand = band(rx + 0.0012 * forks, ry, 383.0, 71.0, px, py);
    let amount = grain_on * (1.0 - 0.50 * wide);
    let grain =
        amount * (0.38 * fibre + 0.20 * grit + 1.25 * bundles + 1.08 * folds + 0.48 * creases);
    let threads = amount * (0.88 * fibre + 0.96 * strand + 0.34 * splinters);

    let split_line = (forks + 0.25 * splinters + 0.15 * strand).abs();
    let split_mask = (1.0 - smoothstep(0.01, 0.16, split_line)) * smoothstep(-0.45, 0.40, chips);
    let dry = scales * ridged * (1.0 - loose);
    let fray = dry * (0.30 * strand + 0.18 * grit + 0.04 - 0.82 * split_mask);

    let total_h = bark_h + 0.060 * grain + 0.016 * loose * rim;
    let micro_relief = ridged
        * (1.0 - loose)
        * (0.52 * bridge_zone * bridge_fine + 0.65 * strata_detail + 0.45 * scales * flake_lip
            - 0.34 * plate_craze
            + 0.22 * (rough_cork - 0.25)
            + 0.14 * (sub_flake[0] - 0.32) * splinters);
    let fibre_signal = grain
        + threads
        + fray
        + loose
            * (0.24 * rim + 0.22 * skin * paper_curl + 0.12 * paper_fine
                - 0.36 * dashes
                - 0.32 * skin * tear)
        + 0.48 * micro_relief;

    let plate_tone =
        ridged * (1.0 - loose) * (0.14 * main[2] + 0.08 * split[2] * scales - 0.14 * plate_craze);

    let fleck_hi = band(ux, uy, 317.0, 293.0, px, py);
    let fleck_pin = band(ux + 0.13, uy + 0.29, 461.0, 419.0, px, py);
    let micro_fleck =
        (0.34 * chips + 0.34 * grit + 0.24 * fleck_hi + 0.18 * fleck_pin + 0.22 * fibre * grain_on)
            * smoothstep(0.0, 0.002, px_x + py_w * pz_x);

    [total_h, fibre_signal, plate_tone, micro_fleck]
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

/// Synthesizes canonical 4-pass fracture bark RGBA8 maps at `edge` (power of two,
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

    // Pass 1: fracture height + fibres + plate tone + flecking.
    let mut height_buf = vec![[0.0f32; 4]; e * e];
    height_buf
        .par_chunks_mut(e)
        .enumerate()
        .for_each(|(y, row)| {
            let uy = (y as f32 + 0.5) * footprint;
            for (x, dst) in row.iter_mut().enumerate() {
                let ux = (x as f32 + 0.5) * footprint;
                *dst = synthesize_height(ux, uy, footprint, footprint, v);
            }
        });

    // Pass 2: directional slope-blur erosion, Laplacian curvature, 8-dir horizon cavity AO.
    let ridged = smoothstep(0.0, 0.02, v[0]);
    let peel_skin = smoothstep(0.0, 0.08, v[11]);
    let pore_skin = smoothstep(0.0, 0.35, v[2]);
    let loose = 1.0 - (1.0 - peel_skin) * (1.0 - pore_skin);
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

    // Pass 3: mip 0 surface packing.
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
                let fgx = 0.070 * (fr - fl);
                let fgy = 0.070 * (fb - ft);

                let nx_raw = -0.0066 * (gx + fgx) / (footprint * 0.36);
                let ny_raw = -0.0066 * (gy + fgy) / (footprint * 0.48);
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

                let broad_var = 0.28 * band(ux, uy, 5.0, 6.0, footprint, footprint);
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

    // Pass 4: periodic 4×4 symmetric tent-filtered mip chain with Toksvig variance.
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
