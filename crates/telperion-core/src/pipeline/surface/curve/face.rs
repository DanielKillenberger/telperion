//! The surface of a cut as geometry: a mesh of its own from the limb's middle
//! to just inside its bark, as fine as asked where the tool tore the wood and
//! as coarse as the wood allows where it is smooth. Every renderer that shows
//! a cut's wood draws this one; what is finer than its triangles is shading
//! (`cut_tool.wgsl`).
use super::{CambialSite, Curve, Saw, Vec3};
use crate::math::Transcendental;
use crate::tree::CutFace;
use marks::{Mark, Marks, Place};
use std::f64::consts::TAU;

mod marks;
mod mesh;
mod strip;

pub use mesh::FaceMaker;

/// The share of the way out at which the mesh ends and the bark's own takes
/// over: what lies between follows the bark's ridges.
pub const FACE_EDGE: f64 = 0.96875;

/// How finely a face can be asked for, in metres between points of torn wood.
/// Each of the coarser ones is three times the one before.
pub const FACE_SPACING: f64 = 0.001;

/// One point of a face.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FaceVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    /// The share of the way from the limb's middle to its outline.
    pub share: f32,
    /// How much of the sky what stands round it leaves open.
    pub sky: f32,
    /// Which cut it belongs to, where one came from either side: zero or one.
    pub past: f32,
}

/// A face's triangles. Its first `ring` points are its outer edge, at even
/// angles round the limb as the bark's rings are, from the same start.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FaceMesh {
    pub ring: usize,
    pub vertices: Vec<FaceVertex>,
    pub indices: Vec<u32>,
}

/// All that shapes one face: two that are equal have equal meshes.
#[derive(Debug, Clone, PartialEq)]
pub struct CutShape {
    marks: Marks,
    /// The face's plane, the way its limb ran and where that meets the plane.
    normal: Vec3,
    offset: f64,
    axis: Vec3,
    centre: Vec3,
    /// Where the tool's marks are laid out from.
    origin: Vec3,
    /// How far wood that stands high turns with its grain and leans out
    /// (`Saw::turn`, `Saw::splay`).
    turn: f64,
    splay: f64,
    /// The limb's outline on the plane, at even angles.
    outline: Vec<Vec3>,
    /// How long it would be were all of it as stretched as its longest edge: a
    /// slanting cut's is far longer than a round limb's.
    around: f64,
    /// How far what stands on the face throws its shade.
    reach: f64,
    radius: f64,
}

/// Two axes of the plane a face looks along, as `cut_tool.wgsl` takes them.
fn axes(normal: Vec3) -> [Vec3; 2] {
    let other = if normal.y.abs() > 0.7 {
        Vec3::X
    } else {
        Vec3::Y
    };
    let x = other.cross(normal).normalized();
    [x, normal.cross(x)]
}

/// `at`, moved along `axis` onto a plane.
pub(super) fn onto(at: Vec3, normal: Vec3, offset: f64, axis: Vec3) -> Vec3 {
    at - axis * ((at.dot(normal) - offset) / axis.dot(normal))
}

/// The shares of the radius at which a face's wood parts along a year. It parts
/// where its growth changed from one year to the next, and the harder it
/// changed the sooner. Only the years it had when it broke count, and each
/// stays where it lies as the limb thickens.
fn weak(face: &CutFace) -> Vec<f64> {
    /// More would stand closer than they can be told apart.
    const MOST: usize = 21;
    let now = face.rings.last().copied().unwrap_or(1.0).max(1e-9);
    let broken = &face.rings[..face.sawn];
    let then = broken.last().copied().unwrap_or(1.0).max(1e-9);
    let width = |k: usize| broken[k] - if k > 0 { broken[k - 1] } else { 0.0 };
    let mut jumps: Vec<(f64, f32)> = (0..broken.len().saturating_sub(1))
        .map(|k| {
            let change = f64::from(width(k + 1).max(1e-6) / width(k).max(1e-6));
            (change.ln_fixed().abs(), broken[k] / then)
        })
        .filter(|(_, at)| (0.05..0.97).contains(at))
        .collect();
    jumps.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.total_cmp(&b.1)));
    let mut weak: Vec<f32> = Vec::new();
    for (_, at) in jumps {
        if weak.len() < MOST && weak.iter().all(|w| (w - at).abs() > 0.025) {
            weak.push(at);
        }
    }
    weak.sort_by(f32::total_cmp);
    weak.iter().map(|at| f64::from(at * then / now)).collect()
}

