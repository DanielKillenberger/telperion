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
/// half the authored reach, and longer ones are laid no shorter than
/// their shortest internode. Size the shared shoot for those shorter
/// axes, and where the wood crooks for the straight wood its bends
/// leave of one (`twig_steer::seat_share`): a rigid shoot longer than
/// its seat is borne by none.
pub(super) fn shootlet_spacing(traits: &Traits) -> f64 {
    use super::twig_steer::{seat_share, shortest_internode};
    (traits.twig_reach_m * 0.25).min(shortest_internode(traits) * seat_share(traits))
}

fn build_conifer_frond(base: &Element, density: f64, spacing: f64) -> (Element, f64) {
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

    for i in 0..n_needles {
        let k = key_mix(0x5350_5255, i as u64, n_needles as u64, 0x4E44);
        let f = (i as f64) / ((n_needles - 1).max(1) as f64);
        let jitter_y =
            (unit_f64(key_mix(k, 1, 2, 3)) - 0.5) * 0.90 * (shoot_len / (n_needles as f64));
        let y_pos = 0.003 + f * (fit * shoot_len) + fit * jitter_y;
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
        let roll_up = Vec3::new(roll_j.sin_fixed() * 0.35, 0.82, 0.55);
        let dir = Vec3::new(rx * lateral, forward, rz * lateral + 0.05);
        let sc = (1.02 - 0.20 * f * f) * (0.85 + 0.26 * unit_f64(key_mix(k, 13, 14, 15)));
        axis_length = axis_length.max(y_pos);
        let orig = Vec3::new(0., y_pos, 0.);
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
            sc,
            sc * 0.92,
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
                scale: sc,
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
    opposite_leaves: f64,
) -> (Element, f64) {
    if base.positions.is_empty() || traits.cauline_frac <= 0.0 {
        return (base, 0.);
    }
    let base_area = element_optical_area(&base);
    let ratio = target_area / base_area;
    if ratio > 7.5 {
        let density = ((ratio.ln_fixed() - 7.5_f64.ln_fixed())
            / (120.0_f64.ln_fixed() - 7.5_f64.ln_fixed()))
        .clamp(0.0, 1.0);
        return build_conifer_frond(&base, density, shootlet_spacing(traits));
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
    let planarity = traits
        .lateral_planarity
        .max(traits.twig_plagiotropy)
        .clamp(0.0, 1.0);
    let opp = if opposite_leaves < 0.0 {
        0.0
    } else if opposite_leaves > 1.0 {
        1.0
    } else {
        opposite_leaves
    };
    let n_nodes = k.div_ceil(2);
    let has_terminal = (k % 2) == 1;

    // A leaf every 32 mm of axis, closer where the shoot's internodes
    // leave less straight wood under it.
    let axis_length = (0.032 * k as f64).min(super::twig_steer::spray_run(traits));
    let mut max_sc = 0.0_f64;
    let k_denom = (k - 1).max(1) as f64;
    for i in 0..k {
        let f_alt = (i as f64) / k_denom;

        let phi_raw = (i as f64) * traits.phyllotaxis_rad;
        let side = if (i % 2) == 0 { 1.0 } else { -1.0 };
        let dir_alt = if i + 1 == k {
            Vec3::new(0.0, 1.0, 0.12 * (1.0 - planarity))
        } else {
            let px = side * (0.68 + 0.12 * planarity)
                + (1.0 - planarity) * (0.55 * phi_raw.cos_fixed() - side * 0.68);
            let pz = (1.0 - planarity) * 0.55 * phi_raw.sin_fixed() + 0.14 * planarity;
            Vec3::new(px, 0.68, pz)
        };
        let (f, dir) = if opp > 0.0 {
            let pair_idx = i / 2;
            let pair_mem = i % 2;
            let f_opp = if n_nodes <= 1 {
                0.5
            } else {
                (pair_idx as f64) / ((n_nodes - 1) as f64)
            };
            let dir_opp = if has_terminal && i + 1 == k {
                Vec3::new(0.0, 1.0, 0.0)
            } else {
                let phi_opp = (pair_idx as f64) * std::f64::consts::FRAC_PI_2
                    + (pair_mem as f64) * std::f64::consts::PI;
                Vec3::new(0.76 * phi_opp.cos_fixed(), 0.58, 0.76 * phi_opp.sin_fixed())
            };
            (
                f_alt + opp * (f_opp - f_alt),
                Vec3::new(
                    dir_alt.x + opp * (dir_opp.x - dir_alt.x),
                    dir_alt.y + opp * (dir_opp.y - dir_alt.y),
                    dir_alt.z + opp * (dir_opp.z - dir_alt.z),
                ),
            )
        } else {
            (f_alt, dir_alt)
        };
        let sc_alt = 0.88 + 0.22 * (1.0 - (f_alt - 0.5).abs() * 2.0);
        let sc = if opp > 0.0 && !(has_terminal && i + 1 == k) {
            let mate = i ^ 1;
            let f_mate = (mate as f64) / k_denom;
            let sc_mate = 0.88 + 0.22 * (1.0 - (f_mate - 0.5).abs() * 2.0);
            let sc_pair_sq = 0.5 * (sc_alt * sc_alt + sc_mate * sc_mate);
            (sc_alt * sc_alt + opp * (sc_pair_sq - sc_alt * sc_alt)).sqrt()
        } else {
            sc_alt
        };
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
