//! What a cut leaves of the fine twigs. A twig is laid from its limb's key at
//! every drawing, so the cut leaves two records beside the limbs: where each
//! twig it met ends, and the share of its shoots each limb keeps. The region
//! is not kept, since the limbs move with the seasons and with growth.
use super::arena::{mark_main_stem, Arena, Cohort, Segment};
use super::convert::LimbWood;
use super::damage::{borne_leaf, carbon, drain, remember, sapwood, thin, wound, CutOutcome};
use super::foliage_pack::CarriedBearer;
use super::light::LightField;
use super::rng::{key_mix, norm, sub, V3};
use super::sag::SaggedPose;
use super::setting::Placed;
use super::solid::Solid;
use super::traits::{round_half_up_u32, ModelConstants, Traits};
use super::twig_steer::{leaf_persistence, node_spacing};
use super::twigs::{append_carried_twigs, bears_by};
use crate::math::sort_by;
use crate::pipeline::SLIVER_M;
use crate::tree::Tree;
use crate::Result;

/// A twig a cut ended, and the metres of it that stay from its foot; none
/// where it is gone. What stood on it beyond goes with it.
#[derive(Debug, Clone, Copy)]
pub struct TwigEnd {
    pub seg: u32,
    pub length: f32,
    /// The key the twig is drawn from.
    pub run: u64,
}

/// The share of its shoots a cut left a limb, of those it would bear whole.
#[derive(Debug, Clone, Copy)]
pub struct Trim {
    pub seg: u32,
    pub share: f32,
}

impl Arena {
    /// The share of its shoots segment `i` keeps: one where no cut met them.
    pub(super) fn trim_share(&self, i: usize) -> f64 {
        let at = self.trims.binary_search_by_key(&(i as u32), |t| t.seg);
        at.map_or(1.0, |at| f64::from(self.trims[at].share))
    }

    /// What is left of `whole` shoots on segment `i`. A limb that kept a leafy
    /// twig keeps a shoot to clothe it.
    pub(super) fn trimmed_shoots(&self, i: usize, whole: u32) -> u32 {
        let share = self.trim_share(i);
        if share == 1.0 {
            return whole;
        }
        let least = u32::from(share > 0.0).min(whole);
        round_half_up_u32(share * f64::from(whole)).max(least)
    }

    pub(super) fn seg_twig_ends(&self, i: usize) -> &[TwigEnd] {
        let from = self.twig_ends.partition_point(|e| e.seg < i as u32);
        let ends = &self.twig_ends[from..];
        &ends[..ends.partition_point(|e| e.seg == i as u32)]
    }

    /// Adds `ends`, the shorter where a twig has two.
    fn end_twigs(&mut self, ends: Vec<TwigEnd>) {
        self.twig_ends.extend(ends);
        sort_by(&mut self.twig_ends, |a, b| {
            let run = (a.seg, a.run).cmp(&(b.seg, b.run));
            run.then(a.length.total_cmp(&b.length))
        });
        self.twig_ends.dedup_by_key(|e| (e.seg, e.run));
    }

    fn trim_to(&mut self, i: usize, kept: f64) {
        let (seg, share) = (i as u32, kept as f32);
        match self.trims.binary_search_by_key(&seg, |t| t.seg) {
            Ok(at) => self.trims[at].share *= share,
            Err(at) => self.trims.insert(at, Trim { seg, share }),
        }
    }
}

/// The region of a cut in progress, and the twigs it is found to end. With no
/// region, the twigs are laid as they stand.
pub(super) struct Shears<'a> {
    pub region: Option<&'a Solid>,
    pub placed: &'a Placed<'a>,
    /// By segment, the limbs whose twigs are laid at all.
    pub limbs: &'a [bool],
    pub found: &'a mut Vec<TwigEnd>,
    /// The chords it ends, by the key `chord_of` their twig's.
    pub chords: &'a mut Vec<TwigEnd>,
}

impl Shears<'_> {
    /// The share of the way from `a` to `b`, on a twig standing on node `foot`,
    /// at which it goes into the region as it is drawn; `spare` in the grower's metres.
    fn enters(&self, foot: u32, ends: (V3, V3), spare: f64) -> Option<f64> {
        let region = self.region?;
        let [a, b] = [ends.0, ends.1].map(|p| self.placed.place_twig(foot, p));
        region.first_entered(a, b, spare * self.placed.scale())
    }
}

/// The key of the straight chord that stands for the twig `run` below the
/// detail floor. The chord leaves the twig's path, so it meets a region at
/// a place of its own.
pub(super) fn chord_of(run: u64) -> u64 {
    key_mix(run, 0x6368_6F72, 0, 0)
}

/// Where the twigs of one limb end.
pub(super) struct Stops<'a, 's> {
    pub traits: &'a Traits,
    pub seg: u32,
    /// The limb's node the twig being laid stands on.
    pub foot: u32,
    pub held: &'a [TwigEnd],
    pub shears: Option<&'a mut Shears<'s>>,
}

