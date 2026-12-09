//! Bounded LRU `HeroPool` holding full live GPU resources (`CurveGpu`, 100%
//! `Foliage`, optional `Organ`, full hierarchical `WindSolver` + `WindGpu`, and
//! per-tree uniform buffers) exclusively for the closest Hero trees.

use std::sync::Arc;

use telperion_core::{foliage::Reference, mesh::TreeMesh, Family};

use crate::{
    buffer::Owned,
    curve::{CurveGpu, StaticWood},
    device::{Gpu, Result},
    foliage::{Foliage, FoliagePipelines},
    forest::arena::{WOOD_MID_ERROR_M, WOOD_MID_MIN_RADIUS},
    scene::Scene,
    select::Level,
    shadow::Shadow,
    wind::{WindGpu, WindSolver},
    Camera,
};

/// Default maximum number of concurrently resident Hero slots.
pub(crate) const DEFAULT_HERO_CAPACITY: usize = 4;

/// Backing source for lazy Hero promotion: either a retained `Arc<TreeMesh>` or
/// a lightweight `Family` recipe regenerated on demand via `mesh::drawn`.
#[derive(Clone)]
pub(crate) enum HeroSource {
    Mesh(Arc<TreeMesh>),
    Recipe(Box<Family>),
}

enum ResolvedMesh<'a> {
    Borrowed(&'a TreeMesh),
    Owned(Box<TreeMesh>),
}

impl std::ops::Deref for ResolvedMesh<'_> {
    type Target = TreeMesh;
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Borrowed(m) => m,
            Self::Owned(m) => m,
        }
    }
}

impl HeroSource {
    fn resolve(&self) -> Result<ResolvedMesh<'_>> {
        match self {
            Self::Mesh(arc) => Ok(ResolvedMesh::Borrowed(arc.as_ref())),
            Self::Recipe(family) => Ok(ResolvedMesh::Owned(Box::new(telperion_core::mesh::drawn(
                family,
            )?))),
        }
    }
}

/// Full live Hero-tier GPU state for one promoted forest tree.
pub(crate) struct HeroSlot {
    pub(crate) tree_id: usize,
    pub(crate) last_used_frame: u64,
    pub(crate) wood_hero: Option<CurveGpu>,
    pub(crate) wood_mid_shadow: Option<StaticWood>,
    pub(crate) foliage: Foliage,
    pub(crate) organ: Option<Foliage>,
    pub(crate) organ_reference: Option<(Reference, f32)>,
    pub(crate) wind: WindSolver,
    pub(crate) wind_gpu: WindGpu,
    pub(crate) wind_time: f32,
    pub(crate) wind_revision: u64,
    pub(crate) scene_uniform: Owned,
    pub(crate) scene_group: wgpu::BindGroup,
    pub(crate) organ_uniform: Option<Owned>,
    pub(crate) organ_group: Option<wgpu::BindGroup>,
    pub(crate) light_uniform: Owned,
    pub(crate) light_group: wgpu::BindGroup,
    pub(crate) near_light_uniform: Owned,
    pub(crate) near_light_group: wgpu::BindGroup,
    pub(crate) last_selection: Option<(Camera, (u32, u32), Option<f32>)>,
}

