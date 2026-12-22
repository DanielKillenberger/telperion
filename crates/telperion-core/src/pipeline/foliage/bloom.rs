//! Flowers (fn-216, option B; FLOWERS-DESIGN.md, host decisions 1 to 4).
//! The engine's ages say which shoot tips may flower (`Tree::blooms`); here
//! each one draws whether it does and what grows there. An inflorescence is
//! an axis of florets that continues its shoot from the tip and turns toward
//! hanging or standing by its droop (fn-253); each floret stands on a stalk
//! off the axis and is one instance of the organ element, its petals turned
//! about it, and the axis is one more instance, its rachis (`stalk.rs`). Every
//! draw is keyed by the bearing node's lineage and the floret's index, so a
//! floret is a pure function of (bloom, index, seed) and a twig added
//! anywhere moves none. Every row acts by degree: presence grows in past
//! its draw, the last floret and the last petal by their counts' fractions,
//! and the season scales a floret in and out, so a floret leaves at size
//! zero and nothing pops.
use super::{packed::Reference, BloomParams, Element, ElementParams, Instances};
use crate::support::contract::{child, draw};
use crate::{
    math::{Transcendental, Vec3},
    tree::{Bloom, Tree, WoodBloom},
    Error, Result,
};
use std::f64::consts::{PI, TAU};

// The draws a bloom keys under its node's lineage, and a floret under
// `FLORET` and its index, are the lineage-key registry's.
use super::bloom_params::{bud_presence, presence};
use crate::support::lineage_keys::{
    BLOOM as PRESENCE, BLOOM_ROLL as ROLL, FLORET, FLORET_OPENING as OPENING, FLORET_SIZE as SIZE,
    FLORET_STALK,
};
/// The share of a floret's life it takes to open, and to fade.
const GROW: f64 = 0.25;
/// The segments the axis is laid in as it turns.
const SEGMENTS: usize = 8;
/// The scale's sign bit marks the organ's rachis instances, as it marks a
/// withered leaf: no flower withers.
pub(crate) const RACHIS: u32 = super::packed::WITHERED;
/// The least size a floret is drawn at, as a share of its full size: below
/// it a floret stands under a hundredth of a millimetre and is dropped.
const LEAST: f64 = 1e-3;

/// A draw keyed by `key` under `part`, uniform on [0, 1).
fn unit(key: u64, part: u64) -> f64 {
    draw(child(key, part)) as f64 / (1u64 << 53) as f64
}

/// `v` as a unit vector, or `fallback` where it has no length.
fn or(v: Vec3, fallback: Vec3) -> Vec3 {
    if v.length_squared() > 1e-24 {
        v.normalized()
    } else {
        fallback
    }
}

/// A rise from 0 to 1 over [0, 1], flat at both ends.
fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// The size the season gives a floret whose opening was drawn `u`, at time
/// `now` (a share of the year): none outside its own stretch of the window,
/// grown in over its first `GROW` and shrunk out over its last.
fn season(p: &BloomParams, now: f64, u: f64) -> f64 {
    let life = p.lasts * (1.0 - 0.5 * p.stagger);
    if life <= 0.0 {
        return 0.0;
    }
    let offset = u * (p.lasts - life);
    let x = (now - p.opens - offset).rem_euclid(1.0) / life;
    if x >= 1.0 {
        return 0.0;
    }
    smooth(x / GROW).min(smooth((1.0 - x) / GROW))
}

/// The time of year a request draws: its own, or the preset display phase with its advance.
pub(crate) fn now(p: &BloomParams, season: Option<f64>) -> f64 {
    season.unwrap_or(p.phase(0.)).rem_euclid(1.0)
}

