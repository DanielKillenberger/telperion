//! What a cut takes off wood that is already meshed: every limb stays, falls or
//! ends. No vertex moves; the triangles are sorted, and those a cut goes
//! through are divided along the very edge its tool left.
use super::{saw::FLATTEST, Curve, CurvePoint, CutShape, Saw, SurfaceMesh, Vec3};
use crate::math::sort_by;
use crate::pipeline::SLIVER_M;
use crate::tree::{CutFace, SawPlane};
use crate::Solid;

/// Where a cut ends one limb.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LimbEnd {
    pub run: u32,
    /// Metres along the wood from the root.
    pub along: f64,
    /// Where the cut came in: nearer the foot where so short a stub is drawn
    /// longer than it stands.
    pub met: f64,
    /// The place on the limb's middle, and its radius there.
    pub centre: Vec3,
    pub radius: f64,
    /// The side the cut came in by, facing what falls.
    pub plane: SawPlane,
}

/// Which limbs of a curve a cut takes: how far each stays, all of it, some or
/// none, and the ends that leaves.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Parting {
    pub kept: Vec<f64>,
    pub ends: Vec<LimbEnd>,
    /// Where it ends limbs within the face of what bears them (`Curve::past`).
    pub feet: Vec<LimbEnd>,
}

/// A point of a divided triangle: `share` of the way from one vertex of the
/// mesh to another.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Between<V = u16> {
    pub from: V,
    pub to: V,
    pub share: f32,
}

/// Triangles on either side of a cut: what stays, then what falls.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parted<V = u16> {
    pub indices: [Vec<V>; 2],
    /// Three points to a triangle, of those the cut goes through.
    pub divided: [Vec<Between<V>>; 2],
    /// Each run with wood that falls, in their order there, and how many of
    /// those indices and points there are once it is through.
    pub fell: Vec<(u32, [usize; 2])>,
}

/// One chunk's.
pub type PartedChunk = Parted;

/// Where the bark of a cut limb stops.
#[derive(Debug, Clone, Default)]
pub struct BarkEdge {
    /// Pieces of the way round, in any order, each turned as its triangle is.
    pub pieces: Vec<[Vec3; 2]>,
    /// A chunk with wood of this limb, and a vertex of it.
    pub seat: (u32, u16),
}

/// What shapes one cut end: its face, and how the wood round it is told apart.
#[derive(Debug, Clone)]
pub struct CutEnd {
    pub run: u32,
    pub along: f64,
    pub saw: Saw,
    pub shape: CutShape,
    /// How far off, in metres along the limb, the rings either side of the cut
    /// lie: they hold the triangles it goes through.
    pub ring: f64,
}

/// What shapes all that one cut ends, each list in run order.
#[derive(Debug, Clone, Default)]
pub struct CutEnds {
    pub shown: Vec<CutEnd>,
    /// The limbs ended within the face of what bears them, which hides their
    /// ends: they show no face of their own.
    pub hidden: Vec<CutEnd>,
}

impl CutEnds {
    /// What ends `run`, and its place among the ends that show a face.
    pub fn of(&self, run: u32) -> Option<(Option<usize>, &CutEnd)> {
        let find = |ends: &[CutEnd]| ends.binary_search_by_key(&run, |end| end.run).ok();
        let end = find(&self.shown).map(|k| (Some(k), &self.shown[k]));
        end.or_else(|| find(&self.hidden).map(|k| (None, &self.hidden[k])))
    }
}

impl CutEnd {
    /// `ring` for a limb whose cut shows.
    pub const RING: f64 = 0.02;

    /// How far along the wood from its end a ring still reaches the cut.
    pub fn near(&self) -> f64 {
        let cosine = self.saw.plane.normal.dot(self.saw.axis);
        let slant = (1.0 - cosine * cosine).max(0.0).sqrt() / cosine;
        let relief = (self.saw.tool).relief_along(self.saw.breadth, self.shape.rise().max(1.0));
        relief + (1.0 + slant) * self.saw.radius + self.ring
    }

    /// How far beyond the cut a point of the bark lies, `along` the wood; where
    /// it is not `near`, by the way along alone.
    pub fn beyond(&self, at: Vec3, along: f64, near: f64) -> f64 {
        let off = along - self.along;
        if off.abs() > near {
            off
        } else {
            self.shape.above(at)
        }
    }

