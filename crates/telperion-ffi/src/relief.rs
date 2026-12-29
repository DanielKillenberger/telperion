//! The bark's relief in the finest wood of an engine's mesh.
//!
//! A static mesh cannot follow the eye, so its trunk and primary roots carry
//! the relief at one vertex spacing, half a ridge, where the bark is furrowed,
//! the wood thick and the eye near the ground. It is the renderer's own law
//! (`bark_mesh_share`, `bark_relief_metres`): the mesh takes a share, and
//! `relief_shares` tells the material how much is left to its traced ray.
//! Every other wood, and both coarse levels, keeps its plain rings.

use crate::mesh::{compute_tangents, split_wood_uv_seam};
use telperion_core::{
    material::MaterialParams,
    surface::{Curve, CurvePoint, FlatWood},
};
use telperion_materials::{
    cpu::{
        bake_bark_maps,
        bark::{
            bark_blend_cpu, bark_coords_collar_cpu, bark_layer_share_cpu, bark_mesh_lod_cpu,
            bark_mesh_share_cpu, bark_met_cpu, bark_relief_cpu, bark_relief_metres_cpu,
            bark_skirt_lift_cpu, bark_skirt_proud_cpu, bark_tile_size, plate_proud_cpu,
            sample_bark_height_bilinear,
        },
        BakedMapPair,
    },
    inputs::peel_inputs,
    BarkBakeInputs,
};

const RELIEF_MIN_RADIUS_M: f64 = 0.10;
const RELIEF_TRUNK_MAX_Y_M: f64 = 6.0;
const RELIEF_TRUNK_FADE_Y_M: f64 = 4.5;
const RELIEF_BAKE_EDGE: u32 = 256;

#[derive(Default)]
pub(crate) struct OwnedWoodBuffers {
    pub collapse_deltas: Vec<[f32; 3]>,
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub tangents: Vec<f32>,
    pub uvs: Vec<f32>,
    pub colors: Vec<f32>,
    pub limb_ids: Vec<u32>,
    pub bark_maturation: Vec<f32>,
    pub radii: Vec<f32>,
    pub sky_visibility: Vec<f32>,
    /// Per-vertex dual-chart parent collar contact `[parent_along, parent_angle_rad, parent_radius, parent_share]`.
    pub parent_contacts: Vec<f32>,
    /// Per-vertex share, 0 to 1, of the bark's relief that stands in the positions.
    pub relief_shares: Vec<f32>,
    pub indices: Vec<u32>,
    /// Each run in the order of the triangles, and its first index: how a cut
    /// tells limbs apart that sway as one.
    pub runs: Vec<[u32; 2]>,
}

/// Where in `indices` each run of `run_ids` starts.
fn runs_of(indices: &[u32], run_ids: &[u32]) -> Vec<[u32; 2]> {
    let mut runs: Vec<[u32; 2]> = Vec::new();
    for (t, corners) in indices.as_chunks::<3>().0.iter().enumerate() {
        let run = run_ids[corners[0] as usize];
        if runs.last().is_none_or(|last| last[0] != run) {
            runs.push([run, 3 * t as u32]);
        }
    }
    runs
}

#[inline]
fn smoothstep_f64(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0).max(1e-9)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn smoothstep_f32(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0).max(1e-9)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn bark_age_at(mat: &MaterialParams, radius: f64, height: f64) -> f64 {
    let r_age = if mat.mature_radius > 0.0 {
        smoothstep_f64(
            mat.mature_radius,
            mat.mature_radius + mat.mature_span,
            radius,
        )
    } else {
        0.0
    };
    if mat.upper_bark_height > 0.0 {
        let h_age = 1.0
            - smoothstep_f64(
                mat.upper_bark_height,
                mat.upper_bark_height + mat.upper_bark_span,
                height,
            );
        if mat.mature_radius > 0.0 {
            r_age * h_age
        } else {
            h_age
        }
    } else {
        r_age
    }
}

