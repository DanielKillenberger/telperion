//! The sky over a forest on sculpted ground (fn-393): the scene row's
//! gradient under a golden sun and two layers of sunlit cloud
//! (`shaders/forest_sky.wgsl`), compiled once at the frame's sample count and
//! once at one sample for the creek's mirror. Flat ground keeps the scene's
//! own sky.
use crate::{
    device::Gpu,
    pass::{lit_pipeline, Depth, Stage, Surface},
    shaders, FrameStats,
};

pub(crate) struct ForestSky {
    frame: crate::later::Later<wgpu::RenderPipeline>,
    mirror: crate::later::Later<wgpu::RenderPipeline>,
}

impl ForestSky {
    pub(crate) fn new(gpu: &Gpu, scene_layout: &wgpu::BindGroupLayout, surface: Surface) -> Self {
        let module = crate::later::Module::new(gpu, "forest sky", shaders::forest_sky);
        let groups = [Some(scene_layout)];
        let build = |samples: u32, label: &'static str| {
            let target = Surface {
                format: surface.format,
                samples,
            };
            lit_pipeline(
                gpu,
                &groups,
                &module,
                target,
                &[],
                Depth::Behind,
                Stage::LIT,
                label,
            )
        };
        Self {
            frame: build(surface.samples, "forest sky"),
            mirror: build(1, "forest sky mirror"),
        }
    }

    /// Draws the sky behind everything, into the frame or into the mirror;
    /// the scene group the pass draws under is already bound.
    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass<'_>, mirror: bool) -> FrameStats {
        pass.set_pipeline(if mirror { &self.mirror } else { &self.frame });
        pass.draw(0..3, 0..1);
        FrameStats {
            draw_calls: 1,
            triangles: 1,
            instances: 0,
        }
    }
}