/// The organ element: one petal built from the bloom's rows and turned
/// `petals` times about the floret's axis (+Y), each opened `open` degrees
/// from it, facing out of the flower; the last petal is the count's
/// fraction of the others' size. Its levels are the petal's, replicated,
/// with the stamens on every level finer than their reach.
pub(crate) fn element(p: &BloomParams) -> Result<Element> {
    crate::catalogue::check(BloomParams::CHECKS, p, crate::catalogue::Site::Bloom)?;
    let blade = ElementParams {
        connector_length: p.petal_length * 0.05,
        length: p.petal_length,
        width: p.petal_width,
        widest_at: p.petal_widest,
        base_fullness: 0.85,
        tip_sharpness: 1.0,
        cup: p.petal_cup,
        // The blade's curl bends toward its face, which looks in at the
        // floret's axis, so the row turns it over: positive flares out.
        curl: -p.petal_curl,
        lobe_count: 0,
        lobe_depth: 0.0,
        section_roundness: 0.0,
        axial_segments: 4,
        cross_segments: 2,
        card: false,
        ..ElementParams::default()
    };
    let petal = super::element::blade(blade, p.petal_notch)?;
    if p.corolla_fusion > 0.0 || p.bilateral_symmetry > 0.0 {
        return corolla::fused(p, &petal);
    }
    let count = p.petals.ceil() as usize;
    let last = p.petals - (count - 1) as f64;
    let (s, c) = p.open.to_radians().sin_cos_fixed();
    let mut e = Element {
        section_roundness: 0.0,
        stalk: stalk_reach(p),
        ..Element::default()
    };
    let mut whorl = |positions: &[Vec3], coords: &[f32], indices: &[u32]| {
        let mut out = Vec::with_capacity(count * indices.len());
        for j in 0..count {
            let turn = TAU * j as f64 / p.petals;
            let (sin, cos) = turn.sin_cos_fixed();
            let radial = Vec3::new(cos, 0.0, sin);
            let along = Vec3::Y * c + radial * s;
            let face = Vec3::Y * s - radial * c;
            let side = along.cross(face);
            let size = if j + 1 == count { last } else { 1.0 };
            let offset = e.positions.len() as u32;
            e.positions.extend(positions.iter().map(|v| {
                let at = (side * v.x + along * v.y + face * v.z) * size;
                Vec3::new(at.x as f32 as f64, at.y as f32 as f64, at.z as f32 as f64)
            }));
            // Petals use radial distance on both sides of their axis.
            e.coords.extend(coords.iter().map(|x| x.abs()));
            out.extend(indices.iter().map(|i| i + offset));
        }
        out
    };
    let far = whorl(&petal.positions, &petal.coords, &petal.indices);
    let close = petal::close(&blade, p.petal_notch);
    let near = Near {
        petals: whorl(&close.positions, &close.coords, &close.indices),
        off: close.off(&petal),
    };
    // The petals, until the stalks and stamens join them in `finish`.
    e.indices = far;
    finish(p, e, &petal, count, Some(near))
}

/// The petals of the level drawn from close by, and how far their curves
/// stand off the finest of the levels before it.
struct Near {
    petals: Vec<u32>,
    off: f64,
}

fn finish(
    p: &BloomParams,
    mut e: Element,
    petal: &Element,
    count: usize,
    near: Option<Near>,
) -> Result<Element> {
    let n = petal.positions.len() as u32;
    let filaments = stamens(p, &mut e);
    let stalks = stalk::append(&mut e, fruit::active(p) && p.pedicel > 0.);
    let mut deviation = stalk::RACHIS_LEVEL;
    for level in &stalks.rachis {
        let start = e.level_indices.len() as u32;
        e.level_indices.extend_from_slice(level);
        let indices = start..e.level_indices.len() as u32;
        e.levels.push(super::Level { indices, deviation });
        deviation *= 0.1;
    }
    let skin = fruit::active(p).then(|| fruit::Skin::append(&mut e, p));
    for (index, level) in petal.levels.iter().enumerate() {
        let start = e.level_indices.len() as u32;
        let range = level.indices.start as usize..level.indices.end as usize;
        for j in 0..count as u32 {
            let indices = &petal.level_indices[range.clone()];
            e.level_indices.extend(indices.iter().map(|i| i + j * n));
        }
        // A level keeps the stamens while its error is under their reach,
        // the farthest a stamen's corner stands from the centre; one that
        // coarse already stands for their absence.
        if level.deviation < p.stamen_length.hypot(0.5 * p.stamen_width) {
            e.level_indices.extend_from_slice(&filaments);
        }
        // Every level draws the pedicel: a floret drawn at all hangs from
        // its rachis (fn-253).
        e.level_indices.extend_from_slice(&stalks.pedicel);
        let deviation = level.deviation.max(skin.as_ref().map_or(0., |s| {
            s.level(&mut e.level_indices, petal.levels.len() - 1 - index)
        }));
        e.levels.push(super::Level {
            indices: start..e.level_indices.len() as u32,
            deviation,
        });
    }
    if let Some(near) = near {
        // The coarser levels leave out the petals' curves and the calyx, so
        // none stands in for this one nearer than those show.
        let mut least = near.off.max(0.5 * stalk::CUP * p.pedicel_width);
        for level in e.levels[stalk::RACHIS_LEVELS..].iter_mut().rev() {
            level.deviation = level.deviation.max(least);
            least = level.deviation * 1.001;
        }
        let start = e.level_indices.len();
        e.level_indices.extend(near.petals);
        e.level_indices.extend(filaments);
        e.level_indices.extend(stalks.near);
        if let Some(skin) = &skin {
            skin.level(&mut e.level_indices, 0);
        }
        e.indices = e.level_indices[start..].to_vec();
        e.levels.push(super::Level {
            indices: start as u32..e.level_indices.len() as u32,
            deviation: 0.,
        });
    }
    e.validate()?;
    Ok(e)
}