    /// Sorts the triangles `indices` of this limb into `out`, and adds to
    /// `edge` where the cut goes through them. `vertex` tells where one is and
    /// how many metres along the wood.
    pub fn part<V: Copy + PartialEq>(
        &self,
        indices: &[V],
        vertex: impl Fn(V) -> (Vec3, f64),
        out: &mut Parted<V>,
        edge: &mut BarkEdge,
    ) {
        let near = self.near();
        let beyond = |v: V| {
            let (at, along) = vertex(v);
            self.beyond(at, along, near)
        };
        for corners in indices.as_chunks::<3>().0 {
            let off = corners.map(beyond);
            match off.iter().filter(|&&off| off > 0.0).count() {
                0 => out.indices[0].extend(corners),
                3 => out.indices[1].extend(corners),
                _ => {
                    for (side, points) in out.divided.iter_mut().enumerate() {
                        divide(corners, off, side == 1, points);
                    }
                    // From where the bark's end comes into the triangle to
                    // where it leaves, whichever corner lies beyond.
                    let mut ends = [Vec3::ZERO; 2];
                    for p in crossings(corners, off) {
                        let k = corners.iter().position(|&v| v == p.from);
                        let place = p.place(|v| vertex(v).0);
                        ends[usize::from(k.is_some_and(|k| off[k] > 0.0))] = place;
                    }
                    edge.pieces.push(ends);
                }
            }
        }
    }
}

/// What a limb keeps that starts where the cut goes, in metres: without any
/// its end would face no way.
pub(in crate::pipeline::surface) const HAIR: f64 = 0.001;

impl Curve {
    /// Which limbs `region` takes: each is severed where it first enters it and
    /// loses all it bore beyond. `before` says how far each stood already, or
    /// nothing on a tree never cut.
    pub fn parting(&self, region: &Solid, before: &[f64]) -> Parting {
        const UNKNOWN: f64 = f64::NAN;
        let mut out = Parting {
            kept: vec![UNKNOWN; self.runs.len()],
            ends: Vec::new(),
            feet: Vec::new(),
        };
        let mut line = Vec::new();
        for run in 0..self.runs.len() {
            // From the limb nearest the root on, since each goes with its bearer.
            let mut at = run as u32;
            while at != u32::MAX && out.kept[at as usize].is_nan() {
                line.push(at as usize);
                at = self.runs[at as usize].parent;
            }
            while let Some(run) = line.pop() {
                let stood = before.get(run).copied().unwrap_or(f64::INFINITY);
                out.kept[run] = if let Some((stays, foot)) = self.past(run, region, stood, &out) {
                    out.feet.extend(foot);
                    stays
                } else {
                    let end = self.entry(run, region).filter(|end| end.along < stood);
                    out.ends.extend(end);
                    end.map_or(stood, |end| end.along)
                };
            }
        }
        for ends in [&mut out.ends, &mut out.feet] {
            sort_by(ends, |a, b| a.run.cmp(&b.run));
        }
        out
    }

    /// Of a run that `stood` so far and joins its bearer past where that ends:
    /// how far it stays, and where `cut` ends it. Such a one may start on this
    /// side of the cut all the same, within a bearer that leans. Where it then
    /// comes through the bearer's own face it is cut, and that face hides both
    /// its ends.
    fn past(
        &self,
        run: usize,
        region: &Solid,
        stood: f64,
        cut: &Parting,
    ) -> Option<(f64, Option<LimbEnd>)> {
        const FALLS: f64 = f64::NEG_INFINITY;
        let points = self.run_points(&self.runs[run]);
        let bearer = self.runs[run].parent;
        let first = points[0].along;
        let kept = *cut.kept.get(bearer as usize).filter(|&&k| k < first)?;
        if kept == FALLS || cut.feet.iter().any(|foot| foot.run == bearer) {
            return Some((FALLS, None));
        }
        let Some(face) = cut.ends.iter().rev().find(|end| end.run == bearer) else {
            // An earlier cut ended the bearer, whose face hides what is left.
            return Some((stood, None));
        };
        let SawPlane { normal, offset } = face.plane;
        // Along the cut's plane a bearer runs too flat for its face to lie there.
        let seated = self.way(face).dot(normal) >= FLATTEST;
        let foot = self.entry(run, region).filter(|end| {
            // A limb that slants comes through longer than it is wide.
            let reach = end.radius / self.way(end).dot(normal);
            let hidden = end.centre.distance(face.centre) + reach < face.radius;
            let starts = points[0].centre.dot(normal) < offset;
            seated && starts && end.plane == face.plane && hidden
        });
        Some(match foot {
            Some(foot) if foot.along < stood => (foot.along, Some(foot)),
            Some(_) => (stood, None),
            None => (FALLS, None),
        })
    }

