//! Drawing what the curve's passes wrote (fn-208): the wood's depth first,
//! then the bark over the nearest surface alone, tubes and ribbons through
//! the same pipelines, and both into the sun's map.
use super::{CurveGpu, VERTEX_FLOATS};
use crate::pass::{lit_pipeline, prepass_pipeline, Depth, Stage, Surface};
use crate::{
    device::Gpu,
    later::{Later, Module},
    wood::Finish,
    FrameStats,
};

const LAYOUT: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32, 4 => Uint32
];
/// One lit shader's depth and shading pipelines (steady and screen-door crossfade).
struct Lit {
    depth: Later<wgpu::RenderPipeline>,
    shaded: Later<wgpu::RenderPipeline>,
    depth_fade: Later<wgpu::RenderPipeline>,
    shaded_fade: Later<wgpu::RenderPipeline>,
}

/// The pipelines the wood is drawn through.
pub(crate) struct CurveDraw {
    /// By whether a saw has been at the tree, then by burls, then by finish.
    lit: [[[Lit; 3]; 2]; 2],
    clay_depth: Later<wgpu::RenderPipeline>,
    clay_shaded: Later<wgpu::RenderPipeline>,
    shadow: Later<wgpu::RenderPipeline>,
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
        modules: [[[Module; 3]; 2]; 2],
    ) -> Self {
        let faces = super::faces::layout(gpu);
        let groups = [Some(scene), Some(wind), Some(shadow.layout()), Some(&faces)];
        let whole = &groups[..3];
        let buffers = [Some(layout(&LAYOUT))];
        let clay_stage = |fragment| Stage {
            vertex: "vertex",
            fragment,
        };
        Self {
            lit: [(whole, 0), (&groups[..], 1)].map(|(groups, cut)| {
                let lit = |module| Self::lit(gpu, groups, module, surface);
                modules[cut].each_ref().map(|f| f.each_ref().map(lit))
            }),
            clay_depth: prepass_pipeline(
                gpu,
                whole,
                &modules[0][0][0],
                output,
                &buffers,
                clay_stage("depth_only"),
                "wood clay depth",
            ),
            clay_shaded: lit_pipeline(
                gpu,
                whole,
                &modules[0][0][0],
                output,
                &buffers,
                Depth::Prepassed,
                clay_stage("fragment"),
                "wood clay",
            ),
            shadow: crate::depth_pipeline(
                gpu,
                &[
                    Some(shadow.light_layout()),
                    Some(&crate::carving::Carvings::caster_layout(gpu)),
                    Some(wind),
                ],
                shadow.module(),
                "wood",
                &[Some(layout(&LAYOUT))],
                "wood shadow",
            ),
        }
    }

    fn finish(&self, (cut, burls): (bool, bool), finish: Finish) -> &Lit {
        &self.lit[usize::from(cut)][usize::from(burls)][finish as usize]
    }

    fn lit(
        gpu: &Gpu,
        groups: &[Option<&wgpu::BindGroupLayout>],
        module: &Module,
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

    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn needs<'a>(
        &'a self,
        form: (bool, bool),
        finish: Finish,
        view: crate::View,
        needs: &mut crate::later::Needs<'a>,
    ) {
        let lit = self.finish(form, finish);
        let [depth, shaded] = match view {
            crate::View::Clay => [&self.clay_depth, &self.clay_shaded],
            _ => [&lit.depth, &lit.shaded],
        };
        needs.extend([&self.shadow, depth, shaded].map(|p| p as &dyn crate::later::Needed));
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
        let lit = self.finish(curve.form(), finish);
        pass.set_bind_group(1, wind, &[]);
        if let Some(faces) = &curve.faces {
            pass.set_bind_group(3, faces.group(), &[]);
        }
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
        let lit = self.finish(curve.form(), finish);
        pass.set_bind_group(1, wind, &[]);
        if let Some(faces) = &curve.faces {
            pass.set_bind_group(3, faces.group(), &[]);
        }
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
        let lit = self.finish(curve.form(), finish);
        let pipelines = if crossfade {
            [&lit.depth_fade, &lit.shaded_fade]
        } else {
            [&lit.depth, &lit.shaded]
        };
        pass.set_bind_group(1, wind, &[]);
        if let Some(faces) = &curve.faces {
            pass.set_bind_group(3, faces.group(), &[]);
        }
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
        caster: &wgpu::BindGroup,
        from_camera: bool,
    ) {
        let target = if from_camera {
            &curve.camera
        } else {
            &curve.sun
        };
        let Some(t) = target else { return };
        pass.set_pipeline(&self.shadow);
        pass.set_bind_group(1, caster, &[]);
        pass.set_bind_group(2, wind, &[]);
        pass.set_vertex_buffer(0, t.vertices.slice(..));
        pass.set_index_buffer(t.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed_indirect(&t.args, 0);
        pass.draw_indexed_indirect(&t.args, 20);
    }
}
