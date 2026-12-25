//! A growing forest: a streamed tree's next year takes its place.
//!
//! A worker packs each year of a tree (`pack_tree`) and the render thread
//! only copies the bytes into the arenas (`add_packed_tree`,
//! `update_packed_tree`). The spans a replaced year leaves are holes the
//! next placement refills, so growth never repacks an arena; a pause in
//! growth may settle them once (`compact_if_fragmented`).
use telperion_core::{mesh::TreeMesh, Family};

use crate::{
    device::{RenderError, Result},
    forest::{
        arena::{resident_leaves, DEFAULT_RESIDENT_PREFIX},
        hero_pool::{HeroSource, NearDetail, Placing},
        renderer::{arenas, union_bounds, ForestRenderer},
        streaming::staging::shares_leaves,
        tree::{Dressing, ForestTree, PackedTree},
        wire::{decode_packed_tree, encode_packed_tree},
        ForestTier, TreePlacement,
    },
    material_atlas::{anatomy, Anatomy, Assignment},
    Camera,
};

impl ForestRenderer {
    /// Replace one tree by a new growth state. Only that tree changes spans and GPU row.
    pub fn update_tree_streaming(
        &mut self,
        tree_id: usize,
        mesh: &TreeMesh,
        family: &Family,
        placement: TreePlacement,
    ) -> Result<()> {
        self.update_streamed(
            tree_id,
            mesh,
            family,
            placement,
            anatomy(&mesh.foliage.element)?,
            false,
            None,
        )
    }

