//! The curve the wood is surfaced from (fn-208, host decision 1): every run
//! of the sweep as the points its rings stand on, before any vertex. A point
//! is a ring's centre, radius, distance along the wood and frame, exactly as
//! the sweep holds them; a run names its first point, its count and the cell
//! a shaped run is drawn as; clusters of up to `CLUSTER` points carry the
//! bounds a view culls by and the error each coarser ring level would make.
//! Every tree's wood is this curve, whatever grew it: the sweep's own rings
//! are drawn from it, so there is no second path to the surface.
use super::{angular, build::Ring, paths::Paths, rings::Scratch, *};
use crate::tree::{CutFace, Section};

mod face;
pub use face::{CutShape, FaceMaker, FaceMesh, FaceVertex, FACE_SPACING};
mod fillet;
pub use fillet::Fillet;
mod pack;
mod parting;
#[cfg(any(test, feature = "cuts"))]
pub(super) use parting::HAIR;
pub use parting::{BarkEdge, Between, CutEnd, CutEnds, LimbEnd, Parted, PartedChunk, Parting};
mod saw;
pub use saw::Saw;
mod stems;
pub use stems::{Bulk, Stems};
mod tessellate;
mod top;
pub use pack::{PackedPoint, CLUSTER_WORDS, POINT_WORDS, SECTION_FLOATS};
pub use tessellate::{Budget, CoarseWood, Demand, Tessellation, Viewer, RIBBON, SCALES, STROKE};

/// The most points a cluster spans, its two ends included; neighbouring
/// clusters of a run share their end point.
pub const CLUSTER: usize = 32;
/// The ring levels a cluster keeps an error for: level `k` keeps every
/// `2^k`-th point of the cluster and its last.
pub const LEVELS: usize = 6;

/// Where one ring stands, in the sweep's own float64.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvePoint {
    pub centre: Vec3,
    /// The ring's radius: the girth with the fork's easing and the flare,
    /// or a shaped run's extent.
    pub radius: f64,
    /// Metres along the wood from the root: the bark's first coordinate.
    pub along: f64,
    /// The parallel-transported frame; `normal × binormal` is the tangent.
    pub normal: Vec3,
    pub binormal: Vec3,
    /// Volumetric sky visibility in `[0, 1]` (`0` = deep sheltered interior,
    /// `1` = open sky), packed as 5 bits split across `PackedPoint[3]` bit `31`
    /// (MSB, bit 4, spare sign bit of non-negative radius) and `PackedPoint[7]`
    /// bits `28..31` (low 4 bits, `0..3`).
    pub sky_visibility: f32,
}

/// One run of the wood: a chain of points, widest run first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveRun {
    pub first: u32,
    pub count: u32,
    /// A trunk run stands on the root rather than sunk into a socket.
    pub trunk: bool,
    /// A round root attached to a woody bearer, exempt from the collar oval.
    pub aerial: bool,
    /// Set for both collar roots and aerial roots.
    pub root: bool,
    /// A cut ended it: its end is a face, and no bud.
    pub cut: bool,
    /// Wood that is no living shoot (`Tree::dead`): it shows the bark of old
    /// wood however thin it is.
    pub dead: bool,
    /// A strand of loose fibre (`Tree::fibre`).
    pub fibre: bool,
    /// Topological parent run index in `Curve::runs`, or `u32::MAX` for a root run.
    pub parent: u32,
    /// The cell this run is drawn as, an index into `Curve::sections`.
    pub section: Option<u32>,
    pub largest_radius: f64,
}

impl CurveRun {
    /// A second stem standing on the soil, independent of the main trunk.
    /// A standalone reference run at point zero has no inferred attachment.
    pub fn independent_stem(&self) -> bool {
        self.first != 0 && self.parent == u32::MAX && !self.trunk && !self.root
    }

    /// The sides the CPU mesh cuts every ring of this run with, at most
    /// `most`: the fewest that keep its widest ring within the drawing's
    /// finest wood of its circle (fn-362).
    pub fn sides(&self, most: usize) -> usize {
        sides(self.largest_radius, self.fibre, most)
    }
}

