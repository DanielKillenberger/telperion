//! Drawing what the curve's passes wrote (fn-208): the wood's depth first,
//! then the bark over the nearest surface alone, tubes and ribbons through
//! the same pipelines, and both into the sun's map.
use super::{CurveGpu, StaticWood, VERTEX_FLOATS};
use crate::pass::{lit_pipeline, prepass_pipeline, Depth, Stage, Surface};
use crate::{device::Gpu, FrameStats};

const LAYOUT: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32, 4 => Uint32
];
const SHADOW_LAYOUT: [wgpu::VertexAttribute; 2] = [
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Float32x3,
        offset: 0,
        shader_location: 0,
    },
    wgpu::VertexAttribute {
        format: wgpu::VertexFormat::Uint32,
        offset: 36,
        shader_location: 4,
    },
];

/// One lit shader's depth and shading pipelines.
struct Lit {
    depth: wgpu::RenderPipeline,
    shaded: wgpu::RenderPipeline,
}

/// The pipelines the wood is drawn through.
pub(crate) struct CurveDraw {
    plain: Lit,
    smooth: Lit,
    shadow: wgpu::RenderPipeline,
    empty: wgpu::BindGroup,
}

fn layout(attributes: &'static [wgpu::VertexAttribute]) -> wgpu::VertexBufferLayout<'static> {
    wgpu::VertexBufferLayout {
        array_stride: VERTEX_FLOATS * 4,
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes,
    }
}

impl CurveDraw {
    pub(crate) fn new(
        gpu: &Gpu,
        scene: &wgpu::BindGroupLayout,
        shadow: &crate::shadow::Shadow,
        wind: &wgpu::BindGroupLayout,
        surface: Surface,
        modules: [&wgpu::ShaderModule; 2],
    ) -> Self {
        let empty_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("wood: no group 1"),
                entries: &[],
            });
        let groups = [Some(scene), Some(wind), Some(shadow.layout())];
        let buffers = [Some(layout(&LAYOUT))];
        let lit = |module: &wgpu::ShaderModule| {
            let stage = |fragment| Stage {
                vertex: "vertex",
                fragment,
            };
            Lit {
                depth: prepass_pipeline(
                    gpu,
                    &groups,
                    module,
                    surface,
                    &buffers,
                    stage("depth_only"),
                    "wood depth",
                ),
                shaded: lit_pipeline(
                    gpu,
                    &groups,
                    module,
                    surface,
                    &buffers,
                    Depth::Prepassed,
                    stage("fragment"),
                    "wood",
                ),
            }
        };
        Self {
            plain: lit(modules[0]),
            smooth: lit(modules[1]),
            shadow: crate::depth_pipeline(
                gpu,
                &[Some(shadow.light_layout()), Some(&empty_layout), Some(wind)],
                shadow.module(),
                "wood",
                &[Some(layout(&SHADOW_LAYOUT))],
                "wood shadow",
            ),
            empty: gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("wood: no group 1"),
                layout: &empty_layout,
                entries: &[],
            }),
        }
    }

    /// The camera's wood: depth first, then shading over the nearest surface.
    pub(crate) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        curve: &CurveGpu,
        smooth: bool,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        let Some(t) = &curve.camera else {
            return FrameStats::default();
        };
        let lit = if smooth { &self.smooth } else { &self.plain };
        pass.set_bind_group(1, wind, &[]);
        pass.set_vertex_buffer(0, t.vertices.slice(..));
        pass.set_index_buffer(t.indices.slice(..), wgpu::IndexFormat::Uint32);
        for pipeline in [&lit.depth, &lit.shaded] {
            pass.set_pipeline(pipeline);
            pass.draw_indexed_indirect(&t.args, 0);
            pass.draw_indexed_indirect(&t.args, 20);
        }
        // The triangles are the device's count, which a frame does not wait
        // for: a still adds them from the readback (`headless::render`).
        FrameStats {
            draw_calls: 4,
            triangles: 0,
            instances: 0,
        }
    }

    /// The tubes and ribbons into the sun's map.
    pub(crate) fn draw_shadow(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        curve: &CurveGpu,
        wind: &wgpu::BindGroup,
        from_camera: bool,
    ) {
        let target = if from_camera {
            &curve.camera
        } else {
            &curve.sun
        };
        let Some(t) = target else { return };
        pass.set_pipeline(&self.shadow);
        pass.set_bind_group(1, &self.empty, &[]);
        pass.set_bind_group(2, wind, &[]);
        pass.set_vertex_buffer(0, t.vertices.slice(..));
        pass.set_index_buffer(t.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed_indirect(&t.args, 0);
        pass.draw_indexed_indirect(&t.args, 20);
    }

    /// Static coarse wood: depth prepass then shaded bark pass, one indexed draw each.
    pub(crate) fn draw_static(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        wood: &StaticWood,
        smooth: bool,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        let lit = if smooth { &self.smooth } else { &self.plain };
        pass.set_bind_group(1, wind, &[]);
        pass.set_vertex_buffer(0, wood.vertices().slice(..));
        pass.set_index_buffer(wood.indices().slice(..), wgpu::IndexFormat::Uint32);
        for pipeline in [&lit.depth, &lit.shaded] {
            pass.set_pipeline(pipeline);
            pass.draw_indexed(0..wood.index_count(), 0, 0..1);
        }
        FrameStats {
            draw_calls: 2,
            triangles: wood.triangles(),
            instances: 1,
        }
    }

    /// Static coarse wood into the sun's map.
    pub(crate) fn draw_static_shadow(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        wood: &StaticWood,
        wind: &wgpu::BindGroup,
    ) {
        pass.set_pipeline(&self.shadow);
        pass.set_bind_group(1, &self.empty, &[]);
        pass.set_bind_group(2, wind, &[]);
        pass.set_vertex_buffer(0, wood.vertices().slice(..));
        pass.set_index_buffer(wood.indices().slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..wood.index_count(), 0, 0..1);
    }
}
