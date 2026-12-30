//! The segments of a joined leaf across and along it, and where each of its
//! vertices stands.
use super::{
    levels,
    seam::{finest, seam_at, ALONG},
    Segment,
};
use crate::{
    math::{Transcendental, Vec3},
    pipeline::foliage::{
        margin::{cuts, outline, Outline},
        CanopyParams, Element,
    },
    rng::Rng,
};
use std::{f64::consts::TAU, ops::Range};

/// The share of the join over which the margin's teeth and lobes fade: a
/// seam has no free edge for them to cut.
pub(super) const MARGIN: f64 = 0.1;
/// The least of a segment's own half width that stands between a rib and
/// its seam. Ribs that lie together (`leafletFanArc` zero) leave it no room
/// across, so the sheet stands in shut pleats that deep.
const PLEAT: f64 = 0.25;
/// Keys the fingers' draws, which every leaf of the species shares.
const FINGERS: u32 = 0x6a01_4ed5;

/// One transverse section of the segment's own blade: how far up it stands
/// and its vertices, left margin to right, each with its place across.
pub(super) struct Row {
    pub(super) t: f64,
    pub(super) across: Vec<(Vec3, f64)>,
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

/// The segments in order across the leaf, left to right, then its spines.
pub(super) struct Fan {
    pub(super) segments: Vec<Segment>,
    /// How many of them join, before the spines.
    pub(super) joined: usize,
    /// The one that ends the petiole or the costa.
    pub(super) end: usize,
    pub(super) rows: Vec<Row>,
    /// The row that stands on the stations, and how far up that is: the base,
    /// or the notch of a blade that grows back past its stalk.
    pub(super) foot: usize,
    pub(super) notch: f64,
    /// The row the segments come apart at, never behind the stalk.
    pub(super) fork: usize,
    pub(super) join: f64,
    /// How far across its blade each row's seam lies.
    pub(super) seams: Vec<f64>,
    pub(super) scatter: f64,
    pub(super) variation: f64,
}

/// A vertex index for every segment, row and column. Neighbours name one
/// vertex wherever they share it.
pub(super) type Grid = Vec<Vec<Vec<u32>>>;

impl Fan {
    /// How much of the margin's teeth and lobes the join leaves.
    pub(super) fn free(&self) -> f64 {
        (1. - (self.join - self.notch) / MARGIN).max(0.)
    }

    /// How far neighbours have grown together at row `r`. The lobes behind a
    /// stalk stay free, and the seam closes from there on by degree.
    pub(super) fn closed(&self, r: usize) -> f64 {
        if self.notch == 0. {
            return 1.;
        }
        let past = self.rows[r].t.min(self.join) - self.notch;
        (past / self.notch.min(MARGIN)).clamp(0., 1.)
    }

    pub(super) fn new(base: &Element, p: &CanopyParams, segments: &[Segment]) -> Self {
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

    pub(super) fn rib(&self, i: usize, r: usize) -> Vec3 {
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
    pub(super) fn vertex(&self, i: usize, r: usize, c: usize, finger: &Finger) -> (Vec3, f64) {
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
    pub(super) fn vertices(&self, e: &mut Element, sections: &mut Vec<Range<usize>>) -> Grid {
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
pub(super) struct Finger {
    pub(super) from: Vec3,
    pub(super) about: Vec3,
    pub(super) angle: f64,
    pub(super) grown: f64,
    pub(super) join: f64,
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
