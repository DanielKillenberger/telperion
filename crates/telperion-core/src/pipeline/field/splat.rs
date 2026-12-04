//! The cell rule, record by record: each wood sweep and each leaf record of
//! the drawn tree written into the cells of a grid it reaches, and each
//! cell's limb system chosen from what every record left there.
use super::{checked, Grid, Occupancy};
use crate::{
    math::Vec3,
    pipeline::foliage::{
        plan::{Descriptor, Plan},
        Bounds,
    },
    tree::Tree,
    Error, Result,
};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

/// Fast deterministic 64-bit key hasher for `(cell << 32 | system)` tally keys
/// (replaces SipHash in Wasm hot loops; `Tally::owners` sorts keys before use).
#[derive(Default)]
struct MixHasher(u64);

impl Hasher for MixHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = self.0.wrapping_mul(0x517c_c1b7_2722_0a95) ^ u64::from(b);
        }
    }
    #[inline]
    fn write_u64(&mut self, v: u64) {
        let mut x = v ^ (v >> 30);
        x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        self.0 = x ^ (x >> 27);
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<MixHasher>>;

/// A node's wood: a linearly tapered sphere sweep from its parent, a ball
/// at the root.
pub(super) struct Sweep {
    a: Vec3,
    b: Vec3,
    start: f64,
    end: f64,
}

/// Every node's wood, in node order.
pub(super) fn wood(tree: &Tree) -> impl Iterator<Item = Sweep> + '_ {
    tree.nodes.iter().map(|n| {
        let (a, start) = match n.parent {
            Some(p) => (tree.nodes[p as usize].position, n.start_radius),
            None => (n.position, n.radius),
        };
        Sweep {
            a,
            b: n.position,
            start,
            end: n.radius,
        }
    })
}

/// The box of balls of `r` about `a` and of `s` about `b`.
fn balls(a: Vec3, r: f64, b: Vec3, s: f64) -> Result<Bounds> {
    let (r, s) = (Vec3::new(r, r, r), Vec3::new(s, s, s));
    let (lo, hi) = (a - r, b - s);
    let (up, top) = (a + r, b + s);
    checked(Bounds {
        min: Vec3::new(lo.x.min(hi.x), lo.y.min(hi.y), lo.z.min(hi.z)),
        max: Vec3::new(up.x.max(top.x), up.y.max(top.y), up.z.max(top.z)),
    })
}

impl Sweep {
    pub(super) fn bounds(&self) -> Result<Bounds> {
        balls(self.a, self.start, self.b, self.end)
    }
}

/// A leaflet's box: three unit axes (along its midline, across it and its
/// normal), its extent along each, its centre and its world box.
struct Shape {
    axes: [Vec3; 3],
    extent: [f64; 3],
    centre: Vec3,
    bounds: Bounds,
}

impl Shape {
    /// The box about the midline `a`, `b`, `side` its half-width square to
    /// the midline and `thickness` its half-thickness square to both.
    fn new(a: Vec3, b: Vec3, side: Vec3, thickness: f64) -> Result<Self> {
        let breadth = side.length_squared();
        if breadth.is_nan() || breadth <= 0. {
            return Err(Error::InvalidInput("box width"));
        }
        let across = side.normalized();
        let run = (b - a) - across * (b - a).dot(across);
        let along = match run.length_squared() > 0. {
            true => run.normalized(),
            false => across.perpendicular(),
        };
        let axes = [along, across, along.cross(across)];
        let extent = [(b - a).dot(along) * 0.5, side.length(), thickness];
        let centre = (a + b) * 0.5;
        let reach = |u: Vec3| -> f64 { (0..3).map(|k| axes[k].dot(u).abs() * extent[k]).sum() };
        let r = Vec3::new(reach(Vec3::X), reach(Vec3::Y), reach(Vec3::Z));
        let bounds = checked(Bounds {
            min: centre - r,
            max: centre + r,
        })?;
        Ok(Self {
            axes,
            extent,
            centre,
            bounds,
        })
    }

    /// Whether the closed cube of `half` about `p` meets the box: the
    /// world's axes and the box's tried as separating axes. Where none
    /// separates the cell counts, so a cell only an edge pair would part
    /// is kept and the answer stays conservative.
    fn meets(&self, p: Vec3, half: f64) -> bool {
        let b = &self.bounds;
        let world = p.x + half >= b.min.x
            && p.x - half <= b.max.x
            && p.y + half >= b.min.y
            && p.y - half <= b.max.y
            && p.z + half >= b.min.z
            && p.z - half <= b.max.z;
        world
            && (0..3).all(|k| {
                let u = self.axes[k];
                let (c, r) = (p.dot(u), half * (u.x.abs() + u.y.abs() + u.z.abs()));
                let at = self.centre.dot(u);
                c + r >= at - self.extent[k] && c - r <= at + self.extent[k]
            })
    }
}

