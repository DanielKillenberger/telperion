//! How a carried shoot steers from one internode to the next. Light,
//! plagiotropy and droop bend its spine, its own arch and wander sweep
//! it, and each node sets the next internode a little off the spine.
//! Every term is a trait by degree. Zero species branches.

use super::rng::{
    add, any_perp, cross, dot, from_birth, key_mix, norm, rodrigues, scale, short_way, sub,
    unit_f64, unit_or, V3,
};
use super::traits::Traits;
use crate::math::Transcendental;

/// Where round its limb a twig is set, as angles from the limb's side. All
/// but the jitter stand for the limb's life.
pub(super) struct TwigPlace {
    /// Its turn on the spiral.
    pub spiral: f64,
    /// A little spread, less on an evergreen limb as it ages.
    pub jitter: f64,
    /// The flank it leans to: 0 for the one, half a turn for the other.
    pub flank: f64,
    /// How far it leans there on a level limb, in `[0, 1]`.
    pub planarity: f64,
    /// Its turn in a pair, and how far it stands so, in `[0, 1]`.
    pub pair: f64,
    pub paired: f64,
}

impl TwigPlace {
    /// Its turn on a limb `level` in `[0, 1]`, 0 when plumb, whose level flank
    /// stands at `flank` now and stood at `born` at its birth. The way round
    /// to the flank and to the pair is the short one at birth, told on the
    /// limb laid level, so a twig turns with its limb and never leaps.
    pub fn turn(&self, level: f64, flank: f64, born: f64) -> f64 {
        let to = self.flank - self.spiral;
        let lean =
            |level: f64, flank: f64| self.planarity * level * from_birth(flank + to, born + to);
        let mut turn = self.spiral + self.jitter;
        if self.planarity > 0.0 {
            turn = self.spiral + lean(level, flank) + self.jitter;
        }
        if self.paired > 0.0 {
            let then = self.spiral + lean(1.0, born);
            turn += self.paired * (then + short_way(self.pair - then) - turn);
        }
        turn
    }
}

/// What one shoot carries along its length, so its internodes curve
/// together instead of each drawing its own turn.
#[derive(Clone, Copy)]
pub(super) struct ShootMotion {
    /// The azimuth of the shoot's first node, in radians.
    pub phi0: f64,
    /// The shoot's own arch to its side, in radians a metre, signed.
    pub sweep_lat: f64,
    /// The shoot's own arch up or down, in radians a metre, signed.
    pub sweep_up: f64,
    /// The phase of the slow wave along the shoot, in radians.
    pub wave_phase: f64,
    /// How flat the shoot's spray lies, in `[0, 1]`.
    pub planarity: f64,
    /// `0` on a deciduous shoot, up to `1` on one clothed in old needles.
    pub evergreen: f64,
    pub radius: f64,
    /// The light at the shoot's bearer, in `[0, 1]`.
    pub light_level: f64,
    /// The shoot's length, in metres.
    pub length: f64,
    /// The length of one crook of a stiff shoot, in metres.
    pub crook_length: f64,
    /// The way the shoot hooks as it grows and how hard, in radians a
    /// metre: a spur turns up and along its bearer.
    pub hook: V3,
}

/// The most a node stands its internode off the shoot's line, in radians:
/// seventeen degrees.
const NODE_MOST: f64 = 0.3;

/// The most a living shoot turns over a metre of itself, in radians:
/// wood bends at a radius, so a long internode may turn further than a
/// short one and a weeping whip still falls to plumb.
const TURN_RATE: f64 = 2.9;

/// The heading a shoot on `from` takes towards `to` over an internode of
/// length `ds`: the same turn while it is small, eased smoothly up to
/// `TURN_RATE` times that length. Wood does not fold, so the rest of a
/// hard turn is left to the internodes after it.
#[inline]
pub(super) fn ease_turn(from: V3, to: V3, ds: f64) -> V3 {
    ease_within(from, to, TURN_RATE * ds, 0.0)
}

/// The most one node turns a shoot, in radians: 22 degrees, a crook and
/// no elbow.
const NODE_TURN: f64 = 0.38;

/// The least a node turns a shoot whose wood crooks all the way, in
/// radians: seven degrees, the way it wants to go. Two internodes that
/// happen to agree are otherwise one ruler twice as long.
const NODE_LEAST: f64 = 0.125;

/// Longer internodes on whips and persistent shoots carry more of
/// the arch at each joint than short, alternating crooks.
#[inline]
pub(super) fn node_least(traits: &Traits) -> f64 {
    let crook = crookedness(traits);
    NODE_LEAST * crook + 0.235 * (1. - crook)
}

