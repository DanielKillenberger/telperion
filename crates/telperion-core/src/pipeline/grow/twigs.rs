//! Deterministic, light-guided multi-order meso-twig realization into `Tree` (`fn-384`).
//! Expands carried cohorts into curved `NodeKind::Twig` runs of up to three orders (a shoot
//! off the limb, its forks, their spurs) attached to structural nodes, records outer-tip
//! `Bloom` seats when flowering is active, and populates `CarriedCrown` spans for Stage 4
//! optical-area foliage packing. Zero species branches.

use super::arena::{try_mark_main_stem, Arena};
use super::foliage_pack::{CarriedBearer, CarriedCrown, CarriedSpan};
use super::light::LightField;
use super::rng::{
    add, any_perp, cross, dot, key_mix, norm, rodrigues, scale, sub, unit_f64, unit_or, V3,
};
use super::sag::SaggedPose;
use super::traits::{ModelConstants, Traits};
use super::twig_steer::{
    arch, bend_most, crook_length, ease_node, ease_turn, leaf_persistence, level_off,
    longest_internode, next_internode, node_spacing, spray_internode, steer_step, turn_between,
    whips, ShootMotion,
};
use crate::math::{Transcendental, Vec3};
use crate::tree::{Bloom, BudFate, Node, NodeIdentity, NodeKind, ShootState, Tree};
use crate::{Error, Result};

const TAG_TWIG: u64 = 0x5457_4947;
const TAG_SUB: u64 = 0x5355_4254;

