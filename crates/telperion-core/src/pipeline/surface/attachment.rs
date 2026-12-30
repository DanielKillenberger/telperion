//! Exact contact queries on the swept polygons, read without mesh indices
//! or normals: from rings swept here, or in place from the ring step's.
use super::rings::RingChunk;
use super::*;
use chunks::ONE;
use std::borrow::Cow;

pub(crate) struct AttachmentSurface<'w> {
    /// Ring points as float32 triples, chunk by chunk: the vertices `build`
    /// submits, swept and rounded here or read in place from the ring step.
    rings: Cow<'w, [RingChunk]>,
    /// Bits a chunk's local vertex takes in a ring address.
    shift: u32,
    /// Each node's lower and upper ring, then the first and last ring of the
    /// piece that answers for it, as ring addresses into `rings`, and its
    /// lower ring's place among them. A ring's sides are its upper ring's
    /// address less its lower's: every ring of a run has its run's.
    pub(crate) edges: Cow<'w, [Option<[usize; 5]>]>,
    /// The most sides a ring is cut with.
    pub(crate) segments: usize,
    /// Each ring pair's box, by its lower ring's place.
    segment_bounds: Vec<Option<(Vec3, Vec3)>>,
}

/// The ring points, read by ring address.
#[derive(Clone, Copy)]
struct Points<'a> {
    chunks: &'a [RingChunk],
    shift: u32,
}
impl Points<'_> {
    /// Ring point `i`, widened to the f64 the queries run in.
    #[inline]
    fn at(self, i: usize) -> Vec3 {
        let (chunk, local) = chunks::split(i, self.shift);
        let [x, y, z] = self.chunks[chunk].positions.as_chunks::<3>().0[local];
        Vec3::new(x as f64, y as f64, z as f64)
    }
}

impl<'w> AttachmentSurface<'w> {
    /// The contact surface of rings swept with their contacts, read in place
    /// from the vertices the wood draws.
    pub(crate) fn on_wood(rings: &'w Rings) -> Result<Self> {
        Self::bounded(
            Cow::Borrowed(&rings.chunks),
            (rings.layout.shift, rings.layout.rings),
            Cow::Borrowed(&rings.edges),
            rings.segments,
        )
    }

    /// The surface over `rings`, addressed by `shift`, with `count` rings.
    fn bounded(
        rings: Cow<'w, [RingChunk]>,
        (shift, count): (u32, usize),
        edges: Cow<'w, [Option<[usize; 5]>]>,
        segments: usize,
    ) -> Result<Self> {
        let mut out = Self {
            segment_bounds: filled(count + 1, None)?,
            rings,
            shift,
            edges,
            segments,
        };
        out.bound();
        Ok(out)
    }

    fn view(&self) -> Points<'_> {
        Points {
            chunks: &self.rings,
            shift: self.shift,
        }
    }

    /// Every ring point, widened, for a caller that keeps them past the query.
    pub(crate) fn points(&self) -> Vec<Vec3> {
        let chunks = self.rings.iter();
        let points = chunks.flat_map(|c| c.positions.as_chunks::<3>().0);
        points
            .map(|&[x, y, z]| Vec3::new(x as f64, y as f64, z as f64))
            .collect()
    }
}