impl HeroSlot {
    #[allow(clippy::too_many_arguments)]
    fn build(
        gpu: &Gpu,
        scene: &Scene,
        shadow: &Shadow,
        foliage_pipelines: &FoliagePipelines,
        wind_layout: &wgpu::BindGroupLayout,
        tree_id: usize,
        last_used_frame: u64,
        mesh: &TreeMesh,
        stalk: [f32; 4],
    ) -> Result<Self> {
        crate::submit::fits(&gpu.device.limits(), mesh)?;

        let mut wind = WindSolver::default();
        wind.set_tree(
            &mesh.curve,
            mesh.motion,
            mesh.bounds,
            Some(&mesh.foliage.instances),
            mesh.organ.as_ref().map(|o| &o.instances),
        );
        let run_to_limb = wind.run_to_limb();
        let wood_hero =
            (!mesh.curve.clusters.is_empty()).then(|| CurveGpu::new(gpu, &mesh.curve, run_to_limb));
        let wood_mid_shadow = if !mesh.curve.clusters.is_empty() {
            let coarse = mesh
                .curve
                .coarse_prefix(WOOD_MID_MIN_RADIUS, WOOD_MID_ERROR_M)?;
            match StaticWood::from_coarse(gpu, &coarse, run_to_limb)? {
                Some(wood) => Some(wood),
                None => {
                    let full = mesh.curve.coarse_prefix(0.0, WOOD_MID_ERROR_M)?;
                    StaticWood::from_coarse(gpu, &full, run_to_limb)?
                }
            }
        } else {
            None
        };

        let mut foliage = Foliage::with_pipelines(gpu, foliage_pipelines, false);
        foliage.submit(gpu, &mesh.foliage, Level::Chosen);

        let (organ, organ_reference, organ_uniform, organ_group) =
            match mesh.organ.as_ref().filter(|o| !o.instances.is_empty()) {
                Some(organ_mesh) => {
                    let mut organ = Foliage::with_pipelines(gpu, foliage_pipelines, true);
                    organ.set_stalk(stalk[0], stalk[3], stalk[1]);
                    organ.submit(gpu, organ_mesh, Level::Chosen);
                    let radius =
                        crate::select::frame::sphere(&crate::card::carded(&organ_mesh.element))[3];
                    let (buf, group) = scene.create_uniform_buffer(gpu, "hero organ uniforms");
                    (
                        Some(organ),
                        Some((organ_mesh.instances.reference, radius)),
                        Some(buf),
                        Some(group),
                    )
                }
                None => (None, None, None, None),
            };

        let wind_gpu = WindGpu::with_layout(gpu, wind_layout.clone());
        let (scene_uniform, scene_group) = scene.create_uniform_buffer(gpu, "hero tree uniforms");
        let (light_uniform, light_group) =
            shadow.create_light_buffer(gpu, "hero tree light uniforms");
        let (near_light_uniform, near_light_group) =
            shadow.create_light_buffer(gpu, "hero tree near light uniforms");

        Ok(Self {
            tree_id,
            last_used_frame,
            wood_hero,
            wood_mid_shadow,
            foliage,
            organ,
            organ_reference,
            wind,
            wind_gpu,
            wind_time: 0.0,
            wind_revision: 0,
            scene_uniform,
            scene_group,
            organ_uniform,
            organ_group,
            light_uniform,
            light_group,
            near_light_uniform,
            near_light_group,
            last_selection: None,
        })
    }

    pub(crate) fn ensure_wind_maps(&mut self, gpu: &Gpu) {
        let (foliage_map, organ_map) = self.wind.take_lazy_maps();
        if let Some(limbs) = foliage_map {
            self.foliage.set_limbs(gpu, &limbs);
        }
        if let (Some(limbs), Some(organ)) = (organ_map, self.organ.as_mut()) {
            organ.set_limbs(gpu, &limbs);
        }
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.wood_hero.as_ref().map_or(0, CurveGpu::bytes)
            + self.wood_mid_shadow.as_ref().map_or(0, StaticWood::bytes)
            + self.foliage.bytes()
            + self.organ.as_ref().map_or(0, Foliage::bytes)
            + self.wind_gpu.bytes()
            + self.scene_uniform.size()
            + self.organ_uniform.as_ref().map_or(0, |b| b.size())
            + self.light_uniform.size()
            + self.near_light_uniform.size()
    }
}

/// LRU cache of live `HeroSlot`s bounded to `capacity` (default `8`).
pub(crate) struct HeroPool {
    capacity: usize,
    frame: u64,
    slots: Vec<HeroSlot>,
}

impl Default for HeroPool {
    fn default() -> Self {
        Self::with_capacity(DEFAULT_HERO_CAPACITY)
    }
}

