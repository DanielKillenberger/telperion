//! Generalized real-scale composite foliage spray builder (`fn-384`).
//! Tiles needles and scales (`ratio > 7.5`) into a 3D conifer frond, and groups
//! broadleaf blades (`k = round(ratio)` in `1..=5`) at `traits.phyllotaxis_rad`
//! flattened by inherited fine-shoot planarity so foliage renders at near-1x botanical scale,
//! one instance per composite shootlet. Zero species branches.

use super::rng::{key_mix, unit_f64};
use super::spray_lod::{
    build_conifer_levels, keep_solid, leaf_cluster, needle_cluster, slice_area, ShootNeedle, FAR,
};
use super::spray_sparse::SPARSE;
use super::traits::Traits;
use crate::math::{smoothstep, Transcendental, Vec3};
use crate::memory::reserve;
use crate::pipeline::foliage::{
    by_shoot, AnatomyGeometry, CanopyParams, Element, ElementParams, FoliageUnit, Level,
};
use crate::Result;

mod broad;
mod fork;
mod seat;
use broad::grouped_leaves;
pub(crate) use broad::Shoot;
use fork::{Forks, Leaf};
pub(super) use seat::Seat;

/// The optical area one composite twiglet or shootlet groups, in square metres
/// at a scale of one (75 cm²). A grouping scale for the spray builder and the
/// leaf plan, not a ceiling on how many a tree carries.
pub(crate) const SHOOTLET_TARGET_AREA: f64 = 0.0075;

