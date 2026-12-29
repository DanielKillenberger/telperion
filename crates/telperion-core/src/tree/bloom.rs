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
}
