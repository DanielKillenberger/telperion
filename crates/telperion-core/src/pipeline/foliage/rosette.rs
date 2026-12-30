//! The apical rosette, and the pinnate grouping that makes one placement a
//! frond.
//!
//! A rosette stands at each stem apex and on vigorous terminal branches
//! where recruited. It bears its fronds on a phyllotactic spiral about that
//! axis. It is a placement source over wood the skeleton
//! already has: no node, no run, every draw keyed by the bearing apex's own
//! identity and the seed, and the apices visited in identity order, so no
//! storage or build order moves a frond. A rosette stands beside whatever
//! wood the canopy's cauline share clothes (fn-277): a palm's share is none.
//!
//! A count of organs walks between two whole numbers by degree: each apex
//! bears the whole fronds and dead fronds either side of the row by its
//! own draw, and each placement the whole leaflets and spines either side
//! of theirs (`telperion_space::organs`), so the expected count is the
//! row's.
//!
//! The frond itself is a grouping at the placement, never a compound element:
//! one placement becomes `leaflet_count` leaflets strung along a rachis,
//! alternating sides, so the element stays one blade and a leaflet stays one
//! instance. That grouping is the placement's, not the rosette's, so every
//! source expands through [`fan`] and a family that states leaflets without a
//! rosette draws compound leaves on the wood it already clothed. Leaflets that
//! stay joined (`leafletJoin`) are the one exception: such a frond is one
//! element, drawn once ([`joined`](super::joined)).
//!
//! Below the living crown a rosette may keep its dead: the skirt continues the
//! same spiral down the stem, each dead frond hung at the skirt's own pitch,
//! lower the longer its stalk has lost its stiffness (`skirtWilt`), and drawn at its share of a living frond's length, and every leaf of it is
//! marked withered so the crown draws it in the dead colour.
//!
//! The rows, their rails and the apices are read with the placement compiled
//! out, so the leaf plan can tell a frond crown from a clothed one; only the
//! placing itself needs the `geometry` feature.
use super::organs::{apex, frond_key, frond_leaflets, placement, vigour};
use super::{
    course::Course,
    crown::{Crown, Split},
    leaflet::{station, Stalk},
    CanopyParams,
};
#[cfg(feature = "geometry")]
use super::{
    station::{matrix, reserve},
    Instances,
};
use crate::rng::Rng;
use crate::{
    math::{sort_by, Transcendental, Vec3},
    tree::Tree,
    Result,
};
#[cfg(feature = "geometry")]
use crate::{support, Error};
use std::f64::consts::PI;

/// The most fronds one rosette bears, and the most leaflets one rachis
/// carries: rails wide enough for any crown a table has asked for.
pub const MAX_FRONDS: u32 = 128;
pub const MAX_LEAFLETS: u32 = 256;

/// One rosette: the apex it crowns, the point it leaves and the axis it
/// stands on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rosette {
    /// The apex node the fronds are borne at.
    pub apex: usize,
    pub at: Vec3,
    pub axis: Vec3,
}

/// Whether this table stands a rosette at all: any fronds.
pub(super) fn bearing(p: &CanopyParams) -> bool {
    p.rosette_fronds > 0.
}

/// Dead fronds each rosette keeps: none unless a table states a count and a
/// length to draw them at.
pub(super) fn skirt(p: &CanopyParams) -> f64 {
    if p.skirt_length > 0. {
        p.skirt_fronds
    } else {
        0.
    }
}

/// Metres below the apex the deepest frond, living or dead, of any apex
/// leaves the axis: the living crown's own depth unless a skirt continues
/// its spacing further, over every living count an apex may draw (either
/// whole beside the row's) and the most dead fronds it keeps.
pub(super) fn deepest(p: &CanopyParams) -> f64 {
    let kept = skirt(p).ceil();
    let living = [p.rosette_fronds.floor(), p.rosette_fronds.ceil()];
    // The skirt's last frond fades a place further down (fn-270 R5b).
    let depth = |fronds: f64| {
        let p = CanopyParams {
            rosette_fronds: fronds,
            ..*p
        };
        p.rosette_depth * ((fronds + kept) / spacing(&p))
    };
    match kept == 0. {
        true => p.rosette_depth,
        false => living
            .into_iter()
            .filter(|&f| f > 0.)
            .map(depth)
            .fold(p.rosette_depth, f64::max),
    }
}