/// One side of the leaves an element draws, in square metres.
pub fn element_optical_area(element: &Element) -> f64 {
    element.leaf_area().max(1e-6)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn append_transformed_aniso(
    base: &Element,
    src_indices: &[u32],
    origin: Vec3,
    dir: Vec3,
    roll_up: Vec3,
    sc_len: f64,
    sc_rad: f64,
    positions: &mut Vec<Vec3>,
    indices: &mut Vec<u32>,
    coords: &mut Vec<f32>,
    has_coords: bool,
) {
    let dl = (dir.x * dir.x + dir.y * dir.y + dir.z * dir.z)
        .sqrt()
        .max(1e-9);
    let y = Vec3::new(dir.x / dl, dir.y / dl, dir.z / dl);
    let rx = y.y * roll_up.z - y.z * roll_up.y;
    let ry = y.z * roll_up.x - y.x * roll_up.z;
    let rz = y.x * roll_up.y - y.y * roll_up.x;
    let rl = (rx * rx + ry * ry + rz * rz).sqrt();
    let x = if rl > 1e-6 {
        Vec3::new(rx / rl, ry / rl, rz / rl)
    } else {
        let alt = Vec3::new(1.0, 0.0, 0.0);
        let ax = y.y * alt.z - y.z * alt.y;
        let ay = y.z * alt.x - y.x * alt.z;
        let az = y.x * alt.y - y.y * alt.x;
        let al = (ax * ax + ay * ay + az * az).sqrt().max(1e-9);
        Vec3::new(ax / al, ay / al, az / al)
    };
    let z = Vec3::new(
        x.y * y.z - x.z * y.y,
        x.z * y.x - x.x * y.z,
        x.x * y.y - x.y * y.x,
    );
    let v_off = positions.len() as u32;
    for p in &base.positions {
        let (px, py, pz) = (p.x * sc_rad, p.y * sc_len, p.z * sc_rad);
        positions.push(Vec3::new(
            origin.x + x.x * px + y.x * py + z.x * pz,
            origin.y + x.y * px + y.y * py + z.y * pz,
            origin.z + x.z * px + y.z * py + z.z * pz,
        ));
    }
    if has_coords {
        coords.extend_from_slice(&base.coords);
    }
    for &idx in src_indices {
        indices.push(v_off + idx);
    }
}

/// Fit a shootlet to both the requested quarter-reach and the length
/// supported over the retained leaf years, then to a straight internode.
pub(super) fn shootlet_spacing(traits: &Traits) -> f64 {
    use super::twig_steer::{seat_share, shortest_internode};
    ((traits.twig_reach_m * 0.25).min(traits.terminal_reach(0.) * 0.25 * traits.leaf_years))
        .min(shortest_internode(traits) * seat_share(traits))
}

/// A leaf every 32 mm of axis, closer where the shoot's internodes leave
/// less straight wood under it.
fn broad_axis(traits: &Traits, k: usize) -> f64 {
    (0.032 * k as f64).min(super::twig_steer::spray_run(traits))
}

/// Where the joints of `crown`'s shoots stand. An internode is as long as the
/// species' row says, and a shoot the grower lays whole is one year's. A
/// blade a tenth round is a needle, which stands anywhere along its shoot.
pub(crate) fn joints(
    crown: &super::CarriedCrown,
    twig: &crate::pipeline::foliage::TwigPlacement,
    plan: &crate::pipeline::PlanInput,
) -> crate::pipeline::Joints {
    let traits = &crown.traits;
    let scale = if crown.scale > 1e-6 { crown.scale } else { 1. };
    let round = plan
        .element
        .section_roundness
        .max(plan.element.active_appression());
    let year = traits.extension_m(1., traits.twig_reach_m / 0.85) * super::strength::longest();
    crate::pipeline::Joints {
        apart: twig.internode_length * scale,
        year: year * scale,
        turn: twig.turn,
        paired: plan.canopy.opposite_leaves.clamp(0., 1.),
        // Closer than a scar is long, joints are no longer told apart.
        high: (1. - round / 0.1).clamp(0., 1.) * smoothstep(0.003, 0.006, twig.internode_length),
    }
}

/// How densely a shoot of needles is set, from its area over a needle's.
fn needle_density(ratio: f64) -> f64 {
    ((ratio.ln_fixed() - 7.5_f64.ln_fixed()) / (120.0_f64.ln_fixed() - 7.5_f64.ln_fixed()))
        .clamp(0.0, 1.0)
}

/// The axis of a shoot of needles nothing shortens, in metres.
fn needled_axis(density: f64) -> f64 {
    0.140 + 0.015 * density
}

/// The axis of a whole shoot, one the twigs have room for.
fn whole_axis(traits: &Traits, element: &ElementParams, ratio: f64) -> f64 {
    if element.uses_frond(ratio) {
        shootlet_spacing(traits).min(needled_axis(needle_density(ratio)))
    } else {
        broad_axis(traits, grouped_leaves(ratio))
    }
}

/// The share of a whole shoot that the species' twigs have room for: one
/// where a shoot fits, and by degree less where the twigs are shorter. It
/// reads the parameters alone, so a species' trees share one shoot at every
/// seed and age.
pub(crate) fn shoot_share(traits: &Traits, element: &ElementParams, ratio: f64) -> f64 {
    if !element.uses_frond(ratio) && grouped_leaves(ratio) == 1 {
        return 1.;
    }
    (super::twig_steer::leafy_piece(traits) / whole_axis(traits, element, ratio)).min(1.)
}

/// How much of a whole shoot's axis the shoots keep where twigs have room
/// for `share` of one. Half the pieces of twig are shorter than the typical
/// one, so the shorter the piece, the more shoots share the leaves out.
fn cut(share: f64) -> f64 {
    share * share
}

/// The share of a leaf's spacing over which it grows in at the end of a
/// shoot, so that few shoots carry a small one.
const GROW_IN: f64 = 0.25;

/// The nearest whole number of leaves to `room`, passing by degree from one
/// to the next.
fn whole_leaves(room: f64) -> f64 {
    let whole = room.floor();
    whole + ((room - whole - 0.5) / GROW_IN + 0.5).clamp(0., 1.)
}

/// Leaf `i` of a shoot cut to `share` of its axis, `at` giving each leaf's
/// place on the whole one: where it sits, and its size from 0 to 1. A leaf
/// that is growing in moves out from the one before it.
fn seat_on_cut(share: f64, spacing: f64, i: usize, at: impl Fn(usize) -> f64) -> (f64, f64) {
    let base = at(0);
    let grown = |j: usize| {
        let room = (share - (at(j) - base)) / (GROW_IN * spacing);
        (room + 1.).clamp(0., 1.)
    };
    let along: f64 = (1..=i).map(|j| grown(j) * (at(j) - at(j - 1))).sum();
    (base * share + along, grown(i))
}

/// An empty store with room for `n`, or the machine's refusal by name: a
/// spray is its leaf many times over, and a compound leaf is large.
pub(super) fn room<T>(n: usize) -> Result<Vec<T>> {
    let mut store = Vec::new();
    reserve(&mut store, n, "leaf spray")?;
    Ok(store)
}

/// The rings of a branch's green core past its first.
const CORE_STEPS: usize = 4;

/// The most the cores of one shoot add, in vertices and in indices: a ring of
/// four at each step and its first, two triangles a side and two a cap.
pub(super) fn cores() -> (usize, usize) {
    (
        fork::BRANCHES * 4 * (CORE_STEPS + 1),
        fork::BRANCHES * 3 * (8 * CORE_STEPS + 4),
    )
}

/// The green core of a branch, a tapered tube of four sides that the feet of
/// its leaves sit on. It grows out of nothing as `radius` does.
fn append_core(
    branch: &fork::Branch,
    radius: f64,
    full: f64,
    positions: &mut Vec<Vec3>,
    coords: Option<&mut Vec<f32>>,
) -> Vec<u32> {
    let reach = ((radius - 1e-6) / (0.25 * full).max(1e-5)).clamp(0., 1.);
    if reach * branch.length < 1e-5 {
        return Vec::new();
    }
    let first = positions.len() as u32;
    for s in 0..=CORE_STEPS {
        let part = s as f64 / CORE_STEPS as f64;
        let (at, frame) = branch.at(part * reach);
        let wide = radius * (1. - 0.65 * part);
        for (x, z) in [(1., 0.), (0., 0.72), (-1., 0.), (0., -0.72)] {
            let v = at + frame.side * (x * wide) + frame.face * (z * wide);
            // As the mesh keeps it, so no triangle is lost on the way there.
            positions.push(Vec3::new(
                f64::from(v.x as f32),
                f64::from(v.y as f32),
                f64::from(v.z as f32),
            ));
        }
    }
    if let Some(coords) = coords {
        coords.extend(
            (0..=CORE_STEPS).flat_map(|s| [[s as f32 / CORE_STEPS as f32, 0.]; 4].concat()),
        );
    }
    let mut raw = Vec::with_capacity(3 * (8 * CORE_STEPS + 4));
    for s in 0..CORE_STEPS as u32 {
        let (low, high) = (first + 4 * s, first + 4 * s + 4);
        for (m, n) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            raw.extend([low + m, high + m, high + n, low + m, high + n, low + n]);
        }
    }
    let top = first + 4 * CORE_STEPS as u32;
    raw.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    raw.extend([top, top + 3, top + 2, top, top + 2, top + 1]);
    let mut kept = Vec::with_capacity(raw.len());
    super::spray_lod::keep_solid(positions, &raw, &mut kept);
    kept
}

