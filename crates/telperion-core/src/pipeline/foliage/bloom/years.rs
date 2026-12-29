//! Fruit that stays for years (`/bloom/persistence`): which limb ends bear one
//! and how old each is, from the year its wood grew.
use super::{or, unit, BloomParams, WoodBloom};
use crate::{
    pipeline::grow,
    support::lineage_keys::OCCUPIED,
    tree::{LimbEnd, Stay, Tree},
    Error, Result,
};
use std::f64::consts::TAU;

/// How far along its shoot a cluster on a limb's end sets out, for each step
/// away from the bark.
const LIFT: f64 = 0.6;

/// Adds a seat for every fruit still on a limb's end, as it stands at the
/// `season` and the `age` a request draws.
pub(crate) fn place(
    tree: &mut Tree,
    p: &BloomParams,
    (season, age): (Option<f64>, Option<f64>),
) -> Result<()> {
    tree.wood_blooms.retain(|b| b.stay.is_none());
    let Some(year) = tree.year.filter(|_| !tree.limb_ends.is_empty()) else {
        return Ok(());
    };
    let since = since(p, super::now(p, season));
    let year = flowered(p, age.unwrap_or(year.age), since);
    for i in 0..tree.limb_ends.len() {
        let end = tree.limb_ends[i];
        let Some(stay) = stay(p, &end, year, since) else {
            continue;
        };
        let node = end.node as usize;
        let turn = TAU * unit(end.key, super::ROLL);
        let Some(at) = grow::seat(tree, node, f64::INFINITY, turn) else {
            continue;
        };
        let from = tree.nodes[node]
            .parent
            .map_or(at.origin, |q| tree.nodes[q as usize].position);
        let along = or(tree.nodes[node].position - from, at.outward);
        let seats = &mut tree.wood_blooms;
        seats.try_reserve(1).map_err(|_| Error::Memory {
            store: "limb end flower seats",
            needed: ((seats.len() + 1) * size_of::<WoodBloom>()) as u64,
        })?;
        seats.push(WoodBloom {
            bloom: super::Bloom {
                node: end.node,
                share: end.share,
            },
            key: end.key,
            heading: or(at.outward + along * LIFT, at.outward),
            stay: Some(stay),
            ..at
        });
    }
    Ok(())
}

/// The share of a year since the tree last began to flower.
fn since(p: &BloomParams, now: f64) -> f64 {
    (now - p.opens).rem_euclid(1.)
}

/// The year of the tree's life it last flowered in, at the age `at`: a tree
/// of whole years has flowered in its last, one within a year not yet.
fn flowered(p: &BloomParams, at: f64, since_then: f64) -> i64 {
    let year = at.ceil() as i64;
    let before = at < year as f64 && since_then > since(p, p.phase(0.));
    year - i64::from(before)
}

/// The fruit on `end` where the tree last flowered in `year`, a share `since`
/// of a year ago; none where its last one has fallen.
pub(super) fn stay(p: &BloomParams, end: &LimbEnd, year: i64, since: f64) -> Option<Stay> {
    let born = i64::from(end.born);
    if year < born {
        return None;
    }
    // A tip that grew no further flowers again once its fruit is gone, a whole
    // number of years later. One year's fruit cannot tell yet whether its limb
    // will go on, so the first keeps its tip for two.
    let gap = p.persistence.floor();
    let more = unit(end.key, OCCUPIED) < p.persistence - gap;
    let gap = (gap as i64 + i64::from(more)).max(1);
    let first = gap.max(2);
    let ended = i64::from(end.last).min(year) - born;
    let (flowered, kept, before) = match ended - first {
        again if again >= gap => (first + again / gap * gap, gap, Some(gap)),
        0.. => (first, gap, Some(first)),
        _ if ended > 0 => (0, first, None),
        _ => (0, i64::MAX, None),
    };
    let age = (year - born - flowered) as f64 + since;
    let falls = |kept: i64| p.persistence.min(kept as f64);
    let before = before.map(|years| [years as f64, falls(years)]);
    let falls = falls(kept);
    (age < falls + p.lasts).then_some(Stay { age, falls, before })
}
