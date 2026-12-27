//! Deterministic, light-guided multi-order meso-twig realization into `Tree` (`fn-384`).
//! Expands carried cohorts into curved `NodeKind::Twig` runs of up to three orders (a shoot
//! off the limb, its forks, their spurs) attached to structural nodes, records outer-tip
//! `Bloom` seats when flowering is active, and populates `CarriedCrown` spans for Stage 4
//! optical-area foliage packing. Zero species branches.

use super::arena::{try_mark_main_stem, Arena};
use super::convert::BEHIND_FACE;
use super::foliage_pack::{CarriedBearer, CarriedCrown, CarriedSpan};
use super::light::LightField;
use super::rng::{add, any_perp, cross, dot, key_mix, norm, scale, sub, unit_f64, unit_or, V3};
use super::sag::SaggedPose;
use super::traits::{ModelConstants, Traits};
use super::trim::{Shears, Stops};
use super::twig_steer::{
    arch, bend_most, crook_length, crookedness, ease_node, ease_turn, internode_bound,
    leaf_persistence, level_off, level_radius, longest_internode, next_internode, node_least,
    node_spacing, spray_internode, steer_step, turn_between, whips, ShootMotion,
};
use crate::math::{Transcendental, Vec3};
use crate::pipeline::SLIVER_M;
use crate::tree::{Bloom, BudFate, Node, NodeIdentity, NodeKind, ShootState, Tree};
use crate::{Error, Result};

const TAG_TWIG: u64 = 0x5457_4947;
const TAG_TWIG_TWIN: u64 = 0x5457_494E;
const TAG_SUB: u64 = 0x5355_4254;

