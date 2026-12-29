//! The petals of a double flower past its first ring: stamens that have grown
//! into petals (`/bloom/petalody`). Each stands a little further in than the
//! last, is nearer a stamen still in length and width, and more upright.
use super::{cover, petal, BloomParams, Cut, Element, ElementParams};
use std::f64::consts::TAU;

/// How much nearer a stamen each ring is than the ring round it: in length,
/// in width and in how little it opens.
const INWARD: f64 = 0.17;
/// How far each ring is turned from the ring round it, in petals.
const TURN: f64 = 0.38;
/// By how often a fruit's skin is halved: the petal's level each of these is
/// drawn at, and whether it is a far one.
const DRAWN: [(usize, bool); 4] = [(4, false), (3, false), (1, true), (0, true)];
/// The most petals a far level draws, as many as a single flower may have.
/// The ones it draws are made to hide the sky all of them do.
const FAR: usize = 12;

/// Appends the petals to `e` and returns their triangles at each of `DRAWN`.
pub(super) fn append(p: &BloomParams, blade: &ElementParams, e: &mut Element) -> [Vec<u32>; 4] {
    let mut drawn: [Vec<u32>; 4] = Default::default();
    let count = p.petalody * p.stamens;
    if count <= 0. {
        return drawn;
    }
    let petal = petal::sheet(blade, p.petal_notch);
    let ring = p.petals.ceil() as usize;
    let all = count.ceil() as usize;
    let far = all.div_ceil(FAR.saturating_sub(ring).max(1));
    for i in 0..all {
        let inward = (i + 1) as f64 / ring as f64;
        let share = 1. / (1. + INWARD * inward);
        let of = |petal: f64, stamen: f64| {
            let least = (stamen / petal).min(1.);
            least + (1. - least) * share
        };
        let long = of(p.petal_length, p.stamen_length);
        let wide = of(p.petal_width, p.stamen_width) / long;
        let size = long * (count - i as f64).min(1.);
        let turn = TAU * ((i % ring) as f64 + TURN * (i / ring + 1) as f64) / ring as f64;
        let first = petal.lay(e, turn, p.open * share, (wide, size));
        for (out, (level, distant)) in drawn.iter_mut().zip(DRAWN) {
            if !distant || (ring < FAR && i % far == 0) {
                out.extend(petal.levels[level].petals.iter().map(|k| first + k));
            }
        }
    }
    drawn
}

/// How far a level of the flower stands off the `whole` of it, the inner
/// petals it leaves out with it.
pub(super) fn off(e: &Element, double: &[Vec<u32>; 4], cut: &Cut, whole: &[u32]) -> f64 {
    match cut.deviation > 0. && !double[0].is_empty() {
        true => cut.deviation.max(cover::off(e, &cut.petals, whole)),
        false => cut.deviation,
    }
}
