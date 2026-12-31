//! Stage 2 conversion from closed-loop `GrownTree` into the pipeline's `Tree` (`fn-384`).
//! Subdivides structural runs smoothly, sets codominant fork weights (`fn-360`), appends
//! light-guided meso-twigs + `CarriedCrown`, and applies `/supernatural` scale, flowering,
//! and `/skeleton/bias/supernatural` writhe/spiral displacement. Zero species branches.

use super::arena::{try_mark_main_stem, Arena, Segment, FLAG_SEVERED, FLAG_STOOL};
use super::budburst::{closed, dated, elongation, keeps, opening, outlasts, springs};
use super::engine::{GrownTree, GrowthSession};
use super::light::LightField;
pub(crate) use super::propose::continuation_key;
use super::rings::{tip_radius, Taper};
use super::rng::V3;
use super::sag::SaggedPose;
use super::setting::{writhe, writhes, Setting};
use super::traits::{ModelConstants, Traits};
use super::twigs::{append_carried_twigs, SegSpan};
use super::{ExternalCanopy, Occluder};
use crate::math::{mapped, smoothstep, sort_by, Vec3};
use crate::pipeline::bias::SupernaturalParams;
use crate::pipeline::foliage::{burial, establishment, waited, CanopyParams};
use crate::pipeline::{GrowInput, SLIVER_M};
use crate::supernatural::Supernatural;
use crate::tree::{
    Before, BudFate, Drawn, Node, NodeIdentity, NodeKind, Onward, ShootState, Stood, Tree, Year,
};
use crate::{Error, Result};
use std::sync::Arc;

const FORK_FROM: f64 = 0.4;
const FORK_AT: f64 = 0.7;

#[inline]
pub(super) fn to_yup(p: V3) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

#[inline]
pub(super) fn to_zup(v: Vec3) -> V3 {
    [v.x, -v.z, v.y]
}

pub(super) fn codominance(radius: f64, parent: f64) -> Option<f64> {
    if parent <= 1e-9 {
        return None;
    }
    let w = ((radius / parent - FORK_FROM) / (FORK_AT - FORK_FROM)).clamp(0.0, 1.0);
    (w > 0.0).then_some(w)
}

/// Effective wood/crown scale from `/supernatural`: uses explicit `scale` when set,
/// or derives the coarse internode enlargement ratio (e.g. Telperion/Laurelin 2.6x) when
/// `/supernatural/enabled` is true and `/supernatural/internode/age2` overrides natural wood.
pub(super) fn effective_scale(input: &GrowInput<'_>) -> f64 {
    let explicit = input.supernatural.scale();
    if !input.supernatural.enabled || (explicit - 1.0).abs() > 1e-9 {
        return explicit;
    }
    if let Some(over_in) = input.supernatural.internode.get(2) {
        let natural = input.natural_internode.unwrap_or(0.07);
        return (over_in / natural).clamp(1.0, 4.0);
    }
    1.0
}

/// An explicit legacy schedule owns initiation, even when all its values are zero.
#[cfg_attr(target_arch = "wasm32", inline(never))]
pub(crate) fn flowering_share(supernatural: &Supernatural, natural: f64) -> f64 {
    if supernatural.enabled {
        if let Some(best) = supernatural
            .flowering
            .shares()
            .filter_map(|(_, share)| share)
            .reduce(f64::max)
        {
            return best.clamp(0.0, 1.0);
        }
    }
    natural
}

/// Apply smooth `/skeleton/bias/supernatural` writhe and spiral displacement (dormant when off).
fn apply_writhe_bias(tree: &mut Tree, bias: SupernaturalParams, seed: u32) {
    if !writhes(bias) {
        return;
    }
    let height = top(tree).max(tree.stood.height);
    let bend = writhe(bias, seed, height).expect("it writhes");
    for n in tree.nodes.iter_mut().skip(1) {
        n.position = bend(n.position);
    }
}

/// The highest wood of a tree.
fn top(tree: &Tree) -> f64 {
    let ys = tree.living().map(|n| n.position.y);
    ys.fold(0.0_f64, f64::max)
}

/// Half the breadth of a tree from above, the wider way: its wood's, and round
/// that the fronds of a rosette, which are laid only when it is drawn.
fn breadth(tree: &Tree, fronds: f64) -> f64 {
    let along = |of: fn(&Vec3) -> f64| {
        let at = tree.living().map(|n| of(&n.position));
        let ends = at.fold([f64::MAX, f64::MIN], |[a, b], v| [a.min(v), b.max(v)]);
        0.5 * (ends[1] - ends[0])
    };
    along(|p| p.x).max(along(|p| p.z)) + fronds
}

/// The top of its stem where an establishing rosette stands on it, else 0.
fn stem_top(tree: &Tree, canopy: &CanopyParams) -> f64 {
    if canopy.rosette_fronds <= 0.0 || canopy.frond_establishment <= 0.0 {
        return 0.0;
    }
    let ys = tree.nodes.iter().filter(|n| n.stem).map(|n| n.position.y);
    ys.fold(0.0_f64, f64::max)
}

/// The radius of the wood its roots stand on, where that is not the stem's own.
fn root_wood(tree: &Tree, share: f64) -> f64 {
    if share == 1.0 || tree.nodes.is_empty() {
        0.0
    } else {
        tree.nodes[0].radius * share
    }
}

/// Sets a tree from the grower's metres to where it is drawn: into the soil,
/// to its scale and into its writhe. `nodes` are each segment's first and last,
/// `basal` the widest basal stem's radius and the collar's wood over the stem's.
/// The stem's foot, before its scale.
fn settle(
    tree: &mut Tree,
    arena: &Arena,
    (first, tip): (&[u32], &[u32]),
    age: u32,
    setting: Setting,
    (basal, collar): (f64, f64),
) -> Vec3 {
    let Setting { canopy, scale, .. } = setting;
    // The soil draws a rosette's stem down whole, after its light was read.
    // The row is metres of the finished tree, before its scale here.
    let burial = burial(canopy) / tree.sky_scale;
    if burial > 0.0 {
        for node in &mut tree.nodes {
            node.position.y -= burial;
        }
        tree.sky_y_shift += burial;
    }
    if !tree.basal_reiters.is_empty() && !tree.nodes.is_empty() {
        let r_ref = tree.nodes[0].radius * collar;
        tree.basal_maturity = Some(smoothstep(0.04, 0.20, basal / r_ref.max(1e-6)));
    }
    let foot = tree.nodes[0].position;
    apply_scale(tree, scale);
    super::storage::tissue(arena, tree, first, tip, age, scale);
    apply_writhe_bias(tree, setting.writhe, setting.seed);
    foot
}

/// Scale all wood positions, radii, and lengths by `scale` (dormant at 1.0).
fn apply_scale(tree: &mut Tree, scale: f64) {
    if (scale - 1.0).abs() <= 1e-12 {
        return;
    }
    for n in &mut tree.nodes {
        n.position = n.position * scale;
        n.radius *= scale;
        n.start_radius *= scale;
        n.base_radius *= scale;
    }
    for g in &mut tree.grown {
        *g *= scale;
    }
    for (_, past) in &mut tree.past {
        *past = past.map(|metres| metres * scale);
    }
    for joint in tree.onward.iter_mut().flat_map(|o| &mut o.joints) {
        *joint = *joint * scale;
    }
}

/// The compressed internodes at the foot cannot express the lateral
/// excursions of a fully extended shoot. Ease lean in with actual rise,
/// tangent to the buried stem at the soil. The integral of the growth
/// course reaches half the potential rise when establishment finishes.
pub(super) fn established_position(p: Vec3, foot: Vec3, rise: f64, years: f64) -> Vec3 {
    let y = (p.y - rise * waited(years, p.y / rise)).max(0.);
    let lean = smoothstep(0., 0.5 * rise * years, y);
    Vec3::new(
        foot.x + (p.x - foot.x) * lean,
        y,
        foot.z + (p.z - foot.z) * lean,
    )
}

