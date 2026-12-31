//! Compact per-tree forest record referencing shared `WoodArena`, `FoliageArena`,
//! `ForestGpuTable`, and lazy `HeroSource` recipes, plus Hero-slot uniform and
//! hierarchical wind helpers.
mod blossom;
#[cfg(test)]
pub(crate) use blossom::blossoms;
mod mid;
mod packed;
mod shade;
mod widths;
pub(crate) use blossom::{PackedBlossom, Part, MOST_BLOSSOMS};
pub(crate) use packed::{Crowns, Dressing, PackedTree};
pub(crate) use widths::GroupWidths;

use telperion_core::{
    material::MaterialParams, mesh::TreeMesh, supernatural::Reflection, surface::Bounds, Family,
};

use crate::{
    device::{Gpu, RenderError, Result},
    forest::{
        arena::{FoliageArena, FoliageSpan, WoodArena, WoodSpan},
        contact::local_contacts,
        curve_arena::{trunk_line, trunk_top, CurveSpan, ForestCurveArena},
        gpu_table::{BlossomRow, FarWindState, ForestGpuTable, ForestMaterialGpu, ForestTreeGpu},
        hero_pool::{HeroSlot, HeroSource},
        ForestTier, TreePlacement,
    },
    material_atlas::Anatomy,
    scene::{BandShares, FrameInput, SceneRow},
    shadow::Light,
    view::View,
    wind::{Contact, Drive},
    Camera,
};

/// Horizontal wind convection speed (m/s) for inter-tree gust phase lag.
const GUST_WAVE_SPEED: f64 = 8.0;
/// Smooth leaf-emergence rank band coefficient matching `LEAF_EMERGE_BAND_COEFF`
/// in `shaders/leaf.wgsl` for forest Hero crowns (standalone `Renderer` keeps `0`).
pub(crate) const HERO_EMERGE_BAND_COEFF: f32 = 0.45;

/// Maximum per-frame step for easing Hero wind from `FarWindState` into full
/// hierarchical `WindSolver` after the Bayer crossfade completes.
pub(crate) const HERO_WIND_BLEND_RATE: f32 = 0.02;

/// Maximum per-frame step for easing Hero wind back onto `FarWindState` before
/// a retiring Hero begins its Bayer crossfade back to `Mid`.
pub(crate) const HERO_WIND_RETIRE_RATE: f32 = 0.06;
/// Shadow-map width at which the view needs a second, snapped cascade.
pub(crate) const WIDE_SHADOW_TEXEL_M: f64 = 0.02;

/// Active candidate count and continuous clamped prefix share for any
/// `FoliageSpan` (base or detail) at `target_prefix`, keeping a floor of at
/// least `resident_count.min(24)` so distant trees never vanish.
pub(crate) fn active_foliage_count_for(span: FoliageSpan, target_prefix: f32) -> (u32, f32) {
    let total = span.total_count.max(1) as f32;
    let floor = span.resident_count.min(24).max(1);
    let floor_share = (floor as f32 / total).clamp(1e-4, 1.0);
    let resident_share = (span.resident_count as f32 / total).clamp(floor_share, 1.0);
    let share = target_prefix.clamp(floor_share, resident_share);
    let count = ((total * share).ceil() as u32).clamp(floor, span.resident_count);
    (count, share)
}

/// The petals, the fruit or the scales of a tree in the shared stores.
#[derive(Clone, Copy)]
pub(crate) struct ForestBlossom {
    pub(crate) part: Part,
    pub(crate) span: FoliageSpan,
    pub(crate) reference: telperion_core::foliage::Reference,
    /// Its row's place among the blossoms' (`ForestGpuTable::blossom_id`).
    pub(crate) row: u32,
}