/// The stamens appended to `e`: each a quad of the stamen's width from the
/// floret's centre to its length, leaning out half the petals' opening,
/// turned between the petals; the last is the count's fraction of the
/// others' size. Their coordinates sit at the petal's base, so the eye
/// colours them. Returns their triangles.
fn stamens(p: &BloomParams, e: &mut Element) -> Vec<u32> {
    let count = p.stamens.ceil() as usize;
    let last = p.stamens - count.saturating_sub(1) as f64;
    let (s, c) = (0.5 * p.open).to_radians().sin_cos_fixed();
    let mut indices = Vec::with_capacity(6 * count);
    for k in 0..count {
        let turn = TAU * (k as f64 + 0.5) / p.stamens;
        let (sin, cos) = turn.sin_cos_fixed();
        let radial = Vec3::new(cos, 0.0, sin);
        let along = Vec3::Y * c + radial * s;
        let across = Vec3::Y.cross(radial) * (0.5 * p.stamen_width);
        let size = if k + 1 == count { last } else { 1.0 };
        if p.corolla_fusion > 0.0 {
            corolla::filament(p, e, radial, size, &mut indices);
            continue;
        }
        let tip = along * p.stamen_length;
        let first = e.positions.len() as u32;
        for v in [-across, across, tip + across, tip - across] {
            let at = v * size;
            e.positions.push(Vec3::new(
                at.x as f32 as f64,
                at.y as f32 as f64,
                at.z as f32 as f64,
            ));
            e.coords.extend([0.0, 0.0]);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    }
    e.indices.extend_from_slice(&indices);
    indices
}

/// One instance's transform before packing: where it stands and its
/// frame, and whether it is a rachis.
type Matrix = ([f32; 16], bool);

/// The blade normal fixes the splay plane of an axillary cymule.
pub(crate) struct Axil {
    bud: WoodBloom,
    adaxial: Vec3,
}

/// The tip draw belongs to the whole shoot. Its axils share that fate but
/// carry independent floret keys. The grower orders tips by branch even
/// when twig and skeletal buds share the same tree.
#[allow(clippy::too_many_arguments)]
pub(crate) fn axil(
    tree: &Tree,
    buds: &mut Vec<Axil>,
    node: u32,
    key: u64,
    seat: Vec3,
    adaxial: Vec3,
    leaf: Vec3,
    mate: f64,
) -> Result<()> {
    let end = &tree.nodes[node as usize];
    let branch = end.branch;
    let Ok(i) = tree
        .blooms
        .binary_search_by_key(&branch, |b| tree.nodes[b.node as usize].branch)
    else {
        return Ok(());
    };
    let tip = &tree.blooms[i];
    let distal = f64::from(node - branch + 1) / f64::from(tip.node - branch + 1);
    let fate = presence(
        tip.share,
        unit(
            tree.nodes[tip.node as usize].identity.birth_order(),
            PRESENCE,
        ),
    ) * smooth(2. * distal - 0.75);
    for (side, share) in [(1., fate), (-1., fate * mate)] {
        if share <= 0. {
            continue;
        }
        buds.try_reserve(1).map_err(|_| Error::Memory {
            store: "axillary buds",
            needed: ((buds.len() + 1) * size_of::<Axil>()) as u64,
        })?;
        // Lift off the blade towards its upper face. A lateral cant keeps
        // opposing buds on opposite flanks, even on forward-pointing leaves.
        let flank = leaf * 0.25 + adaxial.cross(leaf) * 0.6;
        buds.push(Axil {
            adaxial,
            bud: WoodBloom {
                bloom: Bloom { node, share },
                key: if side > 0. { key } else { !key },
                origin: seat,
                seat,
                outward: or(adaxial + flank * side, adaxial),
                radius: end.radius,
            },
        });
    }
    Ok(())
}

/// Every flowering node's inflorescence, packed against a box of its own.
/// The florets rest on the ground against the box their unrested
/// positions span, whose code step their margin is cleared by.
pub(crate) fn place(tree: &Tree, p: &BloomParams, season: Option<f64>) -> Result<Instances> {
    Ok(place_opts(tree, p, season, false)?.0)
}

pub(crate) fn place_full_phenology(
    tree: &Tree,
    p: &BloomParams,
    season: Option<f64>,
) -> Result<(Instances, Vec<f32>)> {
    place_opts(tree, p, season, true)
}

fn place_opts(
    tree: &Tree,
    p: &BloomParams,
    season: Option<f64>,
    full_phenology: bool,
) -> Result<(Instances, Vec<f32>)> {
    let step = reference(
        &matrices_opts(tree, p, season, None, &[], full_phenology)?.0,
        p,
    )
    .step()
    .y;
    let (matrices, data, opening_draws) =
        matrices_opts(tree, p, season, Some(step), &[], full_phenology)?;
    Ok((
        packed(tree, &matrices, reference(&matrices, p), data)?,
        opening_draws,
    ))
}

/// The same florets packed against `within`, which holds every one: the
/// bloom box (`packing_box`, fn-253).
pub(crate) fn place_in(
    tree: &Tree,
    p: &BloomParams,
    season: Option<f64>,
    within: Reference,
    axils: &[Axil],
) -> Result<Instances> {
    let (matrices, data, _) = matrices_opts(tree, p, season, Some(within.step().y), axils, false)?;
    packed(tree, &matrices, within, data)
}

pub(crate) fn place_in_full_phenology(
    tree: &Tree,
    p: &BloomParams,
    season: Option<f64>,
    within: Reference,
    axils: &[Axil],
) -> Result<(Instances, Vec<f32>)> {
    let (matrices, data, opening_draws) =
        matrices_opts(tree, p, season, Some(within.step().y), axils, true)?;
    Ok((packed(tree, &matrices, within, data)?, opening_draws))
}

/// The farthest a floret stands from its node: along the axis, then its
/// stalk.
pub(crate) fn reach(p: &BloomParams) -> f64 {
    p.rachis + p.pedicel
}

/// How far a flower's drawn stalks reach from an instance's origin: along
/// the rachis and the pedicel, and the calyx's half width round them,
/// the lengths and width the draw lays them by. Zero where the stalks
/// have no length, so draw nothing.
pub(crate) fn stalk_reach(p: &BloomParams) -> f64 {
    match reach(p) {
        long if long > 0.0 => long + 0.5 * stalk::CUP * p.pedicel_width,
        _ => 0.0,
    }
}

/// The box a tree's florets are packed against: its leaves' box padded by
/// a floret's reach. One box for the organ output and the field gives each
/// floret the same words in both, so thinning, which ranks an organ by its
/// words, keeps the same florets (fn-253).
pub fn packing_box(leaf: Reference, p: &BloomParams) -> Reference {
    let pad = Vec3::new(1.0, 1.0, 1.0) * reach(p);
    Reference::spanning(leaf.min - pad, leaf.min + leaf.extent + pad)
}

/// Every inflorescence's transforms, rested on the ground against a box
/// whose position code steps `step` in y, or as drawn where none is given.
#[cfg(test)]
fn matrices(
    tree: &Tree,
    p: &BloomParams,
    season: Option<f64>,
    step: Option<f64>,
    axils: &[Axil],
) -> Result<(Vec<Matrix>, Vec<[u8; 4]>)> {
    let (m, d, _) = matrices_opts(tree, p, season, step, axils, false)?;
    Ok((m, d))
}

fn matrices_opts(
    tree: &Tree,
    p: &BloomParams,
    season: Option<f64>,
    step: Option<f64>,
    axils: &[Axil],
    full_phenology: bool,
) -> Result<(Vec<Matrix>, Vec<[u8; 4]>, Vec<f32>)> {
    let now = now(p, season);
    let ground = match step {
        Some(step) => Some(Ground::of(&element(p)?, p, step)),
        None => None,
    };
    // Every inflorescence's florets and its rachis at most, reserved once
    // (fn-369): one that is not grown, or a floret too small to draw, takes
    // fewer.
    let each = p.florets.ceil() as usize + usize::from(p.rachis > 0.0);
    let most = (tree.blooms.len() + tree.wood_blooms.len() + axils.len()).saturating_mul(each);
    let mut matrices = Vec::new();
    crate::memory::reserve(&mut matrices, most, "flower store")?;
    let mut data = Vec::new();
    if developing(tree, p) {
        crate::memory::reserve(&mut data, most, "organ development")?;
    }
    let mut opening_draws = Vec::new();
    if full_phenology {
        crate::memory::reserve(&mut opening_draws, most, "flower opening draws")?;
    }
    for bloom in &tree.blooms {
        inflorescence_opts(
            tree,
            bloom,
            p,
            now,
            ground.as_ref(),
            &mut matrices,
            None,
            &mut data,
            full_phenology.then_some(&mut opening_draws),
        )?;
    }
    let old = tree.wood_blooms.iter().map(|b| (b, None));
    let lateral = axils.iter().map(|a| (&a.bud, Some(a.adaxial)));
    for (bud, adaxial) in old.chain(lateral) {
        inflorescence_opts(
            tree,
            &bud.bloom,
            p,
            now,
            ground.as_ref(),
            &mut matrices,
            Some((bud, adaxial)),
            &mut data,
            full_phenology.then_some(&mut opening_draws),
        )?;
    }
    Ok((matrices, data, opening_draws))
}

/// Whether each organ carries its own state: how far its petals, its fruit and
/// its stalk have come.
fn developing(tree: &Tree, p: &BloomParams) -> bool {
    let buds = !tree.wood_blooms.is_empty() || p.axillary_share > 0.;
    fruit::active(p) || buds || p.pedicel_variation > 0.
}

/// What resting an inflorescence reads: the organ element's box corners,
/// its pedicels' tube radius, the farthest any of its points stands from
/// its seat, and the stored box's position code in y.
struct Ground {
    corners: [Vec3; 8],
    skin: [Vec3; 8],
    tube: f64,
    reach: f64,
    step: f64,
}

impl Ground {
    fn of(e: &Element, p: &BloomParams, step: f64) -> Self {
        let petal_count = if fruit::active(p) {
            e.coords
                .chunks_exact(2)
                .position(|c| c[0] == 2.)
                .unwrap_or(e.positions.len())
        } else {
            e.positions.len()
        };
        let bounds = |points: &[Vec3]| {
            let first = points.first().copied().unwrap_or(Vec3::ZERO);
            let (lo, hi) = points.iter().fold((first, first), |(lo, hi), v| {
                (
                    Vec3::new(lo.x.min(v.x), lo.y.min(v.y), lo.z.min(v.z)),
                    Vec3::new(hi.x.max(v.x), hi.y.max(v.y), hi.z.max(v.z)),
                )
            });
            std::array::from_fn(|k| {
                Vec3::new(
                    if k & 1 == 0 { lo.x } else { hi.x },
                    if k & 2 == 0 { lo.y } else { hi.y },
                    if k & 4 == 0 { lo.z } else { hi.z },
                )
            })
        };
        let corners: [Vec3; 8] = bounds(&e.positions[..petal_count]);
        let skin = bounds(&e.positions[petal_count..]);
        let radius = corners
            .iter()
            .chain(&skin)
            .map(|c| c.length())
            .fold(0.0, f64::max);
        Self {
            corners,
            skin,
            tube: 0.5 * p.pedicel_width,
            reach: stalk_reach(p) + radius * (1.0 + p.scatter),
            step,
        }
    }

    /// Whether a seat this high is screened clear by the reach alone.
    fn clears(&self, seat: Vec3) -> bool {
        seat.y >= self.reach + super::rest::margin(self.step, self.reach)
    }
}

fn packed(
    tree: &Tree,
    matrices: &[Matrix],
    reference: Reference,
    data: Vec<[u8; 4]>,
) -> Result<Instances> {
    let mut instances = Instances::new(reference);
    crate::memory::reserve(
        &mut instances.leaves,
        matrices.len(),
        "flower instance store",
    )?;
    let has_sky = tree.has_sky_visibility();
    if has_sky {
        crate::memory::reserve(
            &mut instances.sky_visibility,
            matrices.len(),
            "flower sky visibility",
        )?;
    }
    for (m, rachis) in matrices {
        if has_sky {
            let p = Vec3::new(f64::from(m[12]), f64::from(m[13]), f64::from(m[14]));
            instances.push_with_sky(m, tree.quantized_sky_visibility(p));
        } else {
            instances.push(m);
        }
        if *rachis {
            instances.leaves.last_mut().expect("just pushed")[2] |= RACHIS;
        }
    }
    instances.development = data;
    Ok(instances)
}

/// The box every floret stands in, a petal's reach round their positions.
fn reference(matrices: &[Matrix], p: &BloomParams) -> Reference {
    let at = |(m, _): &Matrix| Vec3::new(m[12] as f64, m[13] as f64, m[14] as f64);
    let first = matrices.first().map_or(Vec3::ZERO, at);
    let (lo, hi) = matrices.iter().map(at).fold((first, first), |(lo, hi), v| {
        (
            Vec3::new(lo.x.min(v.x), lo.y.min(v.y), lo.z.min(v.z)),
            Vec3::new(hi.x.max(v.x), hi.y.max(v.y), hi.z.max(v.z)),
        )
    });
    let pad = Vec3::new(1.0, 1.0, 1.0) * p.petal_length;
    Reference::spanning(lo - pad, hi + pad)
}

/// One node's inflorescence, its florets appended to `out`.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn inflorescence(
    tree: &Tree,
    bloom: &Bloom,
    p: &BloomParams,
    now: f64,
    ground: Option<&Ground>,
    out: &mut Vec<Matrix>,
    site: Option<(&WoodBloom, Option<Vec3>)>,
    data: &mut Vec<[u8; 4]>,
) -> Result<()> {
    inflorescence_opts(tree, bloom, p, now, ground, out, site, data, None)
}

