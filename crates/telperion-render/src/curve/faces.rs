//! The faces cuts left, as `cut_face.wgsl` reads them: what the species'
//! wood looks like, a row for each face by its run's first point with where
//! the face stands and looks and which way
//! its limb ran, and the outer edge of every ring. A tree never cut holds none of it.
use crate::{buffer::Owned, device::Gpu};
use telperion_core::{
    material::MaterialParams,
    surface::{Curve, Saw},
};

/// Words before the rows: the wood's look and the count, padded.
const ROWS: usize = 24;
const COUNT: usize = 20;
const ROW: usize = 36;

/// The wood's look, as the shader's `cut_look` reads it.
pub(crate) type Look = [f32; COUNT];

/// The words a tree's faces take on the card.
pub(crate) fn words(curve: &Curve) -> usize {
    if curve.faces.is_empty() {
        return 0;
    }
    let years: usize = curve.faces.iter().map(|face| face.rings.len()).sum();
    ROWS + ROW * curve.faces.len() + years
}

pub(crate) struct Faces {
    buffer: Owned,
    group: wgpu::BindGroup,
}

pub(crate) fn look(m: &MaterialParams) -> Look {
    let mut look = [0.0; COUNT];
    let rows = [
        [
            m.sapwood_red,
            m.sapwood_green,
            m.sapwood_blue,
            m.latewood_darkness,
        ],
        [
            m.heartwood_red,
            m.heartwood_green,
            m.heartwood_blue,
            m.latewood_share,
        ],
        [m.bast_red, m.bast_green, m.bast_blue, m.cut_bark_share],
        [m.ring_pores, m.wood_rays, m.pith_radius, 0.0],
    ];
    for (to, from) in look.iter_mut().zip(rows.as_flattened()) {
        *to = *from as f32;
    }
    look
}

/// The tool's finest marks, as the shader's `cut_tool` reads them after the
/// place it is laid out from.
fn tool(saw: &Saw) -> [u32; 12] {
    let tool = &saw.tool;
    let nicks = if tool.chip > 0.0 { 0.00025 } else { 0.0 };
    let [cos, sin] = saw.way();
    let numbers = [
        tool.stroke,
        tool.stroke_spacing,
        tool.stroke_radius,
        nicks,
        cos,
        sin,
        saw.pivot(),
        saw.turn(),
        saw.splay(),
    ];
    let mut words = [0; 12];
    for (to, from) in words.iter_mut().zip(numbers) {
        *to = (from as f32).to_bits();
    }
    words[numbers.len()] = saw.seed;
    words
}

fn table(curve: &Curve) -> Vec<u32> {
    let faces = || curve.faces.iter().filter(|face| face.sawn > 0);
    let mut rows: Vec<_> = faces()
        .map(|f| (curve.runs[f.at as usize].first, f))
        .collect();
    rows.sort_unstable_by_key(|row| row.0);
    let mut out = vec![rows.len() as u32, 0, 0, 0];
    let mut at = ROWS + ROW * rows.len();
    for (first, face) in &rows {
        let years = face.rings.len() as u32;
        let run = &curve.runs[face.at as usize];
        let last = (run.first + run.count - 1) as usize;
        let [a, b] = [&curve.points[last - 1], &curve.points[last]];
        let taper = (a.radius - b.radius) / a.centre.distance(b.centre).max(1e-6);
        let k = curve.saws.binary_search_by_key(&face.at, |saw| saw.run);
        let saw = &curve.saws[k.expect("a face has its saw")];
        let taper = (taper.clamp(0.0, 0.1) as f32).to_bits();
        let sawn = face.sawn as u32;
        out.extend([*first, at as u32, sawn, face.heartwood.to_bits()]);
        out.extend([taper, face.wood, years, 0]);
        out.extend(super::cuts::place(saw).map(f32::to_bits));
        out.extend(tool(saw));
        at += face.rings.len();
    }
    let edges = rows.iter().flat_map(|(_, face)| &face.rings);
    out.extend(edges.map(|edge| edge.to_bits()));
    out
}

pub(crate) fn layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
    gpu.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("cut faces"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        })
}

fn group(gpu: &Gpu, buffer: &wgpu::Buffer) -> wgpu::BindGroup {
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("cut faces"),
        layout: &layout(gpu),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    })
}

impl Faces {
    /// The faces of a tree that has any.
    pub(crate) fn of(gpu: &Gpu, curve: &Curve, look: &Look) -> Option<Self> {
        if curve.faces.is_empty() {
            return None;
        }
        let mut words: Vec<u32> = look.map(f32::to_bits).to_vec();
        words.extend(table(curve));
        let buffer = super::filled(gpu, "cut faces", bytemuck::cast_slice(&words));
        let group = group(gpu, &buffer);
        Some(Self { buffer, group })
    }

    pub(crate) fn look(&self, gpu: &Gpu, look: &Look) {
        (gpu.queue).write_buffer(&self.buffer, 0, bytemuck::cast_slice(look));
    }

    pub(crate) fn group(&self) -> &wgpu::BindGroup {
        &self.group
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.buffer.size()
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../../tests/cut/wood.rs"]
mod wood;
