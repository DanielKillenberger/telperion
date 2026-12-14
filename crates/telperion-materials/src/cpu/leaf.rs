//! Canonical CPU 1024² SDF palmate/serrated leaf + multi-order venation +
//! bullation normal + thickness + coverage-preserving mip synthesizer
//! matching `leaf_bake.wgsl`.

use super::{clamp01, fract, mix, pack_rgba8, smoothstep, BakedMapPair};
use crate::inputs::LeafBakeInputs;
use rayon::prelude::*;

#[inline]
fn lattice(cx: f32, cy: f32) -> f32 {
    // Match WGSL `u32(cell.x)`: negative floats saturate/wrap via i32->u32 in Rust
    // (coordinates here are always >= 0 because tissue adds +7/+12/+19/+31).
    let ix = (cx as i32) as u32;
    let iy = (cy as i32) as u32;
    let mut h = ix.wrapping_mul(1597334677u32) ^ iy.wrapping_mul(3812015801u32);
    h = (h ^ (h >> 16)).wrapping_mul(2246822519u32);
    (h >> 8) as f32 / 8388608.0 - 1.0
}

#[inline]
fn tissue(qx: f32, qy: f32) -> [f32; 3] {
    let cx = qx.floor();
    let cy = qy.floor();
    let tx = qx - cx;
    let ty = qy - cy;
    let fx = tx * tx * (3.0 - 2.0 * tx);
    let fy = ty * ty * (3.0 - 2.0 * ty);
    let dx = 6.0 * tx * (1.0 - tx);
    let dy = 6.0 * ty * (1.0 - ty);
    let a = lattice(cx, cy);
    let b = lattice(cx + 1.0, cy);
    let e = lattice(cx, cy + 1.0);
    let g = lattice(cx + 1.0, cy + 1.0);
    let lo = mix(a, b, fx);
    let hi = mix(e, g, fx);
    [mix(lo, hi, fy), dx * mix(b - a, g - e, fy), dy * (hi - lo)]
}

#[inline]
fn ridge(x: f32) -> [f32; 2] {
    let h = (1.0 - x * x).max(0.0);
    [h * h, x * h]
}

#[inline]
fn ray_frame(s: f32, side: f32) -> [f32; 4] {
    let x = s - 0.085;
    let qx = x;
    let qy = side * 0.61 + 0.011 * (7.5 * x).sin() + 0.004 * (17.0 * x + side).sin();
    let index = (qy.atan2(qx.max(0.00001)) / 0.47).round().clamp(-3.0, 3.0);
    let angle = index * 0.47;
    let ax = angle.cos();
    let ay = angle.sin();
    let reach = 0.91 - 0.038 * index.abs() - 0.033 * index * index + 0.008 * index;
    [(qx * ax + qy * ay) / reach, qx * (-ay) + qy * ax, ax, ay]
}

#[inline]
fn tooth(along: f32, across: f32, count: f32) -> f32 {
    let phase = fract(
        along * count - 1.9 * across
            + 0.21 * (19.0 * along + across).sin()
            + 0.09 * (45.0 * along).sin(),
    );
    (phase / 0.86).min((1.0 - phase) / 0.14) * smoothstep(0.0, 1.0, count)
}

