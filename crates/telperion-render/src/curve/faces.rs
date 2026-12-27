//! The faces cuts left, as `cut_face.wgsl` reads them: what the species'
//! wood looks like, a row for each face by its run's first point with where
//! the face stands and looks and which way
//! its limb ran, and the outer edge of every ring. A tree never cut holds none of it.
use crate::{buffer::Owned, device::Gpu};
use telperion_core::{material::MaterialParams, surface::Curve, surface::SECTION_FLOATS};

/// Words before the rows: the wood's look and the count, padded.
const ROWS: usize = 24;
const COUNT: usize = 20;
const ROW: usize = 8 + 2 * SECTION_FLOATS;

/// The wood's look, as the shader's `cut_look` reads it.
pub(crate) type Look = [f32; COUNT];

/// The words a tree's faces take on the card.
pub(crate) fn words(curve: &Curve) -> usize {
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
        out.extend(super::saw_row(saw).map(f32::to_bits));
        out.extend(super::grain_row(curve, saw).map(f32::to_bits));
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

#[cfg(test)]
mod tests {
    use telperion_core::{mesh::GrowthSession, presets::Preset, tree::CutTool, Solid};

    /// Years laid after a break close over it. They do not choose where it
    /// splits, nor move a split off the ring it follows.
    #[test]
    fn a_break_keeps_its_splits_as_the_limb_grows_on() {
        let mut family = Preset::OregonWhiteOak.parameters();
        (family.age, family.skeleton.seed) = (24.0, 3);
        let mut session = GrowthSession::begin(family).unwrap();
        session.grow_to(24.0).unwrap();
        let saw = Solid::from_world([0.0; 3], 0.0, &[([0.0, 0.8, 0.0], [0.0, -1.0, 0.0])]);
        session.cut_with(&saw, &CutTool::BREAK).unwrap();
        let mut curve = session.drawn(24.0).unwrap().curve;
        let saw = curve.saws.iter().position(|saw| saw.years > 0).unwrap();
        let saw = curve.saws[saw].clone();
        let splits = |curve: &telperion_core::surface::Curve| -> Vec<f32> {
            let last = *curve.faces[saw.lead as usize].rings.last().unwrap();
            let row = super::super::grain_row(curve, &saw);
            let count = row[0] as usize;
            row[4..4 + count].iter().map(|share| share * last).collect()
        };
        let fresh = splits(&curve);
        assert!(fresh.len() > 2, "{fresh:?}");
        let rings = &mut curve.faces[saw.lead as usize].rings;
        let last = *rings.last().unwrap();
        rings.extend([1.3, 1.31, 1.6].map(|more| more * last));
        for (now, then) in splits(&curve).iter().zip(&fresh) {
            assert!(
                (now / then - 1.0).abs() < 1e-5,
                "{now} m, broken at {then} m"
            );
        }
        assert_eq!(splits(&curve).len(), fresh.len());
    }
}
