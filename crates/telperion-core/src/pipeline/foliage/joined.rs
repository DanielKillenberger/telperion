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
    margin::{blade_envelope, cuts, margin, outline, ray_frame, Cut, Outline},
    organs, pinna,
    rosette::frame,
    CanopyParams, Element, ElementParams, LeafShare,
};
use crate::{
    math::{Transcendental, Vec3},
    rng::Rng,
    Result,
};
use std::{f64::consts::TAU, ops::Range};

mod levels;

/// The share of the join over which the margin's teeth and lobes fade: a
/// seam has no free edge for them to cut.
const MARGIN: f64 = 0.1;
/// How far across its blade a seam lies. The surface reads one as a free
/// edge, which a seam is not.
const SEAM: f64 = 0.75;
/// The least places asked from a rib outwards for where its blade ends, and
/// from the foot of a closed part to its fork.
const OUTWARD: f64 = 32.;
const ALONG: f64 = 128.;
/// The least of a segment's own half width that stands between a rib and
/// its seam. Ribs that lie together (`leafletFanArc` zero) leave it no room
/// across, so the sheet stands in shut pleats that deep.
const PLEAT: f64 = 0.25;
/// Keys the fingers' draws, which every leaf of the species shares.
const FINGERS: u32 = 0x6a01_4ed5;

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

/// One transverse section of the segment's own blade: how far up it stands
/// and its vertices, left margin to right, each with its place across.
struct Row {
    t: f64,
    across: Vec<(Vec3, f64)>,
}

/// The row of `rows` at `t`, put in where none stands there.
fn row_at(rows: &mut Vec<Row>, t: f64) -> usize {
    let at = rows.partition_point(|r| r.t < t);
    if rows[at].t > t {
        let (a, b) = (&rows[at - 1], &rows[at]);
        let f = (t - a.t) / (b.t - a.t);
        let across = a.across.iter().zip(&b.across);
        let across = across.map(|((v, u), (w, x))| (*v + (*w - *v) * f, u + (x - u) * f));
        let across = across.collect();
        rows.insert(at, Row { t, across });
    }
    at
}

/// How far past the end of its stalk a blade like `base` is joined, as a share
/// of its length.
pub(super) fn past(base: &Element, p: &CanopyParams) -> f64 {
    (sheeted(p) - f64::from(base.basal())).max(0.)
}

/// How many lobes or teeth the margin of `leaf` has, whichever are finer.
fn finest(leaf: &Outline) -> f64 {
    let [lobes, _, teeth, _] = cuts(leaf);
    let count = |depth: f32, count: f32| if depth > 0. { count } else { 0. };
    count(lobes, leaf[4]).max(count(teeth, leaf[8])).into()
}

/// How far across a blade cut to `leaf` a seam may lie at `t`: as far within
/// the outline that is left as within a whole blade, which is one wide, and
/// with nothing cut away between it and the rib.
fn seam_at(t: f64, leaf: &Outline) -> f64 {
    let [.., cut] = cuts(leaf).map(f64::from);
    if cut == 0. {
        return SEAM;
    }
    let wide = 1. + (f64::from(blade_envelope(t as f32, leaf)) - 1.) * cut;
    let within = |across: f64| {
        let (s, side) = (t as f32, across as f32);
        margin(s, side, &ray_frame(s, side, leaf), leaf)[1] >= 0.
    };
    let leaves = |across: &f64| !(within(*across) && within(-across));
    // Past a lobe's or a tooth's notch the blade may begin again. Pointed lobes
    // lean over so far that one in five lies on the way out.
    let steps = (4. * finest(leaf)).max(OUTWARD).ceil();
    let step = wide / steps;
    let ways = (1..=steps as usize).map(|k| step * k as f64);
    let mut past = ways.clone().find(leaves).unwrap_or(wide);
    let mut held = past - step;
    for _ in 0..8 {
        let middle = 0.5 * (held + past);
        match leaves(&middle) {
            true => past = middle,
            false => held = middle,
        }
    }
    (SEAM * wide).min(0.9 * held)
}

/// The segments in order across the leaf, left to right, then its spines.
struct Fan {
    segments: Vec<Segment>,
    /// How many of them join, before the spines.
    joined: usize,
    /// The one that ends the petiole or the costa.
    end: usize,
    rows: Vec<Row>,
    /// The row that stands on the stations, and how far up that is: the base,
    /// or the notch of a blade that grows back past its stalk.
    foot: usize,
    notch: f64,
    /// The row the segments come apart at, never behind the stalk.
    fork: usize,
    join: f64,
    /// How far across its blade each row's seam lies.
    seams: Vec<f64>,
    scatter: f64,
    variation: f64,
}

/// A vertex index for every segment, row and column. Neighbours name one
/// vertex wherever they share it.
type Grid = Vec<Vec<Vec<u32>>>;

impl Fan {
    /// How much of the margin's teeth and lobes the join leaves.
    fn free(&self) -> f64 {
        (1. - (self.join - self.notch) / MARGIN).max(0.)
    }

