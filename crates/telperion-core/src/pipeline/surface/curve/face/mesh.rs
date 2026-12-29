//! A face's triangles, halved along their longest edge until none misses the
//! surface it stands for by more than shows. An edge is halved for both its
//! triangles at once, so nothing gapes between a fine part and a coarse one.
use super::{CutShape, FaceMesh, Mark, Place, Vec3, FACE_EDGE};
use crate::math::{sort_by, Transcendental};
use std::f64::consts::TAU;

/// An edge or a point there is none of.
const NONE: u32 = u32::MAX;

struct Point {
    /// On a round limb of radius one.
    disc: Place,
    on: Vec3,
    place: Place,
    mark: Mark,
}

struct Edge {
    ends: [u32; 2],
    length: f64,
    /// Its middle and its halves, once it is halved.
    middle: u32,
    halves: [u32; 2],
    /// How often an edge of the outline is still to be halved.
    outer: Option<u32>,
    /// How often the wood it goes through was halved before.
    depth: u32,
}

#[derive(Clone, Copy)]
struct Triangle {
    points: [u32; 3],
    /// The first goes from the first point to the second.
    edges: [u32; 3],
}

/// A face's mesh in the making. The finest take a tenth of a second and more,
/// so whoever draws frames meanwhile makes them a piece at a time.
pub struct FaceMaker {
    shape: CutShape,
    /// The least distance worth a point, and what the surface is smoothed to.
    finest: f64,
    pixel: f64,
    /// No shorter edge is halved. The outline's stay whole at the end, and
    /// halving what leads to a longer one of them would never be done.
    shortest: f64,
    /// How often its wood may be halved: until a triangle is a hundredth of
    /// the least square worth a point.
    deepest: u32,
    points: Vec<Point>,
    edges: Vec<Edge>,
    triangles: Vec<Triangle>,
    /// How many edges were asked whether they miss the surface, of those there
    /// were when the triangles were last split.
    asked: usize,
    known: usize,
    /// The points in the order the mesh has them, once there are no more, and
    /// the mesh they are finished into.
    kept: Vec<u32>,
    mesh: FaceMesh,
}

/// What finishing a point costs beside finding one: its slope and its shade
/// ask the surface at eight more places.
const FINISHED: usize = 9;

impl super::marks::Marks {
    /// How far apart points stand on torn wood where `spacing` is asked for.
    /// The tufts a saw pulls are as thin on any limb; an axe's ridge and the
    /// splinters of a break are stouter, and stouter still on a thick one.
    pub fn finest(&self, spacing: f64) -> f64 {
        let stout = self.tool.splinter + self.tool.roof > 0.0;
        spacing
            * if stout {
                2f64.max(self.breadth / 0.075)
            } else {
                1.0
            }
    }

    /// How far what stands on the face throws its shade.
    pub fn reach(&self) -> f64 {
        let tool = &self.tool;
        let tall = 0.25 * tool.splinter * self.breadth
            + 0.35 * tool.chip
            + 2.0 * tool.fibres(self.breadth);
        tall.clamp(0.004, 0.06)
    }
}

impl CutShape {
    /// Makes the `level`th mesh, or none where `spacing` has none: its points
    /// that far apart where the wood tore, up to twelve times that where it is
    /// smooth.
    pub fn maker(&self, level: usize) -> Option<FaceMaker> {
        let spacing = self.spacing(level)?;
        let finest = self.marks.finest(spacing);
        let ring = self.ring_of(spacing);
        let mut maker = FaceMaker {
            shape: self.clone(),
            finest,
            pixel: 0.6 * finest,
            shortest: (1.45 * finest).max(0.75 * self.longest(ring)),
            deepest: (100.0 * (self.around / finest).powi(2)).log2() as u32,
            points: Vec::new(),
            edges: Vec::new(),
            triangles: Vec::new(),
            asked: 0,
            known: 0,
            kept: Vec::new(),
            mesh: FaceMesh::default(),
        };
        maker.begin(ring);
        Some(maker)
    }
}

impl FaceMaker {
    /// Goes on for about `left` looks at the surface, some thousands of which
    /// take a millisecond, and takes those it had off it; the mesh, once it is
    /// made. It is the same however it was divided.
    pub fn advance(&mut self, left: &mut usize) -> Option<FaceMesh> {
        if self.kept.is_empty() {
            if !self.refine(left) {
                return None;
            }
            self.order();
        }
        let done = self.mesh.vertices.len();
        let more = left.div_ceil(FINISHED).min(self.kept.len() - done);
        *left = left.saturating_sub(FINISHED * more);
        for k in done..done + more {
            let point = &self.points[self.kept[k] as usize];
            let share = point.disc[0].hypot_fixed(point.disc[1]);
            let shape = &self.shape;
            let vertex = shape.vertex(point.on, point.mark, share, self.pixel);
            self.mesh.vertices.push(vertex);
        }
        (self.mesh.vertices.len() == self.kept.len()).then(|| std::mem::take(&mut self.mesh))
    }