impl ForestBlossom {
    /// Places what tree `tree_id` bears. A refusal leaves nothing behind.
    fn place_all(
        tree_id: u32,
        packed: &[PackedBlossom],
        material: impl Fn() -> ForestMaterialGpu,
        arenas: &mut Arenas<'_>,
    ) -> Result<Vec<Self>> {
        let mut placed = Vec::with_capacity(packed.len());
        for blossom in packed {
            match Self::place(tree_id, blossom, material(), arenas) {
                Ok(blossom) => placed.push(blossom),
                Err(err) => {
                    placed.iter().for_each(|b| b.release(arenas));
                    return Err(err);
                }
            }
        }
        Ok(placed)
    }

    fn place(
        tree_id: u32,
        packed: &PackedBlossom,
        material: ForestMaterialGpu,
        arenas: &mut Arenas<'_>,
    ) -> Result<Self> {
        let bucket = arenas.foliage.intern_blossom(&packed.element)?;
        let material = arenas.table.intern_material(material)?;
        let foliage = &packed.foliage;
        let span = arenas.foliage.push_packed(arenas.gpu, bucket, foliage)?;
        let row = arenas.table.hold_blossom(BlossomRow {
            tree: tree_id,
            material,
            reference: foliage.reference,
            overlap: foliage.overlap,
            resident: span.resident_count,
            ripe: match packed.part {
                Part::Petals => -1.0,
                Part::Fruit => packed.ripe,
                Part::Scales => 2.0 + packed.ripe,
            },
            casters: [0.0; 2],
        });
        let row = row.inspect_err(|_| arenas.foliage.release(span))?;
        Ok(Self {
            part: packed.part,
            span,
            reference: foliage.reference,
            row,
        })
    }

    fn release(&self, arenas: &mut Arenas<'_>) {
        arenas.foliage.release(self.span);
        arenas.table.free_blossom(self.row);
    }
}

/// Lightweight per-tree metadata and arena spans (~1 KB CPU, zero per-tree GPU allocations).
pub(crate) struct ForestTree {
    pub(crate) placement: TreePlacement,
    #[allow(dead_code)]
    pub(crate) local_bounds: Bounds,
    pub(crate) world_bounds: Bounds,
    pub(crate) atlas_layers: crate::material_atlas::Layers,
    pub(crate) material: MaterialParams,
    pub(crate) bark_seed: u32,
    pub(crate) reflection: Reflection,
    pub(crate) stalk: [f32; 4],
    pub(crate) fruit_load: f32,
    pub(crate) phase: [f32; 4],
    pub(crate) leaf_pose: [f32; 4],
    pub(crate) section_roundness: f64,
    pub(crate) band_shares: BandShares,
    pub(crate) crown: Option<Bounds>,
    pub(crate) volumetric_sky: bool,
    /// The heights the trunk's last span runs between, which no cut crosses.
    pub(crate) trunk_top: Option<[f32; 2]>,
    /// The trunk's axis, foot to top, which a carving is cut around.
    pub(crate) trunk_line: Vec<[f32; 3]>,
    pub(crate) leaf_reference: telperion_core::foliage::Reference,
    pub(crate) motion: telperion_core::motion::MotionRig,
    pub(super) joint_map: std::sync::OnceLock<super::wind_pool::JointMap>,
    pub(crate) mid_limbs: Vec<telperion_core::motion::MotionLimb>,
    pub(crate) curve_span: Option<CurveSpan>,
    pub(crate) wood_far: Option<WoodSpan>,
    pub(crate) foliage: Option<FoliageSpan>,
    pub(crate) blossoms: Vec<ForestBlossom>,
    pub(crate) far_wind: FarWindState,
    pub(crate) hero_source: HeroSource,
    pub(crate) last_tier: ForestTier,
    /// Whether the last picture left it out of view, its detail on the card.
    pub(crate) unseen: bool,
    pub(crate) active_prefix: f32,
    /// 1080p-normalized projected height from the last classification
    /// (`0` when culled), which the hysteresis, glide and streaming read.
    pub(crate) norm_px: f64,
    /// The most of its detail this tree may show where slots for detail run
    /// short (`slot_edge`).
    pub(crate) slot_share: f32,
    /// How far a promoted detail tree's foliage has glided from `Mid`'s share
    /// (`0`) to full density (`1`); zero whenever the tree is not Hero.
    pub(crate) hero_blend: f32,
    /// How far a promoted detail tree's `< 14 mm` fine twigs have scaled in
    /// (`0` = coarse only, `1` = full fine twigs) inside `forest_curve.wgsl`.
    pub(crate) detail_blend: f32,
    /// Hierarchical wind blend progress (`0` = `FarWindState`, `1` = full
    /// hierarchical `WindSolver`) in `forest_wood.wgsl`, `forest_foliage.wgsl`,
    /// and `forest_shadow.wgsl`.
    pub(crate) hero_wind_blend: f32,
    /// True while a demoting Hero holds its slot to finish its downward glide
    /// to `Mid` without snapping.
    pub(crate) hero_retiring: bool,
    /// Screen-door fade-in progress for newly streamed trees (`0 -> 1`); `1`
    /// for trees placed before the first frame.
    pub(crate) spawn_blend: f32,
}

