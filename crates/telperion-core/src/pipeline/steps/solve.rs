//! How wide the pieces of a step are to be drawn for it to show what the tree
//! does: solved by trying, since they hide one another.
use super::cover::{Cover, BANDS};
use crate::math::Transcendental;

/// The most tries for the widths of a crown, and the share of its samples that
/// may still be off: height by height, and in all.
const TRIES: usize = 5;
const CLOSE_ENOUGH: [f64; 2] = [0.03, 0.003];
/// What a crown's cover gains by a width, as a power of it.
const GAIN: f64 = 0.75;

/// The width at which `draw` over `under` covers `area` samples. Wider pieces
/// cover more, though ever less than in step, so each try leads to the next,
/// the first of them at `from`.
pub(super) fn solved(area: f64, under: &Cover, from: f64, draw: &dyn Fn(f64, &mut Cover)) -> f64 {
    let held = under.area();
    let wanted = (area - held).max(1.0).ln_fixed();
    let (mut wide, mut gain) = (from.ln_fixed(), 0.7);
    let mut last: Option<(f64, f64)> = None;
    for _ in 0..8 {
        let mut cover = under.clone();
        draw(wide.exp_fixed(), &mut cover);
        let added = (cover.area() - held).max(1.0).ln_fixed();
        if let Some((w, a)) = last.filter(|(w, _)| (wide - w).abs() > 1e-6) {
            gain = ((added - a) / (wide - w)).clamp(0.3, 1.5);
        }
        last = Some((wide, added));
        if (wanted - added).abs() < 2e-3 {
            break;
        }
        // Where nothing is missing the pieces shrink, but never to nothing.
        wide = (wide + (wanted - added) / gain).clamp(-3.0, 3.0);
    }
    wide.exp_fixed()
}

/// A width at each height of a crown, from one to the next without a step.
#[derive(Clone, Copy)]
pub(super) struct Tapered(pub(super) [f64; BANDS]);

impl Tapered {
    /// The same width all the way up.
    pub(super) fn even(wide: f64) -> Self {
        Self([wide.ln_fixed(); BANDS])
    }

    /// The width at so many bands from the middle of the lowest.
    pub(super) fn at(&self, band: f64) -> f64 {
        let band = band.clamp(0.0, (BANDS - 1) as f64);
        let low = (band as usize).min(BANDS - 2);
        let [a, b] = [self.0[low], self.0[low + 1]];
        (a + (b - a) * (band - low as f64)).exp_fixed()
    }
}

/// The widths at which what `draw` draws covers the samples `wanted` at every
/// height: one for the whole crown would leave a slim middle bare and make up
/// for it at the tip. The search begins at `from`.
pub(super) fn tapered(
    wanted: [f64; BANDS],
    empty: &Cover,
    from: Tapered,
    draw: &dyn Fn(&Tapered, &mut Cover),
) -> Tapered {
    let mut wide = from;
    let whole = wanted.iter().sum::<f64>().max(1.0);
    // A band of few samples hardly pulls.
    let few = 0.05 * whole / BANDS as f64;
    for _ in 0..TRIES {
        let mut cover = empty.clone();
        draw(&wide, &mut cover);
        let got = cover.bands();
        let off: f64 = wanted.iter().zip(&got).map(|(w, g)| (w - g).abs()).sum();
        let all = got.iter().sum::<f64>().max(1.0);
        if off < CLOSE_ENOUGH[0] * whole {
            if (all - whole).abs() < CLOSE_ENOUGH[1] * whole {
                break;
            }
            let short = (whole / all).ln_fixed() / GAIN;
            wide.0.iter_mut().for_each(|wide| *wide += short);
            continue;
        }
        for (wide, (w, g)) in wide.0.iter_mut().zip(wanted.iter().zip(&got)) {
            let short = ((w + few) / (g + few)).ln_fixed() / GAIN;
            // Where nothing is missing the pieces shrink, but never to nothing.
            *wide = (*wide + short).clamp(-3.0, 3.0);
        }
    }
    wide
}

/// The widths of the twigs and of the leaves, and what is known of them.
pub(super) struct Widths {
    pub(super) at: [f64; 2],
    /// How each width answers what is short of each.
    answers: [[f64; 2]; 2],
    /// How close to what is wanted will do, of each.
    close: [f64; 2],
}

impl Widths {
    /// To be tried first `at` these widths, as most trees answer.
    pub(super) fn new(at: [f64; 2], close: [f64; 2]) -> Self {
        let answers = [[1.0, 1.4], [2.3, 0.0]];
        Self { at, answers, close }
    }

    /// Finds those at which `shown` is `wanted`: the area covered, and the wood
    /// seen in it.
    pub(super) fn solve(&mut self, wanted: [f64; 2], shown: &dyn Fn([f64; 2]) -> [f64; 2]) {
        let mut at = self.at.map(f64::ln_fixed);
        let by = &mut self.answers;
        let mut last: Option<[[f64; 2]; 2]> = None;
        for _ in 0..8 {
            let got = shown(at.map(f64::exp_fixed));
            let short = [0, 1].map(|k| (wanted[k].max(1.0) / got[k].max(1.0)).ln_fixed());
            if short[0].abs() < self.close[0] && short[1].abs() < self.close[1] {
                break;
            }
            if let Some([moved, before]) = last {
                // Broyden's step: the least change of `by` that fits the last try.
                let gone = [before[0] - short[0], before[1] - short[1]];
                let said = by.map(|b| b[0] * gone[0] + b[1] * gone[1]);
                let back = [0, 1].map(|k| moved[0] * by[0][k] + moved[1] * by[1][k]);
                let scale = moved[0] * said[0] + moved[1] * said[1];
                if scale.abs() > 1e-9 {
                    for i in 0..2 {
                        for k in 0..2 {
                            by[i][k] += (moved[i] - said[i]) * back[k] / scale;
                        }
                    }
                }
            }
            let to = [0, 1].map(|i| {
                let step: f64 = by[i][0] * short[0] + by[i][1] * short[1];
                (at[i] + step.clamp(-1.0, 1.0)).clamp(-3.0, 3.0)
            });
            last = Some([[to[0] - at[0], to[1] - at[1]], short]);
            at = to;
        }
        self.at = at.map(f64::exp_fixed);
    }
}
