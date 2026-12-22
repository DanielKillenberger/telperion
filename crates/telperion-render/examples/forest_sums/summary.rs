//! One drawn tree reduced to quantities that add: sheet areas by material,
//! the way the sheets face, and how unevenly they fill the cell.
//!
//! Every surface is a set of opaque one-sided sheets. A blade is its own
//! mesh; a closed needle or a branch counts half its surface, because half of
//! it faces any eye. A direction `d` then sees `sum a |n.d|` of them.
use super::scene::BARKS;
use std::{
    collections::HashMap,
    f64::consts::{PI, TAU},
};
use telperion_core::{
    foliage::{transform_point, Element, Instances},
    math::Vec3,
    mesh::TreeMesh,
};

/// The finest cell the sums are kept in, metres.
pub const BASE_M: f64 = 0.5;
/// The scales whose unevenness is kept: each against the cell twice its size.
pub const SCALES_M: [f64; 6] = [0.0625, 0.125, 0.25, 0.5, 1.0, 2.0];
/// Fine cells along one side of a base cell.
const FINE: i32 = 8;
const FINE_CELLS: usize = (FINE * FINE * FINE) as usize;
/// Scales finer than a base cell, read while a tree is still in hand.
pub const INNER: usize = 3;
/// Triangles of one leaf element are gathered into patches of this size.
const PATCH_M: f64 = 0.04;
const WOOD_STEP_M: f64 = 0.05;
/// Wood of a larger radius has a near and a far side.
const ROUND_M: f64 = 0.02;
/// A finite sheet repeats itself in every scale's variance; that part is not
/// clumping, and the parent holds an eighth of it.
pub const SHOT_SHARE: f64 = 7.0 / 8.0;

pub type Sym = [f64; 6];

/// `a * n n^T`, as xx yy zz xy xz yz.
pub fn outer(n: Vec3, a: f64) -> Sym {
    [
        a * n.x * n.x,
        a * n.y * n.y,
        a * n.z * n.z,
        a * n.x * n.y,
        a * n.x * n.z,
        a * n.y * n.z,
    ]
}

/// `u^T m v`.
pub fn form(m: &[f32; 6], u: Vec3, v: Vec3) -> f64 {
    let m = m.map(f64::from);
    m[0] * u.x * v.x
        + m[1] * u.y * v.y
        + m[2] * u.z * v.z
        + m[3] * (u.x * v.y + u.y * v.x)
        + m[4] * (u.x * v.z + u.z * v.x)
        + m[5] * (u.y * v.z + u.z * v.y)
}

/// What one cell holds. Everything in it is a plain sum, so a coarser cell
/// is the sum of its eight children; only the unevenness between those eight
/// is new, and is written once, when they are added.
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct Cell {
    /// Sheet area by species, m2.
    pub leaf: [f32; 4],
    pub wood: [f32; 4],
    pub flower: f32,
    /// `sum a n n^T` over the leaves and flowers, and over the wood.
    pub leaf_facing: [f32; 6],
    pub wood_facing: [f32; 6],
    /// `sum a n` over the leaves: which face shows.
    pub leaf_side: [f32; 3],
    /// Per scale, `sum A_s^2 - sum A_2s^2 / 8`, less a single sheet's share.
    pub uneven: [f32; 6],
    /// `sum a * a_unit`: the part of a variance that is single leaves.
    pub shot: f32,
}

impl Cell {
    pub fn area(&self) -> f64 {
        let sum = |v: &[f32]| v.iter().map(|&a| f64::from(a)).sum::<f64>();
        sum(&self.leaf) + sum(&self.wood) + f64::from(self.flower)
    }

    pub fn add(&mut self, o: &Self) {
        let each = |a: &mut [f32], b: &[f32]| a.iter_mut().zip(b).for_each(|(a, b)| *a += b);
        each(&mut self.leaf, &o.leaf);
        each(&mut self.wood, &o.wood);
        each(&mut self.leaf_facing, &o.leaf_facing);
        each(&mut self.wood_facing, &o.wood_facing);
        each(&mut self.leaf_side, &o.leaf_side);
        each(&mut self.uneven, &o.uneven);
        self.flower += o.flower;
        self.shot += o.shot;
    }
}

