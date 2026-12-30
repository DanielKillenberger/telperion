//! The wood of last summer, as it was when this year's buds opened. A limb
//! carries its twigs as it did then until its new shoots have their length, and
//! what still hangs from then hangs on there until it falls, or until this
//! year's flowers open.
use super::arena::Arena;
use super::bloom_light::Lit;
use super::convert::summer_limbs;
use super::engine::GrowthSession;
use super::light::LightField;
use super::rng::V3;
use super::sag::SaggedPose;
use super::stance::Shot;
use super::traits::Traits;
use super::twigs::{bearing, crown_reach, shots, Bearer, LaidBy, Limb};
use crate::{foliage::CanopyParams, tree::Tree, Error, Result};
use std::sync::Arc;

/// A limb last year's flowers could stand on.
#[derive(Debug, Clone, Copy)]
pub struct Flowered {
    pub key: u64,
    /// How readily its light let it flower, its radius and its resting buds.
    pub lit: f32,
    pub radius: f32,
    pub buds: f32,
    /// Whether it bore no other limb.
    pub ended: bool,
}

/// What of a limb's twigs a year changes, as they were laid.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Bore {
    /// The limb's place in the arena.
    pub seg: u32,
    /// Zero where a saw took some of the limb: its twigs are laid out anew in
    /// spring, and only its leaf is remembered.
    pub radius: f64,
    /// The leaf it drew, in square metres.
    pub leaf: f64,
    /// Its place between a leader and a hanging limb, which ages.
    pub pa: f64,
    /// The light's gradient, its level and the wood its leaf gave each shoot.
    pub gradient: V3,
    pub level: f64,
    pub pipe: f64,
    pub shoots: u32,
    /// Whether it bore no other limb.
    pub ends: bool,
    /// Its side, by which its shoots stood round it.
    pub side: V3,
}

impl Bore {
    fn of(seg: usize, by: &LaidBy, side: V3, leaf: f64) -> Self {
        Self {
            seg: seg as u32,
            radius: by.limb.radius,
            leaf,
            pa: by.limb.pa,
            gradient: by.gradient,
            level: by.level,
            pipe: by.pipe,
            shoots: by.shoots as u32,
            ends: by.limb.ends,
            side,
        }
    }

    /// What a limb the saw left some of still bears.
    fn cut(b: &Bearer, spread: f64) -> Self {
        Self {
            seg: b.seg as u32,
            leaf: b.left * spread,
            level: b.level,
            ..Self::default()
        }
    }

    /// The leaf it drew and the light that grew in.
    pub(super) fn bore(&self) -> [f64; 2] {
        [self.leaf, self.level]
    }

    /// Whether its twigs stand as they were laid.
    pub(super) fn laid(&self) -> bool {
        self.radius > 0.
    }

    /// What `limb` laid its twigs by then.
    pub(super) fn by(&self, limb: &Limb) -> LaidBy {
        LaidBy {
            limb: Limb {
                radius: self.radius,
                pa: self.pa,
                ends: self.ends,
                ..*limb
            },
            level: self.level,
            gradient: self.gradient,
            shoots: self.shoots as usize,
            pipe: self.pipe,
        }
    }
}

/// What a tree is to remember of the summer before.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Remember {
    /// Whether its fruit outlasts the winter.
    pub fruit: bool,
    /// Whether it also flowers along its shoots, or on old wood.
    pub along: bool,
    pub canopy: CanopyParams,
}

#[derive(Debug, Clone, Default)]
pub struct Autumn {
    /// Half the crown's width, in metres.
    pub reach: f64,
    /// By key.
    pub flowered: Vec<Flowered>,
    /// In the arena's order.
    pub bore: Vec<Bore>,
    /// How the shoots of each came out, one limb's after another's, by the
    /// light and the way they grew then (`slots`).
    pub shots: Vec<Shot>,
    /// Whether an odd shoot has a twin.
    pub paired: bool,
    /// Whether a cut of this year met the twigs as this wood lays them. They
    /// stand so, or not so, until the next buds open, or what it took would
    /// come back.
    pub cut: Option<bool>,
}

/// How many shots a limb of so many `shoots` has: an odd one's twin comes
/// behind them all.
pub(super) fn slots(shoots: usize, paired: bool) -> usize {
    shoots + usize::from(paired && shoots % 2 == 1)
}

/// The limbs of last summer, one after the other.
pub(super) struct Walk<'a> {
    bore: &'a [Bore],
    shots: &'a [Shot],
    paired: bool,
}

impl<'a> Walk<'a> {
    /// The `seg`th limb, how its twigs came out and its side. It is asked in
    /// the arena's order.
    pub(super) fn at(&mut self, seg: usize) -> Option<(&'a Bore, (&'a [Shot], V3))> {
        while let Some((first, rest)) = self.bore.split_first() {
            if first.seg as usize > seg {
                break;
            }
            let shoots = slots(first.shoots as usize, self.paired);
            let (own, others) = self.shots.split_at(shoots);
            (self.bore, self.shots) = (rest, others);
            if first.seg as usize == seg {
                return Some((first, (own, first.side)));
            }
        }
        None
    }
}