#[allow(clippy::too_many_arguments)]
fn inflorescence_opts(
    tree: &Tree,
    bloom: &Bloom,
    p: &BloomParams,
    now: f64,
    ground: Option<&Ground>,
    out: &mut Vec<Matrix>,
    site: Option<(&WoodBloom, Option<Vec3>)>,
    data: &mut Vec<[u8; 4]>,
    mut opening_draws: Option<&mut Vec<f32>>,
) -> Result<()> {
    let node = &tree.nodes[bloom.node as usize];
    let bud = site.map(|(b, _)| b);
    let key = bud.map_or_else(|| node.identity.birth_order(), |b| b.key);
    let grown = match site {
        Some((_, Some(_))) => bloom.share * p.axillary_share,
        Some((_, None)) => bud_presence(bloom.share, unit(key, PRESENCE)),
        None => presence(bloom.share, unit(key, PRESENCE)) * (1. - p.axillary_share),
    };
    if grown <= 0.0 {
        return Ok(());
    }
    let heading = bud.map_or_else(
        || {
            let from = node
                .parent
                .map_or(node.position, |q| tree.nodes[q as usize].position);
            or(node.position - from, Vec3::Y)
        },
        |b| b.outward,
    );
    let developmental = developing(tree, p);
    // Petals sharing a short stalk have less room to expand. The same
    // pressure fans the pedicels out. A solitary flower has no competitors.
    let paired = smooth(p.florets - 1.);
    let pressure = if let Some((_, Some(_))) = site {
        paired * p.petal_length / (p.petal_length + p.pedicel)
    } else {
        0.
    };
    let floret_at = |i: usize| {
        let fraction = (p.florets - i as f64).min(1.0);
        let t = ((i as f64 + 0.5) / p.florets).min(1.0);
        let key = child(child(key, FLORET), i as u64);
        let scatter = 1.0 + p.scatter * (2.0 * unit(key, SIZE) - 1.0);
        let vigour = grown * fraction * (1.0 - p.taper * t) * scatter * (1. - 0.6 * pressure);
        let fruit = if fruit::active(p) {
            fruit::develop(p, key, now, vigour)
        } else {
            fruit::Ovary::default()
        };
        (t, key, vigour, fruit)
    };
    let count = p.florets.ceil() as usize;
    let mut moment = 0.;
    let mut widest = 0.0_f64;
    if fruit::active(p) && (p.rachis > 0. || bud.is_some()) {
        for i in 0..count {
            let (t, _, _, fruit) = floret_at(i);
            moment += fruit.load * t * p.rachis;
            widest = widest.max(fruit.scale);
        }
    }
    // A swelling sessile ovary grows into the bark at its proximal
    // pole. A longer stalk attenuates this contact. Move the seat of the
    // entire cluster so its joints stay together.
    let seat = bud.map_or(node.position, |b| {
        let mature = p.petal_length * p.ovary_expansion;
        let r = mature * widest;
        if r == 0. {
            return b.seat;
        }
        // A bark facet can stand farther in than the entire young ovary.
        // Let sessile fruit emerge from a mature-sized seat. Ease it in
        // below drawable scale and out across one radius of stalk.
        let sessile = smooth(1. - reach(p) / r) * smooth(widest / LEAST);
        let socket = 0.40 * mature * p.axial_expansion * sessile;
        let overlap = 0.30 * r * r / (r + p.pedicel + p.rachis);
        let depth = overlap.min(r * p.axial_expansion).max(socket);
        // A flexing pedicel pulls a short-stalked ovary out of its
        // socket. Sessile and already external seats stay fixed.
        let pull = fruit::load(r, p.axial_expansion) * p.pedicel * sessile;
        let depth = depth * (1. - fruit::flex(pull));
        b.seat - heading * depth.min(b.radius)
    });
    // Transport the unloaded radial frame as the axis bends. Choosing
    // another perpendicular from the loaded tangent would flip a cluster
    // when the least aligned coordinate changes.
    let unloaded = (moment > 0.).then(|| Axis::laid(seat, heading, p));
    let heading = fruit::sag(heading, moment, key);
    let encode = |v: f64| (v * 255.).round() as u8;
    let decoded = |v: f64| f64::from(encode(v)) / 255.;
    let emergence = if bud.is_some() {
        decoded(grown)
    } else if p.axillary_share > 0. {
        decoded(1. - p.axillary_share)
    } else {
        1.
    };
    if emergence == 0. {
        return Ok(());
    }
    let axis = Axis::laid(seat, heading, p);
    let low = ground.filter(|g| !g.clears(seat));
    let mut span = low.map(|_| ground::Span::of(seat, &axis.points));
    let first = out.len();
    let (mut largest, mut swollen) = (0.0_f64, 0.0_f64);
    let roll = TAU * unit(key, ROLL);
    // Where floret `i` leaves the axis, its radial direction about it and the
    // way its stalk starts out, `lean` degrees off it and `jitter` round it.
    let sets_out = |i: usize, t: f64, (lean, jitter): (f64, f64), ripening: f64| {
        let (at, tangent) = axis.at(t);
        let normal = if let Some(initial) = &unloaded {
            let (_, from) = initial.at(t);
            let n = from.perpendicular();
            let bisector = from + tangent;
            or(
                n - bisector * (n.dot(tangent) / (1. + from.dot(tangent)).max(1e-12)),
                n,
            )
        } else {
            tangent.perpendicular()
        };
        // The golden angle about the axis, from the bloom's own roll.
        let turn = roll + i as f64 * PI * (3.0 - 5f64.sqrt()) + jitter;
        let (radial, spread) = if let Some((_, Some(up))) = site {
            // Open a pair across the blade, so neither pedicel dives back
            // into it. More ranks unwind towards the ordinary golden spiral.
            let across = or(up.cross(tangent), normal);
            let spiral = smooth(p.florets - 2.);
            let theta = (i as f64 + 0.125 * (1. - paired)) * PI * (1. - spiral) + turn * spiral;
            let spread = lean + (90. - lean) * 0.30 * pressure;
            (across.rotate(tangent, theta), spread)
        } else {
            (normal.rotate(tangent, turn), lean)
        };
        // As crowded ovaries expand, distal pedicels fan into the
        // space ahead of the axis. One flower has no neighbours.
        let crowd = smooth((p.florets - 1.) / p.florets) * smooth(ripening);
        let fan = 1. - crowd * t.powi(3);
        let (s, c) = (spread * fan).to_radians().sin_cos_fixed();
        (at, radial, or(tangent * c + radial * s, tangent))
    };
    // A stalk's length as a share of the longest, in the steps the organ's
    // state keeps it in.
    let length_of = |floret: u64| {
        let share = 1. - p.pedicel_variation * unit(floret, FLORET_STALK);
        decoded(emergence * share) / emergence
    };
    let settled = (p.spread_variation > 0.).then(|| {
        let shoot = match (bud, node.parent) {
            (Some(_), Some(q)) => {
                let along = or(node.position - tree.nodes[q as usize].position, Vec3::Y);
                [along, -along]
            }
            _ => [-heading; 2],
        };
        let (rise, radius) = umbel::rim(p);
        let mut flowers: Vec<_> = (0..count)
            .map(|i| {
                let (t, floret, vigour, fruit) = floret_at(i);
                let (at, _, toward) = sets_out(i, t, umbel::lean(p, floret, i), fruit.scale);
                umbel::Flower {
                    at: seat.lerp(at, emergence),
                    toward,
                    rim: p.pedicel * length_of(floret) * emergence + rise * vigour,
                    radius: radius * vigour,
                }
            })
            .collect();
        umbel::settle(&mut flowers, &shoot);
        flowers
    });
    for i in 0..count {
        let (t, floret, vigour, fruit) = floret_at(i);
        let opening_u = unit(floret, OPENING);
        let petals = if opening_draws.is_some() {
            vigour
        } else {
            vigour * season(p, now, opening_u)
        };
        let size = petals.max(fruit.scale);
        largest = largest.max(size);
        swollen = swollen.max(fruit.scale);
        if size < LEAST {
            continue;
        }
        let (at, radial, initial) = sets_out(i, t, (p.spread, 0.), fruit.scale);
        let initial = settled.as_ref().map_or(initial, |flowers| {
            or(initial.lerp(flowers[i].toward, p.spread_variation), initial)
        });
        let torque = fruit.load * p.pedicel;
        let mut stalk = fruit::sag(initial, torque, floret);
        if let Some(b) = bud.filter(|_| torque > 0.) {
            // A loaded ovary rests against the supporting limb. Allow
            // its swelling shoulder room before the axis hangs plumb.
            let radius = p.petal_length * p.ovary_expansion * fruit.scale;
            let lever = reach(p) + 0.5 * radius * p.axial_expansion;
            let support = radius / lever * fruit::flex(torque);
            stalk = or(stalk + b.outward * support, initial);
        }
        let length = length_of(floret);
        let point = at + stalk * (p.pedicel * length);
        let point = if bud.is_some() || p.axillary_share > 0. {
            seat.lerp(point, emergence)
        } else {
            point
        };
        if developmental {
            data.push([
                encode(petals / size),
                encode(fruit.scale / size),
                encode(fruit.ripe),
                encode(emergence * length),
            ]);
        }
        let face = or(radial.cross(stalk), stalk.perpendicular());
        // Turn local +X toward gravity in the floret plane. Keep the
        // original roll when gravity lies along the stalk.
        let side = stalk.cross(face);
        let face = if p.bilateral_symmetry > 0.0 && side.y.hypot(face.y) > 1e-12 {
            face.rotate(stalk, p.bilateral_symmetry * face.y.atan2_fixed(-side.y))
        } else {
            face
        };
        out.push((matrix(point, stalk, face, size)?, false));
        if let Some(draws) = opening_draws.as_deref_mut() {
            draws.push(opening_u as f32);
        }
        if let (Some(span), Some(g)) = (span.as_mut(), low) {
            let m = &out[out.len() - 1].0;
            let skin = encode(fruit.scale / size);
            if skin == 0 {
                span.floret(seat, (at, g.tube), m, &g.corners);
            } else {
                let petals = g
                    .corners
                    .map(|c| c * (f64::from(encode(petals / size)) / 255.));
                let skin = g.skin.map(|c| c * (f64::from(skin) / 255.));
                span.floret(seat, (at, g.tube), m, &petals);
                span.floret(seat, (at, g.tube), m, &skin);
            }
        }
    }
    let mut stalk_share = encode(emergence);
    if let (Some(span), Some(g)) = (span, low) {
        // The entire cluster eases out of petal rest. A single floret
        // shedding its petals cannot give its tiny ovary full leverage.
        let loaded = if bud.is_some() {
            1.
        } else {
            smooth(swollen / largest.max(LEAST))
        };
        let clearance = ground::rest(seat, &span, &mut out[first..], g.step, 1. - loaded);
        if loaded > 0. && clearance < 1. {
            stalk_share = (emergence * clearance * 255.).floor() as u8;
            if stalk_share == 0 {
                out.truncate(first);
                data.truncate(first);
                if let Some(draws) = opening_draws.as_deref_mut() {
                    draws.truncate(first);
                }
                return Ok(());
            }
            let share = f64::from(stalk_share) / (255. * emergence);
            for ((m, _), state) in out[first..].iter_mut().zip(&mut data[first..]) {
                let origin = Vec3::new(m[12].into(), m[13].into(), m[14].into());
                let point = seat.lerp(origin, share);
                (m[12], m[13], m[14]) = (point.x as f32, point.y as f32, point.z as f32);
                for c in &mut m[..12] {
                    *c *= share as f32;
                }
                state[3] = encode(f64::from(state[3]) / 255. * share);
            }
        }
    }
    // The rachis the florets stand on, where any does: at the tip along the
    // shoot, its scale the seat's radius the rachis tapers from.
    if out.len() > first && p.rachis > 0.0 {
        let face = heading.perpendicular();
        let radius = bud.map_or(node.radius, |b| b.radius.min(p.pedicel_width * 3.));
        out.push((matrix(seat, heading, face, radius)?, true));
        if let Some(draws) = opening_draws.as_deref_mut() {
            draws.push(-1.0);
        }
        if developmental {
            data.push([0, 0, 0, stalk_share]);
        }
    }
    Ok(())
}

