//! Flat GPU forest descriptor tables (`ForestTreeGpu`, `ForestMaterialGpu`)
//! and growing storage buffers (`ForestGpuTable`), paired with lightweight
//! 1-cantilever per-tree far wind (`FarWindState`).

mod blossoms;
mod wind;
pub(crate) use blossoms::BlossomRow;
pub(crate) use wind::{step_far_wind, FarWindState};

use std::collections::HashMap;

use bytemuck::{Pod, Zeroable};
use telperion_core::{
    foliage::Reference, material::MaterialParams, supernatural::Reflection, surface::Bounds,
};
use telperion_materials::BarkBakeInputs;

use crate::{
    buffer::{Owned, Region},
    device::{Gpu, RenderError, Result},
    forest::TreePlacement,
    scene::BandShares,
};

/// Per-tree descriptor read by batched forest shaders (`240` bytes, 16-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct ForestTreeGpu {
    /// World origin and screen-door fade (`0` steady, `>0` Mid crossfade out, `<0` spawn fade in).
    pub pos_yaw: [f32; 4],
    /// Rotation, material index, and height: `(sin_yaw, cos_yaw, material_id, height)`.
    pub sin_cos_mat_h: [f32; 4],
    /// Leaf quantization box min and the crown's `Instances::overlap`: `(min.x, min.y, min.z, overlap)`.
    pub box_min_overlap: [f32; 4],
    /// Leaf quantization box extent and active prefix share: `(ext.x, ext.y, ext.z, prefix)`.
    pub box_ext_prefix: [f32; 4],
    /// Tree-local crown AABB min and validity flag: `(min.x, min.y, min.z, valid)`.
    pub crown_min_valid: [f32; 4],
    /// Tree-local crown AABB max and deterministic phase: `(max.x, max.y, max.z, phase)`.
    pub crown_max_phase: [f32; 4],
    /// 1-cantilever local trunk sway state: `(bend_x, bend_z, bark, inv_height)`,
    /// `bark` where the tree's bark starts on its species' map (`chart.wgsl`, `bark_place`).
    pub wind_sway: [f32; 4],
    /// Cambial fluting cross-section shape: `(cambial_fluting, spiral_grain, furrow_depth, inv_curve_height)`.
    pub curve_shape: [f32; 4],
    /// Shared hierarchical wind & detail glide: `(limb_base, limb_count, wind_blend, detail_blend)`.
    pub wind_meta: [f32; 4],
    /// Shadow-map metadata: how much of the wood overlay it casts, the base
    /// page's leaves, and how many of them the wide and the near map draw.
    pub shadow_meta: [f32; 4],
    /// A felled tree's hinge in its own frame: `(axis.x, axis.z, tilt, cut)`.
    /// All zero while it stands; a negative tilt leaves only the stump
    /// (`forest_fell.wgsl`).
    pub fell: [f32; 4],
    /// Original Mid quantization box. The w lanes hold the size multipliers
    /// of the resident and refined crowns, including their shadow samples.
    pub base_min_scale: [f32; 4],
    pub base_ext_scale: [f32; 4],
    /// Local bark-relief gating: `(young_furrow*papery, mature_furrow*papery, mature_radius, mature_span)`.
    pub bark_relief_a: [f32; 4],
    /// Local bark-relief gating: `(upper_bark_height, upper_bark_span, papery_gate, ridge_scale)`.
    pub bark_relief_b: [f32; 4],
}

