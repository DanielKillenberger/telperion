//! Solid skin alone casts. The usual sparse, cutout draw would use the
//! reference box of the crown and the first (support only) element level.
use super::*;

pub(super) struct Fruit {
    indices: std::ops::Range<u32>,
    // Both cascades can be recorded before a single queue submission.
    lights: [(buffer::Owned, wgpu::BindGroup); 2],
}

impl Fruit {
    // Group 0 already supplies the wind grid. Group 2 holds only FruitSun.
    pub(super) fn light_layout(gpu: &Gpu) -> wgpu::BindGroupLayout {
        gpu.device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("fruit sun"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            })
    }

    pub(super) fn new(
        gpu: &Gpu,
        element: &Element,
        pipeline: &wgpu::RenderPipeline,
    ) -> Option<Self> {
        // bloom::element appends the skin last in each floret level.
        let range = &element.levels.last()?.indices;
        let indices = &element.level_indices[range.start as usize..range.end as usize];
        let start = indices
            .iter()
            .position(|&i| element.coords.get(2 * i as usize) == Some(&2.0))?;
        let layout = pipeline.get_bind_group_layout(2);
        let lights = std::array::from_fn(|_| {
            let label = Some("fruit sun");
            let buffer = buffer::Owned::create(
                gpu,
                &wgpu::BufferDescriptor {
                    label,
                    size: 80,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                },
            );
            let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label,
                layout: &layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            (buffer, group)
        });
        Some(Self {
            indices: range.start + start as u32..range.end,
            lights,
        })
    }
}

impl Foliage {
    pub(super) fn fruit_bytes(&self) -> u64 {
        self.fruit.as_ref().map_or(0, |f| {
            f.lights.iter().map(|(buffer, _)| buffer.size()).sum()
        })
    }

    pub(crate) fn casts_fruit(&self) -> bool {
        self.fruit.is_some()
    }

    pub(crate) fn fruit_caster_instances(&self) -> u32 {
        if self.casts_fruit() {
            self.select.instances()
        } else {
            0
        }
    }

    pub(crate) fn draw_fruit_shadow(
        &self,
        gpu: &Gpu,
        pass: &mut wgpu::RenderPass<'_>,
        light: &crate::SunLight,
        near: bool,
        at_rest: bool,
        wind: &wgpu::BindGroup,
    ) {
        let Some(fruit) = &self.fruit else { return };
        let (buffer, group) = &fruit.lights[usize::from(near)];
        // Wide Forest maps cache the rest pose even when nearby trees sway.
        let mut sun = [0.0_f32; 20];
        sun[..16].copy_from_slice(&light.view_projection);
        sun[16] = f32::from(at_rest);
        gpu.queue
            .write_buffer(buffer, 0, bytemuck::cast_slice(&sun));
        pass.set_pipeline(self.program().fruit_shadow.as_ref().unwrap());
        if !self.select.bind_level(pass, 0) {
            return;
        }
        pass.set_bind_group(2, group, &[]);
        pass.set_bind_group(3, wind, &[]);
        pass.set_vertex_buffer(0, self.positions.as_ref().unwrap().live());
        pass.set_vertex_buffer(1, self.normals.as_ref().unwrap().live());
        pass.set_vertex_buffer(2, self.coords.as_ref().unwrap().live());
        pass.set_index_buffer(
            self.indices.as_ref().unwrap().live(),
            wgpu::IndexFormat::Uint32,
        );
        pass.draw_indexed(fruit.indices.clone(), 0, 0..self.select.instances());
    }
}
