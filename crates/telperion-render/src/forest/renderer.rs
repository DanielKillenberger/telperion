//! Shared-pass batched multi-tree forest renderer: one GPU, one sky/ground, one
//! shared 2048×2048 shadow map, shared paged wood & foliage arenas, flat GPU
//! descriptor tables, 1-cantilever far wind, and an LRU Hero pool.
use std::sync::{Arc, Mutex};

use telperion_core::{math::Vec3, mesh::TreeMesh, surface::Bounds, Family};

use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    foliage::FoliagePipelines,
    forest::{
        arena::{FoliageArena, WoodArena},
        batch::ForestBatch,
        csm::ForestShadow,
        curve_arena::ForestCurveArena,
        foliage_select::ForestFoliageSelector,
        gpu_table::{step_far_wind, ForestGpuTable},
        hero_pool::{HeroPool, HeroSource, NearDetail},
        near_pack::NearShadowState,
        near_wind::NearWind,
        pack_cache::BatchState,
        reflection::PlanarReflection,
        shadow_pack::ShadowState,
        terrain::{TerrainGpu, TerrainPipelines},
        tree::ForestTree,
        undergrowth::{UndergrowthGpu, UndergrowthPipelines},
        wind_pool::ForestWindPool,
        TierPolicy, TreePlacement,
    },
    hdr::{self, Hdr},
    pass::{Surface, Target, MULTISAMPLE},
    scene::{Scene, SceneRow},
    shadow::Shadow,
    wind::{Contact, WindGpu},
    Camera, Timed,
};

#[cfg(not(target_arch = "wasm32"))]
use crate::{Frame, FrameStats, Still};

/// The shared stores of forest `$forest`, borrowed apart from its other fields.
macro_rules! arenas {
    ($forest:expr) => {
        crate::forest::tree::Arenas {
            gpu: Some(&$forest.gpu),
            curve: &mut $forest.curve_arena,
            wood: &mut $forest.wood_arena,
            foliage: &mut $forest.foliage_arena,
            table: &mut $forest.gpu_table,
        }
    };
}
pub(super) use arenas;

/// Per-frame statistics reported by `ForestRenderer::draw` and `draw_timed`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ForestStats {
    pub draw_calls: u32,
    pub triangles: u32,
    pub foliage_instances: u32,
    pub hero_trees: u32,
    pub mid_trees: u32,
    pub far_trees: u32,
    pub culled_trees: u32,
}

/// Breakdown of live GPU bytes held by `ForestRenderer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ForestMemory {
    pub material_atlas: u64,
    pub wood_arena: u64,
    pub foliage_arena: u64,
    pub gpu_table: u64,
    pub hero_pool: u64,
    /// The sculpted ground's vertex and index buffers; zero on flat ground.
    pub terrain: u64,
    /// The undergrowth's meshes, kinds and instances; zero without any.
    pub undergrowth: u64,
    /// The float picture every pass draws into and its glow textures.
    pub post: u64,
    pub total: u64,
}

/// The detail factor a forest begins with.
pub(super) const COARSER: f32 = 2.0;