/// Up to `CLUSTER` consecutive points of one run, with what a view reads
/// before it draws them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurveCluster {
    pub run: u32,
    /// The first point, as an index into `Curve::points`, and the count.
    pub first: u32,
    pub count: u32,
    /// A sphere round every ring of the cluster, lobes included.
    pub centre: Vec3,
    pub reach: f64,
    /// The box round every ring of the cluster, lobes included: each
    /// ring's centre and, on each axis, its radius times the extent of its
    /// plane along that axis.
    pub bounds: Bounds,
    pub largest_radius: f64,
    pub smallest_radius: f64,
    /// For each ring level, the most a ring it leaves out stands off the
    /// line between the rings it keeps (centre and radius together), in
    /// metres; never less than the level below.
    pub errors: [f32; LEVELS],
}

/// The wood of one tree as curves.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Curve {
    pub points: Vec<CurvePoint>,
    pub runs: Vec<CurveRun>,
    /// Empty where the request did without the curve's tables
    /// (`Request::curve_tables`), as `fillets` then is.
    pub clusters: Vec<CurveCluster>,
    /// The box round the runs too thin to be asked in clusters
    /// (`Request::clustered`).
    pub unclustered: Option<Bounds>,
    pub sections: Vec<Section>,
    /// Primary root buttress rib descriptors applied to lower trunk rings.
    /// Empty when the tree has no primary surface roots (`plate == 0`).
    pub collars: Vec<TrunkCollar>,
    /// Angular cambial relief sorted by run first point.
    pub sites: Vec<CambialSite>,
    pub fillets: Vec<Fillet>,
    /// The faces cuts left, each `at` the run it ends, in run order. Empty on
    /// a tree never cut.
    pub faces: Vec<CutFace>,
    /// Where saws meet the wood, in run order (`curve/saw.rs`).
    pub saws: Vec<Saw>,
    /// Organic cambial fluting strength (`0..=1`), helical spiral grain
    /// (`-1..=1`), internal material bark-furrow depth, seed metadata,
    /// and tree height.
    pub cambial_fluting: f64,
    pub spiral_grain: f64,
    pub furrow_depth: f64,
    /// The bark relief the mesh carries, `SurfaceExtra::bark_relief`.
    pub bark_relief: [f32; 7],
    pub flute_seed: u32,
    pub height: f64,
    /// Half the breadth of the crown a cut took, `Stood::crown`: the soil at
    /// the foot stays as it lay under it. Zero on a tree never cut.
    pub stood_crown: f64,
    /// Where the joints of its shoots stand, `Tree::joints`.
    pub joints: super::twig_joint::Joints,
}

/// The middle of the wood drawn between two points of a run, `t` of the way.
#[cfg(test)]
pub(crate) fn middle(a: &CurvePoint, b: &CurvePoint, t: f64) -> crate::math::Vec3 {
    tessellate::plan::hermite(a, b, t).centre
}

/// The curve of a solved tree: the sweep's samples and frames, run by run in
/// the order the wood draws them.
#[allow(dead_code)]
pub(crate) fn curve(tree: &Tree, height: f64, params: &SurfaceParams) -> Result<Curve> {
    curve_with_extra(tree, height, params, SurfaceExtra::default())
}

pub(crate) fn curve_with_extra(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
) -> Result<Curve> {
    traced_with_extra(tree, height, params, extra, false, [0.0; 2], true).map(|t| t.curve)
}

/// The curve with the sweep's paths and the path each of its runs follows,
/// which the compact rings and their contacts are read from (fn-212 R2).
pub(crate) struct Traced {
    pub(crate) curve: Curve,
    pub(super) paths: Paths,
    pub(crate) order: Vec<usize>,
    /// Topological `Curve::runs` index for every `Tree` node `0..tree.nodes.len()`.
    pub(crate) node_to_run: Vec<u32>,
}

