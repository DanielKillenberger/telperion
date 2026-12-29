//! Where a tree flowers (fn-216, option B): the engine's ages say which of
//! their axes' tips may bear an inflorescence (fn-253), and the conversion keeps one
//! record a node beside the tree, as `sections` is kept. The expansion draws
//! what flowers there. Empty on every tree whose ages bear none.
/// One shoot tip that may bear an inflorescence.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct Bloom {
    /// The node it stands on; its identity keys every draw of it.
    pub node: u32,
    /// The share of its age's tips that flower (`PaState::flowering`).
    pub share: f64,
}

/// The end of one year's wood on a limb, where fruit that stays for years
/// stands: a twig is shed before it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LimbEnd {
    pub node: u32,
    /// The share of such ends that flower in its light.
    pub share: f64,
    pub key: u64,
    /// The year that wood grew, and the last one it may flower in: the limb
    /// went on from it the year after.
    pub born: u32,
    pub last: u32,
}

/// A fruit that stays for years.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stay {
    /// The years since its tree began to flower with it.
    pub age: f64,
    /// The age at which it falls.
    pub falls: f64,
    /// The one before it on the same limb's end: how many years older that is,
    /// and the age at which it falls.
    pub before: Option<[f64; 2]>,
}

impl Stay {
    /// The fruit of a flower that opens `late` in its tree's season: until it
    /// does, the one before.
    pub(crate) fn of(self, late: f64) -> Self {
        match self.before {
            Some([years, falls]) if self.age < late => Self {
                age: self.age + years,
                falls,
                before: None,
            },
            _ => self,
        }
    }
}
