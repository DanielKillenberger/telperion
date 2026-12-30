//! The creek's mirror (fn-393): the valley drawn once more at half size and
//! one sample, from the eye reflected through the water's plane, which the
//! ground's water reads back at its own pixel. The mirror packs every
//! visible tree, the Heroes at their resident wood and foliage, so a tree on
//! the bank stands upside down in the creek beside its neighbours. It is
//! built with the sculpted ground and released with it; flat ground never
//! makes one.
use telperion_core::math::Vec3;
use wgpu::util::DeviceExt;

use crate::{
    buffer::Owned,
    device::Gpu,
    forest::{
        batch::{ForestBatch, MirrorPipelines, WoodDraws},
        foliage_select::FoliagePassState,
        sky::ForestSky,
    },
    pass::Surface,
    scene::{Scene, DEPTH_FORMAT},
    Camera,
};

mod record;
pub(super) use record::MirrorPlan;

/// The height of the water's plane the creek mirrors.
pub(crate) const WATER_PLANE: f64 = 0.0;
/// How far over the water the eye must stand for a mirror to be drawn.
const MIRROR_CLEARANCE: f64 = 0.15;

/// The eye and its aim reflected through the water's plane, the frame's
/// lens kept. Its picture is the true reflection turned upside down, which
/// the water undoes by reading it at `1 - v`.
pub(crate) fn mirrored(camera: &Camera) -> Camera {
    let flip = |p: Vec3| Vec3::new(p.x, 2.0 * WATER_PLANE - p.y, p.z);
    Camera {
        position: flip(camera.position),
        target: flip(camera.target),
        ..*camera
    }
}

/// Whether this eye stands over the water, where a mirror can be seen.
pub(crate) fn wants_mirror(camera: &Camera) -> bool {
    camera.position.y > WATER_PLANE + MIRROR_CLEARANCE
}

/// The half-size picture, its depth, and the group the water reads it by.
struct MirrorTarget {
    size: (u32, u32),
    _colour: wgpu::Texture,
    colour: wgpu::TextureView,
    _depth: wgpu::Texture,
    depth: wgpu::TextureView,
    info: Owned,
    group: wgpu::BindGroup,
}

pub(crate) struct PlanarReflection {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    format: wgpu::TextureFormat,
    _fallback: wgpu::Texture,
    _fallback_info: Owned,
    fallback_group: wgpu::BindGroup,
    target: Option<MirrorTarget>,
    scene_uniform: Owned,
    scene_group: wgpu::BindGroup,
    sky: ForestSky,
    pipelines: MirrorPipelines,
    /// Every visible tree's view-evaluated foliage (`FoliagePassState`) and packed coarse wood.
    pub(super) foliage: FoliagePassState,
    pub(super) wood_packs: Vec<WoodDraws>,
    pub(super) wood_key: Option<(u64, Vec<usize>)>,
    active: bool,
}

impl PlanarReflection {
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(super) fn expect(&self, optional: super::batch::Optional) {
        self.pipelines.expect(optional);
    }

