//! The CPU reference tessellation of a curve (fn-208, host decisions 2 to 5
//! and 14): the wood surfaced for one view at one error in pixels, cluster
//! by cluster, in the order and layout the GPU passes write. Camera-dependent
//! by definition; it reads only the curve.
use super::{Curve, CurvePoint};
use crate::{
    math::{Transcendental, Vec3},
    Error, Result,
};
use plan::tangent;

mod plan;
pub use plan::{Demand, RIBBON};

/// Where the wood is seen from: the eye, the unit direction it looks along,
/// the pixels a metre spans at one metre's depth (half the viewport's height
/// over the tangent of half the field of view; for an orthographic view, at
/// every depth), the near plane, and the frustum's six planes (`a·x + b·y +
/// c·z + d ≥ 0` inside, normals of unit length) where the view culls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewer {
    pub eye: Vec3,
    pub forward: Vec3,
    pub pixels_per_metre: f64,
    pub near: f64,
    pub orthographic: bool,
    pub planes: Option<[[f64; 4]; 6]>,
}

impl Viewer {
    /// Pixels a metre spans at `point`'s depth.
    pub fn pixels_at(&self, point: Vec3) -> f64 {
        if self.orthographic {
            return self.pixels_per_metre;
        }
        self.pixels_per_metre / (point - self.eye).dot(self.forward).max(self.near)
    }

    /// The direction from the eye towards `point`.
    fn towards(&self, point: Vec3) -> Vec3 {
        if self.orthographic {
            return self.forward;
        }
        let v = point - self.eye;
        if v.length_squared() > 0.0 {
            v.normalized()
        } else {
            self.forward
        }
    }
}

/// The most one view may write: vertices, tube indices and ribbon indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    pub vertices: usize,
    pub tube_indices: usize,
    pub ribbon_indices: usize,
}

/// The wood for one view, in the renderer's layout: three floats a position
/// and a normal, the bark's (along, angle) and the radius a vertex, the
/// tubes' triangles and the ribbons'. `scale` is the error the budget let
/// it be drawn at, in multiples of the error asked for.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Tessellation {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub coords: Vec<f32>,
    pub radii: Vec<f32>,
    pub indices: Vec<u32>,
    pub ribbons: Vec<u32>,
    pub rings: usize,
    pub scale: f64,
}

/// The tree's coarse wood, the same for every view (fn-389 R3): closed tubes
/// for every run at least a given radius thick, and the run each vertex
/// belongs to.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct CoarseWood {
    pub mesh: Tessellation,
    /// `Curve::runs` index for every vertex in `mesh`
    /// (`vertex_runs.len() == mesh.radii.len()`).
    pub vertex_runs: Vec<u32>,
}

/// One ring the surface passes through: its point, the radius's slope along
/// the curve there, its sides, and for a shaped run its cell's ring (the
/// section, the point's index in its run and the run's count).
#[derive(Debug, Clone, Copy)]
struct Ring {
    point: CurvePoint,
    slope: f64,
    sides: u32,
    shape: Option<(u32, usize, usize)>,
    /// Whether it stands at least `RIBBON` pixels in radius.
    tube: bool,
}

/// The error scales a budget may draw at, finest first.
pub const SCALES: [f64; 4] = [1.0, 2.0, 4.0, 8.0];

impl Curve {
    /// The wood surfaced for `viewer` within `error` pixels. With a budget,
    /// a view that would need more is drawn at two, four or eight times the
    /// error, the scale it took reported; past that it is refused by name,
    /// never truncated.
    pub fn tessellate(
        &self,
        viewer: &Viewer,
        error: f64,
        budget: Option<Budget>,
    ) -> Result<Tessellation> {
        let positive = |v: f64| v.is_finite() && v > 0.0;
        if !positive(error) || !positive(viewer.pixels_per_metre) || !positive(viewer.near) {
            return Err(Error::InvalidInput("tessellation view or error"));
        }
        for scale in SCALES {
            let plans: Vec<_> = (0..self.clusters.len())
                .filter_map(|c| self.plan(c, viewer, error * scale))
                .collect();
            let mut out = Tessellation {
                scale,
                ..Tessellation::default()
            };
            for plan in &plans {
                self.emit(plan, viewer, &mut out);
            }
            let fits = budget.is_none_or(|b| {
                out.radii.len() <= b.vertices
                    && out.indices.len() <= b.tube_indices
                    && out.ribbons.len() <= b.ribbon_indices
            });
            if fits {
                return Ok(out);
            }
        }
        Err(Error::ResourceLimit("wood tessellation budget"))
    }

