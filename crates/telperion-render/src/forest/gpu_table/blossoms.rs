//! The rows of the crowns a tree bears beside its leaves: its petals and its
//! fruit. Each is drawn as if it were a tree, by the row of the tree that
//! bears it with its own box, material and shadow. The rows stand behind the
//! trees', each in a place of its own until it is given back, so a tree that
//! comes into flower or drops its petals moves no other row.
use telperion_core::foliage::Reference;

use super::{ForestMaterialGpu, ForestTreeGpu};
use telperion_core::material::MaterialParams;

/// What a blossom's row does not share with its tree's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BlossomRow {
    pub tree: u32,
    pub material: u32,
    pub reference: Reference,
    pub overlap: f32,
    /// How many leaves or groups its page holds.
    pub resident: u32,
    /// How ripe its fruit is, below nought if it is petals.
    pub ripe: f32,
    /// How many of them the wide and the near shadow map draw.
    pub casters: [f32; 2],
}

impl BlossomRow {
    fn over(&self, tree: &ForestTreeGpu) -> ForestTreeGpu {
        let mut row = *tree;
        let Reference { min, extent } = self.reference;
        let lanes = |v: telperion_core::math::Vec3, w| [v.x as f32, v.y as f32, v.z as f32, w];
        let resident = self.resident as f32;
        row.sin_cos_mat_h[2] = self.material as f32;
        row.crown_max_phase[3] = self.ripe;
        row.box_min_overlap = lanes(min, self.overlap);
        row.box_ext_prefix = lanes(extent, resident);
        row.base_min_scale = lanes(min, 1.0);
        row.base_ext_scale = lanes(extent, 0.0);
        let [wide, near] = self.casters;
        row.shadow_meta = [row.shadow_meta[0], resident, wide, near];
        row
    }
}

/// The rows held, and the places free between them.
#[derive(Default)]
pub(super) struct Blossoms {
    rows: Vec<Option<BlossomRow>>,
}

impl Blossoms {
    /// Puts `row` in the first free place and returns it.
    pub(super) fn hold(&mut self, row: BlossomRow) -> u32 {
        let free = self.rows.iter().position(Option::is_none);
        let place = free.unwrap_or(self.rows.len());
        self.rows.resize(self.rows.len().max(place + 1), None);
        self.rows[place] = Some(row);
        place as u32
    }

    pub(super) fn free(&mut self, place: u32) {
        self.rows[place as usize] = None;
        let held = self.rows.iter().rposition(Option::is_some);
        self.rows.truncate(held.map_or(0, |last| last + 1));
    }

    pub(super) fn get(&self, place: u32) -> Option<&BlossomRow> {
        self.rows.get(place as usize)?.as_ref()
    }

    pub(super) fn get_mut(&mut self, place: u32) -> Option<&mut BlossomRow> {
        self.rows.get_mut(place as usize)?.as_mut()
    }

    pub(super) fn clear(&mut self) {
        self.rows.clear();
    }

    /// Where the first stands behind `trees` rows: at a power of two, for a
    /// flower's flutter hangs on its row and is not to change with every tree.
    pub(super) fn first(trees: usize) -> usize {
        trees.next_power_of_two()
    }

    /// How many rows `trees` trees and these take.
    pub(super) fn all(&self, trees: usize) -> usize {
        match self.rows.len() {
            0 => trees,
            held => Self::first(trees) + held,
        }
    }

    /// Every row, the trees' first.
    pub(super) fn behind(&self, trees: &[ForestTreeGpu]) -> Vec<ForestTreeGpu> {
        let mut rows = trees.to_vec();
        rows.resize(Self::first(trees.len()), bytemuck::Zeroable::zeroed());
        let own = |row: &Option<BlossomRow>| match row {
            Some(row) => row.over(&trees[row.tree as usize]),
            None => bytemuck::Zeroable::zeroed(),
        };
        rows.extend(self.rows.iter().map(own));
        rows
    }
}