/// A leaf-bearing record of the plan: its midline, its reach about it, a
/// leaflet's box where it is one, its stations and its limb system.
pub(super) struct Leaf {
    a: Vec3,
    b: Vec3,
    reach: f64,
    shape: Option<Shape>,
    count: f64,
    system: u32,
}

impl Leaf {
    pub(super) fn of(plan: &Plan, d: &Descriptor) -> Result<Self> {
        let reach = plan.reach(d);
        if !reach.is_finite() || reach < 0. {
            return Err(Error::InvalidInput("foliage reach"));
        }
        let [a, b] = d.endpoints;
        let shape = (d.side != Vec3::ZERO)
            .then(|| Shape::new(a, b, d.side, reach))
            .transpose()?;
        Ok(Self {
            a,
            b,
            reach,
            shape,
            count: f64::from(d.count),
            system: d.system,
        })
    }

    pub(super) fn bounds(&self) -> Result<Bounds> {
        match &self.shape {
            Some(s) => Ok(s.bounds),
            None => balls(self.a, self.reach, self.b, self.reach),
        }
    }

    /// The share of the midline inside the closed cube of `half` about
    /// `c`; a point midline counts whole where it lies inside.
    fn share_inside(&self, c: Vec3, half: f64) -> f64 {
        let (mut t0, mut t1) = (0_f64, 1_f64);
        let (a, d) = (self.a, self.b - self.a);
        for (a, d, c) in [(a.x, d.x, c.x), (a.y, d.y, c.y), (a.z, d.z, c.z)] {
            if d == 0. {
                if (a - c).abs() > half {
                    return 0.;
                }
                continue;
            }
            let (ta, tb) = ((c - half - a) / d, (c + half - a) / d);
            t0 = t0.max(ta.min(tb));
            t1 = t1.min(ta.max(tb));
        }
        (t1 - t0).max(0.)
    }
}

/// Index bounds `(xs, ys, zs)` of cells whose centres may lie within `b` grown by `pad`.
#[inline]
fn cell_ranges(
    grid: &Grid,
    b: Bounds,
    pad: f64,
) -> (
    std::ops::Range<usize>,
    std::ops::Range<usize>,
    std::ops::Range<usize>,
) {
    let f = grid.frame;
    let n = f.n as usize;
    let cell = f.cell;
    let origin = f.origin;
    let pad = pad + cell * 1e-3;
    let span = |lo: f64, hi: f64, o: f64| {
        let first = ((lo - pad - o) / cell - 0.5).ceil().max(0.0);
        let last = ((hi + pad - o) / cell - 0.5).floor().min(n as f64 - 1.0);
        first as usize..(last + 1.0).max(first) as usize
    };
    (
        span(b.min.x, b.max.x, origin.x),
        span(b.min.y, b.max.y, origin.y),
        span(b.min.z, b.max.z, origin.z),
    )
}

/// `w` written into every cell whose circumsphere meets it.
pub(super) fn wood_into(grid: &mut Grid, w: &Sweep) -> Result<()> {
    let f = grid.frame;
    let n = f.n as usize;
    let cell = f.cell;
    let origin = f.origin;
    let half = cell * 0.5;
    let inflation = half * 3_f64.sqrt();
    let max_r = w.start.max(w.end);
    let (xs, ys, zs) = cell_ranges(grid, w.bounds()?, inflation);
    let d = w.b - w.a;
    let r = w.start + inflation;
    let dr = w.end - w.start;
    let aa = d.dot(d) - dr * dr;
    let inv_aa = if aa > 0.0 { 1.0 / aa } else { 0.0 };
    for k in zs {
        let z = origin.z + (k as f64 + 0.5) * cell;
        let kz = k * n;
        for j in ys.clone() {
            let y = origin.y + (j as f64 + 0.5) * cell;
            let base = n * (j + kz);
            for i in xs.clone() {
                let c = i + base;
                let occ = &mut grid.cells[c];
                // Skip capsule math when a thicker sweep already marked this cell.
                if occ.wood && occ.wood_radius >= max_r {
                    continue;
                }
                let x = origin.x + (i as f64 + 0.5) * cell;
                let q = Vec3::new(x - w.a.x, y - w.a.y, z - w.a.z);
                let bb = q.dot(d) + r * dr;
                let t = if aa > 0.0 {
                    (bb * inv_aa).clamp(0.0, 1.0)
                } else if bb > aa * 0.5 {
                    1.0
                } else {
                    0.0
                };
                let dist = q - d * t;
                let rad = r + dr * t;
                if dist.dot(dist) <= rad * rad {
                    occ.wood = true;
                    occ.wood_radius = occ.wood_radius.max(max_r);
                }
            }
        }
    }
    Ok(())
}

/// Each cell's estimate on each limb system it holds leaves of.
/// Keeps a direct per-cell primary slot for grids up to `64^3` cells (`<= 262,144`)
/// so single-system and zero-estimate touches avoid `HashMap` probes (`fn-385.3`),
/// while staying bit-identical to pure map accumulation.
#[derive(Default)]
pub(super) struct Tally {
    primary: Vec<(u32, f64)>,
    overflow: FastMap<u64, f64>,
}

