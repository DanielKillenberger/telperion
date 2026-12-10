//! Async output-capacity feedback readback for `ForestFoliageSelector`.

use std::sync::{Arc, Mutex};

use crate::{buffer::Owned, device::Gpu};

pub(super) const CURSOR_BYTES: u64 = 8;
const FEEDBACK_HEADROOM: f64 = 1.25;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum CopyState {
    #[default]
    Idle,
    Queued,
    Mapping,
}

/// Async staging readback of `global_cursor` (`[total_demand_instances, drawn_triangles]`).
pub(super) struct FoliageFeedback {
    staging: Owned,
    copy: CopyState,
    needs_copy: bool,
    pending_growth: bool,
    mapped: Arc<Mutex<Option<bool>>>,
    has_readback: bool,
    last_drawn_instances: u32,
    last_drawn_tris: u32,
    demand_instances: u64,
    cap_instances: u64,
    last_max_output: u64,
}

impl FoliageFeedback {
    pub(super) fn new(gpu: &Gpu) -> Self {
        Self {
            staging: Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label: Some("forest foliage feedback"),
                    size: CURSOR_BYTES,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                },
            ),
            copy: CopyState::Idle,
            needs_copy: false,
            pending_growth: false,
            mapped: Arc::default(),
            has_readback: false,
            last_drawn_instances: 0,
            last_drawn_tris: 0,
            demand_instances: 0,
            cap_instances: 0,
            last_max_output: 0,
        }
    }

    pub(super) fn bytes(&self) -> u64 {
        self.staging.size()
    }

    pub(super) fn demand_instances(&self) -> u64 {
        self.demand_instances
    }

    pub(super) fn cap_instances(&self) -> u64 {
        self.cap_instances
    }

    pub(super) fn set_idle(&mut self) {
        self.has_readback = false;
        self.last_drawn_instances = 0;
        self.last_drawn_tris = 0;
        self.demand_instances = 0;
        self.needs_copy = false;
        self.pending_growth = false;
    }

    pub(super) fn invalidate_counts(&mut self) {
        self.has_readback = false;
    }

    pub(super) fn last_drawn_counts(&self) -> Option<(u32, u32)> {
        self.has_readback
            .then_some((self.last_drawn_instances, self.last_drawn_tris))
    }

    pub(super) fn record_limit(&mut self, max_output: u32) {
        self.last_max_output = u64::from(max_output);
    }

    pub(super) fn request_copy(&mut self) {
        self.needs_copy = true;
    }

    pub(super) fn take_growth(&mut self) -> bool {
        std::mem::take(&mut self.pending_growth)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn has_pending_growth(&self) -> bool {
        self.pending_growth
    }

    pub(super) fn copy(&mut self, encoder: &mut wgpu::CommandEncoder, cursor: &wgpu::Buffer) {
        if self.needs_copy && self.copy == CopyState::Idle {
            encoder.copy_buffer_to_buffer(cursor, 0, &self.staging, 0, CURSOR_BYTES);
            self.copy = CopyState::Queued;
            self.needs_copy = false;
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
    /// the dispatched output capacity and sets `pending_growth` for `prepare`.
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
        let words: [u32; 2] = bytemuck::pod_read_unaligned(&view[..8]);
        drop(view);
        self.staging.unmap();
        let demand = u64::from(words[0]);
        self.demand_instances = demand;
        self.last_drawn_instances = demand.min(self.last_max_output) as u32;
        self.last_drawn_tris = words[1];
        self.has_readback = true;
        let overflowed = demand > self.last_max_output;
        let grown = (demand as f64 * FEEDBACK_HEADROOM).ceil() as u64;
        self.cap_instances = self.cap_instances.max(grown);
        self.pending_growth |= overflowed;
        overflowed
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn read_blocking(&mut self, gpu: &Gpu, cursor: &wgpu::Buffer) -> (u32, u32) {
        if self.copy == CopyState::Queued {
            self.map();
        }
        if self.copy == CopyState::Mapping {
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            let _ = self.read(gpu);
        }
        if self.needs_copy && self.copy == CopyState::Idle {
            let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("forest foliage feedback blocking copy"),
            });
            self.copy(&mut encoder, cursor);
            gpu.submit([encoder.finish()]);
            self.map();
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            let _ = self.read(gpu);
        }
        (self.last_drawn_instances, self.last_drawn_tris)
    }
}