#[inline]
fn unit_share(x: f64) -> f64 {
    if x < 0.0 {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}

#[derive(Clone, Copy)]
pub struct SegSpan {
    pub p0: V3,
    pub pm: V3,
    pub p1: V3,
    /// The share of the segment's length `p1` stands at: less than one where
    /// its dead tip is shed.
    pub end: f64,
}

impl SegSpan {
    #[inline]
    pub fn sample(&self, frac: f64, fallback_h: V3) -> (V3, V3) {
        let f = frac.clamp(0.0, 1.0);
        let (a, b, t) = if f <= 0.5 {
            (self.p0, self.pm, 2.0 * f)
        } else {
            (self.pm, self.p1, 2.0 * (f - 0.5))
        };
        let p = [
            a[0] + t * (b[0] - a[0]),
            a[1] + t * (b[1] - a[1]),
            a[2] + t * (b[2] - a[2]),
        ];
        let h = unit_or([b[0] - a[0], b[1] - a[1], b[2] - a[2]], fallback_h);
        (p, h)
    }
}

#[inline]
fn to_yup(p: V3) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

#[inline]
fn to_zup(p: Vec3) -> V3 {
    [p.x, -p.z, p.y]
}

/// The internode length the species fork probability was fitted at.
const REFERENCE_INTERNODE: f64 = 0.36;

/// The length of shoot, in metres, over which its radius halves: wood
/// thins with its distance from the bearer, so a short shoot ends stout
/// and a long whip fine.
const TAPER_LENGTH: f64 = 0.45;

/// The radius a shoot of radius `own` leaves wood of radius `bearer`
/// with: their geometric mean, at most half again its own, so thin wood eases
/// out of thick over its first internode and never starts as a step.
#[inline]
fn flare(own: f64, bearer: f64) -> f64 {
    if bearer > own {
        (own * bearer).sqrt().min(1.5 * own)
    } else {
        own
    }
}

/// The length over diameter a shoot's wood carries it at: 36 where it
/// holds itself up, to 146 on a whip that hangs.
#[inline]
fn slenderness(non_weeping: f64) -> f64 {
    36.0 + 110.0 * (1.0 - non_weeping)
}

struct ActiveMeta {
    seg_idx: usize,
    /// What a cut left of its shoots (`Trim`). Its twigs are laid as the
    /// whole limb would lay them, and end where the cut met them.
    kept: f64,
    total_shoots: u32,
    eff_leaf: f64,
    /// `eff_leaf` of the whole limb, on the whole tree.
    whole_leaf: f64,
    l_seg: f64,
    r_par: f64,
    is_end: bool,
}

fn collect_active_bearers(
    arena: &Arena,
    light: &LightField,
    traits: &Traits,
) -> Result<(Vec<ActiveMeta>, f64)> {
    if traits.cauline_frac <= 0.0 {
        return Ok((Vec::new(), 0.0));
    }
    let segs = &arena.segs;
    let n = segs.len();
    let mut has_child = Vec::new();
    has_child.try_reserve_exact(n).map_err(|_| Error::Memory {
        store: "twig layer",
        needed: n as u64,
    })?;
    has_child.resize(n, false);
    for s in segs {
        if s.alive() && s.parent != u32::MAX {
            has_child[s.parent as usize] = true;
        }
    }
    let mc_def = ModelConstants::default();
    let is_main = if traits.rosette_leaf_cap > 0.0 {
        try_mark_main_stem(segs)?
    } else {
        Vec::new()
    };
    let mut tree_total_leaf = 0.0_f64;
    let mut active_leaf = 0.0_f64;
    // The same two of the tree before a cut met its twigs.
    let (mut tree_whole, mut active_whole) = (0.0_f64, 0.0_f64);
    let mut bearers = Vec::new();
    let est = n / 2 + 1;
    bearers.try_reserve(est).map_err(|_| Error::Memory {
        store: "twig layer",
        needed: (est as u64).saturating_mul(std::mem::size_of::<ActiveMeta>() as u64),
    })?;
    for i in 0..n {
        let s = &segs[i];
        let cohorts = arena.seg_cohorts(i);
        if !s.alive() || cohorts.is_empty() {
            continue;
        }
        let total_shoots: u32 = cohorts.iter().map(|c| c.shoot_count).sum();
        let r_par = (s.section / std::f64::consts::PI).sqrt();
        let is_stem_apex = s.terminal_alive() && !is_main.is_empty() && is_main[i];
        let ros_sh = traits.rosette_share(s.length, 2.0 * r_par, is_stem_apex, &mc_def);
        let seg_leaf: f64 = cohorts.iter().map(|c| c.leaf_area).sum::<f64>() * (1.0 - ros_sh);
        if total_shoots == 0 || seg_leaf <= 1e-6 {
            continue;
        }
        let kept = arena.trim_share(i);
        let whole_leaf = seg_leaf / kept;
        tree_total_leaf += seg_leaf;
        tree_whole += whole_leaf;
        let is_end = !has_child[i];
        let l_seg = light.sample(s.midpoint_v3());
        if !is_end && r_par > 0.068 && l_seg < 0.22 {
            continue;
        }
        active_leaf += seg_leaf;
        active_whole += whole_leaf;
        bearers.try_reserve(1).map_err(|_| Error::Memory {
            store: "twig layer",
            needed: ((bearers.len() + 1) as u64)
                .saturating_mul(std::mem::size_of::<ActiveMeta>() as u64),
        })?;
        bearers.push(ActiveMeta {
            seg_idx: i,
            kept,
            total_shoots,
            eff_leaf: seg_leaf,
            whole_leaf,
            l_seg,
            r_par,
            is_end,
        });
    }
    if bearers.is_empty() && tree_total_leaf > 0.0 {
        for i in 0..n {
            let s = &segs[i];
            let cohorts = arena.seg_cohorts(i);
            if !s.alive() || cohorts.is_empty() {
                continue;
            }
            let total_shoots: u32 = cohorts.iter().map(|c| c.shoot_count).sum();
            let seg_leaf: f64 = cohorts.iter().map(|c| c.leaf_area).sum();
            if total_shoots > 0 && seg_leaf > 0.0 {
                let kept = arena.trim_share(i);
                let whole_leaf = seg_leaf / kept;
                active_leaf += seg_leaf;
                active_whole += whole_leaf;
                bearers.try_reserve(1).map_err(|_| Error::Memory {
                    store: "twig layer",
                    needed: ((bearers.len() + 1) as u64)
                        .saturating_mul(std::mem::size_of::<ActiveMeta>() as u64),
                })?;
                bearers.push(ActiveMeta {
                    seg_idx: i,
                    kept,
                    total_shoots,
                    eff_leaf: seg_leaf,
                    whole_leaf,
                    l_seg: light.sample(s.midpoint_v3()),
                    r_par: (s.section / std::f64::consts::PI).sqrt(),
                    is_end: !has_child[i],
                });
            }
        }
    }
    if active_leaf > 0.0 && (tree_total_leaf - active_leaf).abs() > 1e-12 {
        let redist = tree_total_leaf / active_leaf;
        for b in &mut bearers {
            b.eff_leaf *= redist;
        }
    }
    if active_whole > 0.0 && (tree_whole - active_whole).abs() > 1e-12 {
        let redist = tree_whole / active_whole;
        for b in &mut bearers {
            b.whole_leaf *= redist;
        }
    }
    Ok((bearers, tree_total_leaf))
}

/// The radius wood bends at between two internodes, in metres: under
/// kept needles, and ten times as wide where the leaves fall.
const BEND_RADIUS: f64 = 0.2;

/// One point a shoot is laid through.
#[derive(Clone, Copy)]
struct Joint {
    at: V3,
    radius: f64,
    /// The heading of the internode into it.
    dir: V3,
    /// The weight the internode into it bears foliage with.
    bears: f64,
    /// The share of the shoot's length laid at it.
    along: f64,
    /// The forks that leave it, and the way the first leaves, across
    /// the shoot: a second leaves opposite, scaled by `pair_amp`.
    forks: u8,
    pair_amp: f64,
    out: V3,
    /// At the tip of a shoot of one internode, the heading its end turns
    /// to; else nothing.
    bud: V3,
    /// The key its forks are drawn from.
    key: u64,
}

/// Where a fork leaves a laid shoot: the node, and the joint it is.
#[derive(Clone, Copy)]
struct Seat {
    node: u32,
    at: V3,
    radius: f64,
    joint: usize,
}

/// How far a bend from heading `ua` to `ub` reaches each way from its
/// corner at its radius, in metres: nothing where the wood does not
/// turn, so a bend grows from nothing with its turn. Wood that crooks
/// bends ten times as wide as needled wood, so all but its slightest
/// turns fill the room they have. None where the two headings give the
/// bend no plane.
fn bend_reach(ua: V3, ub: V3, crook: f64) -> Option<f64> {
    // Half the turn, from the two headings' sum and difference.
    let (along, across) = (norm(add(ua, ub)), norm(sub(ub, ua)));
    if across < 1e-6 || along < 1e-6 {
        return None;
    }
    Some(BEND_RADIUS * (1.0 + 9.0 * crook) * across / along)
}

/// Joint `j` of a shoot as the two nodes it is laid with: the ends of its
/// smooth C¹ bend, from where the wood leaves the straight internode
/// before it to where it meets the next. A joint turns `NODE_TURN` at
/// most (`twig_steer::ease_node`), which one curve between two nodes
/// carries, and one that does not turn stays one node.
///
/// Rigid sprays need straight wood under them, so a shoot turns between
/// its internodes. Under kept needles it does so at the radius of the
/// shorter one, over `most` of it at most. As far as its wood crooks
/// (`twig_steer::crookedness`), each internode gives up `most` of itself
/// to the bend at either end, and both shares to its one bend where its
/// other end is the shoot's base or its tip: every internode keeps the
/// same share of its own length straight, and the rest of the shoot is
/// curve. A bend's longer side is twice its shorter at most, so the
/// chord between its two nodes turns under 18° from either internode at
/// the most a joint turns.
fn bend(pts: &[Joint], j: usize, most: f64, crook: f64, out: &mut Vec<(V3, f64, V3)>) {
    out.clear();
    let (at, r) = (pts[j].at, pts[j].radius);
    let (a, b) = (sub(at, pts[j - 1].at), sub(pts[j + 1].at, at));
    let (la, lb) = (norm(a), norm(b));
    let (ua, ub) = (unit_or(a, pts[j].dir), unit_or(b, pts[j + 1].dir));
    // A shoot doubling back on itself has no plane to bend in.
    let Some(reach) = bend_reach(ua, ub, crook) else {
        out.push((at, r, pts[j].dir));
        return;
    };
    let short = la.min(lb);
    let room = |own: f64, free: bool| {
        let all = if free { 2.0 * own } else { own };
        most * (short + crook * (all - short))
    };
    // The base, and the mouth of a collar, lie at none of the length.
    let (ra, rb) = (
        room(la, pts[j - 1].along == 0.0),
        room(lb, j + 2 == pts.len()),
    );
    let (ta, tb) = (reach.min(ra).min(2.0 * rb), reach.min(rb).min(2.0 * ra));
    out.push((
        sub(at, scale(ua, ta)),
        r + (pts[j - 1].radius - r) * ta / la,
        ua,
    ));
    out.push((
        add(at, scale(ub, tb)),
        r + (pts[j + 1].radius - r) * tb / lb,
        ub,
    ));
}

/// The heading the end of a shoot of one internode turns to when its
/// node wants `to` after `d`: eased as a joint's, by `least` at least,
/// and levelled off over the ground from the corner its end turns
/// about, `room` back from its `tip`, where the turn through all its
/// room begins. A turn through less of it (`bud_bend`) ends on the line
/// between that turn's tip and the unturned one, so the turned end is
/// under the clearance nowhere the unturned internode was over it.
pub(super) fn bud_heading(
    tip: V3,
    d: V3,
    to: V3,
    room: f64,
    least: f64,
    level: f64,
    clearance: f64,
) -> V3 {
    level_off(
        sub(tip, scale(d, room)),
        d,
        ease_node(d, to, least),
        room,
        level,
        clearance,
    )
}

/// The tip of a shoot of one internode as the nodes it is laid with. It
/// has no joint to turn at, so as far as its wood crooks its end turns
/// as it would into a second internode, whether it ends in a bud or in
/// a pair of forks, through the two shares of the internode a joint
/// would bend through: the node its straight wood ends at, and its tip,
/// a share on along its bud's heading from the corner a joint would
/// have. Under kept needles it stays one node, and so it does until its
/// wood crooks enough to turn over a length the mesh can hold
/// (`SLIVER_M`): a turn over less moves its end by under a fifth of that.
///
/// A curve is drawn into its last point along its last chord
/// (`surface::frames`), which here lies half-way between the internode
/// and the bud: the wood's end stands off the internode's line as a
/// joint's bend would, and its last heading is half the bud's turn.
fn bud_bend(pts: &[Joint], most: f64, crook: f64, out: &mut Vec<(V3, f64, V3)>) {
    out.clear();
    let (from, tip) = (pts[pts.len() - 2], pts[pts.len() - 1]);
    let len = norm(sub(tip.at, from.at));
    let half =
        bend_reach(tip.dir, tip.bud, crook).map_or(0.0, |reach| reach.min(crook * most * len));
    if 2.0 * half < SLIVER_M {
        out.push((tip.at, tip.radius, tip.dir));
        return;
    }
    let corner = sub(tip.at, scale(tip.dir, half));
    out.push((
        sub(corner, scale(tip.dir, half)),
        tip.radius + (from.radius - tip.radius) * 2.0 * half / len,
        tip.dir,
    ));
    out.push((add(corner, scale(tip.bud, half)), tip.radius, tip.bud));
}

/// The place and heading of each node a shoot through `at` is laid with
/// at joint `j`, or at its tip where its end turns to `bud`: the bend's
/// rule on its own, for `attachment_tests`.
#[cfg(test)]
pub(super) fn bend_nodes(at: &[V3], j: usize, bud: V3, (most, crook): (f64, f64)) -> Vec<(V3, V3)> {
    let last = at.len() - 1;
    let joint = |(i, &p): (usize, &V3)| Joint {
        at: p,
        radius: 0.002,
        dir: unit_or(sub(p, at[i.saturating_sub(1)]), [1.0, 0.0, 0.0]),
        bears: 1.0,
        along: i as f64 / last as f64,
        forks: 0,
        pair_amp: 1.0,
        out: [0.0; 3],
        bud: if i == last { bud } else { [0.0; 3] },
        key: 0,
    };
    let pts: Vec<Joint> = at.iter().enumerate().map(joint).collect();
    let mut out = Vec::new();
    if j < last {
        bend(&pts, j, most, crook, &mut out);
    } else {
        bud_bend(&pts, most, crook, &mut out);
    }
    out.into_iter()
        .map(|(p, _, heading)| (p, heading))
        .collect()
}

/// Record bearing edges only after their wood exists. The first point
/// connects to the structural branch, or is the shared node at a fork.
/// A joint between is laid as the two nodes of its bend, as is a tip
/// whose bud turns, and the internode into the first of them bears.
/// `seats` takes the first node of every joint and the last of the tip,
/// with its place and radius: where a fork leaves. A run a cut met ends
/// where `stops` has it, with no fork or flower at the cut. `chord` where the
/// run stands for a twig below the detail floor.
#[allow(clippy::too_many_arguments)]
fn push_twig_chain(
    tree: &mut Tree,
    parent_node: u32,
    pts: &[Joint],
    fallback_sd: V3,
    base_key: u64,
    flowering_share: f64,
    spans: &mut Vec<CarriedSpan>,
    (most, crook): (f64, f64),
    chord: bool,
    seats: &mut Vec<Seat>,
    stops: &mut Stops,
) -> Result<()> {
    seats.clear();
    let stop = stops.length(base_key, chord);
    if stop == 0.0 {
        return Ok(());
    }
    let (mut walked, mut prev_rad) = (0.0_f64, pts[0].radius);
    let mut ends = Vec::with_capacity(2);
    // A joint, and a tip, is two nodes at most.
    let add = 2 * pts.len();
    let per_node = std::mem::size_of::<Node>()
        + std::mem::size_of::<[f32; 6]>()
        + std::mem::size_of::<u32>()
        + std::mem::size_of::<f64>();
    let needed = ((tree.nodes.len() + add) as u64) * (per_node as u64);
    let refused = |_| Error::Memory {
        store: "twig layer",
        needed,
    };
    tree.nodes.try_reserve(add).map_err(refused)?;
    tree.frames.try_reserve(add).map_err(refused)?;
    tree.keys.try_reserve(add).map_err(refused)?;
    tree.grown.try_reserve(add).map_err(refused)?;
    let run_branch = tree.nodes.len() as u32;
    let base_r = pts[0].radius.max(0.0003);
    let mut parent = parent_node;
    let mut prev_pos = tree.nodes[parent_node as usize].position;
    let last = pts.len() - 1;
    for idx in 0..=last {
        if idx > 0 && idx < last {
            bend(pts, idx, most, crook, &mut ends);
        } else if idx > 0 && pts[idx].bud != [0.0; 3] {
            bud_bend(pts, most, crook, &mut ends);
        } else {
            ends.clear();
            ends.push((pts[idx].at, pts[idx].radius, pts[idx].dir));
        }
        // The metres of this internode laid before its bend.
        let mut bent = 0.0;
        for (end, &(pt, mut rad, dir)) in ends.iter().enumerate() {
            let mut pos = to_yup(pt);
            if idx == 0 && pos == prev_pos {
                continue;
            }
            // An earlier cut ends the run here, or the cut in progress does.
            let whole = (pos - prev_pos).length();
            let mut step = whole;
            if walked + step > stop {
                step = stop - walked;
                pos = prev_pos.lerp(pos, step / whole);
            }
            let ending = idx == last && end + 1 == ends.len() || walked + step > stop - SLIVER_M;
            let way = (to_zup(prev_pos), to_zup(pos));
            if let Some(met) = stops.meet(base_key, way, walked, step, ending) {
                step *= met;
                pos = prev_pos.lerp(pos, met);
            }
            let is_cut = step < whole;
            let mut bears = pts[idx].bears;
            if is_cut {
                // The internode bears by its length, its bend included.
                let on = ends[end..].windows(2);
                let on = on.map(|e| norm(sub(e[1].0, e[0].0))).sum::<f64>();
                let all = bent + whole + on;
                bears = stops.bears(bears, all, (bent + step) / all);
                if let (true, Some(span)) = (end > 0 && bears > 0.0, spans.last_mut()) {
                    span.weight = bears;
                }
                if step < SLIVER_M {
                    if parent != parent_node {
                        tree.nodes[parent as usize].cut = true;
                    }
                    return Ok(());
                }
                rad = prev_rad + (rad - prev_rad) * step / whole;
            }
            walked += step;
            bent += step;
            prev_rad = rad;
            let seg_len = (pos - prev_pos).length().max(0.002);
            let r = rad.max(0.00025);
            let h_y = to_yup(dir);
            let s_y = to_yup(unit_or(any_perp(dir), fallback_sd));
            let node_idx = tree.nodes.len() as u32;
            let mut node = Node::root();
            node.identity =
                NodeIdentity::lineage(key_mix(base_key, idx as u64, 0x7477, end as u64));
            node.shoot = ShootState {
                bud_fate: if parent == parent_node {
                    BudFate::Lateral
                } else {
                    BudFate::Terminal
                },
            };
            node.position = pos;
            node.parent = Some(parent);
            node.radius = r;
            // A fork's first point is its bearer's node: its wood starts
            // from the radius it has there.
            node.start_radius = if parent == parent_node {
                r.max(pts[0].radius)
            } else {
                tree.nodes[parent as usize].radius.max(r)
            };
            node.base_radius = base_r;
            node.branch = run_branch;
            node.kind = NodeKind::Twig;
            node.stem = false;
            node.cut = is_cut;
            tree.nodes.push(node);
            tree.frames.push([
                h_y.x as f32,
                h_y.y as f32,
                h_y.z as f32,
                s_y.x as f32,
                s_y.y as f32,
                s_y.z as f32,
            ]);
            tree.keys
                .push((key_mix(base_key, idx as u64, 0x6B65, end as u64) & 0xFFFF_FFFF) as u32);
            tree.grown.push(seg_len);
            if idx > 0 && end == 0 && bears > 0.0 {
                spans.push(CarriedSpan {
                    pair_retention: 1.,
                    node: node_idx,
                    weight: bears,
                });
            }
            if is_cut {
                return Ok(());
            }
            // A fork leaves a joint where its bend begins, and a tip at
            // its end.
            let seat = if idx == last { ends.len() - 1 } else { 0 };
            if idx > 0 && end == seat {
                seats.push(Seat {
                    node: node_idx,
                    at: pt,
                    radius: rad,
                    joint: idx,
                });
            }
            parent = node_idx;
            prev_pos = pos;
        }
    }
    if flowering_share > 0.0 && parent != parent_node {
        bloom_tip(tree, parent, flowering_share)?;
    }
    Ok(())
}

/// What the shoots of one bearer share.
struct Bearing<'a> {
    traits: &'a Traits,
    /// The light's gradient and its level at the bearer.
    light: V3,
    level: f64,
    side: V3,
    evergreen: f64,
    /// How far the leaves fall each year, in `[0, 1]`.
    leafy: f64,
    /// How far the bearer's shoots are stiff leafy wood, in `[0, 1]`:
    /// nothing on a whip or under kept needles.
    gnarl: f64,
    /// How much tighter than a whip its wood turns as it grows.
    supple: f64,
    /// The chance a joint that forks does so to both sides, and the base
    /// value before `opposite_branching` boosts it.
    pair: f64,
    base_pair: f64,
    /// A shoot's least radius for a metre of its length, in metres.
    stout: f64,
    r_floor: f64,
    /// The detail floor, in grower metres.
    floor: f64,
    /// Where on the tree its forks stand.
    fork_pa: f64,
}