fn open_pitch(station: f64) -> f64 {
    (80. - 50. * station.powi(4)).to_radians()
}

/// The canopy's law (`station::axis`) for a needle on the side `(x, z)` of
/// its shoot. The needles of every shoot share one mesh, so the law is read
/// on a level shoot heading away from the trunk: up is z and outward is y.
fn needle_axis(x: f64, z: f64, p: &CanopyParams) -> Vec3 {
    let forward = p.forward_lean + p.lean_rise * z.max(0.) + p.outward;
    Vec3::new(x, forward, z + p.upward)
}

/// How the leaves of a forked shoot stand, by the rows of their species.
#[derive(Clone, Copy)]
pub(super) struct FanLaw<'a> {
    canopy: &'a CanopyParams,
    /// The share of its side buds that open.
    buds: f64,
    /// How closely they are pressed to it, how flat it lies, and how far they
    /// stand in pairs.
    appress: f64,
    flatten: f64,
    opposite: f64,
}

impl FanLaw<'_> {
    /// The direction of leaf `number` on the side `(x, z)` of a branch, `u` of
    /// the way along it.
    fn stands(&self, x: f64, z: f64, u: f64, number: usize) -> Vec3 {
        let free = needle_axis(x, z, self.canopy);
        let (out, up) = open_pitch(u).sin_cos_fixed();
        let splay = self.canopy.leaf_splay * (1. - self.appress);
        let splayed = free.lerp(Vec3::new(x * out, up, z * out), splay);
        // A flat shoot's free leaves part to its two sides.
        let side = if number.is_multiple_of(2) { 1. } else { -1. };
        let comb = needle_axis(side, 0., self.canopy);
        let flat = self.flatten * (1. - self.appress);
        let open = splayed.lerp(comb, flat) + Vec3::Y * (0.3 * u * u);
        let close = 1. - 0.78 * self.appress;
        Vec3::new(
            open.x * close,
            open.y + 1.45 * self.appress,
            open.z * close * (1. - 0.6 * self.flatten),
        )
    }
}

/// The needles of a whole spiral shoot at full density.
const NEEDLES: f64 = 144.;

