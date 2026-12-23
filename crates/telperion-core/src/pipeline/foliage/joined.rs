//! A divided leaf whose segments stay joined part of the way
//! (`leafletJoin`): one folded sheet that comes apart along its folds.
//!
//! The segments are the ones `leaflet::leaflets` stands, each the leaf
//! element's own blade. Up to the join, the margin two neighbours share is
//! one line midway between their ribs (`Fan::seam`), so the sheet closes
//! whatever the fan's arc, the leaf's taper or the length of its costa; past
//! it each segment eases back to its own outline. The joined part folds
//! because a segment's `cup` lifts its margins: rib low, seam high.
//!
//! A rosette's leaf is one placement of the sheet (`frond`), and a grown
//! shoot's compound leaf carries the same sheet on its petiole
//! (`compound::compound`).
use super::{
    leaflet::{borne_as_spine, leaf_frame, leaflets, station},
    organs, pinna,
    rosette::frame,
    CanopyParams, Element, ElementParams,
};
use crate::{
    math::{Transcendental, Vec3},
    rng::Rng,
    Result,
};
use std::f64::consts::TAU;

mod levels;

/// The share of the join over which the margin's teeth and lobes fade: a
/// seam has no free edge for them to cut.
const MARGIN: f64 = 0.1;
/// How far across its blade a seam lies. The surface reads one as a free
/// edge, which a seam is not.
const SEAM: f64 = 0.75;
/// Keys the fingers' draws, which every leaf of the species shares.
const FINGERS: u32 = 0x6a01_4ed5;