/// One shoot to lay: a primary off the limb, a fork off a shoot, or a
/// spur off a fork.
#[derive(Clone, Copy)]
struct Shoot {
    /// Fraction of the primary pair retained when the stem takes over.
    fade: f64,
    key: u64,
    order: usize,
    origin: V3,
    dir: V3,
    len: f64,
    /// Its own radius at its base, and its bearer's there.
    radius: f64,
    bearer_radius: f64,
    /// How far its base lies inside the bearer's wood, in metres, where
    /// that is thick enough to hide it; else zero. Its length is laid
    /// from there.
    collar: f64,
    pa: f64,
    motion: ShootMotion,
    /// The weight of its basal internode, once it has `bare_from`.
    first_bears: f64,
    bare_from: usize,
    /// The fewest internodes it is laid with.
    least: usize,
    /// How much sooner than by rounding its length is laid as one more
    /// internode.
    sooner: f64,
    bloom: f64,
}

/// The weight an internode of length `ds` bears with where a spray seats
/// anywhere along the wood: its length in node spacings, by the share of
/// a whole spray's area one fitted to it keeps. Kept needles clothe a
/// span by its own length, at a weight of one.
#[inline]
pub(super) fn bears_by(traits: &Traits, ds: f64) -> f64 {
    let fit = (ds / spray_internode(traits)).min(1.0);
    ds / node_spacing(traits) * fit * fit
}