/// The lowest point of the rachis the renderer rebuilds for the seat at
/// `seat` along `heading`, `radius` thick there (`stalk.wgsl`'s
/// `rachis_vertex`): the axis's points, each its radius below it, the
/// radius tapering to the pedicel's half width at the tip. The CPU's mirror
/// of what the renderer draws, for the ground's measure (fn-301 R4).
pub fn rachis_low(p: &BloomParams, seat: Vec3, heading: Vec3, radius: f64) -> f64 {
    let axis = Axis::laid(seat, heading, p);
    let end = 0.5 * p.pedicel_width;
    (axis.points.iter().enumerate())
        .map(|(k, a)| a.y - (radius + (end - radius) * k as f64 / SEGMENTS as f64))
        .fold(f64::INFINITY, f64::min)
}

/// The inflorescence's axis: a polyline from the tip that leaves along the
/// shoot and turns toward hanging (droop 1) or standing (droop -1).
struct Axis {
    points: [Vec3; SEGMENTS + 1],
    tangents: [Vec3; SEGMENTS],
}

impl Axis {
    fn laid(base: Vec3, heading: Vec3, p: &BloomParams) -> Self {
        let toward = if p.droop >= 0.0 { -Vec3::Y } else { Vec3::Y };
        let mut points = [base; SEGMENTS + 1];
        let mut tangents = [heading; SEGMENTS];
        let step = p.rachis / SEGMENTS as f64;
        for k in 0..SEGMENTS {
            let along = (k as f64 + 0.5) / SEGMENTS as f64;
            // Most of the turn is taken near the base, as a catkin hangs.
            let turned = p.droop.abs() * (1.0 - (1.0 - along).powi(3));
            tangents[k] = or(heading.lerp(toward, turned), toward);
            points[k + 1] = points[k] + tangents[k] * step;
        }
        Self { points, tangents }
    }