    /// How far neighbours have grown together at row `r`. The lobes behind a
    /// stalk stay free, and the seam closes from there on by degree.
    fn closed(&self, r: usize) -> f64 {
        if self.notch == 0. {
            return 1.;
        }
        let past = self.rows[r].t.min(self.join) - self.notch;
        (past / self.notch.min(MARGIN)).clamp(0., 1.)
    }

    fn new(base: &Element, p: &CanopyParams, segments: &[Segment]) -> Self {
        let anatomy = base.anatomy.as_ref().expect("a blade");
        let sections = &anatomy.sections;
        let notch = f64::from(base.basal());
        let seat = match notch > 0. {
            true => base.stalk_end(base.basal()),
            false => Vec3::new(0., base.positions[sections[0].start].y, 0.),
        };
        let columns = sections.iter().map(|s| s.len()).max().unwrap_or(1);
        let mut rows: Vec<Row> = sections
            .iter()
            .map(|s| Row {
                t: base.coords[2 * s.start].into(),
                across: (0..columns)
                    .map(|c| s.start + c.min(s.len() - 1))
                    .map(|i| (base.positions[i] - seat, base.coords[2 * i + 1].into()))
                    .collect(),
            })
            .collect();
        let join = p.leaflet_join.max(notch);
        let foot = row_at(&mut rows, notch);
        let fork = row_at(&mut rows, join);
        // Even leaflets stand to the left of the leaf, the basal outermost.
        let n = segments.len();
        let left = (0..n).step_by(2);
        let order = left.chain((0..n).rev().filter(|k| k % 2 == 1));
        let (spines, blades): (Vec<_>, Vec<_>) = order.partition(|&k| segments[k].spine);
        let end = blades.iter().position(|&k| k == n - 1).unwrap_or(0);
        let mut fan = Self {
            end,
            joined: blades.len(),
            segments: blades.iter().chain(&spines).map(|&k| segments[k]).collect(),
            rows,
            foot,
            notch,
            fork,
            join,
            seams: vec![],
            scatter: p.scatter.to_radians(),
            variation: p.size_variation,
        };
        // The margin fades with the join, as `sheet` draws it.
        let mut leaf = outline(base.section_roundness, anatomy.outline);
        for cut in [5, 6, 7, 12] {
            leaf[cut] *= fan.free() as f32;
        }
        fan.seams = fan.rows.iter().map(|row| seam_at(row.t, &leaf)).collect();
        if cuts(&leaf)[3] > 0. {
            fan.hold(&leaf);
        }
        fan
    }

    /// Draws the closed seams in towards the ribs until they lie within the
    /// outline between the rows too, where every level draws them straight.
    fn hold(&mut self, leaf: &Outline) {
        let (from, to) = (self.rows[self.foot].t, self.rows[self.fork].t);
        let steps = (16. * finest(leaf) * (to - from)).max(ALONG).ceil();
        let place = |k: usize| from + (to - from) * k as f64 / steps;
        let most: Vec<_> = (0..=steps as usize)
            .map(|k| seam_at(place(k), leaf))
            .collect();
        let (all, middle, few) = levels::rows(self);
        for edge in [&all, &middle, &few]
            .iter()
            .flat_map(|rows| rows.windows(2))
        {
            let (a, b) = (edge[0], edge[1]);
            if self.closed(a) < 1. || b > self.fork {
                continue;
            }
            let (low, high) = (self.rows[a].t, self.rows[b].t);
            let within = most.iter().enumerate().map(|(k, most)| (place(k), most));
            let share = within
                .filter(|(t, _)| (low..high).contains(t) && *t > low)
                .map(|(t, most)| {
                    let up = (t - low) / (high - low);
                    most / (self.seams[a] + (self.seams[b] - self.seams[a]) * up).max(1e-12)
                })
                .fold(1., f64::min);
            self.seams[a] *= share;
            self.seams[b] *= share;
        }
    }

    /// How much of the way from its own margin to the seam at the fork row `r`
    /// of segment `i` takes, which leads `inward` that far across the blade
    /// towards its rib: never farther than it is wide there itself, or a narrow
    /// tip would be drawn in past the rib. A way outward it takes whole.
    fn follows(&self, i: usize, r: usize, inward: f64) -> f64 {
        let across = &self.rows[r].across;
        let ends = across[across.len() - 1].0 - across[0].0;
        let half = 0.5 * ends.length() * self.segments[i].share;
        (half / inward.max(1e-12)).min(1.)
    }

    fn rib(&self, i: usize, r: usize) -> Vec3 {
        let across = &self.rows[r].across;
        self.segments[i].point(across[across.len() / 2].0)
    }

