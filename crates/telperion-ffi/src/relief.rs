//! Girth- & furrow-gated rest-pose LOD0 macro bark silhouette relief (Option A).
//!
//! Strictly activates only where `furrow > 0.14`, `ridge_scale > 0.004`, `!papery`,
//! and thick lower trunk (`y < 6 m`, `r > 0.10 m`) or primary surface roots (`r > 0.10 m`)
//! exist. Smooth-bark species, young stems, branches, twigs, and LOD1/LOD2 pay zero extra
//! vertices and zero runtime WPO / HWRT BLAS refit cost.

use crate::mesh::{compute_tangents, split_wood_uv_seam};
use telperion_core::{
    material::MaterialParams,
    surface::{Curve, CurvePoint, FlatWood},
};
use telperion_materials::{
    cpu::{
        bake_bark_maps,
        bark::{
            bark_blend_cpu, bark_coords_collar_cpu, bark_displacement_offset_cpu, bark_relief_cpu,
            sample_bark_height_bilinear,
        },
    },
    BarkBakeInputs,
};

const RELIEF_MIN_RADIUS_M: f64 = 0.10;
const RELIEF_TRUNK_MAX_Y_M: f64 = 6.0;
const RELIEF_TRUNK_FADE_Y_M: f64 = 4.5;
const RELIEF_BAKE_EDGE: u32 = 256;
const RELIEF_AXIAL_STEP_M: f64 = 0.075;

pub(crate) struct OwnedWoodBuffers {
    pub collapse_deltas: Vec<[f32; 3]>,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub tangents: Vec<f32>,
    pub uvs: Vec<f32>,
    pub colors: Vec<f32>,
    pub limb_ids: Vec<u32>,
    pub bark_maturation: Vec<f32>,
    pub radii: Vec<f32>,
    pub sky_visibility: Vec<f32>,
    /// Per-vertex dual-chart parent collar contact `[parent_along, parent_angle_rad, parent_radius, parent_share]`.
    pub parent_contacts: Vec<f32>,
    pub indices: Vec<u32>,
}

#[inline]
fn smoothstep_f64(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0).max(1e-9)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn smoothstep_f32(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0).max(1e-9)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn bark_age_at(mat: &MaterialParams, radius: f64, height: f64) -> f64 {
    let r_age = if mat.mature_radius > 0.0 {
        smoothstep_f64(
            mat.mature_radius,
            mat.mature_radius + mat.mature_span,
            radius,
        )
    } else {
        0.0
    };
    if mat.upper_bark_height > 0.0 {
        let h_age = 1.0
            - smoothstep_f64(
                mat.upper_bark_height,
                mat.upper_bark_height + mat.upper_bark_span,
                height,
            );
        if mat.mature_radius > 0.0 {
            r_age * h_age
        } else {
            h_age
        }
    } else {
        r_age
    }
}

fn effective_furrow_at(mat: &MaterialParams, radius: f64, height: f64) -> f32 {
    let has_mature = mat.mature_radius > 0.0 || mat.upper_bark_height > 0.0;
    if has_mature {
        let age = bark_age_at(mat, radius, height);
        (mat.furrow_strength + age * (mat.mature_furrow_strength - mat.furrow_strength)) as f32
    } else {
        mat.furrow_strength as f32
    }
}

fn relief_zone_weight(is_trunk: bool, radius: f64, y: f64) -> f64 {
    let r_w = smoothstep_f64(RELIEF_MIN_RADIUS_M, 0.15, radius);
    if is_trunk {
        let h_w = 1.0 - smoothstep_f64(RELIEF_TRUNK_FADE_Y_M, RELIEF_TRUNK_MAX_Y_M, y);
        r_w * h_w
    } else {
        r_w
    }
}

fn effective_papery(mat: &MaterialParams) -> f32 {
    let lenticels = mat.lenticel_strength
        * smoothstep_f64(0.0, 0.001, mat.lenticel_length)
        * smoothstep_f64(0.0, 1.0, mat.lenticel_density);
    (lenticels + mat.peel_curl).clamp(0.0, 1.0) as f32
}