/// Fit a terminal spiral to its arm. Leave a base length below it when
/// boots are retained, so they never disappear as a short arm fills out.
pub(crate) fn branch_fit(p: &CanopyParams, run: f64, share: f64) -> f64 {
    let clearance = if p.leaf_bases > 0. {
        p.leaf_base_length
    } else {
        0.
    };
    let span = deepest(p) + clearance;
    if span > 0. {
        share.min(run / span)
    } else {
        share
    }
}

/// The steps of the living crown's spacing its depth is cut into: one short
/// of its fronds, and one where a lone frond has no spacing of its own.
fn spacing(p: &CanopyParams) -> f64 {
    (p.rosette_fronds - 1.).max(1.)
}

/// Every row on its rail, each refused by its own name.
pub(crate) fn validate(p: &CanopyParams) -> Result<()> {
    crate::catalogue::check(CanopyParams::CHECKS, p, crate::catalogue::Site::Rosette)
}

/// Every stem end, living or not, and every living branch tip, in identity
/// order: where leaf bases hang. Branch tips come from living buds recorded
/// before twig placement. Neither twigs nor clothing are candidates.
pub fn rosettes(tree: &Tree) -> Vec<Rosette> {
    let mut tips = tree.stem_apices();
    if !tree.branch_crowns.is_empty() {
        tips.extend(tree.branch_crowns.iter().map(|c| c.0 as usize));
        let identity = |i: usize| &tree.nodes[i].identity;
        sort_by(&mut tips, |a, b| identity(*a).cmp(identity(*b)));
    }
    tips.into_iter()
        .map(|i| {
            let node = &tree.nodes[i];
            let from = tree.nodes[node.parent.unwrap() as usize].position;
            let along = node.position - from;
            Rosette {
                apex: i,
                at: node.position,
                axis: if along.length_squared() > 1e-18 {
                    along.normalized()
                } else {
                    Vec3::Y
                },
            }
        })
        .collect()
}

/// The apexes that bear a crown, living fronds and skirt: every one that
/// still grows. A dead or cut stem keeps only its leaf bases, which are wood.
pub(super) fn crowns(tree: &Tree) -> Vec<Rosette> {
    let mut all = rosettes(tree);
    all.retain(|rosette| !tree.ended.contains(&(rosette.apex as u32)));
    all
}

#[cfg(feature = "geometry")]
/// Leaves the rosettes place before any cull: every apex's fronds by each
/// one's leaflets.
pub(super) fn count(tree: &Tree, p: &CanopyParams) -> Result<usize> {
    if !bearing(p) {
        return Ok(0);
    }
    let budget = || Error::ResourceLimit("foliage instance budget");
    let mut total = 0usize;
    for rosette in crowns(tree) {
        let stem = stem_node(tree, &rosette);
        let p = apex(p, stem);
        // An apex that draws no living frond stands no rosette.
        if !bearing(&p) {
            continue;
        }
        let crown = Crown::of(tree, &p);
        for serial in crown.serials() {
            let leaves = match super::joined::sheeted(&p) > 0. {
                true => 1,
                false => {
                    let key = frond_key(stem, serial);
                    frond_leaflets(&p, crown.leaflets(serial as f64), key)
                }
            };
            total = total
                .checked_add(leaves)
                .filter(|t| *t <= p.max_instances)
                .ok_or_else(budget)?;
        }
    }
    Ok(total)
}

/// How much faster a dead frond's leaflets fall than a living one's: one that
/// loses a fifth in its life has a tenth left half a life after it.
const DEAD_LOSS: f64 = 24.;

/// How often a dead stalk's stiffness falls to 1/e before it is a rope: at a
/// twenty-thousandth of it nothing is left that could hold a blade up.
const ROPE: f64 = 10.;

