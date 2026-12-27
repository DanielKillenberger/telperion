//! The batched wood and foliage at one sample, for the creek's mirror
//! (fn-393): the frame's own modules, layouts and vertex streams, drawn into
//! the half-size reflected picture the water reads back.
use super::{ForestBatch, WOOD_ATTRS};
use crate::{
    device::Gpu,
    forest::{
        arena::{ElementBucket, FOREST_WOOD_VERTEX_FLOATS},
        foliage_select::{FoliageSelectSlot, DRAW_ARG_STRIDE},
    },
    pass::{lit_pipeline, Depth, Stage, Surface},
    FrameStats,
};

/// The two one-sample pipelines the mirror draws the packed trees through.
pub(crate) struct MirrorPipelines {
    wood: crate::later::Later<wgpu::RenderPipeline>,
    peeling: crate::later::OnDemand<crate::later::Later<wgpu::RenderPipeline>>,
    foliage: super::Blades<1>,
}

impl ForestBatch {
    /// Builds the mirror's wood and foliage pipelines into `format` at one
    /// sample, under the same groups as the frame's single-pass draws.
    pub(crate) fn mirror_pipelines(
        &self,
        gpu: &Gpu,
        scene_layout: &wgpu::BindGroupLayout,
        shadow_layout: &wgpu::BindGroupLayout,
        format: wgpu::TextureFormat,
    ) -> MirrorPipelines {
        let surface = Surface { format, samples: 1 };
        let vtx = |attributes, stride: u64| {
            Some(wgpu::VertexBufferLayout {
                array_stride: stride,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes,
            })
        };
        let pipeline = move |gpu: &Gpu,
                             groups: &[Option<&wgpu::BindGroupLayout>],
                             module: &crate::later::Module| {
            lit_pipeline(
                gpu,
                groups,
                module,
                surface,
                &[vtx(&WOOD_ATTRS, FOREST_WOOD_VERTEX_FLOATS * 4)],
                Depth::Surface,
                Stage::LIT,
                "forest wood mirror",
            )
        };
        let layouts = [
            scene_layout.clone(),
            self.table_layout.clone(),
            shadow_layout.clone(),
        ];
        let wood = pipeline(gpu, &layouts.each_ref().map(Some), &self.wood_module);
        let peeling = {
            let gpu = gpu.clone();
            let module = self.peeling_module.clone();
            crate::later::OnDemand::new(Box::new(move || {
                pipeline(&gpu, &layouts.each_ref().map(Some), &module)
            }))
        };
        let foliage = super::Blades::new(
            gpu,
            [
                scene_layout,
                &self.table_layout,
                shadow_layout,
                &self.foliage_draw_layout,
            ],
            surface,
            &self.foliage_module,
            &self.flower_module,
            Some(self.felt_module.clone()),
            [(Stage::LIT, Depth::Surface)],
        );
        MirrorPipelines {
            wood,
            peeling,
            foliage,
        }
    }
}

impl MirrorPipelines {
    /// As `ForestBatch::expect`, for the trees the creek mirrors.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn expect(&self, optional: super::Optional) {
        if optional.shedding {
            super::LazyLock::force(&self.peeling);
        }
        self.foliage.expect(optional);
    }

    /// Draws one packed wood page; `groups` are the scene, the tables and
    /// the shadow maps.
    pub(crate) fn draw_wood(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        groups: [&wgpu::BindGroup; 3],
        vertices: &wgpu::Buffer,
        indices: &wgpu::Buffer,
        draws: &super::WoodDraws,
        shedding: bool,
    ) -> FrameStats {
        let index_count = draws.index_count();
        if index_count == 0 {
            return FrameStats::default();
        }
        for (slot, group) in (0u32..).zip(groups) {
            pass.set_bind_group(slot, group, &[]);
        }
        pass.set_pipeline(if shedding { &self.peeling } else { &self.wood });
        pass.set_vertex_buffer(0, vertices.slice(..));
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        draws.draw(pass);
        FrameStats {
            draw_calls: draws.draw_count(),
            triangles: index_count / 3,
            instances: draws.draw_count(),
        }
    }

    /// Draws one view-evaluated foliage bucket in the mirror at level 0.
    pub(crate) fn draw_foliage_indirect(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        groups: [&wgpu::BindGroup; 3],
        bucket: &ElementBucket,
        slot: &FoliageSelectSlot,
        felt: bool,
    ) -> FrameStats {
        if !slot.active() || bucket.levels.is_empty() {
            return FrameStats::default();
        }
        let (Some((pos, nrm, uv, idx)), Some(draw_group)) = (bucket.buffers(), slot.draw_group())
        else {
            return FrameStats::default();
        };
        for (slot_idx, group) in (0u32..).zip(groups) {
            pass.set_bind_group(slot_idx, group, &[]);
        }
        pass.set_pipeline(&self.foliage.select(bucket, felt)[0]);
        pass.set_vertex_buffer(0, pos.slice(..));
        pass.set_vertex_buffer(1, nrm.slice(..));
        pass.set_vertex_buffer(2, uv.slice(..));
        pass.set_index_buffer(idx.slice(..), wgpu::IndexFormat::Uint32);
        pass.set_bind_group(3, draw_group, &[0]);
        pass.draw_indexed_indirect(slot.draw_args(), 0 * DRAW_ARG_STRIDE);
        let instances = slot.candidate_count();
        FrameStats {
            draw_calls: 1,
            triangles: bucket.coarsest_tris.saturating_mul(instances),
            instances,
        }
    }
}