impl AsMut<FarWindState> for ForestTree {
    fn as_mut(&mut self) -> &mut FarWindState {
        &mut self.far_wind
    }
}

/// The shared stores a tree is placed in.
pub(crate) struct Arenas<'a> {
    /// The card they hand a tree to; without one they only keep its place.
    pub(crate) gpu: Option<&'a Gpu>,
    pub(crate) curve: &'a mut ForestCurveArena,
    pub(crate) wood: &'a mut WoodArena,
    pub(crate) foliage: &'a mut FoliageArena,
    pub(crate) table: &'a mut ForestGpuTable,
}

/// The two independently sampled crowns need a crossfade even if their
/// lengths agree. Smooth both endpoints and keep their squared scales
/// summing to one, so the handoff preserves projected leaf area.
pub(super) fn crown_scales(t: f32) -> [f32; 2] {
    let a = (1. - t).powi(2);
    let b = t * t;
    let norm = (a * a + b * b).sqrt();
    [a / norm, b / norm]
}

/// How large the flowers' groups and the flowers near by are drawn, `t` of the
/// way in. They stand in the same place and hide each other, as the leaves do
/// that `handed_over` was made for.
pub(super) fn blossom_scales(t: f32) -> [f32; 2] {
    crate::forest::arena::handed_over(t * t * (3. - 2. * t))
}