impl AttachmentSurface<'static> {
    #[cfg(test)]
    pub(crate) fn new(tree: &Tree, height: f64, params: &SurfaceParams) -> Result<Self> {
        Self::selected_with_extra(tree, height, params, SurfaceExtra::default(), None)
    }

    /// The bark of the limbs that `nodes` lie on, for what stands on it.
    pub(crate) fn under(
        tree: &Tree,
        surface: &crate::pipeline::input::SurfaceInput,
        nodes: &mut dyn Iterator<Item = u32>,
    ) -> Result<Self> {
        let mut selected = filled(tree.nodes.len(), false)?;
        for node in nodes {
            let unborne = Error::InvalidInput("what stands on bark names a node the tree has not");
            *selected.get_mut(node as usize).ok_or(unborne)? = true;
        }
        let (height, params) = (surface.height, &surface.params);
        Self::selected_with_extra(tree, height, params, surface.extra, Some(&selected))
    }

    pub(crate) fn selected_with_extra(
        tree: &Tree,
        height: f64,
        params: &SurfaceParams,
        extra: SurfaceExtra,
        selected: Option<&[bool]>,
    ) -> Result<Self> {
        tree.validate_solved()?;
        params.validate()?;
        crate::pipeline::surface::height(height)?;
        // Leaves sit on the wood as it is drawn, a stump's by what stood on it.
        let height = height.max(1e-6).max(tree.stood.height);
        let mut paths = paths(tree)?;
        let segments = segments_with_extra(params, extra);
        let rounds = angular::Rounds::new(segments)?;
        let collars = buttress::trunk_collars(tree, height, params);
        let mut rings = reserved(
            paths
                .nodes
                .len()
                .checked_add(1)
                .and_then(|n| n.checked_mul(segments * 3))
                .ok_or(Error::ResourceLimit("attachment rings"))?,
        )?;
        let mut edges = filled(tree.nodes.len(), None)?;
        let distance = super::rings::distances(tree)?;
        super::vascular::prepare(tree, &mut paths, params, extra, height, &distance, &collars);
        let mut samples = Vec::new();
        let mut frame = Vec::new();
        let mut scratch = Vec::new();
        let mut count = 0;
        for (id, path) in paths.runs.iter().enumerate() {
            let nodes = &paths.nodes[path.start..path.end];
            if selected.is_some_and(|under| !nodes.iter().skip(1).any(|&i| under[i])) {
                continue;
            }
            sample_path(
                tree,
                height,
                params,
                extra,
                &paths,
                path,
                &distance,
                &mut samples,
            );
            let straight = paths.straight_edges(id, samples.len());
            frames(
                &samples,
                &mut scratch,
                &mut frame,
                seed(tree, &paths, path),
                straight,
            );
            let sides = {
                let strand = tree.fibre.contains(&(paths.nodes[path.end - 1] as u32));
                sides(rings::widest(&samples), strand, segments)
            };
            let angular = rounds.of(sides);
            let base = rings.len() / 3;
            let shape = section::standing(tree, height, params, &paths, path);
            // Contact queries and the drawn mesh must use identical facets.
            emit_run(
                &samples,
                &frame,
                Ring {
                    params,
                    extra,
                    height,
                    angular,
                    collars: &collars,
                    sites: super::CambialSite::on(&paths.relief, id as u32),
                },
                (
                    shape.as_ref(),
                    path.trunk,
                    false,
                    false,
                    tree.grounded_cane(paths.nodes[path.start + 1]),
                ),
                false,
                |xyz, _, _| rings.extend(xyz),
            )?;
            let offset = usize::from(path.trunk && params.flare_depth > 0.0);
            let piece = Piece {
                run: 0,
                chunk: 0,
                base,
                first: 0,
                rings: samples.len(),
                sides,
                ring: count,
                lead: true,
                tail: true,
            };
            chunks::record(&mut edges, nodes, &[piece], offset, ONE);
            count += samples.len();
        }
        let rings = vec![RingChunk {
            positions: rings,
            coords: Vec::new(),
            sky_visibility: Vec::new(),
            ages: Vec::new(),
            girths: Vec::new(),
            distances: Vec::new(),
        }];
        Self::bounded(Cow::Owned(rings), (ONE, count), Cow::Owned(edges), segments)
    }
}