impl Curve {
    /// What shapes the face `saw` left, if it ended its limb there.
    pub fn cut_shape(&self, saw: &Saw) -> Option<CutShape> {
        if saw.years == 0 {
            return None;
        }
        let lead = &self.faces[saw.lead as usize];
        let marks = Marks {
            tool: saw.tool,
            seed: saw.seed,
            breadth: saw.breadth.max(1e-4),
            rays: lead.grain.rays,
            bark: lead.grain.bark,
            weak: weak(lead),
            pith: marks::pith(lead.wood),
            way: saw.way(),
            rise: self.rise(saw),
        };
        let mut shape = CutShape {
            reach: marks.reach(),
            marks,
            normal: saw.plane.normal,
            offset: saw.plane.offset,
            axis: saw.axis,
            centre: saw.centre,
            origin: saw.origin,
            turn: saw.turn(),
            splay: saw.splay(),
            outline: Vec::new(),
            around: TAU * saw.radius,
            radius: saw.radius,
        };
        while shape.outline.len() < shape.ring_of(FACE_SPACING) {
            let ring = self.end_ring(saw.run, shape.ring_of(FACE_SPACING));
            shape.outline = ring.into_iter().map(|at| shape.level(at)).collect();
            let count = shape.outline.len();
            shape.around = shape.longest(count) * count as f64;
            // Limbs that grew into each other can leave a step in the outline,
            // as long however many points go round. It runs straight from one of
            // these to the next. The most stretched outline without one is
            // under twice as long this way as it is.
            let edges = (0..count).map(|k| [k, (k + 1) % count].map(|k| shape.outline[k]));
            let most = 3.0 * edges.map(|[a, b]| a.distance(b)).sum::<f64>();
            if shape.around > most {
                shape.around = most;
                break;
            }
        }
        Some(shape)
    }

    /// The last ring of a limb, `points` places round it: its own form without
    /// the relief its bark adds.
    pub(super) fn end_ring(&self, run: u32, points: usize) -> Vec<Vec3> {
        self.ring_at(run, self.runs[run as usize].count - 1, points)
    }

    /// The same of the limb's `k`th ring.
    pub(super) fn ring_at(&self, run: u32, k: u32, points: usize) -> Vec<Vec3> {
        let run = &self.runs[run as usize];
        let at = (run.first + k) as usize;
        let p = &self.points[at];
        let slope = self.slope(at, run.first, run.count);
        let sites = CambialSite::on(&self.sites, run.first);
        let (fillet, relief) = (self.fillet(run.first), self.carries_relief(run));
        let place = |k: usize| {
            let angle = TAU * k as f64 / points as f64;
            if let Some(section) = run.section {
                let place = (section, at - run.first as usize, run.count as usize);
                return self.cell_vertex(place, angle).0;
            }
            let (trunk, root, aerial) = (run.trunk, run.root, run.aerial);
            self.vertex_with_sites(p, angle, slope, trunk, root, aerial, relief, sites, fillet)
                .0
        };
        (0..points).map(place).collect()
    }
}

impl Saw {
    /// How far the wood that stands on its face turns round the limb for each
    /// metre it stands high. A blade cuts what a break leaves turning.
    pub fn turn(&self) -> f64 {
        if self.tool.splinter > 0.0 {
            self.twist
        } else {
            0.0
        }
    }

    /// And how much further out it leans than it grew, for each square metre.
    pub fn splay(&self) -> f64 {
        if self.tool.splinter > 0.0 {
            0.05 / self.breadth.max(1e-4).powi(2)
        } else {
            0.0
        }
    }

    /// The way the tool lies on the face, as a cosine and a sine.
    pub fn way(&self) -> [f64; 2] {
        let (sin, cos) = (TAU * marks::dice([13.0, 17.0], self.seed)[0]).sin_cos_fixed();
        [cos, sin]
    }

    /// How far beside the middle the circle a saw's strokes bend along has its
    /// own, in metres.
    pub fn pivot(&self) -> f64 {
        (marks::dice([3.0, 11.0], self.seed)[1] - 0.5) * self.breadth
    }
}

