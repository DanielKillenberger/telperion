//! How the twigs a cut ends were drawn where it goes through them. A twig is
//! laid from its limb's key at every drawing, and thick wood swells at its foot
//! and bends by what goes on past the saw, so an end that is laid again would be
//! thinner than it was. A sawn limb is asked the same way (`whole`).
use super::arena::Arena;
use super::convert::{to_yup, to_zup, LimbWood};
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

/// What the region leaves of each twig it ends, by its run: how that was drawn,
/// asked of the tree as it was shown, before any of it goes.
pub(super) fn drawn(
    arena: &Arena,
    leaves: &Leaves,
    (limbs, placed, stood): (&LimbWood, &Placed, &Before),
    (region, outline): (&Solid, &dyn Outline),
    made: (u32, &CutTool, Grain),
) -> Result<BTreeMap<u64, Stroke>> {
    let mut near = within_reach(arena, limbs, placed, region, leaves.traits);
    for (i, near) in near.iter_mut().enumerate() {
        // A limb all in the cut goes with all its twigs.
        let on = limbs.spans[i].as_ref().map(|s| [s.p0, s.pm, s.p1]);
        let within = |p| region.contains(placed.place(i, p));
        *near &= !on.is_some_and(|on| on.into_iter().all(within));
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
) -> Result<BTreeMap<u64, Stroke>> {
    let place = |end: &End| {
        let (node, share) = end.at?;
        let on = &tree.nodes[node as usize];
        let below = &tree.nodes[on.parent? as usize];
        let foot = on.start_radius;
        let stroke = planes[end.saw as usize];
        let place = CutPlace {
            node,
            share,
            wood: below.position.lerp(on.position, share),
            normal: to_yup(stroke.plane.0),
        };
        let radius = foot + (on.radius - foot) * share;
        Some(((end.run, radius, stroke), place))
    };
    let (known, places): (Vec<_>, Vec<_>) = ends.iter().filter_map(place).unzip();
    let seen = outline.seen(tree, &places)?;
    let mut out = BTreeMap::new();
    for (((run, radius, stroke), place), seen) in known.into_iter().zip(&places).zip(seen) {
        // By the corner of a region the drawn twig may go in through another
        // side than its wood.
        let side = seen.plane.map(|p| (to_zup(p.normal), p.offset));
        let plane = side.unwrap_or(stroke.plane);
        let aside = seen.middle - place.wood;
        let off = aside.length() + (seen.radius - radius).abs();
        if off < PLAIN_M && plane == stroke.plane {
            continue;
        }
        let drawn = Drawn {
            girth: seen.radius / radius,
            aside: [aside.x, aside.y, aside.z],
        };
        let stroke = Stroke {
            plane,
            drawn,
            ..stroke
        };
        out.insert(run, stroke);
    }
    Ok(out)
}
