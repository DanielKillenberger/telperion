//! What packing a tree found out, small enough to keep: how wide its groups of
//! leaves and of twigs are to be drawn. With it the tree grown again is packed
//! for a near view without that search, into the same groups bit for bit.
use telperion_core::steps::{CrownWidths, TwigWidths, TWIG_LEVELS};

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
        if !of.is_finite() {
            return Err(broken());
        }
        if *of != f64::from(age) {
            return Ok(Self::default());
        }
        let (crown, _) = widths.as_chunks();
        let sizes = Some(*sizes as usize).filter(|&n| n as f64 == *sizes && n <= crown.len());
        let crown = &crown[..sizes.ok_or_else(broken)?];
        let twigs = &widths[crown.as_flattened().len()..];
        // The leaves' are logarithms; a twig's are metres and a factor.
        let mut leaves = crown.as_flattened().iter();
        let sound =
            leaves.all(|w| w.exp().is_normal()) && twigs.iter().all(|w| w.is_finite() && *w > 0.0);
        let (twigs, over) = twigs.as_chunks();
        if !sound || !over.is_empty() || ![0, TWIG_LEVELS].contains(&twigs.len()) {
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
        for broken in [&[][..], &[40.0], &[40.0, 1.0, 0.5], &[40.0, -1.0]] {
            assert!(GroupWidths::of(broken, 40).is_err(), "{broken:?}");
        }
        for log in [1000.0, -1000.0, f64::NAN] {
            let kept = [vec![40.0, 1.0], vec![log; 10]].concat();
            assert!(GroupWidths::of(&kept, 40).is_err(), "{log}");
        }
        let twigs = |of: f64, wide: f64, sizes| {
            let kept = [vec![of, 0.0], [0.01, wide].repeat(sizes)].concat();
            GroupWidths::of(&kept, 40)
        };
        assert!(twigs(40.0, 1.5, TWIG_LEVELS).is_ok());
        for (of, wide, sizes) in [
            (40.0, 0.0, TWIG_LEVELS),
            (40.0, f64::NAN, TWIG_LEVELS),
            (40.0, 1.5, TWIG_LEVELS + 1),
            (f64::NAN, 1.5, TWIG_LEVELS),
        ] {
            assert!(twigs(of, wide, sizes).is_err(), "{of} {wide} {sizes}");
        }
    }
}
