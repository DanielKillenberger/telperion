//! A frond is made rolled up, its tip inmost, and unrolls from its foot
//! (`frondUnrolling`). What is still rolled has not lengthened yet and its
//! leaflets have not opened, so a young frond is a small coil on the stalk
//! it has already put out.
use super::{middle, CanopyParams, SHARE, STEPS};
use std::f64::consts::TAU;

/// The size of what is still rolled, stalk and leaflets, over an open one's.
const FURLED: f64 = 0.3;
/// The turns a whole frond is rolled in, each lying on the one inside it.
const COILS: f64 = 2.5;
/// The share of the stalk that is opening at once.
const OPENING: f64 = 0.35;

/// How far a frond has unrolled: the share of its unrolling behind it.
#[derive(Debug, Clone, Copy)]
pub(super) struct Furl(f64);

impl Furl {
    /// A frond that emerged `age` of its life ago; none once it is open.
    pub(super) fn of(p: &CanopyParams, age: f64) -> Option<Self> {
        (age < p.frond_unrolling).then(|| Self(age / p.frond_unrolling))
    }

    /// How far share `t` of the stalk has opened.
    fn opened(self, t: f64) -> f64 {
        let x = ((self.0 * (1. + OPENING) - t) / OPENING).clamp(0., 1.);
        x * x * (3. - 2. * x)
    }

    /// How far share `t` is still rolled.
    pub(super) fn rolled(self, t: f64) -> f64 {
        1. - self.opened(t)
    }

    /// The size of what stands at `t` over what it will have: a piece of the
    /// stalk and the leaflets on it.
    pub(super) fn size(self, t: f64) -> f64 {
        FURLED + (1. - FURLED) * self.opened(t)
    }

    /// What each piece turns by in the coil, toward the blade's upper side.
    /// Turns that lie on each other hold a length that grows as the square
    /// of the angle, so the angle is the root of what is rolled past.
    pub(super) fn coil(self) -> [f64; STEPS] {
        let (mut past, mut turned, mut coil) = (0., 0., [0.; STEPS]);
        for i in (0..STEPS).rev() {
            past += self.rolled(middle(i)) * SHARE;
            // The inmost turn is a piece wide, not a point.
            let angle = TAU * COILS * ((past + SHARE).sqrt() - SHARE.sqrt());
            coil[i] = angle - turned;
            turned = angle;
        }
        coil
    }
}