impl Tally {
    pub(super) fn with_cells(cells: usize) -> Self {
        let primary = if cells <= 262_144 {
            vec![(u32::MAX, 0.0); cells]
        } else {
            Vec::new()
        };
        Self {
            primary,
            overflow: FastMap::default(),
        }
    }

    /// Record `estimate` leaves on `system` in cell `c`.
    #[inline]
    pub(super) fn record(&mut self, c: usize, system: u32, estimate: f64) -> Result<()> {
        if let Some(slot) = self.primary.get_mut(c) {
            if slot.0 == system {
                slot.1 += estimate;
                return Ok(());
            }
            if slot.0 == u32::MAX {
                *slot = (system, estimate);
                return Ok(());
            }
            if estimate == 0.0 {
                // Zero-weight touch can only win if the primary slot also has
                // zero weight and a higher system ID, while staying disjoint from overflow.
                if slot.1 == 0.0
                    && system < slot.0
                    && !self.overflow.contains_key(&((c as u64) << 32 | u64::from(system)))
                {
                    slot.0 = system;
                }
                return Ok(());
            }
        }
        self.overflow
            .try_reserve(1)
            .map_err(|_| Error::ResourceLimit("field allocation"))?;
        *self
            .overflow
            .entry((c as u64) << 32 | u64::from(system))
            .or_default() += estimate;
        Ok(())
    }

    /// `estimate` more leaves on `system` in cell `c` (fn-323's measurement).
    #[cfg(test)]
    pub(super) fn add(&mut self, c: usize, system: u32, estimate: f64) {
        let _ = self.record(c, system, estimate);
    }

    /// The limb system with the most leaves in each cell, the lower id on
    /// a tie, whatever order the records came in.
    pub(super) fn owners(self, cells: &mut [Occupancy]) {
        let mut best_val = if self.primary.is_empty() {
            Vec::new()
        } else {
            let mut v = Vec::with_capacity(self.primary.len());
            for (i, &(sys, sum)) in self.primary.iter().enumerate() {
                if sys != u32::MAX {
                    cells[i].limb = Some(sys);
                }
                v.push((sys, sum));
            }
            v
        };
        if self.overflow.is_empty() {
            return;
        }
        let mut all: Vec<(u64, f64)> = self.overflow.into_iter().collect();
        all.sort_unstable_by_key(|e| e.0);
        if best_val.is_empty() {
            let mut best: Option<(usize, f64)> = None;
            for (key, sum) in all {
                let (c, system) = ((key >> 32) as usize, key as u32);
                if best.is_none_or(|(at, most)| at != c || sum > most) {
                    cells[c].limb = Some(system);
                    best = Some((c, sum));
                }
            }
        } else {
            for (key, sum) in all {
                let (c, system) = ((key >> 32) as usize, key as u32);
                let (cur_sys, cur_sum) = best_val[c];
                if cur_sys == u32::MAX
                    || sum > cur_sum
                    || (sum == cur_sum && system < cur_sys)
                {
                    cells[c].limb = Some(system);
                    best_val[c] = (system, sum);
                }
            }
        }
    }
}

/// `leaf` written into every cell it meets: foliage, its share of the
/// record's stations, on its limb system.
pub(super) fn leaf_into(grid: &mut Grid, leaf: &Leaf, tally: &mut Tally) -> Result<()> {
    let f = grid.frame;
    let n = f.n as usize;
    let cell = f.cell;
    let origin = f.origin;
    let half = cell * 0.5;
    let inflation = half * 3_f64.sqrt();
    let (xs, ys, zs) = cell_ranges(grid, leaf.bounds()?, inflation);
    let d = leaf.b - leaf.a;
    let aa = d.dot(d);
    let inv_aa = if aa > 0.0 { 1.0 / aa } else { 0.0 };
    let r2 = (leaf.reach + inflation).powi(2);
    let sys = leaf.system;
    for k in zs {
        let z = origin.z + (k as f64 + 0.5) * cell;
        let kz = k * n;
        for j in ys.clone() {
            let y = origin.y + (j as f64 + 0.5) * cell;
            let base = n * (j + kz);
            for i in xs.clone() {
                let x = origin.x + (i as f64 + 0.5) * cell;
                let p = Vec3::new(x, y, z);
                let hits = match &leaf.shape {
                    Some(s) => s.meets(p, half),
                    None => {
                        let q = Vec3::new(x - leaf.a.x, y - leaf.a.y, z - leaf.a.z);
                        let t = if aa > 0.0 {
                            (q.dot(d) * inv_aa).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        let dist = q - d * t;
                        dist.dot(dist) <= r2
                    }
                };
                if !hits {
                    continue;
                }
                let c = i + base;
                let estimate = leaf.count * leaf.share_inside(p, half);
                let occ = &mut grid.cells[c];
                occ.foliage = true;
                occ.leaves += estimate;
                tally.record(c, sys, estimate)?;
            }
        }
    }
    Ok(())
}
