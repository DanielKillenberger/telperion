//! The tree as it stood before a cut, which says how each limb was drawn where
//! the cut went through it. A freed limb springs and may meet the cut again:
//! that end too is read here, where the limb was whole.
use super::arena::Arena;
use super::convert::{to_yup, LimbWood};
use super::rings::Outline;
use super::rng::V3;
use super::setting::Placed;
use super::traits::Traits;
use crate::tree::{Before, BudFate, CutPlace, Drawn, SawPlane, Tree};
use crate::Result;
use std::collections::BTreeMap;

/// An end a cut leaves: the segment's key, the share of its drawn chord that
/// stays, and the way the face looks.
pub(super) type End = (u64, f64, V3);

pub(super) struct Whole<'a> {
    limbs: LimbWood,
    placed: Placed<'a>,
    /// The limbs where they are drawn.
    tree: Tree,
    /// Each segment's place in `limbs`, by its key.
    at: BTreeMap<u64, usize>,
}

impl<'a> Whole<'a> {
    pub fn of(
        arena: &Arena,
        limbs: &LimbWood,
        placed: &Placed<'a>,
        stood: &Before,
        by: (u32, &Traits),
    ) -> Result<Self> {
        let keys = arena.segs.iter().enumerate();
        Ok(Self {
            tree: limbs.settled(arena, by, placed.setting(), stood)?,
            limbs: limbs.clone(),
            placed: placed.clone(),
            at: keys.map(|(i, s)| (s.key, i)).collect(),
        })
    }

    /// How each of `ends` was drawn, beside the wood it had there. An end that
    /// was not drawn has none.
    pub fn shown(&self, ends: &[Option<End>], outline: Outline) -> Result<Vec<Drawn>> {
        let places: Vec<_> = ends.iter().map(|end| self.place((*end)?)).collect();
        let known: Vec<_> = places.iter().copied().flatten().collect();
        let mut drawn = outline(&self.tree, &known)?.into_iter();
        let mut beside = |place: &CutPlace| {
            let (middle, radius) = drawn.next().expect("one for each place");
            let aside = middle - place.wood;
            Drawn {
                girth: radius / self.radius(place),
                aside: [aside.x, aside.y, aside.z],
            }
        };
        let each = places.iter().map(|place| place.as_ref());
        Ok(each
            .map(|place| place.map_or(Drawn::default(), &mut beside))
            .collect())
    }

    fn place(&self, (key, share, normal): End) -> Option<CutPlace> {
        let i = *self.at.get(&key)?;
        let span = self.limbs.spans[i].as_ref()?;
        let at = std::array::from_fn(|k| span.p0[k] + (span.p1[k] - span.p0[k]) * share);
        let wood = to_yup(self.placed.place(i, at));
        let (node, share) = self.limbs.along(i, share)?;
        let normal = to_yup(normal);
        let offset = normal.dot(wood);
        let plane = SawPlane { normal, offset };
        Some(CutPlace {
            node,
            share,
            wood,
            plane,
        })
    }

    /// The wood's own radius at a place.
    fn radius(&self, place: &CutPlace) -> f64 {
        let on = &self.tree.nodes[place.node as usize];
        let below = &self.tree.nodes[on.parent.unwrap_or(place.node) as usize];
        // A side limb starts as wide as itself, not as its bearer.
        let side = on.shoot.bud_fate == BudFate::Lateral;
        let from = if side { on.radius } else { below.radius };
        from + (on.radius - from) * place.share
    }
}