/// The buffers one order of shoot is laid in.
#[derive(Default)]
struct Laid {
    chain: Vec<Joint>,
    seats: Vec<Seat>,
}

/// The chance a joint forks, at the end of an internode of length `ds`
/// that ends `sf` of the way along its shoot. A primary forks as often
/// a shoot as the species' rate fitted at `REFERENCE_INTERNODE`, at
/// whatever internode it is laid, and oftener as its wood is stiff and
/// its laterals short, most under a lit tip. A fork forks only as far as
/// that; a spur never.
#[inline]
fn fork_chance(b: &Bearing, sh: &Shoot, ds: f64, sf: f64) -> f64 {
    let ref_joints = (sh.len / REFERENCE_INTERNODE - 0.12).max(1.0);
    // Joints that fork one way make up the forks a pair would have been.
    let single = (1.0 + b.traits.twig_fork_prob) / (1.0 + b.pair);
    let crowd = single * (1.0 + b.gnarl * (0.4 + 1.2 * sf * b.level));
    let share = (crowd * ref_joints * ds / (sh.len - ds).max(ds)).min(1.0);
    let depth = match sh.order {
        1 => 1.0,
        2 => b.gnarl * (0.35 + 0.65 * b.level),
        _ => 0.0,
    };
    b.traits.fork_probability(sh.len, sh.pa) * share * depth
}

/// The way a fork leaves the joint that ends internode `st` of `sh`,
/// whose heading is `d`, across the shoot: from the node's own leaf,
/// round the shoot by the phyllotaxis, to alternate sides as the spray
/// is flat.
fn fork_way(b: &Bearing, sh: &Shoot, st: usize, d: V3) -> V3 {
    let side_ax = unit_or(cross(d, [0.0, 0.0, 1.0]), any_perp(d));
    let up_ax = unit_or(cross(side_ax, d), any_perp(d));
    let opp = unit_share(b.traits.opposite_branching);
    let step_rad = if opp > 0.0 {
        b.traits.phyllotaxis_rad + opp * (std::f64::consts::FRAC_PI_2 - b.traits.phyllotaxis_rad)
    } else {
        b.traits.phyllotaxis_rad
    };
    let phi = sh.motion.phi0 + (st as f64) * step_rad;
    let alt = if (st & 1) == 0 { 1.0 } else { -1.0 };
    let flat = if opp > 0.0 {
        sh.motion.planarity * (1.0 - opp)
    } else {
        sh.motion.planarity
    };
    let (across, up) = (
        phi.cos_fixed() * (1.0 - flat) + alt * flat,
        phi.sin_fixed() * (1.0 - flat),
    );
    fork_side((side_ax, up_ax), (across, up), b.leafy)
}

/// The side a fork leaves on round its shoot, in the shoot's frame of
/// `side_ax` and `up_ax`: its node's own leaf (`across` and `up` in that
/// frame) where the leaves fall each year, and that leaf pressed into
/// the frond's plane by the share of needles, so under kept needles a
/// fork leaves level, on the side its leaf stands. One rule with no
/// second direction to turn towards, so no degree of `leafy` and no
/// place in the phyllotaxis is a step while any leaf is shed; under
/// needles alone a side is one of two.
pub(super) fn fork_side((side_ax, up_ax): (V3, V3), (across, up): (f64, f64), leafy: f64) -> V3 {
    unit_or(
        add(scale(side_ax, across), scale(up_ax, leafy * up)),
        side_ax,
    )
}

/// Lay `sh` into `chain`: its base, its collar where it comes out of
/// wood that hides it, and a joint at the end of every internode, each
/// steered from the last and marked with the forks that leave it.
fn lay_shoot(b: &Bearing, sh: &Shoot, chain: &mut Vec<Joint>) {
    let traits = b.traits;
    let spacing = node_spacing(traits);
    let level = level_radius(internode_bound(traits));
    let clearance = super::twig_steer::CLEARANCE * traits.clearance_scale();
    chain.clear();
    let (mut p, mut d) = (sh.origin, sh.dir);
    let mut base_r = flare(sh.radius, sh.bearer_radius);
    // A partially released opposite bud shortens and thins its axis,
    // but shares the same wood at its socket as a fully released fork.
    if sh.order > 1 {
        base_r = base_r.max(0.75 * sh.bearer_radius);
    }
    let base = Joint {
        at: p,
        radius: base_r,
        dir: d,
        bears: 0.0,
        along: 0.0,
        forks: 0,
        pair_amp: 1.0,
        out: [0.0; 3],
        bud: [0.0; 3],
        key: 0,
    };
    chain.push(base);
    let (mut along, mut hidden) = (0.0_f64, sh.collar);
    let (mut spine, mut line) = (d, d);
    let (mut prev_r, mut fork_taper, mut recoil) = (base_r, 1.0_f64, 0.0_f64);
    let mut st = 0usize;
    // On a sympodial shoot the forks go on and the leader gives way: it
    // ends in a pair as often as it aborts, and gives up to one fork
    // three tenths as much of the length it has left.
    let ends = traits.sympodial_abort * b.leafy;
    let mut len = sh.len;
    while len - along >= SLIVER_M {
        st += 1;
        let ds = {
            // A whip asks where its spine goes over the next spacing.
            let turn = if whips(traits) {
                let ahead = ((along + spacing) / len).min(1.0);
                let (to, _) = steer_step(
                    spine, b.light, spacing, st, ahead, sh.pa, traits, None, sh.motion, recoil,
                );
                // The ground may turn it sooner than its own weight.
                let to = level_off(p, d, to, longest_internode(traits), level, clearance);
                (turn_between(line, spine), turn_between(spine, to))
            } else {
                (0.0, 0.0)
            };
            let (least, sooner) = if st == 1 {
                (sh.least, sh.sooner)
            } else {
                (1, 0.0)
            };
            next_internode(traits, len, along, turn, least, sooner)
        };
        along += ds;
        let sf = (along / len).min(1.0);
        let (next_spine, offset) = steer_step(
            spine,
            b.light,
            ds,
            st,
            sf,
            sh.pa,
            traits,
            Some(key_mix(sh.key, st as u64, 7, 8)),
            sh.motion,
            recoil,
        );
        // The shoot's line follows its spine as wood can turn; the node
        // stands the internode off that line.
        line = ease_turn(line, next_spine, ds * b.supple);
        let wants = unit_or(add(line, offset), line);
        // A joint turns; a shoot's first internode only leaves its bearer.
        let least = if st > 1 { node_least(traits) } else { 0.0 };
        d = level_off(
            p,
            d,
            ease_node(d, wants, least),
            hidden + ds,
            level,
            clearance,
        );
        if st == 1 {
            // A shoot leaves its bearer along its first internode.
            chain[0].dir = d;
        }
        if hidden > 0.0 {
            // It runs straight out through the collar.
            p = add(p, scale(d, hidden));
            chain.push(Joint {
                at: p,
                dir: d,
                ..base
            });
            hidden = 0.0;
        }
        p = add(p, scale(d, ds));
        spine = next_spine;
        // Wood thins with its distance from the collar, never thickens.
        let r = (sh.radius * fork_taper / (1.0 + along / TAPER_LENGTH))
            .min(prev_r)
            .max(b.r_floor);
        prev_r = r;
        // A fork takes wood with it, and one that leaves on one side
        // leans the leader the other way.
        let key = key_mix(sh.key, TAG_SUB, st as u64, 0);
        let tip = len - along < SLIVER_M;
        let (mut forks, mut pair_amp, mut out) = (0u8, 1.0_f64, [0.0; 3]);
        recoil = 0.0;
        if !tip && unit_f64(key) < fork_chance(b, sh, ds, sf) {
            out = fork_way(b, sh, st, d);
            let u_pair = unit_f64(key_mix(key, 9, 10, 11));
            if u_pair <= b.pair {
                forks = 2;
                if u_pair > b.base_pair && b.traits.opposite_branching > 0.0 {
                    pair_amp = unit_share((b.pair - u_pair) / (1.0 - u_pair));
                    fork_taper *= 0.92 + pair_amp * (0.87 - 0.92);
                    let side_ax = unit_or(cross(d, [0.0, 0.0, 1.0]), any_perp(d));
                    let single_recoil = if dot(out, side_ax) < 0.0 { 1.0 } else { -1.0 };
                    recoil = single_recoil * (1.0 - pair_amp);
                    let single_len = along + (len - along) * (1.0 - 0.3 * ends);
                    let paired_len = if unit_f64(key_mix(key, 12, 13, 14)) < ends {
                        along
                    } else {
                        len
                    };
                    len = single_len + pair_amp * (paired_len - single_len);
                } else {
                    fork_taper *= 0.87;
                    if unit_f64(key_mix(key, 12, 13, 14)) < ends {
                        len = along;
                    }
                }
            } else {
                forks = 1;
                fork_taper *= 0.92;
                let side_ax = unit_or(cross(d, [0.0, 0.0, 1.0]), any_perp(d));
                recoil = if dot(out, side_ax) < 0.0 { 1.0 } else { -1.0 };
                len = along + (len - along) * (1.0 - 0.3 * ends);
            }
        }
        chain.push(Joint {
            at: p,
            radius: r,
            dir: d,
            bears: 1.0 + b.leafy * (bears_by(traits, ds) - 1.0),
            along: sf,
            forks,
            pair_amp,
            out,
            bud: [0.0; 3],
            key,
        });
    }
    let first = if sh.collar > 0.0 { 2 } else { 1 };
    // A shoot of one internode has no joint to turn at: where its wood
    // crooks, its end turns as the shoot would into a second.
    if st == 1 && crookedness(traits) > 0.0 {
        let key = Some(key_mix(sh.key, 2, 7, 8));
        let (to, offset) = steer_step(
            spine, b.light, along, 2, 1.0, sh.pa, traits, key, sh.motion, 0.0,
        );
        let line = ease_turn(line, to, along * b.supple);
        let wants = unit_or(add(line, offset), line);
        // All the room its end may turn in (`bud_bend`).
        let room = crookedness(traits) * bend_most(traits) * along;
        chain[first].bud = bud_heading(p, d, wants, room, node_least(traits), level, clearance);
    }
    // The base of a shoot of several internodes is bare, or bears less.
    if st >= sh.bare_from {
        chain[first].bears *= sh.first_bears;
    }
}