fn build_conifer_frond(
    base: &Element,
    density: f64,
    (whole, share): (f64, f64),
    scale_appress: f64,
    canopy: &CanopyParams,
) -> Result<(Element, f64)> {
    let opp = canopy.opposite_leaves.clamp(0., 1.);
    let (spray_flatten, splay) = (canopy.spray_flatten, canopy.leaf_splay);
    let law = |x: f64, z: f64| needle_axis(x, z, canopy);
    // `base.levels[0]` is a 1-ring needle (8 tris) for hero/far LOD;
    // `base.levels[1]` keeps both t=0.2 and t=0.8 rings (16 tris) so close-up
    // needles stay parallel-sided 4-sided shafts with blunt tips (never diamond
    // blades). Needle 0 keeps `&base.indices` so `Element::anatomy` stays intact.
    let level_slice = |idx: usize| -> &[u32] {
        if let Some(lvl) = base.levels.get(idx) {
            let s = lvl.indices.start as usize;
            let e = lvl.indices.end as usize;
            if e <= base.level_indices.len() && s < e {
                return &base.level_indices[s..e];
            }
        }
        &base.indices
    };
    let seat = Seat::new(base);
    let coarse_blade = level_slice(0);
    let coarse_indices = &*seat.drawn(coarse_blade);
    // Skip any disjoint strips before the first level that still draws
    // the blade. Otherwise only copy zero would ever show its pinnules.
    let fine_blade = (1..base.levels.len())
        .map(level_slice)
        .find(|slice| {
            base.anatomy
                .as_ref()
                .is_none_or(|a| slice.iter().any(|&i| a.vertices.contains(&(i as usize))))
        })
        .unwrap_or(&base.indices);
    let fine_indices = &*seat.drawn(fine_blade);
    // Those needles have fewer sections than their leaf, whose area they keep.
    let full = base.anatomy.as_ref().map_or(1., |a| {
        let blade = |list: &[u32]| {
            let on = |t: &&[u32; 3]| t.iter().all(|&i| a.vertices.contains(&(i as usize)));
            let own = list.as_chunks::<3>().0.iter().filter(on);
            slice_area(&base.positions, &own.flatten().copied().collect::<Vec<_>>())
        };
        match blade(fine_indices) {
            0. => 1.,
            drawn => blade(&base.indices) / drawn,
        }
    });
    // How many whole leaves the needles make, by their area.
    let mut leaves = 0.;
    // Real-scale 3D Picea abies shootlet seated dead-center along the woody twig
    // axis (0, y, 0), validated against OSU-SPRUCE (12-25 mm), FAO/European Atlas
    // (1.0-1.8 mm width), Stenberg/Niinemets (30-60 deg angle), and S4/S5 photos.
    let d_c = if density < 0.0 {
        0.0
    } else if density > 1.0 {
        1.0
    } else {
        density
    };
    // Keep needle length and axial density when the shoot shrinks.
    let shoot_len = needled_axis(d_c);
    let len = whole * share;
    let fit = len / shoot_len;
    // Keep the spiral's identities as stations pair. The last fractional
    // blade, or pair of them, dwindles to zero before it leaves the shoot.
    // A shoot shorter than a needle interval still has its basal blade.
    let spiral = whole_leaves((100.0 + (NEEDLES - 100.0) * d_c) * (whole / shoot_len));
    let pairs = whole_leaves(whole / 0.009) + 1.;
    // A cut shoot carries that share of the whole one's needles, and never
    // less than its basal needle, or pair of them, at full size.
    let count = ((spiral + opp * (2. * pairs - spiral)) * share).max(1. + opp);
    let grown = |i: usize| {
        let alone = (count - i as f64).clamp(0., 1.);
        let paired = (0.5 * count - (i / 2) as f64).clamp(0., 1.);
        alone + opp * (paired - alone)
    };
    // Like axillary flush, omit fractional growth below float resolution.
    let least = f64::from(f32::EPSILON);
    let n_needles = (count - least).ceil() as usize;
    let n_needles = n_needles + usize::from(grown(n_needles) > least);
    let n_base_v = base.positions.len();
    let has_coords = base.coords.len() == 2 * n_base_v;
    let golden = 2.399963229728653_f64;

    let sa = scale_appress;
    // Needles that stand free are combed flat only as far as they are not
    // paired; on a forked shoot the two rows stand alone.
    let sf = spray_flatten * (1. - opp);
    // The leaf's own length and half width: the one spaces the leaves of a
    // forked shoot, the other sizes its green core.
    let mut base_min_y = f64::INFINITY;
    let mut base_max_y = f64::NEG_INFINITY;
    let mut base_hw = 0.0_f64;
    for p in &base.positions {
        if p.y < base_min_y {
            base_min_y = p.y;
        }
        if p.y > base_max_y {
            base_max_y = p.y;
        }
        let ax = p.x.abs();
        if ax > base_hw {
            base_hw = ax;
        }
    }
    let base_len = if base_max_y > base_min_y {
        base_max_y - base_min_y
    } else {
        0.012
    };
    if base_hw < 1e-5 {
        base_hw = base_len * 0.12;
    }
    // As its leaves close on it, the shoot opens its branches.
    let open = smoothstep(0., 0.25, sa);
    let core_r = base_hw * 0.48 * (1.0 - (1.0 - sa) * (1.0 - sa));

    let needle = |i: usize| {
        // A needle's own draw, whatever the length of its shoot.
        let k = key_mix(0x5350_5255, i as u64, NEEDLES as u64, 0x4E44);
        let f = ((i as f64) / (count - 1.).max(1.)).min(1.);
        let jitter_y = (unit_f64(key_mix(k, 1, 2, 3)) - 0.5) * 0.90 * (shoot_len / count);
        let y_pos = 0.003 + f * len + fit * jitter_y;
        // Start phase at +PI/2 so needle 0 is naturally an upper-combed needle.
        let raw_phi = std::f64::consts::FRAC_PI_2
            + (i as f64) * golden
            + (unit_f64(key_mix(k, 4, 5, 6)) - 0.5) * 0.48;
        let mut rx = raw_phi.cos_fixed();
        let mut rz = raw_phi.sin_fixed();
        if rz < 0.0 {
            rz *= 0.28;
            rx = if rx >= 0.0 { rx + 0.36 } else { rx - 0.36 };
        }
        let r_len = (rx * rx + rz * rz).sqrt();
        if r_len > 1e-6 {
            rx /= r_len;
            rz /= r_len;
        }
        // The tip's needles have not opened as far as the rest (S4/S5), and
        // each departs a little from the law.
        // - `roll_up` biases needle curl forward toward the shoot tip (sabre curve).
        // - `sc_rad = sc * 0.92` keeps needle width 1.3-1.8 mm (real Picea abies).
        let axis = law(rx, rz);
        let forward = axis.y + 0.30 * f * f + (unit_f64(key_mix(k, 7, 8, 9)) - 0.5) * 0.22;
        let lateral = 1. - 0.14 * f + (unit_f64(key_mix(k, 10, 11, 12)) - 0.5) * 0.18;
        let free = Vec3::new(axis.x * lateral, forward, axis.z * lateral);
        let roll_j = (unit_f64(key_mix(k, 16, 17, 18)) - 0.5) * 0.45;
        let roll_up_0 = Vec3::new(roll_j.sin_fixed() * 0.35, 0.82, 0.55);
        // Apply appression before turning the blade toward its paired
        // direction so even a tightly braided shoot reaches that endpoint.
        let close = 1. - 0.78 * sa;
        let dir_0 = Vec3::new(free.x * close, free.y + 1.45 * sa, free.z * close);
        let (dir_0, roll_up_0) = if splay > 0. {
            let (out, up) = open_pitch(f).sin_cos_fixed();
            let spread = splay * (1. - sa);
            let open = Vec3::new(rx * out, up, rz * out);
            let roll = roll_up_0.lerp(Vec3::Y, splay);
            // Project in the open blade frame before closing. Otherwise
            // the axis crosses the roll reference and flips a fascicle.
            let roll = if sa > 0. {
                let free = free.lerp(open, splay).normalized();
                // A flattened or paired blade can depart from the free
                // axis. Ease in the projection before roll can cross it.
                roll - free * (free.dot(roll) * smoothstep(0., 0.1, sa))
            } else {
                roll
            };
            (dir_0 * (1. - spread) + open * spread, roll)
        } else {
            (dir_0, roll_up_0)
        };
        let sc = (1.02 - 0.20 * f * f) * (0.85 + 0.26 * unit_f64(key_mix(k, 13, 14, 15)));
        let sc = sc * grown(i);
        let (y_pos, dir_0, roll_up_0) = if opp > 0. {
            let pair = i / 2;
            // The second pair moves out from the first as it grows in.
            let gaps = 0.5 * count - 1.;
            let station = (pair as f64 / gaps.max(1.)).min(1.) * gaps.clamp(0., 1.);
            // The first pair sits across X at the flower seat. Jitter
            // belongs to a whole pair, so the two sides remain opposite.
            let j = unit_f64(key_mix(0x5041_4952, pair as u64, 0, 0)) - 0.5;
            let phi = (pair % 4) as f64 * std::f64::consts::FRAC_PI_2
                + (i % 2) as f64 * std::f64::consts::PI
                + if pair == 0 { 0. } else { 0.11 * j };
            let (s, c) = phi.sin_cos_fixed();
            let (out, up) = (open_pitch(station) + 0.06 * j).sin_cos_fixed();
            let mut paired = law(c, s);
            paired.y += 0.30 * station * station + 0.06 * j;
            let paired = Vec3::new(paired.x * close, paired.y + 1.45 * sa, paired.z * close);
            let spread = splay * (1. - sa);
            let paired = paired * (1. - spread) + Vec3::new(c * out, up, s * out) * spread;
            (
                y_pos + opp * (station * len - y_pos),
                dir_0.lerp(paired, opp),
                roll_up_0.lerp(Vec3::Y, opp),
            )
        } else {
            (y_pos, dir_0, roll_up_0)
        };
        let (dir, roll_up) = if sa == 0.0 && sf == 0.0 {
            (dir_0, roll_up_0)
        } else {
            // Two ranks, as on a coast redwood, a yew or a hemlock.
            let comb_side = if (i % 2) == 0 { 1.0 } else { -1.0 };
            let j_cx = (unit_f64(key_mix(k, 19, 20, 21)) - 0.5) * 0.14;
            let j_cy = (unit_f64(key_mix(k, 22, 23, 24)) - 0.5) * 0.12;
            let j_cz = (unit_f64(key_mix(k, 25, 26, 27)) - 0.5) * 0.08;
            let dir_comb = law(comb_side, 0.) + Vec3::new(j_cx, 0.28 * f + j_cy, j_cz);
            // Normalized twice, to the last bit as flat trees have always grown.
            let comb = dir_comb.normalized().normalized();
            (
                dir_0.normalized().lerp(comb, sf).normalized(),
                roll_up_0.lerp(Vec3::new(0.0, 0.06, 1.0), sf),
            )
        };
        Leaf {
            origin: Vec3::new(0., y_pos, 0.),
            dir,
            roll_up,
            size: sc,
        }
    };
    let mut stand = room(n_needles)?;
    stand.extend((0..n_needles).map(needle));
    let axis_length = stand.iter().fold(0_f64, |l, leaf| l.max(leaf.origin.y));
    let fan = FanLaw {
        canopy,
        buds: canopy.side_bud_break,
        appress: sa,
        flatten: spray_flatten,
        opposite: opp,
    };
    // Leaves that dwindle as others pair still count, so the branches keep
    // their pace.
    let kept = (spiral * share).max(count);
    let forking = |fan: &FanLaw| Forks::new(len, base_len, kept, open, fan);
    let forks = (sa > 0.).then(|| forking(&fan)).flatten();
    let forked = open * forks.as_ref().map_or(0., |f| smoothstep(0., 0.2, f.share));
    // The leaves of the bare shoot pass, by area, into those of the forked one:
    // each shrinks or grows where it stands. Only the lowest pair stays as it
    // is, for a species is measured by the first leaf.
    let mut own = stand.len();
    // The number of each new leaf on the shoot, and how many there are, as if
    // every bud were open: the levels between draw some leaves for all, and so
    // the same ones as the buds open.
    let (mut numbers, mut whole) = (Vec::new(), 0);
    if let Some(forks) = &forks {
        for leaf in stand.iter_mut().skip(2) {
            *leaf = leaf.sized(1. - forked);
        }
        stand.retain(|leaf| leaf.size > least);
        own = stand.len();
        reserve(&mut stand, forks.count(), "leaf spray")?;
        reserve(&mut numbers, forks.count(), "leaf spray")?;
        let every = FanLaw { buds: 1., ..fan };
        let mut first = [0; fork::BRANCHES];
        for (branch, leaf) in forking(&every).iter().flat_map(|f| f.leaves(&every)) {
            let there = usize::from(leaf.sized(forked).size > least);
            whole += there;
            first[branch + 1..].iter_mut().for_each(|n| *n += there);
        }
        for (branch, leaf) in forks.leaves(&fan) {
            let leaf = leaf.sized(forked);
            if leaf.size > least {
                stand.push(leaf);
                numbers.push(first[branch]);
                first[branch] += 1;
            }
        }
    }
    let n_needles = stand.len();
    // A cluster stands for three needles. The leaves of the forks, however
    // many, have about as many clusters as a needled shoot.
    let clusters = [(own, 3), (whole, (whole / 48).max(3))];
    let of_forks = numbers.iter().filter(|n| *n % clusters[1].1 == 0).count();
    let n_clusters = own.div_ceil(3) + of_forks;
    let stout = 0.92 + 0.14 * sa;
    let [of_needles, of_leaves] = clusters.map(|(n, by)| n as f64 / n.div_ceil(by).max(1) as f64);
    // By the blades alone: a notch lets the stalks grow in at every width.
    let widened = [
        (
            1.,
            needle_cluster(base, coarse_blade, fine_blade, of_needles),
        ),
        if n_needles > own {
            leaf_cluster(base, coarse_blade, fine_blade, of_leaves, stout * full)
        } else {
            (1., 1.)
        },
    ];
    // Every needle, the mid level's again, the sparse level's spikes, the far
    // level's quads and the cores: each store at its final size, so none grows
    // past its reserve.
    let core = cores();
    let drawn = n_base_v * (n_needles + n_clusters) + SPARSE.0 + FAR.0 + core.0;
    let mut positions = room(drawn)?;
    let mut indices = room(fine_indices.len() * n_needles + base.indices.len() + core.1)?;
    let mut coarse = room(coarse_indices.len() * n_needles + base.indices.len() + core.1)?;
    let mut coords = room(if has_coords { 2 * drawn } else { 0 })?;
    let mut mid_needles = Vec::with_capacity(n_clusters);
    for (i, leaf) in stand.iter().enumerate() {
        let &Leaf {
            origin: orig,
            dir,
            roll_up,
            size: sc_len,
        } = leaf;
        let sc_rad = sc_len * stout;
        leaves += sc_len * sc_rad;
        let v_off = positions.len() as u32;
        let first = [indices.len(), coarse.len()];
        let (use_fine, sc_rad) = if i == 0 {
            (&base.indices[..], sc_rad)
        } else {
            (fine_indices, sc_rad * full)
        };
        append_transformed_aniso(
            base,
            use_fine,
            orig,
            dir,
            roll_up,
            sc_len,
            sc_rad,
            &mut positions,
            &mut indices,
            &mut coords,
            has_coords,
        );
        if i != 0 {
            seat.place(&mut positions[v_off as usize..], orig);
        }
        let use_coarse = if i == 0 {
            &base.indices[..]
        } else {
            coarse_indices
        };
        for &idx in use_coarse {
            coarse.push(v_off + idx);
        }
        if i != 0 {
            seat.keep(&positions, &mut indices, first[0]);
            seat.keep(&positions, &mut coarse, first[1]);
        }
        let (k, set) = if i < own {
            (i, 0)
        } else {
            (numbers[i - own], 1)
        };
        if k % clusters[set].1 == 0 {
            mid_needles.push(ShootNeedle {
                origin: orig,
                dir,
                roll_up,
                scale: sc_len,
                rad_scale: sc_rad,
                cluster: widened[set],
            });
        }
    }
    let shoot = [fork::Branch::shoot(len)];
    let branches = forks.as_ref().map_or(&shoot[..], |f| &f.branches);
    for (k, branch) in branches.iter().enumerate().filter(|_| sa > 0.) {
        // Slimmer where it forks, its branches more so, and out as they open:
        // thick ones hide the scales and stall the levels between.
        let (full, out) = if k == 0 {
            (core_r * (1. - 0.5 * forked), 1.)
        } else {
            (0.25 * core_r, open)
        };
        let full = full * branch.grown;
        let coords = has_coords.then_some(&mut coords);
        let core = append_core(branch, full * out, full, &mut positions, coords);
        indices.extend_from_slice(&core);
        coarse.extend_from_slice(&core);
    }
    // The axis between the needles is no leaf.
    let mut anatomy = base.anatomy.clone();
    if let Some(a) = &mut anatomy {
        a.share.side *= leaves * base.surface() / slice_area(&positions, &indices);
        // However flat, it is one of many on a shoot.
        a.unit = FoliageUnit::Needle;
    }
    let (level_indices, levels) = build_conifer_levels(
        base,
        &seat,
        coarse_indices,
        fine_indices,
        &mid_needles,
        &coarse,
        &indices,
        &mut positions,
        &mut coords,
        has_coords,
    )?;
    Ok((
        Element {
            hinges: Vec::new(),
            section_roundness: base.section_roundness,
            positions,
            indices,
            coords,
            anatomy,
            level_indices,
            levels,
            stalk: 0.0,
        },
        axis_length,
    ))
}