/// The heading the internode after `from` takes when its node wants
/// `to`: that way by `least` radians at least, the same while the turn
/// is over that and small, eased up to `NODE_TURN`.
#[inline]
pub(super) fn ease_node(from: V3, to: V3, least: f64) -> V3 {
    ease_within(from, to, NODE_TURN, least)
}

/// `to`, turned from `from` by the same while that is small and over
/// `least` radians, which it turns at least, and eased smoothly up to
/// `most` radians.
#[inline]
fn ease_within(from: V3, to: V3, most: f64, least: f64) -> V3 {
    let axis = cross(from, to);
    let across = norm(axis);
    if across < 1e-9 || most < 1e-9 {
        return from;
    }
    let wanted = across.atan2_fixed(dot(from, to));
    let turn = (wanted * wanted + least * least).sqrt() / most;
    let eased = most * turn / (1.0 + turn * turn).sqrt();
    unit_or(rodrigues(from, scale(axis, 1.0 / across), eased), to)
}

/// The lowest a shoot grows over the ground, in metres.
pub(super) const CLEARANCE: f64 = 0.22;
/// The radius a falling shoot levels off at over the ground, in metres,
/// on a tree that lays no internode longer than `longest`: the wider of a
/// fifth over the tightest its wood bends by its rate, and the tightest a
/// joint allows over that internode. A chord of `ds` laid along the arc
/// turns `ds` over the radius at most, so no internode up to the longest,
/// after any other, asks a joint for more than its cap.
#[inline]
pub(super) fn level_radius(longest: f64) -> f64 {
    (1.2 / TURN_RATE).max(longest / NODE_TURN)
}

/// The heading an internode of length `ds` takes from `origin` when it
/// wants `to` after `from`: `to` itself, unless that falls steeper than
/// the shoot can still level off from over the local clearance on an arc of
/// `radius` (`level_radius`). Then it is lifted
/// to the steepest slope that can, and swung towards `from` until the
/// turn is within `TURN_RATE` and one joint's. The slope allowed grows
/// smoothly to plumb a radius and an internode over the clearance, where
/// this is dormant.
///
/// Only a shoot born under the clearance is ever under it. It rises to
/// the clearance within the internode, plumb where that is too short:
/// its launch heading is no wood, so no turn is spared for it.
pub(super) fn level_off(origin: V3, from: V3, to: V3, ds: f64, radius: f64, clearance: f64) -> V3 {
    let height = origin[2] - clearance;
    if height >= radius + ds {
        return to;
    }
    let floor_z = if height < 0.0 {
        (-height / ds).min(1.0)
    } else {
        // The slope whose level-off arc, begun at this internode's end,
        // just touches the clearance: level on it, plumb where dormant.
        let reach = radius.hypot_fixed(ds);
        let x = (height - radius) / reach;
        -(radius * (1.0 - x * x).sqrt() + ds * x) / reach
    };
    if to[2] >= floor_z {
        return to;
    }
    let flat = (1.0 - floor_z * floor_z).sqrt();
    let level = |v: V3| {
        let xy = v[0].hypot_fixed(v[1]);
        (xy > 1e-9).then(|| [v[0] / xy, v[1] / xy])
    };
    let wanted = level(to).or(level(from)).unwrap_or([1.0, 0.0]);
    let came = level(from).unwrap_or(wanted);
    // How near `from`'s azimuth the lifted heading must stay to turn no
    // more than wood does: the cosine of the most they may differ by.
    let from_xy = from[0].hypot_fixed(from[1]) * flat;
    let near = if from_xy > 1e-9 {
        ((TURN_RATE * ds).min(NODE_TURN).cos_fixed() - floor_z * from[2]) / from_xy
    } else {
        -1.0
    };
    let [ax, ay] = if wanted[0] * came[0] + wanted[1] * came[1] >= near {
        wanted
    } else if near >= 1.0 {
        came
    } else {
        let side = (came[0] * wanted[1] - came[1] * wanted[0]).signum();
        let (cos, sin) = (near, side * (1.0 - near * near).sqrt());
        [came[0] * cos - came[1] * sin, came[0] * sin + came[1] * cos]
    };
    [ax * flat, ay * flat, floor_z]
}

