//! The flower clusters in the axils of a crown's fronds. A frond bears at most
//! one: it is ready once the frond is `axilDelay` of its life old, opens in the
//! next flowering window, and stays where the frond stood while new ones grow
//! above it. How many a crown bears so follows from the fronds it makes.
use super::{
    bloom::{now, or},
    organs::{apex, frond_key, placement},
    rachis,
    rosette::{bearing, branch_fit, crowns, frame, stem_key, stem_node},
    BloomParams, CanopyParams, Crown,
};
use crate::{
    math::{Transcendental, Vec3},
    pipeline::branching,
    support::{
        contract::{child, draw},
        lineage_keys::FROND_AXIL,
    },
    tree::{Bloom, Tree, WoodBloom},
    Error, Result,
};

/// How far a cluster leans from its frond towards the stem, and aside, so that
/// it hangs beside the frond's stalk and not through it.
const LIFT: f64 = 0.6;
const ASIDE: f64 = 0.7;
/// Years within which two seasons are one, whatever they were rounded to.
const SAME_DAY: f64 = 1e-6;

/// Whether these rows let a frond's axil flower: `flowering` as the grower
/// reads it.
pub(crate) fn flowers(p: &BloomParams, c: &CanopyParams, flowering: f64) -> bool {
    flowering * p.axillary_share > 0. && p.lasts > 0. && bearing(c) && c.frond_life > 0.
}

impl BloomParams {
    /// Where in the spread of openings a cluster opens that is ready `x` of a
    /// year after the window did, and how long it waits. One ready while the
    /// window lets a cluster open does so at once; the others wait for the
    /// next, the oldest first. A window as long as the year never closes: one
    /// ready after its spread still opens in it, and flowers on past its end.
    fn opening(&self, x: f64) -> (f64, f64) {
        let spread = 0.5 * self.stagger * self.lasts;
        let reach = if self.lasts < 1. { 1. } else { 2. };
        let last = spread * reach;
        if x < last {
            return (x / spread, 0.);
        }
        let rank = (x - last) / (1. - last).max(1e-9);
        (reach * rank, 1. - x + last * rank)
    }
}

/// Every flowering axil's seat, added to the tree's buds on its wood.
pub(crate) fn place(
    tree: &mut Tree,
    (p, c): (&BloomParams, &CanopyParams),
    flowering: f64,
    season: Option<f64>,
) -> Result<()> {
    tree.wood_blooms.retain(|b| b.opening.is_none());
    let Some(year) = tree.year.filter(|_| flowers(p, c, flowering)) else {
        return Ok(());
    };
    // The date drawn, in years of the tree: when its season last came round by
    // the tree's age, which a growing tree has only at the end of its year.
    let now = now(p, season);
    let ago = (p.phase(year.age) - now + SAME_DAY).rem_euclid(1.) - SAME_DAY;
    let date = year.age - ago;
    let mut buds = Vec::new();
    for rosette in crowns(tree) {
        let node = stem_node(tree, &rosette);
        let own = apex(c, node);
        if !bearing(&own) {
            continue;
        }
        let crown = Crown::of(tree, &own);
        let (stem, depths) = branching::polyline(tree, rosette.apex);
        let run = depths[depths.len() - 1];
        let fit = tree
            .branch_crown(rosette.apex)
            .map_or(1., |(_, share)| branch_fit(&own, run, share));
        let family = child(stem_key(tree, &rosette), FROND_AXIL);
        let oldest = (own.rosette_fronds - 1.).max(1.);
        let (normal, binormal) = frame(rosette.axis);
        let mut above = 0.;
        let newest = crown.made().ceil() as i64 - 1;
        for serial in (0..=newest).rev() {
            let place = above / oldest;
            above += crown.unfolded(serial as f64);
            let since = date - crown.made_at(serial as f64) - p.axil_delay * c.frond_life;
            // Its flower and its fruit are over by the second year.
            if since >= 2. {
                break;
            }
            let (opening, wait) = p.opening((now - since - p.opens).rem_euclid(1.));
            if !(0. ..1.).contains(&(since - wait)) {
                continue;
            }
            // A crown flowers as it comes of age, as its fronds grow to size.
            let share = flowering * p.axillary_share * crown.pinnate(serial as f64);
            let key = child(family, serial as u64);
            if !super::recruited(key, share) {
                continue;
            }
            let turn = serial as f64 * own.rosette_divergence.to_radians();
            let (sin, cos) = turn.sin_cos_fixed();
            let radial = normal * cos + binormal * sin;
            let pitch = own.rosette_pitch + own.rosette_pitch_spread * place.min(1.);
            let (out, up) = pitch.to_radians().sin_cos_fixed();
            // The axil is where the frond's stalk leaves the bark, above it.
            let table = placement(&own, frond_key(node, serial));
            let depth = own.rosette_depth * place * fit;
            let (_, _, _, girth) = branching::along(tree, &stem, &depths, depth);
            let rise = (girth * up + rachis::girth(&table, &own)) / out.max(0.5);
            let depth = (depth - rise).clamp(0., run);
            let (at, origin, axis, radius) = branching::along(tree, &stem, &depths, depth);
            // The edge it stands on is named by the node at its upper end.
            let edge = match stem.iter().position(|&n| n == at) {
                Some(i) if i > 0 && tree.nodes[at].stem => stem[i - 1],
                _ => at,
            };
            let outward = or(radial - axis * radial.dot(axis), radial);
            let side = if draw(child(key, 1)) & 1 == 0 {
                1.
            } else {
                -1.
            };
            let frond = rosette.axis * up + radial * out;
            let heading = frond + axis * LIFT + axis.cross(outward) * (ASIDE * side);
            buds.try_reserve(1).map_err(|_| Error::Memory {
                store: "frond flower seats",
                needed: ((buds.len() + 1) * size_of::<WoodBloom>()) as u64,
            })?;
            buds.push(WoodBloom {
                bloom: Bloom {
                    node: edge as u32,
                    share,
                },
                key,
                origin,
                seat: origin + outward * radius,
                outward,
                radius,
                heading: or(heading, Vec3::Y),
                opening: Some(opening),
            });
        }
    }
    tree.wood_blooms.extend(buds);
    Ok(())
}

#[cfg(test)]
mod tests;
