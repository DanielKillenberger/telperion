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

mod level;
pub(super) mod plan;
mod shoot;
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
    /// The least share of its distance to the eye a depth counts as: a
    /// cluster the view touches is built whole, and its wood beside or behind
    /// the eye has no depth to be built for. Nothing in view is that shallow:
    /// the share is the frustum's corner's, or half where the view is
    /// narrower, since stout wood shows from outside it.
    pub fn depth_share(&self) -> f64 {
        let Some(planes) = self.planes else {
            return 0.5;
        };
        // A side plane's normal leans to the axis by the angle it opens.
        let opens = |[x, y, z, _]: [f64; 4]| {
            let sine = Vec3::new(x, y, z).dot(self.forward);
            sine * sine / (1.0 - sine * sine)
        };
        let corner = 1.0 + opens(planes[0]) + opens(planes[2]);
        corner.sqrt().recip().min(0.5)
    }

    /// Pixels a metre spans at `point`'s depth, `depth_share` at least.
    pub fn pixels_at(&self, point: Vec3) -> f64 {
        if self.orthographic {
            return self.pixels_per_metre;
        }
        let v = point - self.eye;
        let depth = v.dot(self.forward).max(self.depth_share() * v.length());
        self.pixels_per_metre / depth.max(self.near)
    }

    /// At least the pixels a metre spans anywhere between `a` and `b`: no
    /// depth there is less than the nearer end's, nor than `depth_share` of
    /// the distance at which the stretch passes the eye.
    fn pixels_along(&self, a: Vec3, b: Vec3) -> f64 {
        if self.orthographic {
            return self.pixels_per_metre;
        }
        let (from, chord) = (a - self.eye, b - a);
        let ahead = from.dot(self.forward).min((b - self.eye).dot(self.forward));
        let t = -from.dot(chord) / chord.length_squared().max(1e-12);
        let passes = (from + chord * t.clamp(0.0, 1.0)).length();
        let depth = ahead.max(self.depth_share() * passes);
        self.pixels_per_metre / depth.max(self.near)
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

/// A perspective stroke's least half-width in pixels, as ribbon.wgsl
/// holds it: thin in a far view, where it only has to reach the
/// multisample pattern, and wide in a near one, over the two view scales
/// in pixels a metre between which it widens. A stroke of the thin width
/// crossing a pixel grid leaves stretches where no pixel has more than
/// one of its four samples, which read as beads against a bright sky;
/// the wide one always fills two, and still never reaches a third pixel
/// across a steep shoot (twig_coverage.rs).
pub const STROKE: [f64; 4] = [0.46, 0.54, 65.0, 160.0];

/// The least half-width in pixels of a stroke seen at `pixels` a metre.
fn stroke(pixels: f64) -> f64 {
    STROKE[0] + (STROKE[1] - STROKE[0]) * crate::math::smoothstep(STROKE[2], STROKE[3], pixels)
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
    pub sky_visibility: Vec<u8>,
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
    socket: Option<shoot::Socket>,
    pole: f64,
    form: [f64; 2],
    /// The slope of a scar on one side, towards its normal and its binormal.
    lean: [f64; 2],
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
        let links = self.shoot_links();
        for scale in SCALES {
            let plans: Vec<_> = (0..self.clusters.len())
                .filter_map(|c| {
                    self.plan_rings(
                        c,
                        viewer,
                        error * scale,
                        false,
                        links[self.clusters[c].run as usize],
                    )
                    .expect("non-strict plan never fails")
                })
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
        self.coarse(error_m, 0.0, |run| {
            self.runs[run as usize].largest_radius >= min_radius
        })
    }

    /// The closed tubes of the runs `keeps` names, within `error_m` metres of
    /// the curve. An end thinner than `open_under` metres in radius stays open.
    fn coarse(
        &self,
        error_m: f64,
        open_under: f64,
        keeps: impl Fn(u32) -> bool,
    ) -> Result<CoarseWood> {
        // One pixel a metre, orthographic: an error in pixels is in metres.
        let world = Viewer {
            eye: Vec3::ZERO,
            forward: Vec3::Z,
            pixels_per_metre: 1.0,
            near: 1.0,
            orthographic: true,
            planes: None,
        };
        let kept_clusters = self.clusters.iter().filter(|c| keeps(c.run)).count();
        let mut plans = Vec::new();
        reserve_exact(&mut plans, kept_clusters, "coarse wood plans")?;
        let mut total_vertices = 0usize;
        let mut total_indices = 0usize;
        for (index, c) in self.clusters.iter().enumerate() {
            if !keeps(c.run) {
                continue;
            }
            if let Some(mut plan) = self.plan_coarse(index, &world, error_m)? {
                plan.open_under = open_under;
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
        reserve_exact(
            &mut out.mesh.sky_visibility,
            total_vertices,
            "coarse wood sky visibility",
        )?;
        reserve_exact(&mut out.mesh.indices, total_indices, "coarse wood indices")?;
        reserve_exact(&mut out.vertex_runs, total_vertices, "coarse wood runs")?;
        for (run, plan) in &plans {
            let from = out.mesh.positions.len();
            self.emit(plan, &world, &mut out.mesh);
            if let Some(saw) = self.flat_end(*run) {
                let limb = self.run_points(&self.runs[*run as usize]);
                let ends = |r: &&Ring| Some(r.point.along) == limb.last().map(|p| p.along);
                let last = plan.rings.last().filter(ends);
                let last = last.filter(|r| !plan.is_spike() && r.point.radius >= plan.open_under);
                let end = last.map_or(0, |r| r.sides as usize + 1);
                saw.stop(&mut out.mesh.positions[from..], end);
            }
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
        if plan.is_spike() {
            self.emit_spike(plan, out);
        } else {
            self.emit_rings(plan, viewer, out);
        }
        if !plan.trunk && !plan.root && !plan.grounded {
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
            // Where the limb goes on in another cluster, that one may end a
            // tube here: the ribbon closes it.
            let comes_on = i == 0 && !plan.closed[0];
            let goes_on = i + 1 == rings.len() && !plan.closed[1];
            let polygon = before || after || (ring.tube && (comes_on || goes_on));
            let mut tube_start = 0;
            if polygon {
                tube_start = vertices(out);
                self.polygon(
                    ring,
                    plan.trunk,
                    plan.root,
                    plan.aerial,
                    plan.first,
                    plan.relief,
                    out,
                );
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
                    out.ribbons.extend([a, b, a + 1, b, b + 1, a + 1]);
                    out.ribbons
                        .extend([a + 1, b + 1, a + 2, b + 1, b + 2, a + 2]);
                }
            }
            if polygon {
                let ends = [
                    !before && !comes_on && (after || goes_on),
                    !after && !goes_on && (before || comes_on),
                ];
                for (open, away) in ends.into_iter().zip([-1.0, 1.0]) {
                    if open && ring.point.radius >= plan.open_under {
                        let mut end = ring.point;
                        if away > 0. {
                            end.centre += tangent(&end) * ring.pole;
                            end.along += ring.pole;
                        }
                        cap(out, &end, tube_start, ring.sides, away);
                    }
                }
            }
            previous = (tube_start, ribbon_start);
        }
    }

    /// A tube ring's vertices.
    #[allow(clippy::too_many_arguments)]
    fn polygon(
        &self,
        ring: &Ring,
        trunk: bool,
        root: bool,
        aerial: bool,
        first: u32,
        relief: bool,
        out: &mut Tessellation,
    ) {
        for k in 0..ring.sides {
            let angle = std::f64::consts::TAU * f64::from(k) / f64::from(ring.sides);
            let (position, normal) = match ring.shape {
                Some(shape) => self.cell_vertex(shape, angle),
                None if ring.form[0] > 0. => shoot::vertex(ring, angle, self.furrow_depth),
                None => self.vertex_with_sites(
                    &ring.point,
                    angle,
                    ring.slope + shoot::leaning(ring, angle, 0.),
                    trunk,
                    root,
                    aerial,
                    relief,
                    super::CambialSite::on(&self.sites, first),
                    self.fillet(first),
                ),
            };
            let (position, normal) = ring.socket.map_or((position, normal), |s| {
                s.weld(&ring.point, position, normal, self)
            });
            let (coord_angle, emit_radius) = if ring.shape.is_some() {
                (angle, ring.point.radius)
            } else if root && !aerial {
                let load =
                    super::super::section::root_oval_load(ring.point.radius, ring.point.centre.y);
                let (arc_ang, perim_scale) = super::super::section::ellipse_arc_uv(
                    angle,
                    load,
                    ring.point.normal.y,
                    ring.point.binormal.y,
                );
                (arc_ang, ring.point.radius * perim_scale)
            } else {
                self.bark_chart(&ring.point, angle, trunk, root)
            };
            push(
                out,
                position,
                normal,
                [ring.point.along, coord_angle],
                emit_radius,
                ring.point.sky_visibility,
            );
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
            let seen = p.radius * pixels;
            let tip = crate::math::smoothstep(0.02, 0.048, seen);
            if pixels > 0.0 {
                let projected = side.cross(viewer.forward).length();
                let resolved = crate::math::smoothstep(STROKE[0], 1.0, seen);
                let stroke = p.radius.max(stroke(pixels) / pixels)
                    * (projected + (1.0 - projected) * resolved);
                half += (stroke - half) * near * tip;
            }
        }
        for (offset, normal) in [(-1.0, -side), (0.0, facing), (1.0, side)] {
            let angle = normal.dot(p.binormal).atan2_fixed(normal.dot(p.normal));
            let at = p.centre + side * (half * offset);
            push(
                out,
                at,
                normal,
                [p.along, angle],
                p.radius,
                p.sky_visibility,
            );
        }
    }

    /// A shaped run's ring point at `angle`: the cell's own, facing out from
    /// the ring's centre.
    pub(super) fn cell_vertex(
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

    /// A ring's point at `angle`, with the tube's own normal there.
    #[cfg(test)]
    fn vertex(
        &self,
        p: &CurvePoint,
        angle: f64,
        slope: f64,
        trunk: bool,
        root: bool,
    ) -> (Vec3, Vec3) {
        self.vertex_with_sites(
            p,
            angle,
            slope,
            trunk,
            root,
            false,
            false,
            super::CambialSite::on(&self.sites, 0),
            None,
        )
    }

    /// How deep the sine furrow is cut at `p`. Where the bark's own relief
    /// stands on the mesh, the sine furrow gives way to it.
    fn sine_furrow(&self, p: &CurvePoint, relief: bool) -> f64 {
        let depth = self.furrow_depth;
        if !relief || depth.abs() <= 0.008 {
            return depth;
        }
        depth
            * (1.0
                - crate::math::smoothstep(0.10, 0.20, p.radius)
                    * crate::math::smoothstep(0.008, 0.024, depth.abs())
                    * self.relief_gate_at(p.radius, p.centre.y))
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn vertex_with_sites(
        &self,
        p: &CurvePoint,
        angle: f64,
        slope: f64,
        trunk: bool,
        root: bool,
        aerial: bool,
        relief: bool,
        sites: &[super::CambialSite],
        fillet: Option<&super::Fillet>,
    ) -> (Vec3, Vec3) {
        let (sin, cos) = angle.sin_cos_fixed();
        let radial = p.normal * cos + p.binormal * sin;
        let around = p.binormal * cos - p.normal * sin;
        let contact = fillet.and_then(|f| f.sample(p.along, angle));
        let (profile, flute_turn, d_flute_ds) = super::super::fluting::contact_profile(
            contact.as_ref().map(|z| z.signal),
            self.cambial_fluting,
            self.spiral_grain,
            self.sine_furrow(p, relief),
            sites,
            self.height,
            p.radius,
            p.along,
            slope,
            angle,
            root,
        );
        let load = if aerial {
            0.
        } else if root {
            super::super::section::root_oval_load(p.radius, p.centre.y)
        } else {
            super::super::section::oval_load(p.radius, self.furrow_depth)
        };
        let (scale, derivative) = super::super::section::oval_with_load(load, radial.y, around.y);
        let turn = flute_turn * scale + profile * derivative;
        let profile = profile * scale;
        let (b_m, b_dtheta, b_dy) = if trunk && !self.collars.is_empty() {
            super::super::buttress::eval(&self.collars, p.centre.y, radial, around)
        } else {
            (0.0, 0.0, 0.0)
        };
        let site = super::CambialSite::eval(sites, p.along, radial, around);
        let r_eff = p.radius + b_m + site.x;
        let width = r_eff * profile;
        let d_width_dtheta = (b_dtheta + site.y) * profile + r_eff * turn;
        let tg = tangent(p);
        let d_prof_ds = d_flute_ds * scale;
        let d_width_ds = (slope + b_dy * tg.y + site.z) * profile + r_eff * d_prof_ds;
        let normal = radial * width - around * d_width_dtheta - tg * (width * d_width_ds);
        let scale = fillet.map_or(1., |f| {
            let [r, _, _, cap, _, shrink, _] = f.header.map(f64::from);
            1. - shrink * (1. - crate::math::smoothstep(0., 0.45 * r, p.along - cap))
        });
        let pos = p.centre + radial * (width * scale);
        let n = normal.normalized();
        contact.map_or((pos, n), |z| z.weld(pos, n))
    }

    /// The azimuth and radius bark is read at on any wood but a surface root,
    /// a flare's fan towards its roots included. A fillet reads its bearer's
    /// bark through this too: any other azimuth would lay different furrows
    /// over the bearer's, and tear along the join.
    pub(super) fn bark_chart(
        &self,
        p: &CurvePoint,
        angle: f64,
        trunk: bool,
        root: bool,
    ) -> (f64, f64) {
        let (mut turned, mut radius) = (angle, p.radius);
        if trunk && !self.collars.is_empty() {
            let (sin, cos) = angle.sin_cos_fixed();
            let radial = p.normal * cos + p.binormal * sin;
            let around = p.binormal * cos - p.normal * sin;
            let (rib, turn, _) =
                super::super::buttress::eval(&self.collars, p.centre.y, radial, around);
            radius += rib;
            turned += super::super::buttress::azimuth_fan(rib, turn, radius);
        }
        let grain = super::super::fluting::grain_angle(
            self.spiral_grain,
            p.along,
            self.height,
            turned,
            root,
        );
        (grain, radius)
    }

    /// Native-only helper for rest-pose LOD0 bark-relief baking (`telperion-ffi`).
    /// Excluded from `wasm32` so `dist/telperion.wasm` pays zero bytes.
    /// Returns `(position, normal, [along, angle_rad, r_eff], valley_concavity, parent_contact)`.
    #[cfg(not(target_arch = "wasm32"))]
    #[allow(clippy::type_complexity)]
    pub fn eval_relief_vertex(
        &self,
        run_idx: usize,
        p: &CurvePoint,
        angle: f64,
        slope: f64,
    ) -> (Vec3, Vec3, [f64; 3], f32, Option<([f32; 3], f32)>) {
        let run = &self.runs[run_idx];
        let sites = super::CambialSite::on(&self.sites, run.first);
        let fillet = self.fillet(run.first);
        let (sin, cos) = angle.sin_cos_fixed();
        let radial = p.normal * cos + p.binormal * sin;
        let around = p.binormal * cos - p.normal * sin;
        let contact = fillet.and_then(|f| f.sample(p.along, angle));
        let (profile, flute_turn, d_flute_ds) = super::super::fluting::contact_profile(
            contact.as_ref().map(|z| z.signal),
            self.cambial_fluting,
            self.spiral_grain,
            self.sine_furrow(p, self.carries_relief(run)),
            sites,
            self.height,
            p.radius,
            p.along,
            slope,
            angle,
            run.root,
        );
        let load = if run.aerial {
            0.0
        } else if run.root {
            super::super::section::root_oval_load(p.radius, p.centre.y)
        } else {
            super::super::section::oval_load(p.radius, self.furrow_depth)
        };
        let (scale, derivative) = super::super::section::oval_with_load(load, radial.y, around.y);
        let turn = flute_turn * scale + profile * derivative;
        let profile = profile * scale;
        let (b_m, b_dtheta, b_dy) = if run.trunk && !self.collars.is_empty() {
            super::super::buttress::eval(&self.collars, p.centre.y, radial, around)
        } else {
            (0.0, 0.0, 0.0)
        };
        let site = super::CambialSite::eval(sites, p.along, radial, around);
        let r_eff = p.radius + b_m + site.x;
        let width = r_eff * profile;
        let d_width_dtheta = (b_dtheta + site.y) * profile + r_eff * turn;
        let tg = tangent(p);
        let d_prof_ds = d_flute_ds * scale;
        let d_width_ds = (slope + b_dy * tg.y + site.z) * profile + r_eff * d_prof_ds;
        let normal = radial * width - around * d_width_dtheta - tg * (width * d_width_ds);
        let f_scale = fillet.map_or(1.0, |f| {
            let [r, _, _, cap, _, shrink, _] = f.header.map(f64::from);
            1.0 - shrink * (1.0 - crate::math::smoothstep(0.0, 0.45 * r, p.along - cap))
        });
        let pos = p.centre + radial * (width * f_scale);
        let n = normal.normalized();
        let parent_contact = contact.as_ref().and_then(|z| z.parent_contact());
        let (pos, n) = contact.map_or((pos, n), |z| z.weld(pos, n));
        let (coord_angle, uv_radius) = if run.root && !run.aerial {
            let (arc_ang, perim_scale) =
                super::super::section::ellipse_arc_uv(angle, load, p.normal.y, p.binormal.y);
            (arc_ang, p.radius * perim_scale)
        } else {
            self.bark_chart(p, angle, run.trunk, run.root)
        };
        let valley = if run.trunk && !self.collars.is_empty() {
            super::super::buttress::valley_concavity(&self.collars, p.centre.y, b_m) as f32
        } else {
            0.0
        };
        (
            pos,
            n,
            [p.along, coord_angle, uv_radius],
            valley,
            parent_contact,
        )
    }

    /// Native-only Hermite interpolation between two adjacent `CurvePoint`s.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn hermite_point(a: &CurvePoint, b: &CurvePoint, t: f64) -> CurvePoint {
        plan::hermite(a, b, t)
    }

    /// Native-only unit tangent for a `CurvePoint`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn tangent_of(p: &CurvePoint) -> Vec3 {
        tangent(p)
    }

    /// Native-only central-difference radius slope along a run.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn run_slope_at(&self, g: usize, first: u32, count: u32) -> f64 {
        self.slope(g, first, count)
    }

    /// Native-only dual-chart parent collar contact `[parent_along, parent_angle_rad, parent_radius]`
    /// and blend weight `share` for any welded branch or primary surface root vertex
    /// (independent of macro-displacement eligibility).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn eval_parent_contact(
        &self,
        run_idx: usize,
        along: f64,
        coord_angle_rad: f64,
    ) -> Option<([f32; 3], f32)> {
        let run = self.runs.get(run_idx)?;
        let fillet = self.fillet(run.first)?;
        if !fillet.overlaps(along, along) {
            return None;
        }
        let angle = if run.root && !run.aerial {
            let pts = self.run_points(run);
            if pts.len() < 2 {
                coord_angle_rad
            } else {
                let hi = pts.partition_point(|p| p.along < along);
                let idx = if hi == 0 {
                    1
                } else if hi >= pts.len() {
                    pts.len() - 1
                } else {
                    hi
                };
                let a = &pts[idx - 1];
                let b = &pts[idx];
                let span = (b.along - a.along).max(1e-9);
                let t = ((along - a.along) / span).max(0.0).min(1.0);
                let pt = Self::hermite_point(a, b, t);
                let load = super::super::section::root_oval_load(pt.radius, pt.centre.y);
                if load <= 1e-6 {
                    coord_angle_rad
                } else {
                    let mut est = coord_angle_rad;
                    for _ in 0..3 {
                        let (arc, _) = super::super::section::ellipse_arc_uv(
                            est,
                            load,
                            pt.normal.y,
                            pt.binormal.y,
                        );
                        let mut err = coord_angle_rad - arc;
                        while err > std::f64::consts::PI {
                            err -= std::f64::consts::TAU;
                        }
                        while err < -std::f64::consts::PI {
                            err += std::f64::consts::TAU;
                        }
                        est += err;
                    }
                    est.rem_euclid(std::f64::consts::TAU)
                }
            }
        } else {
            let twist = super::super::fluting::grain_angle(
                self.spiral_grain,
                along,
                self.height,
                0.0,
                run.root,
            );
            (coord_angle_rad - twist).rem_euclid(std::f64::consts::TAU)
        };
        fillet.sample(along, angle)?.parent_contact()
    }

    /// Native-only trunk buttress `(r_eff, valley_concavity)` at a vertex `(pos, normal)`
    /// on run `run_idx`, for coarse static mesh attributes (`telperion-ffi`).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn eval_buttress_metrics(
        &self,
        run_idx: usize,
        pos: Vec3,
        normal: Vec3,
        core_r: f64,
    ) -> (f64, f32) {
        let Some(run) = self.runs.get(run_idx) else {
            return (core_r, 0.0);
        };
        if !run.trunk || self.collars.is_empty() {
            return (core_r, 0.0);
        }
        let radial = Vec3::new(normal.x, 0.0, normal.z);
        if radial.length_squared() <= 1e-10 {
            return (core_r, 0.0);
        }
        let radial = radial.normalized();
        let around = Vec3::new(-radial.z, 0.0, radial.x);
        let (b_m, _, _) = super::super::buttress::eval(&self.collars, pos.y, radial, around);
        let valley = super::super::buttress::valley_concavity(&self.collars, pos.y, b_m) as f32;
        (core_r + b_m, valley)
    }
}