    /// The wood of every run at least `min_radius` metres thick in its
    /// widest ring, as closed tubes standing within `error_m` metres of the
    /// curve: no ribbon, so it is drawn from any side. Its rings keep the
    /// ground clearance the views' do.
    pub fn coarse_prefix(&self, min_radius: f64, error_m: f64) -> Result<CoarseWood> {
        if !(min_radius.is_finite() && min_radius >= 0.0 && error_m.is_finite() && error_m > 0.0) {
            return Err(Error::InvalidInput("coarse wood prefix parameters"));
        }
        // One pixel a metre, orthographic: an error in pixels is in metres.
        let world = Viewer {
            eye: Vec3::ZERO,
            forward: Vec3::Z,
            pixels_per_metre: 1.0,
            near: 1.0,
            orthographic: true,
            planes: None,
        };
        let kept_clusters = self
            .clusters
            .iter()
            .filter(|c| self.runs[c.run as usize].largest_radius >= min_radius)
            .count();
        let mut plans = Vec::new();
        reserve_exact(&mut plans, kept_clusters, "coarse wood plans")?;
        let mut total_vertices = 0usize;
        let mut total_indices = 0usize;
        for (index, c) in self.clusters.iter().enumerate() {
            if self.runs[c.run as usize].largest_radius < min_radius {
                continue;
            }
            if let Some(plan) = self.plan_coarse(index, &world, error_m)? {
                let (verts, idxs) = coarse_counts(&plan)?;
                total_vertices = total_vertices
                    .checked_add(verts)
                    .ok_or(Error::ResourceLimit("coarse wood vertex index limit"))?;
                if total_vertices > u32::MAX as usize {
                    return Err(Error::ResourceLimit("coarse wood vertex index limit"));
                }
                total_indices = total_indices.checked_add(idxs).ok_or(Error::Memory {
                    store: "coarse wood indices",
                    needed: u64::MAX,
                })?;
                plans.push((c.run, plan));
            }
        }
        let mut out = CoarseWood {
            mesh: Tessellation {
                scale: 1.0,
                ..Tessellation::default()
            },
            vertex_runs: Vec::new(),
        };
        let positions = mul_len(total_vertices, 3, "coarse wood positions", size_of::<f32>())?;
        let normals = mul_len(total_vertices, 3, "coarse wood normals", size_of::<f32>())?;
        let coords = mul_len(total_vertices, 2, "coarse wood coords", size_of::<f32>())?;
        reserve_exact(&mut out.mesh.positions, positions, "coarse wood positions")?;
        reserve_exact(&mut out.mesh.normals, normals, "coarse wood normals")?;
        reserve_exact(&mut out.mesh.coords, coords, "coarse wood coords")?;
        reserve_exact(&mut out.mesh.radii, total_vertices, "coarse wood radii")?;
        reserve_exact(&mut out.mesh.indices, total_indices, "coarse wood indices")?;
        reserve_exact(&mut out.vertex_runs, total_vertices, "coarse wood runs")?;
        for (run, plan) in &plans {
            self.emit(plan, &world, &mut out.mesh);
            out.vertex_runs.resize(out.mesh.radii.len(), *run);
        }
        debug_assert!(out.mesh.ribbons.is_empty());
        debug_assert_eq!(out.mesh.radii.len(), total_vertices);
        debug_assert_eq!(out.mesh.indices.len(), total_indices);
        Ok(out)
    }