/// A curve with no run yet: the section's rows every ring reads.
pub(crate) fn rows(height: f64, params: &SurfaceParams, extra: SurfaceExtra) -> Result<Curve> {
    params.validate()?;
    crate::pipeline::surface::height(height)?;
    Ok(Curve {
        cambial_fluting: params.cambial_fluting,
        spiral_grain: params.spiral_grain,
        furrow_depth: extra.furrow_depth,
        bark_relief: extra.bark_relief,
        flute_seed: extra.seed,
        height: height.max(1e-6),
        ..Curve::default()
    })
}

/// The curve with its paths, tracing only runs whose widest ring reaches
/// `min_radius` metres; the widest run is always traced, and `0.0` traces
/// every run (generation-time detail, R1). A kept run whose parent run was
/// left out hangs from its nearest traced ancestor. Bearing shoots and
/// their ancestors remain connected even below the detail floor.
#[allow(dead_code)]
pub(crate) fn traced_with(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    track_nodes: bool,
    min_radius: f64,
) -> Result<Traced> {
    traced_with_extra(
        tree,
        height,
        params,
        SurfaceExtra::default(),
        track_nodes,
        [min_radius, 0.0],
        true,
    )
}

/// The same, with clusters only for the runs whose widest ring reaches
/// `clustered` metres, or for all where none does, and with no clusters and
/// no fillets at all unless `tables` asks for them.
pub(crate) fn traced_with_extra(
    tree: &Tree,
    height: f64,
    params: &SurfaceParams,
    extra: SurfaceExtra,
    track_nodes: bool,
    [min_radius, clustered]: [f64; 2],
    tables: bool,
) -> Result<Traced> {
    tree.validate()?;
    let mut out = rows(height, params, extra)?;
    out.stood_crown = tree.stood.crown;
    out.joints = tree.joints;
    let height = out.height;
    let has_aerial = tree.roots.iter().any(|r| r.bearer.is_some());
    // Retain every direct foliage support below the wood floor. Only
    // bends that would expose a rigid spray need straight framing.
    let mut stems = tree
        .bearing_edges()
        .filter(|&i| tree.nodes[i].kind != crate::tree::NodeKind::Twig)
        .peekable();
    let keep_stems = min_radius > 0. && stems.peek().is_some();
    let mut paths = super::shoulders::paths_with(tree, track_nodes || has_aerial || keep_stems)?;
    if paths.runs.is_empty() {
        return Ok(Traced {
            curve: out,
            paths,
            order: Vec::new(),
            node_to_run: Vec::new(),
        });
    }
    tree.validate_solved()?;
    let rounds = angular::Rounds::new(segments_with_extra(params, extra))?;
    let distance = rings::distances(tree)?;
    let collars = buttress::trunk_collars(tree, height, params);
    super::vascular::prepare(tree, &mut paths, params, extra, height, &distance, &collars);
    let at = rings::Swept {
        tree,
        height,
        params,
        extra,
        paths: &paths,
        distance: &distance,
        rounds: &rounds,
        collars: &collars,
    };
    out.collars = collars.clone();
    let mut scratch = Scratch::new(at.longest()?)?;
    let mut ordered = rings::rank(at, &mut scratch)?;
    if min_radius > 0.0 {
        let mut supports = filled(paths.runs.len(), false)?;
        for b in tree.roots.iter().filter_map(|r| r.bearer) {
            supports[paths.node_to_path[b.node as usize]] = true;
        }
        let has_shoot_supports = !paths.pinned.is_empty() || !tree.branch_crowns.is_empty();
        for i in stems {
            supports[paths.node_to_path[i]] = true;
        }
        if has_aerial || has_shoot_supports || keep_stems {
            // Paths are parent-first. Keep the connection from every
            // root bearer, branch crown and leafy shoot back to the trunk.
            for (id, run) in paths.runs.iter().enumerate().rev() {
                supports[id] |= has_shoot_supports
                    && paths.nodes[run.start + 1..run.end].iter().any(|&node| {
                        paths.pinned.get(node) == Some(&true) || tree.branch_crown(node).is_some()
                    });
                if supports[id] && run.parent != usize::MAX {
                    supports[run.parent] = true;
                }
            }
        }
        let mut rank = 0usize;
        ordered.retain(|&(id, largest)| {
            rank += 1;
            let pinned = id < paths.runs.len() && supports[id];
            rank == 1 || largest >= min_radius || pinned
        });
    }
    let stout = |&(id, largest): &(usize, f64)| at.rings(id) >= 2 && largest >= clustered;
    let all = !ordered.iter().any(stout);
    let clusters_of = |largest: f64| all || largest >= clustered;
    out.points = reserved(ordered.iter().map(|o| at.rings(o.0)).sum())?;
    // Each cluster starts on the ring the last one ended on.
    let spans = |rings: usize| rings.saturating_sub(2) / (CLUSTER - 1) + 1;
    let kept = ordered.iter().filter(|o| tables && clusters_of(o.1));
    out.clusters = reserved(kept.map(|o| spans(at.rings(o.0))).sum())?;
    let mut thin = Vec::new();
    out.runs = reserved(ordered.len())?;
    let mut order = reserved(ordered.len())?;
    let mut path_to_run = filled(at.run_count(), u32::MAX)?;
    for (run_idx, &(path_id, _)) in ordered.iter().enumerate() {
        path_to_run[path_id] = run_idx as u32;
    }
    let trunk_run = ordered
        .iter()
        .position(|&(id, _)| at.is_trunk(id))
        .map_or(u32::MAX, |i| i as u32);
    for (path_id, largest_radius) in ordered {
        order.push(path_id);
        let section = at.section(path_id).map(|shape| {
            out.sections.push(shape);
            out.sections.len() as u32 - 1
        });
        let (samples, frame) = scratch.sweep(at, path_id);
        let first =
            u32::try_from(out.points.len()).map_err(|_| Error::ResourceLimit("curve points"))?;
        for (s, &(normal, binormal)) in samples.iter().zip(frame) {
            out.points.push(CurvePoint {
                centre: s.p,
                radius: s.r,
                along: s.d,
                normal,
                binormal,
                sky_visibility: s.sky_vis,
            });
        }
        for site in CambialSite::on(&paths.relief, path_id as u32) {
            out.sites.push(CambialSite { first, ..*site });
        }
        let is_root = at.is_root(path_id);
        let bearer = at.bearer(path_id);
        let parent = if let Some(b) = bearer {
            path_to_run[paths.node_to_path[b.node as usize]]
        } else if is_root {
            let root_idx = path_id - paths.runs.len();
            match tree.roots[root_idx].parent {
                Some(pr) => {
                    let mapped = path_to_run[paths.runs.len() + pr as usize];
                    if mapped != u32::MAX {
                        mapped
                    } else {
                        trunk_run
                    }
                }
                None => trunk_run,
            }
        } else {
            let path = &paths.runs[path_id];
            let independent = tree.grounded_cane(paths.nodes[path.start + 1]);
            let mut parent_path = if independent { usize::MAX } else { path.parent };
            while parent_path != usize::MAX && path_to_run[parent_path] == u32::MAX {
                parent_path = paths.runs[parent_path].parent;
            }
            if parent_path == usize::MAX {
                u32::MAX
            } else {
                path_to_run[parent_path]
            }
        };
        let end = (path_id < paths.runs.len())
            .then(|| paths.nodes[paths.runs[path_id].end - 1])
            .filter(|&node| tree.nodes[node].cut);
        let face = end.and_then(|node| {
            let k = tree.faces.binary_search_by_key(&(node as u32), |f| f.at);
            k.ok().map(|k| &tree.faces[k])
        });
        out.faces.extend(face.map(|face| CutFace {
            at: out.runs.len() as u32,
            ..face.clone()
        }));
        let run = CurveRun {
            first,
            count: samples.len() as u32,
            trunk: at.is_trunk(path_id),
            aerial: bearer.is_some(),
            root: is_root,
            cut: end.is_some(),
            dead: at.is_dead(path_id),
            fibre: at.is_fibre(path_id),
            parent,
            section,
            largest_radius,
        };
        let index = out.runs.len() as u32;
        if tables && clusters_of(largest_radius) {
            let mut made = std::mem::take(&mut out.clusters);
            clusters(&out, index, &run, &mut made);
            out.clusters = made;
        } else if tables {
            clusters(&out, index, &run, &mut thin);
            let boxes = thin.drain(..).map(|c| c.bounds);
            out.unclustered = boxes.chain(out.unclustered).reduce(Bounds::with);
        }
        out.runs.push(run);
    }
    let aerial = order
        .iter()
        .enumerate()
        .filter_map(|(i, &id)| at.bearer(id).map(|_| i));
    let primary_roots = order.iter().enumerate().filter_map(|(i, &id)| {
        (id >= paths.runs.len()
            && tree.roots[id - paths.runs.len()].parent.is_none()
            && at.bearer(id).is_none())
        .then_some(i)
    });
    out.prepare_fillets(
        paths
            .runs
            .iter()
            .enumerate()
            .filter_map(|(id, path)| {
                let k = path_to_run[id];
                (k != u32::MAX
                    && !path.trunk
                    && path_to_run[path.parent] != u32::MAX
                    && !tree.is_basal_reiter(paths.nodes[path.start + 1]))
                .then_some(k as usize)
            })
            .chain(aerial)
            .chain(primary_roots)
            .filter(|_| tables),
    );
    // A mature exit can be free of healed wounds. Carry its own
    // storage fraction in the previously reserved contact word.
    if !tree.tissue.is_empty() {
        for f in &mut out.fillets {
            let run = out
                .runs
                .binary_search_by_key(&f.first, |r| r.first)
                .unwrap();
            if let Some(b) = at.bearer(order[run]) {
                f.header[4] = tree
                    .tissue
                    .get(b.node as usize)
                    .copied()
                    .unwrap_or_default();
                continue;
            }
            if order[run] >= paths.runs.len() {
                continue;
            }
            let path = &paths.runs[order[run]];
            f.header[4] = tree
                .tissue
                .get(paths.nodes[path.start + 1])
                .copied()
                .unwrap_or_default();
        }
    }
    out.seat_saws();
    let node_to_run = if track_nodes {
        let mut map = filled(paths.node_to_path.len(), 0)?;
        for (ni, &path_id) in paths.node_to_path.iter().enumerate() {
            let mapped = path_to_run[path_id];
            map[ni] = if mapped == u32::MAX { 0 } else { mapped };
        }
        map
    } else {
        Vec::new()
    };
    Ok(Traced {
        curve: out,
        paths,
        order,
        node_to_run,
    })
}

