//! Shared material cache for one Hero or all live trees in a forest.
//! A key is the evaluator's actual f32 input, never a species or seed.
mod bark;
mod leaf;
mod pair;

use crate::{
    device::{Gpu, RenderError, Result},
    later::{Later, Module},
};
pub(crate) use leaf::{anatomy, Anatomy};
use pair::Pair;
use telperion_core::material::MaterialParams;

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn test_gpu() -> Option<Gpu> {
    match pollster::block_on(Gpu::request(None)) {
        Ok(gpu) => Some(gpu),
        Err(error @ (RenderError::WebGpuUnavailable(_) | RenderError::FallbackOnly { .. })) => {
            eprintln!("skipped: {error}");
            None
        }
        Err(error) => panic!("the device was there and still refused: {error}"),
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Inputs<const N: usize = 16> {
    values: [f32; N],
    // CPU identity only. Never sent to WGSL.
    geometry: u64,
}
pub(crate) type Layers = [u32; 2];

struct Slot<const N: usize> {
    inputs: Inputs<N>,
    users: usize,
}

struct Cache<const N: usize = 16> {
    slots: Vec<Slot<N>>,
    reserved: u32,
    /// The layers whose texels are not their inputs' yet, with those inputs.
    stale: Vec<(u32, [f32; N])>,
    pair: Pair,
    pipeline: Later<wgpu::ComputePipeline>,
    bark_graph: Option<bark::Graph>,
    sampler: wgpu::Sampler,
}

/// One of the bakes' programs, by its entry point.
fn baking(gpu: &Gpu, module: &Module, entry: &'static str) -> Later<wgpu::ComputePipeline> {
    let module = module.clone();
    Later::compute(
        gpu,
        entry,
        Box::new(move |told| {
            told(&wgpu::ComputePipelineDescriptor {
                label: Some(entry),
                layout: None,
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        }),
    )
}

impl<const N: usize> Cache<N> {
    fn new(gpu: &Gpu, shader: fn() -> String, mode: wgpu::AddressMode) -> Self {
        Self::with_pair(gpu, shader, mode, Pair::new(gpu, 1), 4, false)
    }

    fn with_pair(
        gpu: &Gpu,
        shader: fn() -> String,
        mode: wgpu::AddressMode,
        pair: Pair,
        anisotropy_clamp: u16,
        multipass_bark: bool,
    ) -> Self {
        let module = Module::new(gpu, "material bake", shader);
        let entry = if multipass_bark {
            "bake_height"
        } else {
            "bake"
        };
        let pipeline = baking(gpu, &module, entry);
        let bark_graph = multipass_bark.then(|| bark::Graph::new(gpu, &module));
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("material atlas"),
            address_mode_u: mode,
            address_mode_v: mode,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            // All three filters are linear. wgpu-core clamps this to one
            // on devices without ANISOTROPIC_FILTERING.
            anisotropy_clamp,
            ..Default::default()
        });
        Self {
            slots: Vec::new(),
            reserved: 0,
            stale: Vec::new(),
            pair,
            pipeline,
            bark_graph,
            sampler,
        }
    }

    /// Has `layer` baked before the next frame samples it.
    fn restate(&mut self, layer: u32, inputs: [f32; N]) {
        self.stale.retain(|(stale, _)| *stale != layer);
        self.stale.push((layer, inputs));
    }

    fn resize(&mut self, gpu: &Gpu, layers: u32) {
        self.pair.resize(gpu, layers);
        self.stale.clear();
    }

    fn reserve(&mut self, gpu: &Gpu, count: usize) -> bool {
        let limit = gpu.device.limits().max_texture_array_layers as usize;
        self.reserved = self.reserved.max(count.min(limit) as u32);
        self.refit(gpu, self.reserved.max(self.pair.layers()))
    }

    fn refit(&mut self, gpu: &Gpu, count: u32) -> bool {
        if self.pair.layers() == count {
            return false;
        }
        self.resize(gpu, count);
        let live = self.slots.iter().enumerate().filter(|(_, s)| s.users > 0);
        self.stale = live.map(|(i, s)| (i as u32, s.inputs.values)).collect();
        true
    }

    fn bake(&mut self, gpu: &Gpu) {
        if self.stale.is_empty() {
            return;
        }
        if let Some(graph) = &self.bark_graph {
            graph.bake(gpu, &self.pipeline, &self.pair, &self.stale);
        } else {
            for (layer, inputs) in &self.stale {
                self.pair.bake(gpu, &self.pipeline, *layer, inputs);
            }
        }
        self.stale.clear();
    }

    // Resolve both indices before packing a tree. Commit only after the
    // fallible arena uploads, so a rejected tree owns no atlas resources.
    fn index(&self, inputs: &Inputs<N>, old: Option<u32>) -> u32 {
        self.slots
            .iter()
            .position(|s| s.users > 0 && s.inputs == *inputs)
            .or_else(|| {
                self.slots
                    .iter()
                    .enumerate()
                    .position(|(i, s)| s.users == 0 || (old == Some(i as u32) && s.users == 1))
            })
            .unwrap_or(self.slots.len()) as u32
    }

    fn commit(&mut self, gpu: &Gpu, inputs: Inputs<N>, old: Option<u32>, layer: u32) -> bool {
        if let Some(id) = old {
            self.slots[id as usize].users -= 1;
        }
        if layer as usize == self.slots.len() {
            self.slots.push(Slot { inputs, users: 0 });
        }
        let slot = &mut self.slots[layer as usize];
        let dirty = slot.users == 0 && (slot.inputs != inputs || old != Some(layer));
        slot.inputs = inputs;
        slot.users += 1;
        while self.slots.last().is_some_and(|s| s.users == 0) {
            self.slots.pop();
        }
        // Amortize reallocations while retaining the actual device ceiling.
        let used = self.slots.len() as u32;
        let count = if used <= self.reserved {
            self.reserved
        } else {
            used.next_power_of_two()
                .min(gpu.device.limits().max_texture_array_layers)
        };
        if self.refit(gpu, count) {
            return true;
        }
        if dirty {
            self.restate(layer, inputs.values);
        }
        false
    }
}

pub(crate) struct MaterialAtlas {
    bark: Cache,
    leaf: Cache<24>,
    pub cutout: wgpu::BindGroup,
    /// Trunk carvings drawn through the same group as the bark (`carving.rs`).
    pub carvings: crate::carving::Carvings,
}

pub(crate) struct Assignment {
    pub layers: Layers,
    old: Option<Layers>,
    bark: Inputs,
    leaf: Inputs<24>,
}

impl MaterialAtlas {
    pub fn new(gpu: &Gpu) -> Self {
        let leaf = Cache::new(
            gpu,
            crate::shaders::leaf_bake,
            wgpu::AddressMode::ClampToEdge,
        );
        let cutout = Self::cutout_group(gpu, &leaf);
        Self {
            bark: Cache::with_pair(
                gpu,
                crate::shaders::bark_bake,
                wgpu::AddressMode::Repeat,
                Pair::with_edge(gpu, 1, pair::EDGE),
                8,
                true,
            ),
            leaf,
            cutout,
            carvings: crate::carving::Carvings::new(gpu),
        }
    }

    /// Bakes what went up since the last frame, for the one about to sample
    /// it. An upload only records it: on a page the programs may still be
    /// compiling then, and a frame waits for them.
    pub fn bake(&mut self, gpu: &Gpu) {
        self.bark.bake(gpu);
        self.leaf.bake(gpu);
    }

    /// The programs every tree's bark and leaf are baked by.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn programs(&self) -> impl Iterator<Item = &dyn crate::later::Needed> {
        let graph = self.bark.bark_graph.iter().flat_map(bark::Graph::programs);
        [&self.leaf.pipeline, &self.bark.pipeline]
            .map(|p| p as &dyn crate::later::Needed)
            .into_iter()
            .chain(graph)
    }

    pub fn assign(
        &self,
        gpu: &Gpu,
        m: &MaterialParams,
        blade: Anatomy,
        old: Option<Layers>,
    ) -> Result<Assignment> {
        let bark = bark::inputs(m);
        let leaf = leaf::inputs(m, blade);
        let layers = [
            self.bark.index(&bark, old.map(|v| v[0])),
            self.leaf.index(&leaf, old.map(|v| v[1])),
        ];
        let limit = gpu.device.limits().max_texture_array_layers;
        for (buffer, index, pair) in [
            ("bark atlas", layers[0], &self.bark.pair),
            ("leaf atlas", layers[1], &self.leaf.pair),
        ] {
            if index >= limit {
                return Err(RenderError::Oversize {
                    buffer,
                    bytes: (u64::from(index) + 1) * pair.layer_bytes(),
                    limit: u64::from(limit) * pair.layer_bytes(),
                });
            }
        }
        Ok(Assignment {
            layers,
            old,
            bark,
            leaf,
        })
    }

    /// True if the sampled bind groups must be rebuilt.
    pub fn commit(&mut self, gpu: &Gpu, a: Assignment) -> bool {
        let bark = self
            .bark
            .commit(gpu, a.bark, a.old.map(|v| v[0]), a.layers[0]);
        let leaf = self
            .leaf
            .commit(gpu, a.leaf, a.old.map(|v| v[1]), a.layers[1]);
        if leaf {
            self.cutout = Self::cutout_group(gpu, &self.leaf);
        }
        bark || leaf
    }

    /// After a stand has grown, return the unused tail of each array.
    /// Keep the indices of the live layers, including any holes among them.
    pub fn trim(&mut self, gpu: &Gpu) -> bool {
        self.bark.reserved = 0;
        self.leaf.reserved = 0;
        let bark = self.bark.refit(gpu, self.bark.slots.len().max(1) as u32);
        let leaf = self.leaf.refit(gpu, self.leaf.slots.len().max(1) as u32);
        if leaf {
            self.cutout = Self::cutout_group(gpu, &self.leaf);
        }
        bark || leaf
    }

    /// Count potential surfaces without claiming slots. The shoot can turn
    /// a single blade into a compound leaf or a spray, so compare its plan
    /// inputs here. Assignment still uses the actual grown anatomy.
    pub fn reserve(&mut self, gpu: &Gpu, families: &[telperion_core::Family]) -> bool {
        let mut bark = Vec::new();
        let mut leaf = Vec::new();
        for family in families {
            let material = family.drawn_material();
            let b = bark::inputs(&material);
            if !bark.contains(&b) {
                bark.push(b);
            }
            let plan = family.applied();
            let l = (
                leaf::inputs(&material, Anatomy::default()),
                plan.element,
                plan.canopy,
                plan.traits.to_traits(),
            );
            if !leaf.contains(&l) {
                leaf.push(l);
            }
        }
        let bark = self.bark.reserve(gpu, bark.len());
        let leaf = self.leaf.reserve(gpu, leaf.len());
        if leaf {
            self.cutout = Self::cutout_group(gpu, &self.leaf);
        }
        bark || leaf
    }

    /// The standalone renderer has one live subject, always at (0,0).
    pub fn hero(&mut self, gpu: &Gpu, m: &MaterialParams, blade: Anatomy) {
        let old = (!self.bark.slots.is_empty()).then_some(0);
        self.bark.commit(gpu, bark::inputs(m), old, 0);
        self.leaf.commit(gpu, leaf::inputs(m, blade), old, 0);
    }

    pub fn clear(&mut self, gpu: &Gpu) {
        fn reset<const N: usize>(cache: &mut Cache<N>, gpu: &Gpu) {
            cache.slots.clear();
            cache.reserved = 0;
            cache.resize(gpu, 1);
            cache.restate(0, [0.; N]);
        }
        reset(&mut self.bark, gpu);
        reset(&mut self.leaf, gpu);
        self.cutout = Self::cutout_group(gpu, &self.leaf);
        self.carvings.clear_all(gpu);
    }

    // During shadow writes the usual scene group would alias the depth target.
    pub fn cutout_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
        gpu.device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("leaf cutout"),
                entries: &[Self::layout_entries()[3]],
            })
    }

    fn cutout_group(gpu: &Gpu, leaf: &Cache<24>) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("leaf cutout"),
            layout: &Self::cutout_layout(gpu),
            entries: &[wgpu::BindGroupEntry {
                binding: 7,
                resource: wgpu::BindingResource::TextureView(&leaf.pair.views[1]),
            }],
        })
    }

    pub fn live_layers(&self) -> [usize; 2] {
        fn live<const N: usize>(cache: &Cache<N>) -> usize {
            cache.slots.iter().filter(|s| s.users > 0).count()
        }
        [live(&self.bark), live(&self.leaf)]
    }

    pub fn bytes(&self) -> u64 {
        [&self.bark.pair, &self.leaf.pair]
            .into_iter()
            .map(|pair| u64::from(pair.layers()) * pair.layer_bytes())
            .sum::<u64>()
            + self.carvings.bytes()
    }

    fn layout_entries() -> [wgpu::BindGroupLayoutEntry; 6] {
        std::array::from_fn(|i| wgpu::BindGroupLayoutEntry {
            binding: i as u32 + 4,
            // Expose bark height atlas (4) and repeat sampler (8) to vertex shaders
            // for close-up hero trunk/root silhouette displacement; keep leaf fragment-only.
            visibility: if matches!(i, 0 | 4) {
                wgpu::ShaderStages::VERTEX_FRAGMENT
            } else {
                wgpu::ShaderStages::FRAGMENT
            },
            ty: if i < 4 {
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                }
            } else {
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
            },
            count: None,
        })
    }

    fn entries(&self) -> [wgpu::BindGroupEntry<'_>; 6] {
        use wgpu::BindingResource::{Sampler, TextureView};
        let resources = [
            TextureView(&self.bark.pair.views[0]),
            TextureView(&self.bark.pair.views[1]),
            TextureView(&self.leaf.pair.views[0]),
            TextureView(&self.leaf.pair.views[1]),
            Sampler(&self.bark.sampler),
            Sampler(&self.leaf.sampler),
        ];
        std::array::from_fn(|i| wgpu::BindGroupEntry {
            binding: i as u32 + 4,
            resource: resources[i].clone(),
        })
    }
}

