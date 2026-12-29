//! Prickles: cones of cork that stand on the bark of a silk floss or a kapok.
//! Young bark bears `prickleDensity` of them on every square metre. A limb's
//! bark widens as its rings pile up, and only the bark a year adds brings
//! prickles of its own, so those that stand there move apart. Each grows, wears
//! down and is shed when its time is up.
//!
//! The limb's yearly rings say how much bark it had in each year. A stretch of
//! limb bears its next prickle once its bark has room for one more, at a place
//! that is that prickle's own for good, so none slides along the limb.
use super::arena::Arena;
use super::traits::Traits;
use crate::{
    support::{
        contract::{child, draw},
        lineage_keys::PRICKLE,
    },
    tree::{Tree, WoodBloom},
    Error, Result,
};
use std::f64::consts::TAU;

/// The stretch of limb whose bark is counted by itself, in metres.
const CELL: f64 = 0.1;
/// The share of its life a prickle takes to grow, and to wear down.
const GROWS: f64 = 0.3;
const WEARS: f64 = 0.25;
/// The size of the smallest full-grown one.
const SMALLEST: f64 = 0.65;
/// The size below which it is not there yet, or no more.
const LEAST: f64 = 0.02;
/// The shares of a cell and of a turn from one prickle to the next, which
/// spread any number of them evenly, and how far each strays from that.
const STEPS: [f64; 2] = [0.754_877_666_246_693, 0.569_840_290_998_053];
const STRAY: f64 = 0.12;
/// The foot's radius, in lengths.
pub(crate) const FOOT: f64 = 0.5;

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
    /// How far the year has drawn its shoots out.
    pub opened: f64,
}

fn uniform(key: u64, part: u64) -> f64 {
    draw(child(key, part)) as f64 / (1u64 << 53) as f64
}

/// The size of a prickle `age` years old that lasts `life`.
fn grown(age: f64, life: f64) -> f64 {
    let ease = |x: f64| {
        let x = x.clamp(0., 1.);
        x * x * (3. - 2. * x)
    };
    ease(age / (GROWS * life)) * ease((life - age) / (WEARS * life))
}

pub(super) fn place(tree: &mut Tree, bark: &Bark, traits: &Traits) -> Result<()> {
    let mut each = Vec::new();
    for i in 0..bark.arena.segs.len() {
        on_limb(tree, bark, traits, i, &mut each)?;
    }
    tree.prickles = Prickles {
        each,
        length: traits.prickle_length,
        hook: traits.prickle_hook,
    };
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
    let limb = &bark.arena.segs[i];
    let (first, tip) = (bark.first[i], bark.tip[i]);
    if !limb.alive() || first == u32::MAX || tip == u32::MAX {
        return Ok(());
    }
    let (first, tip) = (first as usize, tip as usize);
    let length: f64 = tree.grown[first..=tip].iter().sum();
    // The wood it leaves covers its foot.
    let node = &tree.nodes[first];
    let own = node.branch as usize == first;
    let bearer = node.parent.filter(|_| own);
    let covered = bearer.map_or(0., |p| tree.nodes[p as usize].radius);
    // A ring's years are counted back from the end of the last.
    let years = bark.arena.rings.of(i).count() as f64;
    let family = child(limb.key, PRICKLE);
    let foot = FOOT * traits.prickle_length;
    for cell in 0..(length / CELL).ceil() as u64 {
        let key = child(family, cell);
        // The count starts part of the way to the first prickle.
        let start = uniform(key, 0);
        let (mut room, mut radius, mut next) = (start, 0., 0_u64);
        for (year, ring) in bark.arena.rings.of(i).enumerate() {
            let before = room;
            radius += ring * bark.scale;
            room = start + traits.prickle_density * TAU * radius * CELL;
            while (next + 1) as f64 <= room {
                let own = child(key, next + 4);
                let born = year as f64 + ((next + 1) as f64 - before) / (room - before);
                let place = |axis: usize| {
                    let even = uniform(key, axis as u64 + 1) + next as f64 * STEPS[axis];
                    even + STRAY * (uniform(own, axis as u64) - 0.5)
                };
                let (up, round) = (place(0).rem_euclid(1.), place(1));
                next += 1;
                let age = years - 1. + bark.opened - born;
                let life = traits.prickle_life * (0.5 + uniform(own, 2));
                let along = (cell as f64 + up) * CELL;
                if age <= 0. || age >= life || along > length || along < covered {
                    continue;
                }
                let (mut node, mut left) = (first, along);
                while node < tip && left > tree.grown[node] {
                    left -= tree.grown[node];
                    node += 1;
                }
                let mut prickle = Prickle {
                    node: node as u32,
                    along: left as f32,
                    turn: (TAU * round) as f32,
                    size: 0.,
                };
                let Some(seat) = prickle.seat(tree) else {
                    continue;
                };
                let full = SMALLEST + (1. - SMALLEST) * uniform(own, 3);
                let size = full * grown(age, life) * seat.radius / (seat.radius + foot);
                let ground = bark.lifts.get(node).copied().unwrap_or_default();
                if size < LEAST || seat.seat.y <= ground {
                    continue;
                }
                prickle.size = size as f32;
                out.try_reserve(1).map_err(|_| Error::Memory {
                    store: "prickles",
                    needed: ((out.len() + 1) * std::mem::size_of::<Prickle>()) as u64,
                })?;
                out.push(prickle);
            }
        }
    }
    Ok(())
}

#[cfg(all(test, feature = "geometry"))]
#[path = "prickles_tests.rs"]
mod tests;