impl CutShape {
    /// Points of the edge of a mesh this fine: six, doubled.
    fn ring_of(&self, spacing: f64) -> usize {
        let wanted = self.around / (2.0 * self.marks.finest(spacing));
        let mut ring = 12;
        while (ring as f64) < wanted {
            ring *= 2;
        }
        ring
    }

    /// The longest edge of its outline in `ring` points.
    fn longest(&self, ring: usize) -> f64 {
        let at = |k: usize| self.edge(k as f64 / ring as f64);
        let edges = (0..ring).map(|k| at(k).distance(at(k + 1)));
        edges.fold(0.0, f64::max)
    }

    /// The spacing of the `level`th mesh, or none where the limb is too thin
    /// to show one: its middle point is all of it (`middle`).
    pub fn spacing(&self, level: usize) -> Option<f64> {
        let spacing = FACE_SPACING * 3f64.powi(i32::try_from(level).ok()?);
        (spacing < 0.5 * self.radius).then_some(spacing)
    }

    /// The coarsest mesh it has.
    pub fn coarsest(&self) -> Option<usize> {
        (0..).take_while(|&k| self.spacing(k).is_some()).last()
    }

    /// The `level`th mesh has no more points than this: six for each of
    /// its edge, where tufts stand thickest, and nine tenths of what would lie on
    /// it `spacing` apart. A trunk torn all over has up to two thirds of those, a
    /// thin limb an axe went through at a slant up to eight tenths.
    pub fn most_points(&self, level: usize) -> Option<usize> {
        let apart = self.spacing(level)?;
        let area = 0.5 * self.radius * self.around;
        Some(100 + 6 * self.ring_of(apart) + (0.9 * area / (apart * apart)) as usize)
    }

    /// How far apart the points of torn wood stand in the `level`th mesh.
    pub fn finest(&self, level: usize) -> f64 {
        let level = i32::try_from(level).unwrap_or(i32::MAX);
        self.marks.finest(FACE_SPACING * 3f64.powi(level))
    }

    /// The most points any mesh of it has round its edge.
    pub fn widest_ring(&self) -> usize {
        self.outline.len()
    }

    pub(super) fn rise(&self) -> f64 {
        self.marks.rise
    }

    pub fn centre(&self) -> Vec3 {
        self.centre
    }

    /// `at`, moved along the limb onto the plane.
    fn level(&self, at: Vec3) -> Vec3 {
        onto(at, self.normal, self.offset, self.axis)
    }

    /// How far `at`, a point of the limb's bark, stands beyond the bark's end,
    /// in metres along the limb.
    pub fn above(&self, at: Vec3) -> f64 {
        let off = (at.dot(self.normal) - self.offset) / self.axis.dot(self.normal);
        off - f64::from(self.end(at - self.axis * off))
    }

    /// The limb's outline as so many points about its middle.
    pub(super) fn ring<const N: usize>(&self) -> [Vec3; N] {
        std::array::from_fn(|k| self.edge(k as f64 / N as f64) - self.centre)
    }

    /// How far `at` stands over the face, along the limb, and outside `ring`,
    /// beside its axis; less than zero under the one and within the other.
    pub(super) fn off(&self, ring: &[Vec3], at: Vec3) -> [f64; 2] {
        let over = (at.dot(self.normal) - self.offset) / self.axis.dot(self.normal);
        let on = at - self.axis * over;
        let out = on - self.centre;
        let side = |a: Vec3, b: Vec3| a.cross(b).dot(self.normal);
        // The way out to `at` goes through one piece of it.
        let through = ring.iter().zip(ring.iter().cycle().skip(1));
        let through = through.filter_map(|(&a, &b)| {
            let (from, to) = (side(a, out), side(out, b));
            let met = from >= 0.0 && to >= 0.0 && from + to > 0.0;
            met.then(|| (a + (b - a) * (from / (from + to))).length())
        });
        let (far, edge) = (out.length(), through.fold(0.0, f64::max));
        let share = if far < edge { far / edge } else { 1.0 };
        let pixel = 0.6 * self.marks.finest(FACE_SPACING);
        let face = self.mark(self.place(on), share, pixel).up;
        [over - face, far - edge]
    }