/// One frond on a rosette's spiral: where it leaves the axis, the way its
/// rachis heads, the radial it leans out along, the canopy it is drawn at (a
/// dead frond at its share of a living one, an emerging one at its share of
/// its whole size, one made while the crown established at the size and
/// with the leaflets it was made at) and its serial among the fronds its crown has made,
/// which keys its draws.
#[derive(Debug, Clone, Copy)]
pub(super) struct Frond {
    pub(super) serial: i64,
    pub(super) branch_seat: Option<usize>,
    pub(super) at: Vec3,
    pub(super) heading: Vec3,
    pub(super) radial: Vec3,
    pub(super) canopy: CanopyParams,
    /// Its leaflets as strips of one blade while it was made young.
    pub(super) split: Option<Split>,
    pub(super) dead: bool,
    /// How far it is through its life, none at the newest.
    pub(super) age: f64,
    /// How long it has been dead, in lives of a living one.
    pub(super) past: f64,
    /// The share of its life since it emerged: one place on the newest once
    /// it is whole, less while it unfolds (`frondUnrolling`).
    pub(super) emerged: f64,
}

/// Every frond of one rosette, newest first (`slots`), each at its place
/// on the spiral: the fronds made so far (`crown`), the newest at the apex
/// and each older one a place further down for every frond grown above
/// it, by degree as each unfolds, so a new frond grows small at the
/// centre and the crown below it moves out only as it grows (host,
/// fn-270 R5b). The living crown opens from a spike to a skirt: the youngest
/// frond stands at the pitch the row states and the oldest that much
/// further out again. The skirt continues the same spiral and spacing past
/// the oldest living frond, each dead frond hung at the skirt's pitch and
/// drawn at its share of a living frond's length; a frond turns from the
/// one to the other over its last place in the living crown, and fades
/// over the skirt's last. Its turn on the spiral is its serial's, so a
/// frond holds still as the crown grows above it. The placement and the
/// leaf plan both read this.
fn fronds<'t>(
    tree: &'t Tree,
    rosette: &Rosette,
    p: &CanopyParams,
    crown: Crown,
    blade: f64,
) -> impl Iterator<Item = Frond> + 't {
    use crate::pipeline::branching;
    let branch = tree.branch_crown(rosette.apex);
    let scale = branch.map_or(1., |(_, share)| share);
    let path = branch
        .filter(|_| p.rosette_depth > 0.)
        .map(|_| branching::polyline(tree, rosette.apex));
    // Compress the whole spiral together, preserving the order of skirt stations.
    let fit = path.as_ref().map_or(1., |(_, depth)| {
        branch_fit(p, *depth.last().unwrap(), scale)
    });
    let (fronds, steps) = (p.rosette_fronds, spacing(p));
    let oldest = (fronds - 1.).max(0.);
    let total = fronds + skirt(p);
    let (normal, binormal) = spiral(rosette.axis);
    let (rosette, p) = (*rosette, *p);
    let stem = stem_node(tree, &rosette);
    let mut above = 0.0;
    crown.serials().map(move |serial| {
        let unfolded = crown.unfolded(serial as f64);
        let established = crown.established(serial as f64);
        let k = above;
        let vigour = vigour(&p, frond_key(stem, serial));
        above += unfolded;
        let (sin, cos) = (serial as f64 * p.rosette_divergence.to_radians()).sin_cos_fixed();
        let radial = normal * cos + binormal * sin;
        let living = |k: f64| {
            let age = if oldest > 0. {
                k.min(oldest) / oldest
            } else {
                0.
            };
            // A weak frond hangs straight down at most.
            let lean = (p.rosette_pitch + p.rosette_pitch_spread * age).to_radians();
            (
                (lean * (2. - vigour)).min(lean.max(PI)),
                p.rosette_depth * age,
                1.0,
            )
        };
        let dead = |k: f64| {
            (
                p.skirt_pitch.to_radians(),
                p.rosette_depth * (k / steps),
                p.skirt_length,
            )
        };
        // How far it has turned from living to dead over its last living
        // place, and how far it has left the skirt.
        let turned = if skirt(&p) > 0. {
            (k - oldest).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (a, b) = (living(k), dead(k.max(fronds)));
        let mix = |x: f64, y: f64| x + (y - x) * turned;
        let (pitch, depth, length) = (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2));
        // How long it has been dead, and how much less its stalk holds since.
        let past = (k - oldest).max(0.) / oldest.max(1.);
        let gives = if skirt(&p) > 0. { p.skirt_wilt } else { 0. };
        let limp = (gives * past).min(ROPE).exp_fixed();
        let share = unfolded * established * (total - k).clamp(0.0, 1.0) * scale * vigour;
        let canopy = CanopyParams {
            size: p.size * length * share,
            rachis_length: p.rachis_length * length * share,
            spray_flatten: 0.0,
            frond_sag: p.frond_sag * limp,
            ..p
        };
        let (canopy, split) = crown.segments(canopy, &p, serial as f64, blade);
        let (lean, upright) = pitch.sin_cos_fixed();
        let (at, branch_seat) = match &path {
            Some((nodes, depths)) => {
                let (owner, at, ..) = branching::along(tree, nodes, depths, depth * fit);
                (at, Some(owner))
            }
            None => (
                rosette.at - rosette.axis * depth,
                branch.map(|_| rosette.apex),
            ),
        };
        let at = emerged(at, radial, pitch, (&p, super::rachis::girth(&canopy, &p)));
        Frond {
            serial,
            branch_seat,
            at,
            heading: (rosette.axis * upright + radial * lean).normalized(),
            radial,
            canopy,
            split,
            dead: turned >= 0.5,
            age: k.min(oldest) / oldest.max(1.),
            past,
            emerged: (k + unfolded) / fronds,
        }
    })
}