/// The share of the relief the finest mesh may carry: thick wood near the ground.
fn relief_zone(trunk: bool, radius: f64, y: f64) -> f64 {
    let thick = smoothstep_f64(RELIEF_MIN_RADIUS_M, 0.15, radius);
    let low = 1.0 - smoothstep_f64(RELIEF_TRUNK_FADE_Y_M, RELIEF_TRUNK_MAX_Y_M, y);
    thick * if trunk { low } else { 1.0 }
}

fn effective_papery(mat: &MaterialParams) -> f32 {
    let lenticels = mat.lenticel_strength
        * smoothstep_f64(0.0, 0.001, mat.lenticel_length)
        * smoothstep_f64(0.0, 1.0, mat.lenticel_density);
    (lenticels + mat.peel_curl).clamp(0.0, 1.0) as f32
}

/// One species' relief at the finest mesh's vertex spacing.
struct Relief<'a> {
    mat: &'a MaterialParams,
    ridge: f32,
    /// 1 where the bark furrows, 0 where it peels: how much of the relief the
    /// mesh may take, never how deep the relief is.
    furrows: f32,
    /// How much of it sheds, and the long fibres that tear, as the shader has
    /// them (`peel_inputs`, `BarkBakeInputs::long_fibres`).
    shedding: f32,
    fibre: f32,
    spacing: f64,
    maps: BakedMapPair,
    /// Where the tree's bark starts on the map (`inputs::bark_place`).
    place: [f32; 2],
}

impl<'a> Relief<'a> {
    /// `None` where no wood of this bark could carry any.
    fn new(mat: &'a MaterialParams, bake: &BarkBakeInputs, place: [f32; 2]) -> Option<Self> {
        let ridge = mat.ridge_scale as f32;
        let furrows = 1.0 - smoothstep_f32(0.08, 0.35, effective_papery(mat));
        let deepest = mat.furrow_strength.max(mat.mature_furrow_strength) as f32;
        (bark_mesh_share_cpu(1.0, ridge, deepest * furrows, 0.0) > 0.0).then(|| Self {
            mat,
            ridge,
            furrows,
            shedding: peel_inputs(mat, 0)[1][3],
            fibre: bake.long_fibres(),
            spacing: 0.5 * f64::from(ridge),
            maps: bake_bark_maps(bake, RELIEF_BAKE_EDGE, true),
            place,
        })
    }

    fn furrow(&self, radius: f64, y: f64) -> f32 {
        let mat = self.mat;
        let mature = if mat.mature_radius > 0.0 || mat.upper_bark_height > 0.0 {
            bark_age_at(mat, radius, y.max(0.0))
        } else {
            0.0
        };
        let furrow =
            mat.furrow_strength + mature * (mat.mature_furrow_strength - mat.furrow_strength);
        furrow as f32
    }

    /// How far the bark is a stack of layers there: the shader's `bark_shuts`.
    fn layered(&self, radius: f64, y: f64) -> f32 {
        let furrow = self.furrow(radius, y) * self.furrows;
        bark_layer_share_cpu(furrow, self.shedding, self.mat.peel_curl as f32)
    }

    /// The share of the relief that is the mesh's, as the shader has it.
    fn due(&self, radius: f64, y: f64) -> f32 {
        let furrow = self.furrow(radius, y) * self.furrows;
        bark_mesh_share_cpu(radius as f32, self.ridge, furrow, self.layered(radius, y))
    }

    /// The share of the relief that stands in the mesh.
    fn share(&self, trunk: bool, radius: f64, y: f64) -> f64 {
        relief_zone(trunk, radius, y) * f64::from(self.due(radius, y))
    }

    /// The sides of a ring: `share` of the way from a plain one's to the
    /// relief's own spacing, in fours so that columns run on.
    fn sides(&self, share: f64, radius: f64) -> u32 {
        let plain = (radius * 64.0).round().clamp(12.0, 32.0);
        let fine = (std::f64::consts::TAU * radius / self.spacing).max(plain);
        ((plain + (fine - plain) * share).ceil() as u32).next_multiple_of(4)
    }

