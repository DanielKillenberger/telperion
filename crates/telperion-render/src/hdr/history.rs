//! One depth and one display colour per pixel of the previous forest view.
//! Only the camera rays move between pictures. Sampling offsets integrate
//! within a pixel, so the history itself stays on the centred grid.
use crate::{buffer::Owned, device::Gpu, later::Later, Camera};

#[derive(Default)]
struct Sequence {
    last: Option<(Camera, f32)>,
    phase: u8,
    stationary: u8,
}

impl Sequence {
    fn step(&mut self, camera: Camera, wind: f32) -> Option<Camera> {
        let (old, clock) = self.last.replace((camera, wind))?;
        if old == camera && wind == clock {
            self.stationary = self.stationary.saturating_add(1);
        } else {
            self.stationary = 0;
        }
        if self.stationary < 24 {
            self.phase = (self.phase + 1) % 8;
        }
        Some(old)
    }
}

pub(super) struct History {
    pub(super) current: wgpu::TextureView,
    colour: [wgpu::TextureView; 2],
    distance: [wgpu::TextureView; 2],
    inputs: [wgpu::BindGroup; 2],
    pose: Owned,
    pipeline: Later<wgpu::RenderPipeline>,
    sequence: Sequence,
    next: usize,
    pub(super) bytes: u64,
}

impl super::Hdr {
    pub(crate) fn reset_history(&mut self) {
        if let Some(h) = &mut self.history {
            h.sequence = Sequence::default();
        }
    }
}

#[cfg(any(test, target_arch = "wasm32"))]
impl super::Hdr {
    pub(crate) fn bind_history(&mut self, gpu: &Gpu) {
        if self.history.is_some() {
            return;
        }
        let targets = self.targets.as_ref().unwrap();
        let (w, h) = targets.size;
        let (layout, pipeline) = &*self.history_filter;
        let image = |label, format| {
            gpu.device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size: wgpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&Default::default())
        };
        let current = image("current forest", self.output.format);
        let colour = std::array::from_fn(|_| image("last forest", self.output.format));
        let distance =
            std::array::from_fn(|_| image("last distance", wgpu::TextureFormat::R16Float));
        let pose = Owned::create(
            gpu,
            &wgpu::BufferDescriptor {
                label: Some("forest reprojection"),
                size: 128,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            },
        );
        let inputs = std::array::from_fn(|i| {
            use wgpu::BindingResource::{Sampler, TextureView};
            let entries = [
                (0, TextureView(&current)),
                (1, TextureView(&colour[1 - i])),
                (2, Sampler(&self.sampler)),
                (5, TextureView(&targets.depth)),
                (8, pose.as_entire_binding()),
                (9, TextureView(&distance[1 - i])),
            ];
            gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("forest history"),
                layout,
                entries: &entries
                    .map(|(binding, resource)| wgpu::BindGroupEntry { binding, resource }),
            })
        });
        self.history = Some(History {
            current,
            colour,
            distance,
            pose,
            inputs,
            pipeline: pipeline.clone(),
            sequence: Sequence::default(),
            next: 0,
            bytes: u64::from(w) * u64::from(h) * 16 + 128,
        });
    }

    pub(crate) fn sample_view(
        &mut self,
        gpu: &Gpu,
        camera: Camera,
        wind: f32,
        offset: bool,
    ) -> Option<u8> {
        let h = self.history.as_mut()?;
        if offset {
            h.sequence = Sequence::default();
            return None;
        }
        let aspect = crate::pass::aspect_of(self.targets.as_ref().unwrap().size);
        let previous = h.sequence.step(camera, wind);
        let (right, up, ahead) = crate::scene::axes(&camera, aspect);
        let mut data = [0f32; 32];
        for (row, axis) in [camera.position, right, up, ahead].into_iter().enumerate() {
            data[row * 4..row * 4 + 3].copy_from_slice(&[
                axis.x as f32,
                axis.y as f32,
                axis.z as f32,
            ]);
        }
        data[3] = f32::from(previous.is_some());
        data[7] = camera.near as f32;
        data[11] = camera.far as f32;
        data[16..].copy_from_slice(&previous.unwrap_or(camera).view_projection(aspect));
        gpu.queue
            .write_buffer(&h.pose, 0, bytemuck::cast_slice(&data));
        h.next = 1 - h.next;
        Some(h.sequence.phase)
    }
}

impl History {
    pub(super) fn active(&self) -> bool {
        self.sequence.last.is_some()
    }
    pub(super) fn finish(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        end: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) {
        let views = [view, &self.colour[self.next], &self.distance[self.next]];
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("forest history"),
            color_attachments: &views.map(|view| {
                Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })
            }),
            depth_stencil_attachment: None,
            timestamp_writes: end,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.inputs[self.next], &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_stationary_forest_settles_and_wind_restarts_sampling() {
        let mut s = Sequence::default();
        let camera = crate::landscape::landscape_camera_at(0.);
        assert_eq!(s.step(camera, 0.), None);
        let phases = std::array::from_fn::<_, 8, _>(|_| {
            s.step(camera, 0.);
            s.phase
        });
        assert_eq!(phases, [1, 2, 3, 4, 5, 6, 7, 0]);
        for _ in 0..24 {
            s.step(camera, 0.);
        }
        let held = s.phase;
        s.step(camera, 0.);
        assert_eq!(held, s.phase);
        s.step(camera, 0.1);
        assert_ne!(held, s.phase);
    }
}
