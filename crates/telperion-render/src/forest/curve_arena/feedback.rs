//! Async indirect draw and capacity-demand feedback readback for `TessellateSlot`.

use std::sync::{Arc, Mutex};

use crate::{buffer::Owned, device::Gpu};

pub(super) const DRAW_ARGS_BYTES: u64 = 32;
const FEEDBACK_HEADROOM: f64 = 1.25;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum CopyState {
    #[default]
    Idle,
    Queued,
    Mapping,
}

/// Async staging readback of `draw_args` (`[drawn_indices, ..., demand_verts, demand_indices]`).
pub(super) struct CurveFeedback {
    staging: Owned,
    copy: CopyState,
    mapped: Arc<Mutex<Option<bool>>>,
    last_drawn_indices: u32,
    cap_vertices: u64,
    cap_indices: u64,
    last_max_v: u64,
    last_max_i: u64,
}

impl CurveFeedback {
    pub(super) fn new(gpu: &Gpu) -> Self {
        Self {
            staging: Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label: Some("forest curve feedback"),
                    size: DRAW_ARGS_BYTES,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                },
            ),
            copy: CopyState::Idle,
            mapped: Arc::default(),
            last_drawn_indices: 0,
            cap_vertices: 0,
            cap_indices: 0,
            last_max_v: 0,
            last_max_i: 0,
        }
    }

    pub(super) fn bytes(&self) -> u64 {
        self.staging.size()
    }

    #[cfg(test)]
    pub(super) fn caps(&self) -> (u64, u64) {
        (self.cap_vertices, self.cap_indices)
    }

    pub(super) fn cap_vertices(&self) -> u64 {
        self.cap_vertices
    }

    pub(super) fn cap_indices(&self) -> u64 {
        self.cap_indices
    }

    pub(super) fn last_drawn_indices(&self) -> u32 {
        self.last_drawn_indices
    }

    pub(super) fn set_idle(&mut self) {
        self.last_drawn_indices = 0;
    }

    pub(super) fn record_limits(&mut self, max_v: u32, max_i: u32) {
        self.last_max_v = u64::from(max_v);
        self.last_max_i = u64::from(max_i);
    }

    pub(super) fn copy(&mut self, encoder: &mut wgpu::CommandEncoder, draw_args: &wgpu::Buffer) {
        if self.copy == CopyState::Idle {
            encoder.copy_buffer_to_buffer(draw_args, 0, &self.staging, 0, DRAW_ARGS_BYTES);
            self.copy = CopyState::Queued;
        }
    }

    pub(super) fn map(&mut self) {
        if self.copy != CopyState::Queued {
            return;
        }
        self.copy = CopyState::Mapping;
        let mapped = self.mapped.clone();
        self.staging
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |res| {
                *mapped.lock().unwrap_or_else(|e| e.into_inner()) = Some(res.is_ok());
            });
    }

    /// Consumes a completed readback if ready. Returns `true` when demand exceeded
    /// the dispatched output capacities and grew `cap_vertices` / `cap_indices`.
    pub(super) fn read(&mut self, gpu: &Gpu) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if self.copy == CopyState::Mapping {
            let _ = gpu.device.poll(wgpu::PollType::Poll);
        }
        #[cfg(target_arch = "wasm32")]
        let _ = gpu;
        let done = self.mapped.lock().unwrap_or_else(|e| e.into_inner()).take();
        let Some(ok) = done else { return false };
        self.copy = CopyState::Idle;
        if !ok {
            return false;
        }
        let Ok(view) = self.staging.slice(..).get_mapped_range() else {
            self.staging.unmap();
            return false;
        };
        let words: [u32; 8] = bytemuck::pod_read_unaligned(&view[..32]);
        drop(view);
        self.staging.unmap();
        self.last_drawn_indices = words[0];
        let demand_v = u64::from(words[5]);
        let demand_i = u64::from(words[6]);
        let overflowed = demand_v > self.last_max_v || demand_i > self.last_max_i;
        let grown_v = (demand_v as f64 * FEEDBACK_HEADROOM).ceil() as u64;
        let grown_i = (demand_i as f64 * FEEDBACK_HEADROOM).ceil() as u64;
        self.cap_vertices = self.cap_vertices.max(grown_v);
        self.cap_indices = self.cap_indices.max(grown_i);
        overflowed
    }

    pub(super) fn read_blocking(&mut self, gpu: &Gpu) -> u32 {
        if self.copy == CopyState::Queued {
            self.map();
        }
        if self.copy == CopyState::Mapping {
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            let _ = self.read(gpu);
        }
        self.last_drawn_indices
    }
}