/// A piece of sheet at a point: its area, facing and mean normal.
#[derive(Clone, Copy, Debug, Default)]
pub struct Patch {
    pub at: Vec3,
    pub area: f64,
    pub facing: Sym,
    pub side: Vec3,
}

/// The share of an element's mesh its outline keeps, the core's own estimate
/// (`grow/spray.rs`, `element_optical_area`, which is private).
pub fn outline_share(e: &Element) -> f64 {
    let Some(a) = &e.anatomy else { return 1.0 };
    let [_, _, _, count, depth, fan, teeth, frequency] = a.outline.map(f64::from);
    let axial = 0.22 * depth * count.min(1.0);
    let cut = axial + fan * (0.24 - axial) + 0.0575 * teeth * frequency.min(1.0);
    1.0 - cut * (1.0 - 2.0 * e.section_roundness).max(0.0)
}

/// A leaf element as patches, in its own frame at a scale of one.
pub fn element_sheet(e: &Element) -> Vec<Patch> {
    sheet_of(e, outline_share(e))
}

/// The same where `kept` of the mesh is inside the leaf's outline.
fn sheet_of(e: &Element, kept: f64) -> Vec<Patch> {
    let share = kept / (1.0 + e.section_roundness);
    let mut bins: HashMap<[i32; 3], Patch> = HashMap::new();
    for t in e.indices.chunks_exact(3) {
        let [p, q, r] = [t[0], t[1], t[2]].map(|i| e.positions[i as usize]);
        let cross = (q - p).cross(r - p);
        let area = cross.length() * 0.5 * share;
        if area <= 0.0 {
            continue;
        }
        let (at, n) = ((p + q + r) / 3.0, cross.normalized());
        let key = [at.x, at.y, at.z].map(|v| (v / PATCH_M).floor() as i32);
        let bin = bins.entry(key).or_default();
        bin.at = bin.at + at * area;
        bin.area += area;
        bin.side = bin.side + n * area;
        let m = outer(n, area);
        (0..6).for_each(|i| bin.facing[i] += m[i]);
    }
    let mut out: Vec<Patch> = bins.into_values().collect();
    out.iter_mut().for_each(|b| b.at = b.at / b.area);
    out.sort_by(|a, b| {
        let key = |p: &Patch| [p.at.x, p.at.y, p.at.z];
        key(a).partial_cmp(&key(b)).expect("finite patches")
    });
    out
}

/// Sheet area of the element's largest connected piece: one blade or needle,
/// whatever number of them the element groups.
pub fn blade_area(e: &Element) -> f64 {
    let mut of: Vec<usize> = (0..e.positions.len()).collect();
    fn root(of: &mut [usize], mut i: usize) -> usize {
        while of[i] != i {
            of[i] = of[of[i]];
            i = of[i];
        }
        i
    }
    for t in e.indices.chunks_exact(3) {
        let a = root(&mut of, t[0] as usize);
        for &i in &t[1..] {
            let b = root(&mut of, i as usize);
            of[b] = a;
        }
    }
    let mut areas = vec![0.0; of.len()];
    for t in e.indices.chunks_exact(3) {
        let [p, q, r] = [t[0], t[1], t[2]].map(|i| e.positions[i as usize]);
        areas[root(&mut of, t[0] as usize)] += (q - p).cross(r - p).length() * 0.5;
    }
    let share = outline_share(e) / (1.0 + e.section_roundness);
    areas.into_iter().fold(0.0, f64::max) * share
}

/// `r m r^T` for a rotation given by its columns.
fn turned(m: &Sym, c: &[Vec3; 3]) -> Sym {
    let full = [[m[0], m[3], m[4]], [m[3], m[1], m[5]], [m[4], m[5], m[2]]];
    let row = |a: usize| [c[0], c[1], c[2]].map(|v| [v.x, v.y, v.z][a]);
    let at = |a: usize, b: usize| {
        let (ra, rb) = (row(a), row(b));
        (0..3)
            .flat_map(|i| (0..3).map(move |j| (i, j)))
            .map(|(i, j)| ra[i] * full[i][j] * rb[j])
            .sum()
    };
    [at(0, 0), at(1, 1), at(2, 2), at(0, 1), at(0, 2), at(1, 2)]
}

