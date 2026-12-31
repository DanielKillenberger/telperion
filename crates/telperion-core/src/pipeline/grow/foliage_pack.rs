//! Places the leaf a crown carries: how many shoots stand on which twig, and
//! how large, is each limb's own (`limb`); where on the twig and turned which
//! way is here. The supernatural scale enlarges shoots and adds none.

use super::rng::V3;
#[cfg(feature = "geometry")]
use super::rng::{add, any_perp, cross, key_mix, scale, unit_f64, unit_or};
#[cfg(feature = "geometry")]
use super::spray::{element_optical_area, Shoot};
use super::traits::Traits;
#[cfg(feature = "geometry")]
use crate::math::{Transcendental, Vec3};
#[cfg(feature = "geometry")]
use crate::pipeline::foliage::{CanopyParams, Element, Instances, Reference};
#[cfg(feature = "geometry")]
use crate::{Error, Result};

#[cfg(feature = "geometry")]
mod leaf;
#[cfg(feature = "geometry")]
mod limb;
#[cfg(feature = "geometry")]
mod seat;

const TAG_LEAF: u64 = 0x4C45_4146;
/// The turn between shoots that share a stretch of twig: the golden angle.
#[cfg(feature = "geometry")]
const TURN: f64 = 2.399_963_229_728_653;

/// Placement follows the grouping ratio of the undivided blade, even when
/// a fascicle or divided leaf changes the area of the drawn element.
#[derive(Clone, Copy)]
pub(crate) struct SprayAxis {
    #[cfg(feature = "geometry")]
    pub shoot: Shoot,
    pub tile_share: f64,
    /// The share of a whole shoot the species' twigs have room for, and so
    /// of the modelled leaf area they carry: short twigs have fewer leaves,
    /// never smaller ones.
    pub share: f64,
    /// What a drawn leaf or needle shoot covers of its own leaf. The grower
    /// counts leaf by what it covers, so where leaves lie over one another
    /// more of them are drawn.
    pub cover: f64,
}

impl Default for SprayAxis {
    fn default() -> Self {
        Self {
            #[cfg(feature = "geometry")]
            shoot: Shoot::default(),
            tile_share: 0.,
            share: 1.,
            cover: 1.,
        }
    }
}

#[cfg(feature = "geometry")]
impl SprayAxis {
    pub(crate) fn new(
        shoot: Shoot,
        ratio: f64,
        opposite: f64,
        element: &crate::pipeline::foliage::ElementParams,
        traits: &Traits,
    ) -> Self {
        let tile_share = if shoot.length > 0. && element.uses_frond(ratio) {
            opposite.clamp(0., 1.) * ((ratio - 7.5) / 4.5).clamp(0., 1.)
        } else {
            0.
        };
        Self {
            shoot,
            tile_share,
            share: super::spray::shoot_share(traits, element, ratio),
            cover: 1.,
        }
    }
}