/// The fork that leaves `joint` of `sh` at `seat` the way `out`, the
/// `si`th there: shorter than its bearer and further out shorter still,
/// and on stiff leafy wood compact, each by its own draw, so the forks
/// of one shoot are a few long laterals among short spurs.
fn fork_of(b: &Bearing, sh: &Shoot, joint: &Joint, seat: &Seat, si: usize, out: V3) -> Shoot {
    let traits = b.traits;
    let (d_main, fk) = (joint.dir, joint.key);
    let side_ax = unit_or(cross(d_main, [0.0, 0.0, 1.0]), any_perp(d_main));
    let up_ax = unit_or(cross(side_ax, d_main), any_perp(d_main));
    let sk = key_mix(fk, si as u64, 0x5355, 0);
    let raw = sh.len * (1.0 - 0.55 * joint.along) * (0.45 + 0.30 * unit_f64(key_mix(fk, 1, 2, 3)));
    let own = unit_f64(key_mix(sk, 59, 61, 67));
    let compact = 1.0 - 0.8 * b.gnarl * (1.0 - own * own);
    let floor = 0.10 * (1.0 - 0.65 * b.gnarl) + 0.10 * b.evergreen;
    let len = (raw * compact).max(floor * sh.fade);
    let radius = ((0.72 + 0.13 * b.gnarl) * seat.radius)
        .max(len * b.stout)
        .min(0.9 * seat.radius)
        .max(b.r_floor);
    let planarity = traits.fine_planarity(b.fork_pa);
    // A fork leaves at its own angle, not every one alike.
    let splay = 0.44 + 0.42 * unit_f64(key_mix(sk, 1, 2, 3));
    let fwd = 0.54 + 0.28 * unit_f64(key_mix(sk, 4, 5, 6));
    let pitch_j = (unit_f64(key_mix(sk, 7, 8, 9)) - 0.5) * (0.48 * (1.0 - 0.35 * planarity));
    let pitch = 0.22 * (1.0 - planarity) - 0.25 * traits.droop(b.fork_pa, radius) + pitch_j;
    let dir = unit_or(
        add(
            add(scale(d_main, fwd), scale(out, splay)),
            scale(up_ax, pitch),
        ),
        d_main,
    );
    let sweep = 1.1 + 0.9 * traits.wander_at(b.fork_pa) + 0.5 * traits.sympodial_abort;
    // Stiff leafy wood hooks a fork up and along its bearer, by a turn of
    // its own over its length, the tighter the shorter it is.
    let hooks = b.gnarl * (0.35 + 0.5 * unit_f64(key_mix(sk, 83, 89, 97)));
    let hook = scale(
        unit_or(add(scale(d_main, 0.45), [0.0, 0.0, 0.9]), d_main),
        (hooks / len).min(9.0),
    );
    Shoot {
        fade: sh.fade,
        key: sk,
        order: sh.order + 1,
        origin: seat.at,
        dir,
        len,
        radius,
        bearer_radius: seat.radius,
        collar: 0.0,
        pa: b.fork_pa,
        motion: ShootMotion {
            phi0: unit_f64(key_mix(sk, 11, 13, 17)) * std::f64::consts::TAU,
            sweep_lat: arch(unit_f64(key_mix(sk, 19, 23, 29))) * sweep,
            sweep_up: arch(unit_f64(key_mix(sk, 31, 37, 41))) * (0.8 * sweep),
            wave_phase: unit_f64(key_mix(sk, 43, 47, 53)) * std::f64::consts::TAU,
            planarity,
            evergreen: b.evergreen,
            radius,
            light_level: b.level,
            length: len,
            crook_length: crook_length(unit_f64(key_mix(sk, 71, 73, 79))),
            hook,
        },
        // A fork's first internode is bare where the leaves fall each
        // year, as the base of a shoot is. Kept needles clothe it, and
        // alone it bears.
        first_bears: leaf_persistence(traits),
        bare_from: 2,
        // A fork is a shoot with a joint, not a stick, as soon as it has
        // the length of two nodes.
        least: if len >= 1.75 * node_spacing(traits) {
            2
        } else {
            1
        },
        // Under kept needles a fork is jointed as soon as each internode
        // still carries its rigid spray, and in stiff leafy wood as soon
        // as it has a hook to turn through.
        sooner: 0.45 * leaf_persistence(traits) + 0.5 * b.gnarl,
        bloom: if b.floor > radius { 0.0 } else { sh.bloom },
    }
}

/// Lay `sh` on `parent` and, from the joints that fork, the shoots that
/// leave it, each in the next of `laid`.
fn grow_shoot(
    b: &Bearing,
    sh: &Shoot,
    parent: u32,
    tree: &mut Tree,
    spans: &mut Vec<CarriedSpan>,
    laid: &mut [Laid],
    stops: &mut Stops,
) -> Result<()> {
    let Some((mine, rest)) = laid.split_first_mut() else {
        return Ok(());
    };
    lay_shoot(b, sh, &mut mine.chain);
    push_twig_chain(
        tree,
        parent,
        &mine.chain,
        b.side,
        sh.key,
        sh.bloom,
        spans,
        (bend_most(b.traits), crookedness(b.traits)),
        false,
        &mut mine.seats,
        stops,
    )?;
    for seat in &mine.seats {
        let joint = &mine.chain[seat.joint];
        for si in 0..usize::from(joint.forks) {
            let amp = if si == 1 { joint.pair_amp } else { 1.0 };
            if amp <= 0.0 {
                continue;
            }
            let out = if si == 0 {
                joint.out
            } else {
                scale(joint.out, -1.0)
            };
            let mut fork = fork_of(b, sh, joint, seat, si, out);
            if amp < 1.0 {
                fork.len *= amp;
                fork.motion.length = fork.len;
                fork.radius = (fork.radius * (0.35 + 0.65 * amp)).max(b.r_floor);
                fork.motion.radius = fork.radius;
                fork.least = if fork.len >= 1.75 * node_spacing(b.traits) {
                    2
                } else {
                    1
                };
            }
            if b.floor > fork.radius || fork.len < SLIVER_M {
                continue;
            }
            grow_shoot(b, &fork, seat.node, tree, spans, rest, stops)?;
        }
    }
    Ok(())
}