/// How long a tree keeps a leaf, from 0 at one season to 1 at three
/// years, a pine's needles: the share of a needled tree's rule its
/// shoots are laid by.
#[inline]
pub(super) fn leaf_persistence(traits: &Traits) -> f64 {
    ((traits.leaf_years - 1.0) / 2.0).clamp(0.0, 1.0)
}

/// The spacing of a stiff shoot's nodes, in metres: 7 cm where the leaves
/// fall each year, so a shoot turns at every node a hand's width apart
/// and a leafy spray is sized to the straight wood between two
/// (`spray_run`), to 27.3 cm under kept needles, whose rigid fronds need
/// the length.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[cfg_attr(target_arch = "wasm32", inline(never))]
pub(super) fn node_spacing(traits: &Traits) -> f64 {
    let p = leaf_persistence(traits);
    // Ease into the longer internodes as a second leaf cohort persists.
    let p = p * p * (3. - 2. * p);
    0.070 + p * (0.359 - 0.156 * p)
}

/// How far a shoot's wood crooks from one short internode to the next,
/// in `[0, 1]`: all the way where the leaves fall each year, less on a
/// whip by the run its internodes have, and not at all under kept
/// needles.
#[inline]
pub(super) fn crookedness(traits: &Traits) -> f64 {
    let spacing = node_spacing(traits);
    (1.0 - leaf_persistence(traits)) * spacing / (spacing + whip_run(traits))
}

/// What a long whip adds to an internode where it runs straight, in metres.
// The reach calculation is shared by spacing, bends and spray fit.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[cfg_attr(target_arch = "wasm32", inline(never))]
fn whip_run(traits: &Traits) -> f64 {
    // Only the flexible part of the potential extension can hang.
    let load = traits.twig_droop_hi.max(0.);
    0.2 * (traits.fine_reach() * load / (load + 0.15) - 0.80).max(0.0)
}

/// The share either side of their mean a shoot's internodes shorten by
/// from its base to its tip, as a year's growth is compressed toward its
/// end. Long-lived needled shoots stay even.
#[inline]
fn compression(traits: &Traits) -> f64 {
    0.10 * (1.0 - leaf_persistence(traits))
}

/// The turn a whip's longest internode would take, in radians, at which
/// it has lost half its run: where a whip arches it is laid node by node,
/// and where it hangs straight in long internodes.
const WHIP_TURN: f64 = 0.4;

/// The most of an internode a bend at one end may take: an eighth on a
/// leafy whip, whose runs stay straight; a quarter where leafy wood
/// crooks, whose short internodes keep half their length straight under
/// their sprays; three tenths under kept needles, whose long ones have
/// the room.
#[inline]
pub(super) fn bend_most(traits: &Traits) -> f64 {
    0.125 + 0.125 * crookedness(traits) + 0.175 * leaf_persistence(traits)
}

/// The internode a leafy spray seats whole on, in metres: a shoot's
/// last, with a quarter of a whip's run, which it has where it hangs.
#[inline]
pub(super) fn spray_internode(traits: &Traits) -> f64 {
    node_spacing(traits) * (1.0 - compression(traits)) + 0.25 * whip_run(traits)
}

/// The longest an internode is meant to be, in metres: at a shoot's
/// base, with all of a whip's run.
#[inline]
pub(super) fn longest_internode(traits: &Traits) -> f64 {
    node_spacing(traits) * (1.0 + compression(traits)) + whip_run(traits)
}

/// What no internode is as long as, in metres. `next_internode` divides
/// what is left of a shoot by a rounded count, and a count rounds down
/// by under a half, so an internode stays under one and a half of the
/// longest it is meant to be.
#[inline]
pub(super) fn internode_bound(traits: &Traits) -> f64 {
    1.5 * longest_internode(traits)
}

/// The share of an internode its bends are sure to leave straight under
/// a rigid shoot: the whole of it where the wood does not crook, whose
/// bends are tight corners, and by degree of how far it crooks down to
/// what a bend at either end leaves (`bend_most`), half on stiff wood.
#[inline]
pub(super) fn seat_share(traits: &Traits) -> f64 {
    1.0 - 2.0 * bend_most(traits) * crookedness(traits)
}

/// The straight wood a leafy spray's axis may count on, in metres: what
/// the bends at its ends leave of that internode.
#[inline]
pub(super) fn spray_run(traits: &Traits) -> f64 {
    spray_internode(traits) * (1.0 - 2.0 * bend_most(traits))
}

/// The length of internode a shoot's wander was fitted at, in metres: a
/// shoot laid at shorter ones wanders as far over its length.
#[inline]
fn wander_internode(traits: &Traits) -> f64 {
    0.17 + 0.165 * leaf_persistence(traits)
}

