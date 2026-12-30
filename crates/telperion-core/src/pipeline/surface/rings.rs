//! The ring step: the rings swept over every solved path, as the float32
//! points the wood draws and seated leaves read in place. It is a Plan
//! artifact; the mesh step and the leaves both read it, and the wood takes
//! its positions, coords and run table once the mesh step is done.
use super::curve::{Curve, Traced};
use super::*;
use crate::math::whole;
use crate::tree::Section;
use std::sync::OnceLock;

/// What a sweep is for.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sweep {
    /// A drawn wood's layout: the runs widest first, each capped, with every
    /// vertex's coords and the run table. Bare rings are only the ring
    /// points, in path order, all that seated leaves read without a wood.
    pub(crate) drawn: bool,
    /// Each node's contact rings, which only seated leaves read.
    pub(crate) edges: bool,
    /// Each ring's distance along in place of a drawn wood's bark coords:
    /// all the prepared surface reads of them.
    pub(crate) distances: bool,
}

pub(crate) struct Rings {
    /// Each chunk's points: three floats a vertex, every ring of a piece,
    /// then its caps where drawn; and two floats a vertex of coords, where
    /// drawn.
    pub(super) chunks: Vec<RingChunk>,
    /// Each node's lower and upper ring, then the first and last ring of the
    /// piece that answers for it, as ring addresses (`chunks::address`),
    /// and its lower ring's place (`chunks::record`), where the sweep kept
    /// them.
    pub(super) edges: Vec<Option<[usize; 5]>>,
    /// The runs and their pieces, in the sweep's order.
    pub(super) layout: Layout,
    /// The run table as swept, one entry a piece, where drawn: widest run
    /// first, ties in path order, each span before the mesh step drops any
    /// triangle.
    pub(super) runs: Vec<WoodRun>,
    /// The path each run of the table was swept from, where drawn.
    pub(super) order: Vec<u32>,
    /// The most sides a ring is cut with.
    pub(super) segments: usize,
    /// The longest distance along the wood, which coords are quantised over.
    pub(super) along: f64,
    /// The workers the sweep ran on, where it ran in parallel.
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    pub(super) workers: Option<usize>,
}

/// One chunk's points, and its coords (`encode::coord`) or its rings'
/// distances along.
#[derive(Debug, Default, Clone)]
pub(crate) struct RingChunk {
    pub(super) positions: Vec<f32>,
    pub(super) coords: Vec<u16>,
    pub(super) sky_visibility: Vec<u8>,
    pub(super) ages: Vec<u8>,
    pub(super) girths: Vec<u16>,
    pub(super) distances: Vec<f32>,
}

/// What a sweep keeps beside each point.
#[derive(Debug, Clone, Copy)]
pub(super) enum Coords {
    /// Nothing: bare rings.
    None,
    /// Bark coords, the distance along quantised over the wood's longest.
    Bark(f64),
    /// One distance along a ring, as a float.
    Distances,
}

impl Rings {
    /// The wood: these rings' chunks and run table, moved, around the faces
    /// the mesh step built on them.
    pub(crate) fn into_mesh(self, faces: Faces) -> SurfaceMesh {
        let run_table = faces.run_table.unwrap_or(self.runs);
        let chunks = self.chunks.into_iter().zip(faces.chunks);
        SurfaceMesh {
            chunks: chunks
                .map(|(rings, faces)| SurfaceChunk {
                    positions: rings.positions,
                    normals: faces.normals,
                    coords: rings.coords,
                    sky_visibility: rings.sky_visibility,
                    ages: rings.ages,
                    girths: rings.girths,
                    indices: faces.indices,
                })
                .collect(),
            bounds: faces.bounds,
            along: self.along,
            runs: run_table.len(),
            run_table,
            dropped: faces.dropped,
        }
    }

    /// The box around every point.
    pub(super) fn bounds(&self) -> Bounds {
        bounds(self.chunks.iter().map(|c| &c.positions[..]))
    }
}

