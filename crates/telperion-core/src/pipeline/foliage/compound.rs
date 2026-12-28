//! A compound leaf as one element (palmate-compound-and-fan-fronds): the
//! leaf a grown shoot carries, its blade divided into the leaflets the
//! canopy's rows state. A carried crown draws one element a spray, so the
//! grouping a frond makes of placements is made here of the element: one
//! petiole, the element's own connector, the leaf's rachis straight on from
//! its end and along it the leaflets `leaflet::leaflets` stands there, by
//! the law that draws a frond's. At no spread that is the pinnate leaf, its
//! leaflets strung along the rachis; at a whole one the palmate hand, every
//! leaflet leaving the rachis's end and what was rachis all petiole.
use super::{
    joined::{self, Segment},
    lamina::LeafShare,
    leaflet::{borne_as_spine, leaf_frame, leaflets, station},
    organs::by_shoot,
    outline, CanopyParams, Element, ElementParams, Level,
};
use crate::{math::Vec3, memory::reserve, Result};

/// A grown shoot's own leaf, which its drawing and its plan read alike: the
/// rows with the whole leaflets it groups, one where it groups none, and the
/// blade each is built as. Between two whole counts that blade is longer or
/// shorter (`joined::whole`), and is built so, that its area is read from its
/// own outline. None where the twigs bear no shoot (`by_shoot`).
pub(crate) fn hand(
    p: &CanopyParams,
    leaf: &ElementParams,
) -> Option<(CanopyParams, ElementParams)> {
    let shoots = by_shoot(p);
    let grouped = p.leaflet_count > 1. && p.rachis_length > 0.;
    let rows = |leaflet_count| CanopyParams {
        leaflet_count,
        ..*p
    };
    let meant = match grouped {
        true => 1. + (p.leaflet_count - 1.) * shoots,
        false => 1.,
    };
    (shoots > 0.).then(|| {
        let (count, by) = joined::whole(&rows(meant), true);
        let length = leaf.length * by;
        let blade = ElementParams {
            length,
            width: leaf.width * by,
            connector_length: leaf.connector_length.min(length),
            ..*leaf
        };
        (rows(count as f64), blade)
    })
}

