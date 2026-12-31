//! What a cut leaves of the fine twigs. A twig is laid from its limb's key at
//! every drawing, so the cut leaves two records beside the limbs: where each
//! twig it met ends, and the share of its foliage each limb keeps. The region
//! is not kept, since the limbs move with the seasons and with growth.
use super::arena::{mark_main_stem, Arena, Cohort, Segment};
use super::convert::LimbWood;
use super::damage::{borne_leaf, carbon, drain, remember, sapwood, sawn, thin, wound, CutOutcome};
use super::foliage_pack::{CarriedCrown, CarriedSpan};
use super::rings::{face_of, Sawn, Taper};
use super::rng::{key_mix, norm, sub, V3};
use super::setting::Placed;
use super::shorn::{self, End};
use super::solid::Solid;
use super::stance::Turn;
use super::strength;
use super::traits::{round_half_up_u32, ModelConstants, Traits};
use super::twig_steer::leaf_persistence;
use super::twigs::{append_carried_twigs, bears_by};
use super::unfolded::Leaves;
use super::CUTS;
use crate::math::sort_by;
use crate::pipeline::SLIVER_M;
use crate::tree::{CutFace, CutTool, Drawn, Grain, Tree};
use crate::Result;
use std::collections::BTreeMap;

/// A twig a cut ended, and the metres of it that stay from its foot; none
/// where it is gone. What stood on it beyond goes with it.
#[derive(Debug, Clone, Copy)]
pub struct TwigEnd {
    pub seg: u32,
    pub length: f32,
    /// The key the twig is drawn from.
    pub run: u64,
    /// What ended it, of `Arena::saws`.
    pub saw: u32,
}

/// One side of a cut that went through twigs: its plane where the tree is
/// drawn, its normal into the wood it took, and what made it, in which year.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    pub plane: (V3, f64),
    pub year: u32,
    pub tool: CutTool,
    pub grain: Grain,
    /// How a dead limb or a twig was drawn where this ended it.
    pub drawn: Drawn,
}

impl Stroke {
    pub fn made(plane: (V3, f64), (year, tool, grain): (u32, &CutTool, Grain)) -> Self {
        Self {
            plane,
            year,
            tool: *tool,
            grain,
            drawn: Drawn::default(),
        }
    }
}

/// The share of its foliage a cut left a limb, of what it would bear whole.
#[derive(Debug, Clone, Copy)]
pub struct Trim {
    pub seg: u32,
    pub share: f32,
}

impl Arena {
    /// The share of its foliage segment `i` keeps: one where no cut met it.
    pub(super) fn trim_share(&self, i: usize) -> f64 {
        let at = self.trims.binary_search_by_key(&(i as u32), |t| t.seg);
        at.map_or(1.0, |at| f64::from(self.trims[at].share))
    }

    /// What is left of `whole` shoots on segment `i`: none where what stands of
    /// its twigs has not the room of half a one, and the stub dies back.
    pub(super) fn trimmed_shoots(&self, i: usize, whole: u32) -> u32 {
        let share = self.trim_share(i);
        if share == 1.0 {
            return whole;
        }
        round_half_up_u32(share * f64::from(whole))
    }

    /// The share of its foliage segment `i` keeps where a cut leaves its twigs the
    /// share `left` of theirs. A crown at its apex, the share `fronds` of what it
    /// bore whole, is the more of what an earlier cut left it, and loses nothing.
    pub(super) fn kept(&self, i: usize, fronds: f64, left: f64) -> f64 {
        let fronds = if fronds > 0.0 {
            (fronds / self.trim_share(i)).min(1.0)
        } else {
            0.0
        };
        fronds + (1.0 - fronds) * left
    }

    pub(super) fn seg_twig_ends(&self, i: usize) -> &[TwigEnd] {
        let from = self.twig_ends.partition_point(|e| e.seg < i as u32);
        let ends = &self.twig_ends[from..];
        &ends[..ends.partition_point(|e| e.seg == i as u32)]
    }

    /// The faces the twigs show that end at the nodes and by the saws `ended`.
    pub(super) fn twig_faces(&self, ended: &[(u32, TwigEnd)]) -> Vec<CutFace> {
        let face = |&(node, end): &(u32, TwigEnd)| {
            let Stroke {
                plane,
                year,
                tool,
                grain,
                drawn,
            } = self.saws[end.saw as usize];
            let made = (year, &tool, grain);
            let sawn = sawn(self, end.seg as usize, Taper::default(), plane, made);
            face_of(self, &Sawn { drawn, ..sawn }, node)
        };
        ended.iter().map(face).collect()
    }

