use super::{reserved, Result};
use crate::math::Transcendental;

pub(super) struct Angular {
    pub angle: f64,
    pub cos: f64,
    pub sin: f64,
}

/// The points round a ring of every count a run may be cut with, three to
/// the surface's own (`build::sides`), each made once a sweep.
pub(super) struct Rounds {
    rounds: Vec<Vec<Angular>>,
}
impl Rounds {
    /// The rounds through `cap` sides, and through three below it: a ring
    /// is never cut with fewer (`build::sides`; fn-351 review).
    pub(super) fn new(cap: usize) -> Result<Self> {
        let cap = cap.max(3);
        let mut rounds = reserved(cap + 1)?;
        for n in 0..=cap {
            rounds.push(if n < 3 { Vec::new() } else { samples(n)? });
        }
        Ok(Self { rounds })
    }

    /// The points round a ring of `n` sides.
    pub(super) fn of(&self, n: usize) -> &[Angular] {
        &self.rounds[n]
    }

    /// The most sides a ring is cut with.
    pub(super) fn cap(&self) -> usize {
        self.rounds.len() - 1
    }

    /// The bytes the rounds hold.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub(super) fn bytes(&self) -> usize {
        self.rounds.iter().map(|r| size_of_val(&r[..])).sum()
    }
}

pub(super) fn samples(segments: usize) -> Result<Vec<Angular>> {
    let mut out = reserved(segments)?;
    for k in 0..segments {
        let angle = k as f64 / segments as f64 * std::f64::consts::TAU;
        out.push(Angular {
            angle,
            cos: angle.cos_fixed(),
            sin: angle.sin_fixed(),
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cap under three holds the three sides `build::sides` never cuts
    /// below, and reports them as its most (fn-351 review).
    #[test]
    fn a_cap_under_three_holds_three_sides() {
        for cap in 0..3 {
            let rounds = Rounds::new(cap).unwrap();
            let sides = crate::pipeline::surface::build::sides(1.0, false, rounds.cap());
            assert_eq!((rounds.cap(), sides), (3, 3), "cap {cap}");
            assert_eq!(rounds.of(sides).len(), 3, "cap {cap}");
        }
    }
}