    fn streamed(&self, tree_id: usize) -> Result<&ForestTree> {
        self.trees
            .get(tree_id)
            .filter(|t| t.hero_source.is_streaming())
            .ok_or_else(|| RenderError::InvalidInput(format!("no streamed tree {tree_id}")))
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn update_streamed(
        &mut self,
        tree_id: usize,
        mesh: &TreeMesh,
        family: &Family,
        placement: TreePlacement,
        blade: Anatomy,
        full_wood: bool,
        hero: Option<TreeMesh>,
    ) -> Result<()> {
        let layers = self.streamed(tree_id)?.atlas_layers;
        let dressing = Dressing::of(family);
        let assignment = self
            .atlas
            .assign(&self.gpu, &dressing.material, blade, Some(layers))?;
        crate::submit::fits(&self.gpu.device.limits(), mesh)?;
        let bucket = self.foliage_arena.intern_element(&mesh.foliage.element)?;
        let prefix = self.foliage_arena.resident_prefix();
        let packed = PackedTree::of(mesh, blade, full_wood, prefix)?;
        let refresh = self.needs_hero_refresh(tree_id);
        let detail = hero.as_ref().or_else(|| full_wood.then_some(mesh));
        let detail = match detail.filter(|_| refresh) {
            Some(full) => Some(self.next_detail(tree_id, mesh, full)?),
            None => None,
        };
        self.replace(
            tree_id, &packed, bucket, dressing, placement, assignment, detail,
        )
    }

    /// The detail `full` holds of streamed tree `tree_id`'s next year, which
    /// the arenas will show as `shown`.
    fn next_detail(&self, tree_id: usize, shown: &TreeMesh, full: &TreeMesh) -> Result<NearDetail> {
        crate::submit::fits(&self.gpu.device.limits(), full)?;
        let shown = match shown.foliage.instances.is_empty() {
            true => &full.foliage.instances,
            false => &shown.foliage.instances,
        };
        let base = resident_leaves(self.foliage_arena.resident_prefix(), shown);
        NearDetail::of(tree_id, full, base)
    }

    /// The bytes a worker sends for `mesh` in place of the mesh: the tree
    /// packed for this renderer's arenas (`add_packed_tree`).
    pub fn pack_tree(mesh: &TreeMesh, full_wood: bool) -> Result<Vec<u8>> {
        let blade = anatomy(&mesh.foliage.element)?;
        let packed = PackedTree::of(mesh, blade, full_wood, DEFAULT_RESIDENT_PREFIX)?;
        encode_packed_tree(&packed, &mesh.foliage.element)
    }

    /// Adds a streamed tree from the bytes `pack_tree` made of its mesh,
    /// copying them into the arenas: nothing is decoded to a mesh, simplified
    /// or clustered on this thread. Its Hero mesh streams in as for
    /// `add_tree_streaming`.
    pub fn add_packed_tree(
        &mut self,
        packed: &[u8],
        family: &Family,
        placement: TreePlacement,
    ) -> Result<usize> {
        let wire = decode_packed_tree(packed)?;
        let bucket = wire.element.bucket(&mut self.foliage_arena)?;
        let tree_id = self.next_tree_id()?;
        let dressing = Dressing::of(family);
        let blade = wire.tree.blade;
        let assignment = self
            .atlas
            .assign(&self.gpu, &dressing.material, blade, None)?;
        let tree = ForestTree::place(
            tree_id,
            &wire.tree,
            bucket,
            dressing,
            placement,
            self.policy.mid_prefix,
            HeroSource::Streaming {
                full_wood: wire.tree.full_wood,
            },
            arenas!(self),
            assignment.layers,
        )?;
        Ok(self.admit(tree, assignment))
    }

    /// Replaces streamed tree `tree_id` by its next packed state, where it
    /// stands and dressed as it was. A near tree stays near where `hero` is
    /// the same state's full mesh, or its detail is ready (`stage_next`), and
    /// draws as `Mid` where neither is.
    pub fn update_packed_tree(
        &mut self,
        tree_id: usize,
        packed: &[u8],
        hero: Option<&TreeMesh>,
    ) -> Result<()> {
        let old = self.streamed(tree_id)?;
        let (dressing, placement, layers) = (old.dressing(), old.placement, old.atlas_layers);
        let wire = decode_packed_tree(packed)?;
        let bucket = wire.element.bucket(&mut self.foliage_arena)?;
        let blade = wire.tree.blade;
        let assignment = self
            .atlas
            .assign(&self.gpu, &dressing.material, blade, Some(layers))?;
        let refresh = self.needs_hero_refresh(tree_id);
        let staged = self.take_next(tree_id);
        let next = match hero {
            _ if !refresh => None,
            Some(full) => {
                crate::submit::fits(&self.gpu.device.limits(), full)?;
                let base = match wire.tree.foliage.leaves.len() {
                    0 => resident_leaves(
                        self.foliage_arena.resident_prefix(),
                        &full.foliage.instances,
                    ),
                    shown => shown,
                };
                Some(NearDetail::of(tree_id, full, base)?)
            }
            None => staged,
        };
        self.replace(
            tree_id, &wire.tree, bucket, dressing, placement, assignment, next,
        )
    }

    /// Puts a packed state in tree `tree_id`'s place. Only that tree changes
    /// spans and GPU row; the spans it leaves are free for the next tree.
    #[allow(clippy::too_many_arguments)]
    fn replace(
        &mut self,
        tree_id: usize,
        packed: &PackedTree,
        bucket: u32,
        dressing: Dressing,
        placement: TreePlacement,
        assignment: Assignment,
        detail: Option<NearDetail>,
    ) -> Result<()> {
        let full_wood = packed.full_wood;
        let retired = self.packed_bytes(&self.trees[tree_id]);
        let previous_row = self.gpu_table.trees()[tree_id];
        let mut tree = ForestTree::place(
            tree_id as u32,
            packed,
            bucket,
            dressing,
            placement,
            self.policy.mid_prefix,
            HeroSource::Streaming { full_wood },
            arenas!(self),
            assignment.layers,
        )?;
        let old = &self.trees[tree_id];
        if let Some(detail) = detail {
            let shown = tree.foliage.map(|s| s.resident_count);
            let slot = self.hero_pool.slot_for(tree_id, &[], |_| false);
            let result = shares_leaves(&detail.detail, shown).and_then(|()| {
                let mut with = Placing {
                    gpu: &self.gpu,
                    scene: &self.scene,
                    pipelines: &self.foliage_pipelines,
                    arena: &mut self.foliage_arena,
                };
                slot.map_or(Ok(()), |index| {
                    self.hero_pool.place(&mut with, detail, tree.stalk, index)
                })
            });
            if let Err(err) = result {
                let _ = self.gpu_table.set_tree(tree_id as u32, previous_row);
                tree.release(arenas!(self));
                return Err(err);
            }
            self.replaced_hero = true;
            tree.hero_blend = old.hero_blend;
            tree.detail_blend = if old.hero_source.full_wood() && !full_wood {
                1.0
            } else {
                old.detail_blend
            };
            tree.hero_wind_blend = old.hero_wind_blend;
        } else {
            self.hero_pool.remove(tree_id);
        }
        if self.atlas.commit(&self.gpu, assignment) {
            self.csm.rebind(&self.gpu, &mut self.shadow, &self.atlas);
        }
        tree.last_tier = old.last_tier;
        tree.norm_px = old.norm_px;
        tree.far_wind.resume(old.far_wind);
        self.gpu_table.trees_mut()[tree_id].wind_sway = tree.far_wind.wind_sway();
        self.live_bytes = self.live_bytes - retired + self.packed_bytes(&tree);
        let prev = old.world_bounds;
        self.trees[tree_id].release(arenas!(self));
        self.trees[tree_id] = tree;
        self.forget_detail(tree_id);
        self.wind_pool.invalidate_mid();
        // A carving stays on the trunk as it grows: its axis is the new state's.
        let trunk = &self.trees[tree_id].trunk_line;
        self.atlas
            .carvings
            .recentre(&self.gpu, tree_id as u32, trunk);
        self.refit_fell(tree_id);
        let next = self.trees[tree_id].world_bounds;
        // Most updates only extend the box. If a tree owned an extreme and
        // shrank away from it, the near shadow fit must forget it immediately.
        let bounds = self.bounds.unwrap_or(prev);
        let retracts = (prev.min.x == bounds.min.x && next.min.x > prev.min.x)
            || (prev.min.y == bounds.min.y && next.min.y > prev.min.y)
            || (prev.min.z == bounds.min.z && next.min.z > prev.min.z)
            || (prev.max.x == bounds.max.x && next.max.x < prev.max.x)
            || (prev.max.y == bounds.max.y && next.max.y < prev.max.y)
            || (prev.max.z == bounds.max.z && next.max.z < prev.max.z);
        self.bounds = if retracts {
            self.trees
                .iter()
                .map(|t| t.world_bounds)
                .reduce(union_bounds)
        } else {
            Some(union_bounds(bounds, next))
        };
        self.invalidate_growth();
        Ok(())
    }

    pub(in crate::forest) fn invalidate_growth(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.shadow_state.invalidate();
        self.near_shadow_state.invalidate();
        self.foliage_selector.invalidate();
        self.curve_arena.invalidate();
    }

    /// Bytes the arenas hold in holes: spans of replaced trees that no
    /// later tree has reused yet.
    pub fn growth_spare_bytes(&self) -> u64 {
        self.wood_arena.spare_bytes()
            + self.curve_arena.spare_bytes()
            + self.foliage_arena.spare_bytes()
    }

    /// The settle hook for a pause in growth: repacks the arenas when their
    /// holes hold more than a quarter of what the trees do, and says whether
    /// it did. Growth itself never repacks; it refills holes.
    pub fn compact_if_fragmented(&mut self) -> bool {
        let fragmented = self.growth_spare_bytes().saturating_mul(4) > self.live_bytes;
        if fragmented {
            self.compact_growth_arenas();
        }
        fragmented
    }

    /// Repack only currently referenced spans, into the order a fresh forest
    /// holds them, holes or none. Keep the pipelines, material and element
    /// tables, wind states, and tree identities intact.
    pub fn compact_growth_arenas(&mut self) {
        self.wood_arena
            .compact(self.trees.iter_mut().filter_map(|t| t.wood_far.as_mut()));
        self.curve_arena
            .compact(self.trees.iter_mut().filter_map(|t| t.curve_span.as_mut()));
        self.foliage_arena
            .compact(self.trees.iter_mut().filter_map(|t| t.foliage.as_mut()));
        self.bounds = self
            .trees
            .iter()
            .map(|tree| tree.world_bounds)
            .reduce(union_bounds);
        self.compactions += 1;
        self.batch_state.clear();
        self.shadow_state.clear();
        self.near_shadow_state.clear();
        self.foliage_selector.clear();
        if let Some(mirror) = self.reflection.as_mut() {
            mirror.clear_packs();
        }
        self.invalidate_growth();
    }

    pub fn growth_compactions(&self) -> u32 {
        self.compactions
    }

    /// For each tree, the 1080p-normalized pixels one metre of it spans in
    /// `camera`'s view, `0` for a tree outside it: how visible a year of
    /// growth is, which is what a display pack of that year is worth.
    pub fn view_scales(&self, camera: &Camera, viewport: (u32, u32)) -> Vec<f32> {
        let (pose, viewport) = self.lod.selection(camera, viewport);
        let camera = &pose;
        let aspect = crate::pass::aspect_of(viewport);
        let planes = crate::select::frame::planes(&camera.view_projection(aspect));
        let ppm = crate::select::frame::pixels_per_metre(
            f64::from(viewport.1.max(1)),
            camera.field_of_view,
        );
        self.trees
            .iter()
            .map(|tree| {
                let bounds = tree.world_bounds;
                let seen = self.policy.classify_with(
                    bounds,
                    camera,
                    viewport,
                    &planes,
                    ppm,
                    ForestTier::Culled,
                );
                let height = (bounds.max.y - bounds.min.y).max(1e-3);
                (seen.norm_px / height) as f32
            })
            .collect()
    }
}