/// The join these rows draw: none where the leaf groups no segments or is a
/// card, where one element serves two kinds of leaf (a mixed crown), and
/// where the leaflets are divided again (`pinnaContinuation`).
pub(crate) fn share(p: &CanopyParams, leaf: &ElementParams) -> f64 {
    let mixed = p.rosette_fronds > 0. && p.cauline > 0.;
    let grouped = organs::leaflets(p) >= 2 && p.size > 0.;
    match grouped && !mixed && !leaf.card && !pinna::active(p, leaf) {
        true => p.leaflet_join,
        false => 0.,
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
/// petiole's own direction there and its face the leaf's surface.
pub(crate) fn frond(raw: Element, leaf: &ElementParams, p: &CanopyParams) -> Result<Element> {
    let count = organs::leaflets(p);
    let (lift, _) = frame(Vec3::X);
    let rows: Vec<_> = leaflets(Vec3::ZERO, Vec3::X, (*p, None), count, None).collect();
    let end = rows[count - 1];
    let side = end.run.cross(end.surface);
    let own = |v: Vec3| Vec3::new(v.dot(side), v.dot(end.run), v.dot(end.surface));
    let along = |k: usize| {
        let t = station(k, count, p, None).0;
        (Vec3::X * t + lift * (p.rachis_arch * t * t)) * (p.rachis_length / p.size)
    };
    let segments: Vec<_> = rows
        .iter()
        .enumerate()
        .map(|(k, l)| {
            let (face, side) = leaf_frame(l.axis, l.surface, l.run, Vec3::X);
            Segment {
                at: own(along(k) - along(count - 1)),
                axis: own(l.axis),
                side: own(side),
                face: own(face),
                share: l.share.unwrap_or(1.),
                spine: borne_as_spine(k, p),
            }
        })
        .collect();
    sheet(&raw, leaf, p, &segments)
}

/// The joined sheet of `segments` with every detail level, its connector
/// left out: a segment's blade is `base`'s, stood on its station with no
/// stalk between.
pub(super) fn sheet(
    base: &Element,
    leaf: &ElementParams,
    p: &CanopyParams,
    segments: &[Segment],
) -> Result<Element> {
    let fan = Fan::new(base, leaf, p, segments);
    let mut anatomy = base.anatomy.clone().expect("a joined leaf is no card");
    let mut e = Element {
        section_roundness: base.section_roundness,
        ..Element::default()
    };
    let grid = fan.vertices(&mut e, &mut anatomy.sections);
    levels::build(&mut e, &fan, &grid);
    for cut in &mut anatomy.outline[4..7] {
        *cut *= (1. - fan.join / MARGIN).max(0.) as f32;
    }
    anatomy.vertices = 0..e.positions.len();
    anatomy.indices = 0..e.indices.len();
    e.anatomy = Some(anatomy);
    e.validate()?;
    Ok(e)
}

/// One transverse section of the segment's own blade: how far up it stands
/// and its vertices, left margin to right, each with its place across.
struct Row {
    t: f64,
    across: Vec<(Vec3, f64)>,
}

/// The segments in order across the leaf, left to right, then its spines.
struct Fan {
    segments: Vec<Segment>,
    /// How many of them join, before the spines.
    joined: usize,
    rows: Vec<Row>,
    /// The row the segments come apart at.
    fork: usize,
    join: f64,
    cup: f64,
    scatter: f64,
    variation: f64,
}

/// A vertex index for every segment, row and column. Neighbours name one
/// vertex wherever they share it.
type Grid = Vec<Vec<Vec<u32>>>;

impl Fan {
    fn new(base: &Element, leaf: &ElementParams, p: &CanopyParams, segments: &[Segment]) -> Self {
        let sections = &base.anatomy.as_ref().expect("a blade").sections;
        let seat = base.positions[sections[0].start].y;
        let columns = sections.iter().map(|s| s.len()).max().unwrap_or(1);
        let mut rows: Vec<Row> = sections
            .iter()
            .map(|s| Row {
                t: base.coords[2 * s.start].into(),
                across: (0..columns)
                    .map(|c| s.start + c.min(s.len() - 1))
                    .map(|i| {
                        let v = base.positions[i];
                        let up = Vec3::new(v.x, v.y - seat, v.z);
                        (up, base.coords[2 * i + 1].into())
                    })
                    .collect(),
            })
            .collect();
        let join = p.leaflet_join;
        let fork = rows.partition_point(|r| r.t < join);
        if rows[fork].t > join {
            let (a, b) = (&rows[fork - 1], &rows[fork]);
            let f = (join - a.t) / (b.t - a.t);
            let across = a.across.iter().zip(&b.across);
            let across = across.map(|((v, u), (w, x))| (*v + (*w - *v) * f, u + (x - u) * f));
            let row = Row {
                t: join,
                across: across.collect(),
            };
            rows.insert(fork, row);
        }
        // Even leaflets stand to the left of the leaf, the basal outermost.
        let n = segments.len();
        let left = (0..n).step_by(2);
        let order = left.chain((0..n).rev().filter(|k| k % 2 == 1));
        let (spines, blades): (Vec<_>, Vec<_>) = order.map(|k| segments[k]).partition(|s| s.spine);
        Self {
            joined: blades.len(),
            segments: [blades, spines].concat(),
            rows,
            fork,
            join,
            cup: leaf.cup,
            scatter: p.scatter.to_radians(),
            variation: p.size_variation,
        }
    }

    fn rib(&self, i: usize, r: usize) -> Vec3 {
        let across = &self.rows[r].across;
        self.segments[i].point(across[across.len() / 2].0)
    }

    /// The line segment `i` shares with its right neighbour at row `r`,
    /// lifted over the ribs as a blade's cup lifts its margins.
    fn seam(&self, i: usize, r: usize) -> Vec3 {
        let (a, b) = (self.rib(i, r), self.rib(i + 1, r));
        let up = self.segments[i].face + self.segments[i + 1].face;
        let up = match up.length_squared() > 1e-12 {
            true => up.normalized(),
            false => Vec3::ZERO,
        };
        (a + b) * 0.5 + up * (self.cup * 0.5 * a.distance(b))
    }

    /// Segment `i`'s joined margin at row `r`, on its left or its right. An
    /// outermost segment's free side mirrors the side it is joined on. None
    /// for a segment that joins nothing.
    fn margin(&self, i: usize, r: usize, right: bool) -> Option<Vec3> {
        let last = self.joined.checked_sub(1).filter(|&l| l > 0 && i <= l)?;
        Some(match (i, right) {
            (_, true) if i < last => self.seam(i, r),
            (_, false) if i > 0 => self.seam(i - 1, r),
            _ => {
                let inner = self.seam(if i == 0 { 0 } else { i - 1 }, r);
                let side = self.segments[i].side;
                inner - side * (2. * (inner - self.rib(i, r)).dot(side))
            }
        })
    }

    /// The vertex of segment `i` at row `r` and column `c`, and its place
    /// across the blade.
    fn vertex(&self, i: usize, r: usize, c: usize, finger: &Finger) -> (Vec3, f64) {
        let row = &self.rows[r];
        let (v, u) = row.across[c];
        let half = (row.across.len() / 2) as f64;
        let across = c as f64 / half - 1.;
        let mut at = self.segments[i].point(v);
        let mut held = 0.;
        let shared = r.min(self.fork);
        if let Some(edge) = self.margin(i, shared, across > 0.) {
            // Wholly joined to the fork, then easing to the free outline.
            let reach = self.join.min(1. - self.join);
            held = (1. - (row.t - self.join).max(0.) / reach).max(0.);
            let far = if across > 0. { row.across.len() - 1 } else { 0 };
            let own = self.segments[i].point(self.rows[shared].across[far].0);
            at += (edge - own) * (held * across.abs());
        }
        let seam = SEAM * across;
        (finger.turn(at, row.t), u + (seam - u) * held)
    }

    /// Segment `i`'s free end: its own fixed draws, growing from nothing at
    /// the fork, so no two fingers of a leaf hang alike.
    fn finger(&self, i: usize) -> Finger {
        let mut rng = Rng::new(FINGERS.wrapping_add(i as u32));
        let s = &self.segments[i];
        let (sin, cos) = rng.range(0., TAU).sin_cos_fixed();
        Finger {
            from: self.rib(i, self.fork),
            // It bends and it twists, and never leans over its neighbour.
            about: s.side * cos + s.axis * sin,
            angle: self.scatter * rng.next_f64(),
            grown: self.variation * rng.range(-1., 1.),
            join: self.join,
        }
    }

    /// Every segment's vertices, section by section, and the first one's
    /// sections, which name the leaf's anatomy.
    fn vertices(&self, e: &mut Element, sections: &mut Vec<std::ops::Range<usize>>) -> Grid {
        sections.clear();
        let columns = self.rows[0].across.len();
        let mut grid: Grid = Vec::with_capacity(self.segments.len());
        // The bases, one vertex where several stand on one point.
        let mut feet: Vec<u32> = Vec::new();
        for i in 0..self.segments.len() {
            let finger = self.finger(i);
            let mut rows = Vec::with_capacity(self.rows.len());
            for r in 0..self.rows.len() {
                let start = e.positions.len();
                let mut row: Vec<u32> = Vec::with_capacity(columns);
                for c in 0..columns {
                    if c == 0 && i > 0 && i < self.joined && r <= self.fork {
                        row.push(grid[i - 1][r][columns - 1]);
                        continue;
                    }
                    let (v, u) = self.vertex(i, r, c, &finger);
                    let v = Vec3::new(v.x as f32 as f64, v.y as f32 as f64, v.z as f32 as f64);
                    let same = |k: &&u32| e.positions[**k as usize] == v;
                    let known = match r {
                        0 => feet.iter().find(same).copied(),
                        _ => row.last().filter(same).copied(),
                    };
                    row.push(known.unwrap_or_else(|| {
                        e.positions.push(v);
                        // Neighbours mirror one another across their seam.
                        let hand = if i % 2 == 0 { 1. } else { -1. };
                        let u = if r == 0 { 0. } else { hand * u };
                        e.coords.extend([self.rows[r].t as f32, u as f32]);
                        e.positions.len() as u32 - 1
                    }));
                    if r == 0 {
                        feet.push(row[c]);
                    }
                }
                if i == 0 {
                    sections.push(start..e.positions.len());
                }
                rows.push(row);
            }
            grid.push(rows);
        }
        grid
    }
}

/// How one segment's free end hangs.
struct Finger {
    from: Vec3,
    about: Vec3,
    angle: f64,
    grown: f64,
    join: f64,
}

impl Finger {
    fn turn(&self, v: Vec3, t: f64) -> Vec3 {
        let out = (t - self.join) / (1. - self.join);
        if out <= 0. {
            return v;
        }
        let turned = (v - self.from).rotate(self.about, self.angle * out);
        self.from + turned * (1. + self.grown * out)
    }
}

#[cfg(all(test, feature = "geometry"))]
mod tests;
