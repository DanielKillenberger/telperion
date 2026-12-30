//! How far across its blade the seam of two joined segments may lie.
use crate::pipeline::foliage::margin::{blade_envelope, cuts, margin, ray_frame, Outline};

/// How far across its blade a seam lies. The surface reads one as a free
/// edge, which a seam is not.
const SEAM: f64 = 0.75;
/// The least places asked from a rib outwards for where its blade ends, and
/// from the foot of a closed part to its fork.
const OUTWARD: f64 = 32.;
pub(super) const ALONG: f64 = 128.;

/// How many lobes or teeth the margin of `leaf` has, whichever are finer.
pub(super) fn finest(leaf: &Outline) -> f64 {
    let [lobes, _, teeth, _] = cuts(leaf);
    let count = |depth: f32, count: f32| if depth > 0. { count } else { 0. };
    count(lobes, leaf[4]).max(count(teeth, leaf[8])).into()
}

/// How far across a blade cut to `leaf` a seam may lie at `t`: as far within
/// the outline that is left as within a whole blade, which is one wide, and
/// with nothing cut away between it and the rib.
pub(super) fn seam_at(t: f64, leaf: &Outline) -> f64 {
    let [.., cut] = cuts(leaf).map(f64::from);
    if cut == 0. {
        return SEAM;
    }
    let wide = 1. + (f64::from(blade_envelope(t as f32, leaf)) - 1.) * cut;
    let within = |across: f64| {
        let (s, side) = (t as f32, across as f32);
        margin(s, side, &ray_frame(s, side, leaf), leaf)[1] >= 0.
    };
    let leaves = |across: &f64| !(within(*across) && within(-across));
    // Past a lobe's or a tooth's notch the blade may begin again. Pointed lobes
    // lean over so far that one in five lies on the way out.
    let steps = (4. * finest(leaf)).max(OUTWARD).ceil();
    let step = wide / steps;
    let ways = (1..=steps as usize).map(|k| step * k as f64);
    let mut past = ways.clone().find(leaves).unwrap_or(wide);
    let mut held = past - step;
    for _ in 0..8 {
        let middle = 0.5 * (held + past);
        match leaves(&middle) {
            true => past = middle,
            false => held = middle,
        }
    }
    (SEAM * wide).min(0.9 * held)
}
