//! Trunk carvings on placed trees (`crate::carving`): each tree's portrait
//! a layer of the forest's map, looked up by tree id in the wood's vertex
//! stage, so Mid, Far and promoted trees read the same carving.
use super::ForestRenderer;
use crate::{carving::TrunkCarving, device::RenderError, Result};

impl ForestRenderer {
    /// Carves `rgba` (`CARVING_SIDE`² RGBA8: relief, burn, mask) into the
    /// trunk of tree `tree` (the index `add_tree` returned). At most
    /// `MAX_CARVINGS` trees carry one at a time; a tree past them, an
    /// unknown tree or a map of another size is refused by name.
    pub fn set_tree_trunk_carving(
        &mut self,
        tree: usize,
        rgba: &[u8],
        carving: TrunkCarving,
    ) -> Result<()> {
        if tree >= self.trees.len() {
            return Err(RenderError::InvalidInput(format!(
                "no tree {tree} to carve: the forest holds {}",
                self.trees.len()
            )));
        }
        let capacity = crate::carving::MAX_CARVINGS as u32;
        let trunk = &self.trees[tree].trunk_line;
        if self
            .atlas
            .carvings
            .set(&self.gpu, tree as u32, rgba, carving, trunk, capacity)?
        {
            self.csm.rebind(&self.gpu, &mut self.shadow, &self.atlas);
        }
        self.carving_changed();
        Ok(())
    }

    /// Lets tree `tree`'s carving go; its bark draws as it did before.
    pub fn clear_tree_trunk_carving(&mut self, tree: usize) {
        self.atlas.carvings.clear(&self.gpu, tree as u32);
        self.carving_changed();
    }

    fn carving_changed(&mut self) {
        let bands = self.atlas.carvings.bands();
        if bands != self.curve_arena.bands {
            self.curve_arena.bands = bands;
            self.curve_arena.invalidate();
        }
        self.shadow_state.invalidate();
        self.near_shadow_state.invalidate();
    }
}