/// How deep in the soil these rows draw a rosette's stem, in metres of the
/// finished tree: none where they stand no rosette.
pub(crate) fn burial(p: &CanopyParams) -> f64 {
    match p.rosette_fronds > 0. {
        true => p.stem_burial,
        false => 0.,
    }
}

/// Where a frond that leaves its stem at `at` comes out of the soil its
/// stem was drawn into: it starts upright and has turned to its `pitch` when
/// it is out, an even arc whose chord leans half as far. It climbs no
/// further than its stem was drawn down, so one that would leave below the
/// ground of an unburied stem still does.
fn emerged(at: Vec3, radial: Vec3, pitch: f64, (p, girth): (&CanopyParams, f64)) -> Vec3 {
    // Clear of the soil by more than its own bark, so it does not lie on it.
    let clear = 1.01 * girth.max(crate::pipeline::FINEST);
    let climb = (clear - at.y).max(0.).min(burial(p));
    if climb <= 0. {
        return at;
    }
    let (sin, cos) = (0.5 * pitch.min(0.5 * PI)).sin_cos_fixed();
    at + Vec3::new(radial.x, 0., radial.z) * (climb * sin / cos) + Vec3::Y * climb
}

/// One frond as placement draws it: the rosette it stands in and its
/// stem's key, the apex's own whole rows, the frond, the whole leaflets it
/// carries, the table they are drawn by and the stalk they stand on.
#[derive(Debug, Clone)]
pub(super) struct Placed {
    pub(super) rosette: Rosette,
    pub(super) stem: u64,
    pub(super) apex: CanopyParams,
    pub(super) frond: Frond,
    pub(super) count: usize,
    pub(super) table: CanopyParams,
    pub(super) stalk: Stalk,
}

/// Every frond of every rosette with what placement draws it by, rosettes
/// in identity order and fronds newest first: the leaflets and the frond's
/// axis both read this. None where the table stands no rosette or draws its
/// leaves at no size.
pub(super) fn placed<'t>(
    tree: &'t Tree,
    p: &CanopyParams,
    blade: f64,
) -> impl Iterator<Item = Placed> + 't {
    let all = match bearing(p) && p.size != 0. {
        true => crowns(tree),
        false => Vec::new(),
    };
    let p = *p;
    // Every frond of a joined leaf draws one sheet, which takes no course.
    let stiff = super::joined::sheeted(&p) > 0.;
    all.into_iter().flat_map(move |rosette| {
        let (stem, node) = (stem_key(tree, &rosette), stem_node(tree, &rosette));
        let at = apex(&p, node);
        // An apex that draws no living frond stands no rosette.
        let crown = bearing(&at).then(|| Crown::of(tree, &at));
        crown
            .into_iter()
            .flat_map(move |crown| fronds(tree, &rosette, &at, crown, blade))
            .map(move |frond| {
                let key = frond_key(node, frond.serial);
                let table = placement(&frond.canopy, key);
                let girth = super::rachis::girth(&table, &at);
                let from = (frond.at, frond.heading, frame(frond.heading).0);
                let count = frond_leaflets(&at, frond.canopy.leaflet_count, key);
                // A split blade's stalk ends where its last strip begins.
                let last = |_| station(count.max(1) - 1, count, &table, frond.split).0;
                let end = frond.split.map_or(1., last);
                let course = match stiff {
                    true => None,
                    false => Course::of(from, &table, girth, (key, frond.emerged, end)),
                };
                Placed {
                    rosette,
                    stem,
                    apex: at,
                    frond,
                    count,
                    table,
                    stalk: Stalk { girth, course },
                }
            })
    })
}

