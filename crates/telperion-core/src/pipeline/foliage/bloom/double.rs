//! The petals of a double flower past its first ring: stamens that have grown
//! into petals (`/bloom/petalody`). Each stands a little further in than the
//! last, is nearer a stamen still in length and width, and more upright.
use super::{cover, petal, scales, BloomParams, Cut, Element, ElementParams};
use std::f64::consts::PI;

/// How much nearer a stamen each ring is than the ring round it: in length,
/// in width and in how little it opens.
const INWARD: f64 = 0.17;
/// By how often a fruit's skin is halved: the petal's level each of these is
/// drawn at, and whether a few petals stand for all of them there. An inner
/// petal is half hidden, so its finest is one the outer ones have from afar.
const DRAWN: [(usize, bool); 4] = [(3, false), (3, false), (1, true), (0, true)];
/// How many petals a flower with inner ones draws from afar: with the part of
/// one that either ring may end on, no more than a single flower may have.
/// A cone draws ten scales whatever its flower's petals.
/// The ones it draws are made to hide the sky all of them do.
const FAR: f64 = 11.;

/// How far up a scale of a cone the others hide it. From afar one stands for
/// many and shows all its length, in the colour of what they show.
const SHOWN: f32 = 0.6;
/// How far such a one opens, for the others: few long scales wide open are a
/// disc, and many a cone.
const FEWER: f64 = 0.35;

/// The part of a petal too small to have an area, which is left out: a
/// thousandth of a micrometre of the longest.
const TRACE: f64 = 1e-9;

/// Appends the petals to `e` and returns their triangles at each of `DRAWN`.
pub(super) fn append(p: &BloomParams, blade: &ElementParams, e: &mut Element) -> [Vec<u32>; 4] {
    let mut drawn: [Vec<u32>; 4] = Default::default();
    let count = p.petalody * p.stamens;
    if count <= 0. {
        return drawn;
    }
    let petal = petal::sheet(blade, p.petal_notch);
    let scale = petal::triangles(petal::SCALE);
    // A cone's scales outlast its petals, however many those were.
    let few = count.min((FAR - p.petals).max((FAR - 1.) * scales::kept(p)));
    // A golden angle apart, any number of petals stands round the whole
    // flower. They wind inward without a step, so one may stand between two.
    let golden = PI * (3. - 5f64.sqrt());
    for (distant, drawn_of) in [(false, count), (true, few)] {
        for i in 0..(drawn_of - TRACE).ceil() as usize {
            // The share first: a trace of a scale stands for all of them.
            let at = match distant {
                true => i as f64 / few * count,
                false => i as f64,
            };
            let share = 1. / (1. + INWARD * (at + 1.) / p.petals);
            let of = |petal: f64, stamen: f64| {
                let least = (stamen / petal).min(1.);
                least + (1. - least) * share
            };
            let long = of(p.petal_length, p.stamen_length);
            let wide = of(p.petal_width, p.stamen_width);
            let mut stand = scales::stand(p, (at, count), [long, wide, p.open * share]);
            if distant {
                stand.stiffen(FEWER);
            }
            let part = (drawn_of - i as f64).min(1.);
            let size = stand.long * part;
            let turn = PI / p.petals + golden * i as f64;
            let first = petal.lay(e, turn, stand.open, (stand.wide / stand.long, size));
            scales::hang(p, e, first, (turn, part), (&stand, &petal.positions));
            if distant && p.scaled() {
                let along = e.coords[2 * first as usize..].iter_mut().step_by(2);
                along.for_each(|v| *v += (SHOWN - *v * SHOWN) * p.persistence.min(1.) as f32);
            }
            for (k, (level, far)) in DRAWN.into_iter().enumerate() {
                if far == distant {
                    let whole = k == 0 && p.scaled();
                    let of = if whole {
                        &scale
                    } else {
                        &petal.levels[level].petals
                    };
                    drawn[k].extend(of.iter().map(|k| first + k));
                }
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
