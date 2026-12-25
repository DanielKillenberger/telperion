//! Scratch: what each part of a frame draws and costs. Never merged.
use std::collections::BTreeSet;
use std::sync::Mutex;

use crate::device::Gpu;

const MANY: u32 = 256;
pub struct Probe {
    stats: wgpu::QuerySet,
    times: wgpu::QuerySet,
    out: wgpu::Buffer,
    back: wgpu::Buffer,
    labels: Vec<String>,
}
static PROBE: Mutex<Option<Probe>> = Mutex::new(None);
static OFF: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

static COARSER: Mutex<[f32; 2]> = Mutex::new([1.0; 2]);
/// How many times the leaf-shape and the leaf-group limits are raised.
pub fn coarser() -> [f32; 2] { *COARSER.lock().unwrap() }
pub fn set_coarser(to: [f32; 2]) { *COARSER.lock().unwrap() = to; }

pub fn off(part: &str) -> bool {
    OFF.lock().unwrap().contains(part)
}
pub fn leave_out(parts: &[&'static str]) {
    *OFF.lock().unwrap() = parts.iter().copied().collect();
}

pub fn start(gpu: &Gpu) {
    let device = &gpu.device;
    let kinds = wgpu::PipelineStatisticsTypes::VERTEX_SHADER_INVOCATIONS
        | wgpu::PipelineStatisticsTypes::CLIPPER_INVOCATIONS
        | wgpu::PipelineStatisticsTypes::CLIPPER_PRIMITIVES_OUT
        | wgpu::PipelineStatisticsTypes::FRAGMENT_SHADER_INVOCATIONS;
    let make = |usage| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 1 << 16,
            usage,
            mapped_at_creation: false,
        })
    };
    let set = |ty, count| {
        device.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty, count })
    };
    *PROBE.lock().unwrap() = Some(Probe {
        stats: set(wgpu::QueryType::PipelineStatistics(kinds), MANY),
        times: set(wgpu::QueryType::Timestamp, 2 * MANY),
        out: make(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
        back: make(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ),
        labels: Vec::new(),
    });
}

pub fn begin(pass: &mut wgpu::RenderPass<'_>, label: &str) {
    if let Some(p) = PROBE.lock().unwrap().as_mut() {
        let i = p.labels.len() as u32;
        p.labels.push(label.to_string());
        pass.write_timestamp(&p.times, 2 * i);
        pass.begin_pipeline_statistics_query(&p.stats, i);
    }
}

pub fn end(pass: &mut wgpu::RenderPass<'_>) {
    if let Some(p) = PROBE.lock().unwrap().as_mut() {
        pass.end_pipeline_statistics_query();
        pass.write_timestamp(&p.times, 2 * (p.labels.len() as u32 - 1) + 1);
    }
}

pub struct Row {
    pub label: String,
    pub ms: f64,
    /// Vertex runs, triangles in, triangles left after clipping, fragment runs.
    pub counts: [u64; 4],
}

/// Reads the frame just submitted and empties the probe for the next one.
pub fn read(gpu: &Gpu) -> Vec<Row> {
    let mut held = PROBE.lock().unwrap();
    let p = held.as_mut().expect("started");
    let n = p.labels.len() as u32;
    if n == 0 {
        return Vec::new();
    }
    let mut e = gpu.device.create_command_encoder(&Default::default());
    e.resolve_query_set(&p.stats, 0..n, &p.out, 0);
    e.resolve_query_set(&p.times, 0..2 * n, &p.out, 32768);
    e.copy_buffer_to_buffer(&p.out, 0, &p.back, 0, 1 << 16);
    gpu.queue.submit([e.finish()]);
    p.back.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let words: Vec<u64> = {
        let view = p.back.slice(..).get_mapped_range().unwrap();
        view.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect()
    };
    p.back.unmap();
    let period = f64::from(gpu.queue.get_timestamp_period());
    p.labels
        .drain(..)
        .enumerate()
        .map(|(i, label)| Row {
            label,
            ms: words[4096 + 2 * i + 1].wrapping_sub(words[4096 + 2 * i]) as f64 * period / 1e6,
            counts: std::array::from_fn(|k| words[4 * i + k]),
        })
        .collect()
}