/// A run's clusters: consecutive points, neighbours sharing an end.
fn clusters(curve: &Curve, index: u32, run: &CurveRun, out: &mut Vec<CurveCluster>) {
    let points = curve.run_points(run);
    let sites = CambialSite::on(&curve.sites, run.first);
    let mut start = 0;
    loop {
        let end = (start + CLUSTER - 1).min(points.len() - 1);
        let span = &points[start..=end];
        let (mut lo, mut hi) = (span[0].centre, span[0].centre);
        let mut bounds = Bounds { min: lo, max: hi };
        for p in span {
            lo = Vec3::new(
                lo.x.min(p.centre.x),
                lo.y.min(p.centre.y),
                lo.z.min(p.centre.z),
            );
            hi = Vec3::new(
                hi.x.max(p.centre.x),
                hi.y.max(p.centre.y),
                hi.z.max(p.centre.z),
            );
            bounds = bounds.with(curve.ring_box(run, sites, p));
        }
        let centre = (lo + hi) * 0.5;
        let largest = span.iter().map(|p| p.radius).fold(0.0, f64::max);
        let smallest = span.iter().map(|p| p.radius).fold(f64::INFINITY, f64::min);
        let reach = span
            .iter()
            .map(|p| p.centre.distance(centre) + curve.ring_reach(run, sites, p))
            .fold(0.0, f64::max);
        out.push(CurveCluster {
            run: index,
            first: run.first + start as u32,
            count: span.len() as u32,
            centre,
            reach,
            bounds,
            largest_radius: largest,
            smallest_radius: smallest,
            errors: {
                let mut e = ladder(span, curve, run.trunk, run.root, run.aerial);
                if !sites.is_empty() {
                    let height = span
                        .iter()
                        .map(|p| CambialSite::bound(sites, p.along))
                        .fold(0., f64::max);
                    for error in &mut e[1..] {
                        *error += height as f32;
                    }
                }
                e
            },
        });
        if end + 1 >= points.len() {
            break;
        }
        start = end;
    }
}

