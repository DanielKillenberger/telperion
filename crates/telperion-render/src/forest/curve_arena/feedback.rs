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
    needs_copy: bool,
    pending_growth: bool,
    mapped: Arc<Mutex<Option<bool>>>,
    last_drawn_indices: u32,
    demand_vertices: u64,
    demand_indices: u64,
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
            needs_copy: false,
            pending_growth: false,
            mapped: Arc::default(),
            last_drawn_indices: 0,
            demand_vertices: 0,
            demand_indices: 0,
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

    pub(super) fn demand_vertices(&self) -> u64 {
        self.demand_vertices
    }

    pub(super) fn demand_indices(&self) -> u64 {
        self.demand_indices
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
        self.demand_vertices = 0;
        self.demand_indices = 0;
        self.needs_copy = false;
        self.pending_growth = false;
    }

    pub(super) fn record_limits(&mut self, max_v: u32, max_i: u32) {
        self.last_max_v = u64::from(max_v);
        self.last_max_i = u64::from(max_i);
    }

    pub(super) fn request_copy(&mut self) {
        self.needs_copy = true;
    }

    #[cfg(test)]
    pub(super) fn needs_copy(&self) -> bool {
        self.needs_copy
    }

    pub(super) fn take_growth(&mut self) -> bool {
        std::mem::take(&mut self.pending_growth)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn has_pending_growth(&self) -> bool {
        self.pending_growth
    }

    pub(super) fn copy(&mut self, encoder: &mut wgpu::CommandEncoder, draw_args: &wgpu::Buffer) {
        if self.needs_copy && self.copy == CopyState::Idle {
            encoder.copy_buffer_to_buffer(draw_args, 0, &self.staging, 0, DRAW_ARGS_BYTES);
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
    /// the dispatched output capacities and sets `pending_growth` for `prepare`.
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
        self.demand_vertices = demand_v;
        self.demand_indices = demand_i;
        let overflowed = demand_v > self.last_max_v || demand_i > self.last_max_i;
        let grown_v = (demand_v as f64 * FEEDBACK_HEADROOM).ceil() as u64;
        let grown_i = (demand_i as f64 * FEEDBACK_HEADROOM).ceil() as u64;
        self.cap_vertices = self.cap_vertices.max(grown_v);
        self.cap_indices = self.cap_indices.max(grown_i);
        self.pending_growth |= overflowed;
        overflowed
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn read_blocking(&mut self, gpu: &Gpu, draw_args: &wgpu::Buffer) -> u32 {
        if self.copy == CopyState::Queued {
            self.map();
        }
        if self.copy == CopyState::Mapping {
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            let _ = self.read(gpu);
        }
        if self.needs_copy && self.copy == CopyState::Idle {
            let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("forest curve feedback blocking copy"),
            });
            self.copy(&mut encoder, draw_args);
            gpu.submit([encoder.finish()]);
            self.map();
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            let _ = self.read(gpu);
        }
        self.last_drawn_indices
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use wgpu::util::DeviceExt;

    #[test]
    fn busy_staging_retains_pending_copy_and_blocking_read_retains_growth() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let draw_args = gpu
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("test draw_args"),
                contents: bytemuck::cast_slice(&[60u32, 1, 0, 0, 0, 120, 360, 0]),
                usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
            });
        let mut fb = CurveFeedback::new(&gpu);
        fb.record_limits(200, 600);

        // Frame A enters Mapping state; Frame B requests copy while staging is busy.
        fb.request_copy();
        let mut enc_a = gpu.encoder(&Default::default());
        fb.copy(&mut enc_a, &draw_args);
        assert!(!fb.needs_copy(), "idle staging consumes frame A copy");
        gpu.submit([enc_a.finish()]);
        fb.map();

        fb.request_copy();
        let mut enc_b = gpu.encoder(&Default::default());
        fb.copy(&mut enc_b, &draw_args);
        assert!(
            fb.needs_copy(),
            "busy staging must retain needs_copy for later retry"
        );
        drop(enc_b);

        // Write Frame B updated counts BEFORE A drains, then confirm read_blocking
        // flushes Frame B's deferred copy instead of returning Frame A's stale counts.
        gpu.queue.write_buffer(
            &draw_args,
            0,
            bytemuck::cast_slice(&[198u32, 1, 0, 0, 0, 500, 1500, 0]),
        );
        assert_eq!(fb.read_blocking(&gpu, &draw_args), 198);
        assert!(!fb.needs_copy());
        assert!(
            fb.take_growth(),
            "read_blocking must flush deferred copy and preserve overflow growth invalidation"
        );
        assert!(!fb.take_growth(), "take_growth consumes pending flag");
        assert_eq!((fb.demand_vertices(), fb.demand_indices()), (500, 1500));

        // Verify another pending growth cycle stays intact after direct copy + read_blocking.
        fb.record_limits(600, 1600);
        gpu.queue.write_buffer(
            &draw_args,
            0,
            bytemuck::cast_slice(&[240u32, 1, 0, 0, 0, 700, 2100, 0]),
        );
        fb.request_copy();
        let mut enc_retry = gpu.encoder(&Default::default());
        fb.copy(&mut enc_retry, &draw_args);
        assert!(!fb.needs_copy());
        gpu.submit([enc_retry.finish()]);

        assert_eq!(fb.read_blocking(&gpu, &draw_args), 240);
        assert!(fb.take_growth());
        assert!(!fb.take_growth());
        assert_eq!((fb.demand_vertices(), fb.demand_indices()), (700, 2100));
    }
}
