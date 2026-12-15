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

use super::{clamp01, dequantize_unorm8, fract, mix, pack_rgba8, smoothstep, BakedMapPair};
use crate::inputs::BarkBakeInputs;
use rayon::prelude::*;

const TAU: f32 = 6.28318530718;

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
fn stress_knot_warp(ux: f32, uy: f32) -> [f32; 3] {
    let cx = 2.0f32;
    let cy = 2.0f32;
    let px = ux * cx;
    let py = uy * cy;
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

#[inline]
pub(crate) fn stress_fissure_field(qx: f32, qy: f32, n_tracks: f32, seed_off: f32) -> [f32; 4] {
    let y_ang = TAU * qy;
    let u_hel = qx * n_tracks;
    let base = u_hel.floor();
    let mut left_x = -1e9f32;
    let mut left_tid = base - 1.0;
    let mut left_open = 1.0f32;
    let mut right_x = 1e9f32;
    let mut right_open = 1.0f32;

    for k in -2..=2 {
        let tid = base + k as f32;
        let ph1 = site(tid, seed_off + 1.0, n_tracks, 1.0) * TAU;
        let ph2 = site(tid, seed_off + 3.0, n_tracks, 1.0) * TAU;
        let ph3 = site(tid, seed_off + 7.0, n_tracks, 1.0) * TAU;
        let ph4 = site(tid, seed_off + 19.0, n_tracks, 1.0) * TAU;
        let amp1 = mix(0.08, 0.18, site01(tid, seed_off + 11.0, n_tracks, 1.0));
        let amp2 = mix(0.04, 0.10, site01(tid, seed_off + 13.0, n_tracks, 1.0));
        let amp3 = mix(0.02, 0.06, site01(tid, seed_off + 17.0, n_tracks, 1.0));
        let amp4 = mix(0.01, 0.03, site01(tid, seed_off + 23.0, n_tracks, 1.0));
        let x_track = tid
            + 0.5
            + amp1 * (y_ang + ph1).sin()
            + amp2 * (2.0 * y_ang + ph2).sin()
            + amp3 * (3.0 * y_ang + ph3).cos()
            + amp4 * (5.0 * y_ang + ph4).sin();
        let open_wave = 0.5 + 0.5 * (2.0 * y_ang + ph2 * 1.15 + ph3 * 0.6).sin();
        let open_val = mix(0.62, 1.28, open_wave);
        if x_track <= u_hel && x_track > left_x {
            left_x = x_track;
            left_tid = tid;
            left_open = open_val;
        }
        if x_track > u_hel && x_track < right_x {
            right_x = x_track;
            right_open = open_val;
        }
    }
    let d_left = (u_hel - left_x).max(0.0);
    let d_right = (right_x - u_hel).max(0.0);
    let span = (right_x - left_x).max(0.15);
    let frac = (d_left / span).clamp(0.0, 1.0);
    let ridge_u = frac - 0.5;
    let best_d = d_left.min(d_right);
    let best_open = mix(left_open, right_open, frac);
    [best_d, ridge_u, left_tid, best_open]
}

#[inline]
pub(crate) fn cross_crack_field(
    q_y: f32,
    ridge_id: f32,
    n_tracks: f32,
    d_fissure: f32,
    ridge_u: f32,
    warp_y: f32,
    n_seg: f32,
    seed_off: f32,
) -> [f32; 4] {
    let y_phase = site01(ridge_id, seed_off + 2.0, n_tracks, 1.0);
    let slant = 0.54 * site(ridge_id, seed_off + 5.0, n_tracks, 1.0);
    let bow = 0.24 * site(ridge_id + 17.0, seed_off + 7.0, n_tracks, 1.0);
    let ru = ridge_u.clamp(-0.5, 0.5);
    let y_loc = q_y * n_seg + y_phase + slant * ru + bow * (ru * ru - 0.10) + warp_y;
    let base_s = y_loc.floor();

    let mut lo_y = -1e9f32;
    let mut lo_cid = base_s - 1.0;
    let mut hi_y = 1e9f32;
    let mut hi_cid = base_s;
    for k in -2..=2 {
        let cid = base_s + k as f32;
        let jitter = 0.36 * site(ridge_id, cid + seed_off, n_tracks, n_seg);
        let c_pos = cid + 0.5 + jitter;
        if c_pos <= y_loc && c_pos > lo_y {
            lo_y = c_pos;
            lo_cid = cid;
        }
        if c_pos > y_loc && c_pos < hi_y {
            hi_y = c_pos;
            hi_cid = cid;
        }
    }
    let d_lo = (y_loc - lo_y).max(0.0);
    let d_hi = (hi_y - y_loc).max(0.0);
    let span_y = (hi_y - lo_y).max(0.15);
    let plate_v = (d_lo / span_y).clamp(0.0, 1.0) - 0.5;
    let best_dy = d_lo.min(d_hi);
    let best_crack = if d_lo <= d_hi { lo_cid } else { hi_cid };
    let plate_seed = site(ridge_id + 13.0, lo_cid + seed_off + 23.0, n_tracks, n_seg);

    let branch_code = site(
        ridge_id + 5.0,
        best_crack + seed_off + 19.0,
        n_tracks,
        n_seg,
    );
    let full_cut = smoothstep(-0.48, 0.12, branch_code);
    let side_dir = if site(
        ridge_id + 9.0,
        best_crack + seed_off + 31.0,
        n_tracks,
        n_seg,
    ) >= 0.0
    {
        1.0
    } else {
        -1.0
    };
    let side_gate = smoothstep(-0.14, 0.14, ridge_u * side_dir);
    let blind_reach = smoothstep(0.48, 0.06, d_fissure) * mix(0.22, 1.0, side_gate);
    let presence = smoothstep(
        -0.72,
        0.10,
        site(
            ridge_id + 2.0,
            best_crack + seed_off + 41.0,
            n_tracks,
            n_seg,
        ),
    );
    let taper = presence * mix(blind_reach, 1.0, full_cut);
    [best_dy, plate_v, plate_seed, taper]
}

#[inline]
fn ridge_plateau(edge: f32) -> f32 {
    let cliff = smoothstep(0.025, 0.14, edge);
    let shoulder = smoothstep(0.11, 0.30, edge);
    let crown = smoothstep(0.24, 0.52, edge);
    0.54 * cliff + 0.27 * shoulder + 0.19 * crown - 0.72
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
        let p_x = ux * rx + 0.025 * med;
        let p_y = uy * ry + 0.045 * chips + 0.035 * splinters;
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
        let p_x = ux * rx + 0.02 * chips;
        let p_y = uy * ry + 0.04 * splinters + 0.03 * grit;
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

    let coarse = band(ux, uy, 5.0, 3.0, px, py);
    let med = band(ux, uy, 17.0, 11.0, px, py);
    let chips = band(ux, uy, 47.0, 41.0, px, py);
    let splinters = band(ux, uy, 127.0, 59.0, px, py);
    let grit = band(ux, uy, 223.0, 197.0, px, py);
    let oblique = band(ux + uy, 2.0 * uy, 11.0, 4.0, px, py);
    let knot = stress_knot_warp(ux, uy);

    let drift_x = 0.017 * coarse + 0.011 * med + 0.006 * oblique + knot[0] * (1.0 - 0.65 * loose);
    let drift_y =
        0.022 * band(ux, uy, 6.0, 4.0, px, py) + 0.004 * med + knot[1] * (1.0 - 0.65 * loose);
    let qx = ux + drift_x;
    let qy = uy + drift_y;

    let primary = stress_fissure_field(qx, qy, 9.0, 0.0);
    let secondary = stress_fissure_field(qx + 0.041, qy + 0.19, 15.0, 53.0);

    let edge_tear = 0.018 * med + 0.010 * oblique;
    let pri_edge = (primary[0] / primary[3] + edge_tear).max(0.0);
    let sec_edge = (secondary[0] / secondary[3] + 0.015 * med).max(0.0);

    let sec_gate = smoothstep(0.11, 0.30, primary[0])
        * smoothstep(-0.35, 0.38, band(qx, qy, 9.0, 5.0, px, py) + 0.20 * med);

    let cross_warp_pri = 0.26 * oblique + 0.18 * med + 0.09 * chips;
    let cross_warp_sub = 0.22 * oblique + 0.16 * med + 0.08 * chips;
    let cross_pri = cross_crack_field(
        qy,
        primary[2],
        9.0,
        pri_edge,
        primary[1],
        cross_warp_pri,
        7.0,
        101.0,
    );
    let cross_sub = cross_crack_field(
        qy + 0.13,
        secondary[2],
        15.0,
        sec_edge,
        secondary[1],
        cross_warp_sub,
        13.0,
        211.0,
    );

    let pri_cross_edge = (cross_pri[0] + 0.022 * med + 0.012 * oblique).max(0.0);
    let sub_cross_edge = (cross_sub[0] + 0.018 * med + 0.008 * oblique).max(0.0);

    let pri_plateau = ridge_plateau(pri_edge) * smoothstep(0.0, 0.012, px_y);
    let sec_plateau = ridge_plateau(sec_edge) * sec_gate;

    let pri_slit = 1.0 - smoothstep(0.010, 0.115, pri_edge);
    let sec_slit = (1.0 - smoothstep(0.010, 0.095, sec_edge)) * sec_gate;
    let cross_pri_slit = (1.0 - smoothstep(0.012, 0.125, pri_cross_edge))
        * cross_pri[3]
        * smoothstep(0.025, 0.11, pri_edge);
    let cross_sub_slit = (1.0 - smoothstep(0.012, 0.105, sub_cross_edge))
        * cross_sub[3]
        * smoothstep(0.025, 0.11, sec_edge);

    let ridge_seed = site(primary[2], 71.0, 9.0, 1.0);
    let peel_sign = if ridge_seed >= 0.0 { 1.0 } else { -1.0 };
    let peel_polarity =
        smoothstep(-0.10, 0.10, primary[1] * peel_sign) * smoothstep(0.05, 0.35, ridge_seed.abs());
    let lifted_flank =
        (smoothstep(0.022, 0.078, pri_edge) - smoothstep(0.085, 0.22, pri_edge)) * peel_polarity;
    let undercut_pocket = (1.0 - smoothstep(0.0, 0.050, pri_edge)) * peel_polarity;
    let strata_detail = terrace_steps(pri_edge, ridge_seed)
        * (1.0 - 0.65 * peel_polarity)
        * smoothstep(0.0, 0.012, px_y)
        + 0.78 * scales * terrace_steps(sec_edge, 0.5 * med) * sec_gate;

    let shingle_lip = (smoothstep(0.020, 0.095, pri_cross_edge)
        - smoothstep(0.095, 0.24, pri_cross_edge))
        * smoothstep(-0.08, 0.18, cross_pri[1])
        * cross_pri[3]
        * smoothstep(0.035, 0.14, pri_edge);
    let sub_shingle = (smoothstep(0.018, 0.085, sub_cross_edge)
        - smoothstep(0.085, 0.22, sub_cross_edge))
        * smoothstep(-0.08, 0.18, cross_sub[1])
        * cross_sub[3];
    let ridge_undul = band(qx, qy, 9.0, 4.0, px, py);
    let plate_proud = (0.06 * ridge_seed + 0.10 * ridge_undul + 0.07 * oblique)
        * smoothstep(0.025, 0.12, pri_edge);

    let spine = band(qx, qy, 10.0, 3.0, px, py);
    let forks_meso = band(qx, qy, 19.0, 7.0, px, py);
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

    let ridge_h = mix(0.28, 0.36 + 0.24 * broad, oak_furrow) * pri_plateau
        + plate_proud * mix(0.60, 1.0, oak_furrow)
        + 0.12 * coarse * mix(0.45, 1.0, oak_furrow)
        + 0.13 * spine * oak_furrow
        + knot[2] * mix(0.45, 1.0, oak_furrow)
        - (0.14 + 0.15 * wide) * oak_furrow * v_fissure
        - mix(0.07, 0.30, oak_furrow) * pri_slit * (0.48 + 0.52 * fracture_var)
        - mix(0.04, 0.14, oak_furrow) * undercut_pocket
        - mix(0.07, 0.22, oak_furrow) * cross_pri_slit;

    let plate_h = mix(0.76 * scales, scales, oak_furrow)
        * (mix(0.36, 0.42 - 0.22 * long_plate, oak_furrow) * sec_plateau
            - mix(0.08, 0.16, oak_furrow) * sec_slit
            - mix(0.09, 0.16, oak_furrow) * cross_sub_slit);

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
    let bundles = band(rx, ry, 48.0, 12.0, px, py);
    let folds = band(rx, ry, 18.0, 6.0, px, py);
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

    let total_h = bark_h + 0.060 * grain + 0.022 * loose * (0.75 * lent[1] - 1.40 * lent[0]);
    let micro_relief = ridged
        * (1.0 - loose)
        * (0.50 * bridge_zone * bridge_fine
            + 0.65 * strata_detail
            + 0.44 * lifted_flank
            + 0.16 * shingle_lip
            + 0.26 * scales * sub_shingle
            - 0.40 * plate_craze
            + 0.28 * (rough_cork - 0.25));
    let fibre_signal = grain
        + threads
        + fray
        + loose
            * (0.34 * lent[1] - 0.78 * lent[2] + 0.24 * skin * paper_curl + 0.14 * paper_fine
                - 0.34 * skin * paper_tear)
        + 0.48 * micro_relief;

    let plate_tone = ridged
        * (1.0 - loose)
        * (0.06 * ridge_seed * smoothstep(0.02, 0.12, pri_edge)
            + 0.09 * band(qx, qy, 9.0, 5.0, px, py)
            + 0.06 * med);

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
                *dst = synthesize_height(ux, uy, footprint, footprint, v);
            }
        });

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