/// What a piece of sheet is of, by species.
#[derive(Clone, Copy)]
pub enum Kind {
    Leaf(usize),
    /// Of a species, and how much of it is young and how much old.
    Wood(usize, [f64; 2]),
    Flower,
}

/// What takes a tree in, piece by piece. `unit`: the area of the single sheet
/// the piece is of.
pub trait Sink {
    fn put(&mut self, kind: Kind, p: &Patch, unit: f64);
}

/// Where a tree stands and how it is turned.
struct Place {
    pos: Vec3,
    sin: f64,
    cos: f64,
}

/// The fine areas a tree's cells' unevenness is read from.
#[derive(Default)]
struct Splat {
    cells: HashMap<[i32; 3], (Cell, Vec<f32>)>,
}

impl Sink for Splat {
    fn put(&mut self, kind: Kind, p: &Patch, unit: f64) {
        let at = p.at;
        let fine = [at.x, at.y, at.z].map(|v| (v / SCALES_M[0]).floor() as i32);
        let (cell, sub) = self
            .cells
            .entry(fine.map(|v| v.div_euclid(FINE)))
            .or_insert((Cell::default(), vec![0.0; FINE_CELLS]));
        let local = fine.map(|v| v.rem_euclid(FINE) as usize);
        let n = FINE as usize;
        sub[local[0] + n * (local[1] + n * local[2])] += p.area as f32;
        cell.shot += (p.area * unit) as f32;
        let facing = match kind {
            Kind::Leaf(s) => {
                cell.leaf[s] += p.area as f32;
                let side = [p.side.x, p.side.y, p.side.z];
                (0..3).for_each(|i| cell.leaf_side[i] += side[i] as f32);
                &mut cell.leaf_facing
            }
            Kind::Flower => {
                cell.flower += p.area as f32;
                &mut cell.leaf_facing
            }
            Kind::Wood(s, _) => {
                cell.wood[s] += p.area as f32;
                &mut cell.wood_facing
            }
        };
        (0..6).for_each(|i| facing[i] += p.facing[i] as f32);
    }
}

impl Place {
    fn turn(&self, v: Vec3) -> Vec3 {
        Vec3::new(
            v.x * self.cos + v.z * self.sin,
            v.y,
            -v.x * self.sin + v.z * self.cos,
        )
    }

    fn sheets(
        &self,
        sink: &mut impl Sink,
        kind: Kind,
        patches: &[Patch],
        leaves: &Instances,
        unit: f64,
    ) {
        for m in leaves.matrices() {
            let column = |c: usize| Vec3::new(m[c].into(), m[c + 1].into(), m[c + 2].into());
            let scale = column(0).length();
            let turn = [column(0), column(4), column(8)].map(|c| self.turn(c / scale));
            let grown = scale * scale;
            for p in patches {
                let world = Patch {
                    at: self.turn(transform_point(&m, p.at)) + self.pos,
                    area: p.area * grown,
                    facing: turned(&p.facing, &turn).map(|v| v * grown),
                    side: (turn[0] * p.side.x + turn[1] * p.side.y + turn[2] * p.side.z) * grown,
                };
                sink.put(kind, &world, unit * grown);
            }
        }
    }