/// Whether a simplified copy's base vertex reaches the shoot axis itself. A
/// simplified shaft has no peg triangles, so a simple element's does: its
/// one blade and the peg that blade stood on (`element::connector`'s ten
/// vertices), nothing more. A compound leaf's leaflets stand on their own
/// stalks and its rachis, which every level of it draws down to the twig,
/// and stay there.
fn stands_on_peg(base: &Element) -> bool {
    let simple = |a: &AnatomyGeometry| base.positions.len() == a.vertices.end + 10;
    base.anatomy.as_ref().is_some_and(simple)
}

/// Keep one side of the petiole, including both cap centres, at every
/// resolution. Give it its own vertices so the other three sides can
/// collapse together without pulling it off the blade or twig. A level
/// that still draws the petiole, as a compound leaf's does, keeps its own.
fn retain_petiole(base: &mut Element) {
    let Some(anatomy) = &base.anatomy else {
        return;
    };
    let start = anatomy.vertices.end;
    let strip = anatomy.indices.end..anatomy.indices.end + 12;
    // A fascicle retains the petiole before the leaf is copied.
    if base.indices[strip.start] as usize >= start + 10 {
        return;
    }
    let next = base.positions.len() as u32;
    for i in [0, 1, 4, 5, 8, 9] {
        base.positions.push(base.positions[start + i]);
        base.coords
            .extend_from_within(2 * (start + i)..2 * (start + i + 1));
    }
    for idx in &mut base.indices[strip.clone()] {
        let i = *idx - start as u32;
        *idx = next + (i / 4) * 2 + i % 4;
    }
    let old = std::mem::take(&mut base.level_indices);
    for level in &mut base.levels {
        let first = base.level_indices.len() as u32;
        if level.deviation == 0. {
            base.level_indices.extend_from_slice(&base.indices);
        } else {
            let kept = &old[level.indices.start as usize..level.indices.end as usize];
            base.level_indices.extend_from_slice(kept);
            let stalked = |v: &u32| (start..start + 10).contains(&(*v as usize));
            // A disjoint pinna proxy already includes its own petiole.
            if !kept.iter().any(stalked) && kept.iter().any(|&v| (v as usize) < start) {
                base.level_indices
                    .extend_from_slice(&base.indices[strip.clone()]);
            }
        }
        level.indices = first..base.level_indices.len() as u32;
    }
}