#[cfg(feature = "geometry")]
/// Hang every rosette's fronds into an already-sized crown, the skirt's in
/// the dead colour.
pub(super) fn clothe(
    tree: &Tree,
    seed: u32,
    p: &CanopyParams,
    (blade, wedge): (f64, &super::rest::Wedge),
    out: &mut Instances,
    mut owners: Option<&mut Vec<u32>>,
) -> Result<()> {
    // The segments of the one sheet every joined frond draws.
    let sheet = super::joined::whole(p, false).0;
    for Placed {
        rosette,
        stem,
        apex,
        frond,
        count,
        table,
        stalk,
    } in placed(tree, p, blade)
    {
        let from = out.leaves.len();
        let mut rng = stream(seed, stem, &frond);
        let (at, heading, radial) = (frond.at, frond.heading, frond.radial);
        let key = frond_key(stem_node(tree, &rosette), frond.serial);
        if super::joined::sheeted(p) > 0. {
            reserve(out, 1, apex)?;
            let leaf = (table, count, frond.split, stalk);
            joined(at, heading, leaf, sheet, &mut rng, (wedge, out))?;
            out.key(from, key);
        } else {
            reserve(out, count, apex)?;
            fan(
                at,
                heading,
                radial,
                rosette.axis,
                (table, count, frond.split, Some(stalk)),
                (&mut rng, None),
                (wedge, out),
            )?;
            out.key(from, key);
            // The leaflets it has lost, those at its foot first. A lone blade
            // is no leaflet.
            let grouped = count > 1 && apex.rachis_length > 0.;
            // Nothing renews a dead one's: they go on falling, all alike.
            let whole = (-DEAD_LOSS * p.leaflet_loss * frond.past).exp_fixed();
            for leaf in (0..count).filter(|_| grouped) {
                let past = p.leaflet_loss * frond.age * (1. - leaf as f64 / count as f64);
                let own = support::placement_key(key, leaf as u32);
                let draw = 0.5 + 0.5 * support::evenly(own, support::organ::WEAR);
                // Of those lost in life half hang on; after it all fall.
                let after = (1. - past) * (1. - whole);
                if draw < past + after {
                    out.wear(from + leaf, draw < past * (1. - 0.5 * whole) + after);
                }
            }
        }
        if frond.dead {
            out.wither(from);
        }
        if let Some(owners) = owners.as_mut() {
            owners.resize(out.leaves.len(), rosette.apex as u32);
        }
    }
    Ok(())
}

#[cfg(feature = "geometry")]
/// The matrices one placement stands for: one where the grouping is off, else
/// `count` leaflets along the rachis that leaves `point` on `heading`
/// (`leaflet::leaflets`), each turned in the frond's plane. The count is
/// the placement's (`leaflets`), so a frond drawn at no size still stands
/// its leaflets (fn-270 R5b). The first leaflet draws on `rng`; the rest
/// on `more` where given, so a placement's leaflets move no other
/// placement's draws on a shared stream (fn-277), else on `rng`. The
/// rachis is `girth` thick where it leaves `point` (`leaflet::rachis`):
/// a frond's own, or none for a placement on wood, which draws no rachis
/// and stands its leaflets at `point`. Each matrix is rested on the ground
/// by `wedge` as it is stored (`rest::leaf`).
pub(super) fn fan(
    point: Vec3,
    heading: Vec3,
    tangent: Vec3,
    normal: Vec3,
    (p, count, split, stalk): (CanopyParams, usize, Option<Split>, Option<Stalk>),
    (rng, mut more): (&mut Rng, Option<&mut Rng>),
    (wedge, out): (&super::rest::Wedge, &mut Instances),
) -> Result<()> {
    let step = out.reference.step().y;
    let rest = |m: [f32; 16]| super::rest::leaf(m, wedge, step);
    if count == 1 {
        let length = split.map_or(1.0, |s| lone(&s, &p));
        out.push(&rest(matrix(
            point,
            heading,
            [Vec3::Y, tangent, normal],
            CanopyParams {
                size: p.size * length,
                ..p
            },
            rng,
        )?));
        return Ok(());
    }
    let (_, side) = frame(heading);
    for (k, leaflet) in
        super::leaflet::leaflets(point, heading, (p, stalk), count, split).enumerate()
    {
        let rng = match more.as_deref_mut() {
            Some(more) if k > 0 => more,
            _ => &mut *rng,
        };
        let mut placed = matrix(
            leaflet.at,
            leaflet.axis,
            [leaflet.sky, leaflet.run, side],
            p,
            rng,
        )?;
        if let Some(share) = leaflet.share {
            for column in 0..3 {
                for row in 0..3 {
                    placed[column * 4 + row] *= share as f32;
                }
            }
        }
        out.push(&rest(placed));
    }
    Ok(())
}

