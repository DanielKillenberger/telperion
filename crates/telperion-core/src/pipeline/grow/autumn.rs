//! The wood last year's flowers stood on, as it was when this year's buds
//! opened. What still hangs from then hangs on there until it falls, or until
//! this year's flowers open.
use super::arena::Arena;
use super::bloom_light::Lit;
use super::convert::summer_limbs;
use super::engine::GrowthSession;
use super::light::LightField;
use super::rng::V3;
use super::sag::SaggedPose;
use super::traits::Traits;
use super::twigs::{bearing, crown_reach, lengths, Bearer, Limb};
use crate::{foliage::CanopyParams, tree::Tree, Error, Result};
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
    pub canopy: CanopyParams,
}

#[derive(Debug, Clone, Default)]
pub struct Autumn {
    /// Half the crown's width, in metres.
    pub reach: f64,
    /// Both by key.
    pub bore: Vec<Bore>,
    pub laid: Vec<LaidBy>,
    /// Where in `lengths` those of each of `laid` begin: how long its shoots
    /// came out, in metres, by the light and the way they grew then.
    pub from: Vec<u32>,
    pub lengths: Vec<f32>,
}

impl Autumn {
    /// The limbs of `arena`, in the summer of `age`, that flower at their ends,
    /// or `along` them too.
    fn of(
        arena: &Arena,
        light: &LightField,
        (age, traits): (u32, &Traits),
        pose: &SaggedPose,
        Remember { along, canopy }: Remember,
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
        bore.sort_unstable_by_key(|b| b.key);
        let cut = arena.uncut();
        let bearers = bearing(arena, light, traits)?;
        let bears = |b: &&Bearer| {
            // What a saw left of a limb is laid out anew in spring.
            let met = cut.is_some_and(|cut| cut.limb(b.limb.key).is_some());
            !b.limb.bare && !met && (b.limb.ends || along)
        };
        let of = |b: &Bearer| LaidBy {
            limb: b.limb,
            level: b.level,
            gradient: light.gradient(b.limb.middle),
            leaf: b.limb.leaf * bearers.spread_whole,
        };
        let twigs = || bearers.limbs.iter().filter(bears);
        let mut by_limb = Vec::new();
        by_limb
            .try_reserve_exact(twigs().count())
            .map_err(refused)?;
        by_limb.extend(twigs().map(|b| (b.seg, of(b))));
        by_limb.sort_unstable_by_key(|(_, l)| l.limb.key);
        let reach = cut.map_or_else(|| crown_reach(&arena.segs, pose), |cut| cut.reach);
        let limbs = summer_limbs(arena, pose, age, traits, &canopy)?;
        let crown = (age, canopy.cauline_stem_share, reach);
        let (from, lengths) = lengths(arena, pose, light, limbs, crown, traits, &by_limb)?;
        let mut laid = Vec::new();
        laid.try_reserve_exact(by_limb.len()).map_err(refused)?;
        laid.extend(by_limb.into_iter().map(|(_, by)| by));
        Ok(Self {
            reach,
            bore,
            laid,
            from,
            lengths,
        })
    }

    pub(super) fn bore(&self, key: u64) -> Option<&Bore> {
        let at = self.bore.binary_search_by_key(&key, |b| b.key).ok()?;
        Some(&self.bore[at])
    }

    /// What the twigs of the limb `key` were laid by, and how long they were.
    pub(super) fn laid(&self, key: u64) -> Option<(&LaidBy, &[f32])> {
        let at = self.laid.binary_search_by_key(&key, |l| l.limb.key).ok()?;
        let end = self
            .from
            .get(at + 1)
            .map_or(self.lengths.len(), |&end| end as usize);
        Some((&self.laid[at], &self.lengths[self.from[at] as usize..end]))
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
            + self.from.capacity() * size_of::<u32>()
            + self.lengths.capacity() * size_of::<f32>()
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
        let (arena, light) = (self.arena(), self.last_light());
        let laws = (self.committed(), self.traits());
        let autumn = Autumn::of(arena, light, laws, &pose, ask)?;
        self.try_grow_to(years)?;
        self.arena.autumn = Some(Arc::new(autumn));
        Ok(())
    }
}