#[inline]
fn boundary(s: f32, side: f32, ray: [f32; 4], v: &[f32; 20]) -> f32 {
    let n = v[15]; // profile.w
    let lobes = v[16] * n.min(1.0); // margin.x
    let fan = v[17]; // margin.y
    let teeth = v[18] * v[19].min(1.0); // margin.z * min(1, margin.w)
    let carrier = (10.0 * fan.max(lobes.max(teeth))).min(1.0) * (1.0 - 2.0 * v[11]).max(0.0);
    let r = side.abs();
    if carrier == 0.0 {
        return 1.0 - s.max(r);
    }
    let widest = v[12].clamp(0.05, 0.95);
    let t = (s / widest).min((1.0 - s) / (1.0 - widest));
    let exp_p = if s < widest { v[13] } else { v[14] };
    let envelope = (1.5707963 * t).sin().max(0.0).powf(exp_p);
    let phase = n * (s - 0.04 * r + 0.015 * (10.0 * s + side).sin() + 0.014 * side) - 0.5;
    let wave = 0.5 + 0.5 * (6.2831853 * phase).cos();
    let rounded = (1.0 - (1.0 - wave).powf(1.42) + 0.006).sqrt() - 0.077;
    let tip = 1.0 - smoothstep(0.80, 0.98, s);
    let bulb = (1.0 - (2.0 * s - 1.0).abs().powi(2)).max(0.0).sqrt();
    let contour = mix(envelope, bulb, 0.72 * lobes);
    let width = contour * (1.0 - lobes * mix(0.15, 0.84 - 0.88 * rounded, tip));
    let axial = width * (1.0 - 0.115 * teeth * tooth(s, r, v[19])) - r;
    let a = clamp01(ray[0]);
    let breadth = (0.047 + 0.106 * (3.14159265 * a.powf(0.85)).sin()) * (1.0 - 0.57 * a);
    let taper = (3.3 * (1.0 - ray[0])).min(1.0);
    let saw = tooth(a, ray[1].abs() * 3.0, v[19]);
    let finger = breadth * taper * (1.0 - 0.35 * teeth * saw) - ray[1].abs();
    let bx = s - 0.102;
    let by = 0.55 * side;
    let base = 0.102 - (bx * bx + by * by).sqrt();
    let palm = base.max(finger.min((ray[0] * 0.25).min(s - 0.055 + 0.012 * (side * 6.0).sin())));
    mix(1.0 - s.max(r), mix(axial, 3.0 * palm, fan), carrier)
}

#[derive(Clone, Copy)]
struct BaseLeafSample {
    /// Normal xy without cellular micro-grain (combined with resolved grain per mip).
    base_slope: [f32; 2],
    /// Cellular micro-grain value & derivatives (modulated by `resolve` per mip).
    cells: [f32; 3],
    relief: f32,
    depth_base: f32,
    depth_grain_coeff: f32,
    mottle: f32,
    margin: f32,
    covered: f32,
    normal: [f32; 3],
}

