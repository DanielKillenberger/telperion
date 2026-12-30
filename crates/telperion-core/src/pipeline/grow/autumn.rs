//! The wood last year's flowers stood on, as it was when this year's buds
//! opened. What still hangs from then hangs on there until it falls, or until
//! this year's flowers open.
use super::arena::Arena;
use super::bloom_light::Lit;
use super::engine::GrowthSession;
use super::light::LightField;
use super::rng::V3;
use super::traits::Traits;
use super::twigs::{bearing, crown_reach, Bearer, Limb};
use crate::{tree::Tree, Error, Result};
use std::sync::Arc;

/// A limb last year's flowers could stand on.
#[derive(Debug, Clone, Copy)]
pub struct Bore {
    pub key: u64,
    /// How readily its light let it flower, its radius and its resting buds.
    pub lit: f32,
    pub radius: f32,
    pub buds: f32,
    /// Whether it bore no other limb.
    pub ended: bool,
}

/// What a limb's twigs were laid by.
#[derive(Debug, Clone, Copy)]
pub struct LaidBy {
    pub limb: Limb,
    pub level: f64,
    pub gradient: V3,
    /// All the leaf it bore whole.
    pub leaf: f64,
}

/// What a tree is to remember of the summer before, whose fruit outlasts it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Remember {
    /// Whether it also flowers along its shoots, or on old wood.
    pub along: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Autumn {
    /// Half the crown's width, in metres.
    pub reach: f64,
    /// Both by key.
    pub bore: Vec<Bore>,
    pub laid: Vec<LaidBy>,
}

impl Autumn {
    /// The limbs of `arena` that flower at their ends, or `along` them too.
    fn of(
        arena: &Arena,
        light: &LightField,
        traits: &Traits,
        reach: f64,
        along: bool,
    ) -> Result<Self> {
        let lit = Lit::of(arena, light)?;
        let refused = |_| Error::Memory {
            store: "last autumn's wood",
            needed: (arena.segs.len() * size_of::<Bore>()) as u64,
        };
        let mut ends = Vec::new();
        ends.try_reserve_exact(arena.segs.len()).map_err(refused)?;
        ends.resize(arena.segs.len(), true);
        for s in arena.segs.iter().filter(|s| s.alive()) {
            if let Some(end) = ends.get_mut(s.parent as usize) {
                *end = false;
            }
        }
        let flowers = |i: usize| ends[i] || along;
        let segs = || arena.segs.iter().enumerate();
        let mut bore = Vec::new();
        let limbs = segs().filter(|(i, s)| s.alive() && flowers(*i)).count();
        bore.try_reserve_exact(limbs).map_err(refused)?;
        for (i, s) in segs().filter(|(i, s)| s.alive() && flowers(*i)) {
            bore.push(Bore {
                key: s.key,
                lit: lit.share(i) as f32,
                radius: (s.section / std::f64::consts::PI).sqrt() as f32,
                buds: s.dormant_buds as f32,
                ended: ends[i],
            });
        }
        let cut = arena.uncut();
        let bearers = bearing(arena, light, traits)?;
        let bears = |b: &&Bearer| {
            // What a saw left of a limb is laid out anew in spring.
            let met = cut.is_some_and(|cut| cut.limb(b.limb.key).is_some());
            !b.limb.bare && !met && (b.limb.ends || along)
        };
        let mut laid = Vec::new();
        let twigs = bearers.limbs.iter().filter(bears).count();
        laid.try_reserve_exact(twigs).map_err(refused)?;
        laid.extend(bearers.limbs.iter().filter(bears).map(|b| LaidBy {
            limb: b.limb,
            level: b.level,
            gradient: light.gradient(b.limb.middle),
            leaf: b.limb.leaf * bearers.spread_whole,
        }));
        let reach = cut.map_or(reach, |cut| cut.reach);
        let mut autumn = Self { reach, bore, laid };
        autumn.bore.sort_unstable_by_key(|b| b.key);
        autumn.laid.sort_unstable_by_key(|l| l.limb.key);
        Ok(autumn)
    }

    pub(super) fn bore(&self, key: u64) -> Option<&Bore> {
        let at = self.bore.binary_search_by_key(&key, |b| b.key).ok()?;
        Some(&self.bore[at])
    }

    pub(super) fn laid(&self, key: u64) -> Option<&LaidBy> {
        let at = self.laid.binary_search_by_key(&key, |l| l.limb.key).ok()?;
        Some(&self.laid[at])
    }

    /// How readily each node's shoot let last year's flowers form (`response`).
    pub(super) fn lit(&self, tree: &Tree, arena: &Arena, nodes: [&[u32]; 2]) -> Result<Vec<f64>> {
        super::bloom_light::on_nodes(tree, arena, nodes, |i| {
            let bore = self.bore(arena.segs[i].key);
            bore.map_or(0., |bore| f64::from(bore.lit))
        })
    }

    pub(super) fn held(&self) -> usize {
        size_of_val(self)
            + self.bore.capacity() * size_of::<Bore>()
            + self.laid.capacity() * size_of::<LaidBy>()
    }
}

impl GrowthSession {
    /// Grows to `years` and, where asked, remembers the wood of the last
    /// summer before that.
    pub(crate) fn grow_on(&mut self, years: u32, remember: Option<Remember>) -> Result<()> {
        let Some(ask) = remember.filter(|_| years > self.committed()) else {
            return self.try_grow_to(years);
        };
        self.try_grow_to(years - 1)?;
        let pose = self.try_sag()?;
        let reach = crown_reach(&self.arena().segs, &pose);
        let (arena, light) = (self.arena(), self.last_light());
        let autumn = Autumn::of(arena, light, self.traits(), reach, ask.along)?;
        self.try_grow_to(years)?;
        self.arena.autumn = Some(Arc::new(autumn));
        Ok(())
    }
}