/// The internode a shoot of length `len` lays next, `along` of it laid,
/// when its wood is `behind` its spine by that turn, in radians, and the
/// spine turns `ahead` more over a spacing. What is left is divided
/// evenly, in at least `least` internodes, and in one more `sooner`
/// before rounding would.
#[inline]
pub(super) fn next_internode(
    traits: &Traits,
    len: f64,
    along: f64,
    (behind, ahead): (f64, f64),
    least: usize,
    sooner: f64,
) -> f64 {
    let rest = len - along;
    let (spacing, run) = (node_spacing(traits), whip_run(traits));
    let over = (behind + ahead * (spacing + run) / spacing) / WHIP_TURN;
    let nominal = spacing * (1.0 + compression(traits) * (1.0 - 2.0 * along / len))
        + run / (1.0 + over * over);
    let count = ((rest / nominal + sooner).round() as usize)
        .max(least)
        .max(1);
    rest / count as f64
}

/// Whether a whip's internodes follow its turning: a shoot with no whip
/// in it need not ask.
#[inline]
pub(super) fn whips(traits: &Traits) -> bool {
    whip_run(traits) > 0.0
}

/// The shortest internode a shoot off a limb is laid with when it has
/// three or more and no whip in it, in metres: its last, rounded down to
/// its count. A rigid spray is sized to it (`spray::shootlet_spacing`).
#[inline]
pub(super) fn shortest_internode(traits: &Traits) -> f64 {
    node_spacing(traits) * (5.0 / 6.0) * (1.0 - compression(traits))
}

/// The piece of twig a leafy shoot sits on where twigs are shorter than an
/// internode, in metres: the straight share of seven tenths of the reach of
/// a twig, and never under the 12 mm that seat one leaf. It came within a
/// ninth of the middle piece on half of the 25 grown species it shortens.
pub(super) fn leafy_piece(traits: &Traits) -> f64 {
    (0.7 * traits.terminal_reach(0.) * seat_share(traits)).max(0.012)
}

/// The length of one crook of a stiff shoot from its draw `u` in
/// `[0, 1)`, in metres: 22 to 44 cm, so no two shoots crook in step.
#[inline]
pub(super) fn crook_length(u: f64) -> f64 {
    0.22 + 0.22 * u
}

/// A shoot's own arch from its draw `u` in `[0, 1)`: to either side, and
/// never under two fifths of the most, so no shoot is drawn ruler straight.
#[inline]
pub(super) fn arch(u: f64) -> f64 {
    let side = 2.0 * u - 1.0;
    side.signum() * (0.4 + 0.6 * side.abs())
}