#[inline]
fn eval_base_sample(ux: f32, uy: f32, v: &[f32; 20]) -> BaseLeafSample {
    let s = ux;
    let side = 2.0 * uy - 1.0;
    let r = side.abs();
    let roundness = v[11];
    let aspect = v[9] / v[8].max(0.001);
    let slender = 1.0 - smoothstep(0.06, 0.38, aspect);
    let axial = mix(slender, 1.0, roundness);
    let camber = v[10] / (v[9] + v[10]).max(0.001);
    let warp = tissue(ux * 5.0 + 12.0, uy * 3.0 + 12.0)[0];
    let ray = ray_frame(s, side);
    let fan = v[17] * (1.0 - 2.0 * roundness).max(0.0);
    let along = mix(s, ray[0], fan);
    let crosswise = mix(side + 0.009 * (6.28 * s).sin(), ray[1] * 4.0, fan);
    let rib = ridge(crosswise / (0.036 - 0.022 * clamp01(along)));
    let phase = along * v[0] - crosswise.abs() * (0.85 + 0.36 * crosswise.abs())
        + 0.19 * warp
        + 0.14 * side;
    let branch = fract(phase + 0.5) - 0.5;
    let vein_on = smoothstep(0.0, 1.0, v[0]);
    let lat_r = ridge(branch / (0.052 - 0.027 * r));
    let lat_w = (1.0 - smoothstep(0.75, 1.0, r)) * vein_on;
    let lateral = [lat_r[0] * lat_w, lat_r[1] * lat_w];
    let twig = fract(crosswise.abs() * 8.0 - 1.35 * branch.abs() + 0.22 * warp + 0.5) - 0.5;
    let net_r = ridge(twig / 0.072);
    let net_w = smoothstep(0.0, 0.09, crosswise.abs())
        * (1.0 - smoothstep(0.12, 0.48, branch.abs()))
        * vein_on;
    let network = [net_r[0] * net_w, net_r[1] * net_w];
    let strand = ridge((fract(side * 2.5 + 0.035 * warp + 0.5) - 0.5) / 0.23);
    let veins = (1.0 - roundness) * v[1];
    let branch_strength = veins * (1.0 - axial);
    let relief = (veins * rib[0]).max(branch_strength * (0.72 * lateral[0] + 0.32 * network[0]))
        + 0.18 * axial * strand[0];

    let cell_scale = v[4];
    let cell_amp = v[5] * smoothstep(0.0, 1.0, cell_scale);
    let cells_raw = if cell_amp > 0.0 {
        let t = tissue(ux * cell_scale + 31.0, uy * cell_scale + 31.0);
        [t[0] * cell_amp, t[1] * cell_amp, t[2] * cell_amp]
    } else {
        [0.0; 3]
    };

    let mottle_scale = v[7];
    let mottle_on = smoothstep(0.0, 1.0, mottle_scale);
    let mottle = if mottle_on > 0.0 {
        let m0 = tissue(ux * mottle_scale + 7.0, uy * mottle_scale + 7.0)[0] * mottle_on;
        let m1 = tissue(
            ux * mottle_scale * 4.1 + 19.0,
            uy * mottle_scale * 4.1 + 19.0,
        )[0];
        0.94 * m0 + (0.51 * warp + 0.29 * m1) * mottle_on
    } else {
        0.0
    };

    let pillow = -0.25
        * branch_strength
        * (6.2831853 * branch).sin()
        * (1.0 + 0.32 * warp + 0.16 * (6.2831853 * twig).cos());
    let bevel_x = 1.18 * (branch_strength * lateral[1] + pillow);
    let bevel_y =
        1.18 * (veins * rib[1] + branch_strength * network[1] * 0.45 + axial * strand[1] * 0.34);
    let axis_x = mix(1.0, ray[2], fan);
    let axis_y = mix(0.0, ray[3], fan);
    let slope_x = axis_x * bevel_x - axis_y * bevel_y;
    let slope_y = axis_y * bevel_x + axis_x * bevel_y;
    let cup_x = 0.18 * (s - 0.5);
    let cup_y = side * (0.09 + 0.45 * camber + 0.53 * roundness);

    let bx = cup_x + slope_x;
    let by = cup_y + slope_y;
    let nx = bx + cells_raw[1] * 0.19;
    let ny = by + cells_raw[2] * 0.19;
    let inv_n = 1.0 / (nx * nx + ny * ny + 1.0).sqrt();

    let edge_d = 1.0 - boundary(s, side, ray, v);
    let distance = 1.0 - edge_d + 0.1 * smoothstep(0.0, 0.5, roundness);
    let margin = 0.5 + 0.5 * distance / (distance.abs() + 0.025);
    let covered = smoothstep(0.48, 0.52, margin);
    let thin = smoothstep(0.96 - 0.35 * v[6], 1.0, edge_d) * (1.0 - roundness);
    let depth_base = v[2] * (1.0 - 0.24 * thin + 1.35 * relief + 0.23 * warp);
    let depth_grain_coeff = v[2] * 0.06 * cells_raw[0];

    BaseLeafSample {
        base_slope: [bx, by],
        cells: cells_raw,
        relief,
        depth_base,
        depth_grain_coeff,
        mottle,
        margin,
        covered,
        normal: [nx * inv_n, ny * inv_n, inv_n],
    }
}