/// What a species' shoot draws, and how it stands on the twig. Needles and
/// scales share one mesh, each at its place along the shoot. A broad leaf is
/// a mesh of its own, and the shoot only says where its leaves sit.
pub(crate) fn build_composite_spray(
    mut base: Element,
    target_area: f64,
    traits: &Traits,
    element: &ElementParams,
    canopy: &CanopyParams,
    grouping_area: Option<f64>,
) -> Result<(Element, Shoot)> {
    if base.positions.is_empty() || traits.cauline_frac <= 0.0 {
        return Ok((base, Shoot::default()));
    }
    let base_area = grouping_area.unwrap_or_else(|| element_optical_area(&base));
    let ratio = target_area / base_area;
    if element.uses_frond(ratio) {
        let (drawn, length) = build_conifer_frond(
            &base,
            needle_density(ratio),
            (
                whole_axis(traits, element, ratio),
                cut(shoot_share(traits, element, ratio)) * by_shoot(canopy),
            ),
            element.active_appression(),
            canopy,
        )?;
        return Ok((drawn, Shoot::mesh(length)));
    }
    retain_petiole(&mut base);
    Ok((base, broad::shoot(traits, element, ratio, canopy)))
}

/// Keep each blade's connector in every level before tiling the shared leaf.
pub(crate) fn fascicle(mut base: Element, flush: f64, seed: u32) -> Result<Element> {
    retain_petiole(&mut base);
    let blades = crate::pipeline::foliage::fascicle::blades(flush, &mut crate::rng::Rng::new(seed));
    copies(base, 4, &mut |i| match i {
        0 => (Vec3::Y, 1.),
        _ => blades[i - 1],
    })
}

