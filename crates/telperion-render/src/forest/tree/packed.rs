//! A tree packed for the forest's arenas, before it has a place in them
//! (fast-live-forest-growth).
//!
//! Packing a mesh is the costly half of adding a tree: simplifying its
//! curve, tessellating its far wood, ordering its resident leaves and
//! building the clusters over them. None of it needs the GPU or the forest,
//! so a worker that grew the tree packs it too and sends this instead of the
//! mesh; the render thread only copies it into its arenas (`ForestTree::place`).
use telperion_core::{
    foliage::Reference, material::MaterialParams, mesh::TreeMesh, motion::MotionRig,
    supernatural::Reflection, surface::Bounds, Family,
};

use crate::{
    device::Result,
    forest::{
        arena::{element_mean_normal, pack_far_wood, PackedFoliage, WoodVertex},
        curve_arena::{pack_tree_curve, CurvePointGpu, CurveSegmentGpu},
    },
    material_atlas::Anatomy,
};

/// Everything `ForestTree::place` reads of one tree's mesh.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PackedTree {
    pub(crate) bounds: Bounds,
    pub(crate) motion: MotionRig,
    /// Lobe depth, twist rate, lobes and one over the curve's height.
    pub(crate) curve_shape: [f32; 4],
    pub(crate) section_roundness: f64,
    /// The share of its crown the tree sheds for winter (`deciduous`).
    pub(crate) deciduous: f32,
    pub(crate) leaf_reference: Reference,
    pub(crate) crown: Option<Bounds>,
    pub(crate) blade: Anatomy,
    /// Whether the curve keeps every twig, as a sapling's does.
    pub(crate) full_wood: bool,
    /// The simplified curve; its segments index `points` from zero.
    pub(crate) points: Vec<CurvePointGpu>,
    pub(crate) segments: Vec<CurveSegmentGpu>,
    pub(crate) wood_vertices: Vec<WoodVertex>,
    pub(crate) wood_indices: Vec<u32>,
    pub(crate) foliage: PackedFoliage,
}

impl PackedTree {
    /// Packs `mesh`, keeping `resident_prefix` of a large crown resident.
    pub(crate) fn of(
        mesh: &TreeMesh,
        family: &Family,
        blade: Anatomy,
        full_wood: bool,
        resident_prefix: f32,
    ) -> Result<Self> {
        let curve = &mesh.curve;
        let element = &mesh.foliage.element;
        let (points, segments) = pack_tree_curve(curve, full_wood);
        let (wood_vertices, wood_indices) = pack_far_wood(curve)?;
        let foliage = PackedFoliage::of(
            &mesh.foliage.instances,
            crate::select::frame::sphere(element),
            element_mean_normal(element),
            resident_prefix,
        );
        let inverse_height = if curve.height > 1e-4 {
            1.0 / curve.height
        } else {
            0.0
        };
        Ok(Self {
            bounds: mesh.bounds,
            motion: mesh.motion,
            curve_shape: [
                curve.lobe_depth as f32,
                curve.twist_rate as f32,
                curve.lobes as f32,
                inverse_height as f32,
            ],
            section_roundness: element.section_roundness,
            deciduous: deciduous(family),
            leaf_reference: mesh.foliage.instances.reference,
            crown: crate::submit::crown_of(&mesh.foliage),
            blade,
            full_wood,
            points,
            segments,
            wood_vertices,
            wood_indices,
            foliage,
        })
    }
}

/// The share of its crown a tree of `family` sheds for winter: `1` for wood
/// whose leaves live one season, less the longer it keeps them, so a frost
/// season bares a birch and leaves a spruce green (the living-forest
/// goal's winter reads it from `ForestTree`).
pub(crate) fn deciduous(family: &Family) -> f32 {
    let leaf_years = family.traits.wood.leaf_years;
    if leaf_years <= 1.5 {
        1.0
    } else {
        (1.0 / leaf_years).clamp(0.0, 1.0) as f32
    }
}