/// Renders a grove or full forest of unique placed trees in one shared depth
/// buffer and one shared world shadow map, sharing all shaders, pipelines, and
/// paged GPU arenas across every tree.
pub struct ForestRenderer {
    pub(super) lod: crate::inspect::LodCamera,
    pub(super) scene: Scene,
    pub(super) shadow: Shadow,
    pub(super) atlas: crate::material_atlas::MaterialAtlas,
    pub(super) csm: ForestShadow,
    pub(super) foliage_pipelines: FoliagePipelines,
    pub(super) wood_arena: WoodArena,
    pub(super) curve_arena: ForestCurveArena,
    pub(super) foliage_arena: FoliageArena,
    pub(super) foliage_selector: ForestFoliageSelector,
    pub(super) gpu_table: ForestGpuTable,
    pub(super) batch: ForestBatch,
    pub(super) hero_pool: HeroPool,
    pub(super) wind_pool: ForestWindPool,
    pub(super) batch_light_uniform: Owned,
    pub(super) batch_light_group: wgpu::BindGroup,
    pub(super) batch_state: BatchState,
    pub(super) shadow_state: ShadowState,
    pub(super) near_shadow_state: NearShadowState,
    pub(super) frame_index: u64,
    pub(super) last_drawn_curve_tris: u32,
    pub(super) last_drawn_foliage: (u32, u32),
    pub(super) last_drawn_mirror_tris: u32,
    pub(super) last_stats: ForestStats,
    pub(super) trees: Vec<ForestTree>,
    pub(super) bounds: Option<Bounds>,
    pub(super) policy: TierPolicy,
    /// The detail factor: how many times as wide on screen a group of leaves
    /// grows before it splits, and how many times as far a leaf's shape may
    /// be off, as at the finest, 1. It may change between any two frames.
    pub(super) coarser: f32,
    pub(super) wind_time: f32,
    pub(super) wind_revision: u64,
    wind_active: bool,
    /// World-space spheres pressing on the forest (`set_contacts`).
    pub(super) contacts: Vec<Contact>,
    /// The trees that have been cut and their falls (`felling`).
    pub(super) felling: super::felling::Fellings,
    pub(super) revision: u64,
    surface: Surface,
    pub(super) frame_failed: Arc<Mutex<Option<String>>>,
    /// What the device refused between two pictures (`arrange`), which the
    /// next one reports as its own.
    arrange_failed: Arc<Mutex<Option<String>>>,
    pub(super) last_curve_error: Option<RenderError>,
    pub(super) last_foliage_error: Option<RenderError>,
    pub(super) last_detail_error: Option<RenderError>,
    /// Sculpted ground in place of the flat disc, and its pipelines, built
    /// the first time a surface is set (fn-392).
    pub(super) terrain: Option<TerrainGpu>,
    pub(super) terrain_pipelines: Option<TerrainPipelines>,
    /// The valley's clouded sky and the creek's mirror, built with the
    /// first sculpted surface and released with the last (fn-393).
    pub(super) reflection: Option<PlanarReflection>,
    /// The floor's instanced undergrowth and its pipelines (fn-393).
    pub(super) undergrowth: Option<UndergrowthGpu>,
    pub(super) undergrowth_pipelines: Option<UndergrowthPipelines>,
    /// The float picture the frame is drawn into and its way out, and
    /// whether the optional cinema grade is laid over it; off by default.
    pub(super) hdr: Hdr,
    pub(super) cinema_grade: bool,
    pub(super) live_bytes: u64,
    pub(super) compactions: u32,
    /// Whether a growth update already put a detail in a slot this frame.
    pub(super) replaced_hero: bool,
    /// Details made ready off the render thread for streamed trees, waiting
    /// for their turn in the spare pages (R3).
    pub(super) pending_heroes: Vec<NearDetail>,
    /// Bytes of them a frame may write; `None` writes each whole at once.
    pub(super) upload_budget: Option<usize>,
    /// The near trees' sway, once it is stepped elsewhere.
    pub(super) near_wind: Option<NearWind>,
    #[cfg(test)]
    pub(super) tally: Option<super::tally::Tally>,
    /// Declared last, as in `Renderer`: what is above holds the device too
    /// (`device::Closing`).
    pub(super) gpu: Gpu,
}