impl HeroPool {
    pub(crate) fn with_capacity(capacity: usize) -> Self {
        Self {
            capacity,
            frame: 0,
            slots: Vec::with_capacity(capacity),
        }
    }

    pub(crate) fn set_capacity(&mut self, capacity: usize) {
        self.capacity = capacity;
        while self.slots.len() > self.capacity {
            if let Some(idx) = select_eviction_victim(&self.slots, &[]) {
                self.slots.swap_remove(idx);
            } else {
                break;
            }
        }
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.slots.len()
    }

    #[cfg(test)]
    pub(crate) fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    pub(crate) fn clear(&mut self) {
        self.slots.clear();
    }

    pub(crate) fn get(&self, tree_id: usize) -> Option<&HeroSlot> {
        self.slots.iter().find(|s| s.tree_id == tree_id)
    }

    pub(crate) fn get_mut(&mut self, tree_id: usize) -> Option<&mut HeroSlot> {
        self.slots.iter_mut().find(|s| s.tree_id == tree_id)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn slots(&self) -> &[HeroSlot] {
        &self.slots
    }

    pub(crate) fn slots_mut(&mut self) -> &mut [HeroSlot] {
        &mut self.slots
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.slots.iter().map(HeroSlot::bytes).sum()
    }

    /// Promotes all `wanted` Hero `tree_id`s up to `capacity`, touching already
    /// resident slots and evicting least-recently-used non-wanted slots when full.
    /// Returns the list of newly promoted `tree_id`s.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ensure_heroes<'a, F>(
        &mut self,
        gpu: &Gpu,
        scene: &Scene,
        shadow: &Shadow,
        foliage_pipelines: &FoliagePipelines,
        wind_layout: &wgpu::BindGroupLayout,
        wanted: &[usize],
        lookup: F,
    ) -> Result<Vec<usize>>
    where
        F: Fn(usize) -> Option<(&'a HeroSource, [f32; 4])>,
    {
        self.frame = self.frame.wrapping_add(1);
        let now = self.frame;

        // Touch already resident wanted slots first so none can be evicted.
        for slot in &mut self.slots {
            if wanted.contains(&slot.tree_id) {
                slot.last_used_frame = now;
            }
        }

        let mut promoted = Vec::new();
        for &tree_id in wanted {
            if self.slots.iter().any(|s| s.tree_id == tree_id) {
                continue;
            }
            if self.capacity == 0 {
                break;
            }
            if self.slots.len() >= self.capacity {
                let Some(victim) = select_eviction_victim(&self.slots, wanted) else {
                    break;
                };
                self.slots.swap_remove(victim);
            }
            let Some((source, stalk)) = lookup(tree_id) else {
                continue;
            };
            let resolved = source.resolve()?;
            let slot = HeroSlot::build(
                gpu,
                scene,
                shadow,
                foliage_pipelines,
                wind_layout,
                tree_id,
                now,
                &resolved,
                stalk,
            )?;
            self.slots.push(slot);
            promoted.push(tree_id);
        }
        Ok(promoted)
    }

    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn promote<'a, F>(
        &mut self,
        gpu: &Gpu,
        scene: &Scene,
        shadow: &Shadow,
        foliage_pipelines: &FoliagePipelines,
        wind_layout: &wgpu::BindGroupLayout,
        wanted: &[usize],
        lookup: F,
    ) -> Result<usize>
    where
        F: Fn(usize) -> Option<(&'a HeroSource, [f32; 4])>,
    {
        Ok(self
            .ensure_heroes(
                gpu,
                scene,
                shadow,
                foliage_pipelines,
                wind_layout,
                wanted,
                lookup,
            )?
            .len())
    }
}

/// Returns the index of the least-recently-used slot whose `tree_id` is not in `wanted`.
fn select_eviction_victim(slots: &[HeroSlot], wanted: &[usize]) -> Option<usize> {
    slots
        .iter()
        .enumerate()
        .filter(|(_, s)| !wanted.contains(&s.tree_id))
        .min_by_key(|(_, s)| s.last_used_frame)
        .map(|(idx, _)| idx)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::{pass::Surface, STILL_FORMAT};
    use telperion_core::{mesh, presets::Preset};

    fn make_context(gpu: &Gpu) -> (Scene, Shadow, FoliagePipelines, wgpu::BindGroupLayout) {
        let surface = Surface {
            format: STILL_FORMAT,
            samples: 1,
        };
        let shadow = Shadow::new(gpu);
        let scene = Scene::new(gpu, surface, &shadow);
        let wind_layout = WindGpu::make_layout(gpu);
        let foliage_pipelines =
            FoliagePipelines::new(gpu, scene.layout(), &shadow, &wind_layout, surface);
        (scene, shadow, foliage_pipelines, wind_layout)
    }

    #[test]
    fn hero_pool_promotes_mesh_and_recipe_and_evicts_lru_non_wanted() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let (scene, shadow, pipelines, wind_layout) = make_context(&gpu);
        let mut f0 = Preset::OregonWhiteOak.parameters();
        f0.age = 10.0;
        let m0 = Arc::new(mesh::drawn(&f0).expect("tree 0"));
        let mut f1 = Preset::SilverBirch.parameters();
        f1.age = 10.0;
        let m1 = Arc::new(mesh::drawn(&f1).expect("tree 1"));
        let mut f2 = Preset::NorwaySpruce.parameters();
        f2.age = 10.0;

        let sources = [
            HeroSource::Mesh(m0),
            HeroSource::Mesh(m1),
            HeroSource::Recipe(Box::new(f2)),
        ];
        let lookup = |id: usize| sources.get(id).map(|s| (s, [0.0; 4]));

        let mut pool = HeroPool::with_capacity(2);
        assert!(pool.is_empty());

        // Frame 1: promote 0 and 1 from Arc<TreeMesh>.
        let n = pool
            .promote(
                &gpu,
                &scene,
                &shadow,
                &pipelines,
                &wind_layout,
                &[0, 1],
                lookup,
            )
            .expect("promote 0,1");
        assert_eq!(n, 2);
        assert_eq!(pool.len(), 2);
        assert!(pool.bytes() > 0);
        assert!(pool.get(0).is_some() && pool.get(1).is_some());
        assert!(
            pool.get(0).unwrap().wood_mid_shadow.is_some(),
            "promoted Hero slot should hold hierarchical StaticWood mid shadow"
        );

        // Frame 2: touch slot 0 so slot 1 becomes the LRU victim.
        let n = pool
            .promote(
                &gpu,
                &scene,
                &shadow,
                &pipelines,
                &wind_layout,
                &[0],
                lookup,
            )
            .expect("touch 0");
        assert_eq!(n, 0);

        // Frame 3: promote 2 (Recipe) while wanting [0, 2]; slot 1 must be evicted, 0 retained.
        let n = pool
            .promote(
                &gpu,
                &scene,
                &shadow,
                &pipelines,
                &wind_layout,
                &[0, 2],
                lookup,
            )
            .expect("promote 2");
        assert_eq!(n, 1);
        assert_eq!(pool.len(), 2);
        assert!(pool.get(0).is_some(), "wanted slot 0 must stay resident");
        assert!(pool.get(2).is_some(), "recipe slot 2 must be promoted");
        assert!(
            pool.get(1).is_none(),
            "LRU non-wanted slot 1 must be evicted"
        );

        // Frame 4: requesting more wanted slots than capacity never evicts another wanted slot.
        let n = pool
            .promote(
                &gpu,
                &scene,
                &shadow,
                &pipelines,
                &wind_layout,
                &[0, 2, 1],
                lookup,
            )
            .expect("over-capacity wanted");
        assert_eq!(n, 0);
        assert_eq!(pool.len(), 2);

        pool.clear();
        assert!(pool.is_empty());
        assert_eq!(pool.bytes(), 0);
    }
}
