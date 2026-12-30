//! A divided leaf whose segments stay joined part of the way
//! (`leafletJoin`): one folded sheet that comes apart along its folds.
//!
//! The segments are the ones `leaflet::leaflets` stands, each the leaf
//! element's own blade. Up to the join, the margin two neighbours share is
//! one line midway between their ribs (`Fan::seam`), so the sheet closes
//! whatever the fan's arc, the leaf's taper or the length of its costa; past
//! it each segment eases back to its own outline. The joined part folds
//! because a segment's own section does: rib low, seam high.
//!
//! A rosette's leaf is one placement of the sheet (`frond`), and a grown
//! shoot's compound leaf carries the same sheet on its petiole
//! (`compound::compound`).
use super::{
    build_element,
    leaflet::{borne_as_spine, leaf_frame, leaflets, station},
    margin::Cut,
    organs, pinna,
    rosette::frame,
    CanopyParams, Element, ElementParams, LeafShare,
};
use crate::{math::Vec3, Result};
use fan::{Fan, Grid};

mod fan;
mod levels;
mod seam;

/// The join these rows draw: none where the leaf groups no segments or is a
/// card, and where one element serves two kinds of leaf (a mixed crown).
pub(crate) fn share(p: &CanopyParams, leaf: &ElementParams) -> f64 {
    let mixed = p.rosette_fronds > 0. && p.cauline > 0.;
    let grouped = organs::leaflets(p) >= 2 && p.size > 0.;
    match grouped && !mixed && !leaf.card {
        true => p.leaflet_join,
        false => 0.,
    }
}

/// The join the leaflets themselves are drawn by: none where they divide
/// again (`pinnaContinuation`), whose own small blades it joins instead.
pub(crate) fn sheeted(p: &CanopyParams) -> f64 {
    if pinna::divides(p) {
        0.
    } else {
        p.leaflet_join
    }
}

/// Where one segment stands in its leaf's frame, metres at the element's
/// own size: its base, its frame and its share of a blade's length.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Segment {
    pub(super) at: Vec3,
    pub(super) axis: Vec3,
    pub(super) side: Vec3,
    pub(super) face: Vec3,
    pub(super) share: f64,
    /// A basal segment borne as a spine, which joins no neighbour.
    pub(super) spine: bool,
}

impl Segment {
    /// The point its own blade's `v` stands at, measured from its base.
    pub(super) fn point(&self, v: Vec3) -> Vec3 {
        self.at + (self.side * v.x + self.axis * v.y + self.face * v.z) * self.share
    }
}

/// A rosette's leaf as one element: `raw`'s blade drawn for every segment
/// `p` groups, joined, its origin the end of the petiole, its axis the
/// petiole's own direction there and its face the leaf's surface. Every frond
/// shares the element, so a count between two whole numbers draws the one
/// (`whole`).
pub(crate) fn frond(raw: Element, leaf: &ElementParams, p: &CanopyParams) -> Result<Element> {
    let segments = segments(p);
    let mut e = sheet(&raw, p, &segments)?;
    let [all, within] = area(&raw, leaf, p, &segments)?;
    let side = all / e.surface();
    let within = within / all;
    e.anatomy.as_mut().expect("a joined leaf is no card").share = LeafShare { side, within };
    Ok(e)
}

/// Where every segment of `p`'s frond stands.
fn segments(p: &CanopyParams) -> Vec<Segment> {
    let (count, grown) = whole(p, false);
    let (lift, _) = frame(Vec3::X);
    let rows: Vec<_> = leaflets(Vec3::ZERO, Vec3::X, (*p, None), count, None).collect();
    let end = rows[count - 1];
    let side = end.run.cross(end.surface);
    let own = |v: Vec3| Vec3::new(v.dot(side), v.dot(end.run), v.dot(end.surface));
    let along = |k: usize| {
        let t = station(k, count, p, None).0;
        (Vec3::X * t + lift * (p.rachis_arch * t * t)) * (p.rachis_length / p.size)
    };
    rows.iter()
        .enumerate()
        .map(|(k, l)| {
            let (face, side) = leaf_frame(l.axis, l.surface, l.run, Vec3::X);
            Segment {
                at: own(along(k) - along(count - 1)),
                axis: own(l.axis),
                side: own(side),
                face: own(face),
                share: l.share.unwrap_or(1.) * grown,
                spine: borne_as_spine(k, p),
            }
        })
        .collect()
}

