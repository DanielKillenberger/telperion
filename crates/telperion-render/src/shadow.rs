//! The sun's own view of the subject: one depth map, written from where the
//! sun stands whenever what it sees changed, that every lit pass compares
//! against.
//!
//! The map stores depth alone. A foliage fragment rejects uncovered texels.
//! The map is fitted to what is on stage plus the shadow the sun's elevation
//! throws from it, never to the floor's full extent. Wood writes a radius
//! prefix; the crown writes a fixed stride at its coarsest level, scaled about
//! each surface's centre to preserve area. Neither caster set reads camera
//! selection. Placement reordering changes the subset; future vertex motion
//! must move the caster by the same rule as the visible surface.
use crate::material_atlas::MaterialAtlas;
use crate::{device::Gpu, later::Module, scene::DEPTH_FORMAT};

/// Where the sun stands and what its map covers, kept beside this file
/// rather than in it so neither outgrows the project's line rule.
mod fit;

pub use fit::{light, Light};

/// The map's edge in texels: one 16 MB depth texture (fn-383 Rung 2A).
/// Paired with 1x foliage casters and 5x5 hardware PCF, this resolves
/// fine canopy silhouettes without blocky texel expansion.
pub const RESOLUTION: u32 = 2_048;

/// The map, the sampler every lit shader compares through, and the light the
/// depth-only pipelines are drawn under.
pub struct Shadow {
    pub(crate) grid: crate::wind::grid::Grid,
    view: wgpu::TextureView,
    /// The map lit passes read in place of this one, joined with a host's
    /// (`forest::shade`).
    joined: Option<wgpu::TextureView>,
    sampler: wgpu::Sampler,
    /// The map itself, which only a host-side readback has any use for: the
    /// view keeps the texture alive for a frame on its own.
    #[cfg(not(target_arch = "wasm32"))]
    map: wgpu::Texture,
    sampled: wgpu::BindGroup,
    sampled_layout: wgpu::BindGroupLayout,
    light: crate::buffer::Owned,
    light_group: wgpu::BindGroup,
    light_layout: wgpu::BindGroupLayout,
    module: Module,
}

impl Shadow {
    pub fn new(gpu: &Gpu, atlas: &MaterialAtlas) -> Self {
        let map = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("shadow map"),
            size: wgpu::Extent3d {
                width: RESOLUTION,
                height: RESOLUTION,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            // The map stays single-sample whatever the frame is drawn at: a
            // comparison kernel samples this one depth field.
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = map.create_view(&Default::default());
        // Linear filtering on a comparison sampler is the hardware's own four
        // taps: one call, four texels, a soft edge rather than a staircase.
        let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: gpu.shadow_filter(),
            min_filter: gpu.shadow_filter(),
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let sampled_layout = crate::material_atlas::layout(
            gpu,
            &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        );
        let sampled = Self::sampled_group(gpu, &sampled_layout, &view, &sampler, atlas);

        let light = crate::buffer::Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("light"),
                size: size_of::<[f32; LIGHT_FLOATS]>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let grid = crate::wind::grid::Grid::new(gpu);
        let [domain, field, linear] = crate::wind::grid::Bindings::layout();
        let light_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("light"),
                entries: &[
                    wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    },
                    domain,
                    field,
                    linear,
                ],
            });
        let [domain, field, linear] = grid.bindings.entries();
        let light_group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("light"),
            layout: &light_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: light.as_entire_binding(),
                },
                domain,
                field,
                linear,
            ],
        });

        Self {
            grid,
            view,
            joined: None,
            sampler,
            #[cfg(not(target_arch = "wasm32"))]
            map,
            sampled,
            sampled_layout,
            light,
            light_group,
            light_layout,
            module: Module::new(gpu, "shadow", crate::shaders::shadow),
        }
    }

    fn sampled_group(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        view: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
        atlas: &MaterialAtlas,
    ) -> wgpu::BindGroup {
        atlas.group(
            gpu,
            layout,
            &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        )
    }
    pub(crate) fn rebind(&mut self, gpu: &Gpu, atlas: &MaterialAtlas) {
        self.sampled =
            Self::sampled_group(gpu, &self.sampled_layout, self.view(), &self.sampler, atlas);
    }
    /// The layout a lit pipeline samples the map through, and the one a
    /// depth-only pipeline is drawn under.
    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.sampled_layout
    }

    pub fn light_layout(&self) -> &wgpu::BindGroupLayout {
        &self.light_layout
    }

    /// The one shadow shader both subjects build their depth-only pipeline from.
    pub(crate) fn module(&self) -> &Module {
        &self.module
    }

    /// Stands the sun where the scene row puts it, for the frame about to be
    /// drawn.
    pub fn set_light(
        &self,
        gpu: &Gpu,
        light: &Light,
        stride: u32,
        enlarged: f32,
        shape: [f32; 4],
        reference: telperion_core::foliage::Reference,
        wind: [[f32; 4]; 4],
        contact_posed: bool,
        twig_slots: &crate::wind::TwigSlots,
        form: [f32; 2],
        pose: [f32; 2],
        phenology: [f32; 4],
    ) {
        write_light(
            gpu,
            &self.light,
            light,
            stride,
            enlarged,
            shape,
            reference,
            wind,
            1.0,
            contact_posed,
            twig_slots,
            form,
            pose,
            phenology,
        );
    }

    /// Opens the depth-only pass over the whole map, cleared to be drawn, or
    /// kept as the last frame left it where `clear` is false: a timed frame
    /// that reuses the map opens it so its pair is written all the same.
    /// Cleared, a view that casts nothing reads as open ground rather than as
    /// whatever the last frame left behind.
    pub fn begin<'encoder>(
        &self,
        encoder: &'encoder mut wgpu::CommandEncoder,
        clear: bool,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) -> wgpu::RenderPass<'encoder> {
        let load = if clear {
            wgpu::LoadOp::Clear(1.0)
        } else {
            wgpu::LoadOp::Load
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("shadow"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.view,
                depth_ops: Some(wgpu::Operations {
                    load,
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: timestamps,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_bind_group(0, &self.light_group, &[]);
        pass
    }

    /// Binds the map for a pass that is lit by it.
    pub fn bind(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_bind_group(2, &self.sampled, &[]);
    }

    /// The map a lit pass reads.
    pub(crate) fn view(&self) -> &wgpu::TextureView {
        self.joined.as_ref().unwrap_or(&self.view)
    }

    /// The map this sun's own casters are drawn into.
    pub(crate) fn drawn(&self) -> &wgpu::TextureView {
        &self.view
    }

    /// Lights every later pass through `joined`, once `rebind` has run.
    pub(crate) fn read_through(&mut self, joined: wgpu::TextureView) {
        self.joined = Some(joined);
    }

    pub(crate) fn sampler(&self) -> &wgpu::Sampler {
        &self.sampler
    }

    /// The map as the device holds it, a depth per texel, row by row. The
    /// device is waited on and 4 MB come back, so this belongs to a check or a
    /// record and never to a frame.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn depths(&self, gpu: &Gpu) -> Option<Vec<f32>> {
        let tight = RESOLUTION * size_of::<f32>() as u32;
        let padded =
            tight.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let readback = crate::buffer::Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("shadow readback"),
                size: u64::from(padded) * u64::from(RESOLUTION),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            },
        );
        let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("shadow readback"),
        });
        encoder.copy_texture_to_buffer(
            self.map.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(RESOLUTION),
                },
            },
            wgpu::Extent3d {
                width: RESOLUTION,
                height: RESOLUTION,
                depth_or_array_layers: 1,
            },
        );
        gpu.submit([encoder.finish()]);

        let (sender, receiver) = std::sync::mpsc::channel();
        readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let _ = sender.send(result);
            });
        gpu.device.poll(wgpu::PollType::wait_indefinitely()).ok()?;
        receiver.recv().ok()?.ok()?;
        let view = readback.slice(..).get_mapped_range().ok()?;
        let mut depths = Vec::with_capacity((RESOLUTION * RESOLUTION) as usize);
        for row in 0..RESOLUTION as usize {
            let start = row * padded as usize;
            depths.extend(
                view[start..start + tight as usize]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|word| f32::from_ne_bytes(*word)),
            );
        }
        drop(view);
        readback.unmap();
        Some(depths)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod kernel_test;