    /// One cluster's vertices and triangles, ring by ring. A stretch between
    /// two tube rings is a tube's strip; any other a ribbon's quad. A ring
    /// keeps the forms its stretches need: its polygon where a tube stretch
    /// meets it, closed by a cap where its tube ends, and its two ribbon
    /// vertices where a ribbon stretch meets it. A vertex of wood other than
    /// a trunk's below the ground is set onto it, its normal as it was
    /// (fn-301, surface clearance).
    fn emit(&self, plan: &plan::Plan, viewer: &Viewer, out: &mut Tessellation) {
        let from = out.positions.len();
        self.emit_rings(plan, viewer, out);
        if !plan.trunk && !plan.root {
            out.positions[from..]
                .chunks_exact_mut(3)
                .for_each(super::super::build::clear);
        }
    }

    fn emit_rings(&self, plan: &plan::Plan, viewer: &Viewer, out: &mut Tessellation) {
        let rings = &plan.rings;
        out.rings += rings.len();
        let stretch = |i: usize| rings[i].tube && rings[i + 1].tube;
        let mut previous = (0u32, 0u32);
        for (i, ring) in rings.iter().enumerate() {
            let before = i > 0 && stretch(i - 1);
            let after = i + 1 < rings.len() && stretch(i);
            let ribbon = (i > 0 && !before) || (i + 1 < rings.len() && !after);
            let mut tube_start = 0;
            if before || after {
                tube_start = vertices(out);
                self.polygon(ring, plan.root, out);
                if before {
                    zipper(out, previous.0, rings[i - 1].sides, tube_start, ring.sides);
                }
            }
            let mut ribbon_start = 0;
            if ribbon {
                ribbon_start = vertices(out);
                self.across(&ring.point, viewer, out);
                if i > 0 && !before {
                    let (a, b) = (previous.1, ribbon_start);
                    out.ribbons.extend([a, a + 1, b, b, a + 1, b + 1]);
                    out.ribbons
                        .extend([a + 1, a + 2, b + 1, b + 1, a + 2, b + 2]);
                }
            }
            if before || after {
                for (open, away) in [(!before, -1.0), (!after, 1.0)] {
                    if open {
                        cap(out, &ring.point, tube_start, ring.sides, away);
                    }
                }
            }
            previous = (tube_start, ribbon_start);
        }
    }

    /// A tube ring's vertices.
    fn polygon(&self, ring: &Ring, root: bool, out: &mut Tessellation) {
        for k in 0..ring.sides {
            let angle = std::f64::consts::TAU * f64::from(k) / f64::from(ring.sides);
            let (position, normal) = match ring.shape {
                Some(shape) => self.cell_vertex(shape, angle),
                None => self.vertex(&ring.point, angle, ring.slope, root),
            };
            let bark = if root {
                // Use the index at the wrap. The computed angle at the
                // underside can round to opposite sides of π on the GPU.
                let turn = if k > ring.sides / 2 {
                    angle - std::f64::consts::TAU
                } else {
                    angle
                };
                self.collar_bark(position, &ring.point, turn)
            } else {
                None
            };
            let (coord, radius) = bark.unwrap_or(([ring.point.along, angle], ring.point.radius));
            push(out, position, normal, coord, radius);
        }
    }

    /// A ribbon ring's three vertices, across the wood as the eye sees it:
    /// its two silhouette edges and its middle, each with the normal the
    /// tube has there and the bark's angle round it, so a ribbon shades as
    /// the half of the tube facing the eye does, as wide as the wood.
    fn across(&self, p: &CurvePoint, viewer: &Viewer, out: &mut Tessellation) {
        let view = viewer.towards(p.centre);
        let t = tangent(p);
        let across = t.cross(view);
        let side = if across.length_squared() > 1e-12 {
            across.normalized()
        } else {
            p.binormal
        };
        let facing = -view - t * (-view).dot(t);
        let facing = if facing.length_squared() > 1e-12 {
            facing.normalized()
        } else {
            p.normal
        };
        // The projected ribbon footprint matches ribbon.wgsl. Leave
        // orthographic shadow and measurement views at the true width.
        let mut half = p.radius;
        if !viewer.orthographic {
            let pixels = viewer.pixels_at(p.centre);
            let near = crate::math::smoothstep(25.0, 65.0, pixels);
            let tip = crate::math::smoothstep(0.02, 0.048, p.radius * pixels);
            if pixels > 0.0 {
                let projected = side.cross(viewer.forward).length();
                let resolved = crate::math::smoothstep(0.46, 1.0, p.radius * pixels);
                let stroke =
                    p.radius.max(0.46 / pixels) * (projected + (1.0 - projected) * resolved);
                half += (stroke - half) * near * tip;
            }
        }
        for (offset, normal) in [(-1.0, -side), (0.0, facing), (1.0, side)] {
            let angle = normal.dot(p.binormal).atan2_fixed(normal.dot(p.normal));
            let at = p.centre + side * (half * offset);
            push(out, at, normal, [p.along, angle], p.radius);
        }
    }

