//! Flat parent-first `Vec<Segment>` arena paired with flat `Vec<Cohort>` sidecar
//! (`BENCH-V2-DESIGN.md` §4: zero per-segment heap allocations).

use super::propose::continuation_key;
use super::rng::{flank_at, from_f32, short_way, to_f32, V3};
use super::traits::Traits;
use crate::math::Transcendental;

/// The first internode of a cane supplied partly by the stool.
pub const FLAG_STOOL: u8 = 1 << 5;
pub const FLAG_TERMINAL_ALIVE: u8 = 1 << 0;
pub const FLAG_ALIVE: u8 = 1 << 1;
/// The axis ended at a cut here; a sprout on this segment repeats its order (fn-16).
pub const FLAG_SEVERED: u8 = 1 << 2;
/// Two-bit decussate quarter-turn phase (`0..4`) carried along a continuing axis
/// so successive opposite lateral pairs rotate by 90° within multi-pair flushes
/// and across annual flushes without widening `Segment`.
pub const FLAG_DECUSSATE_SHIFT: u8 = 3;
pub const FLAG_DECUSSATE_MASK: u8 = 0b11 << FLAG_DECUSSATE_SHIFT;

#[inline]
pub const fn decussate_flags(phase: u8) -> u8 {
    (phase & 0b11) << FLAG_DECUSSATE_SHIFT
}

/// Where a limb's level flank stood round it at its birth (`flank_at`), to
/// the quarter turn: the limb's twigs lean to that flank all their life by
/// the way round they took to it first (`from_birth`).
const FLAG_FLANK_SHIFT: u8 = 6;

pub fn flank_flags(flank: f64) -> u8 {
    let quarter = (flank / std::f64::consts::FRAC_PI_2).round() as i64;
    (quarter.rem_euclid(4) as u8) << FLAG_FLANK_SHIFT
}

/// The five bits over a limb's years of debt, which stay below 8: how often
/// its level flank has gone the whole way round since its birth.
const FLANK_TURNS_SHIFT: u8 = 3;
const DEBT_MASK: u8 = (1 << FLANK_TURNS_SHIFT) - 1;
/// A limb whose heading runs less level than this has no flank to keep count
/// of: the lean of its twigs is faint, and starts afresh.
const PLUMB: f64 = 0.03;

#[derive(Debug, Clone, Copy)]
pub struct Cohort {
    pub birth_year: u16,
    pub shoot_count: u32,
    pub leaf_area: f64,
    pub wood_vol: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Segment {
    pub parent: u32, // u32::MAX for root collar
    pub key: u64,
    /// Signed competitive tendency, inherited along the axis and renewed at forks.
    pub drive: f32,
    /// Fraction of potential growth carried by this axis and its descendants.
    /// Kept independent of physiological age, whose vigor exponent can be near zero.
    pub recruitment: f32,
    pub base: [f32; 3],
    pub tip: [f32; 3],
    pub heading: [f32; 3],
    pub side: [f32; 3],
    pub length: f64,
    pub path_len: f64,
    pub section: f64,
    pub sapwood: f64,
    pub pa: f64,
    pub peak_distal_leaf: f64,
    pub dormant_buds: f64,
    pub cohort_start: u32,
    pub cohort_len: u16,
    pub birth_year: u16,
    /// Years on end the limb from here out has not paid its way (`debt`), and
    /// how often its flank went round (`flank_turned`).
    pub debt_years: u8,
    pub order: u8,
    pub flags: u8,
    /// Release of dormant buds near a cut: 255 at the cut, halved each year,
    /// and 0 on a tree never cut (fn-16). It fills the struct's spare byte.
    pub wound: u8,
}

impl Segment {
    pub fn drive_draw(key: u64) -> f32 {
        (2.0 * super::rng::unit_f64(key ^ 0x4452_4956) - 1.0) as f32
    }

    pub fn child_drive(&self, key: u64, order: u8) -> f32 {
        let renewal = if order == self.order { 0.035 } else { 0.75 };
        let draw = Self::drive_draw(key);
        self.drive + renewal * (draw - self.drive)
    }