impl ForestTreeGpu {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        placement: TreePlacement,
        material_id: u32,
        local_bounds: Bounds,
        leaf_reference: Reference,
        leaf_overlap: f32,
        crown: Option<Bounds>,
        volumetric_sky: bool,
        phase: f32,
        curve_shape: [f32; 4],
    ) -> Self {
        let (sin_y, cos_y) = placement.yaw_rad.sin_cos();
        let height = (local_bounds.max.y - local_bounds.min.y).max(0.5) as f32;
        let (crown_min_valid, crown_max_phase) = match crown {
            Some(c) => (
                [
                    c.min.x as f32,
                    c.min.y as f32,
                    c.min.z as f32,
                    if volumetric_sky { 3.0 } else { 1.0 },
                ],
                [c.max.x as f32, c.max.y as f32, c.max.z as f32, phase],
            ),
            None => (
                [0.0, 0.0, 0.0, if volumetric_sky { 2.0 } else { 0.0 }],
                [0.0, 0.0, 0.0, phase],
            ),
        };
        Self {
            pos_yaw: [
                placement.position.x as f32,
                placement.position.y as f32,
                placement.position.z as f32,
                0.0,
            ],
            sin_cos_mat_h: [sin_y as f32, cos_y as f32, material_id as f32, height],
            box_min_overlap: [
                leaf_reference.min.x as f32,
                leaf_reference.min.y as f32,
                leaf_reference.min.z as f32,
                leaf_overlap,
            ],
            box_ext_prefix: [
                leaf_reference.extent.x as f32,
                leaf_reference.extent.y as f32,
                leaf_reference.extent.z as f32,
                1.0,
            ],
            crown_min_valid,
            crown_max_phase,
            wind_sway: [0.0, 0.0, 0.0, 1.0 / height],
            curve_shape,
            wind_meta: [0.0; 4],
            shadow_meta: [0.0, 1.0, 0.0, 0.0],
            fell: [0.0; 4],
            base_min_scale: [
                leaf_reference.min.x as f32,
                leaf_reference.min.y as f32,
                leaf_reference.min.z as f32,
                1.,
            ],
            base_ext_scale: [
                leaf_reference.extent.x as f32,
                leaf_reference.extent.y as f32,
                leaf_reference.extent.z as f32,
                0.,
            ],
            bark_relief_a: [0.0; 4],
            bark_relief_b: [0.0, 0.0, 1.0, 0.0],
        }
    }

    pub(crate) fn set_bark_relief(&mut self, m: &MaterialParams) {
        let smoothstep = |e0: f64, e1: f64, x: f64| -> f64 {
            let t = ((x - e0) / (e1 - e0).max(1e-6)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let eff_lenticel = m.lenticel_strength
            * smoothstep(0.0, 0.001, m.lenticel_length)
            * smoothstep(0.0, 1.0, m.lenticel_density);
        let papery = (eff_lenticel + m.peel_curl).clamp(0.0, 1.0);
        let papery_gate = 1.0 - smoothstep(0.08, 0.35, papery);
        let yf = (m.furrow_strength * papery_gate) as f32;
        let mf = (m.mature_furrow_strength * papery_gate) as f32;
        if m.ridge_scale > 0.004 && (yf > 0.14 || mf > 0.14) {
            self.bark_relief_a = [yf, mf, m.mature_radius as f32, m.mature_span as f32];
            self.bark_relief_b = [
                m.upper_bark_height as f32,
                m.upper_bark_span as f32,
                papery_gate as f32,
                m.ridge_scale as f32,
            ];
        } else {
            self.bark_relief_a = [0.0; 4];
            self.bark_relief_b = [0.0, 0.0, papery_gate as f32, 0.0];
        }
    }
}

/// Deduplicated material row read by batched forest shaders (`528` bytes, 16-byte aligned).
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct ForestMaterialGpu {
    pub bark: [f32; 4],
    pub bark_extra: [f32; 4],
    pub bark_shoot: [f32; 4],
    pub bark_mature: [f32; 4],
    pub bark_detail: [f32; 4],
    pub leaf_front: [f32; 4],
    pub leaf_back: [f32; 4],
    pub transmission: [f32; 4],
    pub leaf_variation: [f32; 4],
    pub leaf_detail: [f32; 4],
    pub leaf_colour_detail: [f32; 4],
    pub margin: [f32; 4],
    pub canopy: [f32; 4],
    pub crown_shade: [f32; 4],
    pub leaf_dead: [f32; 4],
    pub leaf_reflection: [f32; 4],
    pub bark_profile: [f32; 4],
    pub bark_grain: [f32; 4],
    pub lichen: [f32; 4],
    pub leaf_pose: [f32; 4],
    pub bark_tint: [f32; 4],
    /// Height-graded bark maturation: `(upper_bark_height, upper_bark_span, form variation, chroma variation)`.
    pub bark_height: [f32; 4],
    pub phenology: [f32; 4],
    /// Bark and leaf atlas indices, then four UNORM16 lenticel parameters
    /// over their supported ranges (density, length, strength, tint).
    pub atlas_layers: [u32; 4],
    pub shedding: [[f32; 4]; 4],
    pub inner_bark: [f32; 4],
    /// What the outer bark is made of: `(the long fibres that tear, reserved, reserved, reserved)`.
    pub bark_tissue: [f32; 4],
    /// The colours a cut shows, `telperion_materials::cut::look`'s first rows:
    /// sapwood, heartwood, and the bast with the bark's share of the radius.
    pub cut: [[f32; 4]; 3],
}

impl ForestMaterialGpu {
    pub(crate) fn from_params(
        m: &MaterialParams,
        bark_seed: u32,
        r: &Reflection,
        band_shares: &BandShares,
        section_roundness: f64,
        colouring: f64,
    ) -> Self {
        let v4 = |a: f64, b: f64, c: f64, d: f64| [a as f32, b as f32, c as f32, d as f32];
        let pair = |x: f64, y: f64| {
            let encode = |v: f64| (65535. * v.clamp(0., 1.)).round() as u32;
            encode(x) | (encode(y) << 16)
        };
        Self {
            atlas_layers: [
                0,
                0,
                pair(m.lenticel_density / 400., m.lenticel_length * 2.),
                pair(m.lenticel_strength, 0.5 + 0.5 * m.lenticel_tint),
            ],
            shedding: telperion_materials::inputs::peel_inputs(m, bark_seed),
            inner_bark: v4(
                m.inner_bark_red,
                m.inner_bark_green,
                m.inner_bark_blue,
                m.inner_bark_exposure,
            ),
            bark_tissue: [
                BarkBakeInputs::from_material(m).long_fibres(),
                0.0,
                0.0,
                0.0,
            ],
            cut: {
                let look = telperion_materials::cut::look(m);
                std::array::from_fn(|row| std::array::from_fn(|k| look[4 * row + k]))
            },
            bark: v4(m.bark_red, m.bark_green, m.bark_blue, m.bark_roughness),
            bark_extra: v4(
                m.bark_reflectance,
                m.sky_occlusion_strength,
                m.bark_mottle_strength,
                m.depth_strength,
            ),
            bark_shoot: v4(m.shoot_red, m.shoot_green, m.shoot_blue, m.shoot_radius),
            bark_mature: v4(m.mature_red, m.mature_green, m.mature_blue, m.mature_radius),
            bark_detail: v4(
                m.mature_span,
                m.cavity_strength,
                m.bark_mottle_scale,
                m.furrow_strength,
            ),
            leaf_front: v4(
                m.leaf_front_red,
                m.leaf_front_green,
                m.leaf_front_blue,
                m.interior_darkening,
            ),
            leaf_back: v4(
                m.leaf_back_red,
                m.leaf_back_green,
                m.leaf_back_blue,
                section_roundness,
            ),
            transmission: v4(
                m.transmission_red,
                m.transmission_green,
                m.transmission_blue,
                m.transmission_strength,
            ),
            leaf_variation: v4(
                m.hue_range_low,
                m.hue_range_high,
                m.brightness_range_low,
                m.brightness_range_high,
            ),
            leaf_detail: v4(
                m.thickness,
                m.cuticle_gloss,
                m.leaf_reflectance,
                m.leaf_back_pubescence, // Mottle scale is already baked into the atlas.
            ),
            leaf_colour_detail: [
                m.blade_mottle_strength as f32,
                band_shares.at(m.margin_width),
                r.margin as f32,
                r.roughness as f32,
            ],
            margin: v4(m.margin_red, m.margin_green, m.margin_blue, m.margin_width),
            canopy: v4(
                m.canopy_normal,
                m.light_wrap,
                m.diffuse_transmission,
                m.leaf_sheen,
            ),
            crown_shade: v4(
                m.crown_shade,
                m.lobe_shade,
                m.bark_moss,
                m.weathering_strength,
            ),
            phenology: [0.; 4],
            leaf_dead: v4(
                m.leaf_dead_red,
                m.leaf_dead_green,
                m.leaf_dead_blue,
                colouring,
            ),
            leaf_reflection: v4(r.back_tint[0], r.back_tint[1], r.back_tint[2], r.back),
            bark_profile: v4(
                m.ridge_scale,
                m.plate_scale,
                m.mature_furrow_strength,
                m.roughness_detail,
            ),
            bark_grain: v4(
                m.bark_grain_scale,
                m.bark_grain_strength,
                m.lichen_scale,
                m.lichen_coverage,
            ),
            lichen: v4(
                m.lichen_red,
                m.lichen_green,
                m.lichen_blue,
                m.lichen_strength,
            ),
            leaf_pose: [0.; 4],
            // Signed contrast across one ridge, applied about the bark's mean.
            bark_tint: v4(
                m.crest_red * m.crest_strength - m.fissure_red * m.fissure_strength,
                m.crest_green * m.crest_strength - m.fissure_green * m.fissure_strength,
                m.crest_blue * m.crest_strength - m.fissure_blue * m.fissure_strength,
                m.directional_occlusion,
            ),
            bark_height: v4(
                m.upper_bark_height,
                m.upper_bark_span,
                m.leaf_form_variation,
                m.leaf_chroma_variation,
            ),
        }
    }
}

/// Manages growing GPU storage buffers for `ForestTreeGpu` and `ForestMaterialGpu`.
pub(crate) struct ForestGpuTable {
    pub(super) woodland: bool,
    /// No leaf in this frame can move away from its rest position.
    pub(super) still_air: bool,
    trees: Vec<ForestTreeGpu>,
    blossoms: blossoms::Blossoms,
    materials: Vec<ForestMaterialGpu>,
    material_map: HashMap<[u8; size_of::<ForestMaterialGpu>()], u32>,
    trees_buf: Option<Owned>,
    materials_buf: Option<Owned>,
    trees_dirty: bool,
    exfoliating: usize,
    pubescent: usize,
    materials_dirty: bool,
    trees_gen: u64,
    materials_gen: u64,
    max_storage_bytes: u64,
}

impl ForestGpuTable {
    pub(crate) fn new(limits: &wgpu::Limits) -> Self {
        let max_storage_bytes = limits
            .max_buffer_size
            .min(limits.max_storage_buffer_binding_size)
            & !3;
        Self {
            still_air: false,
            woodland: false,
            trees: Vec::new(),
            blossoms: Default::default(),
            materials: Vec::new(),
            material_map: HashMap::new(),
            trees_buf: None,
            materials_buf: None,
            trees_dirty: true,
            exfoliating: 0,
            pubescent: 0,
            materials_dirty: true,
            trees_gen: 0,
            materials_gen: 0,
            max_storage_bytes,
        }
    }

    pub(crate) fn intern_material(&mut self, mat: ForestMaterialGpu) -> Result<u32> {
        let key: [u8; size_of::<ForestMaterialGpu>()] = bytemuck::cast(mat);
        if let Some(&id) = self.material_map.get(&key) {
            return Ok(id);
        }
        let next_bytes = ((self.materials.len() + 1) as u64)
            .saturating_mul(size_of::<ForestMaterialGpu>() as u64);
        let limit = self
            .max_storage_bytes
            .min(u64::from(u32::MAX).saturating_mul(size_of::<ForestMaterialGpu>() as u64));
        if self.materials.len() >= u32::MAX as usize || next_bytes > self.max_storage_bytes {
            return Err(RenderError::Oversize {
                buffer: "forest materials",
                bytes: next_bytes,
                limit,
            });
        }
        let id = self.materials.len() as u32;
        self.materials.push(mat);
        self.material_map.insert(key, id);
        self.materials_dirty = true;
        Ok(id)
    }

    // Interned materials outlive streamed tree replacements. Count live references only.
    fn felt(&self, tree: &ForestTreeGpu) -> usize {
        self.materials
            .get(tree.sin_cos_mat_h[2] as usize)
            .is_some_and(|m| m.leaf_detail[3] > 0.) as usize
    }

    pub(crate) fn pubescent(&self) -> bool {
        self.pubescent != 0
    }

    fn peeling(&self, tree: &ForestTreeGpu) -> usize {
        self.materials
            .get(tree.sin_cos_mat_h[2] as usize)
            .is_some_and(|m| m.shedding[1][3] > 0.0) as usize
    }

    pub(crate) fn exfoliating(&self) -> bool {
        self.exfoliating != 0
    }

    pub(crate) fn set_tree(&mut self, id: u32, tree: ForestTreeGpu) -> Result<()> {
        if let Some(old) = self.trees.get(id as usize) {
            self.pubescent = self.pubescent - self.felt(old) + self.felt(&tree);
            self.exfoliating = self.exfoliating - self.peeling(old) + self.peeling(&tree);
            self.trees_mut()[id as usize] = tree;
        } else {
            debug_assert_eq!(id as usize, self.trees.len());
            self.push_tree(tree)?;
        }
        Ok(())
    }

    fn room_for(&self, rows: usize) -> Result<()> {
        let bytes = (rows as u64).saturating_mul(size_of::<ForestTreeGpu>() as u64);
        let limit = self
            .max_storage_bytes
            .min(u64::from(u32::MAX).saturating_mul(size_of::<ForestTreeGpu>() as u64));
        if rows > u32::MAX as usize || bytes > self.max_storage_bytes {
            return Err(RenderError::Oversize {
                buffer: "forest trees",
                bytes,
                limit,
            });
        }
        Ok(())
    }

    /// Holds a row for a blossom of tree `row.tree` and returns its place
    /// among them (`blossom_id`).
    pub(crate) fn hold_blossom(&mut self, row: BlossomRow) -> Result<u32> {
        // Its tree may be the next to come.
        let trees = self.trees.len().max(row.tree as usize + 1);
        self.room_for(trees + self.blossoms.with_one_more())?;
        self.trees_dirty = true;
        Ok(self.blossoms.hold(row))
    }

    pub(crate) fn free_blossom(&mut self, place: u32) {
        self.trees_dirty = true;
        self.blossoms.free(place);
    }

    /// How many of it the wide and the near shadow map draw.
    pub(crate) fn set_blossom_casters(&mut self, place: u32, casters: [f32; 2]) {
        let Some(row) = self.blossoms.get_mut(place) else {
            return;
        };
        self.trees_dirty |= row.casters != casters;
        row.casters = casters;
    }

    pub(crate) fn blossom_casters(&self, place: u32) -> [f32; 2] {
        self.blossoms.get(place).map_or([0.0; 2], |row| row.casters)
    }

    /// The row the shaders read the blossom at `place` by.
    pub(crate) fn blossom_id(&self, place: u32) -> u32 {
        self.trees.len() as u32 + place
    }

    /// How many rows the shaders can read.
    pub(crate) fn rows(&self) -> usize {
        self.trees.len() + self.blossoms.len()
    }

    pub(crate) fn push_tree(&mut self, tree: ForestTreeGpu) -> Result<u32> {
        self.room_for(self.trees.len() + 1 + self.blossoms.len())?;
        let id = self.trees.len() as u32;
        self.pubescent += self.felt(&tree);
        self.exfoliating += self.peeling(&tree);
        self.trees.push(tree);
        self.trees_dirty = true;
        Ok(id)
    }

    pub(crate) fn trees(&self) -> &[ForestTreeGpu] {
        &self.trees
    }

    pub(crate) fn trees_mut(&mut self) -> &mut [ForestTreeGpu] {
        self.trees_dirty = true;
        &mut self.trees
    }

    #[cfg(test)]
    pub(crate) fn materials(&self) -> &[ForestMaterialGpu] {
        &self.materials
    }

    pub(crate) fn sync(&mut self, gpu: &Gpu) {
        if self.trees_dirty || self.trees_buf.is_none() {
            let dummy = [ForestTreeGpu::zeroed()];
            let borne;
            let slice = if self.trees.is_empty() {
                &dummy[..]
            } else if self.rows() == self.trees.len() {
                &self.trees[..]
            } else {
                borne = self.blossoms.behind(&self.trees);
                &borne[..]
            };
            if upload_table(
                gpu,
                &mut self.trees_buf,
                "forest trees",
                bytemuck::cast_slice(slice),
                self.max_storage_bytes,
            ) {
                self.trees_gen = self.trees_gen.wrapping_add(1);
            }
            self.trees_dirty = false;
        }
        if self.materials_dirty || self.materials_buf.is_none() {
            let dummy = [ForestMaterialGpu::zeroed()];
            let slice = if self.materials.is_empty() {
                &dummy[..]
            } else {
                &self.materials[..]
            };
            if upload_table(
                gpu,
                &mut self.materials_buf,
                "forest materials",
                bytemuck::cast_slice(slice),
                self.max_storage_bytes,
            ) {
                self.materials_gen = self.materials_gen.wrapping_add(1);
            }
            self.materials_dirty = false;
        }
    }

    pub(crate) fn trees_buffer(&self) -> Option<&wgpu::Buffer> {
        self.trees_buf.as_deref()
    }

    pub(crate) fn materials_buffer(&self) -> Option<&wgpu::Buffer> {
        self.materials_buf.as_deref()
    }

    pub(crate) fn generations(&self) -> (u64, u64) {
        (self.trees_gen, self.materials_gen)
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.trees_buf.as_ref().map_or(0, |b| b.size())
            + self.materials_buf.as_ref().map_or(0, |b| b.size())
    }

    pub(crate) fn clear(&mut self) {
        self.exfoliating = 0;
        self.pubescent = 0;
        self.trees.clear();
        self.blossoms.clear();
        self.materials.clear();
        self.material_map.clear();
        self.trees_dirty = true;
        self.materials_dirty = true;
    }
}

fn upload_table(
    gpu: &Gpu,
    slot: &mut Option<Owned>,
    label: &'static str,
    bytes: &[u8],
    hard_limit: u64,
) -> bool {
    let needed = (bytes.len() as u64).max(16).div_ceil(4) * 4;
    if let Some(buf) = slot.as_ref() {
        if needed <= buf.size() {
            gpu.queue.write_buffer(buf, 0, bytes);
            return false;
        }
    }
    let aligned_limit = hard_limit & !3;
    let alloc = Region::capacity_for(needed).min(aligned_limit).max(needed);
    let buf = Owned::create(
        gpu,
        &wgpu::BufferDescriptor {
            label: Some(label),
            size: alloc,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        },
    );
    gpu.queue.write_buffer(&buf, 0, bytes);
    *slot = Some(buf);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forest_surface_rows_match_all_shader_layouts() {
        let params = MaterialParams {
            ridge_scale: 0.04,
            plate_scale: 0.09,
            mature_furrow_strength: 0.7,
            roughness_detail: 0.2,
            bark_grain_scale: 0.003,
            bark_grain_strength: 0.35,
            lichen_scale: 0.05,
            lichen_coverage: 0.4,
            lichen_red: 0.3,
            lichen_green: 0.5,
            lichen_blue: 0.2,
            lichen_strength: 0.8,
            vein_scale: 7.0,
            vein_contrast: 0.6,
            leaf_back_pubescence: 0.7,
            blade_grain_scale: 80.0,
            blade_grain_strength: 0.3,
            crest_red: 0.2,
            crest_green: 0.1,
            crest_blue: 0.0,
            crest_strength: 0.5,
            fissure_red: -0.1,
            fissure_green: 0.0,
            fissure_blue: 0.2,
            fissure_strength: 0.25,
            directional_occlusion: 0.6,
            depth_strength: 0.25,
            upper_bark_height: 3.5,
            upper_bark_span: 2.0,
            bark_fibre: 0.9,
            peel_curl: 0.04,
            ..MaterialParams::default()
        };
        // Half a papery skin: half of the fibres tear, as in the map.
        let fibres = BarkBakeInputs::from_material(&params).long_fibres();
        assert!((fibres - 0.45).abs() < 1e-3, "{fibres}");
        let row = ForestMaterialGpu::from_params(
            &params,
            1,
            &Reflection::NONE,
            &BandShares::default(),
            0.0,
            1.0,
        );
        assert_eq!(row.bark_extra[3], 0.25);
        assert_eq!(row.bark_tissue[0], fibres);
        assert_eq!(row.bark_profile, [0.04, 0.09, 0.7, 0.2]);
        assert_eq!(row.bark_grain, [0.003, 0.35, 0.05, 0.4]);
        assert_eq!(row.lichen, [0.3, 0.5, 0.2, 0.8]);
        assert_eq!(row.leaf_detail[3], 0.7);
        assert_eq!(row.leaf_pose, [0.0; 4]);
        assert_eq!(row.bark_tint, [0.125, 0.05, -0.05, 0.6]);
        assert_eq!(row.bark_height, [3.5, 2.0, 0.0, 0.0]);
        let dormant = ForestMaterialGpu::from_params(
            &MaterialParams::default(),
            1,
            &Reflection::NONE,
            &BandShares::default(),
            0.0,
            1.0,
        );
        assert_eq!(dormant.bark_height, [0.0, 0.0, 0.0, 0.0]);
        for (shader, name) in [
            (crate::shaders::forest_wood(), "ForestMaterialGpu"),
            (crate::shaders::forest_foliage(), "ForestMaterialGpu"),
            (crate::shaders::forest_shadow(), "CasterMaterial"),
        ] {
            let module = naga::front::wgsl::parse_str(&shader).unwrap();
            let (_, ty) = module
                .types
                .iter()
                .find(|(_, ty)| ty.name.as_deref() == Some(name))
                .unwrap();
            let naga::TypeInner::Struct { members, span } = &ty.inner else {
                panic!()
            };
            assert_eq!(*span as usize, size_of::<ForestMaterialGpu>(), "{name}");
            macro_rules! matches_offset {
                ($field:ident) => {
                    assert!(members
                        .iter()
                        .any(|m| m.name.as_deref() == Some(stringify!($field))
                            && m.offset as usize
                                == std::mem::offset_of!(ForestMaterialGpu, $field)));
                };
            }
            matches_offset!(shedding);
            matches_offset!(cut);
            if name == "CasterMaterial" {
                let layers = members
                    .iter()
                    .find(|m| m.name.as_deref() == Some("layers"))
                    .unwrap();
                assert_eq!(
                    layers.offset as usize,
                    std::mem::offset_of!(ForestMaterialGpu, atlas_layers)
                );
                continue;
            }
            matches_offset!(bark_profile);
            matches_offset!(bark_grain);
            matches_offset!(lichen);
            matches_offset!(leaf_pose);
            matches_offset!(bark_tint);
            matches_offset!(bark_height);
            matches_offset!(bark_tissue);
            matches_offset!(atlas_layers);
        }
    }

    #[test]
    fn gpu_table_structs_are_16_byte_aligned_and_deduplicate_materials() {
        assert_eq!(size_of::<ForestTreeGpu>() % 16, 0);
        assert_eq!(size_of::<ForestMaterialGpu>() % 16, 0);
        assert_eq!(size_of::<ForestTreeGpu>(), 240);
        assert_eq!(size_of::<ForestMaterialGpu>(), 528);

        let limits = wgpu::Limits::default();
        let mut table = ForestGpuTable::new(&limits);
        let m1 = ForestMaterialGpu::from_params(
            &MaterialParams::default(),
            1,
            &Reflection::NONE,
            &BandShares::default(),
            0.0,
            1.0,
        );
        let mp2 = MaterialParams {
            bark_red: 0.42,
            ..MaterialParams::default()
        };
        let m2 = ForestMaterialGpu::from_params(
            &mp2,
            1,
            &Reflection::NONE,
            &BandShares::default(),
            0.0,
            1.0,
        );
        assert_eq!(table.intern_material(m1).unwrap(), 0);
        assert_eq!(table.intern_material(m1).unwrap(), 0);
        assert_eq!(table.intern_material(m2).unwrap(), 1);
        assert_eq!(table.materials().len(), 2);

        // Hardware storage binding limit returns RenderError::Oversize cleanly without panicking.
        let tiny = wgpu::Limits {
            max_buffer_size: 512,
            max_storage_buffer_binding_size: 480,
            ..wgpu::Limits::default()
        };
        let mut bounded = ForestGpuTable::new(&tiny);
        assert_eq!(bounded.push_tree(ForestTreeGpu::zeroed()).unwrap(), 0);
        assert_eq!(bounded.push_tree(ForestTreeGpu::zeroed()).unwrap(), 1);
        let err = bounded
            .push_tree(ForestTreeGpu::zeroed())
            .expect_err("3rd tree (720 B) exceeds 480 B storage binding limit");
        assert!(matches!(
            err,
            RenderError::Oversize {
                buffer: "forest trees",
                bytes: 720,
                limit: 480,
            }
        ));
    }
}
