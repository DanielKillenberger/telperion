//! Prototype (`forest-averages-from-the-growth-law`): what the grower keeps,
//! and how much of it a coarser counting size could carry as counts.
use super::arena::Arena;
use super::engine::GrowthSession;
use super::propose::continuation_key;
use super::rng::{norm, sub, V3};
use super::traits::ModelConstants;
use crate::presets::Family;

mod gather;
pub mod race;
#[cfg(test)]
mod tests;
pub use gather::places;
pub(super) use gather::{gather, hang};

/// What a bough's own future, by the law's yearly steps, says about counting it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    /// Nothing: its size today decides.
    Any,
    /// It is counted only if it will stay shorter than the counting size.
    Short,
    /// It is counted with boughs that will grow about as long.
    Alike,
}

/// How large a piece of the crown is counted rather than resolved. The
/// default is today's grower.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Counting {
    /// Side of a light cell, metres.
    pub cell: f64,
    /// Boughs of one axis shorter than this and together in one cell of this
    /// size are carried as one and a count, metres; 0 resolves them all.
    pub bough: f64,
    /// The first year boughs are counted in, and the years from one count to
    /// the next.
    pub from: u32,
    pub every: u32,
    /// Years a bough is resolved before it is counted.
    pub settled: u32,
    pub fate: Fate,
    /// Boughs whose own draws are made afresh, all else held: what is left
    /// unknown of a tree when they are not resolved.
    pub redraw: Option<&'static Redraw>,
}

#[derive(Debug, PartialEq)]
pub struct Redraw {
    pub boughs: std::collections::HashSet<u64>,
    pub salt: u64,
}

impl Counting {
    /// Today's grower.
    pub const RESOLVED: Self = Self {
        cell: super::light::CELL,
        bough: 0.0,
        from: 0,
        every: 1,
        settled: 0,
        fate: Fate::Any,
        redraw: None,
    };

    pub fn cells(cell: f64) -> Self {
        Self {
            cell,
            ..Self::default()
        }
    }

    pub fn boughs(bough: f64) -> Self {
        Self {
            bough,
            ..Self::default()
        }
    }

    pub(super) fn due(&self, year: u32) -> bool {
        self.bough > 0.0 && year >= self.from && (year - self.from) % self.every == 0
    }

    /// The key a new side axis draws from.
    #[inline]
    pub(super) fn drawn(&self, key: u64) -> u64 {
        match self.redraw {
            Some(r) if r.boughs.contains(&key) => super::rng::key_mix(key, r.salt, 0, 0),
            _ => key,
        }
    }
}

impl Default for Counting {
    fn default() -> Self {
        Self::RESOLVED
    }
}

/// A session as the pipeline begins one for this family.
pub fn session(family: &Family, counting: Counting) -> GrowthSession {
    let traits = family.traits.to_traits();
    let mc = ModelConstants {
        counting,
        ..ModelConstants::default()
    };
    GrowthSession::begin(traits, mc, u64::from(family.skeleton.seed))
}

/// A tree as this prototype compares it, read off the grower's segments
/// before any twig is built.
#[derive(Debug, Clone, Default)]
pub struct Shape {
    pub height: f64,
    /// Mean of the two horizontal extents.
    pub width: f64,
    pub leaf_area: f64,
    pub wood_volume: f64,
    pub segments: usize,
    /// Leaf area and the point it is counted at.
    pub leaves: Vec<(V3, f64)>,
}

pub fn shape(session: &GrowthSession) -> Shape {
    let arena = session.arena();
    let mut out = Shape::default();
    let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
    for (i, s) in arena.segs.iter().enumerate().filter(|(_, s)| s.alive()) {
        let mut reach = |tip: V3| {
            (0..3).for_each(|a| {
                low[a] = low[a].min(tip[a]);
                high[a] = high[a].max(tip[a]);
            })
        };
        reach(s.tip_v3());
        let (area, copies) = (arena.seg_leaf_area(i), arena.copies(i));
        out.leaf_area += copies * area;
        out.wood_volume += copies * (s.section * s.length + arena.seg_fine_vol(i));
        out.segments += 1;
        if area > 0.0 {
            let from = out.leaves.len();
            match arena.counts.get(i) {
                Some(count) => hang(count, s.key, s.midpoint_v3(), area, &mut out.leaves),
                None => out.leaves.push((s.midpoint_v3(), area)),
            }
            out.leaves[from..].iter().for_each(|&(at, _)| reach(at));
        }
    }
    out.height = high[2];
    out.width = 0.5 * (high[0] - low[0] + high[1] - low[1]);
    out
}