    pub fn extension(&self, traits: &Traits, mc: &super::ModelConstants) -> f64 {
        let drive = f64::from(self.drive) * traits.branch_activity();
        let v = traits.vigor(self.pa, mc);
        let gain = if self.order == 1 {
            // Winner-take-all primary scaffold race: vigorous primary boughs visibly
            // outgrow subordinate neighbors in both reach and pipe-model girth while
            // staying strictly bounded (`<= 1.351`) for sympodial sister continuity.
            let race = 0.54 - 0.24 * traits.whorl_strength;
            1.0 + race * drive * (0.65 + 0.35 * (1.0 - v))
        } else if self.order > 1 {
            1.0 + 0.34 * drive * (0.35 + 0.65 * (1.0 - v))
        } else {
            // Keep main-stem extension weakly coupled to root `drive` at pa = 0
            // so height stays driven by orthogonal genotype vigor, not 1D drive.
            1.0 + 0.40 * drive * (1.0 - v)
        };
        f64::from(self.recruitment) * v * gain
    }

    /// Extension factor accounting for basal trunk reiteration `reit in [0, 1]`.
    /// Bit-identical to `extension` when `reit <= 0.0`; blends the `order == 1`
    /// primary-scaffold race gain smoothly toward trunk dynamics while preserving
    /// natural dominant/subordinate stem variety across the clump.
    pub fn extension_with_reiter(
        &self,
        reit: f64,
        traits: &Traits,
        mc: &super::ModelConstants,
    ) -> f64 {
        if reit <= 0.0 || self.order == 0 {
            return self.extension(traits, mc);
        }
        let drive = f64::from(self.drive) * traits.branch_activity();
        let v = traits.vigor(self.pa, mc);
        let gain_lat = if self.order == 1 {
            let race = 0.54 - 0.24 * traits.whorl_strength;
            1.0 + race * drive * (0.65 + 0.35 * (1.0 - v))
        } else {
            1.0 + 0.34 * drive * (0.35 + 0.65 * (1.0 - v))
        };
        let gain_stem = 1.0 + 0.40 * drive * (1.0 - v);
        let gain = gain_lat + 0.5 * reit * (gain_stem - gain_lat);
        f64::from(self.recruitment) * v * gain
    }

    #[inline]
    pub(super) fn early_release(&self, reiter: &[f64], reit: f64, traits: &Traits) -> f64 {
        if self.parent == u32::MAX {
            traits.basal_bud_release
        } else if reit > 0. && reiter.get(self.parent as usize).copied().unwrap_or(0.) == 0. {
            traits.basal_bud_release * reit
        } else {
            0.
        }
    }

    #[inline]
    pub fn is_cane(&self) -> bool {
        self.flags & FLAG_STOOL != 0
    }

    #[inline]
    pub fn bearer_share(&self, traits: &Traits) -> f64 {
        if self.is_cane() {
            1. - traits.basal_stool_spread
        } else {
            1.
        }
    }

