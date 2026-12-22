//! The look worked out from the sums: a CPU ray marcher over one level.
//!
//! Along a ray a cell lets light through by Beer's law on the sheet area in
//! it, seen from that direction. Unevenness lowers the area's effect: at
//! every scale the parts of a cell are taken as filled evenly or empty, the
//! filled share being the one that has the stored variance. The finest parts
//! are the densest; their mean transmission makes the next scale's density,
//! out to the whole cell. Nothing here is tuned; every number is a sum.
use super::{
    grid::{Grid, NONE},
    summary::{form, Cell, SCALES_M},
};
use telperion_core::math::Vec3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Clumping {
    /// Beer's law alone.
    None,
    /// The stored unevenness, every scale below the cell.
    Uneven,
}

/// Projected area of sheets with these second moments: the least-squares
/// line `|x| = 3/16 + 15/16 x^2`, exact for evenly spread normals.
fn projected(facing: &[f32; 6], d: Vec3) -> f64 {
    let area = f64::from(facing[0]) + f64::from(facing[1]) + f64::from(facing[2]);
    3.0 / 16.0 * area + 15.0 / 16.0 * form(facing, d, d)
}

/// `sum a |n.u||n.v|` over the sheets: exact for even and for flat spreads
/// (the Gaussian closure of the second moments).
fn both(facing: &[f32; 6], u: Vec3, v: Vec3) -> f64 {
    let (uu, vv) = (form(facing, u, u).max(0.0), form(facing, v, v).max(0.0));
    let size = (uu * vv).sqrt();
    if size <= 0.0 {
        return 0.0;
    }
    let r = (form(facing, u, v) / size).clamp(-1.0, 1.0);
    size * ((1.0 - r * r).sqrt() + r * r.asin()) * std::f64::consts::FRAC_2_PI
}

/// Extinction of the cell along `d`, per metre.
pub fn extinction(cell: &Cell, side: f64, d: Vec3, clumping: Clumping) -> f64 {
    let area = cell.area();
    if area <= 0.0 {
        return 0.0;
    }
    let seen = projected(&cell.leaf_facing, d) + projected(&cell.wood_facing, d);
    let mean = seen / side.powi(3);
    if clumping == Clumping::None {
        return mean;
    }
    let dense = density(cell, side);
    let mut k = mean * dense[0];
    for (i, scale) in SCALES_M
        .iter()
        .enumerate()
        .take_while(|(_, s)| **s < side * 0.99)
    {
        let filled = dense[i + 1] / dense[i];
        k = -(filled * (-k * scale).exp_m1()).ln_1p() / scale;
    }
    k
}

/// The density a sheet finds round itself at each scale, over the cell's
/// mean: `E[p^2] / E[p]^2`, one plus the variances of that scale and of all
/// coarser ones. One from the cell's own size up.
fn density(cell: &Cell, side: f64) -> [f64; SCALES_M.len() + 1] {
    let area = cell.area();
    let mut out = [1.0; SCALES_M.len() + 1];
    for (i, scale) in SCALES_M
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, s)| **s < side * 0.99)
    {
        let count = (side / scale).powi(3);
        out[i] = out[i + 1] + f64::from(cell.uneven[i]).max(0.0) * count / (area * area);
    }
    out
}

/// The colours the sums are painted with, applied after they are added.
#[derive(Clone, Debug)]
pub struct Paint {
    pub front: [[f64; 3]; 4],
    pub back: [[f64; 3]; 4],
    pub bark: [[f64; 3]; 4],
}

#[derive(Clone, Copy, Debug)]
pub struct Sun {
    pub to: Vec3,
    pub colour: [f64; 3],
}

