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
use crate::math::Vec3;
#[cfg(feature = "geometry")]
use crate::pipeline::foliage::{Element, Instances, Reference};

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

/// Deterministically distribute `<= MAX_INSTANCES` foliage instances across active bearers.
#[cfg(feature = "geometry")]
fn allocate_counts(bearers: &[CarriedBearer], total_leaf: f64, elem_area: f64) -> (Vec<usize>, Vec<f64>) {
    let n = bearers.len();
    let mut counts = vec![0usize; n];
    let mut eff: Vec<f64> = bearers.iter().map(|b| b.eff_leaf).collect();
    if n == 0 || total_leaf <= 0.0 {
        return (counts, eff);
    }
    let budget = ((total_leaf / elem_area).round() as usize).clamp(1, MAX_INSTANCES);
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

/// Pack all carried cauline sprays into `Instances` quantized over their tight `Reference` box.
#[cfg(feature = "geometry")]
pub fn place_carried_sprays(
    crown: &CarriedCrown,
    element: &Element,
    tree_min: Vec3,
    tree_max: Vec3,
) -> Instances {
    if crown.bearers.is_empty() || crown.total_leaf <= 0.0 {
        return Instances::new(Reference::spanning(tree_min, tree_max));
    }
    let elem_area = element_optical_area(element);
    let area_scale = crown.scale * crown.scale;
    let total_leaf = crown.total_leaf * area_scale;
    let (counts, eff_raw) = allocate_counts(&crown.bearers, crown.total_leaf, elem_area / area_scale);
    let _ = total_leaf;
    let traits = &crown.traits;
    let light_bias = (0.35 + 0.55 * traits.twig_light_seek).clamp(0.0, 0.95);

    let total_inst: usize = counts.iter().sum();
    let mut transforms: Vec<[f32; 16]> = Vec::with_capacity(total_inst);
    let mut l_min = tree_min;
    let mut l_max = tree_max;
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
        let base_sc = (eff_leaf / (elem_area * sum_j2.max(1e-9)))
            .sqrt()
            .clamp(0.25, 32.0);
        let n_sp = b.spans.len();
        let p_eff = traits
            .planarity_at(b.pa)
            .max(traits.twig_plagiotropy)
            .clamp(0.0, 1.0);

        for (slot, &j) in jitters.iter().enumerate() {
            let k = key_mix(b.seg_key, TAG_LEAF, slot as u64, 0);
            let sp = &b.spans[slot % n_sp];
            let u_f = unit_f64(k);
            let f = 0.12 + 0.88 * (1.0 - (1.0 - u_f).powf(1.15));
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
                add(scale(flank, phi_use.sin()), scale(up_perp, phi_use.cos())),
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
            let dir = unit_or(
                add(scale(dir_spiral, 1.0 - p_eff), scale(dir_planar, p_eff)),
                d_tw,
            );
            let seat = unit_or(add(scale(rad_v, 1.0 - p_eff), scale(up_perp, p_eff)), up_perp);
            let p_raw = to_yup(add(p_seg, scale(seat, sp.radius)));
            let p = p_raw * crown.scale;
            let sc = (base_sc * j) as f32;
            let pad = 0.16 * f64::from(sc).max(1.0);
            l_min = Vec3::new(l_min.x.min(p.x - pad), l_min.y.min(p.y - pad), l_min.z.min(p.z - pad));
            l_max = Vec3::new(l_max.x.max(p.x + pad), l_max.y.max(p.y + pad), l_max.z.max(p.z + pad));

            let y_ax = to_yup(dir);
            let x_ref = unit_or(cross(dir, [0.0, 0.0, 1.0]), flank);
            let x_ax = to_yup(x_ref);
            let z_ax = Vec3::new(
                x_ax.y * y_ax.z - x_ax.z * y_ax.y,
                x_ax.z * y_ax.x - x_ax.x * y_ax.z,
                x_ax.x * y_ax.y - x_ax.y * y_ax.x,
            );
            transforms.push([
                x_ax.x as f32 * sc, x_ax.y as f32 * sc, x_ax.z as f32 * sc, 0.0,
                y_ax.x as f32 * sc, y_ax.y as f32 * sc, y_ax.z as f32 * sc, 0.0,
                z_ax.x as f32 * sc, z_ax.y as f32 * sc, z_ax.z as f32 * sc, 0.0,
                p.x as f32, p.y as f32, p.z as f32, 1.0,
            ]);
        }
    }

    let reference = Reference::spanning(l_min, l_max);
    let mut instances = Instances::new(reference);
    for m in &transforms {
        instances.push(m);
    }
    instances
}