    #[inline]
    pub fn alive(&self) -> bool {
        self.flags & FLAG_ALIVE != 0
    }
    #[inline]
    pub fn terminal_alive(&self) -> bool {
        self.flags & FLAG_TERMINAL_ALIVE != 0
    }
    #[inline]
    pub fn decussate_phase(&self) -> u8 {
        (self.flags & FLAG_DECUSSATE_MASK) >> FLAG_DECUSSATE_SHIFT
    }
    #[inline]
    pub fn flank_at_birth(&self) -> f64 {
        f64::from(self.flags >> FLAG_FLANK_SHIFT) * std::f64::consts::FRAC_PI_2
    }
    /// How far the limb's level flank has turned round it since its birth, in
    /// radians: more than half a turn is told from less the other way.
    pub fn flank_turned(&self) -> f64 {
        let turns = self.debt_years as i8 >> FLANK_TURNS_SHIFT;
        self.flank_from_birth() + std::f64::consts::TAU * f64::from(turns)
    }
    fn flank_from_birth(&self) -> f64 {
        let flank = flank_at(self.heading_v3(), self.side_v3());
        short_way(flank - self.flank_at_birth())
    }
    /// Turns the limb to `heading` and `side`, and keeps count of its flank.
    pub fn face(&mut self, heading: V3, side: V3) {
        let was = self.flank_turned();
        (self.heading, self.side) = (to_f32(heading), to_f32(side));
        let now = self.flank_from_birth();
        let turns = if heading[0].hypot_fixed(heading[1]) < PLUMB {
            0.0
        } else {
            let on = was + short_way(now - was);
            ((on - now) / std::f64::consts::TAU)
                .round()
                .clamp(-16.0, 15.0)
        };
        self.debt_years = self.debt() | ((turns as i8) << FLANK_TURNS_SHIFT) as u8;
    }
    #[inline]
    pub fn debt(&self) -> u8 {
        self.debt_years & DEBT_MASK
    }
    /// A year in debt on top of the ones before it, or none left.
    pub fn owe(&mut self, more: bool) {
        let years = if more {
            (self.debt() + 1).min(DEBT_MASK)
        } else {
            0
        };
        self.debt_years = self.debt_years & !DEBT_MASK | years;
    }
    #[inline]
    pub fn base_v3(&self) -> V3 {
        from_f32(self.base)
    }
    #[inline]
    pub fn tip_v3(&self) -> V3 {
        from_f32(self.tip)
    }
    #[inline]
    pub fn heading_v3(&self) -> V3 {
        from_f32(self.heading)
    }
    #[inline]
    pub fn side_v3(&self) -> V3 {
        from_f32(self.side)
    }
    #[inline]
    pub fn midpoint_v3(&self) -> V3 {
        let b = self.base_v3();
        let t = self.tip_v3();
        [
            0.5 * (b[0] + t[0]),
            0.5 * (b[1] + t[1]),
            0.5 * (b[2] + t[2]),
        ]
    }
}

/// Flat per-segment cohort staging buffer avoiding `Vec<Vec<Cohort>>` heap churn.
#[derive(Debug, Default)]
pub struct FlatCohorts {
    pub items: Vec<Cohort>,
    pub ranges: Vec<(u32, u16)>,
}

impl FlatCohorts {
    #[inline]
    pub fn slice(&self, idx: usize) -> &[Cohort] {
        let (start, len) = self.ranges[idx];
        let s = start as usize;
        &self.items[s..s + usize::from(len)]
    }

    #[inline]
    pub fn clear_seg(&mut self, idx: usize) {
        self.ranges[idx] = (0, 0);
    }

