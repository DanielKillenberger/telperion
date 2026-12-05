//! Optical-area-conserving carried cauline spray packer (`fn-384`).
//! Allocates foliage instances strictly within `MAX_INSTANCES`, conserves modeled
//! optical leaf area, biases placement along realized meso-twig spans, and orients
//! sprays toward light and bough planarity. Zero species branches.

use super::rng::V3;
#[cfg(feature = "geometry")]
use super::rng::{add, any_perp, cross, key_mix, scale, unit_f64, unit_or};
#[cfg(feature = "geometry")]
use super::spray::element_optical_area;
use super::traits::Traits;
#[cfg(feature = "geometry")]
use crate::math::{Transcendental, Vec3};
#[cfg(feature = "geometry")]
use crate::pipeline::foliage::{Element, Instances, Reference};
#[cfg(feature = "geometry")]
use crate::{Error, Result};

pub const MAX_INSTANCES: usize = 32_000;
const TAG_LEAF: u64 = 0x4C45_4146;

#[derive(Debug, Clone, PartialEq)]
pub struct CarriedSpan {
    pub a: V3,
    pub b: V3,
    pub dir: V3,
    pub radius: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CarriedBearer {
    pub seg_key: u64,
    pub node_idx: usize,
    pub pa: f64,
    pub eff_leaf: f64,
    pub sd: V3,
    pub spans: Vec<CarriedSpan>,
}

/// Carried cauline crown prepared by Stage 2 for Stage 4 optical foliage packing.
#[derive(Debug, Clone, PartialEq)]
pub struct CarriedCrown {
    pub traits: Traits,
    pub bearers: Vec<CarriedBearer>,
    pub total_leaf: f64,
    pub scale: f64,
}

#[cfg(feature = "geometry")]
#[inline]
fn to_yup(p: V3) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

/// Deterministically distribute `budget` foliage instances across active bearers.
#[cfg(feature = "geometry")]
fn allocate_counts(bearers: &[CarriedBearer], total_leaf: f64, budget: usize) -> (Vec<usize>, Vec<f64>) {
    let n = bearers.len();
    let mut counts = vec![0usize; n];
    let mut eff: Vec<f64> = bearers.iter().map(|b| b.eff_leaf).collect();
    if n == 0 || total_leaf <= 0.0 {
        return (counts, eff);
    }
    if n > budget {
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| eff[b].total_cmp(&eff[a]).then_with(|| a.cmp(&b)));
        for &idx in &order[..budget] {
            counts[idx] = 1;
        }
        let kept_leaf: f64 = order[..budget].iter().map(|&idx| eff[idx]).sum();
        let scale_f = if kept_leaf > 0.0 {
            total_leaf / kept_leaf
        } else {
            1.0
        };
        for &idx in &order[..budget] {
            eff[idx] *= scale_f;
        }
        return (counts, eff);
    }

    let rem_budget = budget - n;
    let mut assigned = 0usize;
    let mut fracs: Vec<(f64, usize)> = Vec::with_capacity(n);
    for idx in 0..n {
        let extra = (eff[idx] / total_leaf) * (rem_budget as f64);
        let fl = extra.floor() as usize;
        counts[idx] = 1 + fl;
        assigned += fl;
        fracs.push((extra - (fl as f64), idx));
    }
    let leftover = rem_budget.saturating_sub(assigned);
    if leftover > 0 {
        fracs.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        for &(_, idx) in fracs.iter().take(leftover) {
            counts[idx] += 1;
        }
    }
    (counts, eff)
}

