//! Prickles: cones of cork that stand on the bark of a silk floss or a kapok.
//! Young bark bears `prickleDensity` of them on every square metre. A limb's
//! bark widens as its rings pile up, and only the bark a year adds brings
//! prickles of its own, so those that stand there move apart. Each lays down
//! cork at its own pace for as long as it lives, so the old stand large among
//! the young, then wears down and is shed.
//!
//! On a rose's cane they are the young shoot's own skin and no cork: they come
//! with the shoot, full grown in its first season, and later rings bring none.
//! `prickleEarly` says how far a species goes that way.
//!
//! The limb's yearly rings say how much bark it had in each year. A stretch of
//! limb bears its next prickle once its bark has room for one more, at a place
//! that is that prickle's own for good, so none slides along the limb. The
//! places are random (Lefebvre and others, Annals of Botany 2022), so some stand
//! in pairs.
use super::arena::Arena;
use super::traits::Traits;
use crate::{
    support::{
        contract::{child, draw},
        lineage_keys::PRICKLE,
    },
    tree::{NodeKind, Tree, WoodBloom},
    Error, Result,
};
use std::f64::consts::TAU;

/// The stretch of limb whose bark is counted by itself, in metres.
const CELL: f64 = 0.1;
/// The share of its life a prickle takes to wear down.
const WEARS: f64 = 0.25;
/// How fast the slowest grows, as a share of the fastest.
const SLOWEST: f64 = 0.4;
/// The size below which it is not there yet, or no more.
const LEAST: f64 = 0.005;
/// The foot's radius, in lengths.
pub(crate) const FOOT: f64 = 0.5;
/// The longest a prickle gets, in radii of its limb: what lies of a longer one
/// under the bark would come out on the limb's far side.
const STANDS: f64 = 3.0;
/// How long a shoot takes to form those of its skin, in years.
const FORMS: f64 = 0.25;
/// The count past which a float no longer tells one prickle from the next.
const COUNTS: f64 = (1_u64 << 53) as f64;
/// How long one lives at the least and at the most, in mean lives.
const LIVES: [f64; 2] = [0.5, 1.5];

/// One prickle: where it stands on its limb and how large it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Prickle {
    pub node: u32,
    /// Metres along the edge into `node`, as the limb grew.
    pub along: f32,
    /// The turn about the limb.
    pub turn: f32,
    /// Its length, as a share of `Prickles::length`.
    pub size: f32,
}

impl Prickle {
    /// Its place on the limb's bark, before that is drawn.
    pub fn seat(&self, tree: &Tree) -> Option<WoodBloom> {
        let (along, turn) = (f64::from(self.along), f64::from(self.turn));
        super::wood_buds::seat(tree, self.node as usize, along, turn)
    }
}

/// A tree's prickles and the two rows that shape them.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Prickles {
    pub each: Vec<Prickle>,
    pub length: f64,
    pub hook: f64,
}

impl Prickles {
    pub fn is_empty(&self) -> bool {
        self.each.is_empty()
    }
}

/// The grown limbs whose bark bears them.
pub(super) struct Bark<'a> {
    pub arena: &'a Arena,
    /// Each limb's first node and its last.
    pub first: &'a [u32],
    pub tip: &'a [u32],
    /// The ground under each node.
    pub lifts: &'a [f64],
    pub scale: f64,
    /// How much of the last year is gone.
    pub passed: f64,
}

fn uniform(key: u64, part: u64) -> f64 {
    draw(child(key, part)) as f64 / (1u64 << 53) as f64
}

/// The size of a prickle `age` years old that lasts `life`: the share `early`
/// of it forms at once, and a year's cork is as thick in every year.
fn grown(age: f64, life: f64, traits: &Traits) -> f64 {
    let early = traits.prickle_early;
    let ease = |x: f64| x * x * (3. - 2. * x);
    let worn = ((life - age) / (WEARS * life)).clamp(0., 1.);
    let formed = ease((age / FORMS).clamp(0., 1.));
    (early * formed + (1. - early) * (age / traits.prickle_life)) * ease(worn)
}

/// How many prickles the bark of ring `year` brings, as a share of what young
/// bark bears: all in the shoot's first year, later those of cork alone.
fn borne(year: usize, traits: &Traits) -> f64 {
    match year {
        0 => 1.,
        _ => 1. - traits.prickle_early,
    }
}