/// The thickness from which a leaf no longer curls (`leaf_surface_curl`).
const STIFF: f32 = 4.0;
/// Bit of the leaf's atlas layer: it is not cut by the leaf's outline.
const UNCUT: u32 = 1 << 31;

impl ForestMaterialGpu {
    /// The material of the petals and the fruit of a tree whose leaves have
    /// this one, in the same rows, as `scene::frame::organ` gives it to those
    /// near by. `forest_flower.wgsl` reads it.
    pub(crate) fn blossom(&self, m: &MaterialParams) -> Self {
        let rgb = |r: f64, g: f64, b: f64, w: f32| [r as f32, g as f32, b as f32, w];
        let front = |w| {
            rgb(
                m.bloom_front_red,
                m.bloom_front_green,
                m.bloom_front_blue,
                w,
            )
        };
        let mut own = *self;
        own.leaf_front = front(self.leaf_front[3]);
        own.leaf_back = rgb(
            m.bloom_back_red,
            m.bloom_back_green,
            m.bloom_back_blue,
            self.leaf_back[3],
        );
        own.transmission = front(self.transmission[3]);
        // Stiff to what bends a leaf, with its true thickness beside.
        own.leaf_colour_detail = [self.leaf_detail[0], 0.0, 0.0, self.leaf_colour_detail[3]];
        own.leaf_detail = [STIFF, self.leaf_detail[1], self.leaf_detail[2], 0.0];
        own.margin = rgb(
            m.bloom_eye_red,
            m.bloom_eye_green,
            m.bloom_eye_blue,
            m.bloom_eye_share as f32,
        );
        own.canopy[0] = 0.0;
        own.leaf_dead = rgb(
            m.fruit_red,
            m.fruit_green,
            m.fruit_blue,
            m.fruit_roughness as f32,
        );
        own.leaf_reflection[3] = 0.0;
        own.bark_height[2] = 0.0;
        own.bark_height[3] = 0.0;
        own.leaf_pose = [0.0; 4];
        // No season tints it.
        own.phenology = [0.0, 0.0, 0.0, 1.0];
        own.atlas_layers[1] |= UNCUT;
        own
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(tree: u32) -> BlossomRow {
        BlossomRow {
            tree,
            material: 7,
            reference: Reference::default(),
            overlap: 0.25,
            resident: 90,
            ripe: 0.5,
            casters: [30.0, 60.0],
        }
    }

    fn trees(count: usize) -> Vec<ForestTreeGpu> {
        let one = |i: usize| {
            let mut tree: ForestTreeGpu = bytemuck::Zeroable::zeroed();
            tree.pos_yaw[0] = i as f32;
            tree
        };
        (0..count).map(one).collect()
    }

    #[test]
    fn a_tree_in_flower_moves_no_other_row() {
        let trees = trees(5);
        let mut held = Blossoms::default();
        // A forest without flowers holds its trees' rows alone.
        assert_eq!(held.all(5), 5);
        let places = [3, 1, 4].map(|tree| held.hold(row(tree)));
        assert_eq!(places, [0, 1, 2]);
        let before = held.behind(&trees);
        assert_eq!(before.len(), held.all(5));
        assert_eq!(before[..5], trees);
        assert_eq!(before[8].pos_yaw[0], 3.0);
        assert_eq!(before[9].shadow_meta, [0.0, 90.0, 30.0, 60.0]);
        // One drops its petals, and another comes into flower in its place.
        held.free(places[1]);
        let bare = held.behind(&trees);
        assert_eq!([bare[8], bare[10]], [before[8], before[10]]);
        assert_eq!(held.hold(row(0)), places[1]);
        let after = held.behind(&trees);
        assert_eq!(after[..9], before[..9]);
        assert_eq!((after[9].pos_yaw[0], after[10]), (0.0, before[10]));
        for place in places {
            held.free(place);
        }
        assert_eq!(held.all(5), 5);
    }
}
