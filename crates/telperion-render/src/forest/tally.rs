//! What the card is asked to draw in each of a frame's passes, by its own
//! counters, for the forest's cost check (`cost_tests.rs`). Only tests are
//! built with it.
use std::sync::Mutex;

use super::renderer::ForestRenderer;
use crate::Gpu;

/// Passes counted in one frame: two shadows, the depth and the lit one, and
/// room for as many again.
const PASSES: u32 = 8;

/// One pass: how often its vertex stage ran and the triangles handed to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Drawn {
    pub(super) pass: &'static str,
    pub(super) vertices: u64,
    pub(super) triangles: u64,
}

pub(super) struct Tally {
    set: wgpu::QuerySet,
    open: Mutex<Vec<&'static str>>,
}

impl ForestRenderer {
    pub(super) fn count(&self, pass: &mut wgpu::RenderPass<'_>, name: &'static str) {
        if let Some(tally) = &self.tally {
            tally.begin(pass, name);
        }
    }

    pub(super) fn counted(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.tally.is_some() {
            pass.end_pipeline_statistics_query();
        }
    }
}

impl Tally {
    /// None where the device does not count.
    pub(super) fn new(gpu: &Gpu) -> Option<Self> {
        let counts = wgpu::Features::PIPELINE_STATISTICS_QUERY;
        gpu.device.features().contains(counts).then(|| Self {
            set: gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("forest tally"),
                ty: wgpu::QueryType::PipelineStatistics(
                    wgpu::PipelineStatisticsTypes::VERTEX_SHADER_INVOCATIONS
                        | wgpu::PipelineStatisticsTypes::CLIPPER_INVOCATIONS,
                ),
                count: PASSES,
            }),
            open: Mutex::default(),
        })
    }

    fn begin(&self, pass: &mut wgpu::RenderPass<'_>, name: &'static str) {
        let mut open = self.open.lock().expect("one frame at a time");
        pass.begin_pipeline_statistics_query(&self.set, open.len() as u32);
        open.push(name);
    }

    /// The counts of the frame just submitted, and an empty tally for the next.
    pub(super) fn read(&self, gpu: &Gpu) -> Vec<Drawn> {
        let names = std::mem::take(&mut *self.open.lock().expect("one frame at a time"));
        let bytes = (names.len() * 2 * size_of::<u64>()) as u64;
        let buffer = |usage| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("forest tally"),
                size: bytes.max(16),
                usage,
                mapped_at_creation: false,
            })
        };
        let counted = buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC);
        let back = buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ);
        let mut encoder = gpu.encoder(&Default::default());
        encoder.resolve_query_set(&self.set, 0..names.len() as u32, &counted, 0);
        encoder.copy_buffer_to_buffer(&counted, 0, &back, 0, bytes);
        gpu.submit([encoder.finish()]);
        back.slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("the counts map"));
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the counts arrive");
        let view = back.slice(..).get_mapped_range().expect("mapped");
        let counts: &[[u64; 2]] = bytemuck::cast_slice(&view);
        (names.iter().zip(counts))
            .map(|(&pass, &[vertices, triangles])| Drawn {
                pass,
                vertices,
                triangles,
            })
            .collect()
    }
}