    /// The step between rings, metres.
    fn step(&self, share: f64) -> f64 {
        0.45 + (self.spacing - 0.45) * share
    }

    /// Metres the mesh stands off the smooth wood at `chart`: along, angle,
    /// radius. `proud` raises it by a share of the relief.
    fn lift(&self, chart: [f32; 3], trunk: bool, y: f64, proud: f32) -> f64 {
        let [along, angle, radius] = chart;
        let share = self.share(trunk, f64::from(radius), y);
        if share <= 0.0 {
            return 0.0;
        }
        let [turn, rise] = self.place;
        let (angle, along) = (angle + turn * std::f32::consts::TAU, along + rise);
        let circle = [angle.cos(), angle.sin()];
        let flow = bark_relief_cpu(radius, self.ridge)
            * smoothstep_f32(0.012, 0.032, self.ridge)
            * (1.0 - 0.8 * self.fibre)
            * self.furrows;
        let uv = bark_coords_collar_cpu(circle, along, radius, self.tile(), flow);
        let furrow = self.furrow(f64::from(radius), y);
        let tearing = radius * (1.0 + 2.5 * self.fibre);
        let [cell, dome, edge] = [
            self.mat.plate_cell_scale,
            self.mat.plate_dome,
            self.mat.plate_edge_lift,
        ];
        let raised = plate_proud_cpu(cell as f32, dome as f32, edge as f32);
        let left = 1.0 - self.due(f64::from(radius), y);
        let strength = self.mat.depth_strength as f32 * (1.0 + raised * left);
        let metres = bark_relief_metres_cpu(tearing, self.ridge, furrow, strength);
        let height = self.height(uv, circle, self.layered(f64::from(radius), y));
        share * f64::from(metres * (height + proud))
    }

    /// The map's size on the wood, in metres.
    fn tile(&self) -> [f32; 2] {
        bark_tile_size(self.ridge, self.mat.plate_stretch as f32)
    }

    /// The atlas's height, at the level whose texels are as wide as the mesh follows.
    fn height(&self, uv: [f32; 4], circle: [f32; 2], shuts: f32) -> f32 {
        let lod = bark_mesh_lod_cpu(self.spacing as f32, self.tile(), RELIEF_BAKE_EDGE);
        let at = |mip: u32, chart: f32| {
            let mip = mip.min(self.maps.mip_count - 1);
            let texels = self.maps.mip_a(mip).expect("a baked level");
            sample_bark_height_bilinear(texels, RELIEF_BAKE_EDGE >> mip, uv, chart)
        };
        let chart = |chart: f32| {
            let (fine, coarse) = (at(lod as u32, chart), at(lod as u32 + 1, chart));
            fine + (coarse - fine) * lod.fract()
        };
        let blend = bark_blend_cpu(circle, shuts);
        let read = |shown: bool, of: f32| if shown { chart(of) } else { 0.0 };
        let heights = [read(blend < 1.0, 0.0), read(blend > 0.0, 1.0)];
        bark_met_cpu(heights, blend, uv[1], shuts)
    }
}