    /// The way a limb runs into its end, as its face is seated by (`ended`).
    fn way(&self, end: &LimbEnd) -> Vec3 {
        let points = self.run_points(&self.runs[end.run as usize]);
        (end.centre - points[whole(points, end.along) - 1].centre).normalized()
    }

    /// Where a run first enters `region`.
    fn entry(&self, run: usize, region: &Solid) -> Option<LimbEnd> {
        let limb = &self.runs[run];
        let points = &self.points[limb.first as usize..][..limb.count as usize];
        let limb_start = points[0].along;
        let last = points[points.len() - 1].along;
        let line = points.iter().map(|p| (p.centre, p.along));
        // What stands on no other limb goes with its foot.
        let out = match self.runs.get(limb.parent as usize) {
            None => limb_start,
            Some(bearer) => {
                let on = self.run_points(bearer);
                let at = on.partition_point(|p| p.along < limb_start);
                region.past_foot(line, on[at.min(on.len() - 1)].radius)
            }
        };
        points.windows(2).find_map(|pair| {
            let [a, b] = [&pair[0], &pair[1]];
            if a.along < out {
                return None;
            }
            let (share, plane) = region.entered(a.centre, b.centre)?;
            let least = (limb_start + HAIR - a.along) / (b.along - a.along);
            if b.along <= limb_start + HAIR {
                return None;
            }
            let at = between(a, b, share.max(least));
            // The end of a limb that only touches the region stays.
            if last - at.along < SLIVER_M {
                return None;
            }
            Some(LimbEnd {
                run: run as u32,
                along: at.along,
                met: between(a, b, share).along,
                centre: at.centre,
                radius: at.radius,
                plane,
            })
        })
    }

    /// The limbs that end at `ends`, each up to there and with its face, and
    /// nothing of the rest: all that shapes the faces.
    pub fn ended(&self, ends: &[LimbEnd], faces: Vec<CutFace>) -> Self {
        let mut out = Self {
            points: Vec::new(),
            runs: Vec::new(),
            clusters: Vec::new(),
            unclustered: None,
            sections: self.sections.clone(),
            collars: self.collars.clone(),
            sites: Vec::new(),
            fillets: Vec::new(),
            faces,
            saws: Vec::new(),
            ..*self
        };
        for (k, end) in ends.iter().enumerate() {
            let run = &self.runs[end.run as usize];
            let points = &self.points[run.first as usize..][..run.count as usize];
            let first = out.points.len() as u32;
            out.points.extend(&points[..whole(points, end.along)]);
            let next = points.partition_point(|p| p.along < end.along);
            if let Some(next) = points.get(next.max(1)) {
                let last = &points[points.partition_point(|p| p.along < next.along) - 1];
                let share = (end.along - last.along) / (next.along - last.along);
                out.points.push(between(last, next, share));
            }
            let sites = super::CambialSite::on(&self.sites, run.first);
            out.sites
                .extend(sites.iter().map(|&s| super::CambialSite { first, ..s }));
            let fillet = self.fillet(run.first).cloned();
            out.fillets
                .extend(fillet.map(|f| super::Fillet { first, ..f }));
            out.faces[k].at = k as u32;
            out.runs.push(super::CurveRun {
                first,
                count: out.points.len() as u32 - first,
                cut: true,
                parent: u32::MAX,
                ..*run
            });
        }
        out.seat_saws();
        out
    }
}

/// How many points of a limb that ends `along` it stay before its end. One
/// hardly before it would give the end the way of a crumb.
fn whole(points: &[CurvePoint], along: f64) -> usize {
    let before = |p: &CurvePoint| p.along < along - SLIVER_M;
    points.partition_point(before).max(1)
}

/// The point `share` of the way from one to the next.
fn between(a: &CurvePoint, b: &CurvePoint, share: f64) -> CurvePoint {
    let mix = |a: f64, b: f64| a + (b - a) * share;
    CurvePoint {
        centre: a.centre + (b.centre - a.centre) * share,
        radius: mix(a.radius, b.radius),
        along: mix(a.along, b.along),
        ..*if share < 0.5 { a } else { b }
    }
}

