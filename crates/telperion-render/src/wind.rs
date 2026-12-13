//! The wind's limb poses on the device: one storage buffer of `LimbPose` the
//! wood, foliage and shadow shaders read. The solver that writes the poses is
//! `telperion_core::wind`, the one every consumer shares; at rest the buffer
//! holds one 80-byte identity pose.

pub use telperion_core::wind::{Contact, LimbPose, WindSolver};

use crate::{
    buffer::{self, Held},
    device::Gpu,
};

/// Shared GPU limb pose storage buffer and bind group (`@binding(0)`).
pub struct WindGpu {
    layout: wgpu::BindGroupLayout,
    limbs: Option<Held>,
    group: wgpu::BindGroup,
}

impl WindGpu {
    pub(crate) fn make_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
        gpu.device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("wind limbs"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            })
    }

    pub fn new(gpu: &Gpu) -> Self {
        Self::with_layout(gpu, Self::make_layout(gpu))
    }

    pub(crate) fn with_layout(gpu: &Gpu, layout: wgpu::BindGroupLayout) -> Self {
        let mut limbs = None;
        buffer::write(
            gpu,
            &mut limbs,
            "wind limb poses",
            wgpu::BufferUsages::STORAGE,
            bytemuck::bytes_of(&LimbPose::IDENTITY),
        );
        let group = make_group(gpu, &layout, limbs.as_ref().unwrap().buffer());
        Self {
            layout,
            limbs,
            group,
        }
    }

    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    pub fn group(&self) -> &wgpu::BindGroup {
        &self.group
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.limbs.as_ref().map_or(0, |h| h.buffer().size())
    }

    pub fn upload(&mut self, gpu: &Gpu, poses: &[LimbPose]) {
        let slice = if poses.is_empty() {
            std::slice::from_ref(&LimbPose::IDENTITY)
        } else {
            poses
        };
        let prev_size = self.limbs.as_ref().map(|h| h.buffer().size());
        buffer::write(
            gpu,
            &mut self.limbs,
            "wind limb poses",
            wgpu::BufferUsages::STORAGE,
            bytemuck::cast_slice(slice),
        );
        if self.limbs.as_ref().map(|h| h.buffer().size()) != prev_size {
            self.group = make_group(gpu, &self.layout, self.limbs.as_ref().unwrap().buffer());
        }
    }
}

fn make_group(gpu: &Gpu, layout: &wgpu::BindGroupLayout, buffer: &wgpu::Buffer) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("wind limbs"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    })
}