#[derive(Clone, Copy)]
pub struct SegSpan {
    pub p0: V3,
    pub pm: V3,
    pub p1: V3,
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

/// The reach from which the coarse draw lays a long primary as one span, and
/// the internode length the species' fork probability was fitted at.
const COARSE_COLLAPSE_REACH: f64 = 0.36;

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

/// The length over diameter a shoot's wood carries it at: 50 where it
/// holds itself up, to 160 on a whip that hangs.
#[inline]
fn slenderness(non_weeping: f64) -> f64 {
    50.0 + 110.0 * (1.0 - non_weeping)
}

struct ActiveMeta {
    seg_idx: usize,
    total_shoots: u32,
    eff_leaf: f64,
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
        tree_total_leaf += seg_leaf;
        let is_end = !has_child[i];
        let l_seg = light.sample(s.midpoint_v3());
        if !is_end && r_par > 0.068 && l_seg < 0.22 {
            continue;
        }
        active_leaf += seg_leaf;
        bearers.try_reserve(1).map_err(|_| Error::Memory {
            store: "twig layer",
            needed: ((bearers.len() + 1) as u64)
                .saturating_mul(std::mem::size_of::<ActiveMeta>() as u64),
        })?;
        bearers.push(ActiveMeta {
            seg_idx: i,
            total_shoots,
            eff_leaf: seg_leaf,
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
                active_leaf += seg_leaf;
                bearers.try_reserve(1).map_err(|_| Error::Memory {
                    store: "twig layer",
                    needed: ((bearers.len() + 1) as u64)
                        .saturating_mul(std::mem::size_of::<ActiveMeta>() as u64),
                })?;
                bearers.push(ActiveMeta {
                    seg_idx: i,
                    total_shoots,
                    eff_leaf: seg_leaf,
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
    Ok((bearers, tree_total_leaf))
}

/// The most one node of a bend turns, in radians: 18°.
const BEND_FROM: f64 = 0.314_159_265_358_979_3;
/// The radius wood bends at between two internodes, in metres.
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
    /// the shoot: a second leaves opposite.
    forks: u8,
    out: V3,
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

/// Joint `j` of a shoot as the nodes it is laid with: the two ends of
/// its smooth C¹ bend, from where the wood leaves the straight internode
/// before it to where it meets the next, and nodes between them where it
/// turns past `BEND_FROM`. Rigid sprays need straight wood under them, so
/// a shoot turns between its internodes, at the radius of the shorter
/// one. The bend grows from nothing with the turn, so no shoot changes
/// shape by a step, and a joint that does not turn stays one node.
fn bend(pts: &[Joint], j: usize, most: f64, out: &mut Vec<(V3, f64, V3)>) {
    out.clear();
    let (at, r) = (pts[j].at, pts[j].radius);
    let (a, b) = (sub(at, pts[j - 1].at), sub(pts[j + 1].at, at));
    let (la, lb) = (norm(a), norm(b));
    let (ua, ub) = (unit_or(a, pts[j].dir), unit_or(b, pts[j + 1].dir));
    // Half the turn, from the two headings' sum and difference.
    let (along, across) = (norm(add(ua, ub)), norm(sub(ub, ua)));
    // A shoot doubling back on itself has no plane to bend in.
    if across < 1e-6 || along < 1e-6 {
        out.push((at, r, pts[j].dir));
        return;
    }
    let turn = 2.0 * across.atan2_fixed(along);
    let short = la.min(lb);
    let t = (BEND_RADIUS * across / along).min(most * short);
    let (r0, r1) = (
        r + (pts[j - 1].radius - r) * t / la,
        r + (pts[j + 1].radius - r) * t / lb,
    );
    // Equal edges, each turned at most `BEND_FROM`, close the gap smoothly
    // between the two straight internodes.
    let n = ((turn / BEND_FROM).ceil() as usize).max(2);
    let heading = |k: usize| {
        let u = k as f64 / n as f64;
        let (wa, wb) = (((1.0 - u) * turn).sin_fixed(), (u * turn).sin_fixed());
        unit_or(add(scale(ua, wa), scale(ub, wb)), ub)
    };
    let reach: f64 = (1..n)
        .map(|k| ((k as f64 / n as f64 - 0.5) * turn).cos_fixed())
        .sum();
    let edge = t * along / reach;
    let mut p = sub(at, scale(ua, t));
    out.push((p, r0, ua));
    for k in 1..n {
        let u = k as f64 / (n - 1) as f64;
        if k + 1 == n {
            out.push((add(at, scale(ub, t)), r1, ub));
        } else {
            p = add(p, scale(heading(k), edge));
            out.push((p, r0 + (r1 - r0) * u, heading(k)));
        }
    }
}

/// Record bearing edges only after their wood exists. The first point
/// connects to the structural branch, or is the shared node at a fork.
/// A joint between is laid as the nodes of its bend, and the internode
/// into the first of them bears. `seats` takes that first node of every
/// joint and of the tip, with its place and radius: where a fork leaves.
#[allow(clippy::too_many_arguments)]
fn push_twig_chain(
    tree: &mut Tree,
    parent_node: u32,
    pts: &[Joint],
    fallback_sd: V3,
    base_key: u64,
    flowering_share: f64,
    spans: &mut Vec<CarriedSpan>,
    most: f64,
    seats: &mut Vec<Seat>,
) -> Result<()> {
    seats.clear();
    let mut ends = Vec::with_capacity(4);
    // A joint's turn is under a half turn: ten nodes at most.
    let add = 10 * pts.len();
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
            bend(pts, idx, most, &mut ends);
        } else {
            ends.clear();
            ends.push((pts[idx].at, pts[idx].radius, pts[idx].dir));
        }
        for (end, &(pt, rad, dir)) in ends.iter().enumerate() {
            let pos = to_yup(pt);
            if idx == 0 && pos == prev_pos {
                continue;
            }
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
            if idx > 0 && end == 0 {
                seats.push(Seat {
                    node: node_idx,
                    at: pt,
                    radius: rad,
                    joint: idx,
                });
                if pts[idx].bears > 0.0 {
                    spans.push(CarriedSpan {
                        node: node_idx,
                        weight: pts[idx].bears,
                    });
                }
            }
            parent = node_idx;
            prev_pos = pos;
        }
    }
    if flowering_share > 0.0 && parent != parent_node {
        tree.blooms.try_reserve(1).map_err(|_| Error::Memory {
            store: "twig layer",
            needed: ((tree.blooms.len() + 1) * std::mem::size_of::<Bloom>()) as u64,
        })?;
        tree.blooms.push(Bloom {
            node: parent,
            share: flowering_share,
        });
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
    /// The chance a joint that forks does so to both sides.
    pair: f64,
    /// A shoot's least radius for a metre of its length, in metres.
    stout: f64,
    r_floor: f64,
    /// The detail floor, and whether a shoot under it is dropped whole.
    floor: f64,
    long: bool,
    /// Where on the tree its forks stand, and how they weep there.
    fork_pa: f64,
    fork_droop: f64,
}

/// One shoot to lay: a primary off the limb, a fork off a shoot, or a
/// spur off a fork.
#[derive(Clone, Copy)]
struct Shoot {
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
    /// Laid as one span under the detail floor, bearing this weight.
    coarse: Option<f64>,
    bloom: f64,
}

/// The weight an internode of length `ds` bears with where a spray seats
/// anywhere along the wood: its length in node spacings, by the share of
/// a whole spray's area one fitted to it keeps. Kept needles clothe a
/// span by its own length, at a weight of one.
#[inline]
fn bears_by(traits: &Traits, ds: f64) -> f64 {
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
/// a shoot as the species' rate fitted at `COARSE_COLLAPSE_REACH`, at
/// whatever internode it is laid, and oftener as its wood is stiff and
/// its laterals short, most under a lit tip. A fork forks only as far as
/// that; a spur never.
#[inline]
fn fork_chance(b: &Bearing, sh: &Shoot, ds: f64, sf: f64) -> f64 {
    let ref_joints = (sh.len / COARSE_COLLAPSE_REACH - 0.12).max(1.0);
    // Joints that fork one way make up the forks a pair would have been.
    let single = (1.0 + b.traits.twig_fork_prob) / (1.0 + b.pair);
    let crowd = single * (1.0 + b.gnarl * (0.4 + 1.2 * sf * b.level));
    let share = (crowd * ref_joints * ds / (sh.len - ds).max(ds)).min(1.0);
    let depth = match sh.order {
        1 => 1.0,
        2 => b.gnarl * (0.35 + 0.65 * b.level),
        _ => 0.0,
    };
    b.traits.twig_fork_prob * share * depth
}

/// The way a fork leaves the joint that ends internode `st` of `sh`,
/// whose heading is `d`, across the shoot. Under kept needles it leaves
/// level, to the side `keyed`. Where the leaves fall each year it leaves
/// from the node's own leaf: round the shoot by the phyllotaxis, to
/// alternate sides as the spray is flat. Between the two it stands
/// round the shoot between them, by the shorter way.
fn fork_way(b: &Bearing, sh: &Shoot, st: usize, d: V3, keyed: f64) -> V3 {
    let side_ax = unit_or(cross(d, [0.0, 0.0, 1.0]), any_perp(d));
    let up_ax = unit_or(cross(side_ax, d), any_perp(d));
    let phi = sh.motion.phi0 + (st as f64) * b.traits.phyllotaxis_rad;
    let alt = if (st & 1) == 0 { 1.0 } else { -1.0 };
    let flat = sh.motion.planarity;
    let (across, up) = (
        phi.cos_fixed() * (1.0 - flat) + alt * flat,
        phi.sin_fixed() * (1.0 - flat),
    );
    fork_side((side_ax, up_ax, d), (across, up), keyed, b.leafy)
}

/// The side a fork leaves on round a shoot heading `d`, in its frame of
/// `side_ax` and `up_ax`: the keyed side at no `leafy`, the leaf's own
/// place (`across` and `up` in that frame) at all of it, and between
/// the two turned round the shoot by the shorter way. A leaf opposite
/// the keyed side is reached always the same way round, so no degree of
/// `leafy` is a step.
pub(super) fn fork_side(
    (side_ax, up_ax, d): (V3, V3, V3),
    (across, up): (f64, f64),
    keyed: f64,
    leafy: f64,
) -> V3 {
    let leaf = unit_or(add(scale(side_ax, across), scale(up_ax, up)), side_ax);
    let round = (keyed * up + 0.0).atan2_fixed(keyed * across);
    unit_or(rodrigues(leaf, d, (1.0 - leafy) * round), side_ax)
}

/// Lay `sh` into `chain`: its base, its collar where it comes out of
/// wood that hides it, and a joint at the end of every internode, each
/// steered from the last and marked with the forks that leave it.
fn lay_shoot(b: &Bearing, sh: &Shoot, chain: &mut Vec<Joint>) {
    let traits = b.traits;
    let spacing = node_spacing(traits);
    chain.clear();
    let (mut p, mut d) = (sh.origin, sh.dir);
    let base_r = flare(sh.radius, sh.bearer_radius);
    let base = Joint {
        at: p,
        radius: base_r,
        dir: d,
        bears: 0.0,
        along: 0.0,
        forks: 0,
        out: [0.0; 3],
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
    while len - along > 1e-9 {
        st += 1;
        let ds = if sh.coarse.is_some() {
            len - along
        } else {
            // A whip asks where its spine goes over the next spacing.
            let turn = if whips(traits) {
                let ahead = ((along + spacing) / len).min(1.0);
                let (to, _) = steer_step(
                    spine, b.light, spacing, st, ahead, sh.pa, traits, None, sh.motion, recoil,
                );
                // The ground may turn it sooner than its own weight.
                let to = level_off(p, d, to, longest_internode(traits));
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
        d = level_off(p, d, ease_node(d, wants), hidden + ds);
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
        let tip = len - along <= 1e-9;
        let (mut forks, mut out) = (0u8, [0.0; 3]);
        recoil = 0.0;
        if !tip && unit_f64(key) < fork_chance(b, sh, ds, sf) {
            out = fork_way(b, sh, st, d, if (key & 1) == 0 { -1.0 } else { 1.0 });
            if unit_f64(key_mix(key, 9, 10, 11)) <= b.pair {
                forks = 2;
                fork_taper *= 0.87;
                if unit_f64(key_mix(key, 12, 13, 14)) < ends {
                    len = along;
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
            bears: sh
                .coarse
                .unwrap_or(1.0 + b.leafy * (bears_by(traits, ds) - 1.0)),
            along: sf,
            forks,
            out,
            key,
        });
    }
    // The base of a shoot of several internodes is bare, or bears less.
    let first = if sh.collar > 0.0 { 2 } else { 1 };
    if sh.coarse.is_none() && st >= sh.bare_from {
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
    let len = (raw * compact).max(0.10 * (1.0 - 0.65 * b.gnarl) + 0.10 * b.evergreen);
    let radius = ((0.72 + 0.13 * b.gnarl) * seat.radius)
        .max(len * b.stout)
        .min(0.9 * seat.radius)
        .max(b.r_floor);
    let planarity = traits.planarity_at(b.fork_pa).max(traits.twig_plagiotropy);
    // A fork leaves at its own angle, not every one alike.
    let splay = 0.44 + 0.42 * unit_f64(key_mix(sk, 1, 2, 3));
    let fwd = 0.54 + 0.28 * unit_f64(key_mix(sk, 4, 5, 6));
    let pitch_j = (unit_f64(key_mix(sk, 7, 8, 9)) - 0.5) * (0.48 * (1.0 - 0.35 * planarity));
    let pitch = 0.22 * (1.0 - traits.twig_plagiotropy) - 0.25 * b.fork_droop + pitch_j;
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
            droop_mult: 0.85,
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
        coarse: None,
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
        bend_most(b.traits),
        &mut mine.seats,
    )?;
    for seat in &mine.seats {
        let joint = &mine.chain[seat.joint];
        for si in 0..usize::from(joint.forks) {
            let out = if si == 0 {
                joint.out
            } else {
                scale(joint.out, -1.0)
            };
            let fork = fork_of(b, sh, joint, seat, si, out);
            // A short primary's forks bear most of its sprays.
            if b.long && b.floor > fork.radius {
                continue;
            }
            grow_shoot(b, &fork, seat.node, tree, spans, rest)?;
        }
    }
    Ok(())
}

/// Append carried light-guided meso-twigs to `tree` and return the `CarriedCrown` for Stage 4.
/// Below the detail floor long primaries become one straight run.
/// Short primaries retain their joints and the forks seated on them, so
/// spray eligibility stays the same.
/// Dropping whole shoots would thin the crown before prefix selection.
#[allow(clippy::too_many_arguments)]
pub fn append_carried_twigs(
    arena: &Arena,
    pose: &SaggedPose,
    spans: &[Option<SegSpan>],
    seg_nodes: &[u32],
    light: &LightField,
    traits: &Traits,
    flowering_share: f64,
    scale_factor: f64,
    min_wood_radius: f64,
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
    let pair = traits.twig_fork_prob * (1.0 - leafy * (1.0 - 1.0 / (1.0 + decussate * decussate)));

    for b_info in &bearers {
        let i = b_info.seg_idx;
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
            }
        });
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
        let max_tw = if b_info.is_end {
            4usize + (2.0 * evergreen).round() as usize
        } else {
            1usize + (3.0 * evergreen).round() as usize
        };
        let min_tw = if b_info.is_end {
            2usize
        } else {
            1usize + (2.0 * evergreen).round() as usize
        };
        let n_twigs_raw = (f64::from(b_info.total_shoots).sqrt()
            * (1.05 + 0.45 * evergreen)
            * wood_factor)
            .ceil() as usize;
        let n_twigs = if n_twigs_raw < min_tw {
            min_tw
        } else if n_twigs_raw > max_tw {
            max_tw
        } else {
            n_twigs_raw
        };
        let phi0 = unit_f64(key_mix(s.key, TAG_TWIG, 999, 0)) * std::f64::consts::TAU;
        let ins_tw = traits.insertion_at(s.pa.max(0.55));
        let fork_pa = (s.pa + 0.15).min(1.0);
        let p_eff = traits.planarity_at(s.pa);
        let r_pipe = (b_info.eff_leaf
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
        let r_floor = (traits.primary_radius_m * (0.09 + 0.16 * gnarl)).max(0.0003);
        // A shoot is never thinner at its base than a living tip.
        let r_least = r_floor.max(0.0010);
        let r0 = r_pipe.clamp(r_least, b_info.r_par.min(0.0038).max(r_least));
        let mut leaf_spans = Vec::with_capacity(16);
        // Retain the joints of short primaries. Even one merged step
        // would admit a shootlet too long for either natural internode.
        let long = traits.twig_reach_m >= COARSE_COLLAPSE_REACH;
        let coarse = floor > r0 && long;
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
            stout: leafy * 0.5 / slenderness(non_weeping),
            r_floor,
            floor,
            long,
            fork_pa,
            fork_droop: traits.twig_droop_at(fork_pa).min(1.5),
        };
        let shoot_planarity = p_eff.max(traits.twig_plagiotropy);
        let wander_s = traits.wander_at(s.pa);
        for tw in 0..n_twigs {
            let k = key_mix(s.key, TAG_TWIG, tw as u64, 0);
            let u_al = ((tw as f64) + 0.25 + 0.5 * unit_f64(k)) / (n_twigs as f64);
            let frac = if b_info.is_end {
                0.42 + 0.58 * u_al
            } else {
                0.32 + 0.68 * u_al
            };
            let (mut p, h) = span.sample(frac, h_base);
            if coarse {
                p = span.p1;
            }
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
            let phi = phi_base + phi_jitter;
            let radial = add(scale(sd_orth, phi.cos_fixed()), scale(bn, phi.sin_fixed()));
            let rot_ax = unit_or(cross(h, radial), bn);
            let tilt = ins_tw * (0.70 + 0.42 * unit_f64(key_mix(k, 1, 2, 3)));
            let d = unit_or(rodrigues(h, rot_ax, tilt), radial);

            let r_h = p[0].hypot_fixed(p[1]);
            let rad_scale = if traits.twig_radial_scale > 0.0 {
                let rf = (r_h / (0.5 * r_h_max).max(0.25)).clamp(0.08, 1.0);
                1.0 + traits.twig_radial_scale.clamp(0.0, 1.0) * (rf - 1.0)
            } else {
                1.0
            };
            let droop_base = if s.order == 0 && traits.whorl_strength > 0.0 {
                1.0 - traits.whorl_strength.clamp(0.0, 1.0)
            } else if evergreen > 0.0 && (tw & 1) == 0 {
                // Alternate outward flanking side-sprays with hanging pendant
                // curtains so 1st-degree branches stay clothed along both sides
                // and top, not bare wooden poles above dangling threads (S3).
                1.0 - 0.72 * evergreen
            } else {
                1.0
            };
            let len = traits.twig_reach_m
                * rad_scale
                * (0.55 + 0.65 * unit_f64(key_mix(k, 4, 5, 6)))
                * (0.55 + 0.45 * wood_factor);
            // A shoot of length has wood to carry it, within its bearer's.
            let radius = if coarse {
                r0
            } else {
                r0.max((len * bearing.stout).min(0.7 * b_info.r_par))
            };
            // Wood thick enough hides a shoot's base: its collar stands
            // where it comes out. Kept needles hide a base themselves.
            let leaves = norm(cross(h, d)).max(0.5);
            let collar = if !coarse && leafy * b_info.r_par > 2.0 * radius {
                b_info.r_par / leaves
            } else {
                0.0
            };
            let sweep_mag = 1.1 + 0.9 * wander_s + 0.5 * traits.sympodial_abort;
            // A longer shoot's basal internode bears less as the shoot
            // weeps, whose whips hang bare near the limb.
            let basal = 1.0 / (1.0 + traits.twig_droop_at(s.pa) * droop_base / 1.10);
            let shoot = Shoot {
                key: k,
                order: 1,
                origin: p,
                dir: d,
                len,
                radius,
                bearer_radius: b_info.r_par,
                collar,
                pa: s.pa,
                motion: ShootMotion {
                    phi0: unit_f64(key_mix(k, 29, 31, 37)) * std::f64::consts::TAU,
                    sweep_lat: arch(unit_f64(key_mix(k, 41, 43, 47))) * sweep_mag,
                    sweep_up: arch(unit_f64(key_mix(k, 53, 59, 61))) * (0.8 * sweep_mag),
                    wave_phase: unit_f64(key_mix(k, 67, 71, 73)) * std::f64::consts::TAU,
                    planarity: shoot_planarity,
                    evergreen,
                    droop_mult: droop_base,
                    light_level: b_info.l_seg,
                    length: len,
                    crook_length: crook_length(unit_f64(key_mix(k, 79, 83, 89))),
                    hook: [0.0; 3],
                },
                first_bears: basal.max(evergreen),
                bare_from: 3,
                least: 2,
                sooner: 0.0,
                // A collapsed primary loses all its fork bearings. Beyond
                // the first step, carry one expected flank on the
                // surviving wood.
                coarse: coarse.then(|| {
                    1.0 + traits.twig_fork_prob * (len - COARSE_COLLAPSE_REACH).max(0.0) / len
                }),
                bloom: if b_info.is_end && floor <= r0 {
                    flowering_share
                } else {
                    0.0
                },
            };
            grow_shoot(&bearing, &shoot, par_node, tree, &mut leaf_spans, &mut laid)?;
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
        season_leaf_keep: 1.0,
        season_leaf_scale: 1.0,
    }))
}