/// The joint a twig nearest to `joint` stands on: that one, or where a cut face
/// ends the run within `BEHIND_FACE` of it, the first one down that is clear.
fn behind_face(tree: &Tree, faces: &[u32], mut joint: u32) -> u32 {
    let run = |n: u32| tree.nodes[n as usize].branch;
    let Ok(at) = faces.binary_search_by_key(&run(joint), |&face| run(face)) else {
        return joint;
    };
    let face = &tree.nodes[faces[at] as usize];
    // The joint laid at that distance is clear, whichever way it rounds.
    let clear = BEHIND_FACE * face.radius * (1.0 - 1e-9);
    while run(joint) == face.branch {
        let node = &tree.nodes[joint as usize];
        match node.parent {
            Some(down) if node.position.distance(face.position) < clear => joint = down,
            _ => break,
        }
    }
    joint
}

fn bloom_tip(tree: &mut Tree, node: u32, share: f64) -> Result<()> {
    tree.blooms.try_reserve(1).map_err(|_| Error::Memory {
        store: "twig layer",
        needed: ((tree.blooms.len() + 1) * std::mem::size_of::<Bloom>()) as u64,
    })?;
    tree.blooms.push(Bloom { node, share });
    Ok(())
}

/// Append carried light-guided meso-twigs to `tree` and return the `CarriedCrown` for Stage 4.
/// Below the detail floor a primary has one straight bearing edge.
/// Dropping whole shoots would thin the crown before prefix selection.
/// `faces` holds the cut faces of the limbs, by run (`LimbWood`).
/// `shears` holds the cut in progress, where one is.
#[allow(clippy::too_many_arguments)]
pub(super) fn append_carried_twigs(
    arena: &Arena,
    pose: &SaggedPose,
    spans: &[Option<SegSpan>],
    seg_nodes: &[u32],
    light: &LightField,
    first_nodes: &[u32],
    faces: &[u32],
    age: u32,
    stem_share: f64,
    traits: &Traits,
    flowering_share: f64,
    scale_factor: f64,
    min_wood_radius: f64,
    mut shears: Option<Shears>,
    tree: &mut Tree,
) -> Result<Option<CarriedCrown>> {
    let (bearers, tree_total_leaf) = collect_active_bearers(arena, light, traits)?;
    if bearers.is_empty() || tree_total_leaf <= 0.0 {
        return Ok(None);
    }
    // Twig radii are in grower metres; the supernatural scale enlarges them later.
    let floor = if min_wood_radius > 0.0 {
        min_wood_radius / scale_factor.max(1e-6)
    } else {
        0.0
    };
    let segs = &arena.segs;
    let mut r_h_max = 0.5_f64;
    for (idx, s) in segs.iter().enumerate() {
        if s.alive() {
            let t = pose.tips[idx];
            r_h_max = r_h_max.max(t[0].hypot_fixed(t[1]));
        }
    }

    let mut carried_bearers = Vec::new();
    carried_bearers
        .try_reserve(bearers.len())
        .map_err(|_| Error::Memory {
            store: "twig layer",
            needed: (bearers.len() * std::mem::size_of::<CarriedBearer>()) as u64,
        })?;
    // A primary, its forks and their spurs.
    let mut laid = [Laid::default(), Laid::default(), Laid::default()];
    let mut skipped_any = false;
    let leafy = 1.0 - leaf_persistence(traits);
    // Leaves stand in pairs where each pair is a quarter turn from the
    // last, and so do the forks from their buds; round a spiral they
    // stand alone. Under kept needles a joint forks to both sides as
    // often as it forks.
    let decussate = (traits.phyllotaxis_rad - std::f64::consts::FRAC_PI_2) / 0.25;
    let base_pair =
        traits.twig_fork_prob * (1.0 - leafy * (1.0 - 1.0 / (1.0 + decussate * decussate)));
    let opp = unit_share(traits.opposite_branching);
    let pair = if opp > 0.0 {
        base_pair + opp * (1.0 - base_pair)
    } else {
        base_pair
    };

    for b_info in &bearers {
        let i = b_info.seg_idx;
        if shears.as_ref().is_some_and(|s| !s.limbs[i]) {
            continue;
        }
        let par_node = seg_nodes[i];
        if par_node == u32::MAX {
            skipped_any = true;
            continue;
        }
        let s = &segs[i];
        let sd = pose.sides[i];
        let h_base = pose.headings[i];
        let span = spans[i].unwrap_or_else(|| {
            let b = pose.bases[i];
            let t = pose.tips[i];
            SegSpan {
                p0: b,
                pm: [
                    0.5 * (b[0] + t[0]),
                    0.5 * (b[1] + t[1]),
                    0.5 * (b[2] + t[2]),
                ],
                p1: t,
                end: 1.0,
            }
        });
        let mut stops = Stops {
            traits,
            seg: i as u32,
            held: arena.seg_twig_ends(i),
            shears: shears.as_mut(),
        };
        // Persistent evergreen foliage clothes 1st- and 2nd-degree branches along
        // living branch wood (`r_par < 0.036 m`), naturally thinning only on thick,
        // heavily shaded basal collars right against the lower trunk (`S1`/`S3`).
        let r_frac = b_info.r_par / 0.036;
        let young = if r_frac >= 1.0 || (b_info.r_par > 0.022 && b_info.l_seg < 0.24) {
            0.0
        } else {
            let taper = 1.0 - r_frac * r_frac;
            taper * (0.60 + 0.40 * b_info.l_seg)
        };
        let evergreen: f64 = if s.order == 0 || traits.leaf_years <= 1.0 {
            0.0
        } else if traits.leaf_years >= 5.0 {
            young
        } else {
            young * (traits.leaf_years - 1.0) / 4.0
        };
        let wood_factor = if b_info.is_end {
            1.0
        } else {
            let base_wf = (1.0 - (b_info.r_par / 0.042).min(0.75)) * (0.45 + 0.55 * b_info.l_seg);
            base_wf + evergreen * (0.85 - base_wf) * (if base_wf < 0.85 { 1.0 } else { 0.0 })
        };
        let stock = (f64::from(b_info.total_shoots) / b_info.kept).round();
        let buds = s.length * traits.bud_stock_per_m;
        let supported = stock.sqrt() * (1. + evergreen) * wood_factor;
        // The bearer supplies its primary. Sample the fractional stock of laterals
        // once per segment so tiny bud expectations do not all round up.
        let n_twigs =
            1 + (buds * (supported - 1.).max(0.) / (supported + buds) + unit_f64(s.key)) as usize;
        let phi0 = unit_f64(key_mix(s.key, TAG_TWIG, 999, 0)) * std::f64::consts::TAU;
        let ins_tw = traits.insertion_at(s.pa.max(0.55));
        let fork_pa = (s.pa + 0.15).min(1.0);
        let p_eff = traits.planarity_at(s.pa);
        let r_pipe = (b_info.whole_leaf
            / ((n_twigs as f64)
                * std::f64::consts::PI
                * traits.leaf_per_sapwood_lo.max(0.05)
                * 1e4))
            .sqrt();
        // How far the bearer's shoots hold themselves up: none of a
        // whip's droop in them.
        let non_weeping = 1.0 / (1.0 + traits.twig_droop_at(s.pa) / 1.10);
        let gnarl = leafy * non_weeping;
        // Stiff leafy wood ends stout, in a bud; a whip or a frond fine.
        let r_floor = (traits.primary_radius_m
            * (0.09 + 0.16 * gnarl + 0.105 * leafy * (0.5 - gnarl)))
            .max(0.0003);
        // A shoot is never thinner at its base than a living tip.
        let r_least = r_floor.max(0.0010);
        let r0 = r_pipe.clamp(r_least, b_info.r_par.min(0.0038).max(r_least));
        let mut leaf_spans = Vec::with_capacity(16);
        let direct = if stem_share > 0. && young > 0. {
            let years = age.saturating_sub(u32::from(s.birth_year));
            let retention = (traits.leaf_years - f64::from(years)).clamp(0., 1.);
            let fine = ((0.036 - b_info.r_par) / 0.026).clamp(0., 1.);
            stem_share * retention * fine
        } else {
            0.
        };
        let bearing = Bearing {
            traits,
            light: light.gradient(s.midpoint_v3()),
            level: b_info.l_seg,
            side: sd,
            evergreen,
            leafy,
            gnarl,
            supple: 1.0 + 2.0 * gnarl,
            pair,
            base_pair,
            stout: leafy * 0.5 / slenderness(non_weeping),
            r_floor,
            floor,
            fork_pa,
        };
        let shoot_planarity = traits.fine_planarity(s.pa);
        let wander_s = traits.wander_at(s.pa);
        for tw in 0..n_twigs {
            // Keep pair keys and attachment fractions fixed as the last
            // pair shrinks away, including its emerging opposite twin.
            let fade = if direct > 0. {
                let side = 1. - direct;
                side * (side * n_twigs.div_ceil(2) as f64 - (tw / 2) as f64).clamp(0., 1.)
            } else {
                1.
            };
            if fade == 0. {
                break;
            }
            let k = key_mix(s.key, TAG_TWIG, tw as u64, 0);
            let u_al = ((tw as f64) + 0.25 + 0.5 * unit_f64(k)) / (n_twigs as f64);
            let frac_alt = if b_info.is_end {
                0.42 + 0.58 * u_al
            } else {
                0.32 + 0.68 * u_al
            };
            let has_mate = (tw ^ 1) < n_twigs;
            let frac = if opp > 0.0 && has_mate {
                let even = tw & !1;
                let k_e = key_mix(s.key, TAG_TWIG, even as u64, 0);
                let k_o = key_mix(s.key, TAG_TWIG, (even + 1) as u64, 0);
                let u_e = ((even as f64) + 0.25 + 0.5 * unit_f64(k_e)) / (n_twigs as f64);
                let u_o = (((even + 1) as f64) + 0.25 + 0.5 * unit_f64(k_o)) / (n_twigs as f64);
                let u_pair = 0.5 * (u_e + u_o);
                let frac_opp = if b_info.is_end {
                    0.42 + 0.58 * u_pair
                } else {
                    0.32 + 0.68 * u_pair
                };
                frac_alt + opp * (frac_opp - frac_alt)
            } else {
                frac_alt
            };
            let (at, h) = span.sample(frac, h_base);
            let target = to_yup(at);
            // A shoot too short to draw has no node of its own, only a tip.
            let par_node = (first_nodes[i].min(par_node)..=par_node)
                .min_by(|&a, &b| {
                    let distance =
                        |n: u32| (tree.nodes[n as usize].position - target).length_squared();
                    distance(a).total_cmp(&distance(b))
                })
                .unwrap();
            let par_node = behind_face(tree, faces, par_node);
            let pos = tree.nodes[par_node as usize].position;
            let p = [pos.x, -pos.z, pos.y];
            let bn = unit_or(cross(h, sd), any_perp(h));
            let sd_orth = unit_or(cross(bn, h), sd);
            let phi_sp = phi0 + (tw as f64) * traits.phyllotaxis_rad;
            let phi_base = if p_eff > 0.0 {
                let flank = unit_or(cross([0.0, 0.0, 1.0], h), sd_orth);
                let phi_f = dot(flank, bn).atan2_fixed(dot(flank, sd_orth));
                let target = phi_f + std::f64::consts::PI * f64::from((tw as u32) & 1);
                let mut d_ang = (target - phi_sp).rem_euclid(std::f64::consts::TAU);
                if d_ang > std::f64::consts::PI {
                    d_ang -= std::f64::consts::TAU;
                }
                phi_sp + p_eff * d_ang
            } else {
                phi_sp
            };
            // A little spread in azimuth, so a flat bough is no comb.
            let phi_jitter = (unit_f64(key_mix(k, 17, 19, 23)) - 0.5)
                * (0.28 + 0.34 * (1.0 - p_eff))
                * (1.0 - 0.50 * evergreen);
            let phi_alt = phi_base + phi_jitter;
            let phi = if opp > 0.0 {
                let pair_idx = tw / 2;
                let pair_mem = tw & 1;
                let phi_opp = phi0
                    + (pair_idx as f64) * std::f64::consts::FRAC_PI_2
                    + (pair_mem as f64) * std::f64::consts::PI;
                let mut d_phi = (phi_opp - phi_alt).rem_euclid(std::f64::consts::TAU);
                if d_phi > std::f64::consts::PI {
                    d_phi -= std::f64::consts::TAU;
                }
                phi_alt + opp * d_phi
            } else {
                phi_alt
            };
            let tilt = ins_tw * (0.70 + 0.42 * unit_f64(key_mix(k, 1, 2, 3)));
            let d = super::shoot::lateral_frame(h, sd_orth, phi, tilt, traits.shoot_orthotropy).0;

            let r_h = p[0].hypot_fixed(p[1]);
            // Light accumulated over retained foliage sustains the
            // extension of exposed shoots even near the stem.
            let persistence = leaf_persistence(traits);
            let light_vigor = 0.8 * persistence * persistence * b_info.l_seg;
            let rad_scale = if traits.twig_radial_scale > 0.0 {
                let rf = (r_h / (0.5 * r_h_max).max(0.25)).clamp(0.08, 1.0);
                1.0 + traits.twig_radial_scale.clamp(0.0, 1.0) * (rf - 1.0) * (1. - light_vigor)
            } else {
                1.0
            };
            let len = traits.terminal_reach(s.pa)
                * rad_scale
                * (0.55 + 0.65 * unit_f64(key_mix(k, 4, 5, 6)))
                * (0.55 + 0.45 * wood_factor);
            let start = leaf_spans.len();
            let mut primary = |shoot_key: u64, dir_s: V3, len: f64, amp: f64| -> Result<()> {
                let clearance = super::twig_steer::CLEARANCE * traits.clearance_scale();
                let straight = || level_off(p, dir_s, dir_s, len, 0., clearance);
                if stops.shears.is_some() {
                    stops.meet_chord(shoot_key, p, add(p, scale(straight(), len)));
                }
                if floor > r0 {
                    // One indexed chord per primary. No walk, fork or tip bloom.
                    let dir = straight();
                    let base = Joint {
                        at: p,
                        dir,
                        radius: r0,
                        bears: 0.,
                        along: 0.,
                        forks: 0,
                        pair_amp: 0.,
                        out: [0.; 3],
                        bud: [0.; 3],
                        key: shoot_key,
                    };
                    let flank = traits.fork_probability(len, s.pa)
                        * (len - REFERENCE_INTERNODE).max(0.)
                        / len;
                    let end = Joint {
                        at: add(p, scale(dir, len)),
                        radius: r_floor,
                        bears: 1. + flank,
                        along: 1.,
                        ..base
                    };
                    return push_twig_chain(
                        tree,
                        par_node,
                        &[base, end],
                        sd,
                        shoot_key,
                        0.,
                        &mut leaf_spans,
                        (0., 0.),
                        true,
                        &mut laid[0].seats,
                        &mut stops,
                    );
                }
                // A shoot of length has wood to carry it, within its bearer's.
                let radius = {
                    let full = r0.max((len * bearing.stout).min(0.7 * b_info.r_par));
                    if amp < 1.0 {
                        (full * (0.35 + 0.65 * amp)).max(r_floor)
                    } else {
                        full
                    }
                };
                // Lay the buried portion along the launch heading. The
                // first exposed internode starts at the collar.
                let collar = b_info.r_par / norm(cross(h, dir_s)).max(0.5);
                // Short leafy shoots carry a tighter arch per metre.
                let sweep_mag = (1.1 + 0.9 * wander_s + 0.5 * traits.sympodial_abort)
                    * (1. + leafy / (1. + 0.4 * traits.fine_reach().powi(4)));
                // A longer shoot's basal internode bears less as the shoot
                // weeps, whose whips hang bare near the limb.
                let basal = 1.0 / (1.0 + traits.droop(s.pa, radius).max(0.) / 1.10);
                let shoot = Shoot {
                    fade,
                    key: shoot_key,
                    order: 1,
                    origin: p,
                    dir: dir_s,
                    len,
                    radius,
                    bearer_radius: b_info.r_par,
                    // Never left out, or every joint after it would count
                    // as another one.
                    collar: (collar * fade).max(SLIVER_M),
                    pa: s.pa,
                    motion: ShootMotion {
                        phi0: unit_f64(key_mix(shoot_key, 29, 31, 37)) * std::f64::consts::TAU,
                        sweep_lat: arch(unit_f64(key_mix(shoot_key, 41, 43, 47))) * sweep_mag,
                        sweep_up: arch(unit_f64(key_mix(shoot_key, 53, 59, 61)))
                            * (0.8 * sweep_mag),
                        wave_phase: unit_f64(key_mix(shoot_key, 67, 71, 73))
                            * std::f64::consts::TAU,
                        planarity: shoot_planarity,
                        evergreen,
                        radius,
                        light_level: b_info.l_seg,
                        length: len,
                        crook_length: crook_length(unit_f64(key_mix(shoot_key, 79, 83, 89))),
                        hook: [0.0; 3],
                    },
                    first_bears: basal.max(evergreen),
                    bare_from: 3,
                    least: 1 + usize::from(len >= node_spacing(traits)),
                    sooner: 0.0,
                    bloom: if b_info.is_end && floor <= r0 {
                        flowering_share * amp
                    } else {
                        0.0
                    },
                };
                let spans = &mut leaf_spans;
                grow_shoot(
                    &bearing, &shoot, par_node, tree, spans, &mut laid, &mut stops,
                )
            };
            if direct == 0. || len * fade > SLIVER_M {
                primary(k, d, len * fade, fade)?;
            }

            // Only an unpaired odd trailing primary twig needs an emerging twin;
            // even pairs already converge onto shared opposite-decussate nodes
            // without doubling primary twig wood for the same carried leaf area.
            if opp > 0.0 && !has_mate {
                let k_twin = key_mix(s.key, TAG_TWIG_TWIN, tw as u64, 0);
                let u_onset = 0.5 * unit_f64(key_mix(k_twin, 101, 103, 107));
                let twin_amp = unit_share((opp - u_onset) / (1.0 - u_onset));
                if twin_amp > 0.0 {
                    let phi_twin = phi + std::f64::consts::PI;
                    let tilt_t = ins_tw * (0.70 + 0.42 * unit_f64(key_mix(k_twin, 1, 2, 3)));
                    let d_t = super::shoot::lateral_frame(
                        h,
                        sd_orth,
                        phi_twin,
                        tilt_t,
                        traits.shoot_orthotropy,
                    )
                    .0;
                    let len_t = traits.terminal_reach(s.pa)
                        * rad_scale
                        * (0.55 + 0.65 * unit_f64(key_mix(k_twin, 4, 5, 6)))
                        * (0.55 + 0.45 * wood_factor)
                        * twin_amp
                        * fade;
                    if len_t > SLIVER_M {
                        primary(k_twin, d_t, len_t, twin_amp * fade)?;
                    }
                }
            }
            if direct > 0. {
                for sp in &mut leaf_spans[start..] {
                    sp.weight *= fade;
                    sp.pair_retention = (fade / (1. - direct)) as f32;
                }
            }
        }

        // Not on the seed's own point, which no wood leads to.
        if direct > 0. && par_node > 0 {
            // Conversion emits contiguous wood chords, including extra
            // stations where a lateral joins the parent; a shoot too short to
            // draw has none, and bears along the last piece of the run.
            let first = first_nodes[i].min(par_node);
            for node in first..=par_node {
                leaf_spans.push(CarriedSpan {
                    pair_retention: 1.,
                    node,
                    weight: direct,
                });
            }
            if b_info.is_end && floor <= r0 && flowering_share > 0. {
                bloom_tip(tree, par_node, flowering_share * direct)?;
            }
        }
        carried_bearers.push(CarriedBearer {
            seg_key: s.key,
            node_idx: par_node as usize,
            pa: s.pa,
            eff_leaf: b_info.eff_leaf,
            sd,
            spans: leaf_spans,
        });
    }

    // Axillary placement looks up the flowering tip by branch. Skeletal
    // tips precede all twig nodes, but the bearer loop interleaves them.
    if stem_share > 0. {
        tree.blooms
            .sort_unstable_by_key(|b| tree.nodes[b.node as usize].branch);
    }
    let total_leaf = if skipped_any {
        carried_bearers.iter().map(|b| b.eff_leaf).sum()
    } else {
        tree_total_leaf
    };
    Ok(Some(CarriedCrown {
        traits: *traits,
        bearers: carried_bearers,
        total_leaf,
        scale: scale_factor,
        senescence: 0.,
        season_leaf_keep: 1.0,
        season_leaf_scale: 1.0,
    }))
}