pub fn layout(gpu: &Gpu, shadow: &[wgpu::BindGroupLayoutEntry]) -> wgpu::BindGroupLayout {
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow and material atlas"),
            entries: &[
                shadow,
                &MaterialAtlas::layout_entries(),
                &crate::carving::Carvings::layout_entries(),
            ]
            .concat(),
        })
}

impl MaterialAtlas {
    pub fn group(
        &self,
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        shadow: &[wgpu::BindGroupEntry<'_>],
    ) -> wgpu::BindGroup {
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow and material atlas"),
            layout,
            entries: &[shadow, &self.entries(), &self.carvings.entries()].concat(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{foliage::Element, math::Vec3};

    #[test]
    fn only_surface_inputs_select_a_layer() {
        let mut e = Element {
            positions: vec![Vec3::ZERO, Vec3::X, Vec3::Y],
            ..Default::default()
        };
        let mut m = MaterialParams::default();
        let original = anatomy(&e).unwrap();
        let b = bark::inputs(&m);
        let l = leaf::inputs(&m, original);
        m.bark_red += 0.01;
        m.lichen_green += 0.01;
        m.leaf_front_red += 0.01;
        m.transmission_blue += 0.01;
        assert!(b == bark::inputs(&m));
        assert!(l == leaf::inputs(&m, original));
        m.plate_scale += 0.01;
        assert!(b != bark::inputs(&m));
        assert!(l == leaf::inputs(&m, original));
        let b = bark::inputs(&m);
        m.vein_scale += 0.01;
        assert!(b == bark::inputs(&m));
        assert!(l != leaf::inputs(&m, original));

        e.level_indices.push(1);
        let current = leaf::inputs(&m, original);
        assert!(current == leaf::inputs(&m, anatomy(&e).unwrap()));
        // Same bounding box, different anatomy. The cache distinguishes
        // the two without sending their identities to the compute shader.
        e.positions[0].x += 0.01;
        let next = leaf::inputs(&m, anatomy(&e).unwrap());
        assert!(current != next);
        assert_eq!(current.values, next.values);
    }

    #[test]
    fn bake_receives_only_continuous_vectors_and_two_single_slice_outputs() {
        for (source, max_globals, bytes) in [
            (crate::shaders::bark_bake(), 8usize, 64),
            (crate::shaders::leaf_bake(), 3usize, 96),
        ] {
            let module = naga::front::wgsl::parse_str(&source).unwrap();
            assert_eq!(module.global_variables.len(), max_globals);
            for (_, var) in module.global_variables.iter() {
                let binding = var.binding.as_ref().unwrap();
                assert!(matches!(binding.group, 0 | 1));
                match &module.types[var.ty].inner {
                    naga::TypeInner::Struct { members, span } => {
                        assert_eq!(binding.group, 0);
                        assert_eq!(binding.binding, 0);
                        assert_eq!(*span, bytes);
                        for member in members {
                            assert!(matches!(
                                module.types[member.ty].inner,
                                naga::TypeInner::Vector {
                                    size: naga::VectorSize::Quad,
                                    scalar: naga::Scalar::F32
                                }
                            ));
                        }
                    }
                    naga::TypeInner::Image {
                        arrayed: false,
                        dim: naga::ImageDimension::D2,
                        ..
                    } => {
                        if binding.group == 0 {
                            assert!(matches!(binding.binding, 1 | 2));
                        } else {
                            assert!(matches!(binding.binding, 0..=4));
                        }
                    }
                    _ => panic!("unexpected material bake input"),
                }
            }
        }
    }
}