/// Sweeps the rings of every solved path: a drawn wood in chunks of at most
/// `CHUNK_VERTICES` vertices, bare rings in one.
pub(crate) fn rings_with_extra(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    sweep: Sweep,
) -> Result<Rings> {
    let limit = if sweep.drawn {
        CHUNK_VERTICES
    } else {
        usize::MAX
    };
    rings_mode(tree, height, params, extra, sweep, None, true, limit)
}

/// A drawn wood's rings read from `traced`, the curve of the same tree:
/// its run order, and each run's samples and frames to the bit, never
/// swept again.
pub(crate) fn drawn_from_with_extra(
    traced: &Traced,
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    edges: bool,
) -> Result<Rings> {
    let sweep = Sweep {
        drawn: true,
        edges,
        distances: false,
    };
    rings_mode(
        tree,
        height,
        params,
        extra,
        sweep,
        Some(traced),
        true,
        CHUNK_VERTICES,
    )
}

/// The rings, each run swept here or, for a drawn wood, read from the
/// curve `traced` where one is given.
#[allow(clippy::too_many_arguments)]
pub(super) fn rings_mode(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    sweep: Sweep,
    traced: Option<&Traced>,
    parallel_allowed: bool,
    limit: usize,
) -> Result<Rings> {
    tree.validate()?;
    params.validate()?;
    crate::pipeline::surface::height(height)?;
    let segments = segments_with_extra(params, extra);
    let edges = if sweep.edges {
        filled(tree.nodes.len(), None)?
    } else {
        Vec::new()
    };
    let mut out = Rings {
        chunks: Vec::new(),
        edges,
        layout: Layout::default(),
        runs: Vec::new(),
        order: Vec::new(),
        segments,
        along: 0.0,
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        workers: None,
    };
    let mut owned = traced.is_none().then(|| paths(tree)).transpose()?;
    if traced
        .map(|t| &t.paths)
        .or(owned.as_ref())
        .unwrap()
        .runs
        .is_empty()
    {
        return Ok(out);
    }
    tree.validate_solved()?;
    let height = height.max(1e-6);
    let rounds = angular::Rounds::new(segments)?;
    let distance = distances(tree)?;
    let owned_collars;
    let collars = match traced {
        Some(traced) => &traced.curve.collars[..],
        None => {
            owned_collars = buttress::trunk_collars(tree, height, params);
            &owned_collars[..]
        }
    };
    let paths = if let Some(t) = traced {
        &t.paths
    } else {
        let paths = owned.as_mut().unwrap();
        super::vascular::prepare(tree, paths, params, extra, height, &distance, collars);
        paths
    };
    out.along = distance.iter().copied().fold(0.0, f64::max);
    let at = Swept {
        tree,
        height,
        params,
        extra,
        paths,
        distance: &distance,
        rounds: &rounds,
        collars,
    };
    let longest = at.longest()?;
    let mut scratch = Scratch::new(longest)?;
    // The packed mesh scales both stem and root distances by this same maximum.
    if let Some(traced) = traced {
        for run in &traced.curve.runs[paths.runs.len()..] {
            out.along = out
                .along
                .max(traced.curve.run_points(run).last().unwrap().along);
        }
    } else {
        for path_id in paths.runs.len()..at.run_count() {
            let (samples, _) = scratch.sweep(at, path_id);
            out.along = out.along.max(samples.last().unwrap().d);
        }
    }
    let curve = traced.filter(|_| sweep.drawn).map(|t| &t.curve);
    let ordered = if let Some(traced) = traced.filter(|_| sweep.drawn) {
        let mut order = reserved(traced.order.len())?;
        let runs = traced.order.iter().zip(&traced.curve.runs);
        order.extend(runs.map(|(&path_id, run)| (path_id, run.largest_radius)));
        order
    } else if sweep.drawn {
        rank(at, &mut scratch)?
    } else {
        widths(at, &mut scratch)?
    };
    let rings = ordered.iter().map(|o| (at.rings(o.0), at.sides(o)));
    out.layout = Layout::new(rings, sweep.drawn, limit)?;
    let coords = match (sweep.drawn, sweep.distances) {
        (false, _) => Coords::None,
        (true, false) => Coords::Bark(out.along),
        (true, true) => Coords::Distances,
    };
    if sweep.edges {
        at.record(&mut out.edges, &ordered, &out.layout);
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    if parallel_allowed && sweep.drawn {
        let admitted = parallel::admitted(at, &ordered, longest, &out.layout);
        if let Some(workers) = admitted {
            drop(scratch);
            return match parallel::rings(at, curve, &ordered, &mut out, longest, workers) {
                Ok(()) => table(ordered, out),
                Err(_) => rings_mode(tree, height, params, extra, sweep, traced, false, limit),
            };
        }
    }
    #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
    let _ = parallel_allowed;
    let pieces = &out.layout.pieces;
    out.chunks = written(
        at,
        curve,
        &ordered,
        &out.layout,
        pieces,
        coords,
        &mut scratch,
    )?;
    if !sweep.drawn {
        return Ok(out);
    }
    table(ordered, out)
}

/// The chunks `pieces` fill, whole runs of them in order, each chunk
/// reserved at its exact size as its first piece is written. Each run is
/// read from `curve` where one is given, else swept.
pub(super) fn written(
    at: Swept,
    curve: Option<&Curve>,
    ordered: &[(usize, f64)],
    layout: &Layout,
    pieces: &[Piece],
    coords: Coords,
    scratch: &mut Scratch,
) -> Result<Vec<RingChunk>> {
    let drawn = !matches!(coords, Coords::None);
    let ages = at.extra.ages;
    let Some(first) = pieces.first().map(|p| p.chunk) else {
        return Ok(Vec::new());
    };
    let count = pieces.last().map_or(0, |p| p.chunk + 1) - first;
    let mut chunks: Vec<RingChunk> = reserved(count)?;
    let rings = match coords {
        Coords::Distances => layout.rings()?,
        _ => Vec::new(),
    };
    for run in pieces.chunk_by(|a, b| a.run == b.run) {
        for piece in run {
            if piece.chunk - first == chunks.len() {
                let vertices = layout.chunks[piece.chunk];
                let per = |n: usize| match coords {
                    Coords::Bark(_) => n * 2,
                    _ => 0,
                };
                let sky_cap = match coords {
                    Coords::Bark(_) => vertices,
                    _ => 0,
                };
                chunks.push(RingChunk {
                    positions: reserved(vertices * 3)?,
                    coords: reserved(per(vertices))?,
                    sky_visibility: reserved(sky_cap)?,
                    ages: reserved(ages.map_or(0, |_| sky_cap * 2))?,
                    girths: reserved(ages.map_or(0, |_| sky_cap))?,
                    distances: reserved(rings.get(piece.chunk).copied().unwrap_or(0))?,
                });
            }
        }
        let path_id = ordered[run[0].run].0;
        let (samples, frame) = match curve {
            Some(curve) => scratch.read(curve, run[0].run),
            None => scratch.sweep(at, path_id),
        };
        let sides = run[0].sides;
        let ring = samples.len() * sides;
        let section = at.section(path_id);
        let shape = (
            section.as_ref(),
            at.is_trunk(path_id),
            at.is_root(path_id),
            at.bearer(path_id).is_some(),
            at.is_grounded(path_id),
        );
        let dead = at.is_dead(path_id);
        let mut v = 0;
        emit_run(
            samples,
            frame,
            at.ring(sides, path_id),
            shape,
            drawn,
            |xyz, coord, sky_vis| {
                for piece in run {
                    // Run vertex `v`: a ring the piece holds, or the cap it holds;
                    // a split run's last piece takes its first ring again from
                    // the first piece before its bottom cap.
                    if matches!(coords, Coords::Bark(_)) && v == ring && piece.repeats() {
                        let (lead, segments) = (run[0], sides);
                        let (held, rest) = chunks.split_at_mut(piece.chunk - first);
                        let (from, to) = (&held[lead.chunk - first], &mut rest[0]);
                        let at = |n: usize| lead.base * n..(lead.base + segments) * n;
                        to.positions.extend_from_slice(&from.positions[at(3)]);
                        to.coords.extend_from_slice(&from.coords[at(2)]);
                        to.sky_visibility
                            .extend_from_slice(&from.sky_visibility[at(1)]);
                        if ages.is_some() {
                            to.ages.extend_from_slice(&from.ages[at(2)]);
                            to.girths.extend_from_slice(&from.girths[at(1)]);
                        }
                    }
                    let holds = run.len() == 1
                        || if v < ring {
                            (piece.first..piece.first + piece.rings).contains(&(v / sides))
                        } else {
                            (v == ring && (piece.lead || piece.repeats()))
                                || (v > ring && piece.tail)
                        };
                    if holds {
                        let chunk = &mut chunks[piece.chunk - first];
                        chunk.positions.extend(xyz);
                        match coords {
                            Coords::Bark(along) => {
                                let [d, angle] = coord.map(f64::from);
                                chunk.coords.extend(encode::coord(d, angle, along));
                                chunk.sky_visibility.push(
                                    crate::pipeline::grow::light::quantize_sky_visibility(
                                        f64::from(sky_vis),
                                    ),
                                );
                                if let Some(ages) = ages {
                                    // The caps, the last two vertices, take
                                    // the run's first ring and its last.
                                    let own = if v == ring { 0 } else { v / sides };
                                    let radius = samples[own.min(samples.len() - 1)].r;
                                    chunk
                                        .ages
                                        .extend(ages.codes(radius, f64::from(xyz[1]), dead));
                                    chunk.girths.push(encode::girth(radius, along));
                                }
                            }
                            Coords::Distances if v < ring && v % sides == 0 => {
                                chunk.distances.push(coord[0]);
                            }
                            _ => {}
                        }
                    }
                }
                v += 1;
            },
        )?;
    }
    Ok(chunks)
}

/// One run's samples and frames, reused run after run.
pub(super) struct Scratch {
    samples: Vec<Sample>,
    frame: Vec<(Vec3, Vec3)>,
    /// The frames' own scratch: each segment's direction.
    directions: Vec<Vec3>,
}
impl Scratch {
    pub(super) fn new(longest: usize) -> Result<Self> {
        Ok(Self {
            samples: reserved(longest)?,
            frame: reserved(longest)?,
            directions: reserved(longest)?,
        })
    }

    /// Samples path `path_id`'s run and frames it.
    pub(super) fn sweep(&mut self, at: Swept, path_id: usize) -> (&[Sample], &[(Vec3, Vec3)]) {
        at.sample(path_id, &mut self.samples);
        let seed = if at.is_root(path_id) {
            Some((Vec3::Y, Vec3::Y))
        } else {
            seed(at.tree, at.paths, &at.paths.runs[path_id])
        };
        let straight = at.paths.straight_edges(path_id, self.samples.len());
        frames(
            &self.samples,
            &mut self.directions,
            &mut self.frame,
            seed,
            straight,
        );
        if at.is_root(path_id) {
            // A tight downward bend swings the crest much farther than its axis.
            // Lay bark over the longer of the two chords, keeping the centreline
            // metric on the inside of a bend where the crest contracts.
            let mut prev = self.samples[0];
            let mut crest = prev.p + self.frame[0].0 * prev.r;
            for (s, &(up, _)) in self.samples.iter_mut().zip(&self.frame).skip(1) {
                let next = s.p + up * s.r;
                s.d = prev.d + s.p.distance(prev.p).max(next.distance(crest));
                prev = *s;
                crest = next;
            }
        }
        if let Some(shape) = at.section(path_id) {
            section::square(&shape, &mut self.frame);
        }
        (&self.samples, &self.frame)
    }

    /// Run `run` of `curve`: the samples and frames the sweep traced it
    /// from, as its points hold them.
    pub(super) fn read(&mut self, curve: &Curve, run: usize) -> (&[Sample], &[(Vec3, Vec3)]) {
        self.samples.clear();
        self.frame.clear();
        for p in curve.run_points(&curve.runs[run]) {
            self.samples.push(Sample {
                p: p.centre,
                r: p.radius,
                d: p.along,
                sky_vis: p.sky_visibility,
            });
            self.frame.push((p.normal, p.binormal));
        }
        (&self.samples, &self.frame)
    }
}

/// What a sweep reads: the tree and its paths, sampled around the ring.
#[derive(Clone, Copy)]
pub(super) struct Swept<'a> {
    pub(super) tree: &'a Tree,
    pub(super) height: f64,
    pub(super) params: &'a SurfaceParams,
    pub(super) extra: SurfaceExtra,
    pub(super) paths: &'a paths::Paths,
    pub(super) distance: &'a [f64],
    pub(super) rounds: &'a angular::Rounds,
    pub(super) collars: &'a [TrunkCollar],
}
impl Swept<'_> {
    /// Whether the flare buries a ring at the foot of every trunk, as
    /// `sample_path` sinks it.
    pub(super) fn buried(&self) -> bool {
        self.params.flare_depth * self.height > 0.0
    }

    /// Total runs: stem/branch paths followed by surface root runs.
    pub(super) fn run_count(&self) -> usize {
        self.paths.runs.len() + self.tree.roots.len()
    }

    pub(super) fn is_root(&self, path_id: usize) -> bool {
        path_id >= self.paths.runs.len()
    }

    pub(super) fn bearer(&self, path_id: usize) -> Option<crate::tree::RootBearer> {
        self.tree
            .roots
            .get(path_id.checked_sub(self.paths.runs.len())?)?
            .bearer
    }

    pub(super) fn is_trunk(&self, path_id: usize) -> bool {
        path_id < self.paths.runs.len() && self.paths.runs[path_id].trunk
    }

    /// Whether a path is a cane that stands on the ground by itself.
    fn is_grounded(&self, path_id: usize) -> bool {
        let path = self.paths.runs.get(path_id);
        path.is_some_and(|p| self.tree.grounded_cane(self.paths.nodes[p.start + 1]))
    }

    /// Whether a path's wood below the ground is set onto it.
    fn is_cleared(&self, path_id: usize) -> bool {
        !self.is_trunk(path_id) && !self.is_root(path_id) && !self.is_grounded(path_id)
    }

    /// The most samples a run takes: one a node of the longest path (plus a buried
    /// foot), or the longest root run.
    pub(super) fn longest(&self) -> Result<usize> {
        let runs = self.paths.runs.iter();
        let longest_path = runs
            .map(|p| p.end - p.start)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(Error::ResourceLimit("surface samples"))?;
        let longest_root = self
            .tree
            .roots
            .iter()
            .map(|r| r.samples.len())
            .max()
            .unwrap_or(0);
        Ok(longest_path.max(longest_root))
    }

    /// What every ring of `sides` sides of this sweep is drawn with.
    pub(super) fn ring(&self, sides: usize, path_id: usize) -> Ring<'_> {
        Ring {
            params: self.params,
            extra: self.extra,
            height: self.height,
            angular: self.rounds.of(sides),
            collars: self.collars,
            sites: super::CambialSite::on(&self.paths.relief, path_id as u32),
        }
    }

    /// The rings a path's run is swept in: one a node (and a buried foot), or root samples.
    pub(super) fn rings(&self, path_id: usize) -> usize {
        if let Some(root_idx) = path_id.checked_sub(self.paths.runs.len()) {
            return self.tree.roots[root_idx].samples.len();
        }
        let path = &self.paths.runs[path_id];
        path.end - path.start + usize::from(path.trunk && self.buried())
    }

    pub(super) fn sample(&self, path_id: usize, samples: &mut Vec<Sample>) {
        if let Some(root_idx) = path_id.checked_sub(self.paths.runs.len()) {
            samples.clear();
            let root = &self.tree.roots[root_idx];
            let offset = root.bearer.map_or(0., |b| {
                let distal = b.node as usize;
                let proximal = self.tree.nodes[distal].parent.unwrap() as usize;
                self.distance[proximal]
                    + b.fraction * (self.distance[distal] - self.distance[proximal])
            });
            for s in &root.samples {
                samples.push(Sample {
                    p: s.position,
                    r: s.radius,
                    d: offset + s.along,
                    sky_vis: self.tree.sample_sky_visibility(s.position) as f32,
                });
            }
            return;
        }
        let (tree, height, params) = (self.tree, self.height, self.params);
        let path = &self.paths.runs[path_id];
        sample_path(
            tree,
            height,
            params,
            self.extra,
            self.paths,
            path,
            self.distance,
            samples,
        );
    }

    /// The cell a path's run is drawn as, if the tree shapes it.
    pub(super) fn section(&self, path_id: usize) -> Option<Section> {
        if self.is_root(path_id) {
            return None;
        }
        let run = &self.paths.runs[path_id];
        section::standing(self.tree, self.height, self.params, self.paths, run)
    }

    /// Whether a path's run is dead wood.
    pub(super) fn is_dead(&self, path_id: usize) -> bool {
        !self.is_root(path_id) && {
            let run = &self.paths.runs[path_id];
            self.tree.is_dead(self.paths.nodes[run.end - 1])
        }
    }

    /// Whether a path's run is a strand of loose fibre.
    pub(super) fn is_fibre(&self, path_id: usize) -> bool {
        !self.is_root(path_id) && {
            let run = &self.paths.runs[path_id];
            let last = self.paths.nodes[run.end - 1] as u32;
            self.tree.fibre.contains(&last)
        }
    }

    /// The sides of a path's run whose widest ring is `radius`
    /// (`build::sides`).
    pub(super) fn sides(&self, &(path_id, radius): &(usize, f64)) -> usize {
        sides(radius, self.is_fibre(path_id), self.rounds.cap())
    }

    /// Records every node's contact rings over the layout of `ordered`.
    pub(super) fn record(
        &self,
        edges: &mut [Option<[usize; 5]>],
        ordered: &[(usize, f64)],
        layout: &Layout,
    ) {
        for pieces in layout.runs() {
            let path_id = ordered[pieces[0].run].0;
            if self.is_root(path_id) {
                continue;
            }
            let path = &self.paths.runs[path_id];
            let nodes = &self.paths.nodes[path.start..path.end];
            let offset = usize::from(path.trunk && self.buried());
            chunks::record(edges, nodes, pieces, offset, layout.shift);
        }
    }
}

