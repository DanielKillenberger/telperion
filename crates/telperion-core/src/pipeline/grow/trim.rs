//! What a cut leaves of the fine twigs. A twig is laid from its limb's key at
//! every drawing, so the cut leaves two records beside the limbs: where each
//! twig it met ends, and the share of its shoots each limb keeps. The region
//! is not kept, since the limbs move with the seasons and with growth.
use super::arena::{mark_main_stem, Arena, Cohort, Segment};
use super::convert::LimbWood;
use super::damage::{carbon, sapwood, thin, wound, CutOutcome, SLIVER_M};
use super::foliage_pack::CarriedBearer;
use super::light::LightField;
use super::rng::V3;
use super::sag::SaggedPose;
use super::solid::Solid;
use super::traits::{round_half_up_u32, ModelConstants, Traits};
use super::twig_steer::{leaf_persistence, node_spacing};
use super::twigs::{append_carried_twigs, bears_by};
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
    /// By segment, the limbs whose twigs are laid at all.
    pub limbs: &'a [bool],
    pub found: &'a mut Vec<TwigEnd>,
}

/// Where the twigs of one limb end.
pub(super) struct Stops<'a, 's> {
    pub traits: &'a Traits,
    pub seg: u32,
    pub held: &'a [TwigEnd],
    pub shears: Option<&'a mut Shears<'s>>,
}

impl Stops<'_, '_> {
    /// The metres of the twig `run` an earlier cut left.
    pub fn length(&self, run: u64) -> f64 {
        let at = self.held.binary_search_by_key(&run, |e| e.run);
        at.map_or(f64::INFINITY, |at| f64::from(self.held[at].length))
    }

    /// The share of its way from `a` to `b`, `step` metres on from `walked`,
    /// at which the twig `run` meets the cut in progress, which is noted.
    pub fn meet(&mut self, run: u64, a: V3, b: V3, walked: f64, step: f64) -> Option<f64> {
        let shears = self.shears.as_mut()?;
        let share = shears.region?.first_deeper(a, b, SLIVER_M)?;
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
/// where a leafy twig stands, with the same share of its leaf. The share it
/// kept.
fn thin_twigs(arena: &mut Arena, i: usize, ratio: f64) -> f64 {
    let before: Vec<Cohort> = arena.seg_cohorts(i).to_vec();
    let whole = arena.seg_shoots(i);
    thin(arena, i, ratio);
    let last = before.iter().rfind(|c| c.shoot_count > 0);
    if let (0, true, Some(&c)) = (arena.seg_shoots(i), ratio > 0.0, last) {
        let share = 1.0 / f64::from(c.shoot_count);
        arena.cohorts[arena.segs[i].cohort_start as usize] = Cohort {
            shoot_count: 1,
            orig_leaf_area: c.orig_leaf_area * share,
            leaf_area: c.leaf_area * share,
            wood_vol: c.wood_vol * share,
            ..c
        };
        arena.segs[i].cohort_len = 1;
    }
    // Whole shoots of unlike cohorts share the leaf out unevenly.
    let kept = f64::from(arena.seg_shoots(i)) / f64::from(whole);
    let leaf = |cohorts: &[Cohort]| cohorts.iter().map(|c| c.leaf_area).sum::<f64>();
    let has = leaf(arena.seg_cohorts(i));
    if has > 0.0 {
        let even = kept * leaf(&before) / has;
        let s = arena.segs[i];
        let from = s.cohort_start as usize;
        for c in &mut arena.cohorts[from..from + usize::from(s.cohort_len)] {
            c.leaf_area *= even;
            c.orig_leaf_area *= even;
        }
    }
    kept
}

/// The limbs whose twigs may reach `region`. A fork is three quarters as long
/// as its bearer at most, or 0.2 m, and so is its spur; a twig is at most 1.2
/// times its limb's reach, from the far side of the limb's wood.
fn within_reach(arena: &Arena, limbs: &LimbWood, region: &Solid, traits: &Traits) -> Vec<bool> {
    let near = |(i, s): (usize, &Segment)| {
        let Some(span) = &limbs.spans[i] else {
            return true;
        };
        let wood = 2.0 * (s.section / std::f64::consts::PI).sqrt();
        let twig = 1.2 * traits.terminal_reach(s.pa) * (1.0 + 0.75 + 0.75 * 0.75);
        !region.clears(&[span.p0, span.pm, span.p1], wood + twig + 0.4)
    };
    arena.segs.iter().enumerate().map(near).collect()
}

/// One pass of a cut against the twigs of `limbs`, which stand clear of the
/// region. `None` where it meets no twig. Else each twig it meets ends there,
/// its limb gives up the foliage that stood beyond, and the limb is wounded
/// by the share it lost.
#[allow(clippy::too_many_arguments)]
pub(super) fn trim(
    arena: &mut Arena,
    pose: &SaggedPose,
    limbs: LimbWood,
    light: &LightField,
    age: u32,
    stem_share: f64,
    region: &Solid,
    reserve: &mut f64,
    traits: &Traits,
) -> Result<Option<CutOutcome>> {
    if traits.cauline_frac <= 0.0 {
        return Ok(None);
    }
    let near = within_reach(arena, &limbs, region, traits);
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
    let mut found = Vec::new();
    let left = lay(Shears {
        region: Some(region),
        limbs: &near,
        found: &mut found,
    })?;
    if found.is_empty() {
        return Ok(None);
    }
    let mut met = vec![false; arena.segs.len()];
    for end in &found {
        met[end.seg as usize] = true;
    }
    let whole = lay(Shears {
        region: None,
        limbs: &met,
        found: &mut Vec::new(),
    })?;

    let sapwood_before = sapwood(arena);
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
    arena.twig_ends.append(&mut found);
    arena.twig_ends.sort_by(|a, b| {
        let run = (a.seg, a.run).cmp(&(b.seg, b.run));
        run.then(a.length.total_cmp(&b.length))
    });
    arena.twig_ends.dedup_by_key(|e| (e.seg, e.run));
    wound(&mut arena.segs, wounds);
    let lost = *reserve * (1.0 - sapwood(arena) / sapwood_before.max(f64::MIN_POSITIVE));
    out.removed_reserve = lost.clamp(0.0, *reserve);
    *reserve -= out.removed_reserve;
    Ok(Some(out))
}
