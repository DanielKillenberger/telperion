//! The stems a clump leaves its root collar on beside the first
//! (`/traits/form/basalStems`). Each is a collar segment of its own in the
//! one arena, so the stems share the year's light, carbon and reserve and
//! compete as the limbs of one tree do.

use super::arena::{merge_year_cohort, Arena, Segment, FLAG_ALIVE, FLAG_TERMINAL_ALIVE};
use super::rng::{add, key_mix, parallel_transport, scale, to_f32, unit_f64, V3};
use super::traits::{round_half_up_u32, ModelConstants, Traits};
use crate::math::Transcendental;

const TAG_BASAL: u64 = 0x4241_5341;
/// The golden angle: each stem's bearing round the collar from the last.
const GOLDEN_RAD: f64 = 2.399_963_229_728_653;

/// How much of a whole stem the `k`-th beside the first is: one for every
/// whole stem `basalStems` counts, the fraction for the one growing in.
pub fn stem_share(basal_stems: f64, k: u32) -> f64 {
    (basal_stems - f64::from(k)).clamp(0.0, 1.0)
}

/// How far the stem on the collar segment of `key` leans from the vertical.
fn lean(key: u64, traits: &Traits) -> f64 {
    traits.basal_spread_rad * (0.85 + 0.30 * unit_f64(key_mix(key, 4, 5, 6)))
}

/// The direction the stem carrying segment `i` grows up in, where that is
/// not the vertical: a stem seated out on the collar ring holds the lean it
/// left the collar on, as a clump's stems do, and its seat's bearing says
/// which way. None on the first stem and on every stem of a clump that does
/// not spread, whose upright is the vertical.
pub fn upright(segs: &[Segment], i: usize, traits: &Traits) -> Option<V3> {
    let mut collar = &segs[i];
    while collar.parent != u32::MAX {
        collar = &segs[collar.parent as usize];
    }
    let [x, y, _] = collar.base_v3();
    let out = x.hypot_fixed(y);
    if out <= 0.0 {
        return None;
    }
    let (sin_lean, cos_lean) = lean(collar.key, traits).sin_cos_fixed();
    Some([sin_lean * x / out, sin_lean * y / out, cos_lean])
}

/// Seats every stem beside the first on the seedling's collar. A stem's
/// share scales its first shoot, its seat's distance from the collar, its
/// leaves and the recruitment its whole axis inherits, so the last stem
/// grows in from nothing as `basalStems` rises through a whole number.
pub fn seat_stems(arena: &mut Arena, traits: &Traits, mc: &ModelConstants, a_f: f64, v_f: f64) {
    let root = arena.segs[0].key;
    let bearing = unit_f64(key_mix(root, 0, TAG_BASAL, 1)) * std::f64::consts::TAU;
    let beside = (traits.basal_stems.ceil() as u32).saturating_sub(1);
    for k in 1..=beside {
        let share = stem_share(traits.basal_stems, k);
        let key = key_mix(root, u64::from(k), TAG_BASAL, 0);
        let phi =
            bearing + f64::from(k) * GOLDEN_RAD + 0.5 * (unit_f64(key_mix(key, 1, 2, 3)) - 0.5);
        let (sin_phi, cos_phi) = phi.sin_cos_fixed();
        let (sin_lean, cos_lean) = lean(key, traits).sin_cos_fixed();
        let out = [cos_phi, sin_phi, 0.0];
        let heading = [sin_lean * cos_phi, sin_lean * sin_phi, cos_lean];
        let length = share * traits.shoot_max_m;
        let base = scale(out, share * traits.basal_spread_rad * traits.shoot_max_m);
        let mut cohorts = Vec::new();
        let shoots = round_half_up_u32(share * f64::from(mc.seed_init_shoots));
        merge_year_cohort(&mut cohorts, 0, shoots, a_f, v_f);
        arena.segs.push(Segment {
            parent: u32::MAX,
            drive: Segment::drive_draw(key),
            recruitment: share as f32,
            key,
            base: to_f32(base),
            tip: to_f32(add(base, scale(heading, length))),
            heading: to_f32(heading),
            side: to_f32(parallel_transport(
                [1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                heading,
            )),
            length,
            path_len: length,
            section: 0.0,
            sapwood: 0.0,
            pa: 0.0,
            peak_distal_leaf: 0.0,
            dormant_buds: traits.bud_stock_per_m * length,
            cohort_start: arena.cohorts.len() as u32,
            cohort_len: cohorts.len() as u16,
            birth_year: 0,
            bare_years: 0,
            order: 0,
            flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
            wound: 0,
        });
        arena.cohorts.extend(cohorts);
    }
}