/// Pack all carried cauline sprays into `Instances` quantized over `reference`.
#[cfg(feature = "geometry")]
pub fn place_carried_sprays(
    crown: &CarriedCrown,
    element: &Element,
    reference: Reference,
    max_instances: usize,
) -> Result<Instances> {
    if crown.bearers.is_empty() || crown.total_leaf <= 0.0 {
        return Ok(Instances::new(reference));
    }
    let elem_area = element_optical_area(element);
    let area_scale = crown.scale * crown.scale;
    let total_leaf = crown.total_leaf * area_scale;
    let budget = ((total_leaf / elem_area).round() as usize).clamp(1, MAX_INSTANCES);
    if budget > max_instances {
        return Err(Error::ResourceLimit("foliage instance budget"));
    }
    let (counts, eff_raw) = allocate_counts(&crown.bearers, crown.total_leaf, budget);
    let _ = total_leaf;
    let traits = &crown.traits;
    let light_bias = (0.35 + 0.55 * traits.twig_light_seek).clamp(0.0, 0.95);

    let total_inst: usize = counts.iter().sum();
    let mut instances = Instances::new(reference);
    instances.leaves.reserve(total_inst);
    let mut jitters: Vec<f64> = Vec::with_capacity(64);

    for (bi, b) in crown.bearers.iter().enumerate() {
        let n_inst = counts[bi];
        if n_inst == 0 || b.spans.is_empty() {
            continue;
        }
        jitters.clear();
        let mut sum_j2 = 0.0_f64;
        for slot in 0..n_inst {
            let k = key_mix(b.seg_key, TAG_LEAF, slot as u64, 0);
            let j = 0.85 + 0.30 * unit_f64(key_mix(k, 10, 11, 12));
            sum_j2 += j * j;
            jitters.push(j);
        }
        let eff_leaf = eff_raw[bi] * area_scale;
        let raw_sc = (eff_leaf / (elem_area * sum_j2.max(1e-9)))
            .sqrt()
            .clamp(0.25, 32.0);
        // Keep cylindrical conifer needles close to real botanical life-size
        // (~1.0-1.25x * crown.scale) instead of blowing 18 mm needles up into
        // 50 mm flat blades when a conifer hits the instance budget.
        let round = if element.section_roundness < 0.0 {
            0.0
        } else if element.section_roundness > 1.0 {
            1.0
        } else {
            element.section_roundness
        };
        let sc_unit = if crown.scale > 1e-6 { crown.scale } else { 1.0 };
        let rel_sc = raw_sc / sc_unit;
        // Keep cylindrical conifer needles strictly inside real botanical length
        // (OSU-SPRUCE 12-25 mm: ~1.0-1.15x * crown.scale, never 2.7x giant blades).
        let needle_sc = sc_unit
            * if rel_sc > 1.0 {
                1.0 + 0.10 * (rel_sc - 1.0).sqrt()
            } else {
                rel_sc
            };
        let base_sc = raw_sc * (1.0 - round) + needle_sc * round;
        let n_sp = b.spans.len();
        // On cylindrical-needle shoots, tile consecutive non-overlapping shootlets
        // end-to-end along every woody twig span (~1 per 0.12 m of twig wood).
        let use_inst = if round > 0.5 {
            let mut span_slots = 0usize;
            for sp in &b.spans {
                let dxs = sp.b[0] - sp.a[0];
                let dys = sp.b[1] - sp.a[1];
                let dzs = sp.b[2] - sp.a[2];
                let sl = (dxs * dxs + dys * dys + dzs * dzs).sqrt();
                let step = 0.12 * base_sc;
                let k_sp = if step > 1e-4 {
                    (sl / step).ceil() as usize
                } else {
                    1
                };
                span_slots += if k_sp < 1 { 1 } else { k_sp };
            }
            if n_inst > span_slots {
                span_slots
            } else {
                n_inst
            }
        } else {
            n_inst
        };
        let p_eff = traits
            .planarity_at(b.pa)
            .max(traits.twig_plagiotropy)
            .clamp(0.0, 1.0);

        for (slot, &j) in jitters.iter().take(use_inst).enumerate() {
            let k = key_mix(b.seg_key, TAG_LEAF, slot as u64, 0);
            let sp_idx = if use_inst < n_sp {
                ((slot * n_sp + n_sp / 2) / use_inst) % n_sp
            } else {
                slot % n_sp
            };
            let sp = &b.spans[sp_idx];
            let u_f = unit_f64(k);
            let f_broad = 0.12 + 0.88 * (1.0 - (1.0 - u_f).powf_fixed(1.15));
            // Cylindrical needle shootlets sit strictly inside and stratified along
            // the woody twig span so shootlets tile end-to-end without stacking or
            // jutting past the twig tip into empty air.
            let dx_s = sp.b[0] - sp.a[0];
            let dy_s = sp.b[1] - sp.a[1];
            let dz_s = sp.b[2] - sp.a[2];
            let span_len = (dx_s * dx_s + dy_s * dy_s + dz_s * dz_s).sqrt();
            let shoot_phys = 0.125 * base_sc * j;
            let avail = if span_len > shoot_phys {
                1.0 - shoot_phys / span_len
            } else {
                0.0
            };
            let n_sub = if use_inst >= n_sp {
                (use_inst - 1 - sp_idx) / n_sp + 1
            } else {
                1
            };
            let sub_idx = if use_inst >= n_sp { slot / n_sp } else { 0 };
            let strat = ((sub_idx as f64) + 0.25 + 0.50 * u_f) / (n_sub as f64);
            let f_needle = avail * strat;
            let f = f_broad * (1.0 - round) + f_needle * round;
            let p_seg = [
                sp.a[0] + f * (sp.b[0] - sp.a[0]),
                sp.a[1] + f * (sp.b[1] - sp.a[1]),
                sp.a[2] + f * (sp.b[2] - sp.a[2]),
            ];
            let d_tw = sp.dir;
            let flank = unit_or(cross([0.0, 0.0, 1.0], d_tw), unit_or(any_perp(d_tw), b.sd));
            let up_perp = unit_or(cross(d_tw, flank), [0.0, 0.0, 1.0]);
            let side_sgn = if (slot & 1) == 0 { 1.0 } else { -1.0 };

            let raw_phi = unit_f64(key_mix(k, 1, 2, 3)) * std::f64::consts::TAU;
            let upper_phi = (unit_f64(key_mix(k, 1, 2, 3)) - 0.5) * std::f64::consts::PI;
            let phi_use = raw_phi * (1.0 - light_bias) + upper_phi * light_bias;
            let rad_v = unit_or(
                add(scale(flank, phi_use.sin_fixed()), scale(up_perp, phi_use.cos_fixed())),
                up_perp,
            );

            let planar_splay = 0.28 + 0.34 * unit_f64(key_mix(k, 4, 5, 6));
            let dir_planar = unit_or(
                add(
                    add(scale(d_tw, 0.82), scale(flank, side_sgn * planar_splay)),
                    scale([0.0, 0.0, 1.0], 0.14 * traits.twig_light_seek),
                ),
                d_tw,
            );
            let dir_spiral = unit_or(
                add(
                    add(scale(d_tw, 0.45), scale(rad_v, 0.72)),
                    scale([0.0, 0.0, 1.0], 0.32 * traits.twig_light_seek),
                ),
                rad_v,
            );
            let dir_broad = unit_or(
                add(scale(dir_spiral, 1.0 - p_eff), scale(dir_planar, p_eff)),
                d_tw,
            );
            // Needle shootlets stay locked dead-center on the real woody twig axis
            // (zero angular offset) so every needle peg touches the twig bark from
            // base to tip instead of peeling sideways into mid-air.
            let dir = unit_or(
                add(scale(dir_broad, 1.0 - round), scale(d_tw, round)),
                d_tw,
            );
            let seat = unit_or(add(scale(rad_v, 1.0 - p_eff), scale(up_perp, p_eff)), up_perp);
            let p_raw = to_yup(add(p_seg, scale(seat, sp.radius * (1.0 - round))));
            let p = p_raw * crown.scale;
            let sc = (base_sc * j) as f32;

            let y_ax = to_yup(dir);
            let x_ref = unit_or(cross(dir, [0.0, 0.0, 1.0]), flank);
            let x_ax = to_yup(x_ref);
            let z_ax = Vec3::new(
                x_ax.y * y_ax.z - x_ax.z * y_ax.y,
                x_ax.z * y_ax.x - x_ax.x * y_ax.z,
                x_ax.x * y_ax.y - x_ax.y * y_ax.x,
            );
            let m = [
                x_ax.x as f32 * sc, x_ax.y as f32 * sc, x_ax.z as f32 * sc, 0.0,
                y_ax.x as f32 * sc, y_ax.y as f32 * sc, y_ax.z as f32 * sc, 0.0,
                z_ax.x as f32 * sc, z_ax.y as f32 * sc, z_ax.z as f32 * sc, 0.0,
                p.x as f32, p.y as f32, p.z as f32, 1.0,
            ];
            instances.push(&m);
        }
    }

    Ok(instances)
}
