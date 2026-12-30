//! One continued leaflet, shared by frond placements and compound sprays.
//! Its connector stays last until the primary rachis has copied the blade.
use super::{CanopyParams, Crown, Element, ElementParams, LeafShare, Level};
use crate::{math::Vec3, memory::reserve, tree::Tree, Error, Result};

mod lobes;
mod pinnule;

const STORE: &str = "secondary rachis";
/// How many blades more a leaflet bears to its length over its width when
/// they are wholly divided in turn, beside the three of undivided ones.
const SLIMMER: f64 = 1.5;

pub(crate) fn active(p: &CanopyParams, leaf: &ElementParams) -> bool {
    !leaf.card && divides(p)
}

/// Whether the canopy's own rows divide the leaflets, on any leaf but a card.
pub(crate) fn divides(p: &CanopyParams) -> bool {
    p.pinna_continuation > 0.
        && p.leaflet_count >= 2.
        && p.rachis_length > 0.
        && !(p.acanthophylls > 0. && p.acanthophyll_length > 0.)
}

/// How far each leaflet has become an axis with blades of its own.
fn divided(p: &CanopyParams) -> f64 {
    p.pinna_continuation.min(1.)
}

/// How far those blades divide in their turn: what the row says past one.
fn lobed(p: &CanopyParams) -> f64 {
    (p.pinna_continuation - 1.).max(0.)
}

/// A single stream cannot distinguish the blades of a mixed crown or
/// the strips of an establishing frond from its mature neighbours.
pub(crate) fn frond(tree: &Tree, p: &CanopyParams, leaf: &ElementParams) -> Result<bool> {
    if !active(p, leaf) || p.rosette_fronds <= 0. || p.cauline > 0. {
        return Ok(false);
    }
    super::canopy_rows(*p, None)?;
    let crown = Crown::of(tree, p);
    Ok(crown.serials().all(|s| crown.pinnate(s as f64) >= 1.))
}

fn projected(e: &Element, end: usize) -> f64 {
    e.indices[..end]
        .chunks_exact(3)
        .map(|tri| {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| e.positions[i as usize]);
            (b - a).cross(c - a).z.abs()
        })
        .sum()
}

/// Largest distance of a removed vertex from the retained triangles, in
/// metres before the primary leaflet and spray scales are applied.
fn deviation(points: &[Vec3], positions: &[Vec3], triangles: &[[u32; 3]]) -> f64 {
    let kept: Vec<_> = triangles
        .iter()
        .filter(|t| !collapsed(positions, t))
        .map(|t| t.map(|i| positions[i as usize]))
        .collect();
    let off = |p: &Vec3| {
        let each = kept
            .iter()
            .map(|&[a, b, c]| super::levels::distance_to_triangle(*p, a, b, c));
        each.fold(f64::INFINITY, f64::min)
    };
    points.iter().map(off).fold(0., f64::max)
}

/// Whether a triangle has no area at the precision its corners are stored at.
fn collapsed(positions: &[Vec3], triangle: &[u32; 3]) -> bool {
    let [a, b, c] = triangle.map(|i| {
        let v = positions[i as usize];
        Vec3::new(v.x as f32 as f64, v.y as f32 as f64, v.z as f32 as f64)
    });
    (b - a).cross(c - a).length_squared() == 0.
}

/// The pinna's strip carries its projected area. What it loses is the
/// space between neighbouring blades, not the full reach of their tips.
/// Measure the clear gap along the rank between two blades, each its foot,
/// a row's left and right and its tip, and weigh it by the smaller of the
/// two visible lengths so the birth of a pair at the tip contributes
/// continuously from zero.
fn gap(lower: [Vec3; 4], upper: [Vec3; 4]) -> (f64, f64) {
    let tangent = (upper[0] - lower[0]).normalized();
    let along = |v: Vec3| (v - lower[0]).dot(tangent);
    let near = along(upper[1]).min(along(upper[2]));
    let clear = near - along(lower[1]).max(along(lower[2]));
    let length = |b: [Vec3; 4]| b[3].distance(b[0]);
    (clear.max(0.), length(upper).min(length(lower)))
}