#[cfg(feature = "geometry")]
/// One frond whose segments stay joined (`joined::frond`), hung at the end
/// of its petiole: where and on what heading its last segment stands. Its
/// size varies as a leaf's does, and its scatter rolls it about the petiole
/// and bends it there, never turning it aside. A leaf with a costa draws each
/// from the range that keeps its bases within the costa's bark. A frond made
/// young is the same blade at its strip's length (`Split::segment`).
fn joined(
    point: Vec3,
    heading: Vec3,
    (p, count, split, stalk): (CanopyParams, usize, Option<Split>, Stalk),
    sheet: usize,
    rng: &mut Rng,
    (wedge, out): (&super::rest::Wedge, &mut Instances),
) -> Result<()> {
    use super::leaflet::leaflets;
    let girth = stalk.girth;
    let rows = leaflets(point, heading, (p, Some(stalk)), count, split);
    let end = rows.last().expect("a frond has a segment");
    let (last, length) = station(count - 1, count, &p, split);
    // The costa as the shared sheet draws it, `sheet` segments of a mature
    // frond at this one's length, and the share of the rachis it starts at.
    let run = 1. - station(0, sheet, &p, None).0;
    let costa = p.rachis_length * run * length;
    let first = (last - run * length).max(0.);
    // What carries a point `off` the hinge a third of the costa's bark: the
    // roll, the bend and the size together stay within it.
    let bark = super::leaflet::radius(girth, first) / 3.;
    let most = |off: f64| match off > 0. {
        true => bark / off,
        false => f64::INFINITY,
    };
    let below = match costa > 0. {
        true => p.rachis_length * first / costa,
        false => f64::INFINITY,
    };
    let rise = costa * p.rachis_arch.abs() * run;
    let mut turn = |most: f64| p.scatter.to_radians().min(most) * rng.range(-1., 1.);
    let (roll, bend) = (turn(most(rise)), turn(most(costa)));
    let surface = end.surface.rotate(end.run, roll);
    let side = end.run.cross(surface);
    let hung = CanopyParams {
        size: p.size * length,
        scatter: 0.,
        // A larger blade draws the costa out by as much: its arch no farther
        // than the bark, its length no farther than the petiole below it.
        size_variation: p.size_variation.min(most(rise)).min(below),
        ..p
    };
    let axis = end.run.rotate(side, bend);
    let placed = matrix(end.at, axis, [surface, end.run, side], hung, rng)?;
    let step = out.reference.step().y;
    out.push(&super::rest::leaf(placed, wedge, step));
    Ok(())
}

/// A lone placement's length as a share of a mature leaflet's, where it
/// is a young frond's entire blade (`Split::segment`).
pub(super) fn lone(split: &Split, p: &CanopyParams) -> f64 {
    split.segment(0, 1, p.rachis_length, p.size * split.unit).1
}

/// Two unit vectors square to `axis` and to each other: the frame a rachis is
/// arched out of. The reference is a vanishing vector on a near-vertical axis.
pub fn frame(axis: Vec3) -> (Vec3, Vec3) {
    let up = Vec3::Y - axis * axis.y;
    let normal = if up.length_squared() > 1e-12 {
        up.normalized()
    } else {
        axis.perpendicular()
    };
    (normal, axis.cross(normal))
}

/// The frame a crown's spiral is turned in: the world's own sides, tilted as
/// the axis is, so an upright stem that leans another way turns no crown. One
/// frame a stem, taken on the apex's own axis.
pub fn spiral(axis: Vec3) -> (Vec3, Vec3) {
    let up = 1. + axis.y;
    if up < 1e-9 {
        return frame(axis);
    }
    let normal = (Vec3::X - (axis + Vec3::Y) * (axis.x / up)).normalized();
    (normal, axis.cross(normal))
}