/// Floats in the light block: the sun's 52 (including phenology), then how many twig slots can
/// hold an impulse and the eight slots themselves.
const LIGHT_FLOATS: usize = 52 + 4 + 96;

/// Packs the 608-byte light uniform block read by `shadow.wgsl`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn light_uniform(
    light: &Light,
    stride: u32,
    enlarged: f32,
    shape: [f32; 4],
    reference: telperion_core::foliage::Reference,
    wind: [[f32; 4]; 4],
    wind_blend: f32,
    contact_posed: bool,
    twig_slots: &crate::wind::TwigSlots,
    form: [f32; 2],
    pose: [f32; 2],
    phenology: [f32; 4],
) -> [f32; LIGHT_FLOATS] {
    let mut uniform = [0.0f32; LIGHT_FLOATS];
    uniform[..16].copy_from_slice(&light.view_projection);
    uniform[16] = stride as f32;
    uniform[17] = enlarged;
    uniform[18] = wind_blend.clamp(0.0, 1.0);
    uniform[19] = f32::from(u8::from(contact_posed));
    uniform[20..24].copy_from_slice(&shape);
    uniform[24..28].copy_from_slice(&[
        reference.min.x as f32,
        reference.min.y as f32,
        reference.min.z as f32,
        pose[0],
    ]);
    uniform[28..32].copy_from_slice(&[
        reference.extent.x as f32,
        reference.extent.y as f32,
        reference.extent.z as f32,
        pose[1],
    ]);
    uniform[32..36].copy_from_slice(&wind[0]);
    uniform[36..40].copy_from_slice(&wind[1]);
    uniform[40..44].copy_from_slice(&wind[2]);
    uniform[44..48].copy_from_slice(&wind[3]);
    uniform[48..52].copy_from_slice(&phenology);
    uniform[52] = twig_slots.count as f32;
    uniform[53..55].copy_from_slice(&form);
    uniform[56..].copy_from_slice(bytemuck::cast_slice(&twig_slots.slots));
    uniform
}

/// Writes the 608-byte light uniform block into `buffer`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn write_light(
    gpu: &Gpu,
    buffer: &wgpu::Buffer,
    light: &Light,
    stride: u32,
    enlarged: f32,
    shape: [f32; 4],
    reference: telperion_core::foliage::Reference,
    wind: [[f32; 4]; 4],
    wind_blend: f32,
    contact_posed: bool,
    twig_slots: &crate::wind::TwigSlots,
    form: [f32; 2],
    pose: [f32; 2],
    phenology: [f32; 4],
) {
    let uniform = light_uniform(
        light,
        stride,
        enlarged,
        shape,
        reference,
        wind,
        wind_blend,
        contact_posed,
        twig_slots,
        form,
        pose,
        phenology,
    );
    gpu.queue
        .write_buffer(buffer, 0, bytemuck::cast_slice(&uniform));
}
