//! Tree-wide budgeted optical-area foliage packer (`--features stills`, `fn-381`).
//! Allocates foliage instances strictly within `MAX_INSTANCES`, conserves 100% of modeled
//! optical leaf area, biases placement toward outer shoot tips, and orients sprays toward
//! light and the horizontal bough plane (weighted by `lateral_planarity` and `twig_plagiotropy`).

#[cfg(feature = "stills")]
pub mod pack {
    use telperion_core::math::Vec3;

    use crate::rng::{add, any_perp, cross, key_mix, scale, unit_f64, unit_or, V3};
    pub use crate::spray::builder::{build_composite_spray, element_optical_area};
    use crate::traits::Traits;

    pub const MAX_INSTANCES: usize = 32_000;
    const TAG_LEAF: u64 = 0x4C45_4146;

    pub struct ActiveBearer {
        pub seg_idx: usize,
        pub total_shoots: u32,
        pub eff_leaf: f64,
        pub l_seg: f64,
        pub r_par: f64,
        pub is_end: bool,
        pub n_inst: u32,
    }

    #[inline]
    fn to_yup(p: V3) -> Vec3 {
        Vec3::new(p[0], p[2], -p[1])
    }

    /// Deterministically distribute `<= MAX_INSTANCES` foliage instances across active bearers.
    pub fn allocate_tree_instances(bearers: &mut [ActiveBearer], total_leaf: f64, elem_area: f64) {
        if bearers.is_empty() || total_leaf <= 0.0 {
            return;
        }
        let budget = ((total_leaf / elem_area).round() as usize).clamp(1, MAX_INSTANCES);
        if bearers.len() > budget {
            let mut order: Vec<usize> = (0..bearers.len()).collect();
            order.sort_by(|&a, &b| {
                bearers[b]
                    .eff_leaf
                    .total_cmp(&bearers[a].eff_leaf)
                    .then_with(|| bearers[a].seg_idx.cmp(&bearers[b].seg_idx))
            });
            for &idx in &order[..budget] {
                bearers[idx].n_inst = 1;
            }
            let kept_leaf: f64 = order[..budget].iter().map(|&idx| bearers[idx].eff_leaf).sum();
            let scale_f = if kept_leaf > 0.0 { total_leaf / kept_leaf } else { 1.0 };
            for &idx in &order[..budget] {
                bearers[idx].eff_leaf *= scale_f;
            }
            return;
        }

        let rem_budget = budget - bearers.len();
        let mut assigned = 0usize;
        let mut fracs: Vec<(f64, usize)> = Vec::with_capacity(bearers.len());
        for (idx, b) in bearers.iter_mut().enumerate() {
            let extra = (b.eff_leaf / total_leaf) * (rem_budget as f64);
            let fl = extra.floor() as usize;
            b.n_inst = 1 + (fl as u32);
            assigned += fl;
            fracs.push((extra - (fl as f64), idx));
        }
        let leftover = rem_budget.saturating_sub(assigned);
        if leftover > 0 {
            fracs.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
            for &(_, idx) in fracs.iter().take(leftover) {
                bearers[idx].n_inst += 1;
            }
        }
    }