/// Keys of the largest boughs whose whole extent stays under `size`.
pub fn small_boughs(session: &GrowthSession, size: f64) -> std::collections::HashSet<u64> {
    let arena = session.arena();
    let reach = reaches(arena);
    let mut inside = vec![false; arena.segs.len()];
    let mut out = std::collections::HashSet::new();
    for (i, s) in arena.segs.iter().enumerate().filter(|(_, s)| s.alive()) {
        let held = s.parent != u32::MAX && inside[s.parent as usize];
        let foot = !held && starts_axis(arena, i) && reach[i] < size;
        inside[i] = held || foot;
        if foot {
            out.insert(s.key);
        }
    }
    out
}

/// The wood held in boughs whose whole extent from their own foot stays
/// under each size: segments, leaf area and axes of the largest such boughs.
#[derive(Debug, Clone, Default)]
pub struct Census {
    pub segments: usize,
    pub leaf_area: f64,
    pub height: f64,
    /// Per size: segments, leaf area and boughs under it.
    pub under: Vec<(usize, f64, usize)>,
}

fn starts_axis(arena: &Arena, i: usize) -> bool {
    let s = &arena.segs[i];
    s.parent != u32::MAX
        && s.key != continuation_key(arena.segs[s.parent as usize].key, s.birth_year)
}

/// How far each side axis and all it bears reach from its own foot.
fn reaches(arena: &Arena) -> Vec<f64> {
    let n = arena.segs.len();
    let live = |i: usize| arena.segs[i].alive();
    let mut reach = vec![0.0f64; n];
    let feet: Vec<V3> = arena.segs.iter().map(|s| s.base_v3()).collect();
    for i in (0..n).filter(|&i| live(i)) {
        let tip = arena.segs[i].tip_v3();
        let mut at = i;
        loop {
            if starts_axis(arena, at) {
                reach[at] = reach[at].max(norm(sub(tip, feet[at])));
            }
            match arena.segs[at].parent {
                u32::MAX => break,
                p => at = p as usize,
            }
        }
    }
    reach
}

pub fn census(arena: &Arena, sizes: &[f64]) -> Census {
    let n = arena.segs.len();
    let live = |i: usize| arena.segs[i].alive();
    let reach = reaches(arena);
    let mut out = Census::default();
    let mut inside = vec![vec![false; n]; sizes.len()];
    out.under = vec![(0, 0.0, 0); sizes.len()];
    for i in (0..n).filter(|&i| live(i)) {
        let s = &arena.segs[i];
        let area = arena.seg_leaf_area(i);
        out.segments += 1;
        out.leaf_area += area;
        out.height = out.height.max(f64::from(s.tip[2]));
        for (k, &size) in sizes.iter().enumerate() {
            let held = s.parent != u32::MAX && inside[k][s.parent as usize];
            let foot = !held && starts_axis(arena, i) && reach[i] < size;
            inside[k][i] = held || foot;
            if inside[k][i] {
                out.under[k].0 += 1;
                out.under[k].1 += area;
                out.under[k].2 += usize::from(foot);
            }
        }
    }
    out
}

/// The longest an axis in this state can still grow in open light, by the
/// law's own yearly step: its cap each year while its age advances.
pub fn reach_bound(pa: f64, recruitment: f64, gain: f64, t: &super::Traits) -> f64 {
    let mc = ModelConstants::default();
    let (mut pa, mut sum) = (pa, 0.0);
    while pa < 1.0 {
        let step = t.shoot_max_m * recruitment * t.vigor(pa, &mc) * gain;
        if step < mc.min_flush_m {
            break;
        }
        sum += step;
        pa = t.pa_step_yr(pa, &mc);
    }
    sum
}