/// The existing sections become the pinna. Their middle column belongs
/// to the material midrib even when the cup or roll is non-zero.
fn axis(
    e: &mut Element,
    leaf: &ElementParams,
    d: f64,
    strip: bool,
    peg: Option<f64>,
) -> Vec<(f64, Vec3)> {
    let anatomy = e.anatomy.as_ref().unwrap();
    anatomy
        .sections
        .iter()
        .map(|r| {
            let t = e.coords[2 * r.start] as f64;
            let centre = e.positions[r.start + r.len() / 2];
            let at = centre - Vec3::Z * (0.12 * d * leaf.length * t * t);
            let scale = if strip {
                1.
            } else {
                1. - d + 0.05 * d * (1. - 0.75 * t)
            };
            for (i, v) in e.positions[r.clone()].iter_mut().enumerate() {
                // A frond's peg continues through the lamina. Its width
                // tapers by half independently of the blade's pointed outline.
                if let Some(radius) = peg.filter(|_| r.len() > 1) {
                    let side = 2. * i as f64 / (r.len() - 1) as f64 - 1.;
                    *v = at + (*v - centre) * (1. - d) + Vec3::X * (side * radius * (1. - 0.5 * t));
                } else {
                    *v = at + (*v - centre) * scale;
                }
            }
            // The remaining lamina flexes. A bare axis must stay rigid
            // at the same stations as its pinnules, including on the strip.
            for coord in &mut e.coords[2 * r.start..2 * r.end] {
                *coord *= (1. - d) as f32;
            }
            (t, at)
        })
        .collect()
}

/// Give the strip that stands for the pinna its outline, as wide at each
/// station as the small blades there are long, and the steps of that outline.
fn narrow(strip: &mut Element, leaf: &ElementParams, p: &CanopyParams) {
    let d = divided(p);
    for r in &strip.anatomy.as_ref().unwrap().sections {
        let row = &mut strip.positions[r.clone()];
        let half = row.iter().fold(0., |most: f64, v| most.max(v.x.abs()));
        if half > 0. {
            let own = 0.5
                * leaf.width
                * pinnule::vigour(
                    p,
                    super::leaflet::number(strip.coords[2 * r.start].into(), p),
                );
            for v in row {
                v.x *= 1. - d + d * own / half;
            }
        }
    }
    let sections = &strip.anatomy.as_ref().unwrap().sections;
    (strip.level_indices, strip.levels) =
        super::levels::build(&strip.positions, &strip.indices, sections, &[]);
}

/// Widen the two point fans to meet the first and last transverse sections.
/// Their centre vertices still belong to the original axial line.
fn ends(e: &mut Element, radius: f64) {
    let sections = &e.anatomy.as_ref().unwrap().sections;
    let last = sections.len() - 1;
    for (i, row, width) in [(0, 1, radius), (last, last - 1, radius * 0.5)] {
        let pivot = sections[i].start;
        let edge = &sections[row];
        let left = edge.start as u32;
        let right = edge.end as u32 - 1;
        let a = e.positions.len() as u32;
        for sign in [-1., 1.] {
            e.positions
                .push(e.positions[pivot] + Vec3::X * (sign * width));
            e.coords.extend_from_within(2 * pivot..2 * pivot + 2);
        }
        let p = pivot as u32;
        e.indices.extend(if i == last {
            [p, a, left, p, right, a + 1]
        } else {
            [p, left, a, p, a + 1, right]
        });
    }
}

fn station(axis: &[(f64, Vec3)], t: f64) -> (Vec3, Vec3) {
    let i = axis.partition_point(|(u, _)| *u < t);
    let (u, a) = axis[i - 1];
    let (v, b) = axis[i];
    let f = (t - u) / (v - u);
    let tangent =
        |k: usize| (axis[(k + 1).min(axis.len() - 1)].1 - axis[k.saturating_sub(1)].1).normalized();
    (
        a + (b - a) * f,
        (tangent(i - 1) * (1. - f) + tangent(i) * f).normalized(),
    )
}