fn zipper_rings(indices: &mut Vec<u32>, a: u32, na: u32, b: u32, nb: u32) {
    if na == nb {
        for k in 0..na {
            let next = if k + 1 == na { 0 } else { k + 1 };
            indices.extend_from_slice(&[a + k, a + next, b + k, a + next, b + next, b + k]);
        }
        return;
    }
    for i in 0..na {
        let j = ((i + 1) * nb - 1) / na;
        indices.extend_from_slice(&[a + i, a + (i + 1) % na, b + j]);
    }
    for j in 0..nb {
        let i = (j + 1) * na / nb;
        indices.extend_from_slice(&[a + i % na, b + (j + 1) % nb, b + j]);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn finalize_wood_buffers(
    mut positions: Vec<f32>,
    mut normals: Vec<f32>,
    mut coords: Vec<f32>,
    mut run_ids: Vec<u32>,
    mut limb_ids: Vec<u32>,
    mut sky_visibility: Vec<f32>,
    mut radii_opt: Option<Vec<f32>>,
    mut valley_opt: Option<Vec<f32>>,
    mut parent_contacts_opt: Option<Vec<f32>>,
    mut indices: Vec<u32>,
    curve: &Curve,
    along_max: f32,
    mat: &MaterialParams,
    growth: Option<&telperion_core::mesh::GrowthMetadata>,
    // Where the tree's bark starts on its species' map (`inputs::bark_place`).
    [turn, rise]: [f32; 2],
    // The share of the relief in the mesh, for a run at a radius and height.
    carried: &dyn Fn(u32, f64, f64) -> f64,
) -> OwnedWoodBuffers {
    let raw_v = positions.len() / 3;
    // Populate dual-chart parent collar contacts for all welded runs (branches & primary roots)
    // before converting coords from radians to [0, 1) turns, independent of macro-relief eligibility.
    let mut dummy_contacts;
    let contacts_vec: &mut Vec<f32> = match parent_contacts_opt.as_mut() {
        Some(c) => c,
        None => {
            dummy_contacts = Vec::with_capacity(raw_v * 4);
            for v in 0..raw_v {
                if let Some((p_chart, p_share)) = curve.eval_parent_contact(
                    run_ids[v] as usize,
                    f64::from(coords[v * 2]),
                    f64::from(coords[v * 2 + 1]),
                ) {
                    dummy_contacts
                        .extend_from_slice(&[p_chart[0], p_chart[1], p_chart[2], p_share]);
                } else {
                    dummy_contacts.extend_from_slice(&[0.0; 4]);
                }
            }
            &mut dummy_contacts
        }
    };
    let inv_tau = 1.0 / std::f32::consts::TAU;
    for uv in coords.chunks_exact_mut(2) {
        uv[1] = (uv[1] * inv_tau + turn).rem_euclid(1.0);
    }
    // Keep effective buttressed radii & root-valley concavity aligned across seam duplication.
    let mut dummy_radii;
    let mut dummy_valley;
    let (radii_vec, valley_vec): (&mut Vec<f32>, &mut Vec<f32>) =
        match (radii_opt.as_mut(), valley_opt.as_mut()) {
            (Some(r), Some(v)) => (r, v),
            _ => {
                dummy_radii = Vec::with_capacity(raw_v);
                dummy_valley = Vec::with_capacity(raw_v);
                for v in 0..raw_v {
                    let along = coords[v * 2] as f64;
                    let core_r = crate::mesh::sample_curve_radius(curve, run_ids[v], along);
                    let pos = telperion_core::math::Vec3::new(
                        f64::from(positions[v * 3]),
                        f64::from(positions[v * 3 + 1]),
                        f64::from(positions[v * 3 + 2]),
                    );
                    let nrm = telperion_core::math::Vec3::new(
                        f64::from(normals[v * 3]),
                        f64::from(normals[v * 3 + 1]),
                        f64::from(normals[v * 3 + 2]),
                    );
                    let (r_eff, vc) =
                        curve.eval_buttress_metrics(run_ids[v] as usize, pos, nrm, core_r);
                    dummy_radii.push(r_eff as f32);
                    dummy_valley.push(vc);
                }
                (&mut dummy_radii, &mut dummy_valley)
            }
        };
    split_wood_uv_seam(
        &mut positions,
        &mut normals,
        &mut coords,
        &mut run_ids,
        &mut limb_ids,
        &mut sky_visibility,
        radii_vec,
        valley_vec,
        contacts_vec,
        &mut indices,
    );
    let vcount = positions.len() / 3;
    let tangents = compute_tangents(&positions, &normals, &coords, &indices);

    let bark_rgb = [
        mat.bark_red as f32,
        mat.bark_green as f32,
        mat.bark_blue as f32,
    ];
    let mature_rgb = [
        mat.mature_red as f32,
        mat.mature_green as f32,
        mat.mature_blue as f32,
    ];
    let shoot_rgb = [
        mat.shoot_red as f32,
        mat.shoot_green as f32,
        mat.shoot_blue as f32,
    ];
    let mut bark_maturation = Vec::with_capacity(vcount);
    let mut colors = Vec::with_capacity(vcount * 4);
    for v in 0..vcount {
        let along = coords[v * 2];
        let frac = (along / along_max).clamp(0.0, 1.0);
        let maturation = (1.0 - frac).powf(0.75);
        bark_maturation.push(maturation);
        let radius = f64::from(radii_vec[v]);
        let height = f64::from(positions[v * 3 + 1]).max(0.0);
        let mature_weight = bark_age_at(mat, radius, height) as f32;
        let shoot_weight = if mat.shoot_radius > 0.0 {
            (1.0 - smoothstep_f64(mat.shoot_radius, (2.0 * mat.shoot_radius).max(1e-6), radius))
                as f32
        } else {
            0.0
        };
        let mut rgb = [0.0f32; 3];
        for c in 0..3 {
            let aged = bark_rgb[c] * (1.0 - mature_weight) + mature_rgb[c] * mature_weight;
            rgb[c] = aged * (1.0 - shoot_weight) + shoot_rgb[c] * shoot_weight;
        }
        let tint = 0.90 + 0.10 * (1.0 - maturation);
        // Pack continuous root-buttress valley concavity [0, 1] into VertexColor.a for UE5
        // velvet moss & damp humus weathering (maturation is carried in UV1.x).
        colors.extend_from_slice(&[rgb[0] * tint, rgb[1] * tint, rgb[2] * tint, valley_vec[v]]);
    }
    let relief_shares = (0..vcount)
        .map(|v| {
            let (run, y) = (run_ids[v], f64::from(positions[v * 3 + 1]));
            let [parent_radius, contact] = [contacts_vec[v * 4 + 2], contacts_vec[v * 4 + 3]];
            let own = carried(run, f64::from(radii_vec[v]), y);
            let parent = carried(run, f64::from(parent_radius), y);
            (own + (parent - own) * f64::from(contact)) as f32
        })
        .collect();
    // Resolve after UV seam splits and relief remeshing, while each final
    // vertex still has its botanical run and axial coordinate.
    let collapse_deltas = growth.map_or_else(Vec::new, |g| {
        positions
            .as_chunks::<3>()
            .0
            .iter()
            .enumerate()
            .map(|(v, &pos)| g.collapse_delta(run_ids[v], coords[v * 2], pos))
            .collect()
    });
    // Last, since everything above reads the distance from the foot.
    for uv in coords.as_chunks_mut::<2>().0 {
        uv[0] += rise;
    }
    for contact in contacts_vec.as_chunks_mut::<4>().0 {
        if contact[3] > 0.0 {
            contact[0] += rise;
            contact[1] += turn * std::f32::consts::TAU;
        }
    }
    OwnedWoodBuffers {
        collapse_deltas,
        positions,
        normals,
        tangents,
        uvs: coords,
        colors,
        limb_ids,
        bark_maturation,
        radii: std::mem::take(radii_vec),
        sky_visibility,
        parent_contacts: std::mem::take(contacts_vec),
        relief_shares,
        runs: runs_of(&indices, &run_ids),
        indices,
    }
}

/// The finest wood with the bark's relief in its thick, low trunk and primary
/// roots. `None` for smooth bark, young stems and thin wood.
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_lod0_relief_wood(
    curve: &Curve,
    flat: &FlatWood,
    coarse_run_ids: &[u32],
    coarse_limb_ids: &[u32],
    coarse_sky: &[f32],
    limb_of: &impl Fn(u32) -> u32,
    mat: &MaterialParams,
    bark_bake_inputs: &BarkBakeInputs,
    along_max: f32,
    growth: Option<&telperion_core::mesh::GrowthMetadata>,
    place: [f32; 2],
) -> Option<OwnedWoodBuffers> {
    let relief = Relief::new(mat, bark_bake_inputs, place)?;
    let qualifying: Vec<bool> = curve
        .runs
        .iter()
        .map(|run| {
            let points = run.first as usize..(run.first + run.count) as usize;
            (run.trunk || curve.is_primary_root(run))
                && run.section.is_none()
                && run.count >= 2
                && curve.points[points]
                    .iter()
                    .any(|p| relief.share(run.trunk, p.radius, p.centre.y) > 1e-4)
        })
        .collect();
    if !qualifying.contains(&true) {
        return None;
    }

    // 1. Copy all non-qualifying runs (branches, twigs, secondary/thin roots) compacted from `flat`.
    let raw_vcount = flat.positions.len() / 3;
    let mut remap = vec![u32::MAX; raw_vcount];
    let mut positions = Vec::with_capacity(flat.positions.len() + 60_000);
    let mut normals = Vec::with_capacity(flat.normals.len() + 60_000);
    let mut coords = Vec::with_capacity(flat.coords.len() + 40_000);
    let mut run_ids = Vec::with_capacity(raw_vcount + 20_000);
    let mut limb_ids = Vec::with_capacity(raw_vcount + 20_000);
    let mut sky_vis = Vec::with_capacity(raw_vcount + 20_000);
    let mut radii = Vec::with_capacity(raw_vcount + 20_000);
    let mut valleys = Vec::with_capacity(raw_vcount + 20_000);
    let mut parent_contacts = Vec::with_capacity((raw_vcount + 20_000) * 4);
    let mut indices = Vec::with_capacity(flat.indices.len() + 120_000);

    for tri in flat.indices.chunks_exact(3) {
        let [i0, i1, i2] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        if i0 >= raw_vcount || i1 >= raw_vcount || i2 >= raw_vcount {
            continue;
        }
        let r0 = coarse_run_ids[i0] as usize;
        if r0 < qualifying.len() && qualifying[r0] {
            continue;
        }
        for &old in &[i0, i1, i2] {
            let mapped = if remap[old] != u32::MAX {
                remap[old]
            } else {
                let dst = (positions.len() / 3) as u32;
                remap[old] = dst;
                positions.extend_from_slice(&flat.positions[old * 3..old * 3 + 3]);
                normals.extend_from_slice(&flat.normals[old * 3..old * 3 + 3]);
                coords.extend_from_slice(&flat.coords[old * 2..old * 2 + 2]);
                let rid = coarse_run_ids[old];
                run_ids.push(rid);
                limb_ids.push(coarse_limb_ids[old]);
                sky_vis.push(coarse_sky[old]);
                radii.push(crate::mesh::sample_curve_radius(
                    curve,
                    rid,
                    f64::from(flat.coords[old * 2]),
                ) as f32);
                valleys.push(0.0);
                if let Some((p_chart, p_share)) = curve.eval_parent_contact(
                    rid as usize,
                    f64::from(flat.coords[old * 2]),
                    f64::from(flat.coords[old * 2 + 1]),
                ) {
                    parent_contacts
                        .extend_from_slice(&[p_chart[0], p_chart[1], p_chart[2], p_share]);
                } else {
                    parent_contacts.extend_from_slice(&[0.0; 4]);
                }
                dst
            };
            indices.push(mapped);
        }
    }

    // 2. Sweep each qualifying run at the relief's spacing and lift its vertices.
    //    The normals stay the smooth wood's: the atlas's slopes shade the furrows.
    for (run_idx, run) in curve.runs.iter().enumerate() {
        if !qualifying[run_idx] {
            continue;
        }
        let lid = limb_of(run_idx as u32);
        let first = run.first as usize;
        let count = run.count as usize;
        let mut ring_pts: Vec<(CurvePoint, f64, u32)> = Vec::new();
        for k in 0..(count - 1) {
            let ga = first + k;
            let gb = first + k + 1;
            let a = &curve.points[ga];
            let b = &curve.points[gb];
            let sa = curve.run_slope_at(ga, run.first, run.count);
            let sb = curve.run_slope_at(gb, run.first, run.count);
            let span = a.centre.distance(b.centre);
            let share = relief
                .share(run.trunk, a.radius, a.centre.y)
                .max(relief.share(run.trunk, b.radius, b.centre.y));
            let pieces = (span / relief.step(share)).ceil().max(1.0) as usize;
            for j in 0..pieces {
                let t = j as f64 / pieces as f64;
                let pt = Curve::hermite_point(a, b, t);
                let sl = sa + (sb - sa) * t;
                let share = relief.share(run.trunk, pt.radius, pt.centre.y);
                ring_pts.push((pt, sl, relief.sides(share, pt.radius)));
            }
        }
        let glast = first + count - 1;
        let last_pt = curve.points[glast];
        let last_sl = curve.run_slope_at(glast, run.first, run.count);
        let last_share = relief.share(run.trunk, last_pt.radius, last_pt.centre.y);
        ring_pts.push((last_pt, last_sl, relief.sides(last_share, last_pt.radius)));

        let mut prev_start = 0u32;
        let mut prev_sides = 0u32;
        let mut first_start = 0u32;
        let mut first_sides = 0u32;
        for (ri, (pt, sl, sides)) in ring_pts.iter().enumerate() {
            let sides = *sides;
            let ring_start = (positions.len() / 3) as u32;
            if ri == 0 {
                first_start = ring_start;
                first_sides = sides;
            }
            let sky_f = pt.sky_visibility.clamp(0.0, 1.0);
            for k in 0..sides {
                let angle = std::f64::consts::TAU * f64::from(k) / f64::from(sides);
                let (mut pos, base_nrm, chart, valley, parent_contact) =
                    curve.eval_relief_vertex(run_idx, pt, angle, *sl);
                let r_eff = chart[2] as f32;
                let along = chart[0] as f32;
                let coord_angle = chart[1] as f32;
                let mut lift = relief.lift([along, coord_angle, r_eff], run.trunk, pos.y, 0.0);
                if let Some((p_chart, p_share)) = parent_contact {
                    let parent =
                        relief.lift(p_chart, run.trunk, pos.y, bark_skirt_proud_cpu(p_share));
                    lift = f64::from(bark_skirt_lift_cpu(lift as f32, parent as f32, p_share));
                }
                let above = pos.y >= 0.0 && !run.root;
                pos = pos + base_nrm * lift;
                if above {
                    pos.y = pos.y.max(0.0);
                }
                positions.extend_from_slice(&[pos.x as f32, pos.y as f32, pos.z as f32]);
                normals.extend_from_slice(&[
                    base_nrm.x as f32,
                    base_nrm.y as f32,
                    base_nrm.z as f32,
                ]);
                coords.extend_from_slice(&[along, coord_angle]);
                run_ids.push(run_idx as u32);
                limb_ids.push(lid);
                sky_vis.push(sky_f);
                radii.push(r_eff);
                valleys.push(valley);
                if let Some((p_chart, p_share)) = parent_contact {
                    parent_contacts
                        .extend_from_slice(&[p_chart[0], p_chart[1], p_chart[2], p_share]);
                } else {
                    parent_contacts.extend_from_slice(&[0.0; 4]);
                }
            }
            if ri > 0 {
                zipper_rings(&mut indices, prev_start, prev_sides, ring_start, sides);
            }
            prev_start = ring_start;
            prev_sides = sides;
        }
        // Start & end caps matching `tessellate.rs::cap`.
        let push_cap = |pt: &CurvePoint,
                        ring_start: u32,
                        sides: u32,
                        away: f64,
                        positions: &mut Vec<f32>,
                        normals: &mut Vec<f32>,
                        coords: &mut Vec<f32>,
                        run_ids: &mut Vec<u32>,
                        limb_ids: &mut Vec<u32>,
                        sky_vis: &mut Vec<f32>,
                        radii: &mut Vec<f32>,
                        valleys: &mut Vec<f32>,
                        parent_contacts: &mut Vec<f32>,
                        indices: &mut Vec<u32>| {
            let centre_idx = (positions.len() / 3) as u32;
            let tg = Curve::tangent_of(pt) * away;
            positions.extend_from_slice(&[
                pt.centre.x as f32,
                pt.centre.y as f32,
                pt.centre.z as f32,
            ]);
            normals.extend_from_slice(&[tg.x as f32, tg.y as f32, tg.z as f32]);
            coords.extend_from_slice(&[pt.along as f32, 0.0]);
            run_ids.push(run_idx as u32);
            limb_ids.push(lid);
            sky_vis.push(pt.sky_visibility.clamp(0.0, 1.0));
            radii.push(pt.radius as f32);
            valleys.push(0.0);
            parent_contacts.extend_from_slice(&[0.0; 4]);
            for k in 0..sides {
                indices.extend_from_slice(&[
                    centre_idx,
                    ring_start + k,
                    ring_start + (k + 1) % sides,
                ]);
            }
        };
        if let Some((pt0, _, _)) = ring_pts.first() {
            push_cap(
                pt0,
                first_start,
                first_sides,
                -1.0,
                &mut positions,
                &mut normals,
                &mut coords,
                &mut run_ids,
                &mut limb_ids,
                &mut sky_vis,
                &mut radii,
                &mut valleys,
                &mut parent_contacts,
                &mut indices,
            );
        }
        if let Some((ptn, _, _)) = ring_pts.last() {
            push_cap(
                ptn,
                prev_start,
                prev_sides,
                1.0,
                &mut positions,
                &mut normals,
                &mut coords,
                &mut run_ids,
                &mut limb_ids,
                &mut sky_vis,
                &mut radii,
                &mut valleys,
                &mut parent_contacts,
                &mut indices,
            );
        }
    }

    Some(finalize_wood_buffers(
        positions,
        normals,
        coords,
        run_ids,
        limb_ids,
        sky_vis,
        Some(radii),
        Some(valleys),
        Some(parent_contacts),
        indices,
        curve,
        along_max,
        mat,
        growth,
        place,
        &|run, radius, y| {
            let run = run as usize;
            if qualifying[run] {
                relief.share(curve.runs[run].trunk, radius, y)
            } else {
                0.0
            }
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Half peeling bark leaves half its relief to the material's ray. The two
    /// halves are of one depth, or the mesh and its shading would disagree.
    #[test]
    fn peeling_bark_takes_less_of_the_relief_and_no_less_deep() {
        let at = |peel_curl: f64| {
            let mat = MaterialParams {
                furrow_strength: 0.38,
                mature_furrow_strength: 0.38,
                ridge_scale: 0.032,
                depth_strength: 1.0,
                peel_curl,
                ..MaterialParams::default()
            };
            let relief = Relief::new(&mat, &BarkBakeInputs::from_material(&mat), [0.0; 2])
                .expect("furrowed");
            let chart = [1.0, 0.0, 0.2];
            // What a unit of height adds, whatever the atlas reads there.
            let taken = relief.lift(chart, true, 1.0, 1.0) - relief.lift(chart, true, 1.0, 0.0);
            let share = relief.share(true, 0.2, 1.0);
            (share, taken / share)
        };
        let (whole, depth) = at(0.0);
        let (half, same) = at(0.215);
        assert!((whole - 1.0).abs() < 1e-3, "{whole}");
        assert!((half - 0.5).abs() < 1e-3, "{half}");
        assert!(
            (depth - same).abs() < 1e-6 && depth > 0.01,
            "{depth} {same}"
        );
    }
}