/// What a family gives its tree beside the mesh: the surface it is drawn
/// with. A growing tree keeps it from one year to the next.
#[derive(Clone)]
pub(crate) struct Dressing {
    pub(crate) material: MaterialParams,
    pub(crate) reflection: Reflection,
    pub(crate) stalk: [f32; 4],
}

impl Dressing {
    pub(crate) fn of(family: &Family) -> Self {
        let bloom = &family.applied().bloom;
        Self {
            material: family.drawn_material(),
            reflection: family.supernatural.reflection(),
            stalk: [
                bloom.rachis,
                bloom.droop,
                0.5 * bloom.stamen_width,
                bloom.pedicel,
            ]
            .map(|v| v as f32),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        forest::{
            arena::{FoliageArena, WoodArena},
            curve_arena::ForestCurveArena,
            gpu_table::ForestGpuTable,
            hero_pool::HeroSource,
            tree::{Arenas, ForestTree},
            TreePlacement,
        },
        material_atlas::anatomy,
    };
    use telperion_core::{mesh::GrowthSession, Detail};

    /// A forest's stores without its GPU: placing a packed tree needs none.
    struct Stores {
        curve: ForestCurveArena,
        wood: WoodArena,
        foliage: FoliageArena,
        table: ForestGpuTable,
        trees: Vec<ForestTree>,
    }

    impl Stores {
        fn new() -> Self {
            let limits = wgpu::Limits::default();
            Self {
                curve: ForestCurveArena::with_limits(&limits),
                wood: WoodArena::new(&limits),
                foliage: FoliageArena::new(&limits),
                table: ForestGpuTable::new(&limits),
                trees: Vec::new(),
            }
        }

        fn arenas(&mut self) -> Arenas<'_> {
            Arenas {
                curve: &mut self.curve,
                wood: &mut self.wood,
                foliage: &mut self.foliage,
                table: &mut self.table,
            }
        }

        /// Adds tree `id`, or replaces it as a growing forest does: the new
        /// state is placed, then the old one's spans are given back.
        fn put(&mut self, id: usize, mesh: &TreeMesh, family: &Family, full_wood: bool) {
            let blade = anatomy(&mesh.foliage.element).unwrap();
            let bucket = self.foliage.intern_element(&mesh.foliage.element).unwrap();
            let prefix = self.foliage.resident_prefix();
            let packed = PackedTree::of(mesh, family, blade, full_wood, prefix).unwrap();
            let tree = ForestTree::place(
                id as u32,
                &packed,
                bucket,
                Dressing::of(family),
                TreePlacement::default(),
                0.3,
                HeroSource::Streaming { full_wood },
                self.arenas(),
                [0, 0],
            )
            .unwrap();
            if id < self.trees.len() {
                let old = std::mem::replace(&mut self.trees[id], tree);
                old.release(self.arenas());
            } else {
                self.trees.push(tree);
            }
        }

        fn spare(&self) -> u64 {
            self.curve.spare_bytes() + self.wood.spare_bytes() + self.foliage.spare_bytes()
        }

        fn live(&self) -> u64 {
            self.trees
                .iter()
                .map(|tree| {
                    tree.wood_far.map_or(0, |s| s.packed_bytes())
                        + tree.curve_span.map_or(0, |s| self.curve.packed_bytes(s))
                        + tree.foliage.map_or(0, |s| s.packed_bytes())
                })
                .sum()
        }

        fn compact(&mut self) {
            let trees = &mut self.trees;
            self.wood
                .compact(trees.iter_mut().filter_map(|t| t.wood_far.as_mut()));
            self.curve
                .compact(trees.iter_mut().filter_map(|t| t.curve_span.as_mut()));
            self.foliage
                .compact(trees.iter_mut().filter_map(|t| t.foliage.as_mut()));
        }

        /// Every array the GPU would read, page by page.
        fn contents(&self) -> Vec<Vec<u32>> {
            let mut out = Vec::new();
            for page in self.wood.pages() {
                out.push(words(bytemuck::cast_slice(&page.vertices.cpu)));
                out.push(page.indices.cpu.clone());
            }
            for page in self.curve.pages() {
                out.push(words(bytemuck::cast_slice(&page.points.cpu)));
                out.push(words(bytemuck::cast_slice(&page.segments.cpu)));
            }
            for page in self.foliage.pages() {
                out.push(words(bytemuck::cast_slice(&page.placements.cpu)));
                out.push(words(bytemuck::cast_slice(&page.clusters.cpu)));
            }
            out
        }
    }