/// How far a unit ring in `p`'s plane reaches along each axis: the ring
/// is `cos θ normal + sin θ binormal`, whose extent on axis `k` is
/// `sqrt(normal_k² + binormal_k²)`.
fn ring_extent(p: &CurvePoint) -> Vec3 {
    let (n, b) = (p.normal, p.binormal);
    let e = |n: f64, b: f64| (n * n + b * b).sqrt();
    Vec3::new(e(n.x, b.x), e(n.y, b.y), e(n.z, b.z))
}

impl Curve {
    /// The farthest `run`'s ring at `p` may stand from its centre, its lobes,
    /// its `sites` and a trunk's buttresses included.
    fn ring_reach(&self, run: &CurveRun, sites: &[CambialSite], p: &CurvePoint) -> f64 {
        let buttress = if run.trunk && !self.collars.is_empty() {
            buttress::max_reach_at(&self.collars, p.centre.y)
        } else {
            0.0
        };
        (p.radius + buttress + CambialSite::bound(sites, p.along)) * self.lobe()
    }

    /// The box round that ring.
    fn ring_box(&self, run: &CurveRun, sites: &[CambialSite], p: &CurvePoint) -> Bounds {
        let e = ring_extent(p) * self.ring_reach(run, sites, p);
        Bounds {
            min: p.centre - e,
            max: p.centre + e,
        }
    }