    /// A shaped run's ring point at `angle`: the cell's own, facing out from
    /// the ring's centre.
    fn cell_vertex(
        &self,
        (section, index, count): (u32, usize, usize),
        angle: f64,
    ) -> (Vec3, Vec3) {
        let cell = &self.sections[section as usize];
        let ring = cell.ring(index, count);
        let (sin, cos) = angle.sin_cos_fixed();
        let p = cell.vertex(ring, cos, sin);
        (p, (p - cell.centre(ring)).normalized())
    }

    /// A ring's point at `angle`, with the tube's own normal there: the
    /// radial direction tilted by the lobes' turn and the radius's slope.
    fn vertex(&self, p: &CurvePoint, angle: f64, slope: f64, root: bool) -> (Vec3, Vec3) {
        let (sin, cos) = angle.sin_cos_fixed();
        let radial = p.normal * cos + p.binormal * sin;
        let around = p.binormal * cos - p.normal * sin;
        let phase = std::f64::consts::TAU * self.twist_rate * (p.along / self.height);
        let lobes = f64::from(self.lobes);
        let (profile, turn) = if self.lobes == 0 {
            (1.0, 0.0)
        } else {
            let a = lobes * (angle + phase);
            let depth = self.lobe_depth * super::super::section::fluting(p.radius, self.lobe_depth);
            (1.0 + depth * a.cos_fixed(), -depth * lobes * a.sin_fixed())
        };
        let load = if root {
            super::super::section::root_oval_load(p.radius, p.centre.y)
        } else {
            super::super::section::oval_load(p.radius, self.lobe_depth)
        };
        let (scale, derivative) = super::super::section::oval_with_load(load, radial.y, around.y);
        let turn = turn * scale + profile * derivative;
        let profile = profile * scale;
        let width = p.radius * profile;
        let normal =
            radial * width - around * (p.radius * turn) - tangent(p) * (width * slope * profile);
        let pos = p.centre + radial * width;
        let n = normal.normalized();
        (
            pos,
            if root {
                self.collar_normal(pos, n, p.radius)
            } else {
                n
            },
        )
    }

    // The trunk starts on +X and turns towards -Z. Recover its nominal
    // (pre-fluting) radius for bark, extending height out past the foot.
    fn collar_bark(&self, pos: Vec3, p: &CurvePoint, turn: f64) -> Option<([f64; 2], f64)> {
        let trunk = self.runs.first().filter(|r| r.trunk)?;
        let foot = self.run_points(trunk)[0].radius;
        let d = pos.x.hypot(pos.z);
        if d == 0.0 || foot <= 0.0 {
            return None;
        }
        let angle = (-pos.z).atan2_fixed(pos.x);
        let mut radius = d;
        if self.lobes > 0 {
            let twist = std::f64::consts::TAU * self.twist_rate / self.height;
            let phase = f64::from(self.lobes) * (angle + twist * pos.y);
            let flute = self.lobe_depth * super::super::section::fluting(d, self.lobe_depth);
            radius /= 1.0 + flute * phase.cos_fixed();
        }
        // Blend arc lengths rather than angles. A turn on a thin
        // lateral covers far less bark than the same turn on the stem.
        let gap = (d - foot).max(0.0);
        let t = crate::math::smoothstep(0.0, 0.75 * foot, gap);
        let bark_radius = radius.min(foot) * (1.0 - t) + p.radius * t;
        let around = angle - turn * (p.radius * t / bark_radius);
        let along = (pos.y - gap) * (1.0 - t) + (foot - p.along) * t;
        Some(([along, around], bark_radius))
    }