impl Parting {
    /// The mesh's triangles by where they go, a chunk at a time, and for each
    /// of the shown ends of `cut` the edge it leaves on what stays, piece by
    /// piece. The mesh keeps what stays, with what the cut divided in chunks of
    /// its own.
    pub fn wood(&self, mesh: &mut SurfaceMesh, cut: &CutEnds) -> (Vec<PartedChunk>, Vec<BarkEdge>) {
        let mut out = vec![PartedChunk::default(); mesh.chunks.len()];
        let mut edges = vec![BarkEdge::default(); cut.shown.len()];
        let mut divided = Divided::default();
        let mut table = std::mem::take(&mut mesh.run_table);
        for piece in &mut table {
            let kept = self.kept[piece.run as usize];
            let (chunk, out) = (piece.chunk as usize, &mut out[piece.chunk as usize]);
            let chunk = &mesh.chunks[chunk];
            let first = piece.span.first_index as usize;
            let indices = &chunk.indices[first..][..piece.span.index_count as usize];
            let from = out.indices[0].len();
            if let Some((end, by)) = cut.of(piece.run) {
                let halves = out.divided[0].len();
                let vertex = |v: u16| {
                    let along = f64::from(chunk.coords[2 * usize::from(v)]) / 65535.0;
                    (place(chunk, v), along * mesh.along)
                };
                let mut hidden = BarkEdge::default();
                let edge = end.map_or(&mut hidden, |end| &mut edges[end]);
                by.part(indices, vertex, out, edge);
                if let Some(p) = out.divided[0].get(halves) {
                    edge.seat = (piece.chunk, p.from);
                }
                divided.add(piece, chunk, &out.divided[0][halves..]);
            } else {
                out.indices[usize::from(kept == f64::NEG_INFINITY)].extend(indices);
            }
            let falls = [out.indices[1].len(), out.divided[1].len()];
            if out.fell.last().map_or([0; 2], |fell| fell.1) != falls {
                out.fell.push((piece.run, falls));
            }
            piece.span.first_index = from as u32;
            piece.span.index_count = (out.indices[0].len() - from) as u32;
        }
        for (chunk, out) in mesh.chunks.iter_mut().zip(&out) {
            chunk.indices.clone_from(&out.indices[0]);
        }
        let first = mesh.chunks.len() as u32;
        table.extend(divided.table.into_iter().map(|mut piece| {
            piece.chunk += first;
            piece
        }));
        mesh.chunks.extend(divided.chunks);
        mesh.run_table = table;
        (out, edges)
    }

    /// Whether only a foot stays of run `limb`, within its bearer. Nothing
    /// hangs there.
    pub fn is_foot(&self, limb: u32) -> bool {
        let foot = self.feet.binary_search_by_key(&limb, |foot| foot.run);
        foot.is_ok()
    }

    /// Whether what hangs on run `limb` at `at` falls.
    pub fn takes(&self, curve: &Curve, limb: u32, at: Vec3) -> bool {
        self.falls(limb, curve.seat(limb, at))
    }

    /// Whether what hangs on run `limb`, `along` the wood, falls: what stands
    /// past where the cut came in, though the stub is drawn longer.
    pub(crate) fn falls(&self, limb: u32, along: f64) -> bool {
        let kept = self.kept[limb as usize];
        let end = self.ends.binary_search_by_key(&limb, |end| end.run);
        let kept = end.map_or(kept, |end| self.ends[end].met);
        kept == f64::NEG_INFINITY || along > kept || self.is_foot(limb)
    }

    /// Whether what stands on the bark of run `limb` at `at` falls: with the
    /// bark under it, on whichever side of the cut's own face that is.
    pub fn bares(&self, curve: &Curve, cut: &CutEnds, limb: u32, at: Vec3) -> bool {
        match cut.of(limb) {
            Some((None, _)) => true,
            Some((_, end)) => (curve.foot(limb, at))
                .is_some_and(|foot| end.beyond(at, foot.along, end.near()) > 0.0),
            None => self.kept[limb as usize] == f64::NEG_INFINITY,
        }
    }
}

impl Curve {
    /// How far along the wood what hangs on run `limb` at `at` is; nowhere on a
    /// run of no length.
    pub fn seat(&self, limb: u32, at: Vec3) -> f64 {
        self.foot(limb, at).map_or(f64::NAN, |foot| foot.along)
    }