/// Each node's distance along the wood from the root.
pub(super) fn distances(tree: &Tree) -> Result<Vec<f64>> {
    let nodes = &tree.nodes;
    let mut distance = filled(nodes.len(), 0.0)?;
    for i in 1..nodes.len() {
        let p = nodes[i].parent.unwrap() as usize;
        distance[i] = if let Some(foot) = tree.cane_foot(i) {
            let w = crate::math::smoothstep(0., 0.5, tree.stool_spread);
            distance[p] * (1. - w) + foot.distance(nodes[i].position)
        } else if tree.is_dead_foot(i) {
            // It stands before or past the joint it names, on the bearer's axis.
            let [at, foot] = [p, i].map(|k| nodes[k].position);
            let below = nodes[p].parent.map(|q| nodes[q as usize].position - at);
            let back = below.map_or(0., |below| (foot - at).dot(below.normalized()));
            if back > 0. {
                (distance[p] - back).max(0.)
            } else {
                distance[p] + at.distance(foot)
            }
        } else {
            distance[p] + nodes[p].position.distance(nodes[i].position)
        };
        if !distance[i].is_finite() {
            return Err(Error::InvalidInput("surface path length overflow"));
        }
    }
    Ok(distance)
}

/// Every path with its run's largest sample radius: stem/branch paths widest
/// first, then surface root runs widest first. Ties keep path order, so the
/// trunk remains run 0 even under extreme buttress aspect ratios.
pub(super) fn rank(at: Swept, scratch: &mut Scratch) -> Result<Vec<(usize, f64)>> {
    let all = widths(at, scratch)?;
    let n_paths = at.paths.runs.len();
    let mut ordered = reserved(all.len())?;
    by_width(&all[..n_paths], &mut ordered)?;
    // The shared collar table precedes the first run even when another
    // independent stem has grown wider than the original leader.
    if !at.tree.basal_feet.is_empty() {
        if let Some(i) = ordered.iter().position(|&(id, _)| at.is_trunk(id)) {
            ordered[..=i].rotate_right(1);
        }
    }
    by_width(&all[n_paths..], &mut ordered)?;
    Ok(ordered)
}