    /// How fast twisting flutes / organic axial drift turn, in radians per
    /// metre along, and their maximum radial depth share.
    pub(super) fn twisting(&self) -> (f64, f64) {
        fluting::twisting_bounds(
            self.cambial_fluting,
            self.spiral_grain,
            self.furrow_depth,
            self.height,
        )
    }
}

/// The error of each ring level of a cluster: level `k` keeps every
/// `2^k`-th point and the last, and a point it leaves out is measured from
/// the line between its kept neighbours at its share of the distance along,
/// in centre and radius together.
fn ladder(
    span: &[CurvePoint],
    curve: &Curve,
    trunk: bool,
    root: bool,
    aerial: bool,
) -> [f32; LEVELS] {
    let (twist, _) = curve.twisting();
    let (c_max, f_max) = fluting::component_depths(curve.cambial_fluting, curve.furrow_depth);
    // Track the narrow axis independently so taper of the ellipse cannot
    // cancel taper of the flutes. Upright rings have no contraction.
    let crest = |r: f64| {
        let c = if c_max > 0.0 {
            c_max * fluting::cambial_weight(r, root)
        } else {
            0.0
        };
        let f = if f_max > 0.0 {
            f_max * fluting::furrow_weight(r)
        } else {
            0.0
        };
        r * (c + f)
    };
    let contraction = |p: &CurvePoint| {
        let tilt = (p.normal.y * p.normal.y + p.binormal.y * p.binormal.y).sqrt();
        let load = if aerial {
            0.
        } else if root {
            super::section::root_oval_load(p.radius, p.centre.y)
        } else {
            super::section::oval_load(p.radius, curve.furrow_depth)
        };
        let scale = super::section::oval_with_load(load, 0.0, tilt).0;
        (p.radius + crest(p.radius)) * (1.0 - scale)
    };
    let mut errors = [0.0f32; LEVELS];
    let last = span.len() - 1;
    for k in 1..LEVELS {
        let step = 1usize << k;
        let mut worst = 0.0f64;
        let mut a = 0;
        while a < last {
            let b = (a + step).min(last);
            let (pa, pb) = (&span[a], &span[b]);
            let length = (pb.along - pa.along).max(1e-12);
            let (oa, ob) = (contraction(pa), contraction(pb));
            let (ca, cb) = (crest(pa.radius), crest(pb.radius));
            let (ba, bb) = if trunk && !curve.collars.is_empty() {
                (
                    buttress::max_amp_at(&curve.collars, pa.centre.y),
                    buttress::max_amp_at(&curve.collars, pb.centre.y),
                )
            } else {
                (0.0, 0.0)
            };
            for p in &span[a + 1..b] {
                let t = ((p.along - pa.along) / length).clamp(0.0, 1.0);
                let line = pa.centre + (pb.centre - pa.centre) * t;
                let radius = pa.radius + (pb.radius - pa.radius) * t;
                // Twisting lobes: the outline interpolated between the kept
                // rings' phases stands `R·|d|·w(R)·min(2, (nΔφ)²/8)` off it.
                let phase = twist * (pb.along - pa.along);
                let lobes = crest(p.radius) * (phase * phase / 8.0).min(2.0);
                let taper = (crest(p.radius) - (ca + (cb - ca) * t)).abs();
                let oval = (contraction(p) - (oa + (ob - oa) * t)).abs();
                let buttress = if trunk && !curve.collars.is_empty() {
                    (buttress::max_amp_at(&curve.collars, p.centre.y) - (ba + (bb - ba) * t)).abs()
                } else {
                    0.0
                };
                worst = worst.max(
                    p.centre.distance(line)
                        + (p.radius - radius).abs()
                        + lobes
                        + taper
                        + oval
                        + buttress,
                );
            }
            a = b;
        }
        errors[k] = (worst as f32).max(errors[k - 1]);
    }
    errors
}