/// Level ranges address the joined list, including both sides of the
/// disjoint transition. Count its storage before expanding a long rank.
fn check_indices(
    e: &Element,
    face: usize,
    (pairs, rows): (usize, &pinnule::Rows),
    count: usize,
    corners: usize,
) -> Result<()> {
    let blades = count as u64;
    // A compound has the original peg, a rachis and a stalk per leaflet.
    let stalks = if count == 1 { 1 } else { 2 + blades };
    let detail = |per_pair: u64| {
        blades * ((face + 3 * corners) as u64 + per_pair * pairs as u64)
            + stalks * (e.indices.len() - face) as u64
    };
    let slots = e.levels.len();
    let mut total = detail(2 * rows.indices() as u64);
    if slots >= 3 {
        total += detail(2 * rows.coarse_indices() as u64);
    }
    if rows.detailed() {
        total += detail(42) + detail(2 * rows.lobed_indices() as u64);
    }
    let proxies = slots.saturating_sub(if slots >= 3 { 2 } else { 1 });
    for level in &e.levels[..proxies] {
        total += blades * level.indices.len() as u64 + stalks * 12;
    }
    if total > u32::MAX as u64 {
        return Err(Error::Memory {
            store: STORE,
            needed: total * 4,
        });
    }
    Ok(())
}

/// The leaf of `count` leaflets whose blades divide again, `e` the blade
/// before it does. What a divided blade counts for is taken on one mesh,
/// whatever `leaf` is drawn with.
pub(crate) fn divide(
    e: Element,
    leaf: &ElementParams,
    p: &CanopyParams,
    count: usize,
) -> Result<Element> {
    drawn(e, leaf, p, count, true)
}

/// One side of a leaflet of `leaf` that divides again, before and after its
/// margin is cut, in square metres: what is left of its own blade counts as
/// that did, its small blades as they are drawn, and its stalk by its outline.
fn area(leaf: &ElementParams, p: &CanopyParams) -> Result<[f64; 2]> {
    let one = ElementParams {
        // As many as the most lobes a leaf may have need.
        axial_segments: 17,
        cross_segments: 4,
        ..*leaf
    };
    let whole = super::build_element(one)?;
    let [all, within, stalk] = whole.parts().expect("a card divides no further");
    let face = whole.anatomy.as_ref().map_or(0, |a| a.indices.end);
    let own = whole.surface_of(&whole.indices[..face]);
    let e = drawn(whole, &one, p, 1, false)?;
    let end = e.anatomy.as_ref().map_or(face, |a| a.indices.end);
    let left = e.surface_of(&e.indices[..face]) * all / own;
    let small = e.surface_of(&e.indices[face..end]);
    let cut = (1. - divided(p)) * (1. - within / all);
    Ok([left, left * (1. - cut)].map(|blade| blade + small + stalk))
}

