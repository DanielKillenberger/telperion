//! One continued leaflet, shared by frond placements and compound sprays.
//! Its connector stays last until the primary rachis has copied the blade.
use super::{outline, CanopyParams, Crown, Element, ElementParams, Level};
use crate::{
    math::{Transcendental, Vec3},
    memory::reserve,
    tree::Tree,
    Error, Result,
};

const STORE: &str = "secondary rachis";

pub(crate) fn active(p: &CanopyParams, leaf: &ElementParams) -> bool {
    p.pinna_continuation > 0.
        && !leaf.card
        && p.leaflet_count >= 2.
        && p.rachis_length > 0.
        && !(p.acanthophylls > 0. && p.acanthophyll_length > 0.)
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
fn deviation(points: &[Vec3], positions: &[Vec3], indices: &[u32]) -> f64 {
    points
        .iter()
        .map(|&p| {
            indices
                .chunks_exact(3)
                .map(|tri| {
                    let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| positions[i as usize]);
                    super::levels::distance_to_triangle(p, a, b, c)
                })
                .fold(f64::INFINITY, f64::min)
        })
        .fold(0., f64::max)
}

/// The pinna's strip carries its projected area. What it loses is the
/// space between neighbouring blades, not the full reach of their tips.
/// Measure the clear half-gap along the rank at each first transverse
/// section. Weight by the smaller of the two visible lengths so the
/// birth of a pair at the tip contributes continuously from zero.
fn gap(vertices: &[Vec3], d: f64) -> f64 {
    let (mut sum, mut weight) = (0., 0.);
    for pair in vertices.windows(18).step_by(12) {
        let delta = pair[12] - pair[0];
        let tangent = delta.normalized();
        let along = |i: usize| (pair[i] - pair[0]).dot(tangent);
        let clear = (along(13).min(along(14)) - along(1).max(along(2))).max(0.);
        let length = pair[17].distance(pair[12]).min(pair[5].distance(pair[0]));
        sum += clear * length;
        weight += length;
    }
    if weight > 0. {
        0.5 * d * sum / weight
    } else {
        0.
    }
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

const FINE: [u32; 12] = [0, 2, 1, 1, 2, 4, 1, 4, 3, 3, 4, 5];
// Reflect the diagonal as well as the margins. The renderer sums the
// adjacent faces at each vertex before applying the sheet's curl.
const REFLECTED: [u32; 12] = [0, 2, 1, 1, 2, 3, 3, 2, 4, 3, 4, 5];
const MID: [u32; 6] = [0, 2, 1, 1, 2, 5];

fn pinnules(
    e: &mut Element,
    leaf: &ElementParams,
    p: &CanopyParams,
    line: &[(f64, Vec3)],
    q: f64,
    middle: &mut Vec<u32>,
) {
    let h = leaf.length / q;
    let cover = outline::carrier(leaf);
    let margins = [1. / 3., 2. / 3.]
        .map(|u| outline::half_width(leaf, u, cover) / outline::effective_width(leaf));
    for j in 1..q.ceil() as usize {
        let t = j as f64 / q;
        let (at, run) = station(line, t);
        let n = Vec3::X.cross(run).normalized();
        let birth = (q - j as f64).min(1.);
        let vigour = p.pinna_continuation
            * birth
            * birth
            * (3. - 2. * birth)
            * (1. - 0.55 * t)
            * (1. - p.leaflet_taper * (1. - t));
        let (length, width) = (0.62 * leaf.width * vigour, 0.84 * h * vigour);
        let (sin, cos) = ((60. + p.leaflet_pitch / 4.) * (1. - 0.2 * t))
            .to_radians()
            .sin_cos_fixed();
        for sign in [-1., 1.] {
            let direction = run * cos + Vec3::X * (sign * sin);
            let side = direction.cross(n);
            let mut vertices = [at; 6];
            for (k, v) in vertices.iter_mut().enumerate().skip(1) {
                let u = k.div_ceil(2) as f64 / 3.;
                *v = at + (direction * u - n * (0.10 * u * u)) * length;
                if k < 5 {
                    let half = margins[(k - 1) / 2] * width;
                    let x = if k % 2 == 1 { -half } else { half };
                    *v = *v + side * x + n * (leaf.cup * half);
                }
            }
            // A birth can be smaller than one stored coordinate.
            let stored = vertices
                .map(|v| Vec3::new(v.x as f32 as f64, v.y as f32 as f64, v.z as f32 as f64));
            let collapsed = |tri: &[u32]| {
                let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| stored[i as usize]);
                (b - a).cross(c - a).length_squared() == 0.
            };
            let fine = if sign < 0. { REFLECTED } else { FINE };
            if fine.chunks_exact(3).any(collapsed) || MID.chunks_exact(3).any(collapsed) {
                continue;
            }
            let offset = e.positions.len() as u32;
            e.positions.extend(vertices);
            // leaf_surface_curl works in metres (68 mm axial, 30 mm
            // transverse). Its displacement must vanish with the blade.
            let reach = (length / (length + 0.068)) as f32;
            let margin = (sign * width / (width + 0.030)) as f32;
            e.coords.extend([0., 0.]);
            for u in [reach / 3., 2. * reach / 3.] {
                e.coords.extend([u, -margin, u, margin]);
            }
            e.coords.extend([reach, 0.]);
            e.indices.extend(fine.map(|i| offset + i));
            middle.extend(MID.map(|i| offset + i));
        }
    }
}