    fn point(&self, disc: Place) -> Point {
        let shape = &self.shape;
        let share = disc[0].hypot_fixed(disc[1]);
        let edge = shape.edge(disc[1].atan2_fixed(disc[0]) / TAU);
        let on = shape.centre + (edge - shape.centre) * share;
        let place = shape.place(on);
        Point {
            disc,
            on,
            place,
            mark: shape.mark(place, share, self.pixel),
        }
    }

    fn add(&mut self, disc: Place) -> u32 {
        self.points.push(self.point(disc));
        self.points.len() as u32 - 1
    }

    fn edge(&mut self, a: u32, b: u32, outer: Option<u32>, depth: u32) -> u32 {
        let [p, q] = [a, b].map(|k| self.points[k as usize].place);
        self.edges.push(Edge {
            ends: [a, b],
            length: (p[0] - q[0]).hypot_fixed(p[1] - q[1]),
            middle: NONE,
            halves: [NONE; 2],
            outer,
            depth,
        });
        self.edges.len() as u32 - 1
    }

    /// Six triangles round the middle.
    fn begin(&mut self, ring: usize) {
        let halvings = (ring / 6).ilog2();
        let middle = self.add([0.0; 2]);
        let corner = |k: u32| {
            let (sin, cos) = (TAU * f64::from(k) / 6.0).sin_cos_fixed();
            [cos * FACE_EDGE, sin * FACE_EDGE]
        };
        let outer: Vec<u32> = (0..6).map(|k| self.add(corner(k))).collect();
        let spokes: Vec<u32> = outer
            .iter()
            .map(|&k| self.edge(middle, k, None, 0))
            .collect();
        for k in 0..6 {
            let next = (k + 1) % 6;
            let rim = self.edge(outer[k], outer[next], Some(halvings), 0);
            self.triangles.push(Triangle {
                points: [middle, outer[k], outer[next]],
                edges: [spokes[k], rim, spokes[next]],
            });
        }
        self.known = self.edges.len();
    }

    fn halved(&self, edge: u32) -> bool {
        self.edges[edge as usize].middle != NONE
    }

    /// Whether an edge misses the surface, and the point that would mend it.
    fn misses(&self, edge: &Edge) -> Option<Point> {
        let [a, b] = edge.ends.map(|k| &self.points[k as usize]);
        let half = |k: usize| 0.5 * (a.disc[k] + b.disc[k]);
        let mut disc = [half(0), half(1)];
        if let Some(left) = edge.outer {
            // The outline is even round the limb, whatever stands on it.
            let out = FACE_EDGE / disc[0].hypot_fixed(disc[1]);
            disc = disc.map(|v| v * out);
            return (left > 0).then(|| self.point(disc));
        }
        // Where the outline folds, half of an edge can be longer than all of
        // it: the same few points then halve what lies between them for ever.
        if edge.depth > self.deepest {
            return None;
        }
        let ended = |point: &Point| point.disc[0].hypot_fixed(point.disc[1]) > FACE_EDGE - 1e-9;
        let least = if ended(a) || ended(b) { 1.0 } else { 0.5 };
        if edge.length <= least * self.shortest {
            return None;
        }
        let torn = a.mark.torn || b.mark.torn;
        let long = if torn {
            self.shortest
        } else {
            12.0 * self.finest
        };
        let middle = self.point(disc);
        let off = (middle.mark.up - 0.5 * (a.mark.up + b.mark.up)).abs();
        if edge.length <= self.shortest {
            // A splinter this tall shows however thin it is.
            return (off > 4.0 * self.finest).then_some(middle);
        }
        let over = (middle.mark.past - 0.5 * (a.mark.past + b.mark.past)).abs();
        let wanted =
            edge.length > long || middle.mark.torn || off > 0.06 * self.finest || over > 0.1;
        wanted.then_some(middle)
    }

    fn halve(&mut self, edge: u32, middle: Point) {
        let at = self.points.len() as u32;
        self.points.push(middle);
        let Edge {
            ends, outer, depth, ..
        } = self.edges[edge as usize];
        let outer = outer.map(|left| left.saturating_sub(1));
        let halves = ends.map(|end| self.edge(end, at, outer, depth + 1));
        let whole = &mut self.edges[edge as usize];
        (whole.middle, whole.halves) = (at, halves);
    }

    /// The edge a triangle is halved along first. One of the outline that is
    /// as short as it gets is left whole.
    fn longest(&self, triangle: &Triangle) -> usize {
        let length = |k: usize| {
            let edge = &self.edges[triangle.edges[k] as usize];
            if edge.outer == Some(0) {
                0.0
            } else {
                edge.length
            }
        };
        (0..3)
            .max_by(|&a, &b| length(a).total_cmp(&length(b)).then(b.cmp(&a)))
            .expect("three edges")
    }