/// Visits the cells a ray crosses from `from` to `to` metres along it.
fn walk(grid: &Grid, eye: Vec3, d: Vec3, mut visit: impl FnMut(usize, f64, f64) -> bool) {
    let (o, dir) = (eye - grid.origin(), [d.x, d.y, d.z]);
    let o = [o.x, o.y, o.z];
    let (mut near, mut far) = (0.0f64, f64::INFINITY);
    for a in 0..3 {
        let size = grid.dims[a] as f64 * grid.side;
        if dir[a].abs() < 1e-12 {
            if o[a] < 0.0 || o[a] > size {
                return;
            }
            continue;
        }
        let (t0, t1) = (-o[a] / dir[a], (size - o[a]) / dir[a]);
        near = near.max(t0.min(t1));
        far = far.min(t0.max(t1));
    }
    if near >= far {
        return;
    }
    let start = near + 1e-7;
    let mut at = [0i64; 3];
    let mut next = [f64::INFINITY; 3];
    let mut step = [f64::INFINITY; 3];
    for a in 0..3 {
        let p = (o[a] + dir[a] * start) / grid.side;
        at[a] = (p.floor() as i64).clamp(0, grid.dims[a] as i64 - 1);
        if dir[a].abs() >= 1e-12 {
            let edge = at[a] + i64::from(dir[a] > 0.0);
            next[a] = (edge as f64 * grid.side - o[a]) / dir[a];
            step[a] = grid.side / dir[a].abs();
        }
    }
    let mut t = near;
    while t < far {
        let a = (0..3)
            .min_by(|&a, &b| next[a].total_cmp(&next[b]))
            .expect("three axes");
        let end = next[a].min(far);
        let slot = grid.index[grid.flat(at.map(|v| v as usize))];
        if slot != NONE && end > t && !visit(slot as usize, t, end) {
            return;
        }
        t = end;
        next[a] += step[a];
        at[a] += if dir[a] > 0.0 { 1 } else { -1 };
        if at[a] < 0 || at[a] >= grid.dims[a] as i64 {
            return;
        }
    }
}

/// One level ready to be looked at from one eye under one sun.
pub struct View<'a> {
    grid: &'a Grid,
    eye: Vec3,
    along: Vec<f64>,
    /// What a cell's visible sheets give back in full sun, and unshadowed,
    /// and the share of the sun reaching the cell that reaches them.
    lit: Vec<([f64; 3], [f64; 3], f64)>,
    shade: &'a Shade,
}

/// Depth towards the sun at the corners of the cells, read between them.
#[derive(Clone)]
pub struct Shade {
    dims: [usize; 3],
    depth: Vec<f32>,
}

impl Shade {
    pub fn of(grid: &Grid, sun: Vec3, clumping: Clumping) -> Self {
        let toward: Vec<f64> = (grid.cells.iter())
            .map(|c| extinction(c, grid.side, sun, clumping))
            .collect();
        let dims = grid.dims.map(|d| d + 1);
        let mut depth = vec![f32::NAN; dims.iter().product()];
        for at in &grid.at {
            for corner in 0..8 {
                let c: [usize; 3] = std::array::from_fn(|a| at[a] + (corner >> a & 1));
                let slot = c[0] + dims[0] * (c[1] + dims[1] * c[2]);
                if !depth[slot].is_nan() {
                    continue;
                }
                let [x, y, z] = c.map(|v| v as f64 * grid.side);
                let mut sum = 0.0;
                walk(
                    grid,
                    grid.origin() + Vec3::new(x, y, z),
                    sun,
                    |cell, a, b| {
                        sum += toward[cell] * (b - a);
                        sum < 30.0
                    },
                );
                depth[slot] = sum as f32;
            }
        }
        Self { dims, depth }
    }

    /// The sun left at `p`, given in cells from the grid's origin.
    fn sun(&self, p: [f64; 3], at: [usize; 3]) -> f64 {
        let mut depth = 0.0;
        for corner in 0..8 {
            let mut weight = 1.0;
            let c: [usize; 3] = std::array::from_fn(|a| {
                let t = (p[a] - at[a] as f64).clamp(0.0, 1.0);
                let far = corner >> a & 1;
                weight *= if far == 1 { t } else { 1.0 - t };
                at[a] + far
            });
            let slot = c[0] + self.dims[0] * (c[1] + self.dims[1] * c[2]);
            depth += weight * f64::from(self.depth[slot]);
        }
        (-depth).exp()
    }
}

/// The unshadowed light neighbouring leaves return, as the renderer's
/// `leaf_fill` states it with the sky and the ground dark.
pub const NEIGHBOURS: f64 = 0.45 * 0.5;

impl<'a> View<'a> {
    pub fn new(
        grid: &'a Grid,
        eye: Vec3,
        sun: Sun,
        paint: &Paint,
        shade: &'a Shade,
        clumping: Clumping,
    ) -> Self {
        let mut along = Vec::with_capacity(grid.cells.len());
        let mut lit = Vec::with_capacity(grid.cells.len());
        for (slot, cell) in grid.cells.iter().enumerate() {
            let d = (grid.centre(slot) - eye).normalized();
            along.push(extinction(cell, grid.side, d, clumping));
            let (direct, fill) = returned(cell, -d, sun, paint);
            let open = match clumping {
                Clumping::None => 1.0,
                _ => sunlit(cell, grid.side, -d, sun.to, clumping),
            };
            lit.push((direct, fill, open));
        }
        Self {
            grid,
            eye,
            along,
            lit,
            shade,
        }
    }