    /// The place on the middle of run `limb` nearest to `at`.
    pub(crate) fn foot(&self, limb: u32, at: Vec3) -> Option<CurvePoint> {
        let run = &self.runs[limb as usize];
        let points = &self.points[run.first as usize..][..run.count as usize];
        let feet = points.windows(2).map(|pair| {
            let [a, b] = [&pair[0], &pair[1]];
            let way = b.centre - a.centre;
            let share = (at - a.centre).dot(way) / way.dot(way).max(f64::MIN_POSITIVE);
            between(a, b, share.clamp(0.0, 1.0))
        });
        let far = |foot: &CurvePoint| foot.centre.distance(at);
        feet.min_by(|a, b| far(a).total_cmp(&far(b)))
    }
}

fn place(chunk: &super::SurfaceChunk, v: u16) -> Vec3 {
    let [x, y, z] = chunk.positions.as_chunks::<3>().0[usize::from(v)];
    Vec3::new(x.into(), y.into(), z.into())
}

impl<V: Copy> Between<V> {
    /// Where it is, by where the mesh's vertices are.
    pub fn place(&self, vertex: impl Fn(V) -> Vec3) -> Vec3 {
        let [a, b] = [self.from, self.to].map(vertex);
        a + (b - a) * f64::from(self.share)
    }
}

/// Where a cut its corners lie `off` from crosses a triangle's sides.
fn crossings<V: Copy>(corners: &[V; 3], off: [f64; 3]) -> impl Iterator<Item = Between<V>> + '_ {
    (0..3).filter_map(move |k| {
        let next = (k + 1) % 3;
        let crosses = (off[k] > 0.0) != (off[next] > 0.0);
        crosses.then(|| Between {
            from: corners[k],
            to: corners[next],
            share: (off[k] / (off[k] - off[next])) as f32,
        })
    })
}

/// The part of a triangle on one side of a cut its corners lie `off` from.
fn divide<V: Copy + PartialEq>(
    corners: &[V; 3],
    off: [f64; 3],
    beyond: bool,
    out: &mut Vec<Between<V>>,
) {
    let mut crossed = crossings(corners, off).peekable();
    let mut part = Vec::with_capacity(4);
    for k in 0..3 {
        let from = corners[k];
        if (off[k] > 0.0) == beyond {
            part.push(Between {
                from,
                to: from,
                share: 0.0,
            });
        }
        part.extend(crossed.next_if(|p| p.from == from && p.to == corners[(k + 1) % 3]));
    }
    for k in 2..part.len() {
        out.extend([part[0], part[k - 1], part[k]]);
    }
}

/// The points one chunk of divided triangles has: whole triangles, their indices
/// in sixteen bits, and half a megabyte of a drawn tree, so that a frame uploads
/// one or two of them. A cut fills as many chunks as it needs.
const DIVIDED_POINTS: usize = 3 * 4096;

/// The parts of divided triangles that stay, as chunks a later cut can sort.
#[derive(Default)]
struct Divided {
    chunks: Vec<super::SurfaceChunk>,
    table: Vec<super::WoodRun>,
}

impl Divided {
    fn add(&mut self, piece: &super::WoodRun, from: &super::SurfaceChunk, points: &[Between]) {
        for points in points.chunks(DIVIDED_POINTS) {
            let room =
                |c: &super::SurfaceChunk| c.positions.len() / 3 + points.len() <= DIVIDED_POINTS;
            if !self.chunks.last().is_some_and(room) {
                self.chunks.push(super::SurfaceChunk::default());
            }
            let chunk = self.chunks.len() - 1;
            let into = &mut self.chunks[chunk];
            let first = into.indices.len();
            for (k, p) in points.iter().enumerate() {
                let at = p.place(|v| place(from, v));
                into.positions.extend([at.x, at.y, at.z].map(|v| v as f32));
                let coord = |c: usize| {
                    let [a, b] =
                        [p.from, p.to].map(|v| f32::from(from.coords[2 * usize::from(v) + c]));
                    (a + (b - a) * p.share).round() as u16
                };
                into.coords.extend([coord(0), coord(1)]);
                into.indices.push((first + k) as u16);
            }
            self.table.push(super::WoodRun {
                run: piece.run,
                chunk: chunk as u32,
                span: super::SurfaceRun {
                    first_index: first as u32,
                    index_count: points.len() as u32,
                    largest_radius: piece.span.largest_radius,
                },
            });
        }
    }
}