/// Divide only the blade. Keep connector indices and level addresses
/// consistent while its vertex range grows, then assemble the whole leaf.
/// A leaf not `counted` is the one mesh the others' area is taken on.
fn drawn(
    mut e: Element,
    leaf: &ElementParams,
    p: &CanopyParams,
    count: usize,
    counted: bool,
) -> Result<Element> {
    let d = divided(p);
    // Blades that divide in turn are slimmer, so more of them find room.
    let q = 1. + (3. + SLIMMER * lobed(p)) * leaf.length / leaf.width;
    let pairs = q.ceil() as usize - 1;
    let a = e.anatomy.as_ref().unwrap();
    let (blade, face) = (a.vertices.end, a.indices.end);
    // As with a new pair, omit the corners if they coincide at storage precision.
    let peg = (p.rosette_fronds > 0.)
        .then_some(d * e.positions[blade].x)
        .filter(|&radius| (0.5 * radius) as f32 > 0.);
    let corners = if peg.is_some() { 4 } else { 0 };
    let mut rows = pinnule::Rows::new(leaf, p, (q, peg.unwrap_or(0.)));
    check_indices(&e, face, (pairs, &rows), count, corners)?;
    let area = match counted {
        true => Some(area(leaf, p)?),
        false => None,
    };
    // The leaf's own ladder says how many steps there are to share out.
    let slots = e.levels.len();
    let mut strip = e.clone();
    let line = axis(&mut e, leaf, d, false, peg);
    e.positions.truncate(blade);
    e.coords.truncate(2 * blade);
    e.indices.truncate(face);
    let vertices = strip.positions.len() + corners + 2 * rows.stride() * pairs;
    let indices = strip.indices.len() + 3 * corners;
    reserve(&mut e.positions, vertices, STORE)?;
    reserve(&mut e.coords, 2 * vertices, STORE)?;
    reserve(&mut e.indices, indices + 2 * rows.indices() * pairs, STORE)?;
    if let Some(radius) = peg {
        ends(&mut e, radius);
    }
    let mut steps = pinnule::Steps::default();
    let lobed = 2 * rows.lobed_indices();
    for (list, each) in [
        (&mut steps.coarse, 2 * rows.coarse_indices()),
        (&mut steps.plain, 42),
        (&mut steps.lobed, lobed),
    ] {
        reserve(list, indices + each * pairs, STORE)?;
        list.extend_from_slice(&e.indices);
    }
    if rows.lobes.is_some() {
        // Where the lobes are gone the axis has no more stations than the
        // leaf's own coarse level.
        let range = &e.levels[1.min(slots - 1)].indices;
        let level = &e.level_indices[range.start as usize..range.end as usize];
        let inner = |t: &&[u32; 3]| t.iter().all(|&i| (i as usize) < blade);
        let axis: Vec<u32> = level
            .as_chunks::<3>()
            .0
            .iter()
            .filter(inner)
            .flatten()
            .copied()
            .collect();
        for list in [&mut steps.coarse, &mut steps.plain] {
            list.splice(..face, axis.iter().copied());
        }
    }
    // Drawn once to see how far out the coarser steps' own corners stand.
    if counted && rows.lobes.is_some() {
        let (mut trial, mut tried) = (e.clone(), steps.clone());
        pinnule::draw(&mut trial, leaf, p, &line, (q, &rows), &mut tried);
        let lists = [&tried.lobed, &tried.plain, &tried.coarse];
        let out = [0, 1, 2].map(|k| super::cover::out(&trial, lists[k], &tried.own[k]));
        rows.lobes.iter_mut().for_each(|l| l.out = out);
    }
    pinnule::draw(&mut e, leaf, p, &line, (q, &rows), &mut steps);
    narrow(&mut strip, leaf, p);
    let projected_area = projected(&strip, face);
    let near_area = projected(&e, e.indices.len());
    axis(&mut strip, leaf, d, true, None);
    // The last nonzero UV marks the end of the shadow-casting tissue.
    // Keep the strip tip distinguishable from its peg even at zero flex.
    strip.coords[2 * blade - 1] = d as f32 * f32::EPSILON;
    // A rolled two-column section can project edge-on. Measure the
    // width in the leaf plane before scaling to avoid magnifying roundoff.
    if projected_area > 0. {
        for v in &mut strip.positions[..blade] {
            v.x = v.x / projected_area * near_area;
        }
    }
    let extra = (e.positions.len() - blade) as u32;
    let full = e.anatomy.as_mut().unwrap();
    // Margin cuts belong to the original lamina. At full division each
    // pinnule carries its own outline in geometry, with a shorter UV span.
    let [_, _, _, _, lobes, rays, teeth, .., basal, tip] = &mut full.outline;
    for depth in [lobes, rays, teeth, basal, tip] {
        *depth *= (1. - d) as f32;
    }
    let borne = 2. * (q - 1.) * count as f64;
    full.blades = (1. + d * (borne - 1.).max(0.)) as f32;
    full.vertices.end = e.positions.len();
    full.indices.end = e.indices.len();
    e.positions.extend_from_slice(&strip.positions[blade..]);
    e.coords.extend_from_slice(&strip.coords[2 * blade..]);
    let connector = strip.indices[face..].iter().map(|i| i + extra);
    for list in [
        &mut e.indices,
        &mut steps.lobed,
        &mut steps.plain,
        &mut steps.coarse,
    ] {
        list.extend(connector.clone());
    }

    let mut levels = Vec::new();
    let mut buffer = Vec::new();
    let stored = steps.coarse.len() + steps.plain.len() + steps.lobed.len();
    reserve(&mut buffer, stored.saturating_add(e.indices.len()), STORE)?;
    // Coarsest first: a few triangles a blade, then its plain outline where
    // the finest has rows beyond it, then its lobes as one triangle each.
    let finer = rows.detailed() && steps.plain_error > 0.;
    let coarse = slots >= 3 && steps.coarse_error > if finer { steps.plain_error } else { 0. };
    let lobes = finer && steps.lobed_error > 0. && steps.lobed_error < steps.plain_error;
    let coarser = [
        (coarse, steps.coarse, steps.coarse_error),
        (finer, steps.plain, steps.plain_error),
        (lobes, steps.lobed, steps.lobed_error),
    ];
    let mut near_error: f64 = 0.;
    for (_, list, deviation) in coarser.into_iter().filter(|step| step.0) {
        let start = buffer.len() as u32;
        buffer.extend(list);
        levels.push(Level {
            indices: start..buffer.len() as u32,
            deviation,
        });
        near_error = near_error.max(deviation);
    }
    let start = buffer.len() as u32;
    buffer.extend_from_slice(&e.indices);
    levels.push(Level {
        indices: start..buffer.len() as u32,
        deviation: 0.,
    });
    e.level_indices = buffer;
    e.levels = levels;
    if let Some([all, within]) = area {
        let side = all / e.surface();
        let within = within / all;
        e.anatomy.as_mut().unwrap().share = LeafShare { side, within };
    }
    let assemble = |e| -> Result<Element> {
        #[cfg(feature = "geometry")]
        if count > 1 {
            return super::compound(e, leaf, p, count);
        }
        Ok(e)
    };
    let mut near = assemble(e)?;
    if slots > 1 {
        // A full disjoint copy, stalks included, for Forest's partner morph.
        // Match the summed area seen along the local face of the pinna.
        let mut far = assemble(strip)?;
        // The plain step and the lobes stand beside the leaf's own ladder, not
        // in it.
        let beside = usize::from(finer) + usize::from(lobes);
        far.levels.truncate(slots + beside - near.levels.len());
        let offset = near.positions.len() as u32;
        let vertices = near.positions.len() + far.positions.len();
        reserve(&mut near.positions, vertices, STORE)?;
        reserve(&mut near.coords, vertices.saturating_mul(2), STORE)?;
        near.positions.extend(far.positions);
        near.coords.extend(far.coords);
        let mut joined = Vec::new();
        reserve(
            &mut joined,
            far.level_indices.len() + near.level_indices.len(),
            STORE,
        )?;
        let mut floor = steps.gap.max((near_error as f32).next_up() as f64);
        for level in far.levels.iter_mut().rev() {
            level.deviation = level.deviation.max(floor);
            floor = level.deviation * 2.;
        }
        for level in &mut far.levels {
            let start = joined.len() as u32;
            let range = level.indices.start as usize..level.indices.end as usize;
            joined.extend(far.level_indices[range].iter().map(|i| i + offset));
            if count == 1 {
                joined.extend(far.indices[face..face + 12].iter().map(|i| i + offset));
            }
            level.indices = start..joined.len() as u32;
        }
        let shift = joined.len() as u32;
        for level in &mut near.levels {
            level.indices = level.indices.start + shift..level.indices.end + shift;
        }
        joined.extend(near.level_indices);
        far.levels.extend(near.levels);
        near.level_indices = joined;
        near.levels = far.levels;
    }
    Ok(near)
}

#[cfg(all(test, feature = "geometry"))]
mod tests;