impl Curve {
    /// A round, unlobed curve of these points and runs, its clusters made
    /// from them: what a hand-built wood is drawn from. Each run is a chain
    /// of its points, widest run first.
    pub fn of_runs(points: Vec<CurvePoint>, runs: Vec<CurveRun>) -> Self {
        let mut out = Curve {
            points,
            height: 1.0,
            ..Curve::default()
        };
        for (i, run) in runs.iter().enumerate() {
            let mut made = std::mem::take(&mut out.clusters);
            clusters(&out, i as u32, run, &mut made);
            out.clusters = made;
        }
        out.runs = runs;
        out.prepare_fillets(0..out.runs.len());
        out
    }

    /// The box round every ring, lobes included: that of its clusters, or
    /// where it has none the same box from its rings. What a face holds down
    /// is boxed as it is drawn, since a stump's height is read from here.
    pub fn bounds(&self) -> Option<Bounds> {
        let held = self.saws.iter().filter(|saw| saw.years == 0);
        let held = held.filter_map(|saw| self.held_box(saw));
        let free = |c: &&CurveCluster| self.saws.is_empty() || !self.held(c.run);
        let clusters = self.clusters.iter().filter(free).map(|c| c.bounds);
        let all = clusters.chain(self.unclustered);
        if let Some(all) = all.reduce(Bounds::with) {
            let all = held.fold(all, Bounds::with);
            return Some(all);
        }
        let boxes = self.runs.iter().flat_map(|run| {
            let sites = CambialSite::on(&self.sites, run.first);
            let points = self.run_points(run).iter();
            points.map(move |p| self.ring_box(run, sites, p))
        });
        let ended = self.saws.iter().filter(|saw| saw.years > 0);
        let faces = ended.map(|saw| self.face_box(saw, self.rise(saw)).1);
        boxes.chain(faces).reduce(Bounds::with)
    }