impl Stops<'_, '_> {
    /// The metres of the twig `run` an earlier cut left, or of its chord.
    pub fn length(&self, run: u64, chord: bool) -> f64 {
        let held = |run| {
            let at = self.held.binary_search_by_key(&run, |e| e.run);
            at.map_or(f64::INFINITY, |at| f64::from(self.held[at].length))
        };
        if chord {
            held(run).min(held(chord_of(run)))
        } else {
            held(run)
        }
    }

    /// Notes where the cut in progress meets the chord from `a` to `b` that
    /// stands for the twig `run`.
    pub fn meet_chord(&mut self, run: u64, a: V3, b: V3) {
        let mut length = norm(sub(b, a));
        let (stop, mut b) = (self.length(run, true), b);
        if stop < length {
            b = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * stop / length);
            length = stop;
        }
        let (seg, foot) = (self.seg, self.foot);
        let Some(shears) = self.shears.as_mut() else {
            return;
        };
        let met = shears.enters(foot, (a, b), SLIVER_M);
        if let Some(share) = met {
            shears.chords.push(TwigEnd {
                seg,
                length: (share * length) as f32,
                run: chord_of(run),
            });
        }
    }

    /// The share of its way from `a` to `b`, `step` metres on from `walked`,
    /// at which the twig `run` meets the cut in progress, which is noted.
    /// Only the run's `last` metres may touch the region and stand.
    pub fn meet(
        &mut self,
        run: u64,
        (a, b): (V3, V3),
        walked: f64,
        step: f64,
        last: bool,
    ) -> Option<f64> {
        let shears = self.shears.as_mut()?;
        let spare = if last { SLIVER_M } else { 0.0 };
        let share = shears.enters(self.foot, (a, b), spare)?;
        let length = walked + share * step;
        shears.found.push(TwigEnd {
            seg: self.seg,
            length: if length < SLIVER_M {
                0.0
            } else {
                length as f32
            },
            run,
        });
        Some(share)
    }

    /// The weight the first `share` of an internode of length `ds` bears,
    /// where the whole bears `weight`: by its length as `bears_by` weighs it,
    /// and as before under kept needles, which clothe a span by its length.
    pub fn bears(&self, weight: f64, ds: f64, share: f64) -> f64 {
        let leafy = 1.0 - leaf_persistence(self.traits);
        let by = |ds| 1.0 + leafy * (bears_by(self.traits, ds) - 1.0);
        weight * by(share * ds) / by(ds)
    }
}

/// The foliage the twigs of `limb` carry, up to one factor for the limb: by
/// weight, and by length as far as needles are kept.
fn foliage(tree: &Tree, limb: &CarriedBearer, traits: &Traits) -> f64 {
    let kept = leaf_persistence(traits);
    let spans = limb.spans.iter().map(|span| {
        let [a, b] = span.endpoints(tree);
        span.weight * (1.0 - kept + kept * a.distance(b) / node_spacing(traits))
    });
    spans.sum()
}

/// Leaves limb `i` the share `ratio` of its twigs' shoots, and at least one
/// where a leafy twig stands, with the same share of its leaf, and the share
/// `ratio` of its fine wood. The share of its shoots it kept.
fn thin_twigs(arena: &mut Arena, i: usize, ratio: f64) -> f64 {
    let before: Vec<Cohort> = arena.seg_cohorts(i).to_vec();
    let whole = arena.seg_shoots(i);
    thin(arena, i, ratio);
    let last = before.iter().rfind(|c| c.shoot_count > 0);
    if let (0, true, Some(&c)) = (arena.seg_shoots(i), ratio > 0.0, last) {
        let share = 1.0 / f64::from(c.shoot_count);
        arena.cohorts[arena.segs[i].cohort_start as usize] = Cohort {
            shoot_count: 1,
            leaf_area: c.leaf_area * share,
            wood_vol: c.wood_vol * share,
            ..c
        };
        arena.segs[i].cohort_len = 1;
    }
    // Whole shoots of unlike cohorts share the leaf out unevenly, and the wood
    // goes by the metre: a twig may lose its tip and no shoot.
    let kept = f64::from(arena.seg_shoots(i)) / f64::from(whole);
    let to = |share: f64, of: fn(&Cohort) -> f64| {
        let sum = |cohorts: &[Cohort]| cohorts.iter().map(of).sum::<f64>();
        let has = sum(arena.seg_cohorts(i));
        if has > 0.0 {
            share * sum(&before) / has
        } else {
            1.0
        }
    };
    let (even, wood) = (to(kept, |c| c.leaf_area), to(ratio, |c| c.wood_vol));
    let s = arena.segs[i];
    let from = s.cohort_start as usize;
    for c in &mut arena.cohorts[from..from + usize::from(s.cohort_len)] {
        c.leaf_area *= even;
        c.wood_vol *= wood;
    }
    kept
}