/// A tube's end closed by a fan about its centre, facing `away` along it.
fn cap(out: &mut Tessellation, p: &CurvePoint, start: u32, sides: u32, away: f64) {
    let centre = vertices(out);
    push(
        out,
        p.centre,
        tangent(p) * away,
        [p.along, 0.0],
        p.radius,
        p.sky_visibility,
    );
    for k in 0..sides {
        let (at, next) = (start + k, start + (k + 1) % sides);
        let [first, last] = if away < 0.0 { [next, at] } else { [at, next] };
        out.indices.extend([centre, first, last]);
    }
}

fn vertices(out: &Tessellation) -> u32 {
    (out.positions.len() / 3) as u32
}

fn push(
    out: &mut Tessellation,
    p: Vec3,
    n: Vec3,
    coord: [f64; 2],
    radius: f64,
    sky_visibility: f32,
) {
    out.positions.extend([p.x as f32, p.y as f32, p.z as f32]);
    out.normals.extend([n.x as f32, n.y as f32, n.z as f32]);
    out.coords.extend([coord[0] as f32, coord[1] as f32]);
    out.radii.push(radius as f32);
    out.sky_visibility
        .push(crate::pipeline::grow::light::quantize_sky_visibility(
            f64::from(sky_visibility),
        ));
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
    if plan.is_spike() {
        let sides = plan.rings[0].sides as usize;
        return Ok((sides + 1, 3 * sides));
    }
    let mut sides = 0usize;
    for ring in &plan.rings {
        sides = sides
            .checked_add(ring.sides as usize)
            .ok_or(Error::ResourceLimit("coarse wood vertex index limit"))?;
    }
    // A strip takes a triangle for each side of both its rings, a cap one for each side of its own.
    let ends = [&plan.rings[0], &plan.rings[plan.rings.len() - 1]];
    let open = ends.iter().filter(|r| r.point.radius < plan.open_under);
    let (open, bare) = open.fold((0, 0), |(n, k), r| (n + 1, k + 3 * r.sides as usize));
    let vertices = sides
        .checked_add(2 - open)
        .ok_or(Error::ResourceLimit("coarse wood vertex index limit"))?;
    let indices = mul_len(sides, 6, "coarse wood indices", size_of::<u32>())? - bare;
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
