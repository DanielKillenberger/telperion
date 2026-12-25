//! Trees that come and go while the forest is drawn. A removed tree leaves
//! its place in the table empty, where nothing draws and nothing casts, and
//! its spans to the arenas; the next tree planted takes the place.
use telperion_core::{surface::Bounds, Family};

use crate::{
    device::{RenderError, Result},
    forest::{
        renderer::ForestRenderer,
        tree::{Dressing, PackedTree},
        wire::decode_packed_tree,
        TreePlacement,
    },
};

impl ForestRenderer {
    /// Plants a tree from the bytes `pack_tree` made of it, in the place a
    /// removed one left if there is any. Returns its index.
    pub fn plant_packed_tree(
        &mut self,
        packed: &[u8],
        family: &Family,
        placement: TreePlacement,
    ) -> Result<usize> {
        let Some(&id) = self.vacant.last() else {
            return self.add_packed_tree(packed, family, placement);
        };
        let wire = decode_packed_tree(packed)?;
        let bucket = self.bucket_of(&wire)?;
        let dressing = Dressing::of(family);
        let layers = Some(self.trees[id].atlas_layers);
        let material = &dressing.material;
        let assignment = self
            .atlas
            .assign(&self.gpu, material, wire.tree.blade, layers)?;
        self.replace(
            id, &wire.tree, bucket, dressing, placement, assignment, None,
        )?;
        self.trees[id].spawn_blend = 0.0;
        self.vacant.pop();
        Ok(id)
    }

    /// Takes streamed tree `id` out of the forest. The other trees keep
    /// their indices.
    pub fn remove_tree(&mut self, id: usize) -> Result<()> {
        let old = self.streamed(id)?;
        if self.vacant.contains(&id) || self.felling.cut(id) {
            return Err(RenderError::InvalidInput(format!(
                "tree {id} is not standing"
            )));
        }
        let (dressing, placement) = (old.dressing(), old.placement);
        let empty = PackedTree {
            // A point on the ground: whatever bounds the forest holds it.
            bounds: Bounds {
                min: telperion_core::math::Vec3::ZERO,
                max: telperion_core::math::Vec3::ZERO,
            },
            motion: old.motion,
            mid_limbs: Vec::new(),
            curve_shape: [0.0; 4],
            section_roundness: old.section_roundness,
            leaf_reference: old.leaf_reference,
            crown: None,
            blade: Default::default(),
            full_wood: false,
            volumetric_sky: false,
            points: Vec::new(),
            segments: Vec::new(),
            wood_vertices: Vec::new(),
            wood_indices: Vec::new(),
            foliage: Default::default(),
        };
        let assignment = self.atlas.keep(old.atlas_layers);
        self.replace(id, &empty, 0, dressing, placement, assignment, None)?;
        self.vacant.push(id);
        Ok(())
    }
}