/// Axes, segments and leaf area by order; the axes the law itself bounds
/// under each size at birth; laterals borne by one year's flush.
pub fn kinds(session: &GrowthSession, sizes: &[f64]) -> String {
    let (arena, t) = (session.arena(), session.traits());
    let mut order = vec![(0usize, 0usize, 0.0f64); 8];
    let mut bound = vec![(0usize, 0usize); sizes.len()];
    let mut held: Vec<Vec<bool>> = vec![vec![false; arena.segs.len()]; sizes.len()];
    let mut borne = std::collections::HashMap::<(u32, u16), usize>::new();
    let mut segments = 0;
    for (i, s) in arena.segs.iter().enumerate().filter(|(_, s)| s.alive()) {
        segments += 1;
        let o = &mut order[usize::from(s.order).min(7)];
        let foot = i > 0 && starts_axis(arena, i);
        o.0 += usize::from(foot);
        o.1 += 1;
        o.2 += arena.seg_leaf_area(i);
        if foot {
            *borne.entry((s.parent, s.birth_year)).or_default() += 1;
        }
        for (k, &size) in sizes.iter().enumerate() {
            let above = i > 0 && held[k][s.parent as usize];
            let rec = f64::from(s.recruitment);
            let small = foot && s.length + reach_bound(s.pa, rec, 1.0, t) < size;
            held[k][i] = above || small;
            bound[k].0 += usize::from(held[k][i]);
            bound[k].1 += usize::from(small && !above);
        }
    }
    let per = borne.values().sum::<usize>() as f64 / borne.len().max(1) as f64;
    let orders = order
        .iter()
        .map(|o| format!("{}ax/{}s/{:.0}m2", o.0, o.1, o.2));
    let bounds = bound
        .iter()
        .map(|b| format!("{}%/{}b", b.0 * 100 / segments, b.1));
    format!(
        "orders {} | by law under size {} | {per:.1} living laterals a flush",
        orders.collect::<Vec<_>>().join(" "),
        bounds.collect::<Vec<_>>().join(" ")
    )
}

/// Segments left if every lateral were merged with the others born on the
/// same (merged) axis, in the same cell and the same span of years.
pub fn merged(arena: &Arena, size: f64, years: u16) -> (usize, usize) {
    use super::rng::key_mix;
    use std::collections::HashSet;
    let n = arena.segs.len();
    let mut group = vec![0u64; n];
    let (mut axes, mut segments) = (HashSet::new(), HashSet::new());
    for (i, s) in arena.segs.iter().enumerate().filter(|(_, s)| s.alive()) {
        group[i] = if s.parent == u32::MAX {
            1
        } else if starts_axis(arena, i) {
            let c = s.base.map(|v| (f64::from(v) / size).floor() as i64 as u64);
            let cell = key_mix(c[0], c[1], c[2], 0);
            key_mix(
                group[s.parent as usize],
                cell,
                u64::from(s.birth_year / years),
                1,
            )
        } else {
            group[s.parent as usize]
        };
        axes.insert(group[i]);
        segments.insert((group[i], s.birth_year));
    }
    (axes.len(), segments.len())
}

/// Milliseconds spent in the yearly step's parts since the last call: light,
/// assimilation, turnover, upkeep sections, sinks, solver, commit, creep.
/// All zero without the `growth-clock` feature.
pub fn clock() -> [f64; 8] {
    #[cfg(feature = "growth-clock")]
    return SPENT.take();
    #[cfg(not(feature = "growth-clock"))]
    [0.0; 8]
}

#[cfg(feature = "growth-clock")]
thread_local! {
    static SPENT: std::cell::Cell<[f64; 8]> = const { std::cell::Cell::new([0.0; 8]) };
}

/// Times the parts of one yearly step; compiles to nothing without
/// `growth-clock`, so the library never reads a clock.
pub(super) struct Laps {
    #[cfg(feature = "growth-clock")]
    since: std::time::Instant,
}

impl Laps {
    pub(super) fn start() -> Self {
        Self {
            #[cfg(feature = "growth-clock")]
            since: std::time::Instant::now(),
        }
    }

    pub(super) fn lap(&mut self, part: usize) {
        #[cfg(feature = "growth-clock")]
        {
            let mut spent = SPENT.get();
            spent[part] += self.since.elapsed().as_secs_f64() * 1e3;
            SPENT.set(spent);
            self.since = std::time::Instant::now();
        }
        let _ = part;
    }
}