/// The whole number of segments a frond of `p`'s count draws, and what each
/// one's length is taken by so that they cover the area fronds of either
/// number would between them: of the two, the one that needs less of it. One
/// alone is no leaflet but the `plain` blade where nothing joins it.
pub(super) fn whole(p: &CanopyParams, plain: bool) -> (usize, f64) {
    let area = |n: usize| -> f64 {
        if plain && n == 1 {
            return 1.;
        }
        let all = leaflets(Vec3::ZERO, Vec3::X, (*p, None), n, None);
        all.map(|l| l.share.unwrap_or(1.).powi(2)).sum()
    };
    let (least, more) = (organs::leaflets(p), p.leaflet_count.fract());
    if more == 0. {
        return (least, 1.);
    }
    let both = [least, least + 1].map(|n| (n, area(n)));
    let meant = both[0].1 + (both[1].1 - both[0].1) * more;
    let [few, many] = both.map(|(n, own)| (n, (meant / own).sqrt()));
    match few.1.ln().abs() <= many.1.ln().abs() {
        true => few,
        false => many,
    }
}

/// The joined sheet of `segments` with every detail level, its connector
/// left out: a segment's blade is `base`'s, stood on its station with no
/// stalk between.
pub(super) fn sheet(base: &Element, p: &CanopyParams, segments: &[Segment]) -> Result<Element> {
    let fan = Fan::new(base, p, segments);
    let mut anatomy = base.anatomy.clone().expect("a joined leaf is no card");
    let mut e = Element {
        section_roundness: base.section_roundness,
        ..Element::default()
    };
    let grid = fan.vertices(&mut e, &mut anatomy.sections);
    levels::build(&mut e, &fan, &grid);
    let free = fan.free();
    let [_, _, _, _, lobes, rays, teeth, .., tip] = &mut anatomy.outline;
    for cut in [lobes, rays, teeth, tip] {
        *cut *= free as f32;
    }
    anatomy.vertices = 0..e.positions.len();
    anatomy.indices = 0..e.indices.len();
    e.anatomy = Some(anatomy);
    e.validate()?;
    Ok(e)
}

/// One side of the sheet of `segments` before and after the margin is cut,
/// in square metres, `base` the blade of `leaf`. It is taken on one mesh,
/// whatever `leaf` is drawn with.
pub(super) fn area(
    base: &Element,
    leaf: &ElementParams,
    p: &CanopyParams,
    segments: &[Segment],
) -> Result<[f64; 2]> {
    let mut one = build_element(ElementParams {
        axial_segments: 64,
        cross_segments: 16,
        ..*leaf
    })?;
    let [all, within, _] = base.parts().expect("a joined leaf is no card");
    let face = one.anatomy.as_ref().map_or(0, |a| a.indices.end);
    let blade = one.surface_of(&one.indices[..face]);
    let fan = Fan::new(&one, p, segments);
    if let Some(a) = &mut one.anatomy {
        // Lobes, rays, teeth and the tip, which `base` counts.
        let [_, _, _, _, lobes, rays, teeth, .., tip] = &mut a.outline;
        [*lobes, *rays, *teeth, *tip] = [0.; 4];
    }
    let mut e = Element::default();
    let grid = fan.vertices(&mut e, &mut Vec::new());
    let drawn = levels::fine(&e, &fan, &grid);
    let sheet = e.surface_of(&drawn) * all / blade;
    // The notches cut what is free of the sheet, and lobes, teeth and
    // the tip what the join leaves them of that.
    e.section_roundness = one.section_roundness;
    e.anatomy = one.anatomy.clone();
    let margin = fan.free() * (notched(&one, &one.indices[..face]) - within / all);
    Ok([sheet, sheet * (notched(&e, &drawn) - margin)])
}

/// How much of `drawn` the margin of `e` leaves.
fn notched(e: &Element, drawn: &[u32]) -> f64 {
    Cut::of(e).map_or(1., |cut| 1. / (1. + cut.spill(e, drawn)))
}

/// How far past the end of its stalk a blade like `base` is joined, as a share
/// of its length.
pub(super) fn past(base: &Element, p: &CanopyParams) -> f64 {
    (sheeted(p) - f64::from(base.basal())).max(0.)
}

#[cfg(all(test, feature = "geometry"))]
mod level_tests;
#[cfg(all(test, feature = "geometry"))]
mod margin_tests;
#[cfg(all(test, feature = "geometry"))]
mod notch_tests;
#[cfg(all(test, feature = "geometry"))]
mod tests;