/// Advance a shoot's spine over internode `step_idx`, of length `ds` and
/// ending `step_frac` of the way along the shoot, and return the spine
/// and the node's offset from it. The offset stands the internode off the
/// spine by the node's place in the phyllotaxis, to alternate sides on a
/// flat spray, so consecutive internodes zig-zag about the curve the
/// spine draws. `fork_recoil_sgn` is the side a fork left the last joint
/// on, or zero. Without a `step_key` the spine goes where its arch, the
/// light and its weight take it, with no wander of the node's own.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn steer_step(
    spine: V3,
    g_raw: V3,
    ds: f64,
    step_idx: usize,
    step_frac: f64,
    pa: f64,
    traits: &Traits,
    step_key: Option<u64>,
    motion: ShootMotion,
    fork_recoil_sgn: f64,
) -> (V3, V3) {
    let g_perp = sub(g_raw, scale(spine, dot(g_raw, spine)));
    let gm = norm(g_perp);
    let g_dir = if gm > 1e-6 {
        scale(g_perp, 1.0 / (gm + 0.25))
    } else {
        [0.0; 3]
    };
    let horiz = unit_or([spine[0], spine[1], 0.0], any_perp(spine));
    let load = traits.droop(pa, motion.radius);
    let droop_frac = load.max(0.) / (load.max(0.) + 1.10);
    let pitch = traits.bough_pitch_at(pa, motion.length * step_frac) * (1. - motion.planarity);
    let (rise, run) = pitch.sin_cos_fixed();
    let target = add(scale(horiz, run), [0., 0., rise]);
    let pull = super::shoot::pull(
        target,
        traits.tropism_at(pa),
        traits.shoot_orthotropy,
        g_dir,
        traits.fine_seek() * motion.light_level,
        load * (0.38 + 0.96 * step_frac),
    );

    // The frame across the spine: `side` level, `up_p` in the vertical
    // plane, as the fork loop builds it.
    let side = unit_or(cross(spine, [0.0, 0.0, 1.0]), any_perp(spine));
    let up_p = unit_or(cross(spine, side), any_perp(spine));

    // The shoot's own arch, and a slow wave along it that sways a weeping
    // whip off the plumb line.
    let wander = traits.wander_at(pa);
    let stiff = 1.0 - 0.6 * motion.evergreen;
    let flat = 1.0 - 0.18 * motion.planarity;
    let wave = (std::f64::consts::PI * 1.15 * step_frac + motion.wave_phase).sin_fixed();
    // A whip or a needled frond keeps one arch along its length. Stiff
    // leafy wood has none to keep: it crooks one way and then the other,
    // to its side and up at two lengths that never fall in step. A whip
    // has less of the crook by the run its internodes have.
    let leafy = 1.0 - leaf_persistence(traits);
    let spacing = node_spacing(traits);
    let crook = (1.0 - droop_frac) * leafy * spacing / (spacing + whip_run(traits));
    let turns = std::f64::consts::TAU * step_frac * motion.length / motion.crook_length;
    let crook_lat = (turns + motion.wave_phase).sin_fixed();
    let crook_up = (1.37 * turns + 1.9 * motion.wave_phase).sin_fixed();
    let lat_shape = (0.85 + 0.45 * wave) * (1.0 - crook) + 1.7 * crook_lat * crook;
    let up_shape = (0.45 + 0.55 * wave) * (1.0 - crook) + 1.4 * crook_up * crook;
    let lat_curve =
        motion.sweep_lat * lat_shape + droop_frac * 0.90 * wave * (0.55 + 0.45 * wander);
    let up_curve = motion.sweep_up * flat * up_shape;
    let sweep_vec = scale(add(scale(side, lat_curve), scale(up_p, up_curve)), stiff);

    // A node's wander is a step of a walk: it grows with the root of the
    // internode, so a shoot strays as far however finely it is laid.
    // Stiff leafy wood strays further, each year's growth off the last.
    let w_phi = unit_f64(step_key.unwrap_or(0)) * std::f64::consts::TAU;
    let w_step = step_key.map_or(0.0, |_| (ds * wander_internode(traits)).sqrt());
    let w_vec = scale(
        add(
            scale(side, w_phi.cos_fixed()),
            scale(up_p, w_phi.sin_fixed() * flat),
        ),
        (0.75 * wander + 0.22 + 0.7 * crook) * stiff * w_step,
    );

    // The leader leans away from a fork that left on one side.
    let recoil_amp = (0.11 + 0.10 * crook + 0.15 * traits.sympodial_abort + 0.08 * wander)
        * (1.0 - 0.62 * droop_frac)
        * (1.0 - 0.75 * motion.evergreen);
    let recoil_vec = scale(side, fork_recoil_sgn * recoil_amp);

    let righted = super::shoot::course(spine, add(pull, motion.hook), ds);
    // Arch, wander and recoil together saturate smoothly at half a radian,
    // so draws that happen to agree cannot fold the shoot. Light and droop
    // are not held back here.
    let org_raw = add(add(scale(sweep_vec, ds), w_vec), recoil_vec);
    let org_perp = sub(org_raw, scale(spine, dot(org_raw, spine)));
    let om = norm(org_perp);
    let org_sat = if om > 1e-9 {
        let ratio = om / 0.5;
        scale(org_perp, 1.0 / (1.0 + ratio * ratio).sqrt())
    } else {
        [0.0; 3]
    };
    let next_spine = unit_or(add(righted, org_sat), righted);

    // The node's offset: a spiral by the phyllotaxis, flattened to an
    // alternation as the spray is planar, and a turn of the node's own
    // that leafy wood adds by its wander. Both are smaller as the shoot
    // weeps or carries needles.
    let free = (1.0 - 0.66 * droop_frac) * (1.0 - 0.78 * motion.evergreen);
    let symp_raw =
        0.05 + 0.04 * leafy + 0.08 * crook + 0.16 * traits.sympodial_abort + 0.04 * wander;
    let symp_amp = symp_raw / (1.0 + 2.0 * symp_raw) * free;
    let own_amp = (0.05 * leafy + 0.10 * crook + 0.09 * wander * leafy) * free;
    let s_side = unit_or(cross(next_spine, [0.0, 0.0, 1.0]), any_perp(next_spine));
    let s_up = unit_or(cross(next_spine, s_side), any_perp(next_spine));
    let node_phi = motion.phi0 + (step_idx as f64) * traits.phyllotaxis_rad;
    let alt_sgn = if (step_idx & 1) == 0 { 1.0 } else { -1.0 };
    let lat_comp = node_phi.cos_fixed() * (1.0 - motion.planarity) + alt_sgn * motion.planarity;
    let vert_comp =
        node_phi.sin_fixed() * (1.0 - 0.28 * motion.planarity) + 0.22 * alt_sgn * motion.planarity;
    let zig_dir = unit_or(add(scale(s_side, lat_comp), scale(s_up, vert_comp)), s_side);
    let own_phi = unit_f64(key_mix(step_key.unwrap_or(0), 3, 5, 7)) * std::f64::consts::TAU;
    let own_dir = add(
        scale(s_side, own_phi.cos_fixed()),
        scale(s_up, own_phi.sin_fixed() * flat),
    );
    let raw = add(scale(zig_dir, symp_amp), scale(own_dir, own_amp));
    let ratio = norm(raw) / NODE_MOST;
    let offset = scale(raw, 1.0 / (1.0 + ratio * ratio).sqrt());
    (next_spine, offset)
}