/// Synthesizes canonical 1024² SDF palmate/serrated leaf + venation + bullation
/// + optical depth RGBA8 maps matching `leaf_bake.wgsl`, with exact hierarchical
/// coverage-preserving mip levels and normal variance.
pub fn bake_leaf_maps(inputs: &LeafBakeInputs, edge: u32, include_mips: bool) -> BakedMapPair {
    assert!(
        edge >= 4 && edge.is_power_of_two(),
        "edge must be power-of-two >= 4"
    );
    let e = edge as usize;
    let v = &inputs.values;
    let footprint0 = 1.0 / (edge as f32);
    let mip_count = if include_mips { edge.ilog2() + 1 } else { 1 };
    let total_bytes = BakedMapPair::total_bytes(edge, mip_count);
    let mut atlas_a = vec![0u8; total_bytes];
    let mut atlas_b = vec![0u8; total_bytes];

    // Evaluate all mip-0 base samples in parallel.
    let mut base_grid = vec![
        BaseLeafSample {
            base_slope: [0.0; 2],
            cells: [0.0; 3],
            relief: 0.0,
            depth_base: 0.0,
            depth_grain_coeff: 0.0,
            mottle: 0.0,
            margin: 0.0,
            covered: 0.0,
            normal: [0.0, 0.0, 1.0],
        };
        e * e
    ];
    base_grid
        .par_chunks_mut(e)
        .enumerate()
        .for_each(|(y, row)| {
            let uy = (y as f32 + 0.5) * footprint0;
            for (x, dst) in row.iter_mut().enumerate() {
                let ux = (x as f32 + 0.5) * footprint0;
                *dst = eval_base_sample(ux, uy, v);
            }
        });

    // Pack mip 0 and hierarchically average exact float channels for mips 1..N.
    // Note: for mips 0..4 (1x1..16x16 footprints), averaging the mip-0 base texel
    // centers matches `leaf_bake.wgsl`'s stratified quadrature identically!
    #[derive(Clone, Copy)]
    struct MipAccum {
        base_n_xy: [f32; 2],
        grain_n_xy: [f32; 2],
        relief: f32,
        depth_base: f32,
        depth_grain: f32,
        grain_x: f32,
        mottle: f32,
        margin: f32,
        covered: f32,
        mean_n: [f32; 3],
    }

    let mut cur_accum: Vec<MipAccum> = base_grid
        .par_iter()
        .map(|s| {
            let bx = s.base_slope[0];
            let by = s.base_slope[1];
            let inv_b = 1.0 / (bx * bx + by * by + 1.0).sqrt();
            let base_n = [bx * inv_b, by * inv_b];
            // Full-resolve normal vs zero-resolve normal difference lets every mip
            // apply its own exact `resolve` cleanly during hierarchical reduction.
            let grain_n = [s.normal[0] - base_n[0], s.normal[1] - base_n[1]];
            MipAccum {
                base_n_xy: base_n,
                grain_n_xy: grain_n,
                relief: s.relief,
                depth_base: s.depth_base,
                depth_grain: s.depth_grain_coeff,
                grain_x: s.cells[0],
                mottle: s.mottle,
                margin: s.margin,
                covered: s.covered,
                mean_n: s.normal,
            }
        })
        .collect();
    drop(base_grid);

    let centre = 128.0 / 255.0;
    let mut dst_a_slice = atlas_a.as_mut_slice();
    let mut dst_b_slice = atlas_b.as_mut_slice();
    let mut cur_e = edge;

    for mip in 0..mip_count {
        let ce = cur_e as usize;
        let fp = 1.0 / (cur_e as f32);
        let resolve = 1.0 - smoothstep(0.35, 1.0, fp * v[4]);
        let cov_mix = smoothstep(0.01, 0.04, fp);
        let level_bytes = ce * ce * 4;
        let (out_a, rest_a) = dst_a_slice.split_at_mut(level_bytes);
        let (out_b, rest_b) = dst_b_slice.split_at_mut(level_bytes);

        out_a
            .par_chunks_mut(ce * 4)
            .zip(out_b.par_chunks_mut(ce * 4))
            .enumerate()
            .for_each(|(y, (row_a, row_b))| {
                for x in 0..ce {
                    let s = &cur_accum[y * ce + x];
                    let rnx = s.base_n_xy[0] + resolve * s.grain_n_xy[0];
                    let rny = s.base_n_xy[1] + resolve * s.grain_n_xy[1];
                    let depth = s.depth_base + resolve * s.depth_grain;
                    let grain = resolve * s.grain_x;
                    let margin_out = mix(s.margin, s.covered, cov_mix);
                    let mlen2 = s.mean_n[0] * s.mean_n[0]
                        + s.mean_n[1] * s.mean_n[1]
                        + s.mean_n[2] * s.mean_n[2];
                    let variance = (1.0 - mlen2).max(0.0);

                    let pa = pack_rgba8([
                        centre + 0.49 * rnx,
                        centre + 0.49 * rny,
                        s.relief,
                        depth / (1.0 + depth),
                    ]);
                    let pb = pack_rgba8([
                        centre + 0.49 * grain,
                        centre + 0.49 * s.mottle,
                        margin_out,
                        8.0 * variance,
                    ]);
                    row_a[x * 4..x * 4 + 4].copy_from_slice(&pa);
                    row_b[x * 4..x * 4 + 4].copy_from_slice(&pb);
                }
            });

        dst_a_slice = rest_a;
        dst_b_slice = rest_b;

        if mip + 1 < mip_count {
            let next_e = (cur_e >> 1).max(1) as usize;
            let mut next_accum = vec![
                MipAccum {
                    base_n_xy: [0.0; 2],
                    grain_n_xy: [0.0; 2],
                    relief: 0.0,
                    depth_base: 0.0,
                    depth_grain: 0.0,
                    grain_x: 0.0,
                    mottle: 0.0,
                    margin: 0.0,
                    covered: 0.0,
                    mean_n: [0.0; 3],
                };
                next_e * next_e
            ];
            next_accum
                .par_chunks_mut(next_e)
                .enumerate()
                .for_each(|(y, row)| {
                    let sy = y * 2;
                    for (x, dst) in row.iter_mut().enumerate() {
                        let sx = x * 2;
                        let s00 = &cur_accum[sy * ce + sx];
                        let s10 = &cur_accum[sy * ce + sx + 1];
                        let s01 = &cur_accum[(sy + 1) * ce + sx];
                        let s11 = &cur_accum[(sy + 1) * ce + sx + 1];
                        *dst = MipAccum {
                            base_n_xy: [
                                0.25 * (s00.base_n_xy[0]
                                    + s10.base_n_xy[0]
                                    + s01.base_n_xy[0]
                                    + s11.base_n_xy[0]),
                                0.25 * (s00.base_n_xy[1]
                                    + s10.base_n_xy[1]
                                    + s01.base_n_xy[1]
                                    + s11.base_n_xy[1]),
                            ],
                            grain_n_xy: [
                                0.25 * (s00.grain_n_xy[0]
                                    + s10.grain_n_xy[0]
                                    + s01.grain_n_xy[0]
                                    + s11.grain_n_xy[0]),
                                0.25 * (s00.grain_n_xy[1]
                                    + s10.grain_n_xy[1]
                                    + s01.grain_n_xy[1]
                                    + s11.grain_n_xy[1]),
                            ],
                            relief: 0.25 * (s00.relief + s10.relief + s01.relief + s11.relief),
                            depth_base: 0.25
                                * (s00.depth_base
                                    + s10.depth_base
                                    + s01.depth_base
                                    + s11.depth_base),
                            depth_grain: 0.25
                                * (s00.depth_grain
                                    + s10.depth_grain
                                    + s01.depth_grain
                                    + s11.depth_grain),
                            grain_x: 0.25 * (s00.grain_x + s10.grain_x + s01.grain_x + s11.grain_x),
                            mottle: 0.25 * (s00.mottle + s10.mottle + s01.mottle + s11.mottle),
                            margin: 0.25 * (s00.margin + s10.margin + s01.margin + s11.margin),
                            covered: 0.25 * (s00.covered + s10.covered + s01.covered + s11.covered),
                            mean_n: [
                                0.25 * (s00.mean_n[0]
                                    + s10.mean_n[0]
                                    + s01.mean_n[0]
                                    + s11.mean_n[0]),
                                0.25 * (s00.mean_n[1]
                                    + s10.mean_n[1]
                                    + s01.mean_n[1]
                                    + s11.mean_n[1]),
                                0.25 * (s00.mean_n[2]
                                    + s10.mean_n[2]
                                    + s01.mean_n[2]
                                    + s11.mean_n[2]),
                            ],
                        };
                    }
                });
            cur_accum = next_accum;
            cur_e = next_e as u32;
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