pub(super) fn place(tree: &mut Tree, bark: &Bark, traits: &Traits) -> Result<()> {
    let mut each = Vec::new();
    if traits.prickle_life > 0. {
        // All that may stand are asked for at once, before any is placed.
        let limbs = 0..bark.arena.segs.len();
        let mut most: f64 = limbs.clone().map(|i| most_on(tree, bark, traits, i)).sum();
        for (first, tip) in shoots(tree, traits) {
            let length: f64 = tree.grown[first..=tip].iter().sum();
            most += skin(tree, first, traits) * length;
        }
        crate::memory::reserve(&mut each, most as usize, "prickles")?;
        for i in limbs {
            on_limb(tree, bark, traits, i, &mut each)?;
        }
        for shoot in shoots(tree, traits) {
            on_shoot(tree, bark, traits, shoot, &mut each)?;
        }
        each.shrink_to_fit();
    }
    tree.prickles = Prickles {
        each,
        length: traits.prickle_length,
        hook: traits.prickle_hook,
    };
    Ok(())
}

/// The first node and the last of limb `i` where it is drawn and lives.
fn ends(bark: &Bark, i: usize) -> Option<(usize, usize)> {
    let (first, tip) = (bark.first[i], bark.tip[i]);
    let drawn = bark.arena.segs[i].alive() && first != u32::MAX && tip != u32::MAX;
    drawn.then_some((first as usize, tip as usize))
}

/// The part of ring `year` whose prickles can be alive at `now`, as shares of
/// its year: none is older than the longest life, and none is still to come.
fn living(year: usize, now: f64, traits: &Traits) -> Option<(f64, f64)> {
    let since = |time: f64| (time - year as f64).clamp(0., 1.);
    let (from, to) = (since(now - LIVES[1] * traits.prickle_life), since(now));
    (from < to).then_some((from, to))
}

/// Which prickles, counted from the limb's first year, a ring brings between
/// two shares of its year, where the count goes from `before` to `room` in it.
/// They are whole numbers, and a ring without bark brings none.
fn places(before: f64, room: f64, from: f64, to: f64) -> Result<std::ops::RangeInclusive<u64>> {
    let count = |share: f64| match share < 1. {
        true => before + share * (room - before),
        false => room,
    };
    let (from, to) = (count(from), count(to));
    if to.is_nan() || to > COUNTS {
        return Err(Error::Memory {
            store: "prickles",
            needed: u64::MAX,
        });
    }
    Ok(from as u64 + 1..=to as u64)
}

/// About how many prickles of limb `i` can be alive.
fn most_on(tree: &Tree, bark: &Bark, traits: &Traits, i: usize) -> f64 {
    let Some((first, tip)) = ends(bark, i) else {
        return 0.;
    };
    let length: f64 = tree.grown[first..=tip].iter().sum();
    let now = bark.arena.rings.of(i).count() as f64 - 1. + bark.passed;
    let rings = bark.arena.rings.of(i).enumerate();
    let young = rings.map(|(year, ring)| {
        let (from, to) = living(year, now, traits).unwrap_or_default();
        ring * borne(year, traits) * (to - from)
    });
    TAU * bark.scale * young.sum::<f64>() * length * traits.prickle_density
}

/// The laid shoots, each by its first node and its last, where any bear: a
/// season old, they have none left of a life that is over by then.
fn shoots<'a>(tree: &'a Tree, traits: &Traits) -> impl Iterator<Item = (usize, usize)> + 'a {
    let end = tree.nodes.len();
    let from = if traits.prickle_early > 0. && LIVES[1] * traits.prickle_life > 1. {
        tree.crossover
    } else {
        end
    };
    let on = |k: usize, n: usize| {
        let node = &tree.nodes[n];
        node.kind == NodeKind::Twig && !node.dead && node.branch as usize == k
    };
    (from..end).filter(move |&k| on(k, k)).map(move |first| {
        let past = (first + 1..end).find(|&n| !on(first, n));
        (first, past.unwrap_or(end) - 1)
    })
}

/// How many prickles a metre of the shoot from node `first` bears where it is
/// as thick as at its foot: those of its skin, for no ring has cork of its own.
fn skin(tree: &Tree, first: usize, traits: &Traits) -> f64 {
    TAU * tree.nodes[first].start_radius * traits.prickle_density * traits.prickle_early
}