    /// The line segment `i` shares with its right neighbour at row `r`,
    /// lifted over the ribs as far as a segment's section lifts its margins.
    fn seam(&self, i: usize, r: usize) -> Vec3 {
        let across = &self.rows[r].across;
        let (left, right) = (across[0].0, across[across.len() - 1].0);
        let (a, b) = (&self.segments[i], &self.segments[i + 1]);
        let share = (a.share + b.share) * 0.5;
        let (from, to) = (self.rib(i, r), self.rib(i + 1, r));
        let run = a.axis + b.axis;
        let along = (to - from).dot(run) / run.length_squared().max(1e-12);
        let room = (to - from - run * along).length() * 0.5;
        let least = PLEAT * share * (right.x - left.x).abs() * 0.5;
        let lift = share * (left.z - across[across.len() / 2].0.z);
        let shut = (least * least - room * room).max(0.).sqrt();
        let lift = if shut > lift.abs() { shut } else { lift };
        let up = a.face + b.face;
        let up = match up.length_squared() > 1e-12 {
            true => up.normalized(),
            false => Vec3::ZERO,
        };
        (from + to) * 0.5 + up * lift
    }

    /// Segment `i`'s joined margin at row `r`, on its left or its right. An
    /// outermost segment's free side leaves its own station and mirrors the side
    /// it is joined on. None for a segment that joins nothing.
    fn margin(&self, i: usize, r: usize, right: bool) -> Option<Vec3> {
        let last = self.joined.checked_sub(1).filter(|&l| l > 0 && i <= l)?;
        Some(match (i, right) {
            (_, true) if i < last => self.seam(i, r),
            (_, false) if i > 0 => self.seam(i - 1, r),
            _ => {
                let k = i.saturating_sub(1);
                let across = |r: usize| self.seam(k, r) - self.rib(i, r);
                let (inner, side) = (across(r) - across(self.foot), self.segments[i].side);
                self.rib(i, r) + inner - side * (2. * inner.dot(side))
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
            held = self.closed(r) * (1. - (row.t - self.join).max(0.) / reach).max(0.);
            let far = if across > 0. { row.across.len() - 1 } else { 0 };
            let own = self.segments[i].point(self.rows[shared].across[far].0);
            let off = edge - own;
            let inward = -across.signum() * off.dot(self.segments[i].side);
            let follows = match r > self.fork {
                true => self.follows(i, r, inward),
                false => 1.,
            };
            at += off * (held * follows * across.abs());
        }
        let seam = across * self.seams[r];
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

    /// The vertices section by section, each the joined segments' together,
    /// which name the leaf's anatomy, then each spine's own. A section is
    /// written from the segment that ends the petiole, so its first vertices
    /// follow that one from base to tip.
    fn vertices(&self, e: &mut Element, sections: &mut Vec<Range<usize>>) -> Grid {
        sections.clear();
        let (n, blades) = (self.segments.len(), self.joined.max(1));
        let fingers: Vec<_> = (0..n).map(|i| self.finger(i)).collect();
        let mut grid: Grid = vec![vec![Vec::new(); self.rows.len()]; n];
        // The bases, one vertex where several stand on one point.
        let mut feet: Vec<u32> = Vec::new();
        for r in 0..self.rows.len() {
            let start = e.positions.len();
            for i in (self.end..blades).chain(0..self.end) {
                self.section(e, &mut grid, &mut feet, (i, r), &fingers[i]);
            }
            sections.push(start..e.positions.len());
        }
        for (i, finger) in fingers.iter().enumerate().skip(blades) {
            for r in 0..self.rows.len() {
                self.section(e, &mut grid, &mut feet, (i, r), finger);
            }
        }
        grid
    }

    /// Segment `i`'s vertices at row `r`. One a neighbour, its foot or the
    /// column before already drew is named again, not drawn twice.
    fn section(
        &self,
        e: &mut Element,
        grid: &mut Grid,
        feet: &mut Vec<u32>,
        (i, r): (usize, usize),
        finger: &Finger,
    ) {
        let last = self.rows[r].across.len() - 1;
        let shared = r <= self.fork && i < self.joined && self.closed(r) == 1.;
        for c in 0..=last {
            let beside = match c {
                0 if shared && i > 0 => grid[i - 1][r].last(),
                c if c == last && shared && i + 1 < self.joined => grid[i + 1][r].first(),
                _ => None,
            };
            if let Some(&known) = beside {
                grid[i][r].push(known);
                continue;
            }
            let (v, u) = self.vertex(i, r, c, finger);
            let v = Vec3::new(v.x as f32 as f64, v.y as f32 as f64, v.z as f32 as f64);
            let same = |k: &&u32| e.positions[**k as usize] == v;
            let known = match r {
                0 => feet.iter().find(same).copied(),
                _ => grid[i][r].last().filter(same).copied(),
            };
            let at = known.unwrap_or_else(|| {
                e.positions.push(v);
                // Neighbours mirror one another across their seam.
                let hand = if i % 2 == 0 { 1. } else { -1. };
                let u = if r == 0 { 0. } else { hand * u };
                e.coords.extend([self.rows[r].t as f32, u as f32]);
                e.positions.len() as u32 - 1
            });
            grid[i][r].push(at);
            if r == 0 {
                feet.push(at);
            }
        }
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
mod level_tests;
#[cfg(all(test, feature = "geometry"))]
mod margin_tests;
#[cfg(all(test, feature = "geometry"))]
mod notch_tests;
#[cfg(all(test, feature = "geometry"))]
mod tests;