    fn words(bytes: &[u8]) -> Vec<u32> {
        bytes
            .chunks_exact(4)
            .map(|word| u32::from_le_bytes(word.try_into().unwrap()))
            .collect()
    }

    fn drawn(session: &GrowthSession, age: u32) -> (TreeMesh, bool) {
        let young = age <= 4;
        let detail = if young {
            Detail::default()
        } else {
            Detail {
                min_wood_radius: 0.014,
                foliage_prefix: 0.3,
            }
        };
        let mesh = session.drawn_with_detail(f64::from(age), detail).unwrap();
        (mesh, young)
    }

    #[test]
    fn trees_grown_through_holes_settle_into_the_arenas_of_a_fresh_forest() {
        const TREES: usize = 6;
        let families: Vec<Family> = (0..TREES)
            .map(|i| {
                let mut family = Family::default();
                family.skeleton.seed = 60 + i as u32;
                family.age = 8. + i as f64;
                // Every other tree keeps its leaves three years.
                family.traits.wood.leaf_years = 1. + 2. * (i % 2) as f64;
                family
            })
            .collect();
        let mut sessions: Vec<GrowthSession> = families
            .iter()
            .map(|family| GrowthSession::begin(family.clone()).unwrap())
            .collect();
        let mut grown = Stores::new();
        let mut finals = Vec::new();
        let (mut reused, mut peak, mut largest) = (0, 0, 0);
        for age in 1..=13 {
            for (i, session) in sessions.iter_mut().enumerate() {
                if age > session.horizon() {
                    continue;
                }
                session.grow_to(f64::from(age)).unwrap();
                let (mesh, young) = drawn(session, age);
                let before = grown.spare();
                grown.put(i, &mesh, &families[i], young);
                reused += u64::from(grown.spare() < before);
                if age == session.horizon() {
                    finals.push((i, mesh, young));
                }
            }
            peak = peak.max(grown.live());
            largest = largest.max(grown.live() + grown.spare());
        }
        // Later years did go into what earlier ones left, so the arenas
        // never held twice the largest forest they drew.
        assert!(reused > 20, "only {reused} placements refilled a hole");
        assert!(grown.spare() > 0);
        assert!(
            largest < 2 * peak,
            "arenas reached {largest} B for {peak} B of trees"
        );

        finals.sort_by_key(|(i, _, _)| *i);
        let mut fresh = Stores::new();
        for (i, mesh, young) in &finals {
            fresh.put(*i, mesh, &families[*i], *young);
        }
        assert_eq!(fresh.live(), grown.live());
        assert_eq!(fresh.spare(), 0);
        assert_ne!(fresh.contents(), grown.contents());
        // Settling moves every live span, from wherever growth left it, to
        // where a fresh forest packs it: the same words in the same places,
        // tree ids, point bases and cluster parents included.
        grown.compact();
        assert_eq!(grown.spare(), 0);
        assert_eq!(fresh.contents(), grown.contents());
        for (a, b) in fresh.trees.iter().zip(&grown.trees) {
            assert_eq!(a.curve_span, b.curve_span);
            assert_eq!(a.wood_far, b.wood_far);
            assert_eq!(a.foliage, b.foliage);
            assert_eq!(a.world_bounds, b.world_bounds);
        }
        // Each tree still sheds what its family does, every year replaced.
        let sheds: Vec<f32> = grown.trees.iter().map(|tree| tree.deciduous).collect();
        assert_eq!(sheds, [1., 1. / 3., 1., 1. / 3., 1., 1. / 3.]);
        assert_eq!(fresh.table.trees(), grown.table.trees());
    }
}