    /// Halves edges until none misses the surface or `left` is used up;
    /// whether none does.
    fn refine(&mut self, left: &mut usize) -> bool {
        while *left > 0 {
            if self.asked < self.known {
                let edge = &self.edges[self.asked];
                if edge.middle == NONE {
                    *left -= 1;
                    if let Some(middle) = self.misses(edge) {
                        self.halve(self.asked as u32, middle);
                    }
                }
                self.asked += 1;
                continue;
            }
            let before = self.points.len();
            self.close();
            let looked = self.points.len() - before + self.triangles.len() / 8;
            *left = left.saturating_sub(looked);
            if !self.split() {
                return true;
            }
            self.known = self.edges.len();
        }
        false
    }

    /// Halves the longest edge of every triangle that has any edge halved.
    fn close(&mut self) {
        let mut open = true;
        while open {
            open = false;
            for k in 0..self.triangles.len() {
                let triangle = self.triangles[k];
                let longest = triangle.edges[self.longest(&triangle)];
                if self.halved(longest) || !triangle.edges.iter().any(|&e| self.halved(e)) {
                    continue;
                }
                let ends = self.edges[longest as usize].ends;
                let [a, b] = ends.map(|k| self.points[k as usize].disc);
                let middle = self.point([0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]);
                self.halve(longest, middle);
                open = true;
            }
        }
    }

    /// Splits the triangles whose edges are halved; whether there were any.
    fn split(&mut self) -> bool {
        let whole = std::mem::take(&mut self.triangles);
        let mut any = false;
        for triangle in whole {
            let first = self.longest(&triangle);
            if !self.halved(triangle.edges[first]) {
                self.triangles.push(triangle);
                continue;
            }
            any = true;
            let turned = |k: usize| (first + k) % 3;
            let [a, b, c] = [0, 1, 2].map(|k| triangle.points[turned(k)]);
            let [ab, bc, ca] = [0, 1, 2].map(|k| triangle.edges[turned(k)]);
            let middle = self.edges[ab as usize].middle;
            let down = self.across(middle, c, triangle.edges);
            self.part([c, a, middle], [ca, self.half(ab, a), down]);
            self.part([b, c, middle], [bc, down, self.half(ab, b)]);
        }
        any
    }

    /// The edge from `middle` across a triangle with the sides `edges`.
    fn across(&mut self, middle: u32, to: u32, edges: [u32; 3]) -> u32 {
        let depth = edges.map(|k| self.edges[k as usize].depth);
        let deepest = depth.into_iter().max().unwrap_or(0);
        self.edge(middle, to, None, deepest + 1)
    }

    /// The half of an edge that ends at `end`.
    fn half(&self, edge: u32, end: u32) -> u32 {
        let edge = &self.edges[edge as usize];
        edge.halves[usize::from(edge.ends[1] == end)]
    }

    /// One half of a triangle, itself halved where its first edge is.
    fn part(&mut self, points: [u32; 3], edges: [u32; 3]) {
        let ([a, b, c], [ab, bc, ca]) = (points, edges);
        let middle = self.edges[ab as usize].middle;
        if middle == NONE {
            self.triangles.push(Triangle { points, edges });
            return;
        }
        let down = self.across(middle, c, edges);
        let halves = [self.half(ab, a), self.half(ab, b)];
        self.triangles.push(Triangle {
            points: [a, middle, c],
            edges: [halves[0], down, ca],
        });
        self.triangles.push(Triangle {
            points: [middle, b, c],
            edges: [halves[1], bc, down],
        });
    }

    /// Puts the points in their order, the outline's first.
    fn order(&mut self) {
        let mut order: Vec<(u32, f64)> = Vec::new();
        for edge in self.edges.iter().filter(|edge| edge.outer == Some(0)) {
            let start = edge.ends.map(|k| {
                let [x, y] = self.points[k as usize].disc;
                (k, (y.atan2_fixed(x) / TAU).rem_euclid(1.0))
            });
            order.extend(start);
        }
        // The first stands at no angle at all, and rounding may put it at a turn.
        let around = |turn: f64| if turn > 1.0 - 1e-9 { 0.0 } else { turn };
        sort_by(&mut order, |a, b| {
            around(a.1).total_cmp(&around(b.1)).then(a.0.cmp(&b.0))
        });
        order.dedup_by_key(|point| point.0);
        self.mesh.ring = order.len();
        let mut named = vec![NONE; self.points.len()];
        let mut kept: Vec<u32> = Vec::with_capacity(self.points.len());
        let inner = (0..self.points.len() as u32).map(|k| (k, 0.0));
        for (k, _) in order.into_iter().chain(inner) {
            if named[k as usize] == NONE {
                named[k as usize] = kept.len() as u32;
                kept.push(k);
            }
        }
        let corners = self.triangles.iter().flat_map(|t| t.points);
        self.mesh.indices = corners.map(|k| named[k as usize]).collect();
        self.mesh.vertices.reserve_exact(kept.len());
        self.kept = kept;
    }
}