    /// What one ray sees: how much of it the trees stop, and their light.
    pub fn ray(&self, d: Vec3) -> (f64, [f64; 3]) {
        const PARTS: usize = 2;
        let (mut through, mut light) = (1.0, [0.0; 3]);
        let from = self.eye - self.grid.origin();
        walk(self.grid, self.eye, d, |slot, a, b| {
            let part = (b - a) / PARTS as f64;
            let kept = (-self.along[slot] * part).exp();
            for i in 0..PARTS {
                let p = from + d * (a + part * (i as f64 + 0.5));
                let p = [p.x, p.y, p.z].map(|v| v / self.grid.side);
                let sun = self.shade.sun(p, self.grid.at[slot]);
                let stopped = through * (1.0 - kept);
                let (direct, fill, open) = &self.lit[slot];
                let sun = (sun * open).min(1.0);
                (0..3).for_each(|c| light[c] += stopped * (sun * direct[c] + fill[c]));
                through *= kept;
            }
            through > 1e-4
        });
        (1.0 - through, light)
    }
}

/// How much of the sun reaching a cell reaches the sheets an eye sees in it.
///
/// The sheets share the sun the cell stops and no more: clumped ones stand in
/// each other's shade. But a sheet that is seen has a clear way out, and near
/// it the way to the sun is the same way: one blade of width `w` would block
/// both until they part, `w * 2 / 3pi / tan(angle / 2)` on the mean. That
/// stretch, at the density a sheet finds round itself, is not shade.
fn sunlit(cell: &Cell, side: f64, eye: Vec3, sun: Vec3, clumping: Clumping) -> f64 {
    let raw = extinction(cell, side, sun, Clumping::None).max(1e-12);
    let shared = extinction(cell, side, sun, clumping) / raw;
    let area = cell.area();
    let width = (f64::from(cell.shot) / area * 4.0 / std::f64::consts::PI).sqrt();
    let half_angle = eye.dot(sun).clamp(-1.0, 1.0).acos() * 0.5;
    let common = width * 2.0 / (3.0 * std::f64::consts::PI) / half_angle.tan().max(1e-3);
    let toward_eye = extinction(cell, side, eye, Clumping::None);
    shared * ((raw * toward_eye).sqrt() * density(cell, side)[0] * common).exp()
}

/// The mean radiance of the cell's sheets an eye sees, in full sun and from
/// its neighbours. Opaque sheets give light back only when the eye and the
/// sun are on one side of them, and `(n.u)(n.v)` sums exactly.
fn returned(cell: &Cell, to_eye: Vec3, sun: Sun, paint: &Paint) -> ([f64; 3], [f64; 3]) {
    let seen = |m| projected(m, to_eye).max(0.0);
    let (leaf, wood) = (seen(&cell.leaf_facing), seen(&cell.wood_facing));
    let total = leaf + wood;
    if total <= 0.0 {
        return ([0.0; 3], [0.0; 3]);
    }
    let same = |m| 0.5 * (both(m, to_eye, sun.to) + form(m, to_eye, sun.to));
    let [x, y, z] = cell.leaf_side.map(f64::from);
    let front = 0.5 + 0.5 * (Vec3::new(x, y, z).dot(to_eye) / leaf.max(1e-12)).clamp(-1.0, 1.0);
    let mix = |areas: &[f32; 4], of: &dyn Fn(usize) -> [f64; 3]| {
        let whole: f64 = areas.iter().map(|&a| f64::from(a)).sum();
        let mut out = [0.0; 3];
        for (s, &a) in areas.iter().enumerate() {
            let colour = of(s);
            (0..3).for_each(|c| out[c] += colour[c] * f64::from(a) / whole.max(1e-12));
        }
        out
    };
    let face = |s: usize, c: usize| front * paint.front[s][c] + (1.0 - front) * paint.back[s][c];
    let green = mix(&cell.leaf, &|s| [0, 1, 2].map(|c| face(s, c)));
    let bounced = mix(&cell.leaf, &|s| {
        [0, 1, 2].map(|c| face(s, c) * paint.front[s][c])
    });
    let bark = mix(&cell.wood, &|s| paint.bark[s]);
    let (on_leaf, on_wood) = (same(&cell.leaf_facing), same(&cell.wood_facing));
    let direct = |c: usize| sun.colour[c] * (green[c] * on_leaf + bark[c] * on_wood) / total;
    let fill =
        |c: usize| NEIGHBOURS * bounced[c] * sun.colour[c] * sun.to.y.max(0.0) * leaf / total;
    ([0, 1, 2].map(direct), [0, 1, 2].map(fill))
}
