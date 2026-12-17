//! Drawing what the curve's passes wrote (fn-208): the wood's depth first,
//! then the bark over the nearest surface alone, tubes and ribbons through
//! the same pipelines, and both into the sun's map.
use super::{CurveGpu, VERTEX_FLOATS};
use crate::pass::{lit_pipeline, prepass_pipeline, Depth, Stage, Surface};
use crate::{device::Gpu, wood::Finish, FrameStats};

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

/// One lit shader's depth and shading pipelines (steady and screen-door crossfade).
struct Lit {
    depth: wgpu::RenderPipeline,
    shaded: wgpu::RenderPipeline,
    depth_fade: wgpu::RenderPipeline,
    shaded_fade: wgpu::RenderPipeline,
}

/// The pipelines the wood is drawn through.
pub(crate) struct CurveDraw {
    lit: [[Lit; 2]; 2],
    peeling: [crate::wood::OnDemand<Lit>; 2],
    clay_depth: wgpu::RenderPipeline,
    clay_shaded: wgpu::RenderPipeline,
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
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        gpu: &Gpu,
        scene: &wgpu::BindGroupLayout,
        shadow: &crate::shadow::Shadow,
        wind: &wgpu::BindGroupLayout,
        surface: Surface,
        output: Surface,
        modules: [&wgpu::ShaderModule; 4],
        inspect: bool,
    ) -> Self {
        let empty_layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("wood: no group 1"),
                entries: &[],
            });
        let groups = [Some(scene), Some(wind), Some(shadow.layout())];
        let buffers = [Some(layout(&LAYOUT))];
        let lit = |module| Self::lit(gpu, &groups, module, surface);
        let peeling = [false, true].map(|burls| -> crate::wood::OnDemand<Lit> {
            let gpu = gpu.clone();
            let layouts = [scene.clone(), wind.clone(), shadow.layout().clone()];
            crate::wood::OnDemand::new(Box::new(move || {
                let shader = crate::shaders::module(
                    &gpu,
                    "shedding bark",
                    crate::shaders::inspection(crate::shaders::peeling_wood(burls), inspect),
                );
                Self::lit(&gpu, &layouts.each_ref().map(Some), &shader, surface)
            }))
        });
        let clay_stage = |fragment| Stage {
            vertex: "vertex",
            fragment,
        };
        Self {
            peeling,
            lit: [
                [lit(modules[0]), lit(modules[1])],
                [lit(modules[2]), lit(modules[3])],
            ],
            clay_depth: prepass_pipeline(
                gpu,
                &groups,
                modules[0],
                output,
                &buffers,
                clay_stage("depth_only"),
                "wood clay depth",
            ),
            clay_shaded: lit_pipeline(
                gpu,
                &groups,
                modules[0],
                output,
                &buffers,
                Depth::Prepassed,
                clay_stage("fragment"),
                "wood clay",
            ),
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

    fn finish(&self, burls: bool, finish: Finish) -> &Lit {
        match finish {
            Finish::Plain => &self.lit[burls as usize][0],
            Finish::Smooth => &self.lit[burls as usize][1],
            Finish::Peeling => &self.peeling[burls as usize],
        }
    }

    fn lit(
        gpu: &Gpu,
        groups: &[Option<&wgpu::BindGroupLayout>],
        module: &wgpu::ShaderModule,
        surface: Surface,
    ) -> Lit {
        let buffers = [Some(layout(&LAYOUT))];
        let stage = |fragment| Stage {
            vertex: "vertex",
            fragment,
        };
        Lit {
            depth: prepass_pipeline(
                gpu,
                groups,
                module,
                surface,
                &buffers,
                stage("depth_only"),
                "wood depth",
            ),
            shaded: lit_pipeline(
                gpu,
                groups,
                module,
                surface,
                &buffers,
                Depth::Prepassed,
                stage("fragment"),
                "wood",
            ),
            depth_fade: prepass_pipeline(
                gpu,
                groups,
                module,
                surface,
                &buffers,
                stage("depth_fade"),
                "wood depth fade",
            ),
            shaded_fade: lit_pipeline(
                gpu,
                groups,
                module,
                surface,
                &buffers,
                Depth::Prepassed,
                stage("fragment_fade"),
                "wood fade",
            ),
        }
    }

    /// The camera's wood: depth first, then shading over the nearest surface.
    pub(crate) fn draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        curve: &CurveGpu,
        finish: Finish,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        self.draw_with_fade(pass, curve, finish, wind, false)
    }

    /// Direct-to-output Clay draw, bypassing the float HDR target so Clay
    /// stays byte-identical across GPUs.
    pub(crate) fn draw_clay(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        curve: &CurveGpu,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        let Some(t) = &curve.camera else {
            return FrameStats::default();
        };
        pass.set_bind_group(1, wind, &[]);
        pass.set_vertex_buffer(0, t.vertices.slice(..));
        pass.set_index_buffer(t.indices.slice(..), wgpu::IndexFormat::Uint32);
        for pipeline in [&self.clay_depth, &self.clay_shaded] {
            pass.set_pipeline(pipeline);
            pass.draw_indexed_indirect(&t.args, 0);
            pass.draw_indexed_indirect(&t.args, 20);
        }
        FrameStats {
            draw_calls: 4,
            triangles: 0,
            instances: 0,
        }
    }

    /// Depth prepass only for the camera's wood.
    pub(crate) fn draw_depth(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        curve: &CurveGpu,
        finish: Finish,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        let Some(t) = &curve.camera else {
            return FrameStats::default();
        };
        let lit = self.finish(curve.burls, finish);
        pass.set_bind_group(1, wind, &[]);
        pass.set_vertex_buffer(0, t.vertices.slice(..));
        pass.set_index_buffer(t.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.set_pipeline(&lit.depth);
        pass.draw_indexed_indirect(&t.args, 0);
        pass.draw_indexed_indirect(&t.args, 20);
        FrameStats {
            draw_calls: 2,
            triangles: 0,
            instances: 0,
        }
    }

    /// Lit pass only for prepassed wood (`Depth::Prepassed`).
    pub(crate) fn draw_lit(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        curve: &CurveGpu,
        finish: Finish,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        let Some(t) = &curve.camera else {
            return FrameStats::default();
        };
        let lit = self.finish(curve.burls, finish);
        pass.set_bind_group(1, wind, &[]);
        pass.set_vertex_buffer(0, t.vertices.slice(..));
        pass.set_index_buffer(t.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.set_pipeline(&lit.shaded);
        pass.draw_indexed_indirect(&t.args, 0);
        pass.draw_indexed_indirect(&t.args, 20);
        FrameStats {
            draw_calls: 2,
            triangles: 0,
            instances: 0,
        }
    }

    /// Draws the camera's wood, optionally through the Bayer screen-door
    /// crossfade pipelines during a Mid <-> Hero transition.
    pub(crate) fn draw_with_fade(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        curve: &CurveGpu,
        finish: Finish,
        wind: &wgpu::BindGroup,
        crossfade: bool,
    ) -> FrameStats {
        let Some(t) = &curve.camera else {
            return FrameStats::default();
        };
        let lit = self.finish(curve.burls, finish);
        let pipelines = if crossfade {
            [&lit.depth_fade, &lit.shaded_fade]
        } else {
            [&lit.depth, &lit.shaded]
        };
        pass.set_bind_group(1, wind, &[]);
        pass.set_vertex_buffer(0, t.vertices.slice(..));
        pass.set_index_buffer(t.indices.slice(..), wgpu::IndexFormat::Uint32);
        for pipeline in pipelines {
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
}
