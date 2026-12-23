//! Optical-area-conserving carried cauline spray packer (`fn-384`).
//! Allocates one instance per composite shootlet with no cap of its own (fn-389),
//! the count invariant to the supernatural scale, conserves modeled optical leaf area, biases placement along realized meso-twig spans, and orients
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

const TAG_LEAF: u64 = 0x4C45_4146;

/// Placement follows the grouping ratio of the undivided blade, even when
/// a fascicle or divided leaf changes the area of the drawn element.
#[derive(Clone, Copy)]
pub(crate) struct SprayAxis {
    pub length: f64,
    pub tile_share: f64,
    /// The share of a whole shoot the species' twigs have room for, and so
    /// of the modelled leaf area they carry: short twigs have fewer leaves,
    /// never smaller ones.
    pub share: f64,
}

impl Default for SprayAxis {
    fn default() -> Self {
        Self {
            length: 0.,
            tile_share: 0.,
            share: 1.,
        }
    }
}

impl SprayAxis {
    pub(crate) fn new(
        length: f64,
        ratio: f64,
        opposite: f64,
        element: &crate::pipeline::foliage::ElementParams,
        traits: &Traits,
    ) -> Self {
        let tile_share = if length > 0. && element.uses_frond(ratio) {
            opposite.clamp(0., 1.) * ((ratio - 7.5) / 4.5).clamp(0., 1.)
        } else {
            0.
        };
        Self {
            length,
            tile_share,
            share: super::spray::shoot_share(traits, element, ratio),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CarriedSpan {
    /// Relative retention of the final lateral pair, independent of
    /// basal leaf persistence. The field estimates area per internode.
    pub pair_retention: f32,
    /// Distal node of a realized shoot. Its parent is the proximal end.
    pub node: u32,
    pub weight: f64,
}

impl CarriedSpan {
    pub fn endpoints(&self, tree: &crate::tree::Tree) -> [crate::math::Vec3; 2] {
        let tip = &tree.nodes[self.node as usize];
        [
            tree.nodes[tip.parent.unwrap() as usize].position,
            tip.position,
        ]
    }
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
    /// Fraction of leaves retained at the current within-year clock (`1.0` at full leaf).
    pub season_leaf_keep: f64,
    pub senescence: f32,
    /// Relative blade/needle scale during spring leaf expansion (`1.0` at full leaf).
    pub season_leaf_scale: f64,
}

#[cfg(feature = "geometry")]
#[inline]
fn to_yup(p: V3) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

/// Deterministically distribute `budget` foliage instances across active bearers.
#[cfg(feature = "geometry")]
fn allocate_counts(
    bearers: &[CarriedBearer],
    total_leaf: f64,
    budget: usize,
) -> (Vec<usize>, Vec<f64>) {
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

/// Allocate cylindrical-needle shootlets across bearers proportional to realized
/// woody span length via exact 1-pass sorted water-filling, so saturated bearers
/// redistribute their excess to 1st-degree branches and zero twigs sit bare.
#[cfg(feature = "geometry")]
fn allocate_conifer_spans(
    tree: &crate::tree::Tree,
    scale: f64,
    bearers: &[CarriedBearer],
    elem_y_max: f64,
    budget: usize,
    step_mult: f64,
    min_sl_mult: f64,
) -> Vec<usize> {
    // All lengths here are in unscaled grower metres; `crown.scale` cancels
    // identically between `span_world = sl * scale` and `shoot_world = elem_y_max * needle_sc`.
    let step_nom = elem_y_max * step_mult;
    let min_sl = elem_y_max * min_sl_mult;
    let ramp_w = elem_y_max * 0.15;
    let n = bearers.len();
    let mut caps = vec![0usize; n];
    let mut weights = vec![0.0_f64; n];
    let mut order: Vec<usize> = Vec::with_capacity(n);
    let mut w_rem = 0.0_f64;
    for (bi, b) in bearers.iter().enumerate() {
        let mut sl_sum = 0.0_f64;
        for sp in &b.spans {
            let [a, b] = sp.endpoints(tree);
            let sl = a.distance(b) / scale;
            let len_ramp = if sl <= min_sl {
                0.0
            } else if sl >= min_sl + ramp_w {
                1.0
            } else {
                (sl - min_sl) / ramp_w
            };
            let w_sp = sp.weight * len_ramp;
            if w_sp <= 0.0 {
                continue;
            }
            sl_sum += sl * w_sp;
        }
        // Zero activation floor: as `w_sp -> 0`, both bearer weight and rounded
        // capacity vanish smoothly (`0` below `0.5 * step_nom`) with no jump at `0+`.
        let cap_b = if sl_sum > 1e-9 && step_nom > 1e-4 {
            (sl_sum / step_nom + 0.5).floor() as usize
        } else {
            0
        };
        caps[bi] = cap_b;
        let w = if cap_b > 0 { sl_sum } else { 0.0 };
        weights[bi] = w;
        if cap_b > 0 {
            order.push(bi);
            w_rem += w;
        }
    }
    // Bearers with lowest cap/weight ratio saturate first; fixing them in order
    // leaves every remaining bearer strictly below its cap in one pass.
    order.sort_by(|&a, &b| {
        let ra = (caps[a] as f64) / weights[a];
        let rb = (caps[b] as f64) / weights[b];
        ra.total_cmp(&rb).then_with(|| a.cmp(&b))
    });
    let mut counts = vec![0usize; n];
    let mut b_rem = budget;
    let mut fracs: Vec<(f64, usize)> = Vec::with_capacity(order.len());
    let mut active_start = 0usize;
    for (pos, &bi) in order.iter().enumerate() {
        let want = if w_rem > 0.0 {
            (weights[bi] / w_rem) * (b_rem as f64)
        } else {
            0.0
        };
        if want >= (caps[bi] as f64) {
            counts[bi] = caps[bi];
            b_rem = b_rem.saturating_sub(caps[bi]);
            w_rem -= weights[bi];
            active_start = pos + 1;
        }
    }
    let mut used = 0usize;
    for &bi in &order[active_start..] {
        let want = if w_rem > 0.0 {
            (weights[bi] / w_rem) * (b_rem as f64)
        } else {
            0.0
        };
        let fl = want.floor() as usize;
        let add_n = if fl > caps[bi] { caps[bi] } else { fl };
        counts[bi] = add_n;
        used += add_n;
        if add_n < caps[bi] {
            fracs.push((want - (fl as f64), bi));
        }
    }
    let left = b_rem.saturating_sub(used);
    if left > 0 {
        fracs.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        for &(_, bi) in fracs.iter().take(left) {
            counts[bi] += 1;
        }
    }
    counts
}

#[cfg(feature = "geometry")]
const ALLOMETRY_MIN: f64 = 0.88;
#[cfg(feature = "geometry")]
const ALLOMETRY_MAX: f64 = 1.12;

/// Unnormalized sun-vs-shade leaf scale factor from local volumetric `sky_visibility`:
/// tighter sun-leaves (`0.90x`) on exposed outer/upper tips (`sky_vis = 1.0`) and
/// broader shade-leaves (`1.10x`) in sheltered interior (`sky_vis = 0.0`). Zero species branches.
#[cfg(feature = "geometry")]
#[inline]
fn raw_shade_allometry(sky_vis: f64) -> f64 {
    1.10 - 0.20 * sky_vis.clamp(0.0, 1.0)
}

// Normalize length by the spray extent so the partial blend is unitless.
// Use the same strata for shade normalization and actual placement.
#[cfg(feature = "geometry")]
fn span_weights(
    tree: &crate::tree::Tree,
    spans: &[CarriedSpan],
    scale: f64,
    extent: f64,
    min_sl: f64,
    tile: f64,
    cumulative: &mut Vec<f64>,
) -> f64 {
    let mut sum = 0.;
    let ramp_w = extent * 0.15;
    cumulative.clear();
    for sp in spans {
        let [a, b] = sp.endpoints(tree);
        let sl = a.distance(b) / scale;
        let ramp = if sl <= min_sl {
            0.
        } else if sl >= min_sl + ramp_w {
            1.
        } else {
            (sl - min_sl) / ramp_w
        };
        let w = sp.weight * ((1. - tile) + tile * ramp);
        sum += if tile == 0. {
            w
        } else {
            w * (1. + tile * (sl / extent - 1.))
        };
        cumulative.push(sum);
    }
    sum
}

// Count stratum centres up to and including this boundary, before loss or thinning.
#[cfg(feature = "geometry")]
fn through(w: f64, step: f64) -> usize {
    (w / step + 0.5).floor() as usize
}

#[cfg(feature = "geometry")]
fn fitted_scale(
    cap: f64,
    slots: usize,
    round: f64,
    needle_sc: f64,
    season: f64,
    shade: f64,
) -> f64 {
    // One axis fits in full. Each additional seat advances by at least
    // one axis for paired linear shoots or 15% for overlapping round sprays.
    let step_min = 1.0 - 0.85 * round;
    let span_slots = 1.0 + slots.saturating_sub(1) as f64 * step_min;
    let slot_cap = cap / span_slots;
    let fitted = slot_cap.min(needle_sc) * season;
    (fitted * shade).min(slot_cap)
}

/// Crown-wide RMS normalization factor for `raw_shade_allometry` so total modeled
/// optical leaf area (`sum(sc^2)`) stays conserved and invariant to `prefix` thinning.
#[cfg(feature = "geometry")]
#[allow(clippy::too_many_arguments)]
fn compute_allometry_norm(
    tree: &crate::tree::Tree,
    crown: &CarriedCrown,
    counts: &[usize],
    eff_raw: &[f64],
    elem_area: f64,
    elem_y_max: f64,
    axis_length: f64,
    sc_unit: f64,
    tile: f64,
    round: f64,
    min_sl_mult: f64,
    min_fit: f64,
    j_var: f64,
) -> f64 {
    let min_sl = elem_y_max * min_sl_mult;
    let mut cumulative = Vec::new();
    let mut area_base = 0.0_f64;
    let mut area_mod = 0.0_f64;
    for (bi, b) in crown.bearers.iter().enumerate() {
        let n_inst = counts[bi];
        if n_inst == 0 || b.spans.is_empty() {
            continue;
        }
        let sum_j2 = (n_inst as f64) * j_var;
        let rel_sc = (eff_raw[bi] / (elem_area * sum_j2.max(1e-9)))
            .sqrt()
            .clamp(0.25, 32.0);
        let raw_sc = sc_unit * rel_sc;
        let needle_sc = sc_unit
            * if rel_sc > 1.0 {
                1.14 + 0.06 * (rel_sc - 1.0).sqrt()
            } else {
                1.10 + 0.04 * rel_sc
            };
        let base_sc = raw_sc * (1.0 - tile) + needle_sc * tile;
        let sum_w = span_weights(
            tree,
            &b.spans,
            sc_unit,
            elem_y_max,
            min_sl,
            tile,
            &mut cumulative,
        );
        if sum_w <= 1e-12 {
            continue;
        }
        let step = sum_w / n_inst as f64;
        let mut lo = 0.;
        let mut b_base = 0.;
        let mut b_mod = 0.;
        for (sp, &hi) in b.spans.iter().zip(&cumulative) {
            // Keep untiled optical weights bit-exact. Subtracting cumulative
            // weights would round away the low bits of the original weight.
            let w_sp = if tile == 0. { sp.weight } else { hi - lo };
            let slots = through(hi, step) - through(lo, step);
            lo = hi;
            if w_sp <= 0. {
                continue;
            }
            let [start, end] = sp.endpoints(tree);
            let span_world = start.distance(end);
            let shoot_world = elem_y_max * base_sc;
            let fit_sc = if span_world > 0.0 && span_world < shoot_world {
                let ratio = span_world / shoot_world;
                if ratio < min_fit {
                    min_fit
                } else {
                    ratio
                }
            } else {
                1.0
            };
            let sc0 = base_sc * (1.0 - tile * (1.0 - fit_sc)) * crown.season_leaf_scale;
            let mid = start.lerp(end, 0.5);
            let m = raw_shade_allometry(tree.sample_sky_visibility(mid));
            let (s_base, s_mod) = if axis_length > 0.0 {
                let cap = span_world / axis_length;
                let base = sc0.min(cap);
                let shaded = (sc0 * m).min(cap);
                if tile > 0. && slots > 0 {
                    let fit = |shade| {
                        fitted_scale(cap, slots, round, needle_sc, crown.season_leaf_scale, shade)
                    };
                    (
                        base + tile * (fit(1.) - base),
                        shaded + tile * (fit(1. + round * (m - 1.)) - shaded),
                    )
                } else {
                    (base, shaded)
                }
            } else {
                (sc0, sc0 * m)
            };
            // Let unoccupied spans fade out with the untiled component.
            let w_sp = if tile > 0. && axis_length > 0. {
                (1. - tile) * w_sp + tile * (slots as f64 * step)
            } else {
                w_sp
            };
            b_base += w_sp * s_base * s_base;
            b_mod += w_sp * s_mod * s_mod;
        }
        let share = (n_inst as f64) / sum_w;
        area_base += share * b_base;
        area_mod += share * b_mod;
    }
    if area_mod > 1e-12 {
        (area_base / area_mod).sqrt().clamp(0.86, 1.16)
    } else {
        1.0
    }
}

/// Pack all carried cauline sprays into `Instances` quantized over `reference`.
/// When `owners` is `Some`, records each instance's bearing `Tree` node index
/// in exact lockstep (fallibly pre-reserved; zero cost when `None`).
/// Below a `prefix` of one, each spray the full crown draws is kept by its own
/// key with that chance, at its full-crown size and seat, and
/// `Instances::source_prefix` is the share kept (`Detail`, R1).
#[cfg(feature = "geometry")]
#[allow(clippy::too_many_arguments)]
pub fn place_carried_sprays(
    tree: &crate::tree::Tree,
    crown: &CarriedCrown,
    element: &Element,
    SprayAxis {
        length: axis_length,
        tile_share,
        share,
    }: SprayAxis,
    scale_appress: f64,
    spray_flatten: f64,
    reference: Reference,
    max_instances: usize,
    prefix: f64,
    opposite_leaves: f64,
    (tuft_share, zone): (f64, f64),
    (scatter_deg, size_variation): (f64, f64),
    mut owners: Option<&mut Vec<u32>>,
    mut coverage: Option<&mut [f32]>,
    mut axils: Option<&mut Vec<crate::pipeline::foliage::Axil>>,
    mut keys: Option<&mut Vec<u64>>,
) -> Result<Instances> {
    if crown.bearers.is_empty() || crown.total_leaf <= 0.0 {
        return Ok(Instances::new(reference));
    }
    // Tightly appressed imbricate scales on composite shootlets (`axis_length > 0`)
    // overlap longitudinally by 55-70% along every branchlet axis, and flat
    // planar sprays project less oblique silhouette than 3D cylindrical brushes;
    // discount occluded/collapsed area so imbricate flat-fan crowns stay lush all
    // the way into the upper crown instead of thinning out. Dormant at (0, 0).
    let overlap_exposure = if axis_length > 0.0 && (scale_appress > 0.0 || spray_flatten > 0.0) {
        (1.0 - 0.60 * scale_appress) * (1.0 - 0.26 * spray_flatten)
    } else {
        1.0
    };
    let raw_elem_area = element_optical_area(element) * overlap_exposure / share;
    let elem_area = if raw_elem_area > 1e-6 {
        raw_elem_area
    } else {
        1e-6
    };
    let spray_act = if scale_appress > spray_flatten {
        scale_appress
    } else {
        spray_flatten
    };
    let step_mult = 0.90 - (0.40 * spray_act).max(0.05 * tile_share);
    let min_sl_mult = 0.95 - (0.48 * spray_act).max(0.55 * tile_share);
    let min_fit = 0.86 - (0.36 * spray_act).max(0.41 * tile_share);
    // The natural tree's count at every scale (S1): the scale enlarges each
    // spray, never the number of them. Only the caller's own ceiling refuses.
    let raw_budget = (crown.total_leaf / elem_area).round();
    if !raw_budget.is_finite() || raw_budget < 0.0 || raw_budget > usize::MAX as f64 {
        return Err(Error::ResourceLimit("foliage instance budget"));
    }
    let budget = (raw_budget as usize).max(1);
    if budget > max_instances {
        return Err(Error::ResourceLimit("foliage instance budget"));
    }
    let round = if element.section_roundness < 0.0 {
        0.0
    } else if element.section_roundness > 1.0 {
        1.0
    } else {
        element.section_roundness
    };
    let tile = round + tile_share * (1. - round);
    let mut elem_y_max = 0.0_f64;
    for p in &element.positions {
        if p.y > elem_y_max {
            elem_y_max = p.y;
        }
    }
    // Terminal tips can overhang the end of a short internode. Reserve
    // space up to its nominal length, always fitting every actual base.
    elem_y_max = elem_y_max
        .min(super::spray::shootlet_spacing(&crown.traits))
        .max(axis_length);
    let sc_unit = if crown.scale > 1e-6 { crown.scale } else { 1.0 };
    let (counts_raw, eff_raw) = allocate_counts(&crown.bearers, crown.total_leaf, budget);
    let counts = if tile <= 0.0 {
        counts_raw
    } else if tile >= 1.0 {
        allocate_conifer_spans(
            tree,
            sc_unit,
            &crown.bearers,
            elem_y_max,
            budget,
            step_mult,
            min_sl_mult,
        )
    } else {
        // Blend optical and length-based allocation before rounding.
        let conif = allocate_conifer_spans(
            tree,
            sc_unit,
            &crown.bearers,
            elem_y_max,
            budget,
            step_mult,
            min_sl_mult,
        );
        let mut blended = Vec::with_capacity(counts_raw.len());
        let mut sum = 0usize;
        for (a, b) in counts_raw.iter().zip(&conif) {
            let v = ((1.0 - tile) * (*a as f64) + tile * (*b as f64)).round() as usize;
            blended.push(v);
            sum += v;
        }
        if sum > budget {
            let mut excess = sum - budget;
            for v in blended.iter_mut().rev() {
                let take = if *v > excess { excess } else { *v };
                *v -= take;
                excess -= take;
            }
        }
        blended
    };
    let traits = &crown.traits;
    let retained = (traits.leaf_years - 1.).clamp(0., 1.);
    let mixed = retained > 0.
        && retained < 1.
        && (crown.season_leaf_keep < 1. || crown.season_leaf_scale < 1.);
    // A thinned slot still counts toward the source prefix if it survives.
    let resolve_cohort = mixed || crown.senescence > 0.;
    // Resolve older leaves at their mature size. The packed rotation below
    // identifies the same cohort in winter as at the end of autumn.
    let expansion = if mixed { 1. } else { crown.season_leaf_scale };
    let light_bias = (0.35 + 0.55 * traits.fine_seek()).clamp(0.0, 0.95);
    let opp = if opposite_leaves < 0.0 {
        0.0
    } else if opposite_leaves > 1.0 {
        1.0
    } else {
        opposite_leaves
    };

    let thinning = prefix < 1.0;
    let full_inst: usize = counts.iter().sum();
    let total_inst = if coverage.is_some() {
        0
    } else if thinning {
        ((full_inst as f64) * prefix * 1.05).ceil() as usize + 16
    } else {
        full_inst
    };
    let mut full_drawn = 0usize;
    let sv = size_variation.clamp(0.0, 0.9);
    let j_var = 1.0 + sv * sv / 3.0;
    let scatter_norm = (scatter_deg / 90.0).clamp(0.0, 1.0);
    let scatter_rad = scatter_norm * std::f64::consts::FRAC_PI_2;
    let has_sky = tree.has_sky_visibility();
    let allom_norm = if has_sky {
        compute_allometry_norm(
            tree,
            crown,
            &counts,
            &eff_raw,
            elem_area,
            elem_y_max,
            axis_length,
            sc_unit,
            tile,
            round,
            min_sl_mult,
            min_fit,
            j_var,
        )
    } else {
        1.0
    };
    let mut instances = Instances::new(reference);
    if let Some(ref mut v) = owners {
        v.try_reserve_exact(total_inst).map_err(|_| Error::Memory {
            store: "foliage motion owners",
            needed: (total_inst as u64).saturating_mul(std::mem::size_of::<u32>() as u64),
        })?;
    }
    instances
        .leaves
        .try_reserve_exact(total_inst)
        .map_err(|_| Error::Memory {
            store: "foliage instances",
            needed: (total_inst as u64)
                .saturating_mul(std::mem::size_of::<crate::pipeline::foliage::Leaf>() as u64),
        })?;
    if has_sky {
        instances
            .sky_visibility
            .try_reserve_exact(total_inst)
            .map_err(|_| Error::Memory {
                store: "foliage sky visibility",
                needed: total_inst as u64,
            })?;
    }
    let mut jitters: Vec<f64> = Vec::with_capacity(64);
    let mut cum_w: Vec<f64> = Vec::with_capacity(32);
    let min_sl = elem_y_max * min_sl_mult;

    for (bi, b) in crown.bearers.iter().enumerate() {
        let n_inst = counts[bi];
        if n_inst == 0 || b.spans.is_empty() {
            continue;
        }
        let sum_w = span_weights(
            tree, &b.spans, sc_unit, elem_y_max, min_sl, tile, &mut cum_w,
        );
        if sum_w <= 1e-12 {
            continue;
        }
        // Rounded foliage must make the same fit decisions before and
        // after thinning, so it uses the exact full-set scale jitters.
        let sum_j2 = if thinning && tile <= 0.0 && axils.is_none() {
            // Expected E[j^2] for j ~ Uniform(1 - sv, 1 + sv) is 1 + sv^2 / 3.
            (n_inst as f64) * j_var
        } else {
            jitters.clear();
            let mut acc = 0.0_f64;
            for slot in 0..n_inst {
                let k = key_mix(b.seg_key, TAG_LEAF, slot as u64, 0);
                let j = 1.0 + sv * (2.0 * unit_f64(key_mix(k, 10, 11, 12)) - 1.0);
                acc += j * j;
                jitters.push(j);
            }
            acc
        };
        // The spray's size at a scale of one; the scale enlarges it once.
        let rel_sc = (eff_raw[bi] / (elem_area * sum_j2.max(1e-9)))
            .sqrt()
            .clamp(0.25, 32.0);
        let raw_sc = sc_unit * rel_sc;
        // Keep cylindrical conifer needles strictly inside real botanical length
        // (OSU-SPRUCE 12-25 mm: ~1.0-1.15x * crown.scale, never 2.7x giant blades).
        let needle_sc = sc_unit
            * if rel_sc > 1.0 {
                1.14 + 0.06 * (rel_sc - 1.0).sqrt()
            } else {
                1.10 + 0.04 * rel_sc
            };
        let base_sc = raw_sc * (1.0 - tile) + needle_sc * tile;
        let n_sp = b.spans.len();
        let use_inst = n_inst;
        let base_p_eff = traits.fine_planarity(b.pa).clamp(0.0, 1.0);
        let p_eff = if spray_flatten == 0.0 {
            base_p_eff
        } else {
            base_p_eff + spray_flatten * (1.0 - base_p_eff)
        };
        let phi_bearer = if opp > 0.0 {
            unit_f64(key_mix(b.seg_key, TAG_LEAF, 777, 0)) * std::f64::consts::TAU
        } else {
            0.0
        };

        for slot in 0..use_inst {
            let k = key_mix(b.seg_key, TAG_LEAF, slot as u64, 0);
            // A bud can open before its leaf or keep fruit after leaf fall.
            let shed = !mixed
                && crown.season_leaf_keep < 1.0
                && unit_f64(key_mix(k, 21, 22, 23)) >= crown.season_leaf_keep;
            if shed && axils.is_none() {
                continue;
            }
            let omit = shed || (thinning && unit_f64(key_mix(k, 53, 59, 61)) >= prefix);
            if thinning && tile <= 0.0 && zone == 0. {
                full_drawn += usize::from(!shed);
                if omit && axils.is_none() && !resolve_cohort {
                    continue;
                }
            }
            let j = if thinning && tile <= 0.0 {
                1.0 + sv * (2.0 * unit_f64(key_mix(k, 10, 11, 12)) - 1.0)
            } else {
                jitters[slot]
            };
            let pair_idx = slot / 2;
            let pair_mem = slot & 1;
            let single_paired = opp > 0.0 && axis_length <= 0.0 && (slot ^ 1) < use_inst;
            let target_w_alt = ((slot as f64) + 0.5) * (sum_w / (use_inst as f64));
            let target_w = if single_paired {
                // Pair single-leaf stations distally so halving the station count
                // clothes shoot tips; composite sprays keep their baseline span
                // assignment (`target_w_alt`) so infinitesimal `opp` never jumps
                // a spray across distinct twigs.
                let n_stations = use_inst.div_ceil(2);
                let u_st = ((pair_idx as f64) + 0.88) / (n_stations as f64);
                let target_w_opp = u_st * sum_w;
                target_w_alt + opp * (target_w_opp - target_w_alt)
            } else {
                target_w_alt
            };
            let raw_idx = cum_w.partition_point(|&cw| cw < target_w);
            let sp_idx = if raw_idx < n_sp { raw_idx } else { n_sp - 1 };
            let sp = &b.spans[sp_idx];
            let span_lo = if sp_idx == 0 { 0.0 } else { cum_w[sp_idx - 1] };
            let span_w_raw = cum_w[sp_idx] - span_lo;
            let span_w = if span_w_raw > 1e-9 { span_w_raw } else { 1e-9 };
            let u_f = unit_f64(k);
            let f_broad_raw = 0.12 + 0.88 * (1.0 - (1.0 - u_f).powf_fixed(1.15));
            // Compare woody span length and element extent in the same world-metre
            // coordinate system so fitting is exact and invariant to `crown.scale`.
            let [start, end] = sp.endpoints(tree);
            let span_world = start.distance(end);
            let shoot_world = elem_y_max * base_sc * j;
            let fit_sc = if span_world > 0.0 && span_world < shoot_world {
                let ratio = span_world / shoot_world;
                if ratio < min_fit {
                    min_fit
                } else {
                    ratio
                }
            } else {
                1.0
            };
            let span_fit = 1.0 - tile * (1.0 - fit_sc);
            let eff_shoot_world = shoot_world * span_fit;
            // Composite axes fit the actual slot below. Release the old
            // short-span rejection as that fit takes over.
            let fitted_share = if axis_length > 0. { tile } else { 0. };
            if span_world < eff_shoot_world
                && unit_f64(key_mix(k, 29, 31, 37)) < tile * (1. - fitted_share)
            {
                continue;
            }
            if zone == 0. && (!thinning || tile > 0.0) {
                full_drawn += usize::from(!shed);
            }
            if zone == 0. && omit && axils.is_none() && !resolve_cohort {
                continue;
            }
            let avail = if span_world > eff_shoot_world {
                1.0 - eff_shoot_world / span_world
            } else {
                0.0
            };
            let strat_raw = (target_w - span_lo) / span_w;
            let strat = if strat_raw < 0.0 {
                0.0
            } else if strat_raw > 1.0 {
                1.0
            } else {
                strat_raw
            };
            let f_broad = if opp > 0.0 {
                let f_opp = if axis_length > 0.0 {
                    // Each composite already carries opposite pairs along its
                    // own axis. Spread those axes over the whole bearing span.
                    strat
                } else {
                    0.14 + 0.85 * strat
                };
                f_broad_raw + opp * (f_opp - f_broad_raw)
            } else {
                f_broad_raw
            };
            let f_needle = avail * strat;
            let mut sc = base_sc * j * span_fit * expansion;
            // A spray's support is the distance from its first to last peg.
            let (p, sky_vis) = if axis_length > 0.0 {
                let allom = if has_sky {
                    let v_mid = tree.sample_sky_visibility(start.lerp(end, 0.5));
                    (allom_norm * raw_shade_allometry(v_mid)).clamp(ALLOMETRY_MIN, ALLOMETRY_MAX)
                } else {
                    1.
                };
                sc *= allom;
                let cap = span_world / axis_length;
                sc = sc.min(cap);
                let slot_fraction = if tile > 0. {
                    // Count the stratum centres in this span before thinning
                    // or seasonal loss. The final slot ends at the last peg.
                    let step = sum_w / use_inst as f64;
                    let first = through(span_lo, step).min(slot);
                    let last = through(cum_w[sp_idx], step).max(slot + 1);
                    let slots = last - first;
                    let t = if slots > 1 {
                        (slot - first) as f64 / (slots - 1) as f64
                    } else {
                        1.
                    };
                    let fitted = fitted_scale(
                        cap,
                        slots,
                        round,
                        needle_sc,
                        expansion,
                        1. + round * (allom - 1.),
                    );
                    sc += tile * (fitted - sc);
                    t
                } else {
                    0.
                };
                let room = 1.0 - (sc * axis_length / span_world);
                let fit = avail.min(room) * strat;
                let f_needle_fit = fit + tile * (room * slot_fraction - fit);
                let f = f_broad * room * (1.0 - tile) + f_needle_fit * tile;
                let p = start.lerp(end, f);
                let sv = if has_sky {
                    tree.sample_sky_visibility(p)
                } else {
                    1.0
                };
                (p, sv)
            } else {
                let f = f_broad * (1.0 - tile) + f_needle * tile;
                let p = start.lerp(end, f);
                let sv = if has_sky {
                    let v = tree.sample_sky_visibility(p);
                    let allom =
                        (allom_norm * raw_shade_allometry(v)).clamp(ALLOMETRY_MIN, ALLOMETRY_MAX);
                    sc *= allom;
                    v
                } else {
                    1.0
                };
                (p, sv)
            };
            let mut tuft = 0.;
            let mut p = p;
            if tuft_share > 0. && span_world > 0. {
                // A composite's last peg stays on the axis as it contracts.
                let reach = sc * axis_length;
                tuft = crate::pipeline::foliage::shoot::tuft(
                    tree,
                    sp.node as usize,
                    tuft_share,
                    (p.distance(start) + reach) / span_world,
                );
                sc *= 1. - 0.55 * tuft;
                p = p.lerp(end, tuft * 0.55);
            }
            if zone > 0. {
                let basal = crate::pipeline::foliage::shoot::basal(
                    zone,
                    p.y,
                    b.seg_key as u32,
                    slot as u32,
                );
                if basal == 0. {
                    continue;
                }
                sc *= basal;
                full_drawn += usize::from(!shed);
                if omit && axils.is_none() && !resolve_cohort {
                    continue;
                }
            }
            // Farthest retained peg, as a fraction of its bearing chord.
            // Stop here during preflight, before building any instance.
            if let Some(reach) = &mut coverage {
                if sc > 0. && span_world > 0. {
                    let last = (p.distance(start) + sc * axis_length) / span_world;
                    let at = &mut reach[sp.node as usize];
                    *at = at.max(last as f32);
                }
                continue;
            }
            let axis = (end - start).normalized();
            let d_tw = [axis.x, -axis.z, axis.y];
            let flank = unit_or(cross([0.0, 0.0, 1.0], d_tw), unit_or(any_perp(d_tw), b.sd));
            let up_perp = unit_or(cross(d_tw, flank), [0.0, 0.0, 1.0]);
            let side_sgn = if (slot & 1) == 0 { 1.0 } else { -1.0 };

            let u_phi = unit_f64(key_mix(k, 1, 2, 3));
            let (s_phi, c_phi) =
                ((u_phi - 0.5) * std::f64::consts::PI * (2.0 - light_bias)).sin_cos_fixed();
            let rad_v = unit_or(add(scale(flank, s_phi), scale(up_perp, c_phi)), up_perp);

            let planar_splay = 0.28 + 0.34 * unit_f64(key_mix(k, 4, 5, 6));
            let dir_planar = unit_or(
                add(
                    add(
                        scale(d_tw, 0.82 + 0.10 * spray_flatten),
                        scale(
                            flank,
                            side_sgn * planar_splay * (1.0 - 0.35 * spray_flatten),
                        ),
                    ),
                    scale(
                        [0.0, 0.0, 1.0],
                        0.14 * traits.fine_seek() * (1.0 - spray_flatten),
                    ),
                ),
                d_tw,
            );
            let dir_spiral = unit_or(
                add(
                    add(scale(d_tw, 0.45), scale(rad_v, 0.72)),
                    scale([0.0, 0.0, 1.0], 0.32 * traits.fine_seek()),
                ),
                rad_v,
            );
            let mut dir_broad = unit_or(
                add(scale(dir_spiral, 1.0 - p_eff), scale(dir_planar, p_eff)),
                d_tw,
            );
            let rad_dec = if opp > 0.0 {
                let phi_dec = if axis_length > 0.0 {
                    phi_bearer + (slot as f64) * std::f64::consts::FRAC_PI_2
                } else {
                    phi_bearer
                        + (pair_idx as f64) * std::f64::consts::FRAC_PI_2
                        + (pair_mem as f64) * std::f64::consts::PI
                };
                let (s_dec, c_dec) = phi_dec.sin_cos_fixed();
                unit_or(add(scale(flank, s_dec), scale(up_perp, c_dec)), up_perp)
            } else {
                up_perp
            };
            if opp > 0.0 && axis_length <= 0.0 {
                let dir_opp = unit_or(add(scale(d_tw, 0.52), scale(rad_dec, 0.85)), rad_dec);
                dir_broad = unit_or(add(scale(dir_broad, 1.0 - opp), scale(dir_opp, opp)), d_tw);
            }
            if axis_length <= 0.0 && scatter_rad > 0.0 && round < 1.0 {
                let cone =
                    0.65 * scatter_rad * (1.0 - round) * (1.0 - 0.5 * spray_flatten) * (1.0 - opp);
                let az = unit_f64(key_mix(k, 31, 37, 41)) * std::f64::consts::TAU;
                let tilt = cone * unit_f64(key_mix(k, 43, 47, 53));
                let p1 = unit_or(any_perp(dir_broad), flank);
                let p2 = unit_or(cross(dir_broad, p1), up_perp);
                let (sa_z, ca_z) = az.sin_cos_fixed();
                let (st, ct) = tilt.sin_cos_fixed();
                let radial = add(scale(p1, ca_z), scale(p2, sa_z));
                dir_broad = unit_or(add(scale(dir_broad, ct), scale(radial, st)), dir_broad);
            }
            // Needle shootlets stay locked dead-center on the real woody twig axis
            // (zero angular offset) so every needle peg touches the twig bark from
            // base to tip instead of peeling sideways into mid-air.
            let dir = if axis_length > 0.0 {
                d_tw
            } else {
                unit_or(add(scale(dir_broad, 1.0 - round), scale(d_tw, round)), d_tw)
            };
            let dir = if tuft > 0. && axis_length <= 0. {
                unit_or(add(dir, scale(d_tw, 2. * tuft)), d_tw)
            } else {
                dir
            };
            let sc = sc as f32;

            let y_ax = to_yup(dir);
            // Multi-leaf sprays turn about their stem to face the light.
            // Tilting the whole axis would move the petioles off the wood.
            let roll = if axis_length > 0.0 {
                (1.0 - round) * ((1.0 - p_eff) + p_eff * 0.55 * scatter_norm)
            } else {
                0.0
            };
            let up_alt = add(scale([0.0, 0.0, 1.0], 1.0 - roll), scale(rad_v, roll));
            let up = if opp > 0.0 {
                if axis_length > 0.0 {
                    let up_blend = opp * (1.0 - round);
                    add(scale(up_alt, 1.0 - up_blend), scale(rad_dec, up_blend))
                } else {
                    add(scale(up_alt, 1.0 - opp), scale(d_tw, opp))
                }
            } else {
                up_alt
            };
            let x_ref = unit_or(cross(dir, up), flank);
            let x_base = to_yup(x_ref);
            let z_base = Vec3::new(
                x_base.y * y_ax.z - x_base.z * y_ax.y,
                x_base.z * y_ax.x - x_base.x * y_ax.z,
                x_base.x * y_ax.y - x_base.y * y_ax.x,
            );
            // Symmetric zero-mean organic roll around `y_ax` driven by `/canopy/scatter`
            // (and natural roll freedom on `k = 1` single-leaf crowns) plus alternating
            // shingle bank on flattened conifer sprays.
            let roll_u = unit_f64(key_mix(k, 41, 43, 47)) - 0.5;
            let organic_roll = if round < 1.0 {
                let damp = (1.0 - round) * (1.0 - 0.5 * spray_flatten);
                if axis_length > 0.0 {
                    roll_u * 2.0 * scatter_rad * damp
                } else {
                    roll_u * 2.0 * (0.38 + 0.62 * scatter_norm) * 0.95 * damp
                }
            } else {
                0.0
            };
            let bank_theta = if axis_length > 0.0 && spray_flatten > 0.0 {
                let bank_sgn = if (slot & 1) == 0 { 1.0 } else { -1.0 };
                0.32 * spray_flatten * round * bank_sgn
            } else {
                0.0
            };
            let theta = organic_roll + bank_theta;
            let (x_ax, z_ax) = if theta != 0.0 {
                let (sb, cb) = theta.sin_cos_fixed();
                (x_base * cb + z_base * sb, z_base * cb - x_base * sb)
            } else {
                (x_base, z_base)
            };
            if let Some(buds) = axils.as_deref_mut() {
                // A composite spray carries its first leaf pair across local X.
                // Single leaves have already paired in the station allocator.
                let (leaf, mate) = if axis_length > 0. {
                    (x_ax, opp)
                } else {
                    (y_ax, 0.)
                };
                crate::pipeline::foliage::axil(tree, buds, sp.node, k, p, z_ax, leaf, mate)?;
            }
            let mut m = [
                x_ax.x as f32 * sc,
                x_ax.y as f32 * sc,
                x_ax.z as f32 * sc,
                0.0,
                y_ax.x as f32 * sc,
                y_ax.y as f32 * sc,
                y_ax.z as f32 * sc,
                0.0,
                z_ax.x as f32 * sc,
                z_ax.y as f32 * sc,
                z_ax.z as f32 * sc,
                0.0,
                p.x as f32,
                p.y as f32,
                p.z as f32,
                1.0,
            ];
            if !shed && resolve_cohort {
                use crate::pipeline::foliage::{leaf_senescence, packed, persistent};
                let axis = packed::rotation_columns(instances.reference.pack(&m)[0])[1].x as f32;
                let sky = if has_sky {
                    f32::from(super::light::quantize_sky_visibility(sky_vis)) / 255.
                } else {
                    1.
                };
                let mut drop = leaf_senescence(crown.senescence, sky, axis, retained as f32) >= 1.;
                if mixed && !persistent(axis, retained as f32) {
                    let emergence = (crown.season_leaf_keep - retained) / (1. - retained);
                    drop |= unit_f64(key_mix(k, 21, 22, 23)) >= emergence;
                    for value in &mut m[..12] {
                        *value *= crown.season_leaf_scale as f32;
                    }
                }
                if drop {
                    full_drawn -= 1;
                    continue;
                }
            }
            if omit {
                continue;
            }
            if has_sky {
                instances.push_with_sky(&m, super::light::quantize_sky_visibility(sky_vis));
            } else {
                instances.push(&m);
            }
            if let Some(ref mut v) = owners {
                v.push(sp.node);
            }
            if let Some(v) = keys.as_mut() {
                v.push(k);
            }
        }
    }
    if thinning {
        let kept = instances.len() as f32 / full_drawn.max(1) as f32;
        instances.source_prefix = kept.clamp(1e-4, 1.0);
    }
    Ok(instances)
}

#[cfg(all(test, feature = "geometry"))]
mod organic_tests;
#[cfg(all(test, feature = "geometry"))]
mod tiling_tests;