impl ForestRenderer {
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn bind_history(&mut self, size: (u32, u32)) {
        self.hdr.ready(&self.gpu, size, self.grade());
        self.hdr.bind_history(&self.gpu);
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn bind_canvas_samples(&mut self, view: &wgpu::TextureView) {
        self.hdr.bind_canvas_samples(&self.gpu, view);
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn track_view(&mut self, camera: Camera, ms: f64) {
        let windy = self.scene.row().wind_strength > 0. || self.shadow.grid.pulsing(self.wind_time);
        self.hdr.track_view(
            &self.gpu,
            camera,
            (self.wind_time, windy),
            ms,
            self.scene.pixel_offset != [0.; 2],
        );
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn set_backing(&mut self, size: (u32, u32)) {
        self.hdr.set_backing(&self.gpu, size);
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn set_pixel_offset(&mut self, offset: [f32; 2]) {
        self.scene.pixel_offset = offset;
    }

    /// Freeze selection at the last drawn pose (or the first draw if new).
    /// Projection, lighting and animation keep following the live frame.
    pub fn set_lod_frozen(&mut self, frozen: bool) {
        self.lod.frozen = frozen;
        self.inspect_organs();
    }

    fn inspect_organs(&mut self) {
        let enabled = self.lod.frozen || self.scene.diagnostic != crate::DiagnosticMode::Off;
        for slot in self.hero_pool.slots_mut() {
            if let Some(organ) = &mut slot.organ {
                organ.inspect(&self.gpu, enabled);
            }
        }
        self.foliage_pipelines.inspecting = enabled;
    }

    /// Change the batched vegetation's shading without changing selection.
    pub fn set_diagnostic_mode(&mut self, mode: crate::DiagnosticMode) {
        use crate::DiagnosticMode::Off;
        if (mode == Off) != (self.scene.diagnostic == Off) {
            self.batch.swap_inspection(
                &self.gpu,
                self.scene.layout(),
                self.csm.layout(),
                self.hdr.surface(),
            );
        }
        self.scene.diagnostic = mode;
        self.inspect_organs();
    }

    /// Creates a forest renderer using the default multisample count (`MULTISAMPLE`).
    pub fn new(gpu: Gpu, colour_format: wgpu::TextureFormat) -> Self {
        Self::with_samples(gpu, colour_format, MULTISAMPLE)
    }

    /// Creates a forest renderer targeting `colour_format` at `samples` (clamped
    /// to 1 when the device does not offer that multisample count).
    pub fn with_samples(mut gpu: Gpu, colour_format: wgpu::TextureFormat, samples: u32) -> Self {
        gpu.up_front = true;
        let hdr = Hdr::new(&gpu, hdr::output(&gpu, colour_format, samples));
        // What the caller makes its targets for, and the float picture
        // every pipeline below draws into at the same sample count.
        let (output, surface) = (hdr.output(), hdr.surface());
        let atlas = crate::material_atlas::MaterialAtlas::new(&gpu);
        let mut shadow = Shadow::new(&gpu, &atlas);
        // The forest's own lookup has no closer search, so what it shares with
        // the single tree, its flat ground and near flowers, has none either.
        shadow.close_search = false;
        let csm = ForestShadow::new(&gpu, &shadow, &atlas);
        let scene = Scene::new(&gpu, surface, output, &shadow);
        let wind_layout = WindGpu::make_layout(&gpu);
        let foliage_pipelines =
            FoliagePipelines::new(&gpu, scene.layout(), &shadow, &wind_layout, surface, output);
        let limits = gpu.device.limits();
        let wood_arena = WoodArena::new(&limits);
        let curve_arena = ForestCurveArena::new(&gpu);
        let foliage_arena = FoliageArena::new(&limits);
        let gpu_table = ForestGpuTable::new(&limits);
        let batch = ForestBatch::new(
            &gpu,
            scene.layout(),
            scene.grid.clone(),
            csm.layout(),
            surface,
        );
        let foliage_selector =
            ForestFoliageSelector::new(&gpu, scene.layout(), batch.table_layout(), surface.samples);
        let (batch_light_uniform, batch_light_group) =
            batch.create_shadow_light_buffer(&gpu, "forest batch wood shadow light");
        let near_shadow_state = NearShadowState::new(&gpu, &batch);
        let policy = TierPolicy::default();
        let hero_pool = HeroPool::with_capacity(policy.max_heroes);
        let wind_pool = ForestWindPool::new(&gpu);
        Self {
            lod: Default::default(),
            gpu,
            scene,
            shadow,
            csm,
            atlas,
            foliage_pipelines,
            wood_arena,
            curve_arena,
            foliage_arena,
            foliage_selector,
            gpu_table,
            batch,
            hero_pool,
            wind_pool,
            batch_light_uniform,
            batch_light_group,
            batch_state: BatchState::new(),
            shadow_state: ShadowState::new(),
            near_shadow_state,
            frame_index: 0,
            last_drawn_curve_tris: 0,
            last_drawn_foliage: (0, 0),
            last_drawn_mirror_tris: 0,
            last_stats: ForestStats::default(),
            trees: Vec::new(),
            bounds: None,
            policy,
            coarser: COARSER,
            wind_time: 0.0,
            wind_revision: 0,
            wind_active: false,
            contacts: Vec::new(),
            felling: Default::default(),
            revision: 0,
            surface: output,
            frame_failed: Arc::default(),
            arrange_failed: Arc::default(),
            last_curve_error: None,
            last_foliage_error: None,
            last_detail_error: None,
            terrain: None,
            terrain_pipelines: None,
            reflection: None,
            undergrowth: None,
            undergrowth_pipelines: None,
            hdr,
            cinema_grade: false,
            live_bytes: 0,
            compactions: 0,
            replaced_hero: false,
            pending_heroes: Vec::new(),
            upload_budget: None,
            near_wind: None,
            #[cfg(test)]
            tally: None,
        }
    }

    /// States what the next frame draws through and no earlier one did: a
    /// page asks for it here and draws once it is there, where a program
    /// first stated by the draw would be made on the browser's own thread.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn expect(&self) {
        let optional = super::batch::Optional {
            shedding: self.gpu_table.exfoliating(),
            felt: self.gpu_table.pubescent(),
            flowers: self.foliage_arena.buckets().iter().any(|b| b.blossom),
        };
        self.batch.expect(optional);
        for developing in self.flowers_coming() {
            self.foliage_pipelines.expect(&self.gpu, developing);
        }
        if let Some(mirror) = &self.reflection {
            mirror.expect(optional);
        }
        if self.scene.row().volumetric_fog > 0.0 {
            self.hdr.expect_fog();
        }
    }

    pub fn gpu(&self) -> &Gpu {
        &self.gpu
    }

    pub fn colour_format(&self) -> wgpu::TextureFormat {
        self.surface.format
    }

    pub fn samples(&self) -> u32 {
        self.surface.samples
    }

    /// What a caller makes its targets for: its own colour format, at the
    /// frame's sample count.
    pub(crate) fn surface(&self) -> Surface {
        self.surface
    }

    pub fn frame_error(&self) -> Option<String> {
        self.frame_failed.lock().ok()?.clone()
    }

    /// Whether feedback has confirmed full wood for the latest outputs.
    /// A page may keep its opening still up while these first grow.
    pub fn wood_ready(&self) -> bool {
        self.curve_arena.complete()
    }

    pub fn shadow_cached(&self) -> bool {
        self.shadow_state.cached() && self.near_shadow_state.cached()
    }

    /// Reserve the material arrays for a known planting before its first upload.
    /// The real assignments still follow the arrival order of its trees.
    pub fn reserve_materials(&mut self, families: &[Family]) -> Result<()> {
        if self.atlas.reserve(&self.gpu, families)? {
            self.csm.rebind(&self.gpu, &mut self.shadow, &self.atlas);
        }
        Ok(())
    }

    /// Unique live [bark, leaf] slices. GPU bytes also include spare capacity.
    pub fn material_atlas_layers(&self) -> [usize; 2] {
        self.atlas.live_layers()
    }

    /// Reports live GPU bytes held by material arrays, forest arenas, descriptor tables,
    /// pack buffers, and resident Hero pool.
    pub fn gpu_bytes(&self) -> ForestMemory {
        let wood_arena = self.wood_arena.bytes()
            + self.curve_arena.bytes()
            + self.shadow_state.wood_bytes()
            + self.near_shadow_state.wood_bytes()
            + self.batch_light_uniform.size()
            + self.csm.uniform_bytes();
        let foliage_arena = self.foliage_arena.bytes()
            + self.foliage_selector.bytes()
            + self.shadow_state.foliage_bytes()
            + self.near_shadow_state.foliage_bytes();
        let gpu_table = self.gpu_table.bytes() + self.wind_pool.bytes();
        let hero_pool = self.hero_pool.bytes();
        // The creek's mirror is the ground's own, and lives only while it does.
        let terrain = self.terrain.as_ref().map_or(0, |ground| {
            ground.bytes() + self.reflection.as_ref().map_or(0, PlanarReflection::bytes)
        });
        let undergrowth = self.undergrowth.as_ref().map_or(0, UndergrowthGpu::bytes);
        let post = self.hdr.bytes() + self.scene.ssao_bytes();
        let material_atlas = self.atlas.bytes();
        ForestMemory {
            material_atlas,
            wood_arena,
            foliage_arena,
            gpu_table,
            hero_pool,
            terrain,
            undergrowth,
            post,
            total: material_atlas
                + wood_arena
                + foliage_arena
                + gpu_table
                + hero_pool
                + terrain
                + undergrowth
                + post,
        }
    }

    /// Resident foliage arena bytes (element buckets + paged leaf placements).
    pub fn foliage_resident_bytes(&self) -> u64 {
        self.foliage_arena.bytes()
    }

    /// Transient GPU view-evaluated foliage selector bytes (scratch + compacted output + indirect args).
    pub fn foliage_selector_bytes(&self) -> u64 {
        self.foliage_selector.bytes()
    }

    /// Per-frame statistics recorded by the most recent `draw`, `draw_timed`, or `render`.
    pub fn last_stats(&self) -> ForestStats {
        self.last_stats
    }

    /// Cumulative number of resident Hero slots evicted by the LRU `HeroPool`.
    pub fn hero_evictions(&self) -> u64 {
        self.hero_pool.evictions()
    }

    /// Allocates an offscreen `Frame` matching this renderer's format and sample count.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn frame(&self, label: &str, size: (u32, u32)) -> Frame {
        Frame::for_forest(self, label, size)
    }

    /// Adds one unique placed tree to the forest, packing coarse wood and resident
    /// foliage prefix into shared paged arenas while retaining the caller-supplied
    /// `TreeMesh` (e.g. seasonal `GrowthSession` or customized meshes) so Hero
    /// promotion draws the exact supplied geometry.
    pub fn add_tree(
        &mut self,
        mesh: &TreeMesh,
        family: &Family,
        placement: TreePlacement,
    ) -> Result<usize> {
        self.add_tree_inner(
            mesh,
            family,
            placement,
            HeroSource::Mesh(Arc::new(mesh.clone())),
            crate::material_atlas::anatomy(&mesh.foliage.element)?,
        )
    }

    /// Hold the tree's encoded detail in host memory. Use only where a
    /// synchronous placement is cheap and rebuilding on promotion is not.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn add_prepared_tree(
        &mut self,
        mesh: TreeMesh,
        family: &Family,
        placement: TreePlacement,
    ) -> Result<usize> {
        let mesh = Arc::new(mesh);
        let source = HeroSource::prepared(Arc::clone(&mesh), &self.gpu.device.limits())?;
        self.add_tree_inner(
            &mesh,
            family,
            placement,
            source,
            crate::material_atlas::anatomy(&mesh.foliage.element)?,
        )
    }

    /// Adds a tree whose `mesh` was built directly from `mesh::drawn(&family)`,
    /// storing only the lightweight `Family` recipe for lazy LRU Hero promotion
    /// instead of retaining the full `TreeMesh` in CPU RAM.
    pub fn add_tree_with_recipe(
        &mut self,
        mesh: &TreeMesh,
        family: Family,
        placement: TreePlacement,
    ) -> Result<usize> {
        let recipe = family.clone();
        self.add_tree_inner(
            mesh,
            &family,
            placement,
            HeroSource::Recipe(Box::new(recipe)),
            crate::material_atlas::anatomy(&mesh.foliage.element)?,
        )
    }

    /// Builds `mesh::drawn(&family)` and adds the tree to the forest using its
    /// lightweight `Family` recipe for lazy LRU Hero promotion.
    pub fn add_tree_recipe(&mut self, family: Family, placement: TreePlacement) -> Result<usize> {
        let built = telperion_core::mesh::drawn(&family)?;
        self.add_tree_with_recipe(&built, family, placement)
    }

    pub(super) fn add_tree_inner(
        &mut self,
        mesh: &TreeMesh,
        family: &Family,
        placement: TreePlacement,
        hero_source: HeroSource,
        blade: crate::material_atlas::Anatomy,
    ) -> Result<usize> {
        let tree_id = self.next_tree_id()?;
        let assignment = self
            .atlas
            .assign(&self.gpu, &family.drawn_material(), blade, None)?;
        let tree = self.arrange(|forest| {
            ForestTree::pack(
                &forest.gpu,
                tree_id,
                mesh,
                family,
                placement,
                forest.policy.mid_prefix,
                hero_source,
                arenas!(forest),
                assignment.layers,
                blade,
            )
        })?;
        Ok(self.admit(tree, assignment))
    }

    /// The id the next tree takes, refused by name past what a table holds.
    pub(super) fn next_tree_id(&self) -> Result<u32> {
        let index = self.trees.len();
        u32::try_from(index).map_err(|_| crate::device::RenderError::Oversize {
            buffer: "forest trees",
            bytes: (index as u64).saturating_mul(112),
            limit: self
                .gpu
                .device
                .limits()
                .max_storage_buffer_binding_size
                .min(self.gpu.device.limits().max_buffer_size),
        })
    }

    /// Takes a placed tree into the forest and returns its index.
    pub(super) fn admit(
        &mut self,
        mut tree: ForestTree,
        assignment: crate::material_atlas::Assignment,
    ) -> usize {
        let index = self.trees.len();
        if self.atlas.commit(&self.gpu, assignment) {
            self.csm.rebind(&self.gpu, &mut self.shadow, &self.atlas);
        }
        if tree.hero_source.is_streaming() && self.frame_index > 0 {
            tree.spawn_blend = 0.0;
        }
        let world_row = *self.scene.row();
        if world_row.wind_strength > 0.0 {
            let dir = world_row.wind_direction.to_radians() as f32;
            let (world_dz, world_dx) = dir.sin_cos();
            tree.far_wind.step_with_dir(
                self.wind_time,
                world_row.wind_strength as f32,
                world_dx,
                world_dz,
                world_row.wind_gust as f32,
            );
            self.gpu_table.trees_mut()[index].wind_sway = tree.far_wind.wind_sway();
            self.wind_active = true;
        }
        let world_bounds = tree.world_bounds;
        self.live_bytes += self.packed_bytes(&tree);
        self.trees.push(tree);
        self.bounds = Some(match self.bounds {
            Some(existing) => union_bounds(existing, world_bounds),
            None => world_bounds,
        });
        index
    }

    /// Runs `work`, which puts trees into the arenas or moves them there and
    /// may give an array a new buffer, outside any picture. What the device
    /// refuses of it fails the next picture by name, and no picture draws
    /// from a buffer it let go, even where `work` itself was refused.
    pub(super) fn arrange<T>(&mut self, work: impl FnOnce(&mut Self) -> T) -> T {
        let scopes = self.gpu.scopes();
        let done = work(self);
        self.gpu.watch(scopes, self.arrange_failed.clone());
        self.invalidate_growth();
        done
    }

    /// Removes all placed trees, clears arenas and the Hero pool, and invalidates shadows.
    pub fn clear(&mut self) {
        self.hdr.reset_history();
        self.scene.sample_phase = None;
        self.live_bytes = 0;
        self.compactions = 0;
        self.trees.clear();
        self.clear_felling();
        self.atlas.clear(&self.gpu);
        self.csm.rebind(&self.gpu, &mut self.shadow, &self.atlas);
        self.wood_arena.clear();
        self.curve_arena.clear();
        self.foliage_arena.clear();
        self.foliage_selector.clear();
        self.gpu_table.clear();
        self.hero_pool.clear();
        self.wind_pool.clear(&self.gpu);
        self.replaced_hero = false;
        self.pending_heroes.clear();
        self.batch_state.clear();
        self.shadow_state.clear();
        self.near_shadow_state.clear();
        if let Some(mirror) = self.reflection.as_mut() {
            mirror.clear_packs();
        }
        self.bounds = None;
        self.last_drawn_curve_tris = 0;
        self.last_drawn_foliage = (0, 0);
        self.last_drawn_mirror_tris = 0;
        self.last_stats = ForestStats::default();
        self.last_curve_error = None;
        self.last_foliage_error = None;
        self.wind_active = false;
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn len(&self) -> usize {
        self.trees.len()
    }

    pub fn is_empty(&self) -> bool {
        self.trees.is_empty()
    }

    /// Combined world-space bounds across all placed trees (`None` when empty).
    pub fn bounds(&self) -> Option<Bounds> {
        self.bounds
    }

    pub fn set_scene(&mut self, row: SceneRow) {
        self.scene.set_row(row);
        if self.scene.row().wind_strength <= 0.0 {
            let mut reset = false;
            if self.wind_active {
                reset |= step_far_wind(
                    &mut self.trees,
                    self.gpu_table.trees_mut(),
                    self.wind_time,
                    0.0,
                    0.0,
                    0.0,
                );
                self.wind_active = false;
            }
            for slot in self.hero_pool.slots_mut() {
                if slot.wind.calm() {
                    reset = true;
                }
            }
            if reset {
                self.wind_revision = self.wind_revision.wrapping_add(1);
            }
        }
    }

    pub fn scene(&self) -> &SceneRow {
        self.scene.row()
    }

    pub fn set_tier_policy(&mut self, policy: TierPolicy) {
        if self.policy != policy {
            self.policy = policy;
            self.hero_pool.set_capacity(policy.max_heroes);
            self.shadow_state.invalidate();
            self.near_shadow_state.invalidate();
            self.foliage_selector.invalidate();
            self.curve_arena.invalidate();
        }
    }

    pub fn tier_policy(&self) -> TierPolicy {
        self.policy
    }

    /// Toggle spatial gusts independently of the baseline mechanical wind.
    pub fn set_wind_field(&mut self, enabled: bool) {
        self.shadow.grid.enable(enabled);
        self.wind_revision = self.wind_revision.wrapping_add(1);
    }

    /// Start a three-second downwind pulse at world XZ in metres.
    pub fn add_wind_emitter(&mut self, x: f32, z: f32, radius: f32, strength: f32) {
        self.shadow
            .grid
            .pulse(x, z, radius, strength, self.scene.wind_time);
        self.wind_revision = self.wind_revision.wrapping_add(1);
    }

    /// Advances 1-cantilever `FarWindState` across all trees and full hierarchical
    /// `WindSolver` on resident `HeroPool` slots when `wind_strength > 0.0`, or
    /// resets wind states when calm.
    pub fn set_wind_time(&mut self, seconds: f32) {
        self.wind_time = seconds;
        self.scene.set_wind_time(seconds);
        let world_row = *self.scene.row();
        let strength = world_row.wind_strength as f32;
        let world_dir_rad = world_row.wind_direction.to_radians() as f32;
        let gust = world_row.wind_gust as f32;

        let far_updated = if strength > 0.0 || self.wind_active {
            let changed = step_far_wind(
                &mut self.trees,
                self.gpu_table.trees_mut(),
                seconds,
                strength,
                world_dir_rad,
                gust,
            );
            self.wind_active = strength > 0.0 && !self.trees.is_empty();
            changed
        } else {
            false
        };

        let next_rev = self.wind_revision.wrapping_add(1);
        let mut hero_updated = false;
        for slot in self.hero_pool.slots_mut() {
            if let Some(tree) = self.trees.get(slot.tree_id) {
                let contacts = self.felling.pressing(slot.tree_id, &self.contacts);
                if tree.update_hero_wind(slot, &world_row, seconds, next_rev, contacts) {
                    hero_updated = true;
                }
            }
        }
        if far_updated || hero_updated {
            self.wind_revision = next_rev;
        }
    }

    /// Draws the forest into `target` at `viewport` dimensions.
    pub fn draw(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
    ) -> ForestStats {
        self.draw_with(camera, viewport, target, None)
    }

    /// Draws the forest while recording GPU timestamp pairs for surfacing,
    /// selection/packing, shadow, and vegetation passes.
    pub fn draw_timed(
        &mut self,
        camera: &Camera,
        viewport: (u32, u32),
        target: Target<'_>,
        timed: Timed<'_>,
    ) -> ForestStats {
        self.draw_with(camera, viewport, target, Some(timed))
    }

    /// Renders one headless still at `(width, height)` and reads it back to the host.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render(&mut self, camera: &Camera, width: u32, height: u32) -> Result<Still> {
        let frame = self.frame("forest still", (width, height));
        let (stats, curve_triangles) =
            self.draw_blocking(camera, (width, height), frame.target())?;
        let frame_stats = FrameStats {
            draw_calls: stats.draw_calls,
            triangles: stats
                .triangles
                .saturating_sub(self.last_drawn_curve_tris)
                .saturating_add(curve_triangles),
            instances: stats.foliage_instances,
        };
        crate::headless::readback(&self.gpu, &frame, width, height, frame_stats)
    }

    pub(super) fn recover_from_error(&mut self) {
        if self.frame_error().is_some() {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = None;
            self.last_curve_error = None;
            self.last_foliage_error = None;
            self.shadow_state.invalidate();
            self.near_shadow_state.invalidate();
            self.foliage_selector.invalidate();
            self.curve_arena.invalidate();
            self.hdr.forget();
            self.scene.forget_ssao(&self.gpu);
            if let Some(mirror) = self.reflection.as_mut() {
                mirror.foliage.invalidate();
            }
        }
        let refused = self.arrange_failed.lock().ok().and_then(|mut e| e.take());
        if refused.is_some() {
            *self.frame_failed.lock().unwrap_or_else(|e| e.into_inner()) = refused;
        }
    }
}

pub(super) fn union_bounds(a: Bounds, b: Bounds) -> Bounds {
    Bounds {
        min: Vec3::new(
            a.min.x.min(b.min.x),
            a.min.y.min(b.min.y),
            a.min.z.min(b.min.z),
        ),
        max: Vec3::new(
            a.max.x.max(b.max.x),
            a.max.y.max(b.max.y),
            a.max.z.max(b.max.z),
        ),
    }
}