#[cfg(test)]
mod opposite_fork_threshold_tests {
    use super::*;
    use crate::presets::Preset;

    #[test]
    fn high_u_pair_fork_threshold_is_continuous_without_leader_jump() {
        // Find a deterministic shoot key whose joint 1 qualifies to fork,
        // has `1.0 - u_pair < 1e-6`, and draws below `ends = 0.85`.
        let (shoot_key, u_pair) = (1u64..5_000_000)
            .find_map(|sk| {
                let fk = key_mix(sk, TAG_SUB, 1, 0);
                if unit_f64(fk) >= 0.25 {
                    return None;
                }
                let up = unit_f64(key_mix(fk, 9, 10, 11));
                if up <= 1.0 - 1e-6 {
                    return None;
                }
                if unit_f64(key_mix(fk, 12, 13, 14)) >= 0.85 {
                    return None;
                }
                Some((sk, up))
            })
            .expect("must find high-u_pair qualifying fork key");
        assert!(u_pair > 1.0 - 1e-6 && u_pair < 1.0, "u_pair={u_pair}");

        let mut f = Preset::Ordinary.parameters();
        f.traits.form.sympodial_abort = 0.85;
        f.traits.form.twig_fork_prob = 1.0;
        let mut traits = f.traits.to_traits();
        traits.opposite_branching = 0.5;
        let sh = Shoot {
            fade: 1.,
            key: shoot_key,
            order: 1,
            origin: [0.0, 0.0, 2.0],
            dir: [1.0, 0.0, 0.0],
            len: 0.5,
            radius: 0.004,
            bearer_radius: 0.01,
            collar: 0.0,
            pa: 0.5,
            motion: ShootMotion {
                phi0: 0.0,
                sweep_lat: 0.0,
                sweep_up: 0.0,
                wave_phase: 0.0,
                planarity: 0.0,
                evergreen: 0.0,
                radius: 0.004,
                light_level: 1.0,
                length: 0.5,
                crook_length: 0.1,
                hook: [0.0; 3],
            },
            first_bears: 1.0,
            bare_from: 3,
            least: 2,
            sooner: 0.0,
            bloom: 0.0,
        };
        let eval = |pair: f64| -> (f64, u8, f64) {
            let b = Bearing {
                traits: &traits,
                light: [0.0, 0.0, 1.0],
                level: 1.0,
                side: [0.0, 1.0, 0.0],
                evergreen: 0.0,
                leafy: 1.0,
                gnarl: 0.0,
                supple: 1.0,
                pair,
                base_pair: 0.0,
                stout: 0.008,
                r_floor: 0.0005,
                floor: 0.0,
                fork_pa: 0.6,
            };
            let mut chain = Vec::new();
            lay_shoot(&b, &sh, &mut chain);
            let total_len: f64 = chain.windows(2).map(|w| norm(sub(w[1].at, w[0].at))).sum();
            (total_len, chain[1].forks, chain[1].pair_amp)
        };

        let eps = 0.05 * (1.0 - u_pair);
        let (len_below, forks_below, _) = eval(u_pair - eps);
        let (len_above, forks_above, amp_above) = eval(u_pair + eps);
        let (len_full, forks_full, amp_full) = eval(1.0);
        assert_eq!(forks_below, 1);
        assert_eq!(forks_above, 2);
        assert_eq!(forks_full, 2);
        assert!(
            amp_above > 0.0 && amp_above < 0.1,
            "pair_amp must emerge continuously just above u_pair, got {amp_above}"
        );
        assert!((amp_full - 1.0).abs() < 1e-12);
        assert!(
            (len_above - len_below).abs() < 0.05 * len_below,
            "leader truncated abruptly across u_pair={u_pair}: below={len_below:.4}, above={len_above:.4}, full={len_full:.4}"
        );
    }
}