fn copies(base: Element, k: usize, at: &mut dyn FnMut(usize) -> (Vec3, f64)) -> Result<Element> {
    let n_base_v = base.positions.len();
    let has_coords = base.coords.len() == 2 * n_base_v;
    let mut positions = room(n_base_v * k)?;
    let mut indices = room(base.indices.len() * k)?;
    let mut coords = room(if has_coords { 2 * n_base_v * k } else { 0 })?;
    let mut max_sc = 0.0_f64;
    for i in 0..k {
        let (dir, sc) = at(i);
        if sc > max_sc {
            max_sc = sc;
        }
        append_transformed_aniso(
            &base,
            &base.indices,
            Vec3::ZERO,
            dir,
            Vec3::new(0.0, 0.0, 1.0),
            sc,
            sc,
            &mut positions,
            &mut indices,
            &mut coords,
            has_coords,
        );
    }
    // Replicate every simplification level of `base` across all `k` copies,
    // scaling each level's geometric deviation by `max_sc` so `select.wgsl`
    // steps down smoothly at < 0.5 px screen error and shadow casters use the
    // coarsest level instead of the full-resolution mesh.
    let mut level_indices = Vec::new();
    let mut levels = Vec::new();
    if !base.levels.is_empty() && !base.level_indices.is_empty() {
        level_indices = room(base.level_indices.len() * k)?;
        levels.reserve(base.levels.len());
        for lvl in &base.levels {
            let (s, e) = (lvl.indices.start as usize, lvl.indices.end as usize);
            if e > base.level_indices.len() || s >= e {
                continue;
            }
            let out_start = level_indices.len() as u32;
            for i in 0..k {
                let v_off = (i * n_base_v) as u32;
                for &idx in &base.level_indices[s..e] {
                    level_indices.push(v_off + idx);
                }
            }
            levels.push(Level {
                indices: out_start..level_indices.len() as u32,
                deviation: lvl.deviation * max_sc,
            });
        }
    }
    if levels.is_empty() {
        level_indices = indices.clone();
        levels.push(Level {
            indices: 0..indices.len() as u32,
            deviation: 0.0,
        });
    }
    Ok(Element {
        hinges: Vec::new(),
        section_roundness: base.section_roundness,
        positions,
        indices,
        coords,
        anatomy: base.anatomy.clone(),
        level_indices,
        levels,
        stalk: 0.0,
    })
}

#[cfg(test)]
mod bud_tests;
#[cfg(test)]
mod decussate_tests;
#[cfg(test)]
mod seat_tests;
#[cfg(test)]
mod share_tests;
