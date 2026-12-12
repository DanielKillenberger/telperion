//! The snapped cascade uses the same packer and caster law as the world map.
//! It owns an independent light so the two draws can share a command buffer.
use super::{batch::ForestBatch, shadow_pack::ShadowState};
use crate::{buffer::Owned, device::Gpu};

pub(super) struct NearShadowState {
    pub(super) state: ShadowState,
    pub(super) batch_light_uniform: Owned,
    pub(super) batch_light_group: wgpu::BindGroup,
}

impl NearShadowState {
    pub(super) fn new(gpu: &Gpu, batch: &ForestBatch) -> Self {
        let (batch_light_uniform, batch_light_group) =
            batch.create_shadow_light_buffer(gpu, "forest near shadow wood light");
        Self {
            state: ShadowState::new(),
            batch_light_uniform,
            batch_light_group,
        }
    }

    pub(super) fn wood_bytes(&self) -> u64 {
        self.state.wood_bytes() + self.batch_light_uniform.size()
    }
}

impl std::ops::Deref for NearShadowState {
    type Target = ShadowState;
    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl std::ops::DerefMut for NearShadowState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}