    /// The point a share `t` along the axis, and its tangent there, which
    /// turns smoothly between the segments' midpoints.
    fn at(&self, t: f64) -> (Vec3, Vec3) {
        let x = t.clamp(0.0, 1.0) * SEGMENTS as f64;
        let k = (x as usize).min(SEGMENTS - 1);
        let point = self.points[k].lerp(self.points[k + 1], x - k as f64);
        let mid = x - 0.5;
        let j = (mid.max(0.0) as usize).min(SEGMENTS - 2);
        let share = (mid - j as f64).clamp(0.0, 1.0);
        let tangent = self.tangents[j].lerp(self.tangents[j + 1], share);
        (point, or(tangent, self.tangents[k]))
    }
}

/// A floret's transform: its axis along the stalk, its first petal's face
/// toward `face`, at `size` of the element.
fn matrix(point: Vec3, axis: Vec3, face: Vec3, size: f64) -> Result<[f32; 16]> {
    let side = axis.cross(face);
    let m = [
        side.x * size,
        side.y * size,
        side.z * size,
        0.,
        axis.x * size,
        axis.y * size,
        axis.z * size,
        0.,
        face.x * size,
        face.y * size,
        face.z * size,
        0.,
        point.x,
        point.y,
        point.z,
        1.,
    ]
    .map(|v| v as f32);
    if !m.iter().all(|v| v.is_finite()) {
        return Err(Error::ResourceLimit("bloom transform overflow"));
    }
    Ok(m)
}

mod corolla;
mod fruit;
mod ground;
mod petal;
mod stalk;
mod umbel;
#[cfg(test)]
use stalk::{PEDICEL, RACHIS as RACHIS_VERTEX, RACHIS_LEVEL, RACHIS_LEVELS, RIBBON, RINGS, SIDES};
#[cfg(test)]
mod axil_tests;
#[cfg(test)]
mod notch_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod umbel_tests;