    pub fn push_slice(&mut self, cohorts: &[Cohort]) -> (u32, u16) {
        let start = self.items.len() as u32;
        self.items.extend_from_slice(cohorts);
        (start, cohorts.len() as u16)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Arena {
    pub segs: Vec<Segment>,
    pub cohorts: Vec<Cohort>,
    /// Water-storing parenchyma within each segment's `section`, m2, in the
    /// order of `segs`. A segment past its end holds none, and a tree that
    /// deposits none leaves it empty.
    pub storage: Vec<f64>,
    pub scars: Vec<super::storage::Scar>,
    /// The dead limbs that still stand on the living wood, each piece after
    /// what bears it.
    pub dead: Vec<super::dead::DeadPiece>,
    /// Their yearly rings, one piece's after another's.
    pub dead_rings: Vec<u8>,
    /// Basal trunk reiteration identity in `[0, 1]` for each segment, in the
    /// order of `segs`. A segment past its end holds `0.0`, and a tree with
    /// `basitony == 0` leaves it empty.
    pub reiter: Vec<f64>,
    /// Endpoints before annual creep. Only trees that can form aerial
    /// roots need the original wood frame to anchor them through time.
    pub root_frames: Vec<[[f32; 3]; 2]>,
    /// What cuts left of the limbs' twigs, by segment and then by run; both
    /// empty on a tree never cut.
    pub trims: Vec<super::trim::Trim>,
    pub twig_ends: Vec<super::trim::TwigEnd>,
    /// What ended them.
    pub saws: Vec<super::trim::Stroke>,
    /// What each segment gained in each year.
    pub rings: super::rings::Rings,
    /// The faces cuts left; empty on a tree never cut.
    pub sawn: Vec<super::rings::Sawn>,
    /// The tree that stood before them.
    pub stood: crate::tree::Before,
    /// What this year's leaves were laid by, where a cut came after them.
    pub unfolded: Option<std::sync::Arc<super::unfolded::Unfolded>>,
    /// Last summer's wood, by which its twigs stand until spring is over.
    pub autumn: Option<std::sync::Arc<super::autumn::Autumn>>,
}

impl Arena {
    /// Last summer's wood, on a tree that `keeps` its twigs as they were then.
    pub(crate) fn last_summer(&self, keeps: bool) -> Option<&super::autumn::Autumn> {
        let last = self.autumn.as_deref();
        last.filter(|last| last.cut.unwrap_or(keeps))
    }

    #[inline]
    pub fn seg_cohorts(&self, idx: usize) -> &[Cohort] {
        let s = &self.segs[idx];
        let start = s.cohort_start as usize;
        let end = start + usize::from(s.cohort_len);
        &self.cohorts[start..end]
    }

    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn seg_leaf_area(&self, idx: usize) -> f64 {
        self.seg_cohorts(idx).iter().map(|c| c.leaf_area).sum()
    }

    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn seg_fine_vol(&self, idx: usize) -> f64 {
        self.seg_cohorts(idx).iter().map(|c| c.wood_vol).sum()
    }

    /// Parenchyma area within segment `idx`'s section.
    #[inline]
    pub fn seg_storage(&self, idx: usize) -> f64 {
        self.storage.get(idx).copied().unwrap_or(0.0)
    }

    /// Basal trunk reiteration identity in `[0, 1]` for segment `idx`.
    #[inline]
    pub fn seg_reiter(&self, idx: usize) -> f64 {
        self.reiter.get(idx).copied().unwrap_or(0.0)
    }

    /// Trunk-reiteration identity for pass-2 reach, clearing, and renewal:
    /// `0.0` when `reiter` is empty (dormant), `1.0` on the original `order == 0`
    /// trunk once basal stems exist (so a taller basal sister flipping `is_main`
    /// never clips or self-prunes the original trunk), else `seg_reiter(idx)`.
    #[inline]
    pub fn stem_reiter(&self, idx: usize) -> f64 {
        if self.reiter.is_empty() {
            0.0
        } else if self.segs[idx].order == 0 {
            1.0
        } else {
            self.seg_reiter(idx)
        }
    }

    /// Takes a year's solved parenchyma areas, which lead with one entry for
    /// each segment the arena held when they were solved.
    pub fn commit_storage(&mut self, solved: &[f64]) {
        if !solved.is_empty() {
            let held = self.segs.len().min(solved.len());
            self.storage.clear();
            self.storage.extend_from_slice(&solved[..held]);
        }
    }

    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn seg_shoots(&self, idx: usize) -> u32 {
        self.seg_cohorts(idx).iter().map(|c| c.shoot_count).sum()
    }

    /// Drops up to `count` leafy shoots off segment `i`, the oldest first, and
    /// returns how many went.
    pub(super) fn drop_shoots(&mut self, i: usize, count: u64) -> u64 {
        let start = self.segs[i].cohort_start as usize;
        let cohorts = start..start + usize::from(self.segs[i].cohort_len);
        let mut went = 0;
        for c in &mut self.cohorts[cohorts] {
            let drop = u64::from(c.shoot_count).min(count - went) as u32;
            if drop > 0 {
                let left = f64::from(c.shoot_count - drop) / f64::from(c.shoot_count);
                c.shoot_count -= drop;
                c.leaf_area *= left;
                c.wood_vol *= left;
                went += u64::from(drop);
            }
        }
        went
    }

    /// Rebuild flat `Vec<Cohort>` sidecar from per-segment temporary lists.
    pub fn replace_all_cohorts(&mut self, per_seg: Vec<Vec<Cohort>>) {
        debug_assert_eq!(per_seg.len(), self.segs.len());
        let total: usize = per_seg.iter().map(Vec::len).sum();
        let mut flat = Vec::with_capacity(total);
        for (seg, list) in self.segs.iter_mut().zip(per_seg) {
            seg.cohort_start = flat.len() as u32;
            seg.cohort_len = list.len() as u16;
            flat.extend(list);
        }
        self.cohorts = flat;
    }

    /// Rebuild `self.cohorts` in one linear pass from `flat` plus optional new
    /// `birth_year` shoots (`add_shoots[i]`), with zero per-segment heap allocations.
    pub fn commit_flat_cohorts(
        &mut self,
        flat: &FlatCohorts,
        add_shoots: &[u32],
        birth_year: u16,
        a_f: f64,
        v_f: f64,
    ) {
        debug_assert_eq!(flat.ranges.len(), self.segs.len());
        let extra_cap = add_shoots.iter().filter(|&&n| n > 0).count();
        let mut out = Vec::with_capacity(flat.items.len() + extra_cap);
        for (i, seg) in self.segs.iter_mut().enumerate() {
            let start = out.len();
            out.extend_from_slice(flat.slice(i));
            let add = add_shoots.get(i).copied().unwrap_or(0);
            if add > 0 {
                let add_a = f64::from(add) * a_f;
                let add_v = f64::from(add) * v_f;
                if let Some(c) = out[start..].iter_mut().find(|c| c.birth_year == birth_year) {
                    c.shoot_count += add;
                    c.leaf_area += add_a;
                    c.wood_vol += add_v;
                } else {
                    out.push(Cohort {
                        birth_year,
                        shoot_count: add,
                        leaf_area: add_a,
                        wood_vol: add_v,
                    });
                }
            }
            seg.cohort_start = start as u32;
            seg.cohort_len = (out.len() - start) as u16;
        }
        self.cohorts = out;
    }

    /// Compact dead segments in place, preserving strict parent-first order. The
    /// cohorts must lie in the segments' order, as every commit leaves them.
    pub fn compact_dead(&mut self) {
        let n = self.segs.len();
        let mut remap = vec![u32::MAX; n];
        let (mut kept, mut held) = (0, 0);
        let mut live = self.segs.iter().map(Segment::alive);
        self.storage.retain(|_| live.next().unwrap());
        if !self.root_frames.is_empty() {
            let mut live = self.segs.iter().map(Segment::alive);
            self.root_frames.retain(|_| live.next().unwrap());
        }
        if !self.reiter.is_empty() {
            let mut live_r = self.segs.iter().map(Segment::alive);
            self.reiter.retain(|_| live_r.next().unwrap());
        }
        for i in 0..n {
            if !self.segs[i].alive() {
                continue;
            }
            remap[i] = kept as u32;
            let mut s = self.segs[i];
            if s.parent != u32::MAX {
                s.parent = remap[s.parent as usize];
            }
            let start = s.cohort_start as usize;
            let len = usize::from(s.cohort_len);
            self.cohorts.copy_within(start..start + len, held);
            s.cohort_start = held as u32;
            held += len;
            self.segs[kept] = s;
            kept += 1;
        }
        self.segs.truncate(kept);
        self.cohorts.truncate(held);
        self.scars.retain_mut(|scar| {
            scar.parent = remap[scar.parent as usize];
            scar.parent != u32::MAX
        });
        self.dead_follow(&remap);
        self.trims.retain_mut(|trim| {
            trim.seg = remap[trim.seg as usize];
            trim.seg != u32::MAX
        });
        self.sawn.retain_mut(|face| {
            face.seg = remap[face.seg as usize];
            face.seg != u32::MAX
        });
        self.rings.retain(|i| remap[i] != u32::MAX);
        if let Some(autumn) = &mut self.autumn {
            std::sync::Arc::make_mut(autumn).follow(&remap);
        }
        self.twig_ends.retain_mut(|end| {
            end.seg = remap[end.seg as usize];
            end.seg != u32::MAX
        });
    }
}

/// Merge new sprays into the unique `(bearer, birth_year)` slot (at most one per year).
pub fn merge_year_cohort(
    list: &mut Vec<Cohort>,
    birth_year: u16,
    add_shoots: u32,
    a_f: f64,
    v_f: f64,
) {
    if add_shoots == 0 {
        return;
    }
    let add_a = f64::from(add_shoots) * a_f;
    let add_v = f64::from(add_shoots) * v_f;
    if let Some(c) = list.iter_mut().find(|c| c.birth_year == birth_year) {
        c.shoot_count += add_shoots;
        c.leaf_area += add_a;
        c.wood_vol += add_v;
    } else {
        list.push(Cohort {
            birth_year,
            shoot_count: add_shoots,
            leaf_area: add_a,
            wood_vol: add_v,
        });
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ArenaStocks {
    pub b_wood: f64,
    pub b_fine: f64,
    pub b_croot: f64,
    pub b_leaf: f64,
    pub b_froot: f64,
    pub total: f64,
}

pub fn compute_arena_stocks(arena: &Arena, traits: &Traits) -> ArenaStocks {
    let rho_c = traits.rho_c();
    let rho_st = traits.rho_storage_c();
    let mut b_wood = 0.0;
    let mut b_fine = 0.0;
    let mut b_leaf = 0.0;
    for (i, s) in arena.segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        let st = arena.seg_storage(i);
        b_wood += (s.section - st) * s.length * rho_c + st * s.length * rho_st;
        b_fine += arena.seg_fine_vol(i) * rho_c;
        b_leaf += arena.seg_leaf_area(i) * traits.lma_c;
    }
    let b_croot = (b_wood + b_fine) * traits.coarse_root_ratio;
    let b_froot = b_leaf * traits.fine_root_ratio;
    ArenaStocks {
        b_wood,
        b_fine,
        b_croot,
        b_leaf,
        b_froot,
        total: b_wood + b_fine + b_croot + b_leaf + b_froot,
    }
}

/// Identify the main stem: from the root collar (`seg 0`) to the highest living
/// tip, and on along that axis to its own end, however it hangs.
pub fn mark_main_stem(segs: &[Segment]) -> Vec<bool> {
    try_mark_main_stem(segs).expect("native main stem allocation")
}

/// Whether `s` carries its `parent`'s axis on: as its own bud's next piece, or
/// as a sprout that repeats an axis a cut ended.
fn carries_on(parent: &Segment, s: &Segment) -> bool {
    s.key == continuation_key(parent.key, s.birth_year)
        || (parent.flags & FLAG_SEVERED != 0 && s.order == parent.order)
}

/// The living pieces that carry the axis of `segs[from]` on to its end, each
/// the thickest where a cut left several.
fn axis_beyond(segs: &[Segment], from: usize) -> crate::Result<Vec<usize>> {
    let refused = |pieces: usize| {
        move |_| crate::Error::Memory {
            store: "skeleton",
            needed: (pieces * std::mem::size_of::<usize>()) as u64,
        }
    };
    // Where each piece from `from` on is carried to; itself where it ends.
    let mut next: Vec<usize> = Vec::new();
    let pieces = segs.len() - from;
    next.try_reserve_exact(pieces).map_err(refused(pieces))?;
    next.extend(from..segs.len());
    for (i, s) in segs.iter().enumerate().skip(from + 1) {
        let p = s.parent as usize;
        if s.parent == u32::MAX || p < from || !s.alive() || !carries_on(&segs[p], s) {
            continue;
        }
        let known = next[p - from];
        if known == p || s.section > segs[known].section {
            next[p - from] = i;
        }
    }
    let mut beyond = Vec::new();
    let mut at = from;
    while next[at - from] != at {
        at = next[at - from];
        beyond.try_reserve(1).map_err(refused(beyond.len() + 1))?;
        beyond.push(at);
    }
    Ok(beyond)
}

/// Fallible geometric main-stem identification returning `Error::Memory` on OOM.
pub fn try_mark_main_stem(segs: &[Segment]) -> crate::Result<Vec<bool>> {
    let mut is_main = Vec::new();
    is_main
        .try_reserve_exact(segs.len())
        .map_err(|_| crate::Error::Memory {
            store: "skeleton",
            needed: segs.len() as u64,
        })?;
    is_main.resize(segs.len(), false);
    let mut best_tip: Option<usize> = None;
    let mut best_z = f64::NEG_INFINITY;
    let mut best_t = -1.0f64;
    for (i, s) in segs.iter().enumerate() {
        if !s.alive() {
            continue;
        }
        let tz = f64::from(s.tip[2]);
        if tz > best_z + 1e-6 || ((tz - best_z).abs() <= 1e-6 && s.section > best_t) {
            best_z = tz;
            best_t = s.section;
            best_tip = Some(i);
        }
    }
    if let Some(tip) = best_tip {
        for i in axis_beyond(segs, tip)? {
            is_main[i] = true;
        }
    }
    let mut cur = best_tip;
    while let Some(idx) = cur {
        is_main[idx] = true;
        cur = if segs[idx].parent == u32::MAX {
            None
        } else {
            Some(segs[idx].parent as usize)
        };
    }
    Ok(is_main)
}