impl SprayAxis {
    /// How many placements stand for one shoot: one a leaf where each has a
    /// seat of its own.
    pub(crate) fn mates(&self) -> usize {
        #[cfg(feature = "geometry")]
        return self.shoot.seats().count().max(1);
        #[cfg(not(feature = "geometry"))]
        1
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CarriedSpan {
    /// Relative retention of the final lateral pair, independent of
    /// basal leaf persistence. The field estimates area per internode.
    pub pair_retention: f32,
    /// Distal node of a realized shoot. Its parent is the proximal end.
    pub node: u32,
    pub weight: f64,
}

impl CarriedSpan {
    pub fn endpoints(&self, tree: &crate::tree::Tree) -> [crate::math::Vec3; 2] {
        let tip = &tree.nodes[self.node as usize];
        [
            tree.nodes[tip.parent.unwrap() as usize].position,
            tip.position,
        ]
    }
}

/// A length of twig that bore leaf before a cut of this year met its limb.
#[derive(Debug, Clone, PartialEq)]
pub struct Length {
    /// Which of the bearer's spans is what stands of it, and what share of its
    /// `wood` that is, in grown metres. Where it is gone, the span the saw went
    /// through right before it, or none.
    pub span: Option<u32>,
    pub stands: f64,
    pub wood: f64,
    /// Where on that span it began and ended, as shares of it: a cut took the
    /// rest, and may have set a joint of the limb elsewhere.
    pub along: [f64; 2],
    pub weight: f64,
    pub pair_retention: f32,
}

/// A limb's lengths of twig as they were before the cut, those on its twigs
/// first. Its leaves had unfolded on them.
#[derive(Debug, Clone, PartialEq)]
pub struct Whole {
    pub lengths: Vec<Length>,
    pub twigs: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CarriedBearer {
    pub seg_key: u64,
    pub node_idx: usize,
    pub pa: f64,
    pub eff_leaf: f64,
    /// The light that leaf grew in, from 0 to 1: that of its summer, whatever
    /// the day, or leaves would come and go as others unfold.
    pub light: f64,
    pub sd: V3,
    pub spans: Vec<CarriedSpan>,
    /// What bore `eff_leaf`, where a cut of this year took some of it.
    pub whole: Option<Whole>,
}

impl CarriedBearer {
    pub(crate) fn whole(&self) -> Option<&Whole> {
        self.whole.as_ref().filter(|_| super::CUTS)
    }
}

/// Carried cauline crown prepared by Stage 2 for Stage 4 optical foliage packing.
#[derive(Debug, Clone, PartialEq)]
pub struct CarriedCrown {
    pub traits: Traits,
    pub bearers: Vec<CarriedBearer>,
    pub total_leaf: f64,
    pub scale: f64,
    /// Fraction of leaves retained at the current within-year clock (`1.0` at full leaf).
    pub season_leaf_keep: f64,
    pub senescence: f32,
    /// Relative blade/needle scale during spring leaf expansion (`1.0` at full leaf).
    pub season_leaf_scale: f64,
}

#[cfg(feature = "geometry")]
#[inline]
fn to_yup(p: V3) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

/// The key of leaf `i` of the shoot with key `shoot`; the first takes the
/// shoot's own.
#[cfg(feature = "geometry")]
fn leaf_key(shoot: u64, i: usize) -> u64 {
    match i {
        0 => shoot,
        _ => key_mix(shoot, TAG_LEAF, i as u64, 1),
    }
}

/// Pack all carried cauline sprays into `Instances` quantized over `reference`.
/// When `owners` is `Some`, records each instance's bearing `Tree` node index
/// in exact lockstep (fallibly pre-reserved; zero cost when `None`); `laid`
/// likewise takes where each was laid before it was stored.
/// Below a `prefix` of one, each spray the full crown draws is kept by its own
/// key with that chance, at its full-crown size and seat, and
/// `Instances::source_prefix` is the share kept (`Detail`, R1).
#[cfg(feature = "geometry")]
#[allow(clippy::too_many_arguments)]
pub fn place_carried_sprays(
    tree: &crate::tree::Tree,
    crown: &CarriedCrown,
    element: &Element,
    SprayAxis {
        shoot,
        tile_share,
        share,
        cover,
    }: SprayAxis,
    (canopy, height): (&CanopyParams, f64),
    reference: Reference,
    prefix: f64,
    owners: Option<&mut Vec<u32>>,
    mut coverage: Option<&mut [f32]>,
    axils: Option<&mut Vec<crate::pipeline::foliage::Axil>>,
    keys: Option<&mut Vec<u64>>,
    laid: Option<&mut Vec<[f32; 3]>>,
) -> Result<Instances> {
    let axis_length = shoot.length;
    let spray_flatten = canopy.spray_flatten;
    let zone = canopy.basal_shedding * height;
    if crown.bearers.is_empty() || crown.total_leaf <= 0.0 {
        return Ok(Instances::new(reference));
    }
    // A broad shoot draws its leaf once a seat, each at its own size.
    let leaves = shoot.seats().count().max(1);
    let area = match shoot.seats().map(|s| s.size * s.size).sum::<f64>() {
        0. => 1.,
        seats => seats,
    };
    let raw_elem_area = element_optical_area(element) * cover * area / share;
    let elem_area = if raw_elem_area > 1e-6 {
        raw_elem_area
    } else {
        1e-6
    };
    let round = element.section_roundness.clamp(0., 1.);
    let tile = round + tile_share * (1. - round);
    let mut elem_y_max = element.reach();
    let blade = elem_y_max;
    for seat in shoot.seats() {
        elem_y_max = elem_y_max.max(seat.along * axis_length + seat.size * blade);
    }
    // Terminal tips can overhang the end of a short internode. Reserve
    // space up to its nominal length, always fitting every actual base.
    elem_y_max = elem_y_max
        .min(super::spray::shootlet_spacing(&crown.traits))
        .max(axis_length);
    let sc_unit = if crown.scale > 1e-6 { crown.scale } else { 1.0 };
    let sv = canopy.size_variation.clamp(0.0, 0.9);
    // The scale enlarges each spray, never the number of them.
    let law = limb::Law {
        tree,
        unit: sc_unit,
        one: elem_area,
        axis: axis_length,
        tile,
        vary: sv,
        pair: canopy.opposite_leaves.clamp(0., 1.),
    };
    let count = |part: std::ops::Range<usize>| {
        let (mut pieces, mut counts) = (Vec::new(), Vec::new());
        crate::memory::reserve(&mut counts, part.len(), "foliage limbs")?;
        let limbs = crown.bearers[part].iter();
        counts.extend(limbs.map(|b| limb::seats(law.set_out(b, &mut pieces).0).0));
        Ok(counts)
    };
    // A needle stands along its shoot, a leaf at a joint of it. How the wood
    // thins hangs on where they were set.
    let limbs = crown.bearers.len();
    let share = if coverage.is_some() { 0. } else { 1. - tile };
    let hand = seat::hand(crown.traits.phyllotaxis_rad);
    let joints = || seat::Seats::of(tree, share, hand);
    let (joints, counts) = leaf::beside(limbs, joints, || leaf::counted(limbs, count));
    let (joints, counts) = (joints?, counts?);
    let budget = counts.iter().fold(0_usize, |n, &c| n.saturating_add(c));
    if budget.saturating_mul(leaves) > canopy.max_instances {
        return Err(Error::ResourceLimit("foliage instance budget"));
    }
    let traits = &crown.traits;
    let retained = (traits.leaf_years - 1.).clamp(0., 1.);
    let mixed = retained > 0.
        && retained < 1.
        && (crown.season_leaf_keep < 1. || crown.season_leaf_scale < 1.);
    // A thinned slot still counts toward the source prefix if it survives.
    let resolve_cohort = mixed || crown.senescence > 0.;
    // Resolve older leaves at their mature size. The packed rotation below
    // identifies the same cohort in winter as at the end of autumn.
    let expansion = if mixed { 1. } else { crown.season_leaf_scale };
    let light_bias = (0.35 + 0.55 * traits.fine_seek()).clamp(0.0, 0.95);
    let opp = law.pair;

    let thinning = prefix < 1.0;
    let full_inst = counts.iter().sum::<usize>() * leaves;
    let total_inst = if coverage.is_some() {
        0
    } else if thinning {
        ((full_inst as f64) * prefix * 1.05).ceil() as usize + 16
    } else {
        full_inst
    };
    let scatter_norm = (canopy.scatter / 90.0).clamp(0.0, 1.0);
    let scatter_rad = scatter_norm * std::f64::consts::FRAC_PI_2;
    let has_sky = tree.has_sky_visibility();
    let budding = axils.is_some();
    let empty = |leaves: usize| {
        let cohort = resolve_cohort.then_some(leaf::Cohort {
            mixed,
            retained,
            keep: crown.season_leaf_keep,
            scale: crown.season_leaf_scale,
            senescence: crown.senescence,
        });
        let stores = (has_sky, owners.is_some(), keys.is_some(), laid.is_some());
        let mut placed = leaf::Placed::new(reference, leaves, stores, cohort)?;
        placed.axils = budding.then(Vec::new);
        Ok::<_, Error>(placed)
    };
    // One bearer's leaves, whatever the others hold.
    let bearer = |bi: usize,
                  placed: &mut leaf::Placed,
                  pieces: &mut Vec<limb::Piece>,
                  mut coverage: Option<&mut [f32]>|
     -> Result<()> {
        let b = &crown.bearers[bi];
        let (borne, size) = law.set_out(b, pieces);
        let (use_inst, last) = limb::seats(borne);
        let base_p_eff = traits.fine_planarity(b.pa).clamp(0.0, 1.0);
        let p_eff = if spray_flatten == 0.0 {
            base_p_eff
        } else {
            base_p_eff + spray_flatten * (1.0 - base_p_eff)
        };
        let rows = &mut seat::Rows::on(b.spans.iter().map(|s| s.node));
        let phi_bearer = if opp > 0.0 {
            unit_f64(key_mix(b.seg_key, TAG_LEAF, 777, 0)) * std::f64::consts::TAU
        } else {
            0.0
        };

        for slot in 0..use_inst {
            let k = key_mix(b.seg_key, TAG_LEAF, slot as u64, 0);
            // A bud can open before its leaf or keep fruit after leaf fall.
            let shed = !mixed
                && crown.season_leaf_keep < 1.0
                && unit_f64(key_mix(k, 21, 22, 23)) >= crown.season_leaf_keep;
            if shed && !budding && !joints.joined() {
                continue;
            }
            // A share keeps the leaves of a shoot one by one: kept or dropped
            // together they would crowd more than the full crown's do.
            let kept =
                |i: usize| !thinning || unit_f64(key_mix(leaf_key(k, i), 53, 59, 61)) < prefix;
            let omit = shed || !(0..leaves).any(kept);
            // At joints it still holds its place, so that no other leaf moves
            // when it falls or is left out.
            let absent = (shed || omit && !resolve_cohort) && !budding;
            let passed = absent && !joints.joined();
            let early = thinning
                && tile <= 0.0
                && zone == 0.
                && canopy.cauline >= 1.
                && b.whole().is_none();
            if early {
                placed.full += leaves * usize::from(!shed);
                if passed {
                    continue;
                }
            }
            let j = law.stray(k);
            // The share of its leaf that the limb's last shoot has grown.
            let grown = if slot + 1 == use_inst { last } else { 1. };
            let pair_idx = slot / 2;
            let pair_mem = slot & 1;
            let target_w = law.station(slot, borne);
            let sp_idx = limb::under(pieces, target_w);
            let piece = pieces[sp_idx];
            let Some(sp) = piece.span.map(|at| &b.spans[at]) else {
                continue;
            };
            if !crate::pipeline::foliage::plan::bears(tree, canopy, sp.node) {
                continue;
            }
            let u_f = unit_f64(k);
            let f_broad_raw = 0.12 + 0.88 * (1.0 - (1.0 - u_f).powf_fixed(1.15));
            // What stood past the saw may have borne a leaf at a joint before it.
            if piece.stands == 0. && !joints.joined() {
                continue;
            }
            let [mut start, mut end] = sp.endpoints(tree);
            if piece.along != [0., 1.] {
                [start, end] = piece.along.map(|share| start.lerp(end, share));
            }
            // A leaf past the cut fell with the wood that bore it.
            let gone = piece.stands == 0.;
            let left = piece.stands * piece.wood;
            let beyond = |at: Vec3| gone || piece.stands < 1. && at.distance(start) > left;
            let span_world = piece.wood;
            // A shoot the saw went through counts by the leaves that stand.
            let sawn = piece.stands < 1.;
            if zone == 0. && !early && !sawn {
                placed.full += leaves * usize::from(!shed);
            }
            if zone == 0. && passed && !sawn {
                continue;
            }
            let strat = ((target_w - piece.from) / (piece.to - piece.from).max(1e-9)).clamp(0., 1.);
            let f_broad = if opp > 0.0 {
                let f_opp = if axis_length > 0.0 {
                    // Each composite already carries opposite pairs along its
                    // own axis. Spread those axes over the whole bearing span.
                    strat
                } else {
                    0.14 + 0.85 * strat
                };
                f_broad_raw + opp * (f_opp - f_broad_raw)
            } else {
                f_broad_raw
            };
            let unit = grown.sqrt() * sc_unit;
            let sized = (size * limb::shade(b.light) * j).min(piece.hold) * unit;
            let sky = |at: Vec3| match has_sky {
                true => tree.sample_sky_visibility(at),
                false => 1.,
            };
            let side_sgn = if (slot & 1) == 0 { 1.0 } else { -1.0 };
            // How far a shoot is turned about the twig from the one before
            // it: by degree as they come to stand on the same stretch. A flat
            // spray narrows the same turns to the angle its shoots bank by, so
            // no two of them meet on the way.
            let (mut turn, mut bank) = (0., round * side_sgn);
            // Where shoots fill one stretch of twig side by side, each stands a
            // part of a leaf's gap on from the others, by degree, so no two
            // leaves have one place. The first keeps the leaf at the twig's end.
            let mut on = (0., 0.);
            // A spray's support is the distance from its first to last peg.
            let (p, mut sc, sky_vis) = if axis_length > 0.0 {
                let full = sized;
                let (nth, slots) = (slot.saturating_sub(piece.first), piece.last - piece.first);
                // A shoot still growing makes room for itself by degree.
                let new = if piece.last == use_inst { last } else { 1. };
                let rows = (slots as f64 - 1. + new) * full * axis_length / span_world;
                let crowd = (rows - 1.).clamp(0., 1.);
                // The golden angle, taken the other way round the twig.
                let about = (nth as f64 * (1. - TURN / std::f64::consts::TAU)).fract();
                turn = -about * std::f64::consts::TAU * crowd * round * (1. - spray_flatten);
                bank += crowd * (1. - 2. * about - bank);
                on = (crowd / leaves as f64, 1. - about);
                let sc = full * expansion;
                // The final slot ends at the last peg.
                let along = match slots {
                    0 | 1 => 1.,
                    _ => {
                        let among = |rest: usize| (nth as f64 / rest.max(1) as f64).min(1.);
                        let before = if slots == 2 { 1. } else { among(slots - 2) };
                        before + new * (among(slots - 1) - before)
                    }
                };
                let room = 1.0 - sc * axis_length / span_world;
                let p = start.lerp(end, room * (f_broad * (1.0 - tile) + along * tile));
                (p, sc, sky(p))
            } else {
                let sc = sized * expansion;
                // The two leaves of a pair stand across from each other, however
                // much larger one is.
                let even = (size * limb::shade(b.light)).min(piece.hold) * sc_unit * expansion;
                let reach = elem_y_max * (sc + opp * (even - sc));
                let room = (1.0 - reach / span_world).max(0.);
                let p = start.lerp(end, f_broad * (1.0 - tile) + room * strat * tile);
                (p, sc, sky(p))
            };
            let mut tuft = 0.;
            let mut p = p;
            if canopy.apical_tuft > 0. && span_world > 0. {
                // A composite's last peg stays on the axis as it contracts.
                let reach = sc * axis_length;
                tuft = crate::pipeline::foliage::shoot::tuft(
                    tree,
                    sp.node as usize,
                    canopy.apical_tuft,
                    (p.distance(start) + reach) / span_world,
                );
                sc *= 1. - 0.55 * tuft;
                p = p.lerp(end, tuft * 0.55);
            }
            let along = |seat: f64| seat + on.0 * (on.1 - seat);
            // Leaves in two ranks keep them.
            let free = 1. - p_eff;
            let (mut about, mut node) = (0., sp.node);
            // What a shaded crown sheds hangs on the height it was set at.
            let height = p.y;
            let single = shoot.seats().next().is_none();
            if single {
                let Some(seat) = joints.seat(rows, sp.node, p, true) else {
                    continue;
                };
                if leaves == 1 && !seat.joint && beyond(p) {
                    continue;
                }
                (p, about, node) = (seat.at, seat.turn, seat.node);
            }
            // The leaves of a shoot are counted one by one where some may be gone.
            let one_by_one = (zone > 0. || sawn) && coverage.is_none();
            let counted = usize::from(one_by_one && !shed);
            if zone > 0. {
                let basal = crate::pipeline::foliage::shoot::basal(
                    zone,
                    height,
                    b.seg_key as u32,
                    slot as u32,
                );
                if basal == 0. {
                    continue;
                }
                sc *= basal;
            }
            if single {
                placed.full += leaves * counted;
            }
            if absent && (single && !joints.joined() || coverage.is_some()) {
                continue;
            }
            // Farthest retained peg, as a fraction of its bearing chord.
            // Stop here during preflight, before building any instance.
            if let Some(reach) = &mut coverage {
                if sc > 0. && span_world > 0. {
                    let last = (p.distance(start) + sc * axis_length) / span_world;
                    let last = (last / piece.stands).min(last.max(1.));
                    let at = &mut reach[sp.node as usize];
                    *at = at.max(last as f32);
                }
                continue;
            }
            let axis = (end - start).normalized();
            let d_tw = [axis.x, -axis.z, axis.y];
            let flank = unit_or(cross([0.0, 0.0, 1.0], d_tw), unit_or(any_perp(d_tw), b.sd));
            let up_perp = unit_or(cross(d_tw, flank), [0.0, 0.0, 1.0]);

            let u_phi = unit_f64(key_mix(k, 1, 2, 3));
            let (s_phi, c_phi) =
                ((u_phi - 0.5) * std::f64::consts::PI * (2.0 - light_bias)).sin_cos_fixed();
            let rad_v = unit_or(add(scale(flank, s_phi), scale(up_perp, c_phi)), up_perp);

            let rad_dec = if opp > 0.0 {
                let phi_dec = if axis_length > 0.0 {
                    phi_bearer + (slot as f64) * std::f64::consts::FRAC_PI_2
                } else {
                    phi_bearer
                        + (pair_idx as f64) * std::f64::consts::FRAC_PI_2
                        + (pair_mem as f64) * std::f64::consts::PI
                };
                let (s_dec, c_dec) = phi_dec.sin_cos_fixed();
                unit_or(add(scale(flank, s_dec), scale(up_perp, c_dec)), up_perp)
            } else {
                up_perp
            };
            let (tangent, normal) = (axis, to_yup(up_perp));
            let sky_vis = has_sky.then_some(sky_vis);
            if axis_length <= 0.0 {
                // A lone leaf alternates across a flat spray, and stands on
                // the side of the wood that its light reaches on a round one.
                let rank = scale(flank, side_sgn);
                let alone = unit_or(add(scale(rad_v, 1.0 - p_eff), scale(rank, p_eff)), rank);
                let side = unit_or(add(scale(alone, 1.0 - opp), scale(rad_dec, opp)), rad_dec);
                let twig = leaf::Twig {
                    tangent,
                    normal,
                    tuft,
                };
                let side = seat::about(to_yup(side), tangent, about * free);
                let frame = twig.leaf(p, side, k, canopy);
                if let Some(buds) = &mut placed.axils {
                    let [_, y, z] = frame;
                    crate::pipeline::foliage::axil(tree, buds, node, k, p, z, y, (grown, 0.))?;
                }
                if !absent && (!omit || resolve_cohort) {
                    placed.put(p, frame, sc, k, node, sky_vis, (shed, omit));
                }
                continue;
            }

            // The shoot turns about the twig, so its leaves reach the light
            // and every petiole stays on the wood.
            let roll = (1.0 - round) * ((1.0 - p_eff) + p_eff * 0.55 * scatter_norm);
            let up_alt = add(scale([0.0, 0.0, 1.0], 1.0 - roll), scale(rad_v, roll));
            let up_blend = opp * (1.0 - round);
            let up = add(scale(up_alt, 1.0 - up_blend), scale(rad_dec, up_blend));
            let x_base = to_yup(unit_or(cross(d_tw, up), flank));
            let z_base = x_base.cross(tangent);
            let damp = (1.0 - round) * (1.0 - 0.5 * spray_flatten);
            let organic_roll = (unit_f64(key_mix(k, 41, 43, 47)) - 0.5) * 2.0 * scatter_rad * damp;
            // Round shoots of a flat spray bank alternately, as shingles do.
            let bank_theta = 0.32 * bank * spray_flatten;
            let (sb, cb) = (organic_roll + bank_theta + turn).sin_cos_fixed();
            let (x_ax, z_ax) = (x_base * cb + z_base * sb, z_base * cb - x_base * sb);
            if let Some(buds) = &mut placed.axils {
                // A shoot carries its first leaf pair across local X.
                let first = shoot.seats().next().map_or(0., |s| along(s.along));
                let own = p + tangent * (first * axis_length * sc);
                let seat = joints.seat(rows, sp.node, own, false);
                if let Some(seat) = seat.filter(|seat| seat.joint || !beyond(own)) {
                    let (node, at) = (seat.node, seat.at);
                    crate::pipeline::foliage::axil(
                        tree,
                        buds,
                        node,
                        k,
                        at,
                        z_ax,
                        x_ax,
                        (grown, opp),
                    )?;
                }
            }
            let hidden = absent || omit && !resolve_cohort;
            if hidden && (single || counted == 0 && !joints.joined()) {
                continue;
            }
            if leaves == 1 && single {
                let frame = [x_ax, tangent, z_ax];
                placed.put(p, frame, sc, k, sp.node, sky_vis, (shed, omit));
                continue;
            }
            let twig = leaf::Twig {
                tangent,
                normal,
                tuft,
            };
            for (i, seat) in shoot.seats().enumerate() {
                let own = p + tangent * (along(seat.along) * axis_length * sc);
                let side = x_ax * seat.side.x + tangent * seat.side.y + z_ax * seat.side.z;
                let omit = shed || !kept(i);
                let Some(stood) = joints.seat(rows, sp.node, own, true) else {
                    continue;
                };
                if !stood.joint && beyond(own) {
                    continue;
                }
                placed.full += counted;
                if absent || omit && !resolve_cohort {
                    continue;
                }
                let seat::Seat { node, at, turn, .. } = stood;
                let key = leaf_key(k, i);
                let side = seat::about(side, tangent, turn * free);
                let frame = twig.leaf(at, side, key, canopy);
                let size = sc * seat.size;
                placed.put(at, frame, size, key, node, sky_vis, (shed, omit));
            }
        }
        Ok(())
    };
    let placed = if coverage.is_some() {
        let mut placed = empty(total_inst)?;
        let mut scratch = Vec::new();
        for bi in 0..limbs {
            bearer(bi, &mut placed, &mut scratch, coverage.as_deref_mut())?;
        }
        placed
    } else {
        leaf::in_parts(&counts, full_inst, |part| {
            let own = counts[part.clone()].iter().sum::<usize>() * leaves;
            let own = (own as f64 * prefix.min(1.) * 1.05).ceil() as usize + 16;
            let mut placed = empty(own.min(total_inst))?;
            let mut scratch = Vec::new();
            for bi in part {
                bearer(bi, &mut placed, &mut scratch, None)?;
            }
            Ok(placed)
        })?
    };
    let full = placed.full;
    let wants = (owners, keys, laid);
    if let (Some(to), Some(own)) = (axils, placed.axils) {
        *to = own;
    }
    if let (Some(to), Some(own)) = (wants.0, placed.owners) {
        *to = own;
    }
    if let (Some(to), Some(own)) = (wants.1, placed.keys) {
        *to = own;
    }
    if let (Some(to), Some(own)) = (wants.2, placed.laid) {
        *to = own;
    }
    let mut instances = placed.instances;
    if thinning {
        let kept = instances.len() as f32 / full.max(1) as f32;
        instances.source_prefix = kept.clamp(1e-4, 1.0);
    }
    Ok(instances)
}

#[cfg(all(test, feature = "geometry"))]
mod borne_tests;
#[cfg(all(test, feature = "geometry"))]
mod organic_tests;
#[cfg(all(test, feature = "geometry"))]
mod pose_tests;
#[cfg(all(test, feature = "geometry"))]
mod tiling_tests;
#[cfg(all(test, feature = "geometry"))]
mod turn_tests;