/// Adds `of` to `out`, widest first.
fn by_width(of: &[(usize, f64)], out: &mut Vec<(usize, f64)>) -> Result<()> {
    let mut order = reserved(of.len())?;
    order.extend(of.iter().zip(0..).map(|(path, i)| (whole(-path.1), i)));
    order.sort_unstable();
    out.extend(order.into_iter().map(|(_, i): (u64, usize)| of[i]));
    Ok(())
}

/// Every path with its run's largest sample radius, in path order.
fn widths(at: Swept, scratch: &mut Scratch) -> Result<Vec<(usize, f64)>> {
    let total = at.run_count();
    let mut out = reserved(total)?;
    for path_id in 0..total {
        at.sample(path_id, &mut scratch.samples);
        out.push((path_id, widest(&scratch.samples)));
    }
    Ok(out)
}

/// A run's largest sample radius.
pub(super) fn widest(samples: &[Sample]) -> f64 {
    samples.iter().map(|s| s.r).fold(0.0, f64::max)
}

/// The ranked runs as the run table, a piece an entry. It is allocated
/// after the rings, so the ranking's space joins the sweep's freed scratch
/// below them.
pub(super) fn table(ordered: Vec<(usize, f64)>, mut out: Rings) -> Result<Rings> {
    let too_many = || Error::ResourceLimit("surface indices");
    let mut runs = reserved(out.layout.pieces.len())?;
    let mut first_index = 0u32;
    let mut chunk = 0;
    for piece in &out.layout.pieces {
        if piece.chunk != chunk {
            (chunk, first_index) = (piece.chunk, 0);
        }
        let count = piece.indices(true);
        let index_count = u32::try_from(count).map_err(|_| too_many())?;
        runs.push(WoodRun {
            chunk: chunk as u32,
            run: u32::try_from(piece.run).map_err(|_| Error::ResourceLimit("surface runs"))?,
            span: SurfaceRun {
                first_index,
                index_count,
                largest_radius: ordered[piece.run].1,
            },
        });
        first_index = first_index.checked_add(index_count).ok_or_else(too_many)?;
    }
    out.runs = runs;
    out.order = reserved(ordered.len())?;
    out.order.extend(ordered.iter().map(|o| o.0 as u32));
    Ok(out)
}