/// `base`, the element `leaf` builds, with its blade drawn once for each
/// of the `count` leaflets `p`
/// groups (`hand`), along the rachis that runs on from the end of its
/// connector; `base` itself for one. The stage holds the rows to their
/// rails before the count is read (`stage::leaf_element`), and a leaf the
/// machine cannot hold is refused by name. The element's own frame is the
/// leaf's: its petiole along +Y and its face to +Z, which is where a
/// leaflet's face is turned (`leaf_frame`) in place of the sky.
///
/// The rachis is the connector drawn once more, from its own end straight
/// to the leaf's last station, free of any ground and of the arch, which
/// still turns the leaflets' headings. An element with no connector, a
/// card, draws none, and neither does a rachis too short to leave the
/// connector's end: there the leaflets leave the one point, as a
/// placement's on wood do (fn-309).
///
/// A blade narrows to a point at its base, thinner there than any view
/// resolves, so each leaflet stands on a stalk of its own: the connector
/// drawn again from the leaflet's station along its axis, as far into the
/// blade as `leaf`'s outline takes to grow twice the stalk's width (`reach`).
///
/// The first leaflet keeps the base's own vertices, so the anatomy still
/// names one blade and the connector still follows it; every other is a
/// copy of the blade's vertices after them, the rachis's after those and
/// the leaflets' stalks last. A triangle that touches the blade is drawn
/// for every leaflet, the connector's own once, once more for the rachis
/// and once for each leaflet's stalk. A level that has
/// shed the connector keeps one side of it, cap to cap, as the spray keeps
/// of every petiole (`grow::spray::retain_petiole`), and the same side of
/// the rachis and of each stalk, so no level's hand floats off its twig in
/// either spray.
///
/// Where the leaflets stay joined (`leafletJoin`) the blades are one sheet
/// (`joined`), on the same petiole, rachis and stalks.
pub(crate) fn compound(
    base: Element,
    leaf: &ElementParams,
    p: &CanopyParams,
    count: usize,
) -> Result<Element> {
    if count < 2 {
        return Ok(base);
    }
    let whole = base.positions.len();
    let (blade, hastula) = match &base.anatomy {
        // The connector's far cap centre (`element::connector`).
        Some(a) => (a.vertices.end, base.positions[a.vertices.end + 9]),
        None => (whole, Vec3::ZERO),
    };
    // The blade's own base, which an appressed scale draws back down its
    // connector (`element::build_element`): that is what stands on a station.
    let seat = match &base.anatomy {
        Some(a) => base.positions[a.vertices.start].y,
        None => hastula.y,
    };
    // The connector's vertices, and whether the rachis is drawn with them:
    // only where its end is a point of its own.
    let stalk = whole - blade;
    let end = hastula + Vec3::Y * p.rachis_length;
    let stalk = if end != hastula { stalk } else { 0 };
    // Where the rachis stands at share `t`, straight on from the connector.
    let rachis = |t: f64| match stalk > 0 {
        true => hastula + Vec3::Y * (p.rachis_length * t),
        false => hastula,
    };
    if joined::sheeted(p) > 0. {
        let segments: Vec<_> = stood(p, count, hastula, rachis).collect();
        let e = webbed(&base, leaf, p, &segments, hastula)?;
        return counted(e, &base, leaf, p, &segments);
    }
    let leaflets_end = whole.saturating_add((count - 1).saturating_mul(blade));
    // Each leaflet's own stalk, the connector's vertices once more.
    let stem = (whole > blade)
        .then(|| reach(leaf, base.positions[blade].x))
        .flatten();
    let (each, stemmed_leaflets) = (whole - blade, stem.map_or(0, |_| count));
    let stems = stemmed_leaflets.saturating_mul(each);
    let drawn_vertices = leaflets_end.saturating_add(stalk).saturating_add(stems);
    let mut stemmed = Vec::new();
    reserve(&mut stemmed, stems, STORE)?;
    let coords = base.coords.len() == 2 * whole;
    let mut positions = base.positions.clone();
    let mut texture = base.coords.clone();
    reserve(&mut positions, drawn_vertices, STORE)?;
    if coords {
        reserve(&mut texture, drawn_vertices.saturating_mul(2), STORE)?;
    }
    for (i, segment) in stood(p, count, hastula, rachis).enumerate() {
        let stood = |v: Vec3| segment.point(Vec3::new(v.x, v.y - seat, v.z));
        if let Some(stem) = stem {
            stemmed.extend(petiolule(
                &base.positions[blade..],
                &segment,
                hastula.y,
                stem,
            ));
        }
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
    if stalk > 0 {
        // The connector's near ring at its own end, its far at the rachis's.
        let lifted = Vec3::Y * p.rachis_length;
        let moved = |v: &Vec3| match v.y > 0.5 * hastula.y {
            true => *v + lifted,
            false => Vec3::new(v.x, hastula.y, v.z),
        };
        positions.extend(base.positions[blade..].iter().map(moved));
        if coords {
            texture.extend_from_slice(&base.coords[2 * blade..]);
        }
    }
    positions.append(&mut stemmed);
    if coords {
        for _ in 0..stemmed_leaflets {
            texture.extend_from_slice(&base.coords[2 * blade..]);
        }
    }
    // The one side of the connector, cap to cap, that the spray keeps of a
    // petiole at every level (`grow::spray::retain_petiole`).
    let side: &[u32] = match &base.anatomy {
        Some(a) => &base.indices[a.indices.end..a.indices.end + 12],
        None => &[],
    };
    // Every triangle of `source`, then leaflet `i`'s copy of each that
    // touches the blade, then the rachis and each leaflet's stalk: a copy
    // of each that does not, or the connector's one side and theirs where
    // the level has shed the connector.
    let stalks = (stalk > 0) as usize + stemmed_leaflets;
    let drawn = |source: &[u32], out: &mut Vec<u32>| {
        let room = source
            .len()
            .saturating_mul(count.saturating_add(stalks))
            .saturating_add(side.len().saturating_mul(1 + stalks));
        reserve(out, out.len().saturating_add(room), STORE)?;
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
        let shed = source.chunks_exact(3).all(|t| bladed(&t));
        if shed && stalks > 0 {
            out.extend_from_slice(side);
        }
        // The rachis's vertices follow the last leaflet's, the stalks' those.
        let rachis = (stalk > 0).then_some(leaflets_end - blade);
        let stems = (0..stemmed_leaflets).map(|i| leaflets_end + stalk - blade + i * each);
        for moved in rachis.into_iter().chain(stems) {
            let moved = moved as u32;
            match shed {
                true => out.extend(side.iter().map(|v| v + moved)),
                false => {
                    let own = source.chunks_exact(3).filter(|t| !bladed(t));
                    out.extend(own.flatten().map(|v| v + moved));
                }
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
    let segments: Vec<_> = stood(p, count, hastula, rachis).collect();
    let e = Element {
        positions,
        indices,
        coords: texture,
        level_indices,
        levels,
        ..base.clone()
    };
    counted(e, &base, leaf, p, &segments)
}

/// The compound leaf `e` with its own area for its share, whatever mesh
/// draws its blades: `base`'s own, divided again or not, for every leaflet,
/// a joined sheet's on a mesh of its own, the petiole's outline and the
/// rachis's, and each leaflet's stalk where it stands out of its blade. A
/// card is as much leaf as it draws.
fn counted(
    mut e: Element,
    base: &Element,
    leaf: &ElementParams,
    p: &CanopyParams,
    segments: &[Segment],
) -> Result<Element> {
    let (Some(a), Some([mut all, mut within, stalk])) = (&base.anatomy, base.parts()) else {
        return Ok(e);
    };
    let radius = base.positions[a.vertices.end].x;
    let fine = ElementParams {
        axial_segments: 64,
        cross_segments: 16,
        ..*leaf
    };
    let join = joined::sheeted(p);
    let shares: f64 = segments.iter().map(|s| s.share * s.share).sum();
    if join > 0. {
        [all, within] = joined::area(base, leaf, p, segments)?;
    } else {
        all *= shares;
        within *= shares;
    }
    let rods = stalk + 2. * radius * p.rachis_length + shares * bare(&fine, radius, join);
    let side = (all + rods) / e.surface();
    if let Some(a) = &mut e.anatomy {
        a.share = LeafShare {
            side,
            within: (within + rods) / (all + rods),
        };
    }
    Ok(e)
}

/// How much of a leaflet's stalk, `radius` thick, shows on both sides of its
/// blade past the join, in square metres.
fn bare(leaf: &ElementParams, radius: f64, join: f64) -> f64 {
    const PLACES: u32 = 64;
    let step = reach(leaf, radius).unwrap_or(0.) / f64::from(PLACES);
    let at = |i: u32| (f64::from(i) + 0.5) * step / leaf.length;
    let past = (0..PLACES).map(at).filter(|t| *t > join);
    let out = past.map(|t| radius - outline::half_width(leaf, t, 0.));
    2. * step * out.filter(|out| *out > 0.).sum::<f64>()
}

/// Where each leaflet of the leaf stands, on the station `rachis` gives its
/// share: the leaf's own face in place of the sky, turned toward the fan's
/// surface as a frond's leaflet's is.
fn stood(
    p: &CanopyParams,
    count: usize,
    hastula: Vec3,
    rachis: impl Fn(f64) -> Vec3,
) -> impl Iterator<Item = Segment> {
    let (p, spread) = (*p, p.leaflet_fan_spread);
    let all = leaflets(hastula, Vec3::Y, (p, None), count, None).enumerate();
    all.map(move |(i, leaflet)| {
        let toward = Vec3::Z * (1. - spread) + leaflet.surface * spread;
        let (face, side) = leaf_frame(leaflet.axis, toward, leaflet.run, Vec3::X);
        Segment {
            at: rachis(station(i, count, &p, None).0),
            axis: leaflet.axis,
            side,
            face,
            share: leaflet.share.unwrap_or(1.0),
            spine: borne_as_spine(i, &p),
        }
    })
}

/// A leaflet's own stalk, the `connector`'s vertices drawn from its station
/// `length` into its blade: the near ring on the station, the far in the blade.
fn petiolule<'a>(
    connector: &'a [Vec3],
    segment: &'a Segment,
    end: f64,
    length: f64,
) -> impl Iterator<Item = Vec3> + 'a {
    connector.iter().map(move |v| {
        let up = if v.y > 0.5 * end { end + length } else { end };
        segment.point(Vec3::new(v.x, up - end, v.z))
    })
}

/// The compound leaf whose blades are one sheet: the sheet, then the petiole,
/// the rachis and the leaflets' stalks, each the connector's vertices once.
/// The stalks are drawn where the sheet comes apart before their ends; past
/// that it covers them. The finest level draws each whole and every other
/// its one side, as `compound` keeps them.
fn webbed(
    base: &Element,
    leaf: &ElementParams,
    p: &CanopyParams,
    segments: &[Segment],
    hastula: Vec3,
) -> Result<Element> {
    let anatomy = base.anatomy.as_ref().expect("a joined leaf is no card");
    let (blade, face) = (anatomy.vertices.end, anatomy.indices.end);
    let connector = &base.positions[blade..];
    let mut e = joined::sheet(base, p, segments)?;
    let far = |v: &Vec3| v.y > 0.5 * hastula.y;
    let mut rods = vec![connector.to_vec()];
    rods.push(
        connector
            .iter()
            .map(|v| match far(v) {
                true => *v + Vec3::Y * p.rachis_length,
                false => Vec3::new(v.x, hastula.y, v.z),
            })
            .collect(),
    );
    let bare = |reach: &f64| p.leaflet_join * leaf.length < *reach;
    if let Some(reach) = reach(leaf, connector[0].x).filter(bare) {
        let each = segments.iter();
        rods.extend(each.map(|s| petiolule(connector, s, hastula.y, reach).collect()));
    }
    let whole = &base.indices[face..];
    let start = |k: usize| (e.positions.len() + k * connector.len() - blade) as u32;
    let drawn = |one: &[u32]| -> Vec<u32> {
        let each = (0..rods.len()).map(start);
        each.flat_map(|s| one.iter().map(move |v| v + s)).collect()
    };
    let (all, side) = (drawn(whole), drawn(&whole[..12]));
    for rod in rods {
        e.positions.extend(rod);
        e.coords.extend_from_slice(&base.coords[2 * blade..]);
    }
    e.indices.extend(&all);
    let sheets = std::mem::take(&mut e.level_indices);
    let last = e.levels.len() - 1;
    for (k, level) in e.levels.iter_mut().enumerate() {
        let own = level.indices.start as usize..level.indices.end as usize;
        level.indices.start = e.level_indices.len() as u32;
        e.level_indices.extend_from_slice(&sheets[own]);
        e.level_indices.extend(if k == last { &all } else { &side });
        level.indices.end = e.level_indices.len() as u32;
    }
    Ok(e)
}

/// How far into its blade a leaflet's stalk runs, in metres of `leaf`: to
/// where the blade's drawn outline first grows twice as wide as the stalk,
/// `radius` thick. A lobed outline narrows again at every sinus, so the
/// blade's own sections up to its widest are read in turn for the first
/// that wide, and the crossing is halved for between it and the one
/// before; a blade never that wide is met at the widest of them. None for
/// an element with no connector.
fn reach(leaf: &ElementParams, radius: f64) -> Option<f64> {
    let half = |t: f64| outline::half_width(leaf, t, 0.);
    let section = |i: u32| leaf.widest_at * i as f64 / leaf.axial_segments as f64;
    let sections = (1..=leaf.axial_segments).map(section);
    let wide = |t: &f64| half(*t) >= 2. * radius;
    let Some(mut full) = sections.clone().find(wide) else {
        let widest = sections.max_by(|a, b| half(*a).total_cmp(&half(*b)));
        return (radius > 0.).then_some(widest? * leaf.length);
    };
    let mut thin = full - section(1);
    for _ in 0..40 {
        let t = 0.5 * (thin + full);
        match wide(&t) {
            true => full = t,
            false => thin = t,
        }
    }
    (radius > 0.).then_some(full * leaf.length)
}

/// What a refused reserve names (`memory::reserve`).
const STORE: &str = "compound leaf";

#[cfg(test)]
mod tests {
    use super::*;

    /// A stalk as long as its blade is the longest there is, and stays one
    /// where a leaflet that begins draws the blade shorter.
    #[test]
    fn a_shorter_blade_keeps_a_stalk_it_can_stand_on() {
        let leaf = ElementParams {
            connector_length: ElementParams::default().length,
            ..ElementParams::default()
        };
        let rows = CanopyParams {
            cauline: 1.,
            leaflet_count: 1.5,
            rachis_length: 0.1,
            ..CanopyParams::default()
        };
        crate::pipeline::foliage::build_element(leaf).unwrap();
        let (_, blade) = hand(&rows, &leaf).unwrap();
        assert!(blade.length < leaf.length);
        crate::pipeline::foliage::build_element(blade).unwrap();
    }

    /// A lobed blade narrows again past its first lobe: the stalk ends at
    /// the first crossing, where the outline is as wide as asked, and not
    /// at a sinus beyond it (review round 9: two full-depth lobes about a
    /// widest point that is itself a sinus).
    #[test]
    fn a_lobed_blades_stalk_ends_where_the_outline_is_first_wide_enough() {
        let leaf = ElementParams {
            lobe_count: 2,
            lobe_depth: 1.,
            widest_at: 0.5,
            base_fullness: 5.25,
            axial_segments: 32,
            ..ElementParams::default()
        };
        let radius = 0.175 * leaf.width;
        let t = reach(&leaf, radius).unwrap() / leaf.length;
        let half = outline::half_width(&leaf, t, 0.);
        assert!(t < 0.45 && half >= 2. * radius, "{t} up, {half} m a side");
        // A blade never twice its stalk's width: the widest section read.
        let t = reach(&leaf, leaf.width).unwrap() / leaf.length;
        assert!((0.3..0.45).contains(&t), "{t}");
        // An entire margin's crossing, to the halving's precision.
        let entire = ElementParams {
            lobe_count: 0,
            ..leaf
        };
        let t = reach(&entire, radius).unwrap() / leaf.length;
        let just = |t: f64| outline::half_width(&entire, t, 0.) >= 2. * radius;
        assert!(just(t) && !just(t - 1e-9));
    }
}