    // Match collar.wgsl. Fit a cone through the foot and first exposed
    // ring, and share its normal only within a root radius of that wall.
    fn collar_normal(&self, pos: Vec3, normal: Vec3, radius: f64) -> Vec3 {
        let Some(trunk) = self.runs.first().filter(|r| r.trunk) else {
            return normal;
        };
        let points = self.run_points(trunk);
        let base = &points[0];
        let Some(next) = points.get(if base.centre.y < 0.0 { 2 } else { 1 }) else {
            return normal;
        };
        let d = pos.x.hypot(pos.z);
        if d == 0.0 || next.centre.y <= 0.0 || base.radius <= 0.0 {
            return normal;
        }
        let slope = (base.radius - next.radius) / next.centre.y;
        let gap = (d + slope * pos.y.max(0.0) - base.radius).abs();
        if gap < radius {
            let wall = Vec3::new(pos.x, d * slope, pos.z).normalized();
            let t = crate::math::smoothstep(0.0, radius, gap);
            let blend = wall * (1.0 - t) + normal * t;
            if blend.length_squared() > 0.0 {
                return blend.normalized();
            }
        }
        normal
    }
}

/// A tube's end closed by a fan about its centre, facing `away` along it.
fn cap(out: &mut Tessellation, p: &CurvePoint, start: u32, sides: u32, away: f64) {
    let centre = vertices(out);
    push(out, p.centre, tangent(p) * away, [p.along, 0.0], p.radius);
    for k in 0..sides {
        out.indices
            .extend([centre, start + k, start + (k + 1) % sides]);
    }
}

fn vertices(out: &Tessellation) -> u32 {
    (out.positions.len() / 3) as u32
}

fn push(out: &mut Tessellation, p: Vec3, n: Vec3, coord: [f64; 2], radius: f64) {
    out.positions.extend([p.x as f32, p.y as f32, p.z as f32]);
    out.normals.extend([n.x as f32, n.y as f32, n.z as f32]);
    out.coords.extend([coord[0] as f32, coord[1] as f32]);
    out.radii.push(radius as f32);
}

/// The triangles between two rings of any side counts, walked by angle so
/// each joins the vertices nearest round it: one a side of either ring.
fn zipper(out: &mut Tessellation, a: u32, na: u32, b: u32, nb: u32) {
    let (mut i, mut j) = (0u32, 0u32);
    while i < na || j < nb {
        let next_a = u64::from(i + 1) * u64::from(nb);
        let next_b = u64::from(j + 1) * u64::from(na);
        if j >= nb || (i < na && next_a <= next_b) {
            out.indices
                .extend([a + i % na, a + (i + 1) % na, b + j % nb]);
            i += 1;
        } else {
            out.indices
                .extend([a + i % na, b + (j + 1) % nb, b + j % nb]);
            j += 1;
        }
    }
}

fn coarse_counts(plan: &plan::Plan) -> Result<(usize, usize)> {
    if plan.rings.len() < 2 {
        return Ok((0, 0));
    }
    let mut sides = 0usize;
    for ring in &plan.rings {
        sides = sides
            .checked_add(ring.sides as usize)
            .ok_or(Error::ResourceLimit("coarse wood vertex index limit"))?;
    }
    let vertices = sides
        .checked_add(2)
        .ok_or(Error::ResourceLimit("coarse wood vertex index limit"))?;
    let indices = mul_len(sides, 6, "coarse wood indices", size_of::<u32>())?;
    Ok((vertices, indices))
}

fn mul_len(n: usize, k: usize, store: &'static str, elem: usize) -> Result<usize> {
    n.checked_mul(k).ok_or(Error::Memory {
        store,
        needed: (n as u64)
            .saturating_mul(k as u64)
            .saturating_mul(elem as u64),
    })
}

pub(super) fn reserve_exact<T>(vec: &mut Vec<T>, count: usize, store: &'static str) -> Result<()> {
    vec.try_reserve_exact(count).map_err(|_| Error::Memory {
        store,
        needed: (count as u64).saturating_mul(size_of::<T>() as u64),
    })
}

#[cfg(test)]
#[path = "tessellate/coarse_tests.rs"]
mod coarse_tests;
#[cfg(test)]
mod tests;