    /// Emit `n_inst` optically calibrated, tip-biased, light-facing foliage instances on twig surfaces.
    #[allow(clippy::too_many_arguments)]
    pub fn emit_bearer_leaves(
        seg_key: u64,
        pa: f64,
        eff_leaf: f64,
        n_inst: usize,
        elem_area: f64,
        sd: V3,
        traits: &Traits,
        leaf_segs: &[(V3, V3, V3, f64)],
        jitters: &mut Vec<f64>,
        leaf_transforms: &mut Vec<[f32; 16]>,
        l_min: &mut Vec3,
        l_max: &mut Vec3,
    ) {
        if n_inst == 0 || leaf_segs.is_empty() {
            return;
        }
        jitters.clear();
        let mut sum_j2 = 0.0_f64;
        for slot in 0..n_inst {
            let k = key_mix(seg_key, TAG_LEAF, slot as u64, 0);
            let j = 0.85 + 0.30 * unit_f64(key_mix(k, 10, 11, 12));
            sum_j2 += j * j;
            jitters.push(j);
        }
        let base_sc = (eff_leaf / (elem_area * sum_j2.max(1e-9)))
            .sqrt()
            .clamp(0.25, 32.0);
        let n_sp = leaf_segs.len();
        let p_eff = traits.planarity_at(pa).max(traits.twig_plagiotropy).clamp(0.0, 1.0);
        let light_bias = (0.35 + 0.55 * traits.twig_light_seek).clamp(0.0, 0.95);

        for (slot, &j) in jitters.iter().enumerate() {
            let k = key_mix(seg_key, TAG_LEAF, slot as u64, 0);
            // Bias slightly toward later (distal sub-shoot) segments for clumped outer lobes.
            let seg_u = unit_f64(key_mix(k, 13, 14, 15));
            let seg_idx = if slot < n_sp {
                slot
            } else {
                (((1.0 - (1.0 - seg_u) * (1.0 - seg_u)) * (n_sp as f64)) as usize).min(n_sp - 1)
            };
            let (a, q, d_tw, r_tw) = leaf_segs[seg_idx];
            // Tip-biased position along twig piece (`f = 1 - (1 - u)^1.6`).
            let u_f = unit_f64(k);
            let f = 0.20 + 0.80 * (1.0 - (1.0 - u_f).powf(1.6));
            let p_seg = [
                a[0] + f * (q[0] - a[0]),
                a[1] + f * (q[1] - a[1]),
                a[2] + f * (q[2] - a[2]),
            ];

            // Build horizontal flank and skyward upper frame around twig `d_tw`.
            let flank = unit_or(cross([0.0, 0.0, 1.0], d_tw), unit_or(any_perp(d_tw), sd));
            let up_perp = unit_or(cross(d_tw, flank), [0.0, 0.0, 1.0]);
            let side_sgn = if (slot & 1) == 0 { 1.0 } else { -1.0 };

            // Fold azimuth toward upper/flank hemisphere so lit top blades face skyward.
            let raw_phi = unit_f64(key_mix(k, 1, 2, 3)) * std::f64::consts::TAU;
            let upper_phi = (unit_f64(key_mix(k, 1, 2, 3)) - 0.5) * std::f64::consts::PI;
            let phi_use = raw_phi * (1.0 - light_bias) + upper_phi * light_bias;
            let rad_v = unit_or(
                add(scale(flank, phi_use.sin()), scale(up_perp, phi_use.cos())),
                up_perp,
            );

            // Blend shoot axis between planar herringbone fan (side_sgn * flank + forward) and spiral.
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
            // Seat leaf origin on the upper/flank realized twig surface.
            let seat = unit_or(add(scale(rad_v, 1.0 - p_eff), scale(up_perp, p_eff)), up_perp);
            let p = to_yup(add(p_seg, scale(seat, r_tw)));
            let sc = (base_sc * j) as f32;
            let pad = 0.16 * f64::from(sc).max(1.0);
            *l_min = Vec3::new(l_min.x.min(p.x - pad), l_min.y.min(p.y - pad), l_min.z.min(p.z - pad));
            *l_max = Vec3::new(l_max.x.max(p.x + pad), l_max.y.max(p.y + pad), l_max.z.max(p.z + pad));

            // Keep blade face (+Z) oriented skyward so tops catch sun and undersides stay shaded.
            let y_ax = to_yup(dir);
            let x_ref = unit_or(cross(dir, [0.0, 0.0, 1.0]), flank);
            let x_ax = to_yup(x_ref);
            let z_ax = Vec3::new(
                x_ax.y * y_ax.z - x_ax.z * y_ax.y,
                x_ax.z * y_ax.x - x_ax.x * y_ax.z,
                x_ax.x * y_ax.y - x_ax.y * y_ax.x,
            );
            leaf_transforms.push([
                x_ax.x as f32 * sc, x_ax.y as f32 * sc, x_ax.z as f32 * sc, 0.0,
                y_ax.x as f32 * sc, y_ax.y as f32 * sc, y_ax.z as f32 * sc, 0.0,
                z_ax.x as f32 * sc, z_ax.y as f32 * sc, z_ax.z as f32 * sc, 0.0,
                p.x as f32, p.y as f32, p.z as f32, 1.0,
            ]);
        }
    }
}