/// Lower and narrow an establishing apical-rosette stem (dormant when off).
/// How far each node moved; none where nothing did.
pub(super) fn apply_rosette_establishment(
    tree: &mut Tree,
    canopy: &CanopyParams,
    traits: &Traits,
    stem_height: f64,
) -> Result<Vec<Vec3>> {
    if canopy.rosette_fronds <= 0.0 || canopy.frond_establishment <= 0.0 || tree.nodes.len() <= 1 {
        return Ok(Vec::new());
    }
    let (years, early) = (canopy.frond_establishment, canopy.frond_early_share);
    let rise = traits.shoot_max_m.max(1e-3);
    // Fronds retain their size at emergence. The living stem widens all
    // the way to the soil as the crown establishes.
    let girth = establishment(early, years, stem_height / rise);
    let widen = |r: f64| (r * girth).max(r.min(2e-4));
    let foot = tree.nodes[0].position;
    let mut offsets = try_vec(tree.nodes.len(), Vec3::ZERO, "skeleton")?;
    for i in 1..tree.nodes.len() {
        let mut node = tree.nodes[i].clone();
        let below = node.parent.map_or(0, |p| p as usize);
        if node.stem {
            node.radius = widen(node.radius);
            node.start_radius = widen(node.start_radius);
            let mut p = established_position(node.position, foot, rise, years);
            // The soil presses a year's wood to a sliver, never to nothing,
            // and wood that rose stands no lower than what bears it.
            let bearer = tree.nodes[below].position;
            let rose = node.position.y - (bearer.y - offsets[below].y);
            p.y = p.y.max(bearer.y + rose.min(SLIVER_M));
            if p.distance(bearer) < SLIVER_M {
                p.y = bearer.y + SLIVER_M;
            }
            offsets[i] = p - node.position;
            node.position = p;
        } else {
            offsets[i] = offsets[below];
            node.position += offsets[i];
        }
        tree.nodes[i] = node;
    }
    if tree.nodes[1].stem {
        let g0 = widen(tree.nodes[0].radius);
        tree.nodes[0].radius = g0;
        tree.nodes[0].start_radius = g0;
    }
    Ok(offsets)
}

/// Within-year botanical unfolding pose.
#[derive(Debug, Clone, Copy)]
pub struct SeasonPose {
    /// Elongation share of the committed year's new shoots (`0.0` winter -> `1.0` summer).
    pub shoot_elong: f64,
    /// How far each limb's leaf has gone from last summer's amount to this
    /// year's (`0.0` as the buds open -> `1.0` once the shoots have their length).
    pub leaf_in: f64,
    /// Retained leaf share (`0.0` bare deciduous winter -> `1.0` full leaf; evergreens stay high).
    pub leaf_keep: f64,
    /// Expanding leaf scale during spring budburst (`0.18 -> 1.0`).
    pub leaf_scale: f64,
    /// The share of its leaves' weight by which the wood bends.
    pub load: f64,
    /// Autumn colouring progress (`0.0` green -> `1.0` full autumn tint).
    pub colouring: f64,
    /// How much of a year is gone since the tree's last spring began, by which
    /// dead wood has worn.
    pub passed: f64,
    /// Whether what hangs is last year's fruit, the year's buds being open.
    pub outlasting: bool,
    /// Whether the limbs carry their twigs as last summer laid them.
    pub keeps: bool,
}

impl SeasonPose {
    /// Full-summer mature pose at an integer age (dormant — zero effect on mature builds).
    pub fn summer() -> Self {
        Self {
            shoot_elong: 1.0,
            leaf_in: 1.0,
            leaf_keep: 1.0,
            leaf_scale: 1.0,
            load: 1.0,
            colouring: 0.0,
            passed: 1.0,
            outlasting: false,
            keeps: false,
        }
    }

    /// A tree of `p` at the age `at`, whose leaves live `leaf_years` and which
    /// `flowers` or does not.
    pub fn annual(
        at: f64,
        p: &crate::foliage::BloomParams,
        leaf_years: f64,
        flowers: bool,
    ) -> Self {
        let tau = p.phase(at);
        let ramp = |start: f64, end: f64| {
            let t = ((tau - start) / (end - start)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let expansion = ramp(p.budburst, 0.5);
        // A second persistent leaf cohort increasingly buffers the seasonal loss.
        let retained = (leaf_years - 1.).clamp(0., 1.);
        let colouring = if retained == 1. {
            0.
        } else {
            ((tau - p.senescence) / p.senescence_duration).clamp(0., 1.)
        };
        let emergence = ramp(p.budburst, p.budburst + 0.10);
        let leaf_keep = emergence + retained * (1. - emergence);
        let leaf_scale = 1. - 0.82 * (1. - retained) * (1. - expansion);
        // While the buds are closed last summer's tree stands, all of it.
        let grown = match closed(p, tau) {
            true => 1.,
            false => elongation(p, tau),
        };
        // The shoots are already out of the bud, a little, as it opens.
        let out = elongation(p, opening(p));
        let since = ((grown - out) / (1. - out)).max(0.);
        Self {
            shoot_elong: grown,
            // What outlasts the winter goes over to the new year's leaf; where
            // all are shed all are the new year's.
            leaf_in: 1. - retained * (1. - since),
            leaf_keep,
            leaf_scale,
            // Wood does not spring back as the leaves fall: it stands as they
            // bent it until the next ones come.
            load: match closed(p, tau) {
                true => 1.,
                false => leaf_keep * leaf_scale,
            },
            colouring,
            passed: dated(at, p) - f64::from(springs(at, p)) + 1.,
            outlasting: outlasts(p, tau, flowers),
            keeps: keeps(p, tau, flowers),
        }
    }

    /// Continuous multi-year growth unfolding pose (`grow in` time-lapse):
    /// smoothly extends the committed year's new shoots (`0.25 -> 1.0`) while
    /// keeping existing foliage lush and steady (`leaf_keep = 1.0`,
    /// `colouring = 0.0`) so canopies expand organically without blinking bare
    /// between years. Strictly returns `Self::summer()` at integer ages.
    pub fn growth_unfold(at: f64, committed: u32) -> Self {
        let frac = at - f64::from(committed.saturating_sub(1));
        let done = committed == 0 || frac >= 1.0 - 1e-9;
        if done {
            return Self::summer();
        }
        let f = if frac < 0.0 { 0.0 } else { frac };
        let u = f * f * (3.0 - 2.0 * f);
        Self {
            shoot_elong: 0.25 + 0.75 * u,
            leaf_in: u,
            leaf_keep: 1.0,
            leaf_scale: 0.92 + 0.08 * u,
            load: 0.92 + 0.08 * u,
            colouring: 0.0,
            passed: f,
            outlasting: false,
            keeps: false,
        }
    }
}

/// Convert `GrownTree` into the pipeline's `Tree` with smooth structural runs, meso-twigs,
/// carried foliage metadata, blooms, supernatural scale, and writhe bias.
#[allow(clippy::too_many_arguments)]
pub fn convert_to_tree(
    grown: &GrownTree,
    traits: &Traits,
    canopy: &CanopyParams,
    has_rosette_or_bases: bool,
    flowering: f64,
    scale: f64,
    bias: SupernaturalParams,
    seed: u32,
) -> Result<Tree> {
    convert_to_tree_at(
        grown,
        traits,
        canopy,
        has_rosette_or_bases,
        flowering,
        scale,
        bias,
        seed,
        SeasonPose::summer(),
    )
}

/// Convert `GrownTree` at a specific within-year `SeasonPose`, unfolding the
/// newest year's shoots (`birth_year == grown.age`) and leaf retention/expansion.
#[allow(clippy::too_many_arguments)]
pub fn convert_to_tree_at(
    grown: &GrownTree,
    traits: &Traits,
    canopy: &CanopyParams,
    has_rosette_or_bases: bool,
    flowering: f64,
    scale: f64,
    bias: SupernaturalParams,
    seed: u32,
    season: SeasonPose,
) -> Result<Tree> {
    convert_to_tree_parts(
        &grown.arena,
        &grown.light,
        &grown.sagged,
        grown.age,
        traits,
        canopy,
        has_rosette_or_bases,
        flowering,
        scale,
        bias,
        seed,
        season,
        0.0,
    )
}

fn try_vec<T: Clone>(len: usize, val: T, store: &'static str) -> Result<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(len).map_err(|_| Error::Memory {
        store,
        needed: (len as u64).saturating_mul(std::mem::size_of::<T>() as u64),
    })?;
    v.resize(len, val);
    Ok(v)
}

// Keep distinct joints outside the sub-millimetre contact tolerance.
pub(super) const JOINT_M: f64 = 0.0004;

/// The share of its shoot at which a side bud sits, or none for a bud at the
/// tip. Bending turns a bud's seat by the shoot's whole turn and the drawn
/// chord by half of it, so the seat leaves the chord and only its distance
/// from the shoot's foot is kept.
fn side_seat(pose: &SaggedPose, bud: usize, shoot: usize) -> Option<f64> {
    let foot = to_yup(pose.bases[shoot]);
    let length = to_yup(pose.tips[shoot]).distance(foot);
    let seat = to_yup(pose.bases[bud]).distance(foot);
    (length - seat > JOINT_M).then(|| (seat / length).max(0.01))
}

/// The shoots a cut met that the season is still drawing out, by segment: how
/// far it has brought them, and what a cut left of them, as shares of the whole.
type Opening = std::collections::BTreeMap<u32, (f64, f64)>;