    /// How far the bark's end stands off the plane at `on`.
    fn end(&self, on: Vec3) -> f32 {
        let pixel = 0.6 * self.marks.finest(FACE_SPACING);
        self.mark(self.place(on), 1.0, pixel).up as f32
    }

    /// Where the outline stands `turn` of the way round.
    fn edge(&self, turn: f64) -> Vec3 {
        let count = self.outline.len();
        let at = turn.rem_euclid(1.0) * count as f64;
        let k = at.floor();
        let [a, b] = [k as usize % count, (k as usize + 1) % count].map(|k| self.outline[k]);
        a + (b - a) * (at - k)
    }

    /// A place on the plane from where the marks are laid out, along its axes.
    fn place(&self, on: Vec3) -> Place {
        let start = on - self.origin;
        let down = start - self.axis * (start.dot(self.normal) / self.axis.dot(self.normal));
        axes(self.normal).map(|axis| down.dot(axis))
    }

    /// Where wood that grew at `on` stands once `up` high.
    fn risen(&self, on: Vec3, up: f64) -> Vec3 {
        let at = on + self.axis * up;
        let high = up.max(0.0);
        if self.turn == 0.0 && self.splay == 0.0 {
            return at;
        }
        let start = at - self.origin;
        let along = self.axis * start.dot(self.axis);
        let aside = self.turned(start - along, self.turn * high);
        self.origin + along + aside * (1.0 + self.splay * high * high)
    }

    fn turned(&self, v: Vec3, angle: f64) -> Vec3 {
        let (sin, cos) = angle.sin_cos_fixed();
        v * cos + self.axis.cross(v) * sin + self.axis * (self.axis.dot(v) * (1.0 - cos))
    }

    fn mark(&self, place: Place, share: f64, pixel: f64) -> Mark {
        self.marks.at(place, share, pixel)
    }

    /// A finished point of the face at `on`, `share` of the way out.
    fn vertex(&self, on: Vec3, mark: Mark, share: f64, pixel: f64) -> FaceVertex {
        let q = self.place(on);
        let far = q[0].hypot_fixed(q[1]).max(1e-5);
        let beside = |x: f64, y: f64, pixel: f64| {
            let at = [q[0] + x, q[1] + y];
            let share = share * at[0].hypot_fixed(at[1]) / far;
            self.mark(at, share, pixel).up - mark.up
        };
        let step = 1.2 * pixel;
        let [x, y] = axes(self.normal);
        let steep = |axis: Vec3, up: f64| axis + self.axis * (up / step);
        let normal = steep(x, beside(step, 0.0, pixel)).cross(steep(y, beside(0.0, step, pixel)));
        let normal = self.turned(normal.normalized(), self.turn * mark.up.max(0.0));
        // What stands round it, near and far by turns.
        let hidden = (0..6).map(|k| {
            let wide = self.reach * if k % 2 == 0 { 0.35 } else { 1.0 };
            let (sin, cos) = (TAU * f64::from(k) / 6.0).sin_cos_fixed();
            // From further off, what is thin hides nothing.
            let over = beside(wide * cos, wide * sin, pixel.max(0.25 * wide)).max(0.0);
            over / (over + wide)
        });
        let sky = 1.0 - 0.85 * hidden.sum::<f64>() / 6.0;
        let at = self.risen(on, mark.up);
        FaceVertex {
            position: [at.x, at.y, at.z].map(|v| v as f32),
            normal: [normal.x, normal.y, normal.z].map(|v| v as f32),
            share: share as f32,
            sky: sky as f32,
            past: mark.past as f32,
        }
    }

    /// The face as one point, for a view that cannot tell more.
    pub fn middle(&self) -> FaceVertex {
        let pixel = 0.5 * self.radius;
        let mark = self.mark(self.place(self.centre), 0.0, pixel);
        self.vertex(self.centre, mark, 0.0, pixel)
    }

    /// How far the bark's end stands off the plane, at `count` even angles.
    pub fn rim(&self, count: usize) -> Vec<f32> {
        let turn = |k: usize| k as f64 / count as f64;
        (0..count).map(|k| self.end(self.edge(turn(k)))).collect()
    }
}

#[cfg(test)]
mod tests;