impl Autumn {
    /// The wood of `arena` in the summer of `age`.
    fn of(
        arena: &Arena,
        light: &LightField,
        (age, traits): (u32, &Traits),
        pose: &SaggedPose,
        ask: Remember,
    ) -> Result<Self> {
        let cut = arena.uncut();
        let bearers = bearing(arena, light, traits)?;
        let whole = |b: &Bearer| cut.is_none_or(|cut| cut.limb(b.limb.key).is_none());
        let twigs = || bearers.limbs.iter().filter(|b| !b.limb.bare);
        let mut bore = room(twigs().count())?;
        let limbs = twigs().filter_map(|b| {
            if !whole(b) {
                bore.push(Bore::cut(b, bearers.spread));
                return None;
            }
            let leaf = b.limb.leaf * bearers.spread_whole;
            let gradient = light.gradient(b.limb.middle);
            let by = LaidBy::new(traits, b.limb, (b.level, gradient), leaf);
            let drawn = b.leaf * bearers.spread;
            bore.push(Bore::of(b.seg, &by, pose.sides[b.seg], drawn));
            Some((b.seg, by))
        });
        let reach = cut.map_or_else(|| crown_reach(&arena.segs, pose), |cut| cut.reach);
        let wood = summer_limbs(arena, pose, age, traits, &ask.canopy)?;
        let crown = (age, ask.canopy.cauline_stem_share, reach);
        let shots = shots(arena, pose, light, wood, crown, traits, limbs)?;
        let paired = traits.opposite_branching > 0.;
        Ok(Self {
            reach,
            flowered: match ask.fruit {
                true => flowered(arena, light, ask.along)?,
                false => Vec::new(),
            },
            bore,
            shots,
            paired,
            cut: None,
        })
    }

    pub(super) fn walk(&self) -> Walk<'_> {
        Walk {
            bore: &self.bore,
            shots: &self.shots,
            paired: self.paired,
        }
    }

    pub(super) fn flowered(&self, key: u64) -> Option<&Flowered> {
        let at = self.flowered.binary_search_by_key(&key, |b| b.key).ok()?;
        Some(&self.flowered[at])
    }

    /// Follows the limbs to where the arena keeps them now, in the same order;
    /// `u32::MAX` is one that is gone.
    pub(super) fn follow(&mut self, now: &[u32]) {
        let (mut from, mut held) = (0, 0);
        let (shots, paired) = (&mut self.shots, self.paired);
        self.bore.retain_mut(|limb| {
            let own = slots(limb.shoots as usize, paired);
            limb.seg = now[limb.seg as usize];
            let stays = limb.seg != u32::MAX;
            if stays {
                shots.copy_within(from..from + own, held);
                held += own;
            }
            from += own;
            stays
        });
        shots.truncate(held);
    }

    /// How readily each node's shoot let last year's flowers form (`response`).
    pub(super) fn lit(&self, tree: &Tree, arena: &Arena, nodes: [&[u32]; 2]) -> Result<Vec<f64>> {
        super::bloom_light::on_nodes(tree, arena, nodes, |i| {
            let then = self.flowered(arena.segs[i].key);
            then.map_or(0., |then| f64::from(then.lit))
        })
    }

    pub(super) fn held(&self) -> usize {
        size_of_val(self)
            + self.flowered.capacity() * size_of::<Flowered>()
            + self.bore.capacity() * size_of::<Bore>()
            + self.shots.capacity() * size_of::<Shot>()
    }
}

/// An empty list with room for so many.
fn room<T>(count: usize) -> Result<Vec<T>> {
    let mut all = Vec::new();
    all.try_reserve_exact(count).map_err(|_| Error::Memory {
        store: "last summer's wood",
        needed: (count * size_of::<T>()) as u64,
    })?;
    Ok(all)
}

/// The limbs of `arena` that flower at their ends, or `along` them too.
fn flowered(arena: &Arena, light: &LightField, along: bool) -> Result<Vec<Flowered>> {
    let lit = Lit::of(arena, light)?;
    let mut ends = room(arena.segs.len())?;
    ends.resize(arena.segs.len(), true);
    for s in arena.segs.iter().filter(|s| s.alive()) {
        if let Some(end) = ends.get_mut(s.parent as usize) {
            *end = false;
        }
    }
    let segs = || arena.segs.iter().enumerate();
    let flower = || segs().filter(|(i, s)| s.alive() && (ends[*i] || along));
    let mut order = room(flower().count())?;
    order.extend(flower().map(|(i, s)| (s.key, i)));
    order.sort_unstable();
    let mut all = room(order.len())?;
    all.extend(order.into_iter().map(|(_, i): (u64, usize)| {
        let s = &arena.segs[i];
        Flowered {
            key: s.key,
            lit: lit.share(i) as f32,
            radius: (s.section / std::f64::consts::PI).sqrt() as f32,
            buds: s.dormant_buds as f32,
            ended: ends[i],
        }
    }));
    Ok(all)
}

/// Fills `places`, which has the room, with where each segment stands now that
/// had the key at its place in `before`: a year drops the dead and keeps the
/// rest in their order.
fn moved(before: &[u64], arena: &Arena, places: &mut Vec<u32>) {
    let mut now = arena.segs.iter().zip(0..).peekable();
    let place = |key: &u64| {
        now.next_if(|(s, _)| s.key == *key)
            .map_or(u32::MAX, |at| at.1)
    };
    places.extend(before.iter().map(place));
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
        let mut autumn = Autumn::of(arena, light, laws, &pose, ask)?;
        let mut keys = room(arena.segs.len())?;
        keys.extend(arena.segs.iter().map(|s| s.key));
        // The memory it takes is refused before the year is grown.
        let mut places = room(keys.len())?;
        drop(pose);
        self.try_grow_to(years)?;
        moved(&keys, self.arena(), &mut places);
        autumn.follow(&places);
        self.arena.autumn = Some(Arc::new(autumn));
        Ok(())
    }
}