/// How far behind a cut face the last twig of a limb stands, in the limb's
/// radii there: one that leaves at 27° to the limb or more comes out of the
/// bark, not out of the face.
pub(super) const BEHIND_FACE: f64 = 2.0;

/// The limbs a cut ended that nothing carries on from the end, by segment;
/// empty on a tree never cut.
fn cut_faces(arena: &Arena, pose: &SaggedPose) -> Result<Vec<bool>> {
    let segs = &arena.segs;
    let ended = |s: &Segment| s.alive() && s.flags & FLAG_SEVERED != 0 && !s.terminal_alive();
    if !segs.iter().any(ended) {
        return Ok(Vec::new());
    }
    let mut faces = try_vec(segs.len(), false, "skeleton")?;
    for (i, s) in segs.iter().enumerate() {
        faces[i] = ended(s);
        // The arena holds a shoot before what it bears.
        let p = s.parent as usize;
        if s.alive() && s.parent != u32::MAX && faces[p] && side_seat(pose, i, p).is_none() {
            faces[p] = false;
        }
    }
    Ok(faces)
}

/// The share of its shoot's drawn chord nearest to where `bud` stands.
fn chord_share(pose: &SaggedPose, bud: usize, shoot: usize) -> f64 {
    let foot = to_yup(pose.bases[shoot]);
    let chord = to_yup(pose.tips[shoot]) - foot;
    let squared = chord.dot(chord);
    if squared > 1e-12 {
        ((to_yup(pose.bases[bud]) - foot).dot(chord) / squared).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

#[inline]
pub(super) fn seg_steps(length: f64, is_rosette_stem: bool) -> usize {
    if is_rosette_stem {
        ((length / 0.10).ceil() as usize).clamp(1, 8)
    } else if length > 0.25 {
        2
    } else {
        1
    }
}

/// Convert borrowed closed-loop session parts into a `Tree` at `season` without cloning `Arena` or `LightField`.
/// Below the detail floor each primary retains one straight bearing edge.
#[allow(clippy::too_many_arguments)]
pub fn convert_to_tree_parts(
    arena: &Arena,
    light: &LightField,
    pose: &SaggedPose,
    age: u32,
    traits: &Traits,
    canopy: &CanopyParams,
    has_rosette_or_bases: bool,
    flowering: f64,
    scale: f64,
    bias: SupernaturalParams,
    seed: u32,
    season: SeasonPose,
    min_wood_radius: f64,
) -> Result<Tree> {
    convert_parts(
        arena,
        light,
        pose,
        age,
        traits,
        canopy,
        has_rosette_or_bases,
        flowering,
        scale,
        bias,
        seed,
        season,
        min_wood_radius,
        super::Buds::default(),
        None,
        None,
        None,
    )
}

/// The limbs of a tree as they are drawn, before its twigs, in grower metres.
#[derive(Clone)]
pub(super) struct LimbWood {
    pub tree: Tree,
    /// Each segment's drawn chord, seated on the wood that bears it.
    pub spans: Vec<Option<SegSpan>>,
    pub first: Vec<u32>,
    pub tip: Vec<u32>,
    /// The nodes that are a cut face, by the run they end.
    pub faces: Vec<u32>,
    basal_radius: f64,
}

impl LimbWood {
    /// How segment `i` narrows, `s` as it is drawn here.
    pub fn taper(&self, i: usize, s: &Segment) -> Taper {
        let Some(span) = &self.spans[i] else {
            return Taper::default();
        };
        let [first, tip] = [self.first[i], self.tip[i]].map(|n| &self.tree.nodes[n as usize]);
        let [foot, end] = [span.p0, span.p1].map(to_yup);
        let share = first.position.distance(foot) / end.distance(foot).max(SLIVER_M);
        Taper {
            reach: share * span.end * s.length,
            lost: (1.0 - tip.radius / drawn_radius(s)).max(0.0) / span.end,
        }
    }

    /// These limbs where a tree of `setting` is drawn, `stood` before its cuts.
    pub fn settled(
        &self,
        arena: &Arena,
        (age, traits): (u32, &Traits),
        setting: Setting,
        stood: &Before,
    ) -> Result<Tree> {
        let mut tree = self.tree.clone();
        tree.stood = stood.clone();
        tree.sky_scale = setting.scale;
        for (_, foot) in &mut tree.basal_feet {
            *foot = *foot * setting.scale;
        }
        apply_rosette_establishment(&mut tree, setting.canopy, traits, stood.stem)?;
        let collar = super::storage::collar_tissue(arena, traits);
        let nodes = (&self.first[..], &self.tip[..]);
        let basal = (self.basal_radius, collar.wood_radius);
        settle(&mut tree, arena, nodes, age, setting, basal);
        tree.root_wood_radius = root_wood(&tree, collar.wood_radius);
        // The foot of the stem flares by the roots it stands on.
        tree.roots = crate::pipeline::roots::layout_roots(
            &tree,
            &traits.roots,
            traits.coarse_root_ratio,
            &collar,
            setting.seed,
        )?;
        Ok(tree)
    }

    /// The node at or above the share `t` of segment `i`'s drawn chord, and how
    /// far on the way to it that is from the node before, which for a side
    /// limb's first stands inside its bearer.
    pub fn along(&self, i: usize, t: f64) -> Option<(u32, f64)> {
        let span = self.spans[i].as_ref()?;
        let [foot, end] = [span.p0, span.p1].map(to_yup);
        let at = t * end.distance(foot);
        let nodes = &self.tree.nodes;
        let ring = |k: u32| nodes[k as usize].position.distance(foot);
        let above = (self.first[i]..self.tip[i]).find(|&k| ring(k) >= at);
        let above = above.unwrap_or(self.tip[i]);
        let on = &nodes[above as usize];
        let below = &nodes[on.parent? as usize];
        let gap = on.position.distance(below.position).max(SLIVER_M);
        Some((above, (1.0 - (ring(above) - at) / gap).clamp(0.0, 1.0)))
    }

    /// How far along segment `i`'s drawn chord the share `share` of the way to
    /// its `node` is: `along`, the other way round.
    pub fn chord_share(&self, i: usize, node: u32, share: f64) -> Option<f64> {
        let span = self.spans[i].as_ref()?;
        let [foot, end] = [span.p0, span.p1].map(to_yup);
        let nodes = &self.tree.nodes;
        let on = &nodes[node as usize];
        let gap = on.position.distance(nodes[on.parent? as usize].position);
        let at = on.position.distance(foot) - (1.0 - share) * gap;
        Some((at / end.distance(foot).max(SLIVER_M)).clamp(0.0, 1.0))
    }
}

/// The radius a full-grown segment is drawn with where it has come down to it.
fn drawn_radius(s: &Segment) -> f64 {
    (s.section / std::f64::consts::PI).sqrt().max(0.0015)
}

/// Lays the limbs of `arena` where `pose` holds them. `owners` takes the arena
/// segment each node was emitted for (`u32::MAX` for the root) and how far along
/// that segment's span it stands, where a caller maps drawn wood back to the
/// wood the grower holds.
#[allow(clippy::too_many_arguments)]
pub(super) fn limb_wood(
    arena: &Arena,
    pose: &SaggedPose,
    age: u32,
    traits: &Traits,
    canopy: &CanopyParams,
    has_rosette_or_bases: bool,
    scale: f64,
    season: SeasonPose,
    mut owners: Option<&mut Vec<(u32, f64)>>,
) -> Result<LimbWood> {
    let segs = &arena.segs;
    let n = segs.len();
    let is_main = try_mark_main_stem(segs)?;
    let has_reiter = !arena.reiter.is_empty();
    let mut is_basal_birth = if has_reiter {
        try_vec(n, false, "skeleton")?
    } else {
        Vec::new()
    };
    let mut station_count = try_vec(n, 0usize, "skeleton")?;
    let mut attachments: Vec<(u32, f64, f64)> = Vec::new();
    let mut basal_feet = Vec::new();
    let mut basal_reiters: Vec<u32> = Vec::new();
    let mut max_basal_eff_r = 0.0_f64;
    {
        let mut total_basal = 0usize;
        for i in 0..n {
            let s = &segs[i];
            if s.alive()
                && s.parent != u32::MAX
                && has_reiter
                && arena.seg_reiter(i) > 0.0
                && arena.seg_reiter(s.parent as usize) == 0.0
            {
                is_basal_birth[i] = true;
                station_count[s.parent as usize] += 1;
                total_basal += 1;
            }
        }
        if total_basal > 0 {
            if traits.basal_stool_spread > 0. {
                basal_feet
                    .try_reserve(total_basal)
                    .map_err(|_| Error::Memory {
                        store: "skeleton",
                        needed: (total_basal * std::mem::size_of::<(u32, Vec3)>()) as u64,
                    })?;
            }
            basal_reiters
                .try_reserve(total_basal)
                .map_err(|_| Error::Memory {
                    store: "skeleton",
                    needed: (total_basal as u64) * (std::mem::size_of::<u32>() as u64),
                })?;
        }
        // Split the parent at each actual bud, independent of launch direction.
        let is_basal = |i: usize| has_reiter && is_basal_birth[i];
        let side_bud = |i: usize| {
            let s = &segs[i];
            if !s.alive() || s.parent == u32::MAX || is_basal(i) {
                return None;
            }
            side_seat(pose, i, s.parent as usize)
        };
        // A limb keeps its joints for the year in which a cut took what grew there.
        let mut joints: Vec<(u32, f64, f64)> = Vec::new();
        if let Some(before) = arena.uncut() {
            for (i, s) in segs.iter().enumerate().filter(|(_, s)| s.alive()) {
                let length = to_yup(pose.tips[i]).distance(to_yup(pose.bases[i]));
                let stood = before.limb(s.key).into_iter().flat_map(|l| l.stations());
                let stand = stood.filter(|at| length - at > JOINT_M);
                joints.extend(stand.map(|at| (i as u32, at / length, 0.)));
            }
        }
        let sides = (0..n).filter(|&i| side_bud(i).is_some()).count();
        let count = total_basal + sides + joints.len();
        if count > 0 {
            attachments.try_reserve(count).map_err(|_| Error::Memory {
                store: "skeleton",
                needed: (count as u64) * (std::mem::size_of::<(u32, f64, f64)>() as u64),
            })?;
            for i in 0..n {
                if let Some(t) = side_bud(i) {
                    station_count[segs[i].parent as usize] += 1;
                    attachments.push((segs[i].parent, t, 0.));
                }
                if !is_basal(i) {
                    continue;
                }
                let pu = segs[i].parent as usize;
                // Keep interior collar stations strictly above node 0 so surface/paths.rs
                // does not treat basal stems as duplicate trunk runs.
                let t_station = chord_share(pose, i, pu).max(0.01);
                attachments.push((
                    pu as u32,
                    t_station,
                    segs[i].section * segs[i].bearer_share(traits),
                ));
            }
            for joint in joints {
                station_count[joint.0 as usize] += 1;
                attachments.push(joint);
            }
            sort_by(&mut attachments, |a, b| {
                a.0.cmp(&b.0).then_with(|| a.1.total_cmp(&b.1))
            });
        }
    }

    let faced = cut_faces(arena, pose)?;
    let mut faces = Vec::new();
    for (count, &face) in station_count.iter_mut().zip(&faced) {
        *count += usize::from(face);
    }

    let mut cap = 1usize;
    let mut max_stations = 0usize;
    for (i, s) in segs.iter().enumerate() {
        if s.alive() {
            let base = seg_steps(s.length, has_rosette_or_bases && is_main[i]);
            let extra = station_count[i];
            let seg_cap = base.saturating_add(extra);
            cap = cap.saturating_add(seg_cap);
            if extra > 0 && seg_cap > max_stations {
                max_stations = seg_cap;
            }
        }
    }
    let mut stations: Vec<f64> = Vec::new();
    if max_stations > 0 {
        stations
            .try_reserve(max_stations)
            .map_err(|_| Error::Memory {
                store: "skeleton",
                needed: (max_stations as u64) * (std::mem::size_of::<f64>() as u64),
            })?;
    }
    let per_node = std::mem::size_of::<Node>()
        + std::mem::size_of::<[f32; 6]>()
        + std::mem::size_of::<u32>()
        + std::mem::size_of::<f64>();
    let refused = |_| Error::Memory {
        store: "skeleton",
        needed: (cap as u64) * (per_node as u64),
    };
    let mut nodes: Vec<Node> = Vec::new();
    let mut frames: Vec<[f32; 6]> = Vec::new();
    let mut keys: Vec<u32> = Vec::new();
    let mut lengths: Vec<f64> = Vec::new();
    nodes.try_reserve(cap).map_err(refused)?;
    frames.try_reserve(cap).map_err(refused)?;
    keys.try_reserve(cap).map_err(refused)?;
    lengths.try_reserve(cap).map_err(refused)?;

    let root_r = segs
        .first()
        .filter(|s| s.alive())
        .map(|s| {
            (s.section / std::f64::consts::PI)
                .sqrt()
                .max(traits.primary_radius_m.min(0.005))
        })
        .unwrap_or(0.01);
    let mut root = Node::root();
    root.position = segs
        .first()
        .map(|_| to_yup(pose.bases[0]))
        .unwrap_or(Vec3::ZERO);
    root.radius = root_r;
    root.start_radius = root_r;
    root.base_radius = root_r;
    root.kind = NodeKind::Structural;
    root.stem = false;
    nodes.push(root);
    if let Some(owners) = owners.as_deref_mut() {
        owners.push((u32::MAX, 1.0));
    }
    frames.push([0.0, 1.0, 0.0, 1.0, 0.0, 0.0]);
    keys.push(
        segs.first()
            .map(|s| (s.key as u32) ^ 0x524F_4F54)
            .unwrap_or(0),
    );
    lengths.push(0.0);

    // Precompute widest-child continuation chains so branch runs stay continuous.
    let mut first_child = try_vec(n, u32::MAX, "skeleton")?;
    let mut next_sibling = try_vec(n, u32::MAX, "skeleton")?;
    for i in 0..n {
        if !segs[i].alive() {
            continue;
        }
        let p = segs[i].parent;
        if p != u32::MAX {
            let pu = p as usize;
            next_sibling[i] = first_child[pu];
            first_child[pu] = i as u32;
        }
    }
    let mut best_child = try_vec(n, u32::MAX, "skeleton")?;
    let sawn = arena.sawn.iter().map(|face| (face.seg, face.taper));
    let sawn = mapped(sawn);
    for i in 0..n {
        if !segs[i].alive() {
            continue;
        }
        let mut best_sec = -1.0_f64;
        let mut c = first_child[i];
        while c != u32::MAX {
            let ci = c as usize;
            if !(has_reiter && is_basal_birth[ci]) && segs[ci].section > best_sec {
                best_sec = segs[ci].section;
                best_child[i] = c;
            }
            c = next_sibling[ci];
        }
        if has_reiter && best_child[i] == u32::MAX {
            let mut c = first_child[i];
            while c != u32::MAX {
                let ci = c as usize;
                if segs[ci].flags & FLAG_STOOL == 0 && segs[ci].section > best_sec {
                    best_sec = segs[ci].section;
                    best_child[i] = c;
                }
                c = next_sibling[ci];
            }
        }
    }

    let mut seg_first_node = try_vec(n, u32::MAX, "skeleton")?;
    let mut seg_tip_node = try_vec(n, u32::MAX, "skeleton")?;
    let mut seg_run_id = try_vec(n, 0u32, "skeleton")?;
    let mut seg_spans: Vec<Option<SegSpan>> = try_vec(n, None, "skeleton")?;
    let mut seg_elong = try_vec(n, 0.0_f64, "skeleton")?;
    let mut opening = Opening::new();
    let (mut past, mut onward) = (Vec::new(), Vec::new());
    let mut seg_p0 = try_vec(n, Vec3::ZERO, "skeleton")?;
    let mut ended = Vec::new();
    let mut branch_crowns = Vec::new();
    let mc = ModelConstants::default();

    // Emit segments in parent-before-child topological order (arena invariant: parent < child).
    for i in 0..n {
        let s = &segs[i];
        if !s.alive() {
            continue;
        }
        // Root segment (parent == u32::MAX, birth_year == 0) always remains; all
        // committed-year flushes (including age == 1) unfold smoothly during spring.
        let is_new_flush = s.parent != u32::MAX && s.birth_year == age as u16;
        let (mut par_node, mut is_lateral) = if s.parent == u32::MAX {
            (0u32, false)
        } else {
            let pu = s.parent as usize;
            let pn = seg_tip_node[pu];
            if pn == u32::MAX {
                continue;
            }
            (pn, best_child[pu] != i as u32)
        };
        let mut elong = if is_new_flush {
            season.shoot_elong
        } else {
            1.0
        };
        let raw_p0 = to_yup(pose.bases[i]);
        let raw_p1 = to_yup(pose.tips[i]);
        let basal_anchor = has_reiter && is_basal_birth[i];
        let seat = if basal_anchor || s.parent == u32::MAX {
            None
        } else {
            side_seat(pose, i, s.parent as usize)
        };
        let (mut p0, shifted) = if s.flags & FLAG_STOOL == 0
            && s.parent != u32::MAX
            && (seg_elong[s.parent as usize] < 1.0 || opening.contains_key(&s.parent))
        {
            // Keep same-year children attached strictly along their parent's
            // current shortened span; skip lateral buds not yet reached by the
            // elongating parent shoot.
            let pu = s.parent as usize;
            let t_on_par = seat.unwrap_or_else(|| chord_share(pose, i, pu));
            // A shoot opens the buds it reaches, cut or whole.
            let (open, left) = *opening.get(&s.parent).unwrap_or(&(seg_elong[pu], 1.0));
            let at = t_on_par * left;
            if at >= open {
                continue;
            }
            let rem = 1.0 - at;
            let child_elong = if rem > 1e-6 {
                let raw_ce = (open - at) / rem;
                if raw_ce > 1.0 {
                    1.0
                } else {
                    raw_ce
                }
            } else {
                0.0
            };
            if child_elong <= 0.01 {
                continue;
            }
            if child_elong < elong {
                elong = child_elong;
            }
            let chord = to_yup(pose.tips[pu]) - to_yup(pose.bases[pu]);
            (seg_p0[pu] + chord * t_on_par, true)
        } else {
            (raw_p0, false)
        };
        // During spring unfolding or for interior basal collar births, anchor
        // lateral buds to the closest emitted node along the parent by 3D
        // distance so the rendered run exits directly from its collar station
        // regardless of parent lean or sprout length.
        // A continuation already owns the tip, even after a basal collar moved.
        let lateral_anchor = seat.is_some();
        if (is_lateral && shifted || basal_anchor || lateral_anchor) && s.parent != u32::MAX {
            let pu = s.parent as usize;
            let first = seg_first_node[pu];
            let last = seg_tip_node[pu];
            if first != u32::MAX && last != u32::MAX && first <= last {
                // A side bud's joint is at its share of the drawn parent, which
                // moved as a whole unless it is basal and kept its tip. Spring
                // positions already use the emitted base.
                let target = match seat {
                    Some(t) if !shifted => {
                        let foot = seg_p0[pu];
                        let basal = has_reiter && is_basal_birth[pu];
                        let from = if basal { foot } else { to_yup(pose.bases[pu]) };
                        foot + (to_yup(pose.tips[pu]) - from) * t
                    }
                    _ => p0,
                };
                let mut best = last;
                let mut best_d2 = (nodes[last as usize].position - target)
                    .dot(nodes[last as usize].position - target);
                for cand in first..last {
                    let diff = nodes[cand as usize].position - target;
                    let d2 = diff.dot(diff);
                    if d2 < best_d2 {
                        best_d2 = d2;
                        best = cand;
                    }
                }
                par_node = best;
                if lateral_anchor && best != last {
                    is_lateral = true;
                }
                if basal_anchor && !shifted {
                    if s.flags & FLAG_STOOL == 0 {
                        p0 = nodes[best as usize].position;
                    }
                    if best != last {
                        is_lateral = true;
                    }
                }
            }
        }
        // Seat ordinary shoots and their continuations as a rigid
        // translation. Moving only the base can reverse a short shoot.
        let ordinary = s.parent != u32::MAX && !basal_anchor && s.flags & FLAG_STOOL == 0;
        if ordinary {
            p0 = nodes[par_node as usize].position;
        }
        let r_base = drawn_radius(s);
        let r = if elong < 1.0 {
            let scaled = r_base * (0.45 + 0.55 * elong);
            if scaled > 0.0005 {
                scaled
            } else {
                0.0005
            }
        } else {
            r_base
        };
        let (mut taper, mut whole_shoot) = (sawn.get(&(i as u32)).copied(), None);
        let mut grown_length = s.length;
        if let (Some(taper), true) = (&mut taper, elong < 1.0) {
            let was = arena.uncut().and_then(|before| before.hung(s.key));
            grown_length = was.map_or(s.length, |was| f64::from(was.length).max(s.length));
            let left = s.length / grown_length;
            opening.insert(i as u32, (elong, left));
            let (narrowed, out, lost) = taper.opening(r, elong, left);
            if out == 1.0 {
                whole_shoot = Some((elong * grown_length, r, lost));
            }
            (*taper, elong) = (narrowed, out);
        }
        // The season has yet to bring it to where a cut ended it.
        let short_of_it = taper.is_some() && elong < 1.0;
        let face_shown = faced.get(i) == Some(&true) && !short_of_it;
        let par_r = nodes[par_node as usize].radius;
        // Wood narrows to the tip it grew, not to the end a saw gave it: a cut
        // piece keeps the taper it had.
        let grown_tip = best_child[i] == u32::MAX && taper.is_none();
        let foot_r = if is_lateral { r } else { par_r.max(r) };
        let tip_r = if grown_tip { tip_radius(r) } else { r };
        let p1 = if shifted || (ordinary && p0 != raw_p0) {
            Vec3::new(
                p0.x + (raw_p1.x - raw_p0.x) * elong,
                p0.y + (raw_p1.y - raw_p0.y) * elong,
                p0.z + (raw_p1.z - raw_p0.z) * elong,
            )
        } else if elong < 1.0 {
            // Interpolate from the actual anchor `p0` to `raw_p1` so spring
            // elongation approaches `raw_p1` continuously as `elong -> 1.0`
            // even when `p0` was anchored to an interior collar station.
            Vec3::new(
                p0.x + (raw_p1.x - p0.x) * elong,
                p0.y + (raw_p1.y - p0.y) * elong,
                p0.z + (raw_p1.z - p0.z) * elong,
            )
        } else {
            raw_p1
        };
        let h_y = to_yup(pose.headings[i]);
        // Every shoot has wood, however little it grew: its node carries its
        // leaves, its flowers and its years, and stands apart from its bearer.
        let grown = p1.distance(p0);
        let p1 = if grown >= SLIVER_M {
            p1
        } else if grown > 1e-9 {
            p0 + (p1 - p0) * (SLIVER_M / grown)
        } else {
            p0 + h_y.normalized() * SLIVER_M
        };
        let s_y = to_yup(pose.sides[i]);
        let steps = seg_steps(grown_length, has_rosette_or_bases && is_main[i]);
        // How far from its foot a shoot cut while it opens had its rings.
        let rings = |k: usize| whole_shoot.map(|(long, ..)| long * k as f64 / steps as f64);
        let has_extra_stations = station_count[i] > 0 || whole_shoot.is_some();
        let mut attachment_range = 0usize..0usize;
        let (mut wood_end, mut end_share) = (p1, 1.0);
        if has_extra_stations {
            stations.clear();

            let start = attachments.partition_point(|&(pu, _, _)| pu < i as u32);
            let mut end = start;
            while end < attachments.len() && attachments[end].0 == i as u32 {
                let t_st = attachments[end].1;
                if elong >= 1.0 {
                    stations.push(t_st);
                } else if t_st < elong {
                    let f_scaled = t_st / elong;
                    if f_scaled > 0.01 && f_scaled < 1.0 {
                        stations.push(f_scaled);
                    }
                }
                end += 1;
            }
            attachment_range = start..end;
            // A bud near mid-shoot supplies the subdivision itself.
            let has_mid = steps == 2 && stations.iter().any(|&t| (t - 0.5).abs() < 0.25);
            for st in 1..=steps {
                let at = rings(st).map_or(st as f64 / steps as f64, |ring| ring / s.length);
                if st == steps || !has_mid && at < 1.0 {
                    stations.push(at.min(1.0));
                }
            }
            // A shoot that opens is straight there.
            if face_shown && whole_shoot.is_none() {
                let behind = 1.0 - BEHIND_FACE * r / p1.distance(p0);
                stations.extend((behind > 0.0).then_some(behind));
            }
            sort_by(&mut stations, f64::total_cmp);
            // A tip that died in an earlier year is shed down to the last
            // living bud, which carries the limb on. A cut keeps its stub.
            if !is_new_flush && !s.terminal_alive() && s.flags & FLAG_SEVERED == 0 {
                let mut end = 0.0_f64;
                let mut bud = first_child[i];
                while bud != u32::MAX {
                    let b = bud as usize;
                    if !(has_reiter && is_basal_birth[b]) {
                        end = end.max(side_seat(pose, b, i).unwrap_or(1.0));
                    }
                    bud = next_sibling[b];
                }
                if end > 0.0 && end < 1.0 {
                    stations.retain(|&t| t <= end);
                    (wood_end, end_share) = (p0.lerp(p1, end), end);
                }
            }
            let length = p1.distance(p0);
            // Deduplicate near-coincident fractions while keeping the terminal 1.0 station.
            let mut w = 0usize;
            for r_idx in 0..stations.len() {
                let f = stations[r_idx];
                if w == 0 || (f - stations[w - 1]) * length > JOINT_M {
                    stations[w] = f;
                    w += 1;
                } else if (f - 1.0).abs() <= 1e-6 {
                    stations[w - 1] = 1.0;
                }
            }
            stations.truncate(w);
        }
        let n_emit = if has_extra_stations {
            stations.len()
        } else {
            steps
        };
        let run_branch = if is_lateral || par_node == 0 {
            nodes.len() as u32
        } else {
            seg_run_id[s.parent as usize]
        };
        seg_run_id[i] = run_branch;
        let run_base_r = if is_lateral || par_node == 0 {
            r
        } else {
            nodes[run_branch as usize].base_radius
        };

        let first_emitted = nodes.len() as u32;
        let mut mid_pt = Vec3::new(
            0.5 * (p0.x + wood_end.x),
            0.5 * (p0.y + wood_end.y),
            0.5 * (p0.z + wood_end.z),
        );
        let mut prev_f = 0.0_f64;
        let mut prev_r_st = r;
        let leader_sec = if has_extra_stations && best_child[i] != u32::MAX {
            segs[best_child[i] as usize].section
        } else {
            0.0
        };
        let sec_scale = if has_extra_stations && r_base > 0.0 {
            let ratio = r / r_base;
            ratio * ratio
        } else {
            1.0
        };
        for st_idx in 0..n_emit {
            let st = st_idx + 1;
            let f = if has_extra_stations {
                stations[st_idx]
            } else {
                (st as f64) / (steps as f64)
            };
            let pos = Vec3::new(
                p0.x + f * (p1.x - p0.x),
                p0.y + f * (p1.y - p0.y),
                p0.z + f * (p1.z - p0.z),
            );
            if !has_extra_stations && st * 2 == steps {
                mid_pt = pos;
            }
            let r_st = if has_extra_stations
                && attachments[attachment_range.clone()]
                    .iter()
                    .any(|a| a.2 > 0.)
            {
                // Conserve cross-sectional pipe area along the root stool: each
                // departing basal stem smoothly sheds its cross-section above its
                // emergence station down to the continuing leader's girth, with a
                // gentle taper-slope floor so short collar segments never form a shelf.
                let t_unscaled = f * elong;
                let mut area = std::f64::consts::PI * r * r;
                for &(_, t_st, child_sec) in &attachments[attachment_range.clone()] {
                    let t_end = (t_st + 0.45).min(1.0);
                    let w = if t_unscaled <= t_st {
                        0.0
                    } else if t_unscaled >= t_end || t_end <= t_st + 1e-9 {
                        1.0
                    } else {
                        let u = (t_unscaled - t_st) / (t_end - t_st);
                        u * u * (3.0 - 2.0 * u)
                    };
                    area -= w * child_sec * sec_scale;
                }
                let min_area = (leader_sec * sec_scale).max(std::f64::consts::PI * 0.0015 * 0.0015);
                let r_pipe = (area.max(min_area) / std::f64::consts::PI).sqrt();
                let r_lin = r + (tip_r - r) * f;
                let step_ds = s.length * elong * (f - prev_f).max(0.0);
                let r_floor = (prev_r_st - 0.30 * step_ds).max(0.0015);
                let r_clamped = r_pipe.max(r_floor).min(r_lin).min(prev_r_st);
                prev_r_st = r_clamped;
                r_clamped
            } else if let Some(taper) = taper {
                taper.radius(r, foot_r, s.length * elong, f)
            } else {
                r + (tip_r - r) * f
            };
            let first_of_lateral = is_lateral && st == 1;
            let idx = nodes.len() as u32;
            let mut node = Node::root();
            // Keep the tip's birth identity when lateral buds subdivide the run.
            let ordinal = if st == n_emit {
                steps
            } else if st >= steps {
                st + 1
            } else {
                st
            };
            node.identity = NodeIdentity::lineage(s.key.wrapping_add(ordinal as u64));
            node.shoot = ShootState {
                bud_fate: if first_of_lateral {
                    BudFate::Lateral
                } else {
                    BudFate::Terminal
                },
            };
            node.position = pos;
            node.parent = Some(par_node);
            node.radius = r_st;
            node.start_radius = if first_of_lateral {
                if r > r_st {
                    r
                } else {
                    r_st
                }
            } else {
                nodes[par_node as usize].radius.max(r_st)
            };
            node.base_radius = run_base_r;
            node.branch = run_branch;
            let is_clump_stem = has_reiter && (s.order == 0 || arena.seg_reiter(i) > 0.0);
            node.stem = is_main[i] || is_clump_stem;
            node.cut =
                st == n_emit && s.flags & FLAG_SEVERED != 0 && !s.terminal_alive() && !short_of_it;
            node.kind = if is_main[i] || is_clump_stem || r_st >= 0.05 * root_r {
                NodeKind::Structural
            } else {
                NodeKind::Branch
            };
            if first_of_lateral {
                node.codominant = codominance(r, par_r);
            }
            if has_reiter && st == 1 && is_basal_birth[i] {
                basal_reiters.push(idx);
                if s.flags & FLAG_STOOL != 0 {
                    basal_feet.push((idx, p0 * scale));
                }
                let sf = smoothstep(0.01, 0.25, elong);
                max_basal_eff_r = max_basal_eff_r.max(r_st * sf);
            }
            if node.cut {
                let was = arena.uncut().and_then(|before| before.limb(s.key));
                onward.extend(was.map(|was| {
                    let [foot, end] = [was.span.p0, was.span.p1].map(to_yup);
                    let moved = pos - (foot + (end - foot).normalized() * pos.distance(p0));
                    let joints = was.joints[1..].iter().chain(&was.onward);
                    Onward {
                        node: idx,
                        from: first_emitted.min(idx),
                        joints: joints.map(|&p| to_yup(p) + moved).collect(),
                    }
                }));
            }
            nodes.push(node);
            // A ring the cut gave it lies between two the whole shoot had.
            let added = whole_shoot.filter(|_| {
                let ends = &attachments[attachment_range.clone()];
                let had = |k: usize| rings(k).is_some_and(|at| (at / s.length - f).abs() < 1e-9);
                !(1..=steps).any(had) && !ends.iter().any(|a| (a.1 - f).abs() < 1e-9)
            });
            past.extend(added.map(|(long, own, lost)| {
                let at = f * s.length;
                let next = (1..=steps).filter_map(rings).find(|&ring| ring > at);
                let next = next.unwrap_or(long).max(at);
                (idx, [next - at, own * (1.0 - lost * next / long)])
            }));
            if let Some(owners) = owners.as_deref_mut() {
                owners.push((i as u32, f / end_share));
            }
            frames.push([
                h_y.x as f32,
                h_y.y as f32,
                h_y.z as f32,
                s_y.x as f32,
                s_y.y as f32,
                s_y.z as f32,
            ]);
            keys.push((s.key as u32).wrapping_add(ordinal as u32));
            let step_len = if has_extra_stations {
                s.length * elong * (f - prev_f)
            } else {
                s.length * elong / (steps as f64)
            };
            lengths.push(step_len.max(0.002));
            prev_f = f;
            par_node = idx;
        }
        seg_first_node[i] = first_emitted;
        seg_tip_node[i] = par_node;
        if face_shown {
            faces.push(par_node);
        }
        // An end bears a crown only while it grows, a stem's as a branch's.
        let grows = s.terminal_alive() && s.flags & FLAG_SEVERED == 0;
        let stem = nodes[par_node as usize].stem;
        if stem && !grows {
            ended.push(par_node);
        }
        if canopy.branch_rosette > 0.
            && has_rosette_or_bases
            && !stem
            && grows
            && traits.shoot_max_m > 0.
        {
            // A widest-child wood run may continue through a fork. Stop
            // there even on its stronger arm, so sisters never share boots.
            let mut first = i;
            while segs[first].parent != u32::MAX {
                let parent = segs[first].parent as usize;
                if segs[first].key != continuation_key(segs[parent].key, segs[first].birth_year)
                    || segs[parent].terminal_alive()
                    || next_sibling[first_child[parent] as usize] != u32::MAX
                    || nodes[seg_tip_node[parent] as usize].stem
                {
                    break;
                }
                first = parent;
            }
            let v = s
                .extension_with_reiter(arena.seg_reiter(i), traits, &mc)
                .clamp(0., 1.)
                * (s.length / traits.shoot_max_m).clamp(0., 1.);
            let draw = super::rng::unit_f64(super::rng::key_mix(
                segs[first].key,
                0x524f_5345_5454_4500,
                0,
                0,
            ));
            let mut share = smoothstep(0.8 * draw, 0.2 + 0.8 * draw, canopy.branch_rosette * v);
            // A newly born lateral opens with its shoot. A continuation
            // already has a crown to carry into spring.
            if is_new_flush && s.key != continuation_key(segs[s.parent as usize].key, s.birth_year)
            {
                share *= elong;
            }
            if share > 0. {
                branch_crowns.push((par_node, seg_first_node[first], share));
            }
        }
        seg_elong[i] = elong;
        seg_p0[i] = p0;
        seg_spans[i] = Some(SegSpan {
            p0: to_zup(p0),
            pm: to_zup(mid_pt),
            p1: to_zup(wood_end),
            end: end_share,
        });
    }

    let branch = |face: u32| &nodes[face as usize].branch;
    sort_by(&mut faces, |a, b| branch(*a).cmp(branch(*b)));
    let crossover = nodes.len();
    let mut faces_shown = super::rings::faces(arena, &seg_tip_node);
    for (node, _) in &past {
        if let Ok(k) = faces_shown.binary_search_by_key(node, |face| face.at) {
            faces_shown[k].drawn = Drawn::default();
        }
    }
    let tree = Tree {
        nodes,
        crossover,
        frames,
        keys,
        past,
        onward,
        grown: lengths,
        ended,
        branch_crowns,
        year: Some(Year {
            age: f64::from(age) - 1. + season.passed,
            springs: age,
            budburst: 0.0,
            elongation: 226.0,
            expansion: 139.0,
        }),
        basal_reiters,
        basal_feet,
        stool_spread: traits.basal_stool_spread,
        faces: faces_shown,
        ..Tree::default()
    };
    Ok(LimbWood {
        tree,
        spans: seg_spans,
        first: seg_first_node,
        tip: seg_tip_node,
        faces,
        basal_radius: max_basal_eff_r,
    })
}

/// `limb_wood` with its twigs, light, scale and roots; also where each limb
/// was drawn, in grower metres.
#[allow(clippy::too_many_arguments)]
fn convert_parts(
    arena: &Arena,
    light: &LightField,
    pose: &SaggedPose,
    age: u32,
    traits: &Traits,
    canopy: &CanopyParams,
    has_rosette_or_bases: bool,
    flowering: f64,
    scale: f64,
    bias: SupernaturalParams,
    seed: u32,
    season: SeasonPose,
    min_wood_radius: f64,
    buds: super::Buds,
    ground: Option<&(dyn Fn(f64, f64) -> f64 + Sync)>,
    mut owners: Option<&mut Vec<(u32, f64)>>,
    sky_env: Option<(&[ExternalCanopy], &Arc<[Occluder]>)>,
) -> Result<Tree> {
    let segs = &arena.segs;
    let mc = ModelConstants::default();
    let LimbWood {
        mut tree,
        spans: seg_spans,
        first: seg_first_node,
        tip: seg_tip_node,
        faces,
        basal_radius: max_basal_eff_r,
    } = limb_wood(
        arena,
        pose,
        age,
        traits,
        canopy,
        has_rosette_or_bases,
        scale,
        season,
        owners.as_deref_mut(),
    )?;
    let last = arena.last_summer(season.keeps);
    let autumn = arena.autumn.as_deref().filter(|_| season.outlasting);
    if traits.cauline_frac > 0.0 {
        let mut carried = append_carried_twigs(
            arena,
            pose,
            &seg_spans,
            &seg_tip_node,
            light,
            &seg_first_node,
            &faces,
            age,
            canopy.cauline_stem_share,
            traits,
            flowering,
            scale,
            min_wood_radius,
            None,
            (last, autumn),
            season.leaf_in,
            &mut tree,
        )?;
        if let Some(c) = carried.as_mut() {
            c.season_leaf_keep = season.leaf_keep;
            c.senescence = season.colouring as f32;
            c.season_leaf_scale = season.leaf_scale;
        }
        tree.carried = carried;
    }
    let (mut lit, mut then) = (Vec::new(), None);
    if !tree.blooms.is_empty() || buds.lateral > 0. || buds.stay > 1. {
        let nodes = [&seg_first_node[..], &seg_tip_node[..]];
        lit = super::bloom_light::response(&tree, arena, light, nodes)?;
        then = autumn
            .map(|then| then.lit(&tree, arena, nodes))
            .transpose()?;
        let formed = then.as_ref().unwrap_or(&lit);
        tree.blooms.retain_mut(|b| {
            b.share *= formed[b.node as usize];
            b.share > 0.
        });
    }
    let living = super::dead::Living {
        pose,
        spans: &seg_spans,
        first: &seg_first_node,
        tip: &seg_tip_node,
    };
    let when = (age, season.passed);
    super::dead::lay(
        &mut tree,
        arena,
        &living,
        when,
        traits.dead_wood_years_per_cm,
        owners,
    )?;

    // Build mature volumetric sky_visibility field from realized sagged foliage +
    // external neighbors + occluders, extending down to ground (z = 0).
    let (ext_canopies, env_occluders) = match sky_env {
        Some((ext, occ)) => {
            let collar = pose.bases.first().copied().unwrap_or([0.0; 3]);
            for solid in occ.iter() {
                solid.check(collar)?;
            }
            (ext, occ)
        }
        None => (light.external(), light.occluders()),
    };
    let area_scale = (season.leaf_keep * season.leaf_scale * season.leaf_scale).max(0.0);
    let mut deposits = Vec::new();
    match arena.uncut() {
        // The leaves a cut left are as large as they grew in the whole crown.
        Some(before) if area_scale > 0.0 => {
            let hung = before.leaf.iter();
            deposits.extend(hung.map(|&(at, area)| (at, area * area_scale)));
        }
        _ => super::pass2::collect_sagged_light_deposits(
            arena,
            &|i| seg_spans[i].as_ref().map(|s| (s.p0, s.p1)),
            traits,
            &mc,
            area_scale,
            &mut deposits,
        ),
    }
    let mut scratch = super::light::LightScratch::default();
    let sky_light = LightField::try_build_sky_visibility(
        &deposits,
        traits.extinction_k,
        &mut scratch,
        ext_canopies,
        env_occluders,
        true,
    )?;
    let sky_arc = std::sync::Arc::new(sky_light);
    let mut node_sky = Vec::new();
    node_sky
        .try_reserve_exact(tree.nodes.len())
        .map_err(|_| Error::Memory {
            store: "node sky visibility",
            needed: tree.nodes.len() as u64,
        })?;
    for node in &tree.nodes {
        let zup = to_zup(node.position);
        let v = sky_arc.sample([zup[0], zup[1], zup[2].max(0.0)]);
        node_sky.push(super::light::quantize_sky_visibility(v));
    }
    tree.sky_visibility = node_sky;
    tree.sky_light = Some(sky_arc);
    tree.sky_scale = if scale > 1e-9 { scale } else { 1.0 };

    tree.stood = arena.stood.clone();
    let pre_rosette_max_y = stem_top(&tree, canopy);
    let stem_height = pre_rosette_max_y.max(tree.stood.stem);
    apply_rosette_establishment(&mut tree, canopy, traits, stem_height)?;
    if pre_rosette_max_y > 0.0 {
        tree.sky_y_shift = (pre_rosette_max_y - stem_top(&tree, canopy)).max(0.0);
    }
    let setting = Setting {
        canopy,
        scale,
        writhe: bias,
        seed,
        keeps: season.keeps,
    };
    let collar = super::storage::collar_tissue(arena, traits);
    let nodes = (&seg_first_node[..], &seg_tip_node[..]);
    let basal = (max_basal_eff_r, collar.wood_radius);
    let stem_foot = settle(&mut tree, arena, nodes, age, setting, basal);
    // Move each rooted axis before placing its buds and aerial roots.
    let mut lifts = Vec::new();
    let ground = ground.filter(|_| !tree.basal_feet.is_empty());
    let support = smoothstep(0., 0.5, traits.basal_stool_spread);
    let height = |x, z| ground.map_or(0., |sample| sample(x, z) * support);
    if ground.is_some() {
        lifts = try_vec(tree.nodes.len(), 0., "cane elevations")?;
        let mut births = tree.basal_feet.iter_mut().peekable();
        for (i, node) in tree.nodes.iter_mut().enumerate() {
            let dy = if let Some((_, foot)) = births.next_if(|pair| pair.0 as usize == i) {
                let dy = height(foot.x, foot.z);
                if !dy.is_finite() {
                    return Err(Error::InvalidInput("non-finite cane elevation"));
                }
                foot.y += dy;
                dy
            } else {
                node.parent.map_or(0., |p| lifts[p as usize])
            };
            node.position.y += dy;
            lifts[i] = dy;
        }
    }
    if buds.any() {
        let stock = super::wood_buds::Stock {
            arena,
            first: &seg_first_node,
            tip: &seg_tip_node,
            lifts: &lifts,
            lit: then.as_ref().unwrap_or(&lit),
            autumn,
            age,
            spacing: scale / traits.bud_stock_per_m,
            turn: traits.phyllotaxis_rad,
        };
        super::wood_buds::place(&mut tree, &stock, buds)?;
    }
    if traits.prickle_density > 0. {
        let bark = super::prickles::Bark {
            arena,
            first: &seg_first_node,
            tip: &seg_tip_node,
            lifts: &lifts,
            scale,
            passed: season.passed,
        };
        super::prickles::place(&mut tree, &bark, traits)?;
    }
    super::limb_ends::keep(&mut tree, arena, &seg_tip_node, &lit, flowering, buds.stay)?;
    tree.root_wood_radius = root_wood(&tree, collar.wood_radius);
    tree.roots = if traits.roots.adventitious_rooting > 0. && traits.coarse_root_ratio > 0. {
        use crate::pipeline::roots::aerial;
        let spans = segs.iter().enumerate().filter_map(|(i, s)| {
            (seg_first_node[i] != u32::MAX).then(|| aerial::Span {
                frame: arena.root_frames.get(i).map(|ends| {
                    ends.map(|p| {
                        let mut q = to_yup(p.map(f64::from));
                        if pre_rosette_max_y > 0. && tree.nodes[seg_first_node[i] as usize].stem {
                            q = established_position(
                                q,
                                stem_foot,
                                traits.shoot_max_m.max(1e-3),
                                canopy.frond_establishment,
                            );
                        }
                        let mut point = q * scale;
                        if let Some(dy) = lifts.get(seg_first_node[i] as usize) {
                            point.y += dy;
                        }
                        point
                    })
                }),
                first: seg_first_node[i],
                last: seg_tip_node[i],
                key: s.key,
                order: s.order,
                years: (f64::from(age) - f64::from(s.birth_year) + season.shoot_elong - 1.).max(0.),
            })
        });
        aerial::grow(
            &tree,
            &traits.roots,
            traits.coarse_root_ratio,
            &collar,
            seed,
            spans,
            &height as &dyn Fn(f64, f64) -> f64,
        )?
    } else {
        crate::pipeline::roots::layout_roots(
            &tree,
            &traits.roots,
            traits.coarse_root_ratio,
            &collar,
            seed,
        )?
    };
    Ok(tree)
}

/// Convert borrowed closed-loop session parts into a pipeline `Tree` at `season`
/// using the same scale/flowering/supernatural rules as `grow`.
pub(crate) fn tree_from_parts(
    arena: &Arena,
    light: &LightField,
    pose: &SaggedPose,
    age: u32,
    traits: &Traits,
    input: &GrowInput<'_>,
    season: SeasonPose,
) -> Result<Tree> {
    let has_rosette_or_bases = input.canopy.rosette_fronds > 0.0
        || (input.canopy.leaf_bases > 0.0 && input.canopy.leaf_base_length > 0.0);
    let scale = effective_scale(input);
    let flowering = flowering_share(&input.supernatural, input.flowering);
    convert_parts(
        arena,
        light,
        pose,
        age,
        traits,
        &input.canopy,
        has_rosette_or_bases,
        flowering,
        scale,
        input.bias_supernatural,
        input.seed,
        season,
        input.min_wood_radius,
        input.buds,
        input.ground,
        None,
        None,
    )
}

/// Convert borrowed closed-loop session parts into a pipeline `Tree` at `season`
/// using the session's live external canopies and occluders for volumetric `sky_visibility`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tree_from_parts_with_env(
    arena: &Arena,
    light: &LightField,
    pose: &SaggedPose,
    age: u32,
    traits: &Traits,
    input: &GrowInput<'_>,
    season: SeasonPose,
    external: &[ExternalCanopy],
    occluders: &Arc<[Occluder]>,
    owners: Option<&mut Vec<(u32, f64)>>,
) -> Result<Tree> {
    let has_rosette_or_bases = input.canopy.rosette_fronds > 0.0
        || (input.canopy.leaf_bases > 0.0 && input.canopy.leaf_base_length > 0.0);
    let scale = effective_scale(input);
    let flowering = flowering_share(&input.supernatural, input.flowering);
    convert_parts(
        arena,
        light,
        pose,
        age,
        traits,
        &input.canopy,
        has_rosette_or_bases,
        flowering,
        scale,
        input.bias_supernatural,
        input.seed,
        season,
        input.min_wood_radius,
        input.buds,
        input.ground,
        owners,
        Some((external, occluders)),
    )
}

/// The summer tree `tree_from_parts` converts, with the arena segment each
/// of its wood nodes was emitted for and its share of the way along it. Dead
/// piece `k` is numbered `k` past the last segment, and a node of neither
/// `u32::MAX`.
pub(crate) fn tree_with_owners(
    arena: &Arena,
    light: &LightField,
    pose: &SaggedPose,
    age: u32,
    traits: &Traits,
    input: &GrowInput<'_>,
) -> Result<(Tree, Vec<(u32, f64)>)> {
    let has_rosette_or_bases = input.canopy.rosette_fronds > 0.0
        || (input.canopy.leaf_bases > 0.0 && input.canopy.leaf_base_length > 0.0);
    let mut owners = Vec::new();
    let tree = convert_parts(
        arena,
        light,
        pose,
        age,
        traits,
        &input.canopy,
        has_rosette_or_bases,
        flowering_share(&input.supernatural, input.flowering),
        effective_scale(input),
        input.bias_supernatural,
        input.seed,
        SeasonPose::summer(),
        input.min_wood_radius,
        input.buds,
        input.ground,
        Some(&mut owners),
        None,
    )?;
    Ok((tree, owners))
}

/// The limbs of the committed summer tree in the grower's metres.
pub(super) fn summer_limbs(
    arena: &Arena,
    pose: &SaggedPose,
    age: u32,
    traits: &Traits,
    canopy: &CanopyParams,
) -> Result<LimbWood> {
    let has_rosette_or_bases =
        canopy.rosette_fronds > 0.0 || (canopy.leaf_bases > 0.0 && canopy.leaf_base_length > 0.0);
    let season = SeasonPose::summer();
    limb_wood(
        arena,
        pose,
        age,
        traits,
        canopy,
        has_rosette_or_bases,
        1.0,
        season,
        None,
    )
}

/// The tree of the committed summer as far as the wood below a cut is laid out
/// by it, and by what stood before its earlier cuts.
pub(super) fn stood(
    arena: &Arena,
    light: &LightField,
    pose: &SaggedPose,
    age: u32,
    traits: &Traits,
    setting: Setting,
) -> Result<Stood> {
    let Setting { canopy, scale, .. } = setting;
    let limbs = summer_limbs(arena, pose, age, traits, canopy)?;
    let mut tree = limbs.tree;
    if traits.cauline_frac > 0.0 {
        append_carried_twigs(
            arena,
            pose,
            &limbs.spans,
            &limbs.tip,
            light,
            &limbs.first,
            &limbs.faces,
            age,
            canopy.cauline_stem_share,
            traits,
            0.0,
            scale,
            0.0,
            None,
            (arena.last_summer(setting.keeps), None),
            1.0,
            &mut tree,
        )?;
    }
    let stem = stem_top(&tree, canopy);
    apply_rosette_establishment(&mut tree, canopy, traits, stem.max(arena.stood.stem))?;
    for node in &mut tree.nodes {
        node.position.y -= burial(canopy) / scale;
    }
    apply_scale(&mut tree, scale);
    let height = top(&tree);
    tree.stood = Stood {
        height: arena.stood.height,
        ..Stood::default()
    }
    .into();
    apply_writhe_bias(&mut tree, setting.writhe, setting.seed);
    let now = Stood {
        height,
        stem,
        volume: crate::pipeline::roots::shoot_volume(&tree),
        crown: breadth(&tree, canopy.rachis_length * scale),
        coats: crate::pipeline::branching::coats(&tree, canopy),
        year: age,
    };
    Ok(now.and(&arena.stood))
}

/// Stage 2 entry point: validate inputs, run closed-loop growth, and convert into `Tree`.
pub fn grow(input: GrowInput<'_>) -> Result<Tree> {
    input.supernatural.validate()?;
    input.traits.validate()?;
    let age = input.age;
    if !age.is_finite() || age.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&age) {
        return Err(Error::InvalidValue {
            field: "age",
            value: format!("{age}"),
        });
    }
    if age == 0.0 {
        return Err(Error::InvalidInput("a tree grows at least one cycle"));
    }
    let traits = input.traits.to_traits();
    let mc = ModelConstants::default();
    let mut session = GrowthSession::begin(traits, mc, u64::from(input.seed));
    let season = input.season;
    session.grow_on(input.springs, input.remember.filter(|_| season.keeps))?;
    let sagged = session.try_sag_at(season.load)?;
    tree_from_parts(
        session.arena(),
        session.last_light(),
        &sagged,
        session.committed(),
        session.traits(),
        &input,
        season,
    )
}