impl ForestTree {
    /// Packs `mesh` into the shared arenas and GPU table and returns a compact record.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pack(
        gpu: &Gpu,
        tree_id: u32,
        mesh: &TreeMesh,
        family: &Family,
        placement: TreePlacement,
        initial_prefix: f32,
        hero_source: HeroSource,
        arenas: Arenas<'_>,
        atlas_layers: crate::material_atlas::Layers,
        blade: Anatomy,
    ) -> Result<Self> {
        crate::submit::fits(&gpu.device.limits(), mesh)?;
        let bucket = arenas.foliage.intern_element(&mesh.foliage.element)?;
        let mut packed = PackedTree::of(mesh, blade, hero_source.full_wood())?;
        Self::place(
            tree_id,
            &mut packed,
            bucket,
            Dressing::of(family),
            placement,
            initial_prefix,
            hero_source,
            arenas,
            atlas_layers,
        )
    }

    /// Places a packed tree of element `bucket` in the shared arenas and GPU
    /// table. Nothing here reads a mesh: the tree may have been packed on
    /// another thread. A refusal leaves the arenas as they were.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn place(
        tree_id: u32,
        packed: &mut PackedTree,
        bucket: u32,
        dressing: Dressing,
        placement: TreePlacement,
        initial_prefix: f32,
        hero_source: HeroSource,
        mut arenas: Arenas<'_>,
        atlas_layers: crate::material_atlas::Layers,
    ) -> Result<Self> {
        if !placement.is_finite() {
            return Err(RenderError::InvalidInput(format!(
                "tree placement must have finite position and yaw, got {placement:?}"
            )));
        }
        let Dressing {
            phase: leaf_phase,
            leaf_pose,
            material,
            bark_seed,
            reflection,
            stalk,
            fruit_load,
        } = dressing;
        let local_bounds = packed.bounds;
        let world_bounds = placement.world_bounds(local_bounds);
        let leaf_overlap = packed.foliage.overlap;
        let band_shares = arenas
            .foliage
            .bucket(bucket)
            .map(|b| b.band_shares)
            .ok_or_else(|| RenderError::InvalidInput(format!("no foliage element {bucket}")))?;
        let mut mat_gpu = ForestMaterialGpu::from_params(
            &material,
            bark_seed,
            &reflection,
            &band_shares,
            packed.section_roundness,
            1.0,
        );
        mat_gpu.phenology = leaf_phase;
        mat_gpu.leaf_pose = leaf_pose;
        mat_gpu.atlas_layers[..2].copy_from_slice(&atlas_layers);
        let material_id = arenas.table.intern_material(mat_gpu)?;
        let curve_span = arenas.curve.push_packed(
            arenas.gpu,
            tree_id,
            &packed.points,
            &packed.segments,
            packed.twigs,
        )?;
        let wood = arenas.wood.push_packed(
            arenas.gpu,
            tree_id,
            &mut packed.wood_vertices,
            &packed.wood_indices,
        );
        let wood_far = match wood {
            Ok(span) => span,
            Err(err) => {
                curve_span.map(|span| arenas.curve.release(span));
                return Err(err);
            }
        };
        let foliage_span = match arenas
            .foliage
            .push_packed(arenas.gpu, bucket, &packed.foliage)
        {
            Ok(span) => span,
            Err(err) => {
                curve_span.map(|span| arenas.curve.release(span));
                wood_far.map(|span| arenas.wood.release(span));
                return Err(err);
            }
        };
        let foliage = (foliage_span.resident_count > 0).then_some(foliage_span);

        let active_prefix = foliage.map_or(1.0, |s| {
            let floor = s.resident_count.min(24).max(1);
            let count = ((s.total_count as f32 * initial_prefix).ceil() as u32)
                .clamp(floor, s.resident_count);
            (count as f32 / s.total_count.max(1) as f32).clamp(1e-4, 1.0)
        });
        let phase = (tree_id as f32 * 0.618_034).fract();
        let far_wind = FarWindState::new(placement, packed.motion, local_bounds, bark_seed);
        let mut gpu_row = ForestTreeGpu::new(
            placement,
            material_id,
            local_bounds,
            packed.foliage.reference,
            leaf_overlap,
            packed.crown,
            packed.volumetric_sky,
            phase,
            packed.curve_shape,
        );
        gpu_row.wind_sway = far_wind.wind_sway();
        gpu_row.set_bark_relief(&material);
        let bloom = || mat_gpu.blossom(&material);
        let blossoms = ForestBlossom::place_all(tree_id, &packed.blossoms, bloom, &mut arenas);
        let placed = blossoms.and_then(|blossoms| {
            let set = arenas.table.set_tree(tree_id, gpu_row);
            if set.is_err() {
                blossoms.iter().for_each(|b| b.release(&mut arenas));
            }
            set.map(|()| blossoms)
        });
        let blossoms = match placed {
            Ok(blossoms) => blossoms,
            Err(err) => {
                curve_span.map(|span| arenas.curve.release(span));
                wood_far.map(|span| arenas.wood.release(span));
                arenas.foliage.release(foliage_span);
                return Err(err);
            }
        };

        Ok(Self {
            placement,
            local_bounds,
            world_bounds,
            material,
            bark_seed,
            atlas_layers,
            reflection,
            stalk,
            fruit_load,
            phase: leaf_phase,
            leaf_pose,
            section_roundness: packed.section_roundness,
            band_shares,
            crown: packed.crown,
            volumetric_sky: packed.volumetric_sky,
            trunk_top: trunk_top(&packed.points, &packed.segments),
            trunk_line: trunk_line(&packed.points, &packed.segments),
            leaf_reference: packed.foliage.reference,
            motion: packed.motion,
            joint_map: Default::default(),
            mid_limbs: packed.mid_limbs.clone(),
            curve_span,
            wood_far,
            foliage,
            blossoms,
            far_wind,
            hero_source,
            last_tier: ForestTier::Culled,
            unseen: false,
            active_prefix,
            norm_px: 0.0,
            slot_share: 1.0,
            hero_blend: 0.0,
            detail_blend: 0.0,
            hero_wind_blend: 0.0,
            hero_retiring: false,
            spawn_blend: 1.0,
        })
    }

    /// The surface this tree is drawn with, for its next year to keep.
    pub(crate) fn dressing(&self) -> Dressing {
        Dressing {
            phase: self.phase,
            leaf_pose: self.leaf_pose,
            material: self.material.clone(),
            bark_seed: self.bark_seed,
            reflection: self.reflection,
            stalk: self.stalk,
            fruit_load: self.fruit_load,
        }
    }

    /// Every crown's place in the arena: that of its leaves and its blossoms'.
    pub(crate) fn crowns(&self) -> impl Iterator<Item = &FoliageSpan> {
        self.foliage
            .iter()
            .chain(self.blossoms.iter().map(|b| &b.span))
    }

    pub(crate) fn crowns_mut(&mut self) -> impl Iterator<Item = &mut FoliageSpan> {
        let blossoms = self.blossoms.iter_mut().map(|b| &mut b.span);
        self.foliage.iter_mut().chain(blossoms)
    }

    /// Returns this tree's spans to the arenas for the next tree to reuse.
    pub(crate) fn release(&self, mut arenas: Arenas<'_>) {
        self.blossoms.iter().for_each(|b| b.release(&mut arenas));
        if let Some(span) = self.curve_span {
            arenas.curve.release(span);
        }
        if let Some(span) = self.wood_far {
            arenas.wood.release(span);
        }
        if let Some(span) = self.foliage {
            arenas.foliage.release(span);
        }
    }

    /// Active resident candidate count and continuous clamped prefix share for
    /// `target_prefix` (`0` when no foliage), keeping a floor of at least
    /// `resident_count.min(24)` so distant trees never vanish.
    pub(crate) fn active_foliage_count(&self, target_prefix: f32) -> (u32, f32) {
        // A tree that flowers before its leaves is thinned as its flowers are.
        let bare = || self.blossoms.first().map(|b| b.span);
        let Some(span) = self.foliage.or_else(bare) else {
            return (0, 1.0);
        };
        active_foliage_count_for(span, target_prefix)
    }

    /// Returns the hierarchical wind alignment progress (`0` = `FarWindState`,
    /// `1` = full hierarchical `WindSolver`) for this tree.
    pub(crate) fn wind_blend(&self) -> f32 {
        self.hero_wind_blend.clamp(0.0, 1.0)
    }

    /// The ambient wind on this tree at `seconds`, in its own frame.
    pub(crate) fn hero_drive(&self, world_row: &SceneRow, seconds: f32) -> Drive<'static> {
        let world_rad = world_row.wind_direction.to_radians();
        let at = self.placement.position;
        let lag = (at.x * world_rad.cos() + at.z * world_rad.sin()) / GUST_WAVE_SPEED;
        let local_row = self.placement.local_scene_row(world_row);
        Drive {
            seconds,
            lag: lag as f32,
            strength: world_row.wind_strength as f32,
            direction_rad: local_row.wind_direction.to_radians() as f32,
            gust: world_row.wind_gust as f32,
            contacts: &[],
        }
    }

    /// Steps `slot`'s solver to `seconds`, where it steps here; whether its
    /// poses may have changed.
    pub(crate) fn update_hero_wind(
        &self,
        slot: &mut HeroSlot,
        world_row: &SceneRow,
        seconds: f32,
        wind_revision: u64,
        contacts: &[Contact],
    ) -> bool {
        slot.wind_revision = wind_revision;
        slot.wind.drive(Drive {
            contacts: &local_contacts(&self.placement, contacts),
            ..self.hero_drive(world_row, seconds)
        })
    }

    /// Writes uniforms for optional flowering `organ` geometry on a detail slot.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn write_hero_organ_uniforms(
        &self,
        slot: &HeroSlot,
        gpu: &Gpu,
        world_row: &SceneRow,
        world_camera: &Camera,
        viewport: (u32, u32),
        world_light: &Light,
        diagnostic: crate::DiagnosticMode,
        desc: &super::gpu_table::ForestTreeGpu,
    ) {
        let Some((organ_buf, (reference, radius))) =
            slot.organ_uniform.as_ref().zip(slot.organ_reference)
        else {
            return;
        };
        let local_camera = self.placement.local_camera(world_camera);
        let local_light = self.placement.local_light(world_light);
        let local_row = self.placement.local_scene_row(world_row);
        let wind_blend = self.wind_blend();
        let [x, z, _, inv_h] = desc.wind_sway;
        let far_wind_sway = [x, z, inv_h];
        let organ_prefix = slot.organ.as_ref().map_or(1.0, |o| o.prefix_share());
        let mut input = FrameInput {
            lighting: Default::default(),
            atlas_layers: self.atlas_layers,
            row: &local_row,
            material: &self.material,
            bark_seed: self.bark_seed,
            reflection: &self.reflection,
            stalk: self.stalk,
            fruit_load: self.fruit_load,
            phase: self.phase,
            leaf_pose: self.leaf_pose,
            mask: false,
            section_roundness: self.section_roundness,
            leaf_radius: radius,
            leaf_overlap: 0.0,
            band_shares: &self.band_shares,
            crown: self.crown,
            stood_crown: 0.0,
            leaf_reference: reference,
            motion: self.motion,
            wind_time: slot.wind.time,
            contact_posed: slot.wind.contact_moved(),
            forest_range: [desc.wind_meta[0], desc.wind_meta[1]],
            wind_frame: [
                self.placement.position.x as f32,
                self.placement.position.z as f32,
                self.placement.yaw_rad.sin() as f32,
                self.placement.yaw_rad.cos() as f32,
            ],
            twig_slots: Default::default(),
            foliage_prefix: organ_prefix,
            scatter: 0.0,
            diagnostic,
            hero_fade: 0.0,
            organ_hidden: 1.0 - blossom_scales(self.detail_blend)[1],
            far_wind_sway,
            wind_blend,
            emerge_coeff: HERO_EMERGE_BAND_COEFF,
            volumetric_sky: self.volumetric_sky,
        };
        input.motion.height = desc.sin_cos_mat_h[3];
        crate::scene::write_tree_uniforms(
            gpu,
            None,
            Some((
                organ_buf,
                reference,
                radius,
                organ_prefix,
                slot.organ.as_ref().is_some_and(|o| o.developing()),
            )),
            &input,
            &local_camera,
            viewport,
            &local_light,
            View::Whole,
        );
    }
}

#[test]
fn crown_glide_preserves_area_and_reverses_without_a_step() {
    assert_eq!(crown_scales(0.), [1., 0.]);
    assert_eq!(crown_scales(1.), [0., 1.]);
    let mut previous = 0.;
    for frame in 0..=64 {
        let t = frame as f32 / 64.;
        let [base, detail] = crown_scales(t);
        assert_eq!(crown_scales(1. - t), [detail, base]);
        assert!((base * base + detail * detail - 1.).abs() < 1e-6);
        assert!(detail >= previous);
        previous = detail;
    }
}
