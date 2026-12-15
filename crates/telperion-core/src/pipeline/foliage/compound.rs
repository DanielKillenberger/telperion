//! A compound leaf as one element (palmate-compound-and-fan-fronds): the
//! leaf a grown shoot carries, its blade divided into the leaflets the
//! canopy's rows state. A carried crown draws one element a spray, so the
//! grouping a frond makes of placements is made here of the element: one
//! petiole, the element's own connector, the leaf's rachis on from its end
//! and along it the leaflets `leaflet::leaflets` stands there, by the law
//! that draws a frond's. At no spread that is the pinnate leaf, its
//! leaflets strung along the rachis; at a whole one the palmate hand, every
//! leaflet leaving the rachis's end and what was rachis all petiole.
use super::{
    leaflet::{leaf_frame, leaflets, station, stations},
    organs,
    rosette::frame,
    CanopyParams, Element, Level,
};
use crate::{math::Vec3, memory::reserve, Result};

/// The leaflets a grown shoot's own leaf is drawn as, the plan's count and
/// the element's alike: none where the crown stands rosettes too, since a
/// mixed crown shares one blade with them, else the canopy's whole count,
/// one where it groups none.
pub(crate) fn hand(p: &CanopyParams, rosette_leaf_cap: f64) -> Option<usize> {
    (p.rosette_fronds <= 0. && rosette_leaf_cap <= 0.).then(|| organs::leaflets(p))
}

/// `base` with its blade drawn once for each of the `count` leaflets `p`
/// groups (`hand`), along the rachis that runs on from the end of its
/// connector; `base` itself for one. The stage holds the rows to their
/// rails before the count is read (`stage::leaf_element`), and a leaf the
/// machine cannot hold is refused by name. The element's own frame is the
/// leaf's: its petiole along +Y and its face to +Z, which is where a
/// leaflet's face is turned (`leaf_frame`) in place of the sky.
///
/// The rachis is the connector drawn again between each two of the leaf's
/// stations (`leaflet::stations`), free of any ground. An element with no
/// connector, a card, draws none, so its leaflets leave the one point, as
/// a placement's on wood do (fn-309).
///
/// The first leaflet keeps the base's own vertices, so the anatomy still
/// names one blade and the connector still follows it; every other is a
/// copy of the blade's vertices after them, and the rachis's after those.
/// A triangle that touches the blade is drawn for every leaflet, the
/// connector's own once and once more for each stretch of rachis.
pub(crate) fn compound(base: Element, p: &CanopyParams, count: usize) -> Result<Element> {
    if count < 2 {
        return Ok(base);
    }
    let whole = base.positions.len();
    let (blade, hastula) = match &base.anatomy {
        // The connector's far cap centre (`element::connector`).
        Some(a) => (a.vertices.end, base.positions[a.vertices.end + 9]),
        None => (whole, Vec3::ZERO),
    };
    let stalk = whole - blade;
    let (lift, _) = frame(Vec3::Y);
    // Where the rachis stands at share `t`: on from the connector's end,
    // bent by its arch, where the element has a connector to draw it with.
    let rachis = |t: f64| {
        let run = Vec3::Y * t + lift * (p.rachis_arch * t * t);
        hastula + run * if stalk > 0 { p.rachis_length } else { 0. }
    };
    let coords = base.coords.len() == 2 * whole;
    let mut positions = base.positions.clone();
    let mut texture = base.coords.clone();
    // The leaflets' room first: a count the machine cannot hold is refused
    // before a station of it is walked.
    reserve(&mut positions, whole + (count - 1) * blade, STORE)?;
    // The stretches of rachis, each between two stations that follow.
    let mut stretches: Vec<(f64, f64)> = Vec::new();
    if stalk > 0 {
        reserve(&mut stretches, 2 * count, STORE)?;
        let mut from = 0.;
        for to in stations(count, p, None).skip(1) {
            stretches.push((from, to));
            from = to;
        }
    }
    let drawn_vertices = whole + (count - 1) * blade + stretches.len() * stalk;
    reserve(&mut positions, drawn_vertices, STORE)?;
    if coords {
        reserve(&mut texture, 2 * drawn_vertices, STORE)?;
    }
    for (i, leaflet) in leaflets(hastula, Vec3::Y, (*p, None), count, None).enumerate() {
        // The leaf's own face in place of the sky, turned toward the fan's
        // surface as a frond's leaflet's is.
        let spread = p.leaflet_fan_spread;
        let toward = Vec3::Z * (1. - spread) + leaflet.surface * spread;
        let (face, side) = leaf_frame(leaflet.axis, toward, leaflet.run, Vec3::X);
        let share = leaflet.share.unwrap_or(1.0);
        let at = rachis(station(i, count, p, None).0);
        let stood =
            |v: Vec3| at + (side * v.x + leaflet.axis * (v.y - hastula.y) + face * v.z) * share;
        if i == 0 {
            for v in &mut positions[..blade] {
                *v = stood(*v);
            }
            continue;
        }
        positions.extend(base.positions[..blade].iter().map(|v| stood(*v)));
        if coords {
            texture.extend_from_slice(&base.coords[..2 * blade]);
        }
    }
    for (from, to) in &stretches {
        // The connector's near ring at the stretch's start, its far at its end.
        let moved = |v: &Vec3| {
            let end = rachis(if v.y > 0.5 * hastula.y { *to } else { *from });
            end + Vec3::new(v.x, 0., v.z)
        };
        positions.extend(base.positions[blade..].iter().map(moved));
        if coords {
            texture.extend_from_slice(&base.coords[2 * blade..]);
        }
    }
    // Every triangle of `source`, then leaflet `i`'s copy of each that
    // touches the blade and each stretch's copy of each that does not.
    let drawn = |source: &[u32], out: &mut Vec<u32>| {
        reserve(
            out,
            out.len() + source.len() * (count + stretches.len()),
            STORE,
        )?;
        out.extend_from_slice(source);
        let bladed = |triangle: &&[u32]| triangle.iter().any(|v| (*v as usize) < blade);
        for i in 1..count {
            let moved = (whole + (i - 1) * blade) as u32;
            for triangle in source.chunks_exact(3).filter(bladed) {
                out.extend(triangle.iter().map(|v| match (*v as usize) < blade {
                    true => v + moved,
                    false => *v,
                }));
            }
        }
        for j in 0..stretches.len() {
            let moved = (whole + (count - 1) * blade + j * stalk - blade) as u32;
            for triangle in source.chunks_exact(3).filter(|t| !bladed(t)) {
                out.extend(triangle.iter().map(|v| v + moved));
            }
        }
        Ok(())
    };
    let mut indices = Vec::new();
    drawn(&base.indices, &mut indices)?;
    let (mut level_indices, mut levels) = (Vec::new(), Vec::new());
    for level in &base.levels {
        let first = level_indices.len() as u32;
        let range = level.indices.start as usize..level.indices.end as usize;
        drawn(&base.level_indices[range], &mut level_indices)?;
        levels.push(Level {
            indices: first..level_indices.len() as u32,
            deviation: level.deviation,
        });
    }
    Ok(Element {
        positions,
        indices,
        coords: texture,
        level_indices,
        levels,
        ..base
    })
}

/// What a refused reserve names (`memory::reserve`).
const STORE: &str = "compound leaf";
