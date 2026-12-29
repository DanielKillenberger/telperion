//! The tree as it stood before a cut, which says how each limb was drawn where
//! the cut went through it. A later pass of the cut may end a limb too: that
//! end is read here as well, where the limb was whole.
use super::arena::Arena;
use super::convert::{to_yup, to_zup, LimbWood};
use super::rings::Outline;
use super::rng::V3;
use super::setting::Placed;
use super::unfolded::Leaves;
use crate::pipeline::SLIVER_M;
use crate::tree::{Before, BudFate, CutPlace, Drawn, Tree};
use crate::Result;
use std::collections::BTreeMap;

/// An end a cut leaves: the segment's key, the share of its drawn chord that
/// stays, and the way the face looks.
pub(super) type End = (u64, f64, V3);

/// A saw's plane: its normal, into the wood it takes, and its distance.
type Plane = (V3, f64);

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
        leaves: &Leaves,
        met: &dyn Fn(usize) -> bool,
        age: u32,
    ) -> Result<Self> {
        let keys = arena.segs.iter().enumerate();
        let mut tree = limbs.settled(arena, (age, leaves.traits), placed.setting(), stood)?;
        tree.bearing = leaves.joints(arena, limbs, placed, met, age)?;
        Ok(Self {
            tree,
            limbs: limbs.clone(),
            placed: placed.clone(),
            at: keys.map(|(i, s)| (s.key, i)).collect(),
        })
    }

    /// Where each segment is first inside the cut by the line its limb is drawn
    /// through, as a share of its drawn chord. Only the limbs through `near`
    /// are asked. None of a tree that is not drawn.
    pub fn entered(
        &self,
        near: &dyn Fn(usize) -> bool,
        outline: &dyn Outline,
    ) -> Result<Option<Vec<Option<f64>>>> {
        let limbs = &self.limbs;
        let drawn = (0..limbs.spans.len()).filter(|&i| limbs.spans[i].is_some());
        // The line of a segment's foot may go on in a shoot, not to its tip.
        let nodes = drawn
            .clone()
            .filter(|&i| near(i))
            .flat_map(|i| limbs.first[i]..=limbs.tip[i]);
        let Some(into) = outline.entered(&self.tree, &nodes.collect::<Vec<_>>())? else {
            return Ok(None);
        };
        let mut on = vec![None; self.tree.nodes.len()];
        for i in drawn {
            for node in limbs.first[i]..=limbs.tip[i] {
                on[node as usize] = Some(i);
            }
        }
        let mut out = vec![None; limbs.spans.len()];
        for (node, share) in into {
            let Some(i) = on[node as usize] else {
                continue;
            };
            // The line may leave the segment for a shoot, and another go on.
            let at = limbs.chord_share(i, node, share).unwrap_or(1.0);
            let first: &mut Option<f64> = &mut out[i];
            *first = Some(first.map_or(at, |first| first.min(at)));
        }
        Ok(Some(out))
    }

    /// How each of `ends` was drawn, beside the wood it had there, and the face
    /// it was drawn to go in by. An end that was not drawn has neither.
    pub fn shown(
        &self,
        ends: &[Option<End>],
        outline: &dyn Outline,
    ) -> Result<Vec<(Drawn, Option<Plane>)>> {
        let places: Vec<_> = ends.iter().map(|end| self.place((*end)?)).collect();
        let known: Vec<_> = places.iter().flatten().map(|p| p.1).collect();
        let mut drawn = outline.seen(&self.tree, &known)?.into_iter();
        let mut beside = |(i, place): &(usize, CutPlace)| {
            let seen = drawn.next().expect("one for each place");
            let aside = seen.middle - place.wood;
            let drawn = Drawn {
                girth: seen.radius / self.radius(*i, place),
                aside: [aside.x, aside.y, aside.z],
            };
            (drawn, seen.plane.map(|p| (to_zup(p.normal), p.offset)))
        };
        let each = places.iter().map(|place| place.as_ref());
        Ok(each
            .map(|place| place.map_or(Default::default(), &mut beside))
            .collect())
    }

    fn place(&self, (key, share, normal): End) -> Option<(usize, CutPlace)> {
        let i = *self.at.get(&key)?;
        let span = self.limbs.spans[i].as_ref()?;
        let at = std::array::from_fn(|k| span.p0[k] + (span.p1[k] - span.p0[k]) * share);
        let at = self.placed.place(i, at);
        let (node, share) = self.limbs.along(i, share)?;
        let place = CutPlace {
            node,
            share,
            wood: to_yup(at),
            normal: to_yup(normal),
        };
        Some((i, place))
    }

    /// The wood's own radius at a place on segment `i`.
    fn radius(&self, i: usize, place: &CutPlace) -> f64 {
        let on = &self.tree.nodes[place.node as usize];
        let below = &self.tree.nodes[on.parent.unwrap_or(place.node) as usize];
        if on.shoot.bud_fate != BudFate::Lateral {
            return below.radius + (on.radius - below.radius) * place.share;
        }
        // A side limb narrows from its own foot, not from its bearer's middle.
        let foot = self.limbs.spans[i]
            .as_ref()
            .map_or(on.position, |span| to_yup(self.placed.place(i, span.p0)));
        let length = on.position.distance(foot).max(SLIVER_M);
        let left = (on.position.distance(place.wood) / length).min(1.0);
        on.radius + (on.start_radius - on.radius) * left
    }
}