impl AttachmentSurface<'_> {
    /// Each ring pair a query can read, bounded once: a node's own pair and
    /// the pairs on either side of it within its run, each keyed by its
    /// lower ring's place.
    fn bound(&mut self) {
        let rings = Points {
            chunks: &self.rings,
            shift: self.shift,
        };
        for &[lo, hi, start, end, place] in self.edges.iter().flatten() {
            let s = hi - lo;
            let below = (lo >= start + s).then(|| (lo - s, place - 1));
            let above = (hi < end).then_some((hi, place + 1));
            for (lo, place) in [below, Some((lo, place)), above].into_iter().flatten() {
                let slot = &mut self.segment_bounds[place];
                if slot.is_some() {
                    continue;
                }
                let mut min = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
                let mut max = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                for i in lo..lo + 2 * s {
                    let p = rings.at(i);
                    min.x = min.x.min(p.x);
                    min.y = min.y.min(p.y);
                    min.z = min.z.min(p.z);
                    max.x = max.x.max(p.x);
                    max.y = max.y.max(p.y);
                    max.z = max.z.max(p.z);
                }
                *slot = Some((min, max));
            }
        }
    }

    pub(crate) fn point(
        &self,
        node: usize,
        origin: Vec3,
        radial: Vec3,
        radius: f64,
    ) -> Option<Vec3> {
        let [lo, hi, start, end, place] = self.edges[node]?;
        let rings = self.view();
        let s = hi - lo;
        let pair = |lo: usize, place: usize| (lo, lo + s, place);
        let mut best = self.segment_distance(rings, pair(lo, place), origin, radial);
        // Near a bent station the perpendicular ray can leave through the
        // neighbouring swept segment rather than the centreline's own segment.
        if lo > start {
            let below = pair(lo - s, place - 1);
            best = best.min(self.segment_distance(rings, below, origin, radial));
        }
        if hi < end {
            let above = pair(hi, place + 1);
            best = best.min(self.segment_distance(rings, above, origin, radial));
        }
        if best.is_finite() {
            return Some(origin + radial * best);
        }
        // A station close to a tilted end ring can lie just outside the finite
        // sweep. Project its intended origin onto the actual neighbouring facets,
        // rather than falling back to a circular radius or dropping the needle.
        let target = origin + radial * radius;
        let mut point = None;
        let mut distance = f64::INFINITY;
        for lower in [
            lo.checked_sub(s).filter(|i| *i >= start),
            Some(lo),
            (hi < end).then_some(hi),
        ]
        .into_iter()
        .flatten()
        {
            let upper = lower + s;
            for k in 0..s {
                let next = (k + 1) % s;
                for [a, b, c] in [
                    [lower + k, lower + next, upper + k],
                    [lower + next, upper + next, upper + k],
                ] {
                    let p = closest(target, rings.at(a), rings.at(b), rings.at(c));
                    let d = (p - target).length_squared();
                    if d < distance {
                        distance = d;
                        point = Some(p);
                    }
                }
            }
        }
        point
    }
    /// The nearest hit along `radial` from `origin` on the ring pair from
    /// `lo` to `hi`, keyed by `place`.
    fn segment_distance(
        &self,
        rings: Points,
        (lo, hi, place): (usize, usize, usize),
        origin: Vec3,
        radial: Vec3,
    ) -> f64 {
        let (min, max) = self.segment_bounds[place].unwrap();
        let mut near = 0.0_f64;
        let mut far = f64::INFINITY;
        for (o, d, a, b) in [
            (origin.x, radial.x, min.x, max.x),
            (origin.y, radial.y, min.y, max.y),
            (origin.z, radial.z, min.z, max.z),
        ] {
            if d.abs() < 1e-15 {
                if o < a - 1e-9 || o > b + 1e-9 {
                    return f64::INFINITY;
                }
                continue;
            }
            let t0 = (a - 1e-9 - o) / d;
            let t1 = (b + 1e-9 - o) / d;
            near = near.max(t0.min(t1));
            far = far.min(t0.max(t1));
            if near > far {
                return f64::INFINITY;
            }
        }
        let mut best = f64::INFINITY;
        let s = hi - lo;
        for k in 0..s {
            let next = (k + 1) % s;
            for [a, b, c] in [[lo + k, lo + next, hi + k], [lo + next, hi + next, hi + k]] {
                let a = rings.at(a);
                let e1 = rings.at(b) - a;
                let e2 = rings.at(c) - a;
                let h = radial.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-18 {
                    continue;
                }
                let v = origin - a;
                let u = v.dot(h) / det;
                if !(-1e-7..=1.0 + 1e-7).contains(&u) {
                    continue;
                }
                let q = v.cross(e1);
                let w = radial.dot(q) / det;
                if w < -1e-7 || u + w > 1.0 + 1e-7 {
                    continue;
                }
                let t = e2.dot(q) / det;
                if t >= 0.0 {
                    best = best.min(t);
                }
            }
        }
        best
    }
}

fn closest(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let ab = b - a;
    let ac = c - a;
    let ap = p - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }
    let cp = p - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return b + (c - b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    a + ab * (vb / (va + vb + vc)) + ac * (vc / (va + vb + vc))
}

#[cfg(test)]
mod tests;