/// Level ranges address the joined list, including both sides of the
/// disjoint transition. Count its storage before expanding a long rank.
fn check_indices(
    e: &Element,
    face: usize,
    pairs: usize,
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
    let mut total = detail(24);
    if slots >= 3 {
        total += detail(12);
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

/// Divide only the blade. Keep connector indices and level addresses
/// consistent while its vertex range grows, then assemble the whole leaf.
pub(crate) fn divide(
    mut e: Element,
    leaf: &ElementParams,
    p: &CanopyParams,
    count: usize,
) -> Result<Element> {
    let d = p.pinna_continuation;
    let q = 1. + 3. * leaf.length / leaf.width;
    let pairs = q.ceil() as usize - 1;
    let a = e.anatomy.as_ref().unwrap();
    let (blade, face) = (a.vertices.end, a.indices.end);
    // As with a new pair, omit the corners if they coincide at storage precision.
    let peg = (p.rosette_fronds > 0.)
        .then_some(d * e.positions[blade].x)
        .filter(|&radius| (0.5 * radius) as f32 > 0.);
    let corners = if peg.is_some() { 4 } else { 0 };
    check_indices(&e, face, pairs, count, corners)?;
    let mut strip = e.clone();
    let line = axis(&mut e, leaf, d, false, peg);
    e.positions.truncate(blade);
    e.coords.truncate(2 * blade);
    e.indices.truncate(face);
    let vertices = strip.positions.len() + corners + 12 * pairs;
    let indices = strip.indices.len() + 3 * corners;
    reserve(&mut e.positions, vertices, STORE)?;
    reserve(&mut e.coords, 2 * vertices, STORE)?;
    reserve(&mut e.indices, indices + 24 * pairs, STORE)?;
    if let Some(radius) = peg {
        ends(&mut e, radius);
    }
    let first = e.positions.len();
    let mut middle = Vec::new();
    reserve(&mut middle, indices + 12 * pairs, STORE)?;
    middle.extend_from_slice(&e.indices);
    pinnules(&mut e, leaf, p, &line, q, &mut middle);
    let projected_area = projected(&strip, face);
    let near_area = projected(&e, e.indices.len());
    let mid_error = e.positions[first..]
        .chunks_exact(6)
        .map(|v| deviation(&v[3..5], v, &MID))
        .fold(0., f64::max);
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
    let strip_error = gap(&e.positions[first..], d);
    let extra = (e.positions.len() - blade) as u32;
    let full = e.anatomy.as_mut().unwrap();
    // Margin cuts belong to the original lamina. At full division each
    // pinnule carries its own outline in geometry, with a shorter UV span.
    for depth in &mut full.outline[4..7] {
        *depth *= (1. - d) as f32;
    }
    full.vertices.end = e.positions.len();
    full.indices.end = e.indices.len();
    e.positions.extend_from_slice(&strip.positions[blade..]);
    e.coords.extend_from_slice(&strip.coords[2 * blade..]);
    let connector = strip.indices[face..].iter().map(|i| i + extra);
    e.indices.extend(connector.clone());
    middle.extend(connector);

    let slots = strip.levels.len();
    let mut levels = Vec::new();
    let mut buffer = Vec::new();
    reserve(
        &mut buffer,
        middle.len().saturating_add(e.indices.len()),
        STORE,
    )?;
    if slots >= 3 && mid_error > 0. {
        buffer.extend(middle);
        levels.push(Level {
            indices: 0..buffer.len() as u32,
            deviation: mid_error,
        });
    }
    let start = buffer.len() as u32;
    buffer.extend_from_slice(&e.indices);
    levels.push(Level {
        indices: start..buffer.len() as u32,
        deviation: 0.,
    });
    e.level_indices = buffer;
    e.levels = levels;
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
        far.levels.truncate(slots - near.levels.len());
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
        let mut floor = strip_error.max((mid_error as f32).next_up() as f64);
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