    /// The place of `stroke` in `saws`.
    pub(super) fn saw(&mut self, stroke: Stroke) -> u32 {
        let known = self.saws.iter().position(|s| *s == stroke);
        if known.is_none() {
            self.saws.push(stroke);
        }
        known.unwrap_or(self.saws.len() - 1) as u32
    }

    /// Adds `ends`, each made by one of `saws`, the shorter where a twig has two.
    fn end_twigs(&mut self, mut ends: Vec<TwigEnd>, saws: &[Stroke]) {
        for end in &mut ends {
            end.saw = self.saw(saws[end.saw as usize]);
        }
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
    /// The sides of the region they end at, and what makes the cut.
    pub planes: &'a mut Vec<Stroke>,
    pub made: (u32, &'a CutTool, Grain),
    /// The ends whose places on the whole twigs are asked.
    pub whole: &'a mut [End],
}

impl Shears<'_> {
    /// The share of the way from `a` to `b`, on a twig standing on node `foot`,
    /// at which it goes into the region as it is drawn, and by which of `planes`;
    /// `spare` in the grower's metres. One that starts inside and is out again
    /// within `hidden` metres stays, as `Solid::past_foot` lets a limb.
    fn enters(
        &mut self,
        foot: u32,
        ends: (V3, V3),
        [spare, hidden]: [f64; 2],
    ) -> Option<(f64, u32)> {
        let region = self.region?;
        let [a, b] = [ends.0, ends.1].map(|p| self.placed.place_twig(foot, p));
        let scale = self.placed.scale();
        let share = region.first_entered(a, b, spare * scale)?;
        if share == 0.0 && region.first_way(a, b) <= hidden * scale {
            return None;
        }
        let at = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * share);
        let stroke = Stroke::made(region.nearest_face(at), self.made);
        let known = self.planes.iter().position(|s| *s == stroke);
        let saw = known.unwrap_or(self.planes.len()) as u32;
        if known.is_none() {
            self.planes.push(stroke);
        }
        Some((share, saw))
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
    /// How far out of its foot such a twig is hidden: the limb's radius there.
    pub hidden: f64,
    pub held: &'a [TwigEnd],
    pub shears: Option<&'a mut Shears<'s>>,
    /// The nodes earlier cuts end twigs at.
    pub ended: &'a mut Vec<(u32, TwigEnd)>,
    /// How the twig being laid has turned with its limb since it stood so.
    pub turn: Option<Turn>,
}

impl Stops<'_, '_> {
    /// Where a point of the twig being laid stands.
    pub fn at(&self, p: V3) -> V3 {
        self.turn.map_or(p, |turn| turn.at(p))
    }

    /// Where a way of it points.
    pub fn way(&self, v: V3) -> V3 {
        self.turn.map_or(v, |turn| turn.way(v))
    }

    /// Where an earlier cut ended the twig `run`, or its chord.
    pub fn end(&self, run: u64, chord: bool) -> Option<TwigEnd> {
        if !CUTS {
            return None;
        }
        let held = |run| {
            let at = self.held.binary_search_by_key(&run, |e| e.run);
            at.ok().map(|at| self.held[at])
        };
        let ends = [held(run), held(chord_of(run)).filter(|_| chord)];
        let ends = ends.into_iter().flatten();
        ends.min_by(|a, b| a.length.total_cmp(&b.length))
    }

    /// The metres of it that stand.
    pub fn length(&self, run: u64, chord: bool) -> f64 {
        let end = self.end(run, chord);
        end.map_or(f64::INFINITY, |end| f64::from(end.length))
    }

    /// Notes where the cut in progress meets the chord from `a` to `b` that
    /// stands for the twig `run`.
    pub fn meet_chord(&mut self, run: u64, a: V3, b: V3) {
        let [a, b] = [a, b].map(|p| self.at(p));
        let mut length = norm(sub(b, a));
        let (stop, mut b) = (self.length(run, true), b);
        if stop < length {
            b = std::array::from_fn(|k| a[k] + (b[k] - a[k]) * stop / length);
            length = stop;
        }
        let (seg, foot, hidden) = (self.seg, self.foot, self.hidden);
        let Some(shears) = self.shears.as_mut().filter(|_| CUTS) else {
            return;
        };
        let met = shears.enters(foot, (a, b), [SLIVER_M, hidden]);
        if let Some((share, saw)) = met {
            shears.chords.push(TwigEnd {
                seg,
                length: (share * length) as f32,
                run: chord_of(run),
                saw,
            });
        }
    }