    pub(crate) fn new(
        gpu: &Gpu,
        scene: &Scene,
        shadow_layout: &wgpu::BindGroupLayout,
        batch: &ForestBatch,
        surface: Surface,
    ) -> Self {
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("forest mirror"),
                entries: &[
                    entry(
                        0,
                        wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                    ),
                    entry(
                        1,
                        wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    ),
                    entry(
                        2,
                        wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                    ),
                ],
            });
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("forest mirror"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let fallback = texture(
            gpu,
            "forest mirror fallback",
            surface.format,
            (1, 1),
            wgpu::TextureUsages::TEXTURE_BINDING,
        );
        // Nought in every slot: no picture, so the water keeps its guess.
        let fallback_info = Owned::new(
            gpu,
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("forest mirror fallback info"),
                    contents: bytemuck::cast_slice(&[0.0f32; 4]),
                    usage: wgpu::BufferUsages::UNIFORM,
                }),
        );
        let fallback_view = fallback.create_view(&Default::default());
        let fallback_group = bind(gpu, &layout, &fallback_view, &sampler, &fallback_info);
        let (scene_uniform, scene_group) = scene.create_uniform_buffer(gpu, "forest mirror scene");
        Self {
            sky: ForestSky::new(gpu, scene.layout(), surface),
            pipelines: batch.mirror_pipelines(gpu, scene.layout(), shadow_layout, surface.format),
            layout,
            sampler,
            format: surface.format,
            _fallback: fallback,
            _fallback_info: fallback_info,
            fallback_group,
            target: None,
            scene_uniform,
            scene_group,
            foliage: FoliagePassState::new(gpu),
            wood_packs: Vec::new(),
            wood_key: None,
            active: false,
        }
    }

    /// The group the ground's water reads the mirror by (`@group(3)`).
    pub(crate) fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    /// The group the frame's water binds: this frame's picture, or none.
    pub(crate) fn group(&self) -> &wgpu::BindGroup {
        match (&self.target, self.active) {
            (Some(target), true) => &target.group,
            _ => &self.fallback_group,
        }
    }

    /// The frame's own sky, drawn at its sample count.
    pub(crate) fn sky(&self) -> &ForestSky {
        &self.sky
    }

    /// Stands the mirror up for a frame of `viewport`, sized to half of it,
    /// or stands it down for this frame.
    fn ready(&mut self, gpu: &Gpu, viewport: (u32, u32), wanted: bool) {
        self.active = wanted;
        if !wanted {
            return;
        }
        let mut mw = (viewport.0 / 2).max(1);
        let mut mh = (viewport.1 / 2).max(1);
        if mw > 960 || mh > 540 {
            let scale = (960.0 / f64::from(mw)).min(540.0 / f64::from(mh));
            mw = ((f64::from(mw) * scale).round() as u32).max(1);
            mh = ((f64::from(mh) * scale).round() as u32).max(1);
        }
        let size = (mw, mh);
        if self.target.as_ref().is_none_or(|t| t.size != size) {
            self.target = Some(make_target(
                gpu,
                &self.layout,
                &self.sampler,
                self.format,
                size,
            ));
        }
        if let Some(target) = &self.target {
            let info = [
                1.0 / viewport.0.max(1) as f32,
                1.0 / viewport.1.max(1) as f32,
                1.0,
                WATER_PLANE as f32,
            ];
            gpu.queue
                .write_buffer(&target.info, 0, bytemuck::cast_slice(&info));
        }
    }

    /// Whether this frame draws a mirror.
    pub(crate) fn active(&self) -> bool {
        self.active && self.target.is_some()
    }

    /// Lets the picture and the packs go when the ground does.
    pub(crate) fn release(&mut self) {
        self.target = None;
        self.clear_packs();
        self.active = false;
    }

    pub(crate) fn clear_packs(&mut self) {
        self.foliage.clear();
        self.wood_packs.clear();
        self.wood_key = None;
    }

    /// Bytes the mirror holds on the device while the ground stands.
    pub(crate) fn bytes(&self) -> u64 {
        let picture = self.target.as_ref().map_or(0, |t| {
            // A texel of colour at its format's size and four bytes of depth.
            let colour = u64::from(self.format.block_copy_size(None).unwrap_or(4));
            u64::from(t.size.0) * u64::from(t.size.1) * (colour + 4) + t.info.size()
        });
        let wood: u64 = self.wood_packs.iter().map(WoodDraws::bytes).sum();
        picture + self.scene_uniform.size() + wood + self.foliage.bytes()
    }
}

fn texture(
    gpu: &Gpu,
    label: &str,
    format: wgpu::TextureFormat,
    size: (u32, u32),
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

fn bind(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
    info: &wgpu::Buffer,
) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("forest mirror"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: info.as_entire_binding(),
            },
        ],
    })
}

fn make_target(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    format: wgpu::TextureFormat,
    size: (u32, u32),
) -> MirrorTarget {
    let colour = texture(
        gpu,
        "forest mirror",
        format,
        size,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    );
    let depth = texture(
        gpu,
        "forest mirror depth",
        DEPTH_FORMAT,
        size,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
    );
    let info = Owned::create(
        gpu,
        &wgpu::BufferDescriptor {
            label: Some("forest mirror info"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        },
    );
    let colour_view = colour.create_view(&Default::default());
    let group = bind(gpu, layout, &colour_view, sampler, &info);
    MirrorTarget {
        size,
        depth: depth.create_view(&Default::default()),
        _colour: colour,
        colour: colour_view,
        _depth: depth,
        info,
        group,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mirrored_eye_stands_as_far_under_the_water_as_the_eye_stands_over_it() {
        let camera = Camera {
            position: Vec3::new(3.0, 6.5, -2.0),
            target: Vec3::new(-1.0, 4.0, 9.0),
            field_of_view: 50.0,
            near: 0.3,
            far: 900.0,
        };
        let mirror = mirrored(&camera);
        assert_eq!(mirror.position, Vec3::new(3.0, -6.5, -2.0));
        assert_eq!(mirror.target, Vec3::new(-1.0, -4.0, 9.0));
        assert_eq!(
            (mirror.field_of_view, mirror.near, mirror.far),
            (50.0, 0.3, 900.0)
        );
        assert!(wants_mirror(&camera));
        let low = Camera {
            position: Vec3::new(0.0, 0.1, 0.0),
            ..camera
        };
        assert!(!wants_mirror(&low));
    }
}
