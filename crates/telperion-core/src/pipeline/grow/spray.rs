//! Generalized real-scale composite foliage spray builder (`fn-384`).
//! Tiles needles and scales (`ratio > 7.5`) into a 3D conifer frond, and groups
//! broadleaf blades (`k = round(ratio)` in `1..=5`) at `traits.phyllotaxis_rad`
//! flattened by inherited fine-shoot planarity so foliage renders at near-1x botanical scale,
//! one instance per composite shootlet. Zero species branches.

use super::rng::{key_mix, unit_f64};
use super::spray_lod::{build_conifer_levels, ShootNeedle, FAR};
use super::spray_sparse::SPARSE;
use super::traits::Traits;
use crate::math::{Transcendental, Vec3};
use crate::memory::reserve;
use crate::pipeline::foliage::{AnatomyGeometry, Element, ElementParams, Level};
use crate::Result;

/// The optical area one composite twiglet or shootlet groups, in square metres
/// at a scale of one (75 cm²). A grouping scale for the spray builder and the
/// leaf plan, not a ceiling on how many a tree carries.
pub(crate) const SHOOTLET_TARGET_AREA: f64 = 0.0075;

/// Compute one-sided optical area of a foliage element mesh.
pub fn element_optical_area(element: &Element) -> f64 {
    let mut tri_area = 0.0_f64;
    for tri in element.indices.chunks_exact(3) {
        let (p0, p1, p2) = (
            element.positions[tri[0] as usize],
            element.positions[tri[1] as usize],
            element.positions[tri[2] as usize],
        );
        let (ax, ay, az) = (p1.x - p0.x, p1.y - p0.y, p1.z - p0.z);
        let (bx, by, bz) = (p2.x - p0.x, p2.y - p0.y, p2.z - p0.z);
        let (cx, cy, cz) = (ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx);
        tri_area += 0.5 * (cx * cx + cy * cy + cz * cz).sqrt();
    }
    // Optical area includes partially covered pixels at crown scale.
    // Estimate the missing share of the carrier from the rounded sinuses,
    // the spaces between rays and the mean cut of a triangular tooth.
    if let Some(a) = &element.anatomy {
        let [_, _, _, count, depth, fan, teeth, frequency] = a.outline.map(f64::from);
        let axial = 0.22 * depth * count.min(1.);
        let cut = axial + fan * (0.24 - axial) + 0.0575 * teeth * frequency.min(1.);
        tri_area *= 1. - cut * (1. - 2. * element.section_roundness).max(0.);
    }
    let round_div = 1.0 + (std::f64::consts::PI - 1.0) * element.section_roundness;
    (tri_area / round_div).max(1e-6)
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

/// How many leaves one broad shoot groups, from its area over a leaf's.
fn grouped_leaves(ratio: f64) -> usize {
    ratio.round().clamp(1.0, 5.0) as usize
}

/// A leaf every 32 mm of axis, closer where the shoot's internodes leave
/// less straight wood under it.
fn broad_axis(traits: &Traits, k: usize) -> f64 {
    (0.032 * k as f64).min(super::twig_steer::spray_run(traits))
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

/// Static hierarchical definition of one shootlet segment in the 2D feathery
/// braided conifer frond (1 central rachis + 6 alternating primary pinnae +
/// 4 forked secondary sub-pinnae). Every child attaches strictly onto its
/// parent's realized curve so zero detached fragments occur at any scale.
#[derive(Clone, Copy)]
struct FanSegmentDef {
    parent: Option<usize>,
    attach_u: f64,
    angle_rad: f64,
    curve_rad: f64,
    len_frac: f64,
}

fn fan_defs() -> [FanSegmentDef; 11] {
    [
        // 0: Main central rachis
        FanSegmentDef {
            parent: None,
            attach_u: 0.0,
            angle_rad: 0.0,
            curve_rad: 0.0,
            len_frac: 1.00,
        },
        // 1..=6: Alternating primary lateral pinnae (deltoid-ovate cedar fan)
        FanSegmentDef {
            parent: Some(0),
            attach_u: 0.10,
            angle_rad: 0.78,
            curve_rad: -0.18,
            len_frac: 0.56,
        },
        FanSegmentDef {
            parent: Some(0),
            attach_u: 0.16,
            angle_rad: -0.78,
            curve_rad: 0.18,
            len_frac: 0.56,
        },
        FanSegmentDef {
            parent: Some(0),
            attach_u: 0.34,
            angle_rad: 0.70,
            curve_rad: -0.16,
            len_frac: 0.48,
        },
        FanSegmentDef {
            parent: Some(0),
            attach_u: 0.40,
            angle_rad: -0.70,
            curve_rad: 0.16,
            len_frac: 0.48,
        },
        FanSegmentDef {
            parent: Some(0),
            attach_u: 0.60,
            angle_rad: 0.54,
            curve_rad: -0.14,
            len_frac: 0.32,
        },
        FanSegmentDef {
            parent: Some(0),
            attach_u: 0.66,
            angle_rad: -0.54,
            curve_rad: 0.14,
            len_frac: 0.32,
        },
        // 7..=10: Forked secondary sub-pinnae off the 4 lower primary pinnae
        FanSegmentDef {
            parent: Some(1),
            attach_u: 0.38,
            angle_rad: 0.34,
            curve_rad: -0.10,
            len_frac: 0.25,
        },
        FanSegmentDef {
            parent: Some(2),
            attach_u: 0.38,
            angle_rad: -0.34,
            curve_rad: 0.10,
            len_frac: 0.25,
        },
        FanSegmentDef {
            parent: Some(3),
            attach_u: 0.42,
            angle_rad: 0.32,
            curve_rad: -0.10,
            len_frac: 0.24,
        },
        FanSegmentDef {
            parent: Some(4),
            attach_u: 0.42,
            angle_rad: -0.32,
            curve_rad: 0.10,
            len_frac: 0.24,
        },
    ]
}

#[derive(Clone, Copy)]
struct FanSegment {
    start: Vec3,
    theta0: f64,
    curve_rad: f64,
    seg_len: f64,
    count: usize,
}

impl FanSegment {
    fn eval(&self, u: f64, shoot_len: f64, pinna_mix: f64) -> (Vec3, Vec3) {
        let theta_mid = self.theta0 + 0.5 * self.curve_rad * u;
        let (s_mid, c_mid) = theta_mid.sin_cos_fixed();
        let x = self.start.x + self.seg_len * u * s_mid;
        let y = self.start.y + self.seg_len * u * c_mid;
        let fy = if shoot_len > 1e-6 { y / shoot_len } else { 0.0 };
        let z = -0.05 * shoot_len * fy * fy * pinna_mix;
        let theta = self.theta0 + self.curve_rad * u;
        let (s_t, c_t) = theta.sin_cos_fixed();
        let tz = -0.10 * fy * c_t * pinna_mix;
        let tan = Vec3::new(s_t, c_t, tz).normalized();
        (Vec3::new(x, y, z), tan)
    }
}

/// One scale's stable slot in the 11-segment hierarchical frond, sorted by full-fan
/// vertical height so every scale's baseline `y_pos` stays within millimetres of
/// its branched pinna height across `pinna_mix` in `[0, 1]`.
#[derive(Clone, Copy)]
struct FanSlot {
    seg_idx: usize,
    loc: usize,
    u_p: f64,
    sort_y: f64,
}

/// Allocate `n_needles` across the 11 frond segments proportionally to desired
/// branchlet length (largest remainder), folding branch angles smoothly by
/// `pinna_mix` so scales and shoot-core sheaths stay locked on the exact same
/// curve at every intermediate `(scaleAppress, sprayFlatten)`.
fn build_fan_segments(
    n_needles: usize,
    shoot_len: f64,
    base_len: f64,
    pinna_mix: f64,
) -> ([FanSegment; 11], Vec<FanSlot>) {
    let defs = fan_defs();
    let mut total_w = 0.0_f64;
    for d in &defs {
        total_w += d.len_frac;
    }
    let mut counts = [0usize; 11];
    let mut fracs = [(0.0_f64, 0usize); 11];
    let mut assigned = 0usize;
    for (idx, d) in defs.iter().enumerate() {
        let raw = (n_needles as f64) * (d.len_frac / total_w);
        let fl = raw.floor() as usize;
        counts[idx] = fl;
        assigned += fl;
        fracs[idx] = (raw - fl as f64, idx);
    }
    let rem = n_needles.saturating_sub(assigned);
    fracs.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    for &(_, idx) in fracs.iter().take(rem) {
        counts[idx] += 1;
    }
    // Guarantee segment 0 (main rachis) always owns needle 0 for anatomy.
    if counts[0] == 0 && n_needles > 0 {
        if let Some(donor) = counts.iter_mut().skip(1).find(|c| **c > 0) {
            *donor -= 1;
            counts[0] = 1;
        }
    }
    // Use invariant desired segment lengths (`shoot_len * def.len_frac`) when
    // constructing `full_segs` for slot sorting so slot indices depend ONLY on
    // `(n_needles, shoot_len)` and never swap as `base_len` changes with
    // `scale_appress`. Realized `segs` still bound each segment by `base_len`.
    let build_at = |mix: f64, bound_overlap: bool| -> [FanSegment; 11] {
        let mut segs = [FanSegment {
            start: Vec3::new(0.0, 0.003, 0.0),
            theta0: 0.0,
            curve_rad: 0.0,
            seg_len: 0.0,
            count: 0,
        }; 11];
        for (idx, &def) in defs.iter().enumerate() {
            let span = counts[idx];
            let desired = shoot_len * def.len_frac;
            let seg_len = if bound_overlap {
                // Bound segment length by `(span - 1) * 0.34 * base_len` (< 0.50 *
                // min_distal_taper 0.82 * min_jitter 0.85 = 0.3485) so every consecutive
                // scale pair overlaps by >= 50% at any element size.
                let overlap_reach = (span.saturating_sub(1) as f64) * base_len * 0.34;
                if desired < overlap_reach {
                    desired
                } else {
                    overlap_reach
                }
            } else {
                desired
            };
            let angle = def.angle_rad * mix;
            let curve = def.curve_rad * mix;
            let (start, theta0) = match def.parent {
                None => (Vec3::new(0.0, 0.003, 0.0), angle),
                Some(p_idx) => {
                    let p = segs[p_idx];
                    let (p_pos, _) = p.eval(def.attach_u, shoot_len, mix);
                    let p_theta = p.theta0 + p.curve_rad * def.attach_u;
                    (p_pos, p_theta + angle)
                }
            };
            segs[idx] = FanSegment {
                start,
                theta0,
                curve_rad: curve,
                seg_len,
                count: span,
            };
        }
        segs
    };
    let full_segs = build_at(1.0, false);
    let segs = build_at(pinna_mix, true);
    // Build stable slot mapping sorted by full-fan Y (pinning index 0 to rachis
    // base `(seg=0, loc=0)`) so scale indices never swap as `pinna_mix` walks.
    let mut slots: Vec<FanSlot> = Vec::with_capacity(n_needles);
    for (seg_idx, seg) in full_segs.iter().enumerate() {
        let denom = if seg.count > 1 {
            (seg.count - 1) as f64
        } else {
            1.0
        };
        for loc in 0..seg.count {
            let u_p = (loc as f64) / denom;
            let (p_full, _) = seg.eval(u_p, shoot_len, 1.0);
            // Insert after equal heights in (segment, location) order.
            // Keep the first slot fixed and avoid a dedicated sort for this small table.
            let first = usize::from(!slots.is_empty());
            let at =
                first + slots[first..].partition_point(|s| !s.sort_y.total_cmp(&p_full.y).is_gt());
            slots.insert(
                at,
                FanSlot {
                    seg_idx,
                    loc,
                    u_p,
                    sort_y: p_full.y,
                },
            );
        }
    }
    (segs, slots)
}

/// Append a continuous tapered 4-sided green shoot-core sheath along one
/// braided branchlet segment. Radius ramps from zero and segment length ramps
/// from zero only after `r_eff` crosses the degenerate threshold (`1e-6`), so
/// the newly added tube starts with near-zero area (zero optical-area step jump)
/// and smoothly reaches the terminal scale base (`u = 1.0`) where it tapers to
/// `0.35 * r_eff` tucked inside the terminal clasping scale.
#[allow(clippy::too_many_arguments)]
fn append_shoot_sheath(
    seg: &FanSegment,
    shoot_len: f64,
    fan_open: f64,
    is_rachis: bool,
    base_r: f64,
    steps: usize,
    positions: &mut Vec<Vec3>,
    indices: &mut Vec<u32>,
    coarse: &mut Vec<u32>,
    coords: &mut Vec<f32>,
    has_coords: bool,
) {
    let r_eff = if is_rachis {
        base_r
    } else if fan_open > 0.0 {
        let g = fan_open / 0.06;
        base_r * if g > 1.0 { 1.0 } else { g }
    } else {
        0.0
    };
    let q_r = base_r * 0.25;
    let r_span = if q_r > 1e-5 { q_r } else { 1e-5 };
    let len_gain = if r_eff > 1e-6 {
        let g = (r_eff - 1e-6) / r_span;
        if g > 1.0 {
            1.0
        } else {
            g
        }
    } else {
        0.0
    };
    let u_max = len_gain;
    let eff_len = seg.seg_len * u_max;
    if r_eff > 1e-6 && eff_len >= 1e-5 && steps > 0 {
        let ring_base = positions.len() as u32;
        let z_ref = Vec3::new(0.0, 0.0, 1.0);
        for s in 0..=steps {
            let frac = (s as f64) / (steps as f64);
            let u = frac * u_max;
            let (pt, tan) = seg.eval(u, shoot_len, fan_open);
            let rx_raw = tan.cross(z_ref);
            let rx = if rx_raw.length_squared() > 1e-12 {
                rx_raw.normalized()
            } else {
                Vec3::new(1.0, 0.0, 0.0)
            };
            let rz = rx.cross(tan).normalized();
            let r_here = r_eff * (1.0 - 0.65 * frac);
            let rz_here = r_here * 0.72;
            for (cx, cz) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
                let v = pt + rx * (cx * r_here) + rz * (cz * rz_here);
                positions.push(Vec3::new(
                    v.x as f32 as f64,
                    v.y as f32 as f64,
                    v.z as f32 as f64,
                ));
                if has_coords {
                    coords.extend([frac as f32, 0.0]);
                }
            }
        }
        let mut push_tri = |a: u32, b: u32, c: u32| {
            let [pa, pb, pc] = [
                positions[a as usize],
                positions[b as usize],
                positions[c as usize],
            ];
            if (pb - pa).cross(pc - pa).length_squared() > 0.0 {
                indices.extend([a, b, c]);
                coarse.extend([a, b, c]);
            }
        };
        for s in 0..steps {
            let r0 = ring_base + (s * 4) as u32;
            let r1 = r0 + 4;
            for (m, n) in [(0u32, 1u32), (1, 2), (2, 3), (3, 0)] {
                push_tri(r0 + m, r1 + m, r1 + n);
                push_tri(r0 + m, r1 + n, r0 + n);
            }
        }
        let top = ring_base + (steps * 4) as u32;
        push_tri(ring_base, ring_base + 1, ring_base + 2);
        push_tri(ring_base, ring_base + 2, ring_base + 3);
        push_tri(top, top + 3, top + 2);
        push_tri(top, top + 2, top + 1);
    }
}

/// A sheath's rings past its first: the rachis's, then a pinna's.
const SHEATH_STEPS: (usize, usize) = (4, 3);

/// The most one spray's sheaths add, in vertices and in indices: a ring of
/// four at each step and its first, two triangles a side and two a cap. A
/// spray of free needles reserves them too, a few hundred words unused.
pub(super) fn sheaths() -> (usize, usize) {
    let of = |steps: usize| (4 * (steps + 1), 3 * (8 * steps + 4));
    let (rachis, pinna) = (of(SHEATH_STEPS.0), of(SHEATH_STEPS.1));
    let pinnae = fan_defs().len() - 1;
    (rachis.0 + pinnae * pinna.0, rachis.1 + pinnae * pinna.1)
}

fn open_pitch(station: f64) -> f64 {
    (80. - 50. * station.powi(4)).to_radians()
}

/// The needles of a whole spiral shoot at full density.
const NEEDLES: f64 = 144.;

fn build_conifer_frond(
    base: &Element,
    density: f64,
    (whole, share): (f64, f64),
    scale_appress: f64,
    spray_flatten: f64,
    opp: f64,
    splay: f64,
) -> Result<(Element, f64)> {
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
    let coarse_indices = level_slice(0);
    // Skip any disjoint strips before the first level that still draws
    // the blade. Otherwise only copy zero would ever show its pinnules.
    let fine_indices = (1..base.levels.len())
        .map(level_slice)
        .find(|slice| {
            base.anatomy
                .as_ref()
                .is_none_or(|a| slice.iter().any(|&i| a.vertices.contains(&(i as usize))))
        })
        .unwrap_or(&base.indices);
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
    // Every needle, the mid level's every third again, the sparse level's
    // spikes, the far level's quads and a scale spray's sheaths: each store
    // at its final size, so none grows past its reserve.
    let sheath = sheaths();
    let drawn = n_base_v * (n_needles + n_needles.div_ceil(3)) + SPARSE.0 + FAR.0 + sheath.0;
    let mut positions = room(drawn)?;
    let mut indices = room(fine_indices.len() * n_needles + base.indices.len() + sheath.1)?;
    let mut coarse = room(coarse_indices.len() * n_needles + base.indices.len() + sheath.1)?;
    let mut coords = room(if has_coords { 2 * drawn } else { 0 })?;
    let mut mid_needles = Vec::with_capacity(n_needles.div_ceil(3));
    let mut axis_length = 0.0_f64;
    let golden = 2.399963229728653_f64;

    // Fold lateral pinnae onto the rachis before releasing their sheaths.
    let sa = scale_appress * (1. - opp);
    let sf = spray_flatten * (1. - opp);
    let pinna_mix = sf * sa;
    // Measure actual element axial and lateral extent so imbricate pinnae
    // maintain continuous shingle overlap and matched green shoot-core radius
    // with zero detached gaps at any element size.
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
    // Split `pinna_mix` into two C^0-continuous phases:
    // 1. `[0, 0.08]`: scales slide onto the central rachis (`fan_open = 0.0`,
    //    zero lateral splay) so no scale floats off the rachis before lateral
    //    sheaths activate.
    // 2. `(0.08, 1.0]`: `lock == 1.0`, lateral pinnae open smoothly by `fan_open`
    //    while lateral shoot-core sheaths reach full radius and `u = 1.0` by
    //    `fan_open = 0.06` (`pinna_mix ≈ 0.135`, well before morph `0.40`).
    let lock = if pinna_mix >= 0.08 {
        1.0
    } else {
        pinna_mix / 0.08
    };
    let fan_open = if pinna_mix > 0.08 {
        (pinna_mix - 0.08) / 0.92
    } else {
        0.0
    };
    // Dwindling blades keep their original slot and sheath. A very short
    // shoot may gain a pair rather than losing blades.
    let slots = ((spiral * share).ceil() as usize).max(n_needles);
    let (fan_segs, fan_slots) = build_fan_segments(slots, len, base_len, fan_open);
    let core_r = base_hw * 0.48 * (1.0 - (1.0 - sa) * (1.0 - sa));

    for i in 0..n_needles {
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
        // Validated against Stenberg/Niinemets (30-60 deg), OSU-SPRUCE, and S4/S5:
        // - Upper ridge needles (`upper^2`) comb forward at ~26-34 deg toward tip.
        // - Lateral/flank needles sweep forward at ~44-55 deg giving S5's 2.8 cm shoot width.
        // - `roll_up` biases needle curl forward toward the shoot tip (sabre curve).
        // - `sc_rad = sc * 0.92` keeps needle width 1.3-1.8 mm (real Picea abies).
        let upper = if rz > 0.0 { rz } else { 0.0 };
        let forward = 0.62
            + 0.92 * upper * upper
            + 0.30 * f * f
            + (unit_f64(key_mix(k, 7, 8, 9)) - 0.5) * 0.22;
        let lateral = 0.92 - 0.14 * f + (unit_f64(key_mix(k, 10, 11, 12)) - 0.5) * 0.18;
        let roll_j = (unit_f64(key_mix(k, 16, 17, 18)) - 0.5) * 0.45;
        let roll_up_0 = Vec3::new(roll_j.sin_fixed() * 0.35, 0.82, 0.55);
        // Apply appression before turning the blade toward its paired
        // direction so even a tightly braided shoot reaches that endpoint.
        let dir_0 = if sa == 0. {
            Vec3::new(rx * lateral, forward, rz * lateral + 0.05)
        } else {
            Vec3::new(
                rx * lateral * (1.0 - 0.78 * sa),
                forward + 1.45 * sa,
                rz * lateral * (1.0 - 0.78 * sa) + 0.05 * (1.0 - sa),
            )
        };
        let (dir_0, roll_up_0) = if splay > 0. {
            let (out, up) = open_pitch(f).sin_cos_fixed();
            let spread = splay * (1. - sa);
            let open = Vec3::new(rx * out, up, rz * out);
            let roll = roll_up_0.lerp(Vec3::Y, splay);
            // Project in the open blade frame before closing. Otherwise
            // the axis crosses the roll reference and flips a fascicle.
            let roll = if sa > 0. {
                let free = Vec3::new(rx * lateral, forward, rz * lateral + 0.05)
                    .lerp(open, splay)
                    .normalized();
                // A flattened or paired blade can depart from the free
                // axis. Ease in the projection before roll can cross it.
                roll - free * (free.dot(roll) * crate::math::smoothstep(0., 0.1, sa))
            } else {
                roll
            };
            (dir_0.lerp(open, spread), roll)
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
            let pitch = 0.91 - 0.26 * station;
            let pitch = if splay > 0. {
                pitch + splay * (open_pitch(station) - pitch)
            } else {
                pitch
            };
            let (out, up) = (pitch + 0.06 * j).sin_cos_fixed();
            let paired = Vec3::new(c * out, up, s * out);
            (
                y_pos + opp * (station * len - y_pos),
                dir_0.lerp(paired, opp),
                roll_up_0.lerp(Vec3::Y, opp),
            )
        } else {
            (y_pos, dir_0, roll_up_0)
        };
        axis_length = axis_length.max(y_pos);
        let orig_0 = Vec3::new(0., y_pos, 0.);
        let (orig, dir, roll_up, sc_len, sc_rad) = if sa == 0.0 && sf == 0.0 {
            (orig_0, dir_0, roll_up_0, sc, sc * 0.92)
        } else {
            // Planar 2-ranked comb direction (Coast Redwood / Yew / Hemlock)
            // when `spray_flatten = 1, scale_appress = 0`.
            let comb_side = if (i % 2) == 0 { 1.0 } else { -1.0 };
            let j_cx = (unit_f64(key_mix(k, 19, 20, 21)) - 0.5) * 0.14;
            let j_cy = (unit_f64(key_mix(k, 22, 23, 24)) - 0.5) * 0.12;
            let j_cz = (unit_f64(key_mix(k, 25, 26, 27)) - 0.5) * 0.08;
            let dir_comb = Vec3::new(
                comb_side * (0.78 + j_cx),
                0.62 + 0.22 * f + j_cy,
                0.04 + j_cz,
            );
            // Planar 2D feathery 11-segment braided scale frond (Western Red
            // Cedar / Thuja / Hinoki / Cypress) with 4-ranked decussate scales
            // clasping every branchlet at 8-15 deg forward appression.
            let slot = fan_slots[i];
            let seg = fan_segs[slot.seg_idx];
            let loc = slot.loc;
            let u_p = slot.u_p;
            let (seg_pos, seg_tan) = seg.eval(u_p, len, fan_open);
            let seg_perp_raw = Vec3::new(-seg_tan.y, seg_tan.x, 0.0);
            let seg_perp = if seg_perp_raw.length_squared() > 1e-12 {
                seg_perp_raw.normalized()
            } else {
                Vec3::new(1.0, 0.0, 0.0)
            };
            let rank = loc % 3;
            let offset_r = if i == 0 { 0.0 } else { core_r * fan_open };
            let (orig_pinna, dir_scale_flat) = if rank == 2 {
                // Dorsal/ventral facial scale seated on axis centerline,
                // braiding seamlessly over consecutive lateral scale bases.
                let face_sgn = if ((loc / 3) % 2) == 0 { 1.0 } else { -1.0 };
                (
                    seg_pos + Vec3::new(0.0, 0.0, face_sgn * offset_r * 0.28),
                    Vec3::new(seg_tan.x, seg_tan.y, seg_tan.z + face_sgn * 0.09),
                )
            } else {
                // Alternating left/right lateral clasping scales at ~10-14 deg
                // forward appression hugging the green shoot core.
                let lat_sgn = if rank == 0 { 1.0 } else { -1.0 };
                let splay = 0.22 * (1.0 - 0.35 * u_p);
                (
                    seg_pos
                        + seg_perp * (lat_sgn * offset_r * 0.16)
                        + Vec3::new(0.0, 0.0, -lat_sgn * offset_r * 0.08),
                    Vec3::new(
                        seg_tan.x + seg_perp.x * (lat_sgn * splay),
                        seg_tan.y + seg_perp.y * (lat_sgn * splay),
                        seg_tan.z + 0.04,
                    ),
                )
            };
            // Over `pinna_mix` in `[0, 0.08]` (`fan_open == 0`), slide `orig.y`
            // smoothly onto the central rachis; once `fan_open > 0`, `lock == 1`
            // so every scale is locked to its overlap-bounded sheath centerline.
            let orig = if pinna_mix == 0.0 {
                orig_0
            } else {
                Vec3::new(
                    orig_pinna.x,
                    orig_0.y + (orig_pinna.y - orig_0.y) * lock,
                    orig_pinna.z,
                )
            };
            let dir_flat = dir_comb
                .normalized()
                .lerp(dir_scale_flat.normalized(), sa)
                .normalized();
            let dir = dir_0.normalized().lerp(dir_flat, sf).normalized();
            let roll_up = roll_up_0.lerp(Vec3::new(0.0, 0.06, 1.0), sf);
            // Keep per-element longitudinal and radial scale independent of
            // `spray_flatten` so flattening conserves composite optical area
            // identically at every `scale_appress` in [0, 1].
            let sc_len = sc;
            let sc_rad = sc * (0.92 + 0.14 * sa);
            (orig, dir, roll_up, sc_len, sc_rad)
        };
        let v_off = positions.len() as u32;
        let use_fine = if i == 0 {
            &base.indices[..]
        } else {
            fine_indices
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
        if i != 0 && stands_on_peg(base) {
            positions[v_off as usize] = orig;
        }
        let use_coarse = if i == 0 {
            &base.indices[..]
        } else {
            coarse_indices
        };
        for &idx in use_coarse {
            coarse.push(v_off + idx);
        }
        if i % 3 == 0 {
            mid_needles.push(ShootNeedle {
                origin: orig,
                dir,
                roll_up,
                scale: sc_len,
                rad_scale: sc_rad,
            });
        }
    }
    // Add continuous green shoot-core sheaths along the main rachis (when
    // `scale_appress > 0`) and each fanned lateral pinna/sub-pinna (when
    // `pinna_mix > 0`) so imbricate scale bases clasp a solid axis with zero
    // sky gaps. Completely dormant at `scale_appress == 0.0`.
    if sa > 0.0 {
        for (seg_idx, seg) in fan_segs.iter().enumerate() {
            if seg.count < 2 {
                continue;
            }
            let is_rachis = seg_idx == 0;
            let r_seg = if is_rachis {
                core_r
            } else if seg_idx <= 6 {
                core_r * 0.80
            } else {
                core_r * 0.65
            };
            let steps = match is_rachis {
                true => SHEATH_STEPS.0,
                false => SHEATH_STEPS.1,
            };
            append_shoot_sheath(
                seg,
                len,
                fan_open,
                is_rachis,
                r_seg,
                steps,
                &mut positions,
                &mut indices,
                &mut coarse,
                &mut coords,
                has_coords,
            );
        }
    }
    let (level_indices, levels) = build_conifer_levels(
        base,
        coarse_indices,
        fine_indices,
        n_needles,
        &mid_needles,
        &coarse,
        &indices,
        &mut positions,
        &mut coords,
        has_coords,
    )?;
    Ok((
        Element {
            section_roundness: base.section_roundness,
            positions,
            indices,
            coords,
            anatomy: base.anatomy.clone(),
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
pub(super) fn stands_on_peg(base: &Element) -> bool {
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

/// The composite and the length of wood between its origin and last attachment.
pub fn build_composite_spray(
    mut base: Element,
    target_area: f64,
    traits: &Traits,
    element: &ElementParams,
    spray_flatten: f64,
    grouping_area: Option<f64>,
    opposite_leaves: f64,
    splay: f64,
) -> Result<(Element, f64)> {
    if base.positions.is_empty() || traits.cauline_frac <= 0.0 {
        return Ok((base, 0.));
    }
    let base_area = grouping_area.unwrap_or_else(|| element_optical_area(&base));
    let ratio = target_area / base_area;
    let opp = opposite_leaves.clamp(0., 1.);
    if element.uses_frond(ratio) {
        return build_conifer_frond(
            &base,
            needle_density(ratio),
            (
                whole_axis(traits, element, ratio),
                cut(shoot_share(traits, element, ratio)),
            ),
            element.active_appression(),
            spray_flatten,
            opp,
            splay,
        );
    }
    retain_petiole(&mut base);
    let k = grouped_leaves(ratio);
    if k <= 1 {
        return Ok((base, 0.));
    }
    let base_planarity = traits.fine_planarity(1.).clamp(0.0, 1.0);
    let planarity = if spray_flatten == 0.0 {
        base_planarity
    } else {
        base_planarity + spray_flatten * (1.0 - base_planarity)
    };
    let n_nodes = k.div_ceil(2);
    let has_terminal = (k % 2) == 1;

    let axis_length = whole_axis(traits, element, ratio);
    let k_denom = (k - 1).max(1) as f64;
    let share = cut(shoot_share(traits, element, ratio));
    // The end leaves of a shoot are smaller than its middle ones, by degree
    // from the third leaf on: a shoot of two has no middle.
    let arched = (share * k_denom - 1.).clamp(0., 1.);
    let size = |f: f64| {
        let ends = 0.88 + 0.22 * (1.0 - (f - 0.5).abs() * 2.0);
        ends + (1. - arched) * (1. - ends)
    };
    let whole = |i: usize| {
        let f_alt = (i as f64) / k_denom;

        let phi_raw = (i as f64) * traits.phyllotaxis_rad;
        let side = if (i % 2) == 0 { 1.0 } else { -1.0 };
        let dir_alt = if i + 1 == k {
            Vec3::new(0.0, 1.0, 0.12 * (1.0 - planarity))
        } else {
            let px = side * (0.68 + 0.12 * planarity)
                + (1.0 - planarity) * (0.55 * phi_raw.cos_fixed() - side * 0.68);
            let pz = (1.0 - planarity) * 0.55 * phi_raw.sin_fixed()
                + 0.14 * planarity * (1.0 - 0.7 * spray_flatten);
            let py = if spray_flatten == 0.0 {
                0.68
            } else {
                0.68 + 0.24 * spray_flatten
            };
            Vec3::new(px, py, pz)
        };
        let (f, dir) = if opp > 0.0 {
            let pair_idx = i / 2;
            let pair_mem = i % 2;
            let f_opp = if n_nodes <= 1 {
                0.5
            } else {
                (pair_idx as f64) / ((n_nodes - 1) as f64)
            };
            let dir_opp = if has_terminal && i + 1 == k {
                Vec3::new(0.0, 1.0, 0.0)
            } else {
                let phi_opp = (pair_idx as f64) * std::f64::consts::FRAC_PI_2
                    + (pair_mem as f64) * std::f64::consts::PI;
                Vec3::new(0.76 * phi_opp.cos_fixed(), 0.58, 0.76 * phi_opp.sin_fixed())
            };
            (
                f_alt + opp * (f_opp - f_alt),
                Vec3::new(
                    dir_alt.x + opp * (dir_opp.x - dir_alt.x),
                    dir_alt.y + opp * (dir_opp.y - dir_alt.y),
                    dir_alt.z + opp * (dir_opp.z - dir_alt.z),
                ),
            )
        } else {
            (f_alt, dir_alt)
        };
        let sc_alt = size(f_alt);
        let sc = if opp > 0.0 && !(has_terminal && i + 1 == k) {
            let mate = i ^ 1;
            let f_mate = (mate as f64) / k_denom;
            let sc_mate = size(f_mate);
            let sc_pair_sq = 0.5 * (sc_alt * sc_alt + sc_mate * sc_mate);
            (sc_alt * sc_alt + opp * (sc_pair_sq - sc_alt * sc_alt)).sqrt()
        } else {
            sc_alt
        };
        (f, dir, sc)
    };
    if share >= 1. {
        return copies(base, k, axis_length, &mut |i| whole(i));
    }
    let seat = |i| seat_on_cut(share, 1. / k_denom, i, |j| whole(j).0);
    // Growth by size starts above float resolution, as a needle's does.
    let leaves = (0..k)
        .take_while(|&i| seat(i).1 > f64::from(f32::EPSILON))
        .count();
    // One leaf still sits on a shoot, a millimetre of it.
    let last = seat(leaves - 1).0 + whole(0).0 * share;
    let run = (axis_length * last).max(0.001);
    copies(base, leaves, run, &mut |i| {
        let ((_, dir, sc), (along, grown)) = (whole(i), seat(i));
        (axis_length * along / run, dir, sc * grown)
    })
}

/// Keep each blade's connector in every level before tiling the shared leaf.
pub(crate) fn fascicle(mut base: Element, flush: f64, seed: u32) -> Result<Element> {
    retain_petiole(&mut base);
    let blades = crate::pipeline::foliage::fascicle::blades(flush, &mut crate::rng::Rng::new(seed));
    copies(base, 4, 0., &mut |i| {
        let (dir, scale) = if i == 0 { (Vec3::Y, 1.) } else { blades[i - 1] };
        (0., dir, scale)
    })
    .map(|(element, _)| element)
}

fn copies(
    base: Element,
    k: usize,
    axis_length: f64,
    at: &mut dyn FnMut(usize) -> (f64, Vec3, f64),
) -> Result<(Element, f64)> {
    let n_base_v = base.positions.len();
    let has_coords = base.coords.len() == 2 * n_base_v;
    let mut positions = room(n_base_v * k)?;
    let mut indices = room(base.indices.len() * k)?;
    let mut coords = room(if has_coords { 2 * n_base_v * k } else { 0 })?;
    let mut max_sc = 0.0_f64;
    for i in 0..k {
        let (f, dir, sc) = at(i);
        if sc > max_sc {
            max_sc = sc;
        }
        append_transformed_aniso(
            &base,
            &base.indices,
            Vec3::new(0., f * axis_length, 0.),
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
    Ok((
        Element {
            section_roundness: base.section_roundness,
            positions,
            indices,
            coords,
            anatomy: base.anatomy.clone(),
            level_indices,
            levels,
            stalk: 0.0,
        },
        axis_length,
    ))
}

#[cfg(test)]
mod decussate_tests;
#[cfg(test)]
mod share_tests;