/// The prickles of one laid shoot, appended to `out`. It is a season old: a
/// shoot is laid with all its leaves, and its skin forms while it does.
fn on_shoot(
    tree: &Tree,
    bark: &Bark,
    traits: &Traits,
    (first, tip): (usize, usize),
    out: &mut Vec<Prickle>,
) -> Result<()> {
    let length: f64 = tree.grown[first..=tip].iter().sum();
    let node = &tree.nodes[first];
    let covered = node.parent.map_or(0., |p| tree.nodes[p as usize].radius);
    let family = child(node.identity.birth_order(), PRICKLE);
    for cell in 0..(length / CELL).ceil() as u64 {
        let key = child(family, cell);
        let most = uniform(key, 0) + skin(tree, first, traits) * CELL;
        for place in places(uniform(key, 0), most, 0., 1.)? {
            let own = child(key, place);
            let along = (cell as f64 + uniform(own, 0)) * CELL;
            if along > length || along < covered {
                continue;
            }
            // The thinner it runs out the fewer it bears.
            let thick = uniform(own, 4) * node.start_radius;
            stand(
                tree,
                bark,
                traits,
                (first, tip),
                own,
                along,
                (1., thick),
                out,
            )?;
        }
    }
    Ok(())
}

/// Stands the prickle `own`, `age` years old, `along` its limb from node
/// `first` to `tip`, unless it is worn away or the wood is thinner than `least`.
#[allow(clippy::too_many_arguments)]
fn stand(
    tree: &Tree,
    bark: &Bark,
    traits: &Traits,
    (first, tip): (usize, usize),
    own: u64,
    along: f64,
    (age, least): (f64, f64),
    out: &mut Vec<Prickle>,
) -> Result<()> {
    let life = LIVES[0] + (LIVES[1] - LIVES[0]) * uniform(own, 2);
    let life = life * traits.prickle_life;
    if age >= life {
        return Ok(());
    }
    let (mut node, mut left) = (first, along);
    while node < tip && left > tree.grown[node] {
        left -= tree.grown[node];
        node += 1;
    }
    let mut prickle = Prickle {
        node: node as u32,
        along: left as f32,
        turn: (TAU * uniform(own, 1)) as f32,
        size: 0.,
    };
    let Some(seat) = prickle.seat(tree) else {
        return Ok(());
    };
    let pace = SLOWEST + (1. - SLOWEST) * uniform(own, 3);
    let size = pace * grown(age, life, traits);
    let wide = size * traits.prickle_length / (STANDS * seat.radius);
    let size = size / (1. + wide * wide * wide * wide).sqrt().sqrt();
    let ground = bark.lifts.get(node).copied().unwrap_or_default();
    if size < LEAST || seat.seat.y <= ground || seat.radius < least {
        return Ok(());
    }
    prickle.size = size as f32;
    out.try_reserve(1).map_err(|_| Error::Memory {
        store: "prickles",
        needed: ((out.len() + 1) * std::mem::size_of::<Prickle>()) as u64,
    })?;
    out.push(prickle);
    Ok(())
}

/// The prickles of limb `i`, appended to `out`.
fn on_limb(
    tree: &Tree,
    bark: &Bark,
    traits: &Traits,
    i: usize,
    out: &mut Vec<Prickle>,
) -> Result<()> {
    let Some((first, tip)) = ends(bark, i) else {
        return Ok(());
    };
    let length: f64 = tree.grown[first..=tip].iter().sum();
    // The wood it leaves covers its foot.
    let node = &tree.nodes[first];
    let own = node.branch as usize == first;
    let bearer = node.parent.filter(|_| own);
    let covered = bearer.map_or(0., |p| tree.nodes[p as usize].radius);
    // A ring's years are counted back from the end of the last.
    let now = bark.arena.rings.of(i).count() as f64 - 1. + bark.passed;
    let family = child(bark.arena.segs[i].key, PRICKLE);
    for cell in 0..(length / CELL).ceil() as u64 {
        let key = child(family, cell);
        // The count starts part of the way to the first prickle.
        let start = uniform(key, 0);
        let (mut room, mut bearing) = (start, 0.);
        for (year, ring) in bark.arena.rings.of(i).enumerate() {
            let before = room;
            bearing += ring * borne(year, traits) * bark.scale;
            room = start + traits.prickle_density * TAU * bearing * CELL;
            // The dead and the unborn are passed over before any is counted.
            let Some((from, to)) = living(year, now, traits) else {
                continue;
            };
            for place in places(before, room, from, to)? {
                let own = child(key, place);
                let born = year as f64 + (place as f64 - before) / (room - before);
                let along = (cell as f64 + uniform(own, 0)) * CELL;
                if along <= length && along >= covered {
                    let when = (now - born, 0.);
                    stand(tree, bark, traits, (first, tip), own, along, when, out)?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(all(test, feature = "geometry"))]
#[path = "prickles_tests.rs"]
mod tests;
