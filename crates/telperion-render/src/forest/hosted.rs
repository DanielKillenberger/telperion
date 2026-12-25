//! The forest inside another renderer's picture. A hosted frame draws the
//! trees alone into the float picture, linear and untoned, and stops there:
//! no sky, no ground, no glow, no curve. The host takes the picture's colour
//! and depth, a sample at a time where a frame has several, and lays them
//! into its own frame by their depth. Where no tree stands the depth is 1.
use telperion_core::surface::Bounds;

use crate::{
    forest::{
        renderer::{ForestRenderer, ForestStats},
        shade::{Joined, Lights},
    },
    Camera,
};

impl ForestRenderer {
    /// Draws the trees for a host at `viewport` dimensions. `picture` holds
    /// them once this returns; the work is submitted, so a pass the host
    /// submits after it on the same queue reads this frame.
    pub fn draw_hosted(&mut self, camera: &Camera, viewport: (u32, u32)) -> ForestStats {
        self.draw_core(camera, viewport, None, None).0
    }

    /// The colour (`Rgba16Float`) and depth (`Depth32Float`) of the last
    /// frame, both at `samples` samples; new textures after a resize.
    pub fn picture(&self) -> Option<[&wgpu::Texture; 2]> {
        self.hdr.picture()
    }
}

impl ForestRenderer {
    /// The space the host's own casters may stand in, or none.
    pub fn set_host_field(&mut self, field: Option<Bounds>) {
        self.host.field = field;
    }

    /// The sun the next frame from `camera` is lit by, for the host to draw
    /// what it casts under the same matrices first.
    pub fn lights(&self, camera: &Camera) -> Lights {
        let trees = self.trees.iter().map(|tree| tree.world_bounds);
        let ground = self.terrain.as_ref().map(|t| t.caster_bounds());
        let casters: Vec<_> = trees.chain(ground).chain(self.host.field).collect();
        let (wide, near, _) = self.fit_lights(self.scene.row(), camera, &casters);
        Lights {
            wide,
            near: near.map(|(light, _)| light),
            normal_offset: self.scene.row().shadow_normal_offset,
        }
    }

    /// Joins the host's depth maps, wide then near and each made as
    /// `shade::descriptor` says, with the trees' own from the next frame on.
    pub fn join_shade(&mut self, host: [&wgpu::Texture; 2]) {
        let joined = Joined::new(&self.gpu, [&self.shadow, &self.csm.near], host);
        self.shadow.read_through(joined.view(0).clone());
        self.csm.near.read_through(joined.view(1).clone());
        self.csm.rebind(&self.gpu, &mut self.shadow, &self.atlas);
        self.host.joined = Some(joined);
    }

    /// The joined maps, wide then near, for the host's own lit materials.
    pub fn shade(&self) -> Option<[&wgpu::Texture; 2]> {
        self.host.joined.as_ref().map(|j| j.maps.each_ref())
    }
}