    /// The section's rows a ring reads, with every other row at its default.
    pub fn surface_params(&self) -> SurfaceParams {
        SurfaceParams {
            cambial_fluting: self.cambial_fluting,
            spiral_grain: self.spiral_grain,
            ..SurfaceParams::default()
        }
    }

    pub(crate) fn surface_extra(&self) -> SurfaceExtra {
        SurfaceExtra {
            furrow_depth: self.furrow_depth,
            bark_relief: self.bark_relief,
            seed: self.flute_seed,
            min_sides: 0,
            max_sides: None,
            ages: None,
        }
    }

    /// True when `run` is a primary surface root exiting directly from a trunk run.
    pub fn is_primary_root(&self, run: &CurveRun) -> bool {
        run.root
            && !run.aerial
            && self
                .runs
                .get(run.parent as usize)
                .is_some_and(|parent| parent.trunk)
    }

    /// True when the tree carries any locally eligible braided bark relief.
    pub fn has_bark_relief(&self) -> bool {
        self.bark_relief[0] > 0.14 || self.bark_relief[1] > 0.14
    }

    /// Whether `run`'s mesh may carry the bark's relief: any tube of a tree
    /// that has some.
    pub fn carries_relief(&self, run: &CurveRun) -> bool {
        self.has_bark_relief() && run.section.is_none()
    }

    /// Continuous local bark-relief gate `[0, 1]` at `(radius, height_y)`,
    /// matching `bark_age_eval` and UE5 `local_furrow_gate`.
    pub fn relief_gate_at(&self, radius: f64, y: f64) -> f64 {
        let [yf, mf, mr, ms, uh, us, _] = self.bark_relief.map(f64::from);
        if radius <= 0.025 || (yf <= 0.14 && mf <= 0.14) {
            return 0.0;
        }
        let ages = BarkAges {
            mature_radius: mr,
            mature_span: ms,
            upper_height: uh,
            upper_span: us,
            shoot_radius: 0.0,
        };
        let furrow = yf + ages.mature(radius, y) * (mf - yf);
        crate::math::smoothstep(0.14, 0.24, furrow)
    }

    /// The run's points.
    pub fn run_points(&self, run: &CurveRun) -> &[CurvePoint] {
        &self.points[run.first as usize..(run.first + run.count) as usize]
    }

    /// The sweep's rings drawn from the curve alone at most `segments`
    /// sides, each run at its own (`CurveRun::sides`): every run's ring
    /// vertices and its two caps, with their coords, in the order and to the
    /// bit the sweep draws them. What proves the curve carries all the wood
    /// is that these are the sweep's own.
    pub fn rings(&self, segments: usize) -> Result<(Vec<f32>, Vec<f32>)> {
        let params = self.surface_params();
        let extra = self.surface_extra();
        let rounds = angular::Rounds::new(segments)?;
        let (mut positions, mut coords) = (Vec::new(), Vec::new());
        let mut samples = Vec::new();
        let mut frame = Vec::new();
        for run in &self.runs {
            samples.clear();
            frame.clear();
            for p in self.run_points(run) {
                samples.push(Sample {
                    p: p.centre,
                    r: p.radius,
                    d: p.along,
                    sky_vis: p.sky_visibility,
                });
                frame.push((p.normal, p.binormal));
            }
            let shape = run.section.map(|s| &self.sections[s as usize]);
            let ring = Ring {
                params: &params,
                extra,
                height: self.height,
                angular: rounds.of(run.sides(segments)),
                collars: &self.collars,
                sites: CambialSite::on(&self.sites, run.first),
            };
            emit_run(
                &samples,
                &frame,
                ring,
                (
                    shape,
                    run.trunk,
                    run.root,
                    run.aerial,
                    run.independent_stem(),
                ),
                true,
                |xyz, coord, _| {
                    positions.extend(xyz);
                    coords.extend(coord);
                },
            )?;
        }
        Ok((positions, coords))
    }
}

#[cfg(test)]
mod tests;
