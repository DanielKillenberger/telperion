//! What packing a tree found out, small enough to keep: how wide its groups of
//! leaves and of twigs are to be drawn. With it the tree grown again is packed
//! for a near view without that search, into the same groups bit for bit.
use telperion_core::steps::{CrownWidths, TwigWidths};

use crate::device::{RenderError, Result};

/// The widths of one tree as it stood at one age.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct GroupWidths {
    pub(crate) crown: Vec<CrownWidths>,
    pub(crate) twigs: Vec<TwigWidths>,
}

impl GroupWidths {
    /// As a page keeps them: the age and how many sizes of leaves there are,
    /// then the widths.
    pub(crate) fn kept(&self, age: u32) -> Vec<f64> {
        let head = [f64::from(age), self.crown.len() as f64];
        let crown = self.crown.iter().flatten();
        let all = crown.chain(self.twigs.iter().flatten());
        head.iter().chain(all).copied().collect()
    }

    /// Those `kept` for a tree of `age`: none if they are of another age, when
    /// they are searched for as if none were kept.
    pub(crate) fn of(kept: &[f64], age: u32) -> Result<Self> {
        let broken = || RenderError::InvalidInput("kept widths of a tree".into());
        let [of, sizes, widths @ ..] = kept else {
            return Err(broken());
        };
        if *of != f64::from(age) {
            return Ok(Self::default());
        }
        let (crown, _) = widths.as_chunks();
        let sizes = Some(*sizes as usize).filter(|&n| n as f64 == *sizes && n <= crown.len());
        let crown = &crown[..sizes.ok_or_else(broken)?];
        let (twigs, over) = widths[crown.as_flattened().len()..].as_chunks();
        if !over.is_empty() || widths.iter().any(|w| !w.is_finite()) {
            return Err(broken());
        }
        Ok(Self {
            crown: crown.to_vec(),
            twigs: twigs.to_vec(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_are_kept_whole_and_read_for_their_own_age_only() {
        for (sizes, twigs) in [(4, 5), (3, 0), (0, 5), (0, 0)] {
            let widths = GroupWidths {
                crown: vec![[0.5; 10]; sizes],
                twigs: vec![[0.01, 1.5]; twigs],
            };
            let kept = widths.kept(40);
            assert_eq!(kept.len(), 2 + 10 * sizes + 2 * twigs);
            assert_eq!(GroupWidths::of(&kept, 40).unwrap(), widths);
            assert_eq!(GroupWidths::of(&kept, 41).unwrap(), Default::default());
        }
        let nan = [40.0, 0.0, f64::NAN, 1.0];
        for broken in [&[][..], &[40.0], &[40.0, 1.0, 0.5], &[40.0, -1.0], &nan] {
            assert!(GroupWidths::of(broken, 40).is_err(), "{broken:?}");
        }
    }
}