    /// Each stretch of wood as the half of its lateral surface an eye sees,
    /// laid round its girth where that is more than a point. Laid round, every
    /// piece faces outwards; a whole stretch is one sheet.
    fn wood(&self, sink: &mut impl Sink, species: usize, tree: &TreeMesh) {
        for run in &tree.curve.runs {
            let points = &tree.curve.points[run.first as usize..(run.first + run.count) as usize];
            for pair in points.windows(2) {
                let along = pair[1].centre - pair[0].centre;
                let length = along.length();
                if length <= 0.0 {
                    continue;
                }
                let axis = self.turn(along / length);
                let steps = (length / WOOD_STEP_M).ceil() as usize;
                let round = match pair[0].radius {
                    r if r > ROUND_M => (r * TAU / WOOD_STEP_M).ceil().max(8.0) as usize,
                    _ => 1,
                };
                for i in 0..steps {
                    let t = (i as f64 + 0.5) / steps as f64;
                    let radius = pair[0].radius + (pair[1].radius - pair[0].radius) * t;
                    let area = PI * radius * length / (steps * round) as f64;
                    let middle = pair[0].centre + along * t;
                    let ages = BARKS[species].shares(radius, middle.y);
                    let mut put = |at: Vec3, facing: Sym, side: Vec3| {
                        let at = self.turn(at);
                        if at.y >= 0.0 {
                            let at = at + self.pos;
                            let patch = Patch {
                                at,
                                area,
                                facing,
                                side,
                            };
                            sink.put(Kind::Wood(species, ages), &patch, area * round as f64);
                        }
                    };
                    if round == 1 {
                        let mut facing = outer(axis, -0.5 * area);
                        (0..3).for_each(|i| facing[i] += 0.5 * area);
                        put(middle, facing, Vec3::ZERO);
                        continue;
                    }
                    for side in 0..round {
                        let angle = side as f64 / round as f64 * TAU;
                        let out = pair[0].normal * angle.cos() + pair[0].binormal * angle.sin();
                        let n = self.turn(out);
                        put(middle + out * radius, outer(n, area), n * area);
                    }
                }
            }
        }
    }
}

impl Splat {
    /// The fine areas read into the scales below a base cell.
    fn finish(self) -> Vec<([i32; 3], Cell)> {
        let mut out: Vec<_> = self
            .cells
            .into_iter()
            .map(|(key, (mut cell, sub))| {
                let shot = SHOT_SHARE * f64::from(cell.shot);
                let square = |v: &[f64]| v.iter().map(|a| a * a).sum::<f64>();
                let mut fine: Vec<f64> = sub.into_iter().map(f64::from).collect();
                let mut n = FINE as usize;
                for scale in 0..INNER {
                    let half = n / 2;
                    let mut wide = vec![0.0; half * half * half];
                    for (i, a) in fine.iter().enumerate() {
                        let [x, y, z] = [i % n, i / n % n, i / (n * n)].map(|v| v / 2);
                        wide[x + half * (y + half * z)] += a;
                    }
                    let between = square(&fine) - square(&wide) / 8.0;
                    cell.uneven[scale] = (between - shot) as f32;
                    (fine, n) = (wide, half);
                }
                (key, cell)
            })
            .collect();
        out.sort_by_key(|(key, _)| *key);
        out
    }
}

/// A tree's summary: its base cells by world cell number.
pub type Summary = Vec<([i32; 3], Cell)>;

/// `tree` as it stands at `pos`, turned by `yaw`, summed into base cells.
pub fn summarise(tree: &TreeMesh, species: usize, pos: Vec3, yaw: f64) -> Summary {
    let kept = outline_share(&tree.foliage.element);
    summarise_kept(tree, species, pos, yaw, kept)
}

/// The same with the share of the leaf's mesh a renderer really draws.
fn summarise_kept(tree: &TreeMesh, species: usize, pos: Vec3, yaw: f64, kept: f64) -> Summary {
    let mut splat = Splat::default();
    pour(tree, species, pos, yaw, kept, &mut splat);
    splat.finish()
}

/// Every piece of a tree's leaves, flowers and wood as it stands. `kept`: the
/// share of the leaf's mesh that is drawn.
pub fn pour(tree: &TreeMesh, species: usize, pos: Vec3, yaw: f64, kept: f64, sink: &mut impl Sink) {
    let (sin, cos) = yaw.sin_cos();
    let place = Place { pos, sin, cos };
    let leaves = &tree.foliage;
    let unit = blade_area(&leaves.element) * kept / outline_share(&leaves.element);
    let sheet = sheet_of(&leaves.element, kept);
    place.sheets(sink, Kind::Leaf(species), &sheet, &leaves.instances, unit);
    if let Some(organ) = &tree.organ {
        let unit = blade_area(&organ.element);
        let sheet = element_sheet(&organ.element);
        place.sheets(sink, Kind::Flower, &sheet, &organ.instances, unit);
    }
    place.wood(sink, species, tree);
}
