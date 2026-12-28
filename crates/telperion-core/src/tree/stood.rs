//! What a tree was before it was cut, as far as the wood a cut leaves is laid
//! out by it. A flare, a root plate and a trunk's coat are shares of the tree
//! that made them; a stump keeps those of the tree that stood there.

use std::ops::Deref;
use std::sync::Arc;

/// What a tree holds of the tree that stood before its cuts: nothing where
/// none was made, which reads as all zero.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Before(Option<Arc<Stood>>);

impl Before {
    pub(crate) fn a_cut(&self) -> Option<&Stood> {
        self.0.as_deref()
    }
}

impl From<Stood> for Before {
    fn from(stood: Stood) -> Self {
        Self(Some(Arc::new(stood)))
    }
}

impl Deref for Before {
    type Target = Stood;

    fn deref(&self) -> &Stood {
        const NEVER: &Stood = &Stood {
            height: 0.0,
            stem: 0.0,
            volume: 0.0,
            crown: 0.0,
            coats: Vec::new(),
            year: 0,
        };
        self.a_cut().unwrap_or(NEVER)
    }
}

/// The tree that stood before the cuts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stood {
    /// Its highest wood as it was drawn, in metres.
    pub height: f64,
    /// The top of its stem in the grower's metres, which an establishing
    /// rosette's stem widens by. Zero where it stood none.
    pub stem: f64,
    /// The volume of its wood, m³, which paid for its roots.
    pub volume: f64,
    /// Half its breadth from above, the wider way, in metres.
    pub crown: f64,
    pub coats: Vec<Coat>,
    /// The year of its last cut. Until it grows again it only gets less.
    pub year: u32,
}

/// The stem a coat of leaf bases and fibre was laid down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coat {
    /// The stem's own key (`foliage::stem_node`).
    pub stem: u32,
    /// Its length from apex to foot, and its radius half-way, in metres.
    pub run: f64,
    pub girth: f64,
    /// The way its apex pointed, which its spiral is turned about.
    pub axis: [f64; 3],
}

impl Coat {
    pub(crate) fn pointed(&self) -> crate::math::Vec3 {
        let [x, y, z] = self.axis;
        crate::math::Vec3::new(x, y, z)
    }
}

impl Stood {
    /// The larger of the two in everything: a tree grown on since its last
    /// cut may stand taller than it did.
    pub(crate) fn and(mut self, other: &Self) -> Self {
        self.height = self.height.max(other.height);
        self.stem = self.stem.max(other.stem);
        self.volume = self.volume.max(other.volume);
        self.crown = self.crown.max(other.crown);
        for coat in &other.coats {
            match self.coats.iter_mut().find(|own| own.stem == coat.stem) {
                Some(own) if own.run >= coat.run => {}
                Some(own) => *own = *coat,
                None => self.coats.push(*coat),
            }
        }
        self
    }
}