/// What keys a rosette's fronds: its stem's first node's identity, which
/// stays as the stem grows (fn-270 R5b).
/// What keys the counts of a rosette's organs (fn-277): the key of its
/// stem's first node, up its stem from the apex to the node the root or
/// wood that is no stem bears.
pub(crate) fn stem_node(tree: &Tree, rosette: &Rosette) -> u32 {
    if let Some((first, _)) = tree.branch_crown(rosette.apex) {
        return tree.key(first);
    }
    let mut first = rosette.apex;
    while let Some(p) = tree.nodes[first].parent.map(|p| p as usize) {
        let root = tree.nodes[p].parent.is_none();
        if root || !tree.nodes[p].stem {
            break;
        }
        first = p;
    }
    tree.key(first)
}

pub(crate) fn stem_key(tree: &Tree, rosette: &Rosette) -> u64 {
    let first = tree
        .branch_crown(rosette.apex)
        .map_or(tree.nodes[rosette.apex].branch as usize, |c| c.0);
    tree.nodes[first].identity.birth_order()
}

/// The stream one frond draws from: its leaflets' scatter and size, in order.
pub(super) fn stream(seed: u32, stem: u64, frond: &Frond) -> Rng {
    Rng::new(key(seed, stem, frond.serial as u32))
}

/// SplitMix64's finaliser over the seed, the stem's key and the frond's
/// serial: the frond's own stream.
fn key(seed: u32, birth: u64, frond: u32) -> u32 {
    let mut z = (u64::from(seed ^ 0x1d0f_3a57) << 32 | u64::from(frond))
        ^ birth.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    (z ^ (z >> 31)) as u32
}

#[cfg(all(test, feature = "geometry"))]
mod year_tests;

#[cfg(test)]
#[test]
fn short_bent_branch_keeps_its_skirt_rachises_and_boots_above_the_fork() {
    use crate::{pipeline::branching, tree::Node};
    // The last 15 cm turn up from a horizontal 15 cm arm at a fork.
    let mut tree = Tree::default();
    for (i, (x, y)) in [(0., 0.), (0., 1.), (0.15, 1.), (0.15, 1.15), (-0.5, 1.)]
        .into_iter()
        .enumerate()
    {
        tree.nodes.push(Node {
            position: Vec3::new(x, y, 0.),
            parent: if i == 4 {
                Some(1)
            } else {
                (i as u32).checked_sub(1)
            },
            start_radius: 0.01,
            radius: 0.01,
            stem: false,
            ..Node::root()
        });
    }
    tree.branch_crowns.push((3, 2, 1.));
    let mut p = CanopyParams {
        branch_rosette: 1.,
        rosette_depth: 1.,
        rosette_fronds: 3.,
        skirt_fronds: 4.,
        skirt_length: 1.,
        rachis_width: 0.003,
        rachis_length: 0.1,
        leaflet_count: 4.,
        leaf_bases: 7.,
        leaf_base_length: 0.03,
        ..CanopyParams::default()
    };
    let fronds: Vec<_> = placed(&tree, &p, 0.1).map(|s| s.frond).collect();
    assert_eq!(fronds.len(), 7);
    let axes = super::rachises(&tree, &p, 0.1);
    assert_eq!(axes.len(), 7);
    for (f, axis) in fronds.iter().zip(axes) {
        assert_eq!(Some(axis.at), f.branch_seat);
        assert!(matches!(axis.at, 2 | 3));
        assert!(f.at.x > 0. && f.at.y >= 1.);
        assert!(f.at.x == 0.15 || f.at.y == 1.);
    }
    assert!(fronds.iter().any(|f| f.dead && f.at.x < 0.15));
    for width in [0., 0.5] {
        p.leaf_base_width = width;
        let boots = branching::leaf_bases(&tree, &p);
        assert_eq!(boots.len(), 7);
        assert!(boots
            .iter()
            .all(|b| matches!(b.at, 2 | 3) && b.from.x >= 0. && b.from.y >= 1. - 1e-12));
        assert!(boots.last().unwrap().from.distance(Vec3::Y) < 1e-12);
    }
}
