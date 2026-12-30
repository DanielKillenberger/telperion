//! The graded picture between a supersampled forest and its canvas.
use super::{open, Hdr, Output};
use crate::{device::Gpu, later::Later};

pub(super) struct Picture {
    pub size: (u32, u32),
    view: wgpu::TextureView,
    source: wgpu::BindGroup,
    pipeline: Later<wgpu::RenderPipeline>,
}

impl Hdr {
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn set_backing(&mut self, gpu: &Gpu, size: (u32, u32)) {
        let (layout, pipeline) = &*self.filter;
        let view = gpu
            .device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("forest backing"),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.output.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let source = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("forest backing"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        self.backing = Some(Picture {
            size,
            view,
            source,
            pipeline: pipeline.clone(),
        });
    }

    pub(crate) fn backing_size(&self, display: (u32, u32)) -> (u32, u32) {
        self.backing.as_ref().map_or(display, |p| p.size)
    }
}

impl Picture {
    /// Keep the sample count unchanged. Only the final, single-sample
    /// destination changes from the canvas to our larger sRGB texture.
    pub(super) fn target<'a>(&'a self, mut target: Output<'a>) -> Output<'a> {
        *target.resolve.as_mut().unwrap_or(&mut target.colour) = &self.view;
        target
    }

    pub(super) fn finish(&self, encoder: &mut wgpu::CommandEncoder, canvas: &wgpu::TextureView) {
        let mut pass = open(
            encoder,
            "forest display",
            canvas,
            None,
            wgpu::LoadOp::Clear(wgpu::Color::BLACK),
            None,
            wgpu::StoreOp::Store,
            None,
        );
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.source, &[]);
        pass.draw(0..3, 0..1);
    }
}
