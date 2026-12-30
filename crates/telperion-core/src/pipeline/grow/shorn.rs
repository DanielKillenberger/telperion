//! How the twigs a cut ends were drawn where it goes through them. A twig is
//! laid from its limb's key at every drawing, and thick wood swells at its foot
//! and bends by what goes on past the saw, so an end that is laid again would be
//! thinner than it was. A sawn limb is asked the same way (`whole`).
use super::arena::Arena;
use super::convert::{to_yup, LimbWood};
use super::rings::Outline;
use super::setting::Placed;
use super::solid::Solid;
use super::trim::{within_reach, Shears, Stroke, TwigEnd};
use super::unfolded::Leaves;
use crate::math::sort_by;
use crate::tree::{Before, CutPlace, CutTool, Drawn, Grain, Tree};
use crate::Result;
use std::collections::BTreeMap;

/// An end the twig `run` gets, that many metres from its foot. Laid whole again
/// the twig says where that is: the node it is on the way to, and the share of
/// that way.
pub(super) struct End {
    run: u64,
    length: f64,
    saw: u32,
    at: Option<(u32, f64)>,
}

/// Notes that the twig `run` goes on to `node`, `step` metres on from `walked`.
/// `ends` are in the order of their runs.
pub(super) fn pass(ends: &mut [End], run: u64, node: u32, [walked, step]: [f64; 2]) {
    let Ok(at) = ends.binary_search_by_key(&run, |end| end.run) else {
        return;
    };
    let share = (ends[at].length - walked) / step;
    if ends[at].at.is_none() && share <= 1.0 {
        ends[at].at = Some((node, share));
    }
}

/// How each twig that `region` ends was drawn there, by its run: asked of the
/// tree as it was shown, before any of it goes.
pub(super) fn drawn(
    arena: &Arena,
    leaves: &Leaves,
    (limbs, placed, stood): (&LimbWood, &Placed, &Before),
    (region, outline): (&Solid, &dyn Outline),
    made: (u32, &CutTool, Grain),
) -> Result<BTreeMap<u64, Drawn>> {
    let mut near = within_reach(arena, limbs, placed, region, leaves.traits);
    for (i, near) in near.iter_mut().enumerate() {
        // A limb whose foot is in the cut goes with all its twigs.
        let foot = limbs.spans[i].as_ref().map(|s| placed.place(i, s.p0));
        *near &= !foot.is_some_and(|foot| region.contains(foot));
    }
    let (mut found, mut planes) = (Vec::new(), Vec::new());
    let shears = Shears {
        region: Some(region),
        placed,
        limbs: &near,
        found: &mut found,
        chords: &mut Vec::new(),
        planes: &mut planes,
        made,
        whole: &mut [],
    };
    leaves.lay(arena, limbs, shears, &mut limbs.tree.clone())?;
    if found.is_empty() {
        return Ok(BTreeMap::new());
    }
    let mut met = vec![false; near.len()];
    found.iter().for_each(|end| met[end.seg as usize] = true);
    let end = |end: &TwigEnd| End {
        run: end.run,
        length: end.length.into(),
        saw: end.saw,
        at: None,
    };
    let mut ends: Vec<_> = found.iter().map(end).collect();
    sort_by(&mut ends, |a, b| a.run.cmp(&b.run));
    let mut whole = limbs.clone();
    let shears = Shears {
        region: None,
        placed,
        limbs: &met,
        found: &mut Vec::new(),
        chords: &mut Vec::new(),
        planes: &mut Vec::new(),
        made,
        whole: &mut ends,
    };
    whole.tree.carried = leaves.lay(arena, limbs, shears, &mut whole.tree)?;
    let tree = whole.settled(arena, (made.0, leaves.traits), placed.setting(), stood)?;
    beside(&tree, &ends, &planes, outline)
}

/// What an end is drawn off its wood without a record of it, in metres.
const PLAIN_M: f64 = 1e-6;

/// How `tree` is drawn at `ends`, beside the wood it has there: those where the
/// two differ, which are the ends near a foot.
fn beside(
    tree: &Tree,
    ends: &[End],
    planes: &[Stroke],
    outline: &dyn Outline,
) -> Result<BTreeMap<u64, Drawn>> {
    let place = |end: &End| {
        let (node, share) = end.at?;
        let on = &tree.nodes[node as usize];
        let below = &tree.nodes[on.parent? as usize];
        let foot = on.start_radius;
        let place = CutPlace {
            node,
            share,
            wood: below.position.lerp(on.position, share),
            normal: to_yup(planes[end.saw as usize].plane.0),
        };
        Some((end.run, place, foot + (on.radius - foot) * share))
    };
    let known: Vec<_> = ends.iter().filter_map(place).collect();
    let places: Vec<_> = known.iter().map(|k| k.1).collect();
    let seen = outline.seen(tree, &places)?;
    let each = known
        .iter()
        .zip(seen)
        .filter_map(|((run, place, radius), seen)| {
            let aside = seen.middle - place.wood;
            if aside.length() + (seen.radius - radius).abs() < PLAIN_M {
                return None;
            }
            let drawn = Drawn {
                girth: seen.radius / radius,
                aside: [aside.x, aside.y, aside.z],
            };
            Some((*run, drawn))
        });
    Ok(each.collect())
}