    /// Notes that the twig `run` goes on to `node`, `step` metres on from `walked`.
    pub fn pass(&mut self, run: u64, node: u32, walked: f64, step: f64) {
        if let Some(shears) = self.shears.as_mut().filter(|_| CUTS) {
            shorn::pass(shears.whole, run, node, [walked, step]);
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
        let shears = self.shears.as_mut().filter(|_| CUTS)?;
        let spare = if last { SLIVER_M } else { 0.0 };
        let hidden = self.hidden - walked;
        let (share, saw) = shears.enters(self.foot, (a, b), [spare, hidden])?;
        // It goes from its foot on where what is hidden of it leads farther in.
        let within = share == 0.0 && hidden > 0.0;
        let length = if within { 0.0 } else { walked + share * step };
        shears.found.push(TwigEnd {
            seg: self.seg,
            length: if length < SLIVER_M {
                0.0
            } else {
                length as f32
            },
            run,
            saw,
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

/// The foliage a limb's lengths of twig, each a weight and its metres, have room
/// for, up to one factor for the limb: by `bears_by`, which a weight holds as far
/// as leaves are shed each year.
pub(super) fn foliage(lengths: impl Iterator<Item = (f64, f64)>, traits: &Traits) -> f64 {
    let kept = leaf_persistence(traits);
    let room = |(weight, ds)| {
        let by = bears_by(traits, ds);
        let held = kept + (1.0 - kept) * by;
        if held > 0.0 {
            weight * by / held
        } else {
            0.0
        }
    };
    lengths.map(room).sum()
}

/// The weight and the metres of each of `spans`.
pub(super) fn lengths<'a>(
    tree: &'a Tree,
    spans: &'a [CarriedSpan],
) -> impl Iterator<Item = (f64, f64)> + 'a {
    spans.iter().map(|span| {
        let [a, b] = span.endpoints(tree);
        (span.weight, a.distance(b))
    })
}

/// Leaves limb `i` the share `ratio` of its twigs' shoots, and at least one
/// where a leafy twig stands, and just that share of its leaf and of its fine
/// wood.
pub(super) fn thin_twigs(arena: &mut Arena, i: usize, ratio: f64) {
    let before: Vec<Cohort> = arena.seg_cohorts(i).to_vec();
    let whole = arena.seg_shoots(i);
    if whole == 0 {
        return;
    }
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
    // Leaf and wood go by the metre, shoots only whole: a twig may lose its tip
    // and no shoot.
    let to = |share: f64, of: fn(&Cohort) -> f64| {
        let sum = |cohorts: &[Cohort]| cohorts.iter().map(of).sum::<f64>();
        let has = sum(arena.seg_cohorts(i));
        if has > 0.0 {
            share * sum(&before) / has
        } else {
            1.0
        }
    };
    let (even, wood) = (to(ratio, |c| c.leaf_area), to(ratio, |c| c.wood_vol));
    let s = arena.segs[i];
    let from = s.cohort_start as usize;
    for c in &mut arena.cohorts[from..from + usize::from(s.cohort_len)] {
        c.leaf_area *= even;
        c.wood_vol *= wood;
    }
}

/// The limbs whose twigs may reach `region`: `strength::farthest` of the
/// limb's reach from the far side of its wood, and 0.2 m each for a fork and a
/// spur too weak to be shorter.
pub(super) fn within_reach(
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
        let twig = strength::farthest() * traits.terminal_reach(s.pa);
        let twig = twig.max(traits.thorn_length);
        let points = [span.p0, span.pm, span.p1].map(|p| placed.place(i, p));
        let reach = (wood + twig + 0.4) * placed.scale() + placed.slack();
        !region.clears(&points, reach)
    };
    arena.segs.iter().enumerate().map(near).collect()
}

impl Leaves<'_> {
    /// Lays the twigs of `limbs` on `tree`, which holds these limbs, as `shears`
    /// ask.
    pub fn lay(
        &self,
        arena: &Arena,
        limbs: &LimbWood,
        shears: Shears,
        tree: &mut Tree,
    ) -> Result<Option<CarriedCrown>> {
        let (setting, age) = (shears.placed.setting(), shears.made.0);
        append_carried_twigs(
            arena,
            self.pose,
            &limbs.spans,
            &limbs.tip,
            self.light,
            &limbs.first,
            &limbs.faces,
            age,
            setting.canopy.cauline_stem_share,
            self.traits,
            0.0,
            1.0,
            0.0,
            Some(shears),
            (arena.last_summer(setting.keeps), None),
            tree,
        )
    }

    /// The joints of `limbs` that bear twigs, on those a cut has `met` and on
    /// the forks they stand on: which of a fork's shoots its run goes on into
    /// is told by what they bear.
    pub fn joints(
        &self,
        arena: &Arena,
        limbs: &LimbWood,
        placed: &Placed,
        met: &dyn Fn(usize) -> bool,
        age: u32,
    ) -> Result<Vec<u32>> {
        let segs = &arena.segs;
        let mut forks = vec![false; segs.len()];
        for (i, s) in segs.iter().enumerate().filter(|(i, _)| met(*i)) {
            forks[i] = true;
            if s.parent != u32::MAX {
                forks[s.parent as usize] = true;
            }
        }
        let beside = |s: &Segment| s.parent != u32::MAX && forks[s.parent as usize];
        let near: Vec<bool> = (forks.iter().zip(segs))
            .map(|(&fork, s)| fork || beside(s))
            .collect();
        let mut tree = limbs.tree.clone();
        let bare = tree.nodes.len();
        let shears = Shears {
            region: None,
            placed,
            limbs: &near,
            found: &mut Vec::new(),
            chords: &mut Vec::new(),
            planes: &mut Vec::new(),
            made: (age, &CutTool::default(), Grain::default()),
            whole: &mut [],
        };
        let crown = self.lay(arena, limbs, shears, &mut tree)?;
        let seats = tree.nodes[bare..].iter().filter_map(|twig| twig.parent);
        let spans = crown.iter().flat_map(|c| &c.bearers).flat_map(|b| &b.spans);
        let joints = seats.chain(spans.map(|s| s.node));
        Ok(joints.filter(|&n| (n as usize) < bare).collect())
    }
}

/// One pass of a cut against the twigs of `limbs`, which stand clear of the
/// region. Each twig it meets ends there, its limb gives up the foliage that
/// stood beyond, and the limb is wounded by the share it lost. `None` where
/// it meets no twig: then the chords that stand for twigs below the detail
/// floor end at the region too. `shown` tells how each twig was drawn there.
pub(super) fn trim(
    arena: &mut Arena,
    leaves: &Leaves,
    mut limbs: LimbWood,
    placed: &Placed,
    (region, shown): (&Solid, &BTreeMap<u64, Stroke>),
    reserve: &mut f64,
    made: (u32, &CutTool, Grain),
) -> Result<Option<CutOutcome>> {
    let traits = leaves.traits;
    let near = within_reach(arena, &limbs, placed, region, traits);
    let mut tree = std::mem::take(&mut limbs.tree);
    let bare = tree.nodes.len();
    let mut lay = |shears: Shears| -> Result<Vec<(u64, f64)>> {
        tree.nodes.truncate(bare);
        tree.frames.truncate(bare);
        tree.keys.truncate(bare);
        tree.grown.truncate(bare);
        let crown = leaves.lay(arena, &limbs, shears, &mut tree)?;
        let bearers = crown.iter().flat_map(|c| &c.bearers);
        Ok(bearers
            .map(|b| (b.seg_key, foliage(lengths(&tree, &b.spans), traits)))
            .collect())
    };
    let (mut found, mut chords, mut planes) = (Vec::new(), Vec::new(), Vec::new());
    let left = lay(Shears {
        region: Some(region),
        placed,
        limbs: &near,
        found: &mut found,
        chords: &mut chords,
        planes: &mut planes,
        made,
        whole: &mut [],
    })?;
    let mut met = vec![false; arena.segs.len()];
    for end in if found.is_empty() { &chords } else { &found } {
        met[end.seg as usize] = true;
    }
    if found.is_empty() {
        if !chords.is_empty() {
            limbs.tree = tree;
            arena.unfolded = Some(leaves.noted(arena, &limbs, &|i| met[i])?);
            arena.end_twigs(chords, &planes);
        }
        return Ok(None);
    }
    let whole = lay(Shears {
        region: None,
        placed,
        limbs: &met,
        found: &mut Vec::new(),
        chords: &mut Vec::new(),
        planes: &mut Vec::new(),
        made,
        whole: &mut [],
    })?;
    limbs.tree = tree;
    arena.unfolded = Some(leaves.noted(arena, &limbs, &|i| met[i])?);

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
        let kept = arena.kept(i, fronds, has / had);
        thin_twigs(arena, i, kept);
        arena.trim_to(i, kept);
        wounds.push((i, 1.0 - has / had));
        out.removed_carbon += before - carbon(arena, i, traits);
    }
    let strokes = found.iter_mut().zip(0..).map(|(end, k)| {
        let plain = planes[std::mem::replace(&mut end.saw, k) as usize];
        shown.get(&end.run).copied().unwrap_or(plain)
    });
    let strokes: Vec<_> = strokes.collect();
    arena.end_twigs(found, &strokes);
    remember(arena, &leaf);
    wound(&mut arena.segs, wounds);
    out.removed_reserve = drain(arena, sapwood_before, reserve);
    Ok(Some(out))
}