/// The angle between two headings, in radians.
#[inline]
pub(super) fn turn_between(a: V3, b: V3) -> f64 {
    norm(cross(a, b)).atan2_fixed(dot(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turn(a: V3, b: V3) -> f64 {
        turn_between(a, b)
    }

    /// A limb that comes up to plumb, or whose level flank turns by up to a
    /// quarter, while its twigs' spread halves, turns them a little with every
    /// little step.
    #[test]
    fn a_twig_turns_with_its_limb_and_never_leaps() {
        use std::f64::consts::{FRAC_PI_2, PI, TAU};
        let steps = |place: &mut TwigPlace, born: f64, turned: f64| {
            let spread = place.jitter;
            let mut at = |i: i32| {
                let share = f64::from(i) / 200.0;
                place.jitter = spread * (1.0 - 0.5 * share);
                place.turn(share, born + turned * share, born)
            };
            let turns = (0..200).map(|i| short_way(at(i + 1) - at(i)).abs());
            turns.fold(0.0, f64::max).to_degrees()
        };
        let mut sharpest = 0.0f64;
        for k in 0..20_000 {
            let draw = |n| unit_f64(key_mix(k, n, 0, 0));
            let mut place = TwigPlace {
                spiral: draw(1) * 9.0 * TAU,
                jitter: 0.5 * (draw(2) - 0.5),
                flank: PI * f64::from((k & 1) as u32),
                planarity: draw(3),
                pair: draw(4) * 9.0 * TAU,
                paired: draw(5),
            };
            let born = FRAC_PI_2 * f64::from((k % 4) as u32);
            sharpest = sharpest.max(steps(&mut place, born, PI * (draw(6) - 0.5)));
        }
        println!("sharpest {sharpest:.2} degrees");
        assert!(sharpest < 3.0, "a twig leaps by {sharpest:.1} degrees");
    }

    /// A shoot that wants to fall plumb while it swings round, laid at
    /// internodes from 6 to 50 cm, comes down to the clearance and runs
    /// along it. No internode turns more than wood does, none ends under
    /// the clearance, and the rule is dormant until the ground is near.
    #[test]
    fn a_falling_shoot_levels_off_over_the_ground_without_folding() {
        for ds in [0.06, 0.17, 0.3, 0.5] {
            let (mut p, mut d) = ([0.0, 0.0, 3.0], unit_or([1.0, 0.0, -0.2], [1.0, 0.0, 0.0]));
            let mut lowest = f64::INFINITY;
            for k in 0..120 {
                let swing = 0.9 * f64::from(k);
                let want = unit_or([swing.cos(), swing.sin(), -3.0], d);
                let eased = ease_turn(d, want, ds);
                let next = level_off(p, d, eased, ds, level_radius(ds), CLEARANCE);
                if p[2] - CLEARANCE >= level_radius(ds) + ds {
                    assert_eq!(next, eased, "dormant {:.2} m up", p[2]);
                }
                assert!((norm(next) - 1.0).abs() < 1e-12);
                assert!(
                    turn(d, next) <= TURN_RATE * ds + 1e-9,
                    "an internode of {ds} m turns {:.1} deg at {:.3} m up",
                    turn(d, next).to_degrees(),
                    p[2]
                );
                p = add(p, scale(next, ds));
                d = next;
                assert!(p[2] >= CLEARANCE - 1e-9, "{ds} m: ends at {:.4} m", p[2]);
                lowest = lowest.min(p[2]);
            }
            assert!(lowest < CLEARANCE + 0.03, "{ds} m: stays {lowest:.3} m up");
        }
    }

    /// A shoot born under the clearance, level or heading down, ends its
    /// first internode on the clearance where that is long enough and
    /// grows plumb where not. Every internode after turns no more than
    /// wood does, and none ends under the clearance once it is reached.
    #[test]
    fn a_shoot_born_under_the_clearance_rises_to_it() {
        let launches = [
            [1.0, 0.0, 0.0],
            unit_or([0.5, 0.0, -0.866], [1.0, 0.0, 0.0]),
        ];
        for (ds, depth) in [
            (0.17, 0.075),
            (0.17, 0.2),
            (0.06, 0.01),
            (0.3, 0.2),
            (0.5, 0.2),
        ] {
            for launch in launches {
                let born = [0.0, 0.0, CLEARANCE - depth];
                let first = level_off(born, launch, launch, ds, level_radius(ds), CLEARANCE);
                assert!((norm(first) - 1.0).abs() < 1e-12);
                let rise = (depth / ds).min(1.0);
                assert!((first[2] - rise).abs() < 1e-12, "{ds} m at {depth} m under");
                let (mut p, mut d) = (add(born, scale(first, ds)), first);
                for _ in 0..40 {
                    let reached = p[2] >= CLEARANCE - 1e-9;
                    let want = unit_or([1.0, 0.0, -3.0], d);
                    let next = level_off(
                        p,
                        d,
                        ease_turn(d, want, ds),
                        ds,
                        level_radius(ds),
                        CLEARANCE,
                    );
                    assert!(
                        turn(d, next) <= TURN_RATE * ds + 1e-9,
                        "{ds} m at {:.3} m",
                        p[2]
                    );
                    p = add(p, scale(next, ds));
                    d = next;
                    assert!(
                        !reached || p[2] >= CLEARANCE - 1e-9,
                        "{ds} m: back to {:.4}",
                        p[2]
                    );
                }
                assert!(
                    p[2] >= CLEARANCE - 1e-9,
                    "{ds} m, {depth} m under: never up"
                );
            }
        }
    }

    /// A joint never turns past its cap, whatever its node asks, and
    /// turns as asked while that is small. Where its wood crooks it
    /// turns the way asked by its least at least, however little is
    /// asked, and no further than both together.
    #[test]
    fn a_joint_turns_no_more_than_its_cap_and_no_less_than_its_least() {
        let from = [1.0, 0.0, 0.0];
        for least in [0.0, 0.5 * NODE_LEAST, NODE_LEAST] {
            // The least, eased as any turn is.
            let floor = least / (1.0 + (least / NODE_TURN).powi(2)).sqrt();
            // Straight back has no way to turn, and is left be.
            let back = ease_node(from, [-1.0, 0.0, 0.0], least);
            assert!(turn(from, back) < NODE_TURN);
            let asks = (1..180).map(|k| f64::from(k).to_radians());
            for asked in asks.chain([1e-6, 1e-3]) {
                let next = ease_node(from, [asked.cos(), 0.0, asked.sin()], least);
                let got = turn(from, next);
                assert!(
                    got < NODE_TURN && got >= floor - 1e-12,
                    "{asked} rad over {least}: {got}"
                );
                assert!(got <= asked.hypot(least) + 1e-12, "{asked} rad: {got}");
                assert!(
                    next[2] > 0.0 && next[1].abs() < 1e-12,
                    "{asked} rad: {next:?}"
                );
            }
        }
        let small = 0.02_f64;
        let got = turn(from, ease_node(from, [small.cos(), small.sin(), 0.0], 0.0));
        assert!((got - small).abs() < 1e-4);
    }

    /// Laid as the grower lays it, each joint eased to its cap and then
    /// levelled off on the arc of the longest internode its tree can lay,
    /// a shoot falling plumb or swinging round as it falls turns no more
    /// at any joint than the cap, over the ground as anywhere, and ends
    /// no internode under the clearance: at even internodes and at ones
    /// that lengthen and shorten from joint to joint, up to that longest
    /// (review rounds 4 to 7, S7).
    #[test]
    fn a_falling_shoot_laid_joint_by_joint_neither_folds_nor_sinks() {
        for (longest, fall, even) in [0.045, 0.099, 0.229, 0.339, 0.403, 0.75]
            .into_iter()
            .flat_map(|l| {
                [
                    (l, -3.0, true),
                    (l, -1e9, true),
                    (l, -3.0, false),
                    (l, -1e9, false),
                ]
            })
        {
            let radius = level_radius(longest);
            let (mut p, mut d) = ([0.0, 0.0, 3.0], unit_or([1.0, 0.0, -0.2], [1.0, 0.0, 0.0]));
            let mut lowest = f64::INFINITY;
            for k in 0..400_u32 {
                // Uneven: any length from a tenth of the longest up to it.
                let share = f64::from(k.wrapping_mul(2_654_435_761) >> 8) / f64::from(1_u32 << 24);
                let ds = if even {
                    longest
                } else {
                    longest * (0.1 + 0.9 * share)
                };
                let swing = 0.9 * f64::from(k);
                let want = unit_or([swing.cos(), swing.sin(), fall], d);
                // Every third joint as wood that crooks turns it.
                let least = f64::from(k % 3 / 2) * NODE_LEAST;
                let next = level_off(p, d, ease_node(d, want, least), ds, radius, CLEARANCE);
                assert!(
                    turn(d, next) <= NODE_TURN + 1e-9,
                    "an internode of {ds:.3} m of {longest} turns {:.1} deg at {:.3} m up",
                    turn(d, next).to_degrees(),
                    p[2]
                );
                p = add(p, scale(next, ds));
                d = next;
                assert!(p[2] >= CLEARANCE - 1e-9, "{ds} m: ends at {:.4} m", p[2]);
                lowest = lowest.min(p[2]);
            }
            assert!(
                lowest < CLEARANCE + 0.03,
                "{longest} m: stays {lowest:.3} m up"
            );
        }
    }

    /// No internode the grower lays reaches `internode_bound`, the length
    /// the level-off arc is sized to: on shipped species and between
    /// them, for any length of shoot, any turn of a whip, and with the
    /// first internode laid sooner or in more parts (review round 7, S7).
    #[test]
    fn no_internode_is_as_long_as_its_bound() {
        use crate::presets::Preset;
        let mut longest_share = 0.0_f64;
        for id in [
            "weeping-willow",
            "silver-birch",
            "norway-spruce",
            "oregon-white-oak",
        ] {
            for (leaf_years, reach) in [1.0, 2.0, 3.0, 6.0]
                .into_iter()
                .flat_map(|y| [0.3, 0.8, 1.45, 2.32].map(|r| (y, r)))
            {
                let preset = Preset::from_id(id).expect("a shipped preset");
                let mut traits = preset.parameters().traits.to_traits();
                (traits.leaf_years, traits.twig_reach_m) = (leaf_years, reach);
                let bound = internode_bound(&traits);
                for (n, least, sooner) in
                    (1..=600).flat_map(|n| [(n, 1, 0.0), (n, 2, 0.0), (n, 1, 0.45), (n, 2, 0.95)])
                {
                    let len = 0.005 * f64::from(n);
                    let (mut along, mut st) = (0.0, 0_u32);
                    while len - along > 1e-9 {
                        st += 1;
                        // A whip's turn, different at every joint.
                        let turn = (0.3 * f64::from(st % 3), 0.2 * f64::from((st + n) % 4));
                        let (least, sooner) = if st == 1 { (least, sooner) } else { (1, 0.0) };
                        let ds = next_internode(&traits, len, along, turn, least, sooner);
                        assert!(
                            ds < bound,
                            "{id}, {leaf_years} y, reach {reach}: {ds:.4} m of {len:.3} at {along:.3}"
                        );
                        longest_share = longest_share.max(ds / bound);
                        along += ds;
                    }
                }
            }
        }
        // The bound is the least there is: rounding comes within a hair.
        assert!(
            longest_share > 0.97,
            "longest {longest_share:.3} of the bound"
        );
    }

    /// The slope allowed opens to plumb as the dormant height is reached:
    /// no step in a shoot's heading where the rule wakes.
    #[test]
    fn levelling_off_wakes_without_a_step() {
        let (ds, down) = (0.2, [0.0, 0.0, -1.0]);
        let from = unit_or([0.3, 0.0, -1.0], down);
        let woken = [0.0, 0.0, CLEARANCE + level_radius(ds) + ds - 1e-6];
        assert!(
            turn(
                level_off(woken, from, down, ds, level_radius(ds), CLEARANCE),
                down
            ) < 2e-3
        );
    }
}