fn ring_sides_for(is_trunk: bool, radius: f64, y: f64, local_gate: f64) -> u32 {
    let w = relief_zone_weight(is_trunk, radius, y) * local_gate;
    let base = ((radius * 64.0).round() as u32).clamp(12, 32);
    if w <= 1e-4 {
        return base;
    }
    let girth = smoothstep_f64(RELIEF_MIN_RADIUS_M, 0.45, radius);
    let target = if is_trunk {
        96.0 + 48.0 * girth
    } else {
        64.0 + 32.0 * girth
    };
    let blended = base as f64 + (target - base as f64) * w;
    (blended.round() as u32).clamp(base, 144)
}

fn zipper_rings(indices: &mut Vec<u32>, a: u32, na: u32, b: u32, nb: u32) {
    if na == nb {
        for k in 0..na {
            let next = if k + 1 == na { 0 } else { k + 1 };
            indices.extend_from_slice(&[a + k, a + next, b + k, a + next, b + next, b + k]);
        }
        return;
    }
    for i in 0..na {
        let j = ((i + 1) * nb - 1) / na;
        indices.extend_from_slice(&[a + i, a + (i + 1) % na, b + j]);
    }
    for j in 0..nb {
        let i = (j + 1) * na / nb;
        indices.extend_from_slice(&[a + i % na, b + (j + 1) % nb, b + j]);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn finalize_wood_buffers(
    mut positions: Vec<f32>,
    mut normals: Vec<f32>,
    mut coords: Vec<f32>,
    mut run_ids: Vec<u32>,
    mut limb_ids: Vec<u32>,
    mut sky_visibility: Vec<f32>,
    mut radii_opt: Option<Vec<f32>>,
    mut valley_opt: Option<Vec<f32>>,
    mut parent_contacts_opt: Option<Vec<f32>>,
    mut indices: Vec<u32>,
    curve: &Curve,
    along_max: f32,
    mat: &MaterialParams,
    growth: Option<&telperion_core::mesh::GrowthMetadata>,
) -> OwnedWoodBuffers {
    let raw_v = positions.len() / 3;
    // Populate dual-chart parent collar contacts for all welded runs (branches & primary roots)
    // before converting coords from radians to [0, 1) turns, independent of macro-relief eligibility.
    let mut dummy_contacts;
    let contacts_vec: &mut Vec<f32> = match parent_contacts_opt.as_mut() {
        Some(c) => c,
        None => {
            dummy_contacts = Vec::with_capacity(raw_v * 4);
            for v in 0..raw_v {
                if let Some((p_chart, p_share)) = curve.eval_parent_contact(
                    run_ids[v] as usize,
                    f64::from(coords[v * 2]),
                    f64::from(coords[v * 2 + 1]),
                ) {
                    dummy_contacts
                        .extend_from_slice(&[p_chart[0], p_chart[1], p_chart[2], p_share]);
                } else {
                    dummy_contacts.extend_from_slice(&[0.0; 4]);
                }
            }
            &mut dummy_contacts
        }
    };
    let inv_tau = 1.0 / std::f32::consts::TAU;
    for uv in coords.chunks_exact_mut(2) {
        uv[1] = (uv[1] * inv_tau).rem_euclid(1.0);
    }
    // Keep effective buttressed radii & root-valley concavity aligned across seam duplication.
    let mut dummy_radii;
    let mut dummy_valley;
    let (radii_vec, valley_vec): (&mut Vec<f32>, &mut Vec<f32>) =
        match (radii_opt.as_mut(), valley_opt.as_mut()) {
            (Some(r), Some(v)) => (r, v),
            _ => {
                dummy_radii = Vec::with_capacity(raw_v);
                dummy_valley = Vec::with_capacity(raw_v);
                for v in 0..raw_v {
                    let along = coords[v * 2] as f64;
                    let core_r = crate::mesh::sample_curve_radius(curve, run_ids[v], along);
                    let pos = telperion_core::math::Vec3::new(
                        f64::from(positions[v * 3]),
                        f64::from(positions[v * 3 + 1]),
                        f64::from(positions[v * 3 + 2]),
                    );
                    let nrm = telperion_core::math::Vec3::new(
                        f64::from(normals[v * 3]),
                        f64::from(normals[v * 3 + 1]),
                        f64::from(normals[v * 3 + 2]),
                    );
                    let (r_eff, vc) =
                        curve.eval_buttress_metrics(run_ids[v] as usize, pos, nrm, core_r);
                    dummy_radii.push(r_eff as f32);
                    dummy_valley.push(vc);
                }
                (&mut dummy_radii, &mut dummy_valley)
            }
        };
    split_wood_uv_seam(
        &mut positions,
        &mut normals,
        &mut coords,
        &mut run_ids,
        &mut limb_ids,
        &mut sky_visibility,
        radii_vec,
        valley_vec,
        contacts_vec,
        &mut indices,
    );
    let vcount = positions.len() / 3;
    let tangents = compute_tangents(&positions, &normals, &coords, &indices);

    let bark_rgb = [
        mat.bark_red as f32,
        mat.bark_green as f32,
        mat.bark_blue as f32,
    ];
    let mature_rgb = [
        mat.mature_red as f32,
        mat.mature_green as f32,
        mat.mature_blue as f32,
    ];
    let shoot_rgb = [
        mat.shoot_red as f32,
        mat.shoot_green as f32,
        mat.shoot_blue as f32,
    ];
    let mut bark_maturation = Vec::with_capacity(vcount);
    let mut colors = Vec::with_capacity(vcount * 4);
    for v in 0..vcount {
        let along = coords[v * 2];
        let frac = (along / along_max).clamp(0.0, 1.0);
        let maturation = (1.0 - frac).powf(0.75);
        bark_maturation.push(maturation);
        let radius = f64::from(radii_vec[v]);
        let height = f64::from(positions[v * 3 + 1]).max(0.0);
        let mature_weight = bark_age_at(mat, radius, height) as f32;
        let shoot_weight = if mat.shoot_radius > 0.0 {
            (1.0 - smoothstep_f64(mat.shoot_radius, (2.0 * mat.shoot_radius).max(1e-6), radius))
                as f32
        } else {
            0.0
        };
        let mut rgb = [0.0f32; 3];
        for c in 0..3 {
            let aged = bark_rgb[c] * (1.0 - mature_weight) + mature_rgb[c] * mature_weight;
            rgb[c] = aged * (1.0 - shoot_weight) + shoot_rgb[c] * shoot_weight;
        }
        let tint = 0.90 + 0.10 * (1.0 - maturation);
        // Pack continuous root-buttress valley concavity [0, 1] into VertexColor.a for UE5
        // velvet moss & damp humus weathering (maturation is carried in UV1.x).
        colors.extend_from_slice(&[rgb[0] * tint, rgb[1] * tint, rgb[2] * tint, valley_vec[v]]);
    }
    // Resolve after UV seam splits and relief remeshing, while each final
    // vertex still has its botanical run and axial coordinate.
    let collapse_deltas = growth.map_or_else(Vec::new, |g| {
        positions
            .as_chunks::<3>()
            .0
            .iter()
            .enumerate()
            .map(|(v, &pos)| g.collapse_delta(run_ids[v], coords[v * 2], pos))
            .collect()
    });
    OwnedWoodBuffers {
        collapse_deltas,
        positions,
        normals,
        tangents,
        uvs: coords,
        colors,
        limb_ids,
        bark_maturation,
        radii: std::mem::take(radii_vec),
        sky_visibility,
        parent_contacts: std::mem::take(contacts_vec),
        indices,
    }
}

/// Builds an adaptive rest-pose LOD0 wood mesh with baked macro bark silhouette relief
/// strictly on thick furrowed lower trunks (`y < 6 m`, `r > 0.10 m`) and thick primary
/// surface roots (`r > 0.10 m`). Returns `None` for smooth bark, young stems, or thin wood.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_lod0_relief_wood(
    curve: &Curve,
    flat: &FlatWood,
    coarse_run_ids: &[u32],
    coarse_limb_ids: &[u32],
    coarse_sky: &[f32],
    limb_of: &impl Fn(u32) -> u32,
    mat: &MaterialParams,
    bark_bake_inputs: &BarkBakeInputs,
    along_max: f32,
    growth: Option<&telperion_core::mesh::GrowthMetadata>,
) -> Option<OwnedWoodBuffers> {
    let ridge_m = mat.ridge_scale as f32;
    let papery = effective_papery(mat);
    let papery_gate = 1.0 - smoothstep_f32(0.08, 0.35, papery);
    if ridge_m <= 0.004 || papery_gate <= 0.0 {
        return None;
    }

    let mut qualifying = vec![false; curve.runs.len()];
    let mut any_qualifying = false;
    for (idx, run) in curve.runs.iter().enumerate() {
        if (run.trunk || curve.is_primary_root(run))
            && run.section.is_none()
            && run.largest_radius > RELIEF_MIN_RADIUS_M
            && run.count >= 2
        {
            let first = run.first as usize;
            let end = first + run.count as usize;
            let has_local_furrow = curve.points[first..end].iter().any(|p| {
                let z_w = relief_zone_weight(run.trunk, p.radius, p.centre.y);
                z_w > 1e-4
                    && effective_furrow_at(mat, p.radius, p.centre.y.max(0.0)) * papery_gate > 0.14
            });
            if has_local_furrow {
                qualifying[idx] = true;
                any_qualifying = true;
            }
        }
    }
    if !any_qualifying {
        return None;
    }

    let baked = bake_bark_maps(bark_bake_inputs, RELIEF_BAKE_EDGE, false);
    let height_atlas = baked.mip_a(0)?;
    let ridge_flow_base = smoothstep_f32(0.012, 0.032, ridge_m) * papery_gate;

    // 1. Copy all non-qualifying runs (branches, twigs, secondary/thin roots) compacted from `flat`.
    let raw_vcount = flat.positions.len() / 3;
    let mut remap = vec![u32::MAX; raw_vcount];
    let mut positions = Vec::with_capacity(flat.positions.len() + 60_000);
    let mut normals = Vec::with_capacity(flat.normals.len() + 60_000);
    let mut coords = Vec::with_capacity(flat.coords.len() + 40_000);
    let mut run_ids = Vec::with_capacity(raw_vcount + 20_000);
    let mut limb_ids = Vec::with_capacity(raw_vcount + 20_000);
    let mut sky_vis = Vec::with_capacity(raw_vcount + 20_000);
    let mut radii = Vec::with_capacity(raw_vcount + 20_000);
    let mut valleys = Vec::with_capacity(raw_vcount + 20_000);
    let mut parent_contacts = Vec::with_capacity((raw_vcount + 20_000) * 4);
    let mut indices = Vec::with_capacity(flat.indices.len() + 120_000);

    for tri in flat.indices.chunks_exact(3) {
        let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if i0 >= raw_vcount || i1 >= raw_vcount || i2 >= raw_vcount {
            continue;
        }
        let r0 = coarse_run_ids[i0] as usize;
        if r0 < qualifying.len() && qualifying[r0] {
            continue;
        }
        for &old in &[i0, i1, i2] {
            let mapped = if remap[old] != u32::MAX {
                remap[old]
            } else {
                let dst = (positions.len() / 3) as u32;
                remap[old] = dst;
                positions.extend_from_slice(&flat.positions[old * 3..old * 3 + 3]);
                normals.extend_from_slice(&flat.normals[old * 3..old * 3 + 3]);
                coords.extend_from_slice(&flat.coords[old * 2..old * 2 + 2]);
                let rid = coarse_run_ids[old];
                run_ids.push(rid);
                limb_ids.push(coarse_limb_ids[old]);
                sky_vis.push(coarse_sky[old]);
                radii.push(crate::mesh::sample_curve_radius(
                    curve,
                    rid,
                    f64::from(flat.coords[old * 2]),
                ) as f32);
                valleys.push(0.0);
                if let Some((p_chart, p_share)) = curve.eval_parent_contact(
                    rid as usize,
                    f64::from(flat.coords[old * 2]),
                    f64::from(flat.coords[old * 2 + 1]),
                ) {
                    parent_contacts
                        .extend_from_slice(&[p_chart[0], p_chart[1], p_chart[2], p_share]);
                } else {
                    parent_contacts.extend_from_slice(&[0.0; 4]);
                }
                dst
            };
            indices.push(mapped);
        }
    }

    // 2. Sweep each qualifying trunk/primary-root run with adaptive LOD0 density and bake
    //    rest-pose macro ridge relief + exact area-weighted geometric normals.
    for (run_idx, run) in curve.runs.iter().enumerate() {
        if !qualifying[run_idx] {
            continue;
        }
        let lid = limb_of(run_idx as u32);
        let first = run.first as usize;
        let count = run.count as usize;
        let run_v_start = positions.len() / 3;
        let run_i_start = indices.len();

        let local_furrow_gate = |r: f64, y: f64| -> f64 {
            let f = f64::from(effective_furrow_at(mat, r, y.max(0.0)) * papery_gate);
            smoothstep_f64(0.14, 0.24, f)
        };
        let mut ring_pts: Vec<(CurvePoint, f64, u32)> = Vec::new();
        for k in 0..(count - 1) {
            let ga = first + k;
            let gb = first + k + 1;
            let a = &curve.points[ga];
            let b = &curve.points[gb];
            let sa = curve.run_slope_at(ga, run.first, run.count);
            let sb = curve.run_slope_at(gb, run.first, run.count);
            let span = a.centre.distance(b.centre);
            let seg_fg = local_furrow_gate(a.radius, a.centre.y)
                .max(local_furrow_gate(b.radius, b.centre.y));
            let w_seg = relief_zone_weight(
                run.trunk,
                a.radius.max(b.radius),
                a.centre.y.min(b.centre.y),
            ) * seg_fg;
            let pieces = if w_seg > 1e-4 {
                let step = 0.28 + (RELIEF_AXIAL_STEP_M - 0.28) * w_seg;
                ((span / step).ceil() as usize).clamp(1, 64)
            } else {
                ((span / 0.45).ceil() as usize).clamp(1, 8)
            };
            for j in 0..pieces {
                let t = j as f64 / pieces as f64;
                let pt = Curve::hermite_point(a, b, t);
                let sl = sa + (sb - sa) * t;
                let fg = local_furrow_gate(pt.radius, pt.centre.y);
                let sides = ring_sides_for(run.trunk, pt.radius, pt.centre.y, fg);
                ring_pts.push((pt, sl, sides));
            }
        }
        let glast = first + count - 1;
        let last_pt = curve.points[glast];
        let last_sl = curve.run_slope_at(glast, run.first, run.count);
        let last_fg = local_furrow_gate(last_pt.radius, last_pt.centre.y);
        let last_sides = ring_sides_for(run.trunk, last_pt.radius, last_pt.centre.y, last_fg);
        ring_pts.push((last_pt, last_sl, last_sides));

        let sample_disp = |along: f32, coord_angle: f32, r_eff: f32, y_m: f64| -> f32 {
            if r_eff <= ridge_m.max(0.025) {
                return 0.0;
            }
            let furrow = effective_furrow_at(mat, f64::from(r_eff), y_m.max(0.0)) * papery_gate;
            if furrow <= 0.14 {
                return 0.0;
            }
            let circle = [coord_angle.cos(), coord_angle.sin()];
            let flow = bark_relief_cpu(r_eff, ridge_m) * ridge_flow_base;
            let uv = bark_coords_collar_cpu(circle, along, r_eff, ridge_m, flow);
            let blend = bark_blend_cpu(circle);
            let h = sample_bark_height_bilinear(height_atlas, RELIEF_BAKE_EDGE, uv, blend);
            bark_displacement_offset_cpu(h, r_eff, ridge_m, furrow, 0.5)
        };

        let mut disp_weights: Vec<f32> = Vec::new();
        let mut prev_start = 0u32;
        let mut prev_sides = 0u32;
        let mut first_start = 0u32;
        let mut first_sides = 0u32;
        for (ri, (pt, sl, sides)) in ring_pts.iter().enumerate() {
            let sides = *sides;
            let ring_start = (positions.len() / 3) as u32;
            if ri == 0 {
                first_start = ring_start;
                first_sides = sides;
            }
            let fg = local_furrow_gate(pt.radius, pt.centre.y);
            let z_w = relief_zone_weight(run.trunk, pt.radius, pt.centre.y) * fg;
            let sky_f = pt.sky_visibility.clamp(0.0, 1.0);
            for k in 0..sides {
                let angle = std::f64::consts::TAU * f64::from(k) / f64::from(sides);
                let (mut pos, base_nrm, chart, valley, parent_contact) =
                    curve.eval_relief_vertex(run_idx, pt, angle, *sl, z_w);
                let r_eff = chart[2] as f32;
                let along = chart[0] as f32;
                let coord_angle = chart[1] as f32;
                let mut d_weight = 0.0f32;
                if z_w > 1e-4 {
                    let mut disp = sample_disp(along, coord_angle, r_eff, pos.y);
                    if let Some((p_chart, p_share)) = parent_contact {
                        let p_disp = sample_disp(p_chart[0], p_chart[1], p_chart[2], pos.y);
                        disp = disp * (1.0 - p_share) + p_disp * p_share;
                    }
                    disp *= z_w as f32;
                    if disp.abs() > 1e-6 {
                        let orig_y = pos.y;
                        pos.x += base_nrm.x * f64::from(disp);
                        pos.y += base_nrm.y * f64::from(disp);
                        pos.z += base_nrm.z * f64::from(disp);
                        if orig_y >= 0.0 && pos.y < 0.0 && !run.root {
                            pos.y = 0.0;
                        }
                        d_weight = z_w as f32;
                    }
                }
                positions.extend_from_slice(&[pos.x as f32, pos.y as f32, pos.z as f32]);
                normals.extend_from_slice(&[
                    base_nrm.x as f32,
                    base_nrm.y as f32,
                    base_nrm.z as f32,
                ]);
                coords.extend_from_slice(&[along, coord_angle]);
                run_ids.push(run_idx as u32);
                limb_ids.push(lid);
                sky_vis.push(sky_f);
                radii.push(r_eff);
                valleys.push(valley);
                if let Some((p_chart, p_share)) = parent_contact {
                    parent_contacts
                        .extend_from_slice(&[p_chart[0], p_chart[1], p_chart[2], p_share]);
                } else {
                    parent_contacts.extend_from_slice(&[0.0; 4]);
                }
                disp_weights.push(d_weight);
            }
            if ri > 0 {
                zipper_rings(&mut indices, prev_start, prev_sides, ring_start, sides);
            }
            prev_start = ring_start;
            prev_sides = sides;
        }
        let body_i_end = indices.len();

        // Recompute area-weighted geometric normals over the displaced tube surface
        // (before caps and before UV seam splitting, so angle=0/TAU is seamlessly welded).
        let run_v_count = (positions.len() / 3) - run_v_start;
        let mut accum = vec![0.0f64; run_v_count * 3];
        for tri in indices[run_i_start..body_i_end].chunks_exact(3) {
            let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let p0 = [
                f64::from(positions[i0 * 3]),
                f64::from(positions[i0 * 3 + 1]),
                f64::from(positions[i0 * 3 + 2]),
            ];
            let p1 = [
                f64::from(positions[i1 * 3]),
                f64::from(positions[i1 * 3 + 1]),
                f64::from(positions[i1 * 3 + 2]),
            ];
            let p2 = [
                f64::from(positions[i2 * 3]),
                f64::from(positions[i2 * 3 + 1]),
                f64::from(positions[i2 * 3 + 2]),
            ];
            let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
            let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
            let nx = e1[1] * e2[2] - e1[2] * e2[1];
            let ny = e1[2] * e2[0] - e1[0] * e2[2];
            let nz = e1[0] * e2[1] - e1[1] * e2[0];
            for idx in [i0, i1, i2] {
                let loc = (idx - run_v_start) * 3;
                accum[loc] += nx;
                accum[loc + 1] += ny;
                accum[loc + 2] += nz;
            }
        }
        for lv in 0..run_v_count {
            let w = disp_weights[lv];
            if w <= 1e-4 {
                continue;
            }
            let ax = accum[lv * 3];
            let ay = accum[lv * 3 + 1];
            let az = accum[lv * 3 + 2];
            let len = (ax * ax + ay * ay + az * az).sqrt();
            if len > 1e-12 {
                let gx = (ax / len) as f32;
                let gy = (ay / len) as f32;
                let gz = (az / len) as f32;
                let gv = (run_v_start + lv) * 3;
                let bx = normals[gv];
                let by = normals[gv + 1];
                let bz = normals[gv + 2];
                let mx = bx + (gx - bx) * w;
                let my = by + (gy - by) * w;
                let mz = bz + (gz - bz) * w;
                let mlen = (mx * mx + my * my + mz * mz).sqrt();
                if mlen > 1e-6 {
                    normals[gv] = mx / mlen;
                    normals[gv + 1] = my / mlen;
                    normals[gv + 2] = mz / mlen;
                }
            }
        }

        // Start & end caps matching `tessellate.rs::cap`.
        let push_cap = |pt: &CurvePoint,
                        ring_start: u32,
                        sides: u32,
                        away: f64,
                        positions: &mut Vec<f32>,
                        normals: &mut Vec<f32>,
                        coords: &mut Vec<f32>,
                        run_ids: &mut Vec<u32>,
                        limb_ids: &mut Vec<u32>,
                        sky_vis: &mut Vec<f32>,
                        radii: &mut Vec<f32>,
                        valleys: &mut Vec<f32>,
                        parent_contacts: &mut Vec<f32>,
                        indices: &mut Vec<u32>| {
            let centre_idx = (positions.len() / 3) as u32;
            let tg = Curve::tangent_of(pt) * away;
            positions.extend_from_slice(&[
                pt.centre.x as f32,
                pt.centre.y as f32,
                pt.centre.z as f32,
            ]);
            normals.extend_from_slice(&[tg.x as f32, tg.y as f32, tg.z as f32]);
            coords.extend_from_slice(&[pt.along as f32, 0.0]);
            run_ids.push(run_idx as u32);
            limb_ids.push(lid);
            sky_vis.push(pt.sky_visibility.clamp(0.0, 1.0));
            radii.push(pt.radius as f32);
            valleys.push(0.0);
            parent_contacts.extend_from_slice(&[0.0; 4]);
            for k in 0..sides {
                indices.extend_from_slice(&[
                    centre_idx,
                    ring_start + k,
                    ring_start + (k + 1) % sides,
                ]);
            }
        };
        if let Some((pt0, _, _)) = ring_pts.first() {
            push_cap(
                pt0,
                first_start,
                first_sides,
                -1.0,
                &mut positions,
                &mut normals,
                &mut coords,
                &mut run_ids,
                &mut limb_ids,
                &mut sky_vis,
                &mut radii,
                &mut valleys,
                &mut parent_contacts,
                &mut indices,
            );
        }
        if let Some((ptn, _, _)) = ring_pts.last() {
            push_cap(
                ptn,
                prev_start,
                prev_sides,
                1.0,
                &mut positions,
                &mut normals,
                &mut coords,
                &mut run_ids,
                &mut limb_ids,
                &mut sky_vis,
                &mut radii,
                &mut valleys,
                &mut parent_contacts,
                &mut indices,
            );
        }
    }

    Some(finalize_wood_buffers(
        positions,
        normals,
        coords,
        run_ids,
        limb_ids,
        sky_vis,
        Some(radii),
        Some(valleys),
        Some(parent_contacts),
        indices,
        curve,
        along_max,
        mat,
        growth,
    ))
}
