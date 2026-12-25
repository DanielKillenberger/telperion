//! The forest inside another renderer's picture. A hosted frame draws the
//! trees alone into the float picture, linear and untoned, and stops there:
//! no sky, no ground, no glow, no curve. The host takes the picture's colour
//! and depth, a sample at a time where a frame has several, and lays them
//! into its own frame by their depth. Where no tree stands the depth is 1.
use crate::{
    forest::renderer::{ForestRenderer, ForestStats},
    Camera,
};

impl ForestRenderer {
    /// Draws the trees for a host at `viewport` dimensions. `picture` holds
    /// them once this returns; the work is submitted, so a pass the host
    /// submits after it on the same queue reads this frame.
    pub fn draw_hosted(&mut self, camera: &Camera, viewport: (u32, u32)) -> ForestStats {
        self.draw_core(camera, viewport, None, None).0
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    /// The colour (`Rgba16Float`) and depth (`Depth32Float`) of the last
    /// frame, both at `samples` samples; new textures after a resize.
    pub fn picture(&self) -> Option<[&wgpu::Texture; 2]> {
        self.hdr.picture()
    }
}
