//! Generalized real-scale composite foliage spray builder (`fn-384`).
//! Tiles needle-scale elements (`ratio > 7.5`) into a 3D conifer frond, and groups
//! broadleaf blades (`k = round(ratio)` in `1..=5`) at `traits.phyllotaxis_rad`
//! flattened by `twig_plagiotropy` so foliage renders at near-1x botanical scale,
//! one instance per composite shootlet. Zero species branches.

use super::rng::{key_mix, unit_f64};
use super::spray_lod::{build_conifer_levels, ShootNeedle};
use super::traits::Traits;
use crate::math::{Transcendental, Vec3};
use crate::pipeline::foliage::{Element, Level};

/// The optical area one composite twiglet or shootlet groups, in square metres
/// at a scale of one (75 cm²). A grouping scale for the spray builder and the
/// leaf plan, not a ceiling on how many a tree carries.
pub(crate) const SHOOTLET_TARGET_AREA: f64 = 0.0075;

/// Compute one-sided optical area of a foliage element mesh.
pub fn element_optical_area(element: &Element) -> f64 {
    let mut tri_area = 0.0_f64;
    for tri in element.indices.chunks_exact(3) {
        let (p0, p1, p2) = (
            element.positions[tri[0] as usize],
            element.positions[tri[1] as usize],
            element.positions[tri[2] as usize],
        );
        let (ax, ay, az) = (p1.x - p0.x, p1.y - p0.y, p1.z - p0.z);
        let (bx, by, bz) = (p2.x - p0.x, p2.y - p0.y, p2.z - p0.z);
        let (cx, cy, cz) = (ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx);
        tri_area += 0.5 * (cx * cx + cy * cy + cz * cz).sqrt();
    }
    // Optical area includes partially covered pixels at crown scale.
    // Estimate the missing share of the carrier from the rounded sinuses,
    // the spaces between rays and the mean cut of a triangular tooth.
    if let Some(a) = &element.anatomy {
        let [_, _, _, count, depth, fan, teeth, frequency] = a.outline.map(f64::from);
        let axial = 0.22 * depth * count.min(1.);
        let cut = axial + fan * (0.24 - axial) + 0.0575 * teeth * frequency.min(1.);
        tri_area *= 1. - cut * (1. - 2. * element.section_roundness).max(0.);
    }
    let round_div = 1.0 + (std::f64::consts::PI - 1.0) * element.section_roundness;
    (tri_area / round_div).max(1e-6)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn append_transformed_aniso(
    base: &Element,
    src_indices: &[u32],
    origin: Vec3,
    dir: Vec3,
    roll_up: Vec3,
    sc_len: f64,
    sc_rad: f64,
    positions: &mut Vec<Vec3>,
    indices: &mut Vec<u32>,
    coords: &mut Vec<f32>,
    has_coords: bool,
) {
    let dl = (dir.x * dir.x + dir.y * dir.y + dir.z * dir.z)
        .sqrt()
        .max(1e-9);
    let y = Vec3::new(dir.x / dl, dir.y / dl, dir.z / dl);
    let rx = y.y * roll_up.z - y.z * roll_up.y;
    let ry = y.z * roll_up.x - y.x * roll_up.z;
    let rz = y.x * roll_up.y - y.y * roll_up.x;
    let rl = (rx * rx + ry * ry + rz * rz).sqrt();
    let x = if rl > 1e-6 {
        Vec3::new(rx / rl, ry / rl, rz / rl)
    } else {
        let alt = Vec3::new(1.0, 0.0, 0.0);
        let ax = y.y * alt.z - y.z * alt.y;
        let ay = y.z * alt.x - y.x * alt.z;
        let az = y.x * alt.y - y.y * alt.x;
        let al = (ax * ax + ay * ay + az * az).sqrt().max(1e-9);
        Vec3::new(ax / al, ay / al, az / al)
    };
    let z = Vec3::new(
        x.y * y.z - x.z * y.y,
        x.z * y.x - x.x * y.z,
        x.x * y.y - x.y * y.x,
    );
    let v_off = positions.len() as u32;
    for p in &base.positions {
        let (px, py, pz) = (p.x * sc_rad, p.y * sc_len, p.z * sc_rad);
        positions.push(Vec3::new(
            origin.x + x.x * px + y.x * py + z.x * pz,
            origin.y + x.y * px + y.y * py + z.y * pz,
            origin.z + x.z * px + y.z * py + z.z * pz,
        ));
    }
    if has_coords {
        coords.extend_from_slice(&base.coords);
    }
    for &idx in src_indices {
        indices.push(v_off + idx);
    }
}

/// Short primary twigs have two internodes and vary down to roughly
/// half the authored reach. Size the shared shoot for those shorter axes.
pub(super) fn shootlet_spacing(traits: &Traits) -> f64 {
    traits.twig_reach_m * 0.25
}

fn build_conifer_frond(
    base: &Element,
    density: f64,
    spacing: f64,
    scale_appress: f64,
    spray_flatten: f64,
) -> (Element, f64) {
    // `base.levels[0]` is a 1-ring needle (8 tris) for hero/far LOD;
    // `base.levels[1]` keeps both t=0.2 and t=0.8 rings (16 tris) so close-up
    // needles stay parallel-sided 4-sided shafts with blunt tips (never diamond
    // blades). Needle 0 keeps `&base.indices` so `Element::anatomy` stays intact.
    let level_slice = |idx: usize| -> &[u32] {
        if let Some(lvl) = base.levels.get(idx) {
            let s = lvl.indices.start as usize;
            let e = lvl.indices.end as usize;
            if e <= base.level_indices.len() && s < e {
                return &base.level_indices[s..e];
            }
        }
        &base.indices
    };
    let coarse_indices = level_slice(0);
    let fine_indices = if base.levels.len() >= 2 {
        level_slice(1)
    } else {
        &base.indices
    };
    // Real-scale 3D Picea abies shootlet seated dead-center along the woody twig
    // axis (0, y, 0), validated against OSU-SPRUCE (12-25 mm), FAO/European Atlas
    // (1.0-1.8 mm width), Stenberg/Niinemets (30-60 deg angle), and S4/S5 photos.
    let d_c = if density < 0.0 {
        0.0
    } else if density > 1.0 {
        1.0
    } else {
        density
    };
    // Keep needle length and axial density when the shoot shrinks.
    let shoot_len = 0.140 + 0.015 * d_c;
    let fit = (spacing / shoot_len).min(1.);
    let n_needles = ((100.0 + 44.0 * d_c) * fit).round() as usize;
    let n_base_v = base.positions.len();
    let has_coords = base.coords.len() == 2 * n_base_v;
    let mut positions = Vec::with_capacity(n_base_v * n_needles);
    let mut indices = Vec::with_capacity(fine_indices.len() * n_needles + base.indices.len());
    let mut coarse = Vec::with_capacity(coarse_indices.len() * n_needles + base.indices.len());
    let mut coords = Vec::with_capacity(if has_coords {
        2 * n_base_v * n_needles
    } else {
        0
    });
    let mut mid_needles = Vec::with_capacity(n_needles.div_ceil(3));
    let mut axis_length = 0.0_f64;
    let golden = 2.399963229728653_f64;

    let sa = scale_appress;
    let sf = spray_flatten;
    let pinna_mix = sf * sa;
    let n_axial = n_needles.div_ceil(5);
    let n_lat = n_needles.saturating_sub(n_axial);
    let len = fit * shoot_len;
    // Measure actual element axial extent so imbricate pinnae always maintain
    // continuous shingle overlap with zero detached gaps at any element size.
    let mut base_min_y = f64::INFINITY;
    let mut base_max_y = f64::NEG_INFINITY;
    for p in &base.positions {
        if p.y < base_min_y {
            base_min_y = p.y;
        }
        if p.y > base_max_y {
            base_max_y = p.y;
        }
    }
    let base_len = if base_max_y > base_min_y {
        base_max_y - base_min_y
    } else {
        0.012
    };

    for i in 0..n_needles {
        let k = key_mix(0x5350_5255, i as u64, n_needles as u64, 0x4E44);
        let f = (i as f64) / ((n_needles - 1).max(1) as f64);
        let jitter_y =
            (unit_f64(key_mix(k, 1, 2, 3)) - 0.5) * 0.90 * (shoot_len / (n_needles as f64));
        let y_pos = 0.003 + f * len + fit * jitter_y;
        // Start phase at +PI/2 so needle 0 is naturally an upper-combed needle.
        let raw_phi = std::f64::consts::FRAC_PI_2
            + (i as f64) * golden
            + (unit_f64(key_mix(k, 4, 5, 6)) - 0.5) * 0.48;
        let mut rx = raw_phi.cos_fixed();
        let mut rz = raw_phi.sin_fixed();
        if rz < 0.0 {
            rz *= 0.28;
            rx = if rx >= 0.0 { rx + 0.36 } else { rx - 0.36 };
        }
        let r_len = (rx * rx + rz * rz).sqrt();
        if r_len > 1e-6 {
            rx /= r_len;
            rz /= r_len;
        }
        // Validated against Stenberg/Niinemets (30-60 deg), OSU-SPRUCE, and S4/S5:
        // - Upper ridge needles (`upper^2`) comb forward at ~26-34 deg toward tip.
        // - Lateral/flank needles sweep forward at ~44-55 deg giving S5's 2.8 cm shoot width.
        // - `roll_up` biases needle curl forward toward the shoot tip (sabre curve).
        // - `sc_rad = sc * 0.92` keeps needle width 1.3-1.8 mm (real Picea abies).
        let upper = if rz > 0.0 { rz } else { 0.0 };
        let forward = 0.62
            + 0.92 * upper * upper
            + 0.30 * f * f
            + (unit_f64(key_mix(k, 7, 8, 9)) - 0.5) * 0.22;
        let lateral = 0.92 - 0.14 * f + (unit_f64(key_mix(k, 10, 11, 12)) - 0.5) * 0.18;
        let roll_j = (unit_f64(key_mix(k, 16, 17, 18)) - 0.5) * 0.45;
        let roll_up_0 = Vec3::new(roll_j.sin_fixed() * 0.35, 0.82, 0.55);
        let dir_0 = Vec3::new(rx * lateral, forward, rz * lateral + 0.05);
        let sc = (1.02 - 0.20 * f * f) * (0.85 + 0.26 * unit_f64(key_mix(k, 13, 14, 15)));
        axis_length = axis_length.max(y_pos);
        let orig_0 = Vec3::new(0., y_pos, 0.);
        let (orig, dir, roll_up, sc_len, sc_rad) = if sa == 0.0 && sf == 0.0 {
            (orig_0, dir_0, roll_up_0, sc, sc * 0.92)
        } else {
            // 3D appressed awl/scale direction: pulls radial shoots forward
            // along +Y as `scale_appress` rises.
            let dir_3d = if sa == 0.0 {
                dir_0
            } else {
                Vec3::new(
                    rx * lateral * (1.0 - 0.58 * sa),
                    forward + 0.95 * sa,
                    rz * lateral * (1.0 - 0.58 * sa) + 0.05 * (1.0 - sa),
                )
            };
            // Planar 2-ranked comb direction (Coast Redwood / Yew / Hemlock)
            // when `spray_flatten = 1, scale_appress = 0`.
            let comb_side = if (i % 2) == 0 { 1.0 } else { -1.0 };
            let j_cx = (unit_f64(key_mix(k, 19, 20, 21)) - 0.5) * 0.14;
            let j_cy = (unit_f64(key_mix(k, 22, 23, 24)) - 0.5) * 0.12;
            let j_cz = (unit_f64(key_mix(k, 25, 26, 27)) - 0.5) * 0.08;
            let dir_comb = Vec3::new(
                comb_side * (0.78 + j_cx),
                0.62 + 0.22 * f + j_cy,
                0.04 + j_cz,
            );
            // Planar overlapping pinnate imbricate scale spray (Cedar / Thuja /
            // Cypress) when both `spray_flatten` and `scale_appress` are active.
            let z_step = base_len * 0.05;
            let (orig_pinna, dir_scale_flat) = if i % 5 == 0 {
                let z_off = if i == 0 { 0.0 } else { z_step * comb_side };
                (
                    Vec3::new(0.0, y_pos, z_off),
                    Vec3::new(comb_side * 0.28, 0.96, 0.04 * comb_side),
                )
            } else {
                const PINNAE: usize = 14;
                let sub_rank = i - (i / 5) - 1;
                let n_lat_nz = if n_lat > 0 { n_lat } else { 1 };
                let pinna_idx = (sub_rank * PINNAE) / n_lat_nz;
                // Exact inverse of `floor(sub_rank * PINNAE / n_lat_nz)` uses
                // ceiling division so every pinna starts at exact `u_p = 0.0`
                // on the rachis and ends at exact `u_p = 1.0`.
                let w_start = (pinna_idx * n_lat_nz).div_ceil(PINNAE);
                let w_end = ((pinna_idx + 1) * n_lat_nz).div_ceil(PINNAE);
                let span = w_end.saturating_sub(w_start);
                let denom = if span > 1 { (span - 1) as f64 } else { 1.0 };
                let u_p = (sub_rank.saturating_sub(w_start) as f64) / denom;
                let f_pinna = (pinna_idx as f64 + 0.30) / (PINNAE as f64 + 0.20);
                let p_side = if (pinna_idx % 2) == 0 { 1.0 } else { -1.0 };
                let y_attach = 0.004 + f_pinna * len * 0.86;
                let desired_len = len * 0.46 * (1.0 - 0.76 * f_pinna * f_pinna);
                // Bound pinna reach by `(span - 1)` intervals * `0.34 * base_len`
                // (< 0.50 * min_distal_taper 0.82 * min_jitter 0.85 = 0.3485) so
                // every consecutive scale pair overlaps by >= 50% at any element size.
                let overlap_reach = (span.saturating_sub(1) as f64) * base_len * 0.34;
                let pinna_len = if desired_len < overlap_reach {
                    desired_len
                } else {
                    overlap_reach
                };
                // Graceful forward-sweeping pinna arc in the X-Y spray plane.
                let px_base = p_side * (0.64 - 0.22 * f_pinna);
                let px_dir = px_base * (1.0 - 0.28 * u_p);
                let py_dir = (1.0 - px_dir * px_dir).sqrt();
                let z_arch = base_len * 0.08 * u_p * (1.0 - 2.0 * u_p) + z_step * comb_side;
                let sub_side = if (sub_rank % 2) == 0 { 1.0 } else { -1.0 };
                let splay = 0.28 * (1.0 - 0.50 * u_p);
                let lat_x = -py_dir;
                let lat_y = px_dir;
                let arc_x = p_side * (0.64 - 0.22 * f_pinna) * (1.0 - 0.14 * u_p);
                let arc_y = (1.0 - arc_x * arc_x).sqrt();
                (
                    Vec3::new(
                        arc_x * pinna_len * u_p,
                        y_attach + arc_y * pinna_len * u_p,
                        z_arch,
                    ),
                    Vec3::new(
                        px_dir + lat_x * sub_side * splay,
                        py_dir + lat_y * sub_side * splay,
                        0.04 * sub_side,
                    ),
                )
            };
            let orig = orig_0.lerp(orig_pinna, pinna_mix);
            let dir_flat = dir_comb
                .normalized()
                .lerp(dir_scale_flat.normalized(), sa)
                .normalized();
            let dir = dir_3d.normalized().lerp(dir_flat, sf).normalized();
            let roll_up = roll_up_0.lerp(Vec3::new(0.0, 0.08, 1.0), sf);
            // Keep per-element longitudinal and radial scale independent of
            // `spray_flatten` so flattening conserves composite optical area
            // identically at every `scale_appress` in [0, 1].
            let sc_len = sc;
            let sc_rad = sc * (0.92 + 0.18 * sa);
            (orig, dir, roll_up, sc_len, sc_rad)
        };
        let v_off = positions.len() as u32;
        let use_fine = if i == 0 {
            &base.indices[..]
        } else {
            fine_indices
        };
        append_transformed_aniso(
            base,
            use_fine,
            orig,
            dir,
            roll_up,
            sc_len,
            sc_rad,
            &mut positions,
            &mut indices,
            &mut coords,
            has_coords,
        );
        // A simplified shaft has no peg triangles. Its base vertex
        // therefore reaches the shoot axis itself.
        if i != 0 && base.anatomy.is_some() {
            positions[v_off as usize] = orig;
        }
        let use_coarse = if i == 0 {
            &base.indices[..]
        } else {
            coarse_indices
        };
        for &idx in use_coarse {
            coarse.push(v_off + idx);
        }
        if i % 3 == 0 {
            mid_needles.push(ShootNeedle {
                origin: orig,
                dir,
                roll_up,
                scale: sc_len,
                rad_scale: sc_rad,
            });
        }
    }
    let (level_indices, levels) = build_conifer_levels(
        base,
        coarse_indices,
        fine_indices,
        n_needles,
        &mid_needles,
        &coarse,
        &indices,
        &mut positions,
        &mut coords,
        has_coords,
    );
    (
        Element {
            section_roundness: base.section_roundness,
            positions,
            indices,
            coords,
            anatomy: base.anatomy.clone(),
            level_indices,
            levels,
            stalk: 0.0,
        },
        axis_length,
    )
}

/// Keep one side of the petiole, including both cap centres, at every
/// resolution. Give it its own vertices so the other three sides can
/// collapse together without pulling it off the blade or twig.
fn retain_petiole(base: &mut Element) {
    let Some(anatomy) = &base.anatomy else {
        return;
    };
    let start = anatomy.vertices.end;
    let strip = anatomy.indices.end..anatomy.indices.end + 12;
    let next = base.positions.len() as u32;
    for i in [0, 1, 4, 5, 8, 9] {
        base.positions.push(base.positions[start + i]);
        base.coords
            .extend_from_within(2 * (start + i)..2 * (start + i + 1));
    }
    for idx in &mut base.indices[strip.clone()] {
        let i = *idx - start as u32;
        *idx = next + (i / 4) * 2 + i % 4;
    }
    let old = std::mem::take(&mut base.level_indices);
    for level in &mut base.levels {
        let first = base.level_indices.len() as u32;
        if level.deviation == 0. {
            base.level_indices.extend_from_slice(&base.indices);
        } else {
            base.level_indices
                .extend_from_slice(&old[level.indices.start as usize..level.indices.end as usize]);
            base.level_indices
                .extend_from_slice(&base.indices[strip.clone()]);
        }
        level.indices = first..base.level_indices.len() as u32;
    }
}

/// The composite and the length of wood between its origin and last attachment.
pub fn build_composite_spray(
    mut base: Element,
    target_area: f64,
    traits: &Traits,
    scale_appress: f64,
    spray_flatten: f64,
    grouping_area: Option<f64>,
) -> (Element, f64) {
    if base.positions.is_empty() || traits.cauline_frac <= 0.0 {
        return (base, 0.);
    }
    let base_area = grouping_area.unwrap_or_else(|| element_optical_area(&base));
    let ratio = target_area / base_area;
    if ratio > 7.5 {
        let density = ((ratio.ln_fixed() - 7.5_f64.ln_fixed())
            / (120.0_f64.ln_fixed() - 7.5_f64.ln_fixed()))
        .clamp(0.0, 1.0);
        return build_conifer_frond(
            &base,
            density,
            shootlet_spacing(traits),
            scale_appress,
            spray_flatten,
        );
    }
    retain_petiole(&mut base);
    let k = ratio.round().clamp(1.0, 5.0) as usize;
    if k <= 1 {
        return (base, 0.);
    }
    let n_base_v = base.positions.len();
    let has_coords = base.coords.len() == 2 * n_base_v;
    let mut positions = Vec::with_capacity(n_base_v * k);
    let mut indices = Vec::with_capacity(base.indices.len() * k);
    let mut coords = Vec::with_capacity(if has_coords { 2 * n_base_v * k } else { 0 });
    let base_planarity = traits
        .lateral_planarity
        .max(traits.twig_plagiotropy)
        .clamp(0.0, 1.0);
    let planarity = if spray_flatten == 0.0 {
        base_planarity
    } else {
        base_planarity + spray_flatten * (1.0 - base_planarity)
    };

    let axis_length = 0.032 * k as f64;
    let mut max_sc = 0.0_f64;
    for i in 0..k {
        let f = (i as f64) / ((k - 1).max(1) as f64);

        let phi_raw = (i as f64) * traits.phyllotaxis_rad;
        let side = if (i % 2) == 0 { 1.0 } else { -1.0 };
        let dir = if i + 1 == k {
            Vec3::new(0.0, 1.0, 0.12 * (1.0 - planarity))
        } else {
            let px = side * (0.68 + 0.12 * planarity)
                + (1.0 - planarity) * (0.55 * phi_raw.cos_fixed() - side * 0.68);
            let pz = (1.0 - planarity) * 0.55 * phi_raw.sin_fixed()
                + 0.14 * planarity * (1.0 - 0.7 * spray_flatten);
            let py = if spray_flatten == 0.0 {
                0.68
            } else {
                0.68 + 0.24 * spray_flatten
            };
            Vec3::new(px, py, pz)
        };
        let sc = 0.88 + 0.22 * (1.0 - (f - 0.5).abs() * 2.0);
        if sc > max_sc {
            max_sc = sc;
        }
        append_transformed_aniso(
            &base,
            &base.indices,
            Vec3::new(0., f * axis_length, 0.),
            dir,
            Vec3::new(0.0, 0.0, 1.0),
            sc,
            sc,
            &mut positions,
            &mut indices,
            &mut coords,
            has_coords,
        );
    }
    // Replicate every simplification level of `base` across all `k` copies,
    // scaling each level's geometric deviation by `max_sc` so `select.wgsl`
    // steps down smoothly at < 0.5 px screen error and shadow casters use the
    // coarsest level instead of the full-resolution mesh.
    let mut level_indices = Vec::new();
    let mut levels = Vec::new();
    if !base.levels.is_empty() && !base.level_indices.is_empty() {
        level_indices.reserve(base.level_indices.len() * k);
        levels.reserve(base.levels.len());
        for lvl in &base.levels {
            let (s, e) = (lvl.indices.start as usize, lvl.indices.end as usize);
            if e > base.level_indices.len() || s >= e {
                continue;
            }
            let out_start = level_indices.len() as u32;
            for i in 0..k {
                let v_off = (i * n_base_v) as u32;
                for &idx in &base.level_indices[s..e] {
                    level_indices.push(v_off + idx);
                }
            }
            levels.push(Level {
                indices: out_start..level_indices.len() as u32,
                deviation: lvl.deviation * max_sc,
            });
        }
    }
    if levels.is_empty() {
        level_indices = indices.clone();
        levels.push(Level {
            indices: 0..indices.len() as u32,
            deviation: 0.0,
        });
    }
    (
        Element {
            section_roundness: base.section_roundness,
            positions,
            indices,
            coords,
            anatomy: base.anatomy.clone(),
            level_indices,
            levels,
            stalk: 0.0,
        },
        axis_length,
    )
}
