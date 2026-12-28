//! What a cut takes off wood that is already meshed: every limb stays, falls or
//! ends. No vertex moves; the triangles are sorted, and those a cut goes
//! through are divided along the very edge its tool left.
use super::{Curve, CurvePoint, CutShape, Saw, SurfaceMesh, Vec3};
use crate::tree::{CutFace, SawPlane};
use crate::Solid;

mod foot;

/// Where a cut ends one limb.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LimbEnd {
    pub run: u32,
    /// Metres along the wood from the root.
    pub along: f64,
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
}

/// A point of a divided triangle: `share` of the way from one vertex of the
/// chunk to another.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Between {
    pub from: u16,
    pub to: u16,
    pub share: f32,
}

/// A chunk's triangles on either side of a cut: what stays, then what falls.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PartedChunk {
    pub indices: [Vec<u16>; 2],
    /// Three points to a triangle, of those the cut goes through.
    pub divided: [Vec<Between>; 2],
    /// Whether some triangle goes with neither side, buried in wood.
    pub lost: bool,
}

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
}

impl CutEnd {
    /// How far along the wood from its end a ring still reaches the cut.
    fn near(&self) -> f64 {
        /// The rings either side of the cut hold triangles it goes through.
        const RING: f64 = 0.02;
        let cosine = self.saw.plane.normal.dot(self.saw.axis);
        let slant = (1.0 - cosine * cosine).max(0.0).sqrt() / cosine;
        let relief = (self.saw.tool).relief_along(self.saw.breadth, self.shape.rise().max(1.0));
        relief + (1.0 + slant) * self.saw.radius + RING
    }
}