/// One run of the table, swept again for the rare triangle of no area and the
/// rare vertex no triangle shades: the paths and distances once a build, then
/// only that run.
pub(super) struct Resweep<'t> {
    tree: &'t Tree,
    height: f64,
    params: &'t SurfaceParams,
    extra: SurfaceExtra,
    along: OnceLock<Result<Along>>,
}
struct Along {
    paths: paths::Paths,
    distance: Vec<f64>,
    rounds: angular::Rounds,
}
/// A run swept again: its samples, its frames, and whether its wood below the
/// ground is set onto it.
pub(super) struct Again {
    pub(super) samples: Vec<Sample>,
    pub(super) frame: Vec<(Vec3, Vec3)>,
    pub(super) cleared: bool,
}
impl<'t> Resweep<'t> {
    pub(super) fn new(
        tree: &'t Tree,
        height: f64,
        params: &'t SurfaceParams,
        extra: SurfaceExtra,
    ) -> Self {
        Self {
            tree,
            height: height.max(1e-6),
            params,
            extra,
            along: OnceLock::new(),
        }
    }

    fn along(&self) -> Result<Along> {
        Ok(Along {
            paths: paths(self.tree)?,
            distance: distances(self.tree)?,
            rounds: angular::Rounds::new(segments_with_extra(self.params, self.extra))?,
        })
    }

    /// The run swept from path `path_id` (`Rings::order`): the rings may have
    /// been ranked at another number of sides than they are drawn with, so no
    /// second ranking finds it.
    pub(super) fn run(&self, path_id: usize) -> Result<Again> {
        let along = self.along.get_or_init(|| self.along());
        let along = along.as_ref().map_err(Clone::clone)?;
        let at = Swept {
            tree: self.tree,
            height: self.height,
            params: self.params,
            extra: self.extra,
            paths: &along.paths,
            distance: &along.distance,
            rounds: &along.rounds,
            collars: &[],
        };
        let mut scratch = Scratch::new(at.rings(path_id))?;
        scratch.sweep(at, path_id);
        Ok(Again {
            samples: scratch.samples,
            frame: scratch.frame,
            cleared: at.is_cleared(path_id),
        })
    }
}