/// The limbs whose twigs may reach `region`. A fork is three quarters as long
/// as its bearer at most, or 0.2 m, and so is its spur; a twig is at most 1.2
/// times its limb's reach, from the far side of the limb's wood.
fn within_reach(
    arena: &Arena,
    limbs: &LimbWood,
    placed: &Placed,
    region: &Solid,
    traits: &Traits,
) -> Vec<bool> {
    let near = |(i, s): (usize, &Segment)| {
        let Some(span) = &limbs.spans[i] else {
            return true;
        };
        let wood = 2.0 * (s.section / std::f64::consts::PI).sqrt();
        let twig = 1.2 * traits.terminal_reach(s.pa) * (1.0 + 0.75 + 0.75 * 0.75);
        let points = [span.p0, span.pm, span.p1].map(|p| placed.place(i, p));
        let reach = (wood + twig + 0.4) * placed.scale() + placed.slack();
        !region.clears(&points, reach)
    };
    arena.segs.iter().enumerate().map(near).collect()
}

/// One pass of a cut against the twigs of `limbs`, which stand clear of the
/// region. Each twig it meets ends there, its limb gives up the foliage that
/// stood beyond, and the limb is wounded by the share it lost. `None` where
/// it meets no twig: then the chords that stand for twigs below the detail
/// floor end at the region too.
#[allow(clippy::too_many_arguments)]
pub(super) fn trim(
    arena: &mut Arena,
    pose: &SaggedPose,
    limbs: LimbWood,
    placed: &Placed,
    light: &LightField,
    age: u32,
    stem_share: f64,
    region: &Solid,
    reserve: &mut f64,
    traits: &Traits,
) -> Result<Option<CutOutcome>> {
    let near = within_reach(arena, &limbs, placed, region, traits);
    let mut tree = limbs.tree;
    let bare = tree.nodes.len();
    let mut lay = |shears: Shears| -> Result<Vec<(u64, f64)>> {
        tree.nodes.truncate(bare);
        tree.frames.truncate(bare);
        tree.keys.truncate(bare);
        tree.grown.truncate(bare);
        let crown = append_carried_twigs(
            arena,
            pose,
            &limbs.spans,
            &limbs.tip,
            light,
            &limbs.first,
            &limbs.faces,
            age,
            stem_share,
            traits,
            0.0,
            1.0,
            0.0,
            Some(shears),
            &mut tree,
        )?;
        let bearers = crown.iter().flat_map(|c| &c.bearers);
        Ok(bearers
            .map(|b| (b.seg_key, foliage(&tree, b, traits)))
            .collect())
    };
    let (mut found, mut chords) = (Vec::new(), Vec::new());
    let left = lay(Shears {
        region: Some(region),
        placed,
        limbs: &near,
        found: &mut found,
        chords: &mut chords,
    })?;
    if found.is_empty() {
        arena.end_twigs(chords);
        return Ok(None);
    }
    let mut met = vec![false; arena.segs.len()];
    for end in &found {
        met[end.seg as usize] = true;
    }
    let whole = lay(Shears {
        region: None,
        placed,
        limbs: &met,
        found: &mut Vec::new(),
        chords: &mut Vec::new(),
    })?;

    let sapwood_before = sapwood(arena);
    let leaf = borne_leaf(arena);
    let mut out = CutOutcome::default();
    let mut wounds = Vec::new();
    let is_main = if traits.rosette_leaf_cap > 0.0 {
        mark_main_stem(&arena.segs)
    } else {
        Vec::new()
    };
    // Both lists follow the arena's order.
    let (mut i, mut left) = (0, left.into_iter());
    for (key, had) in whole {
        let Some((_, has)) = left.find(|l| l.0 == key) else {
            break;
        };
        while arena.segs[i].key != key {
            i += 1;
        }
        if has >= had {
            continue;
        }
        let before = carbon(arena, i, traits);
        // A crown of fronds at the limb's apex is no twig's.
        let s = &arena.segs[i];
        let apex = s.terminal_alive() && !is_main.is_empty() && is_main[i];
        let wide = 2.0 * (s.section / std::f64::consts::PI).sqrt();
        let fronds = traits.rosette_share(s.length, wide, apex, &ModelConstants::default());
        let kept = thin_twigs(arena, i, fronds + (1.0 - fronds) * has / had);
        arena.trim_to(i, kept);
        wounds.push((i, 1.0 - has / had));
        out.removed_carbon += before - carbon(arena, i, traits);
    }
    arena.end_twigs(found);
    remember(arena, &leaf);
    wound(&mut arena.segs, wounds);
    out.removed_reserve = drain(arena, sapwood_before, reserve);
    Ok(Some(out))
}