impl Curve {
    /// Which limbs `region` takes: each is severed where it first enters it and
    /// loses all it bore beyond. `before` says how far each stood already, or
    /// nothing on a tree never cut.
    pub fn parting(&self, region: &Solid, before: &[f64]) -> Parting {
        const UNKNOWN: f64 = f64::NAN;
        let mut out = Parting {
            kept: vec![UNKNOWN; self.runs.len()],
            ends: Vec::new(),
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
                let first = self.points[self.runs[run].first as usize].along;
                let bearer = self.runs[run].parent as usize;
                let stood = before.get(run).copied().unwrap_or(f64::INFINITY);
                out.kept[run] = if out.kept.get(bearer).is_some_and(|&kept| kept < first) {
                    f64::NEG_INFINITY
                } else {
                    let end = self.entry(run, region).filter(|end| end.along < stood);
                    out.ends.extend(end);
                    end.map_or(stood, |end| end.along)
                };
            }
        }
        out.ends.sort_unstable_by_key(|end| end.run);
        out
    }

    /// Where a run first enters `region`.
    fn entry(&self, run: usize, region: &Solid) -> Option<LimbEnd> {
        const HAIR: f64 = 0.001;
        let limb = &self.runs[run];
        let points = &self.points[limb.first as usize..][..limb.count as usize];
        let limb_start = points[0].along;
        points.windows(2).find_map(|pair| {
            let [a, b] = [&pair[0], &pair[1]];
            let (share, plane) = region.entered(a.centre, b.centre)?;
            // A limb that starts where the cut goes keeps a hair of its length:
            // without any its end would face no way.
            let least = (limb_start + HAIR - a.along) / (b.along - a.along);
            if b.along <= limb_start + HAIR {
                return None;
            }
            let at = between(a, b, share.max(least));
            Some(LimbEnd {
                run: run as u32,
                along: at.along,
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
            // A ring in the very place of the end would leave it no direction.
            let whole = points
                .partition_point(|p| p.along < end.along - 1e-6)
                .max(1);
            out.points.extend(&points[..whole]);
            if let Some(next) = points.get(whole) {
                let last = &points[whole - 1];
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
    /// The triangles of `curve`'s mesh by where they go, a chunk at a time, and
    /// for each of `ends` the edge it leaves on what stays, piece by piece. The
    /// mesh keeps what stays, with what the cut divided in chunks of its own.
    pub fn wood(
        &self,
        curve: &Curve,
        mesh: &mut SurfaceMesh,
        ends: &[CutEnd],
    ) -> (Vec<PartedChunk>, Vec<BarkEdge>) {
        let mut out = vec![PartedChunk::default(); mesh.chunks.len()];
        let mut edges = vec![BarkEdge::default(); ends.len()];
        let mut divided = Divided::default();
        let mut table = std::mem::take(&mut mesh.run_table);
        for piece in &mut table {
            let kept = self.kept[piece.run as usize];
            let (chunk, out) = (piece.chunk as usize, &mut out[piece.chunk as usize]);
            let chunk = &mesh.chunks[chunk];
            let first = piece.span.first_index as usize;
            let indices = &chunk.indices[first..][..piece.span.index_count as usize];
            let from = out.indices[0].len();
            let end = ends.binary_search_by_key(&piece.run, |end| end.run).ok();
            if let Some(end) = end {
                let halves = out.divided[0].len();
                let span = End(&ends[end], mesh.along);
                span.part(chunk, indices, out, &mut edges[end]);
                if let Some(p) = out.divided[0].get(halves) {
                    edges[end].seat = (piece.chunk, p.from);
                }
                divided.add(piece, chunk, &out.divided[0][halves..]);
            } else if let Some(foot) = self.foot(curve, piece.run, ends, mesh.along) {
                let halves = out.divided[0].len();
                foot.part(chunk, indices, out);
                divided.add(piece, chunk, &out.divided[0][halves..]);
            } else {
                out.indices[usize::from(kept == f64::NEG_INFINITY)].extend(indices);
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

    /// Whether what hangs on run `limb` at `at` falls.
    pub fn takes(&self, curve: &Curve, limb: u32, at: Vec3) -> bool {
        let kept = self.kept[limb as usize];
        if kept.is_infinite() {
            return kept < 0.0;
        }
        let run = &curve.runs[limb as usize];
        let points = &curve.points[run.first as usize..][..run.count as usize];
        let away = |centre: Vec3| (centre - at).dot(centre - at);
        let nearest = points
            .iter()
            .min_by(|a, b| away(a.centre).total_cmp(&away(b.centre)));
        nearest.is_some_and(|point| point.along > kept)
    }
}

/// One end, and the metres its mesh's coords span.
struct End<'a>(&'a CutEnd, f64);

impl End<'_> {
    /// How far beyond the cut vertex `v` lies.
    fn beyond(&self, chunk: &super::SurfaceChunk, near: f64, v: u16) -> f64 {
        let along = f64::from(chunk.coords[2 * usize::from(v)]) / 65535.0 * self.1;
        let off = along - self.0.along;
        if off.abs() > near {
            return off;
        }
        self.0.shape.above(place(chunk, v))
    }

    fn part(
        &self,
        chunk: &super::SurfaceChunk,
        indices: &[u16],
        out: &mut PartedChunk,
        edge: &mut BarkEdge,
    ) {
        let near = self.0.near();
        for corners in indices.as_chunks::<3>().0 {
            let off = corners.map(|v| self.beyond(chunk, near, v));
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
                        ends[usize::from(k.is_some_and(|k| off[k] > 0.0))] = p.place(chunk);
                    }
                    edge.pieces.push(ends);
                }
            }
        }
    }
}

fn place(chunk: &super::SurfaceChunk, v: u16) -> Vec3 {
    let [x, y, z] = chunk.positions.as_chunks::<3>().0[usize::from(v)];
    Vec3::new(x.into(), y.into(), z.into())
}

impl Between {
    fn place(&self, chunk: &super::SurfaceChunk) -> Vec3 {
        let [a, b] = [self.from, self.to].map(|v| place(chunk, v));
        a + (b - a) * f64::from(self.share)
    }
}

/// Where a cut its corners lie `off` from crosses a triangle's sides.
fn crossings(corners: &[u16; 3], off: [f64; 3]) -> impl Iterator<Item = Between> + '_ {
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
fn divide(corners: &[u16; 3], off: [f64; 3], beyond: bool, out: &mut Vec<Between>) {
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
                let at = p.place(from);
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
