//! A tree packed for the forest's arenas, before it has a place in them
//! (fast-live-forest-growth).
//!
//! Packing a mesh is the costly half of adding a tree: simplifying its
//! curve, tessellating its far wood, ordering its resident leaves and
//! building the clusters over them. None of it needs the GPU or the forest,
//! so a worker that grew the tree packs it too and sends this instead of the
//! mesh; the render thread only copies it into its arenas (`ForestTree::place`).
use telperion_core::{
    foliage::Instances,
    material::MaterialParams,
    mesh::TreeMesh,
    motion::{MotionLimb, MotionRig},
    steps::{leaf_area, TwigLevel},
    supernatural::Reflection,
    surface::{Bounds, Curve},
    Family,
};

use super::{
    blossom::{blossoms, Blossom, PackedBlossom},
    shade::shade,
    GroupWidths,
};
use crate::{
    device::{RenderError, Result},
    forest::{
        arena::{pack_far_wood, Groups, PackedFoliage, WoodVertex},
        curve_arena::{
            pack_tree_curve, thinnest_far,
            twigs::{append, far_twigs, TwigSpan},
            CurvePointGpu, CurveSegmentGpu,
        },
    },
    material_atlas::Anatomy,
};

/// Everything `ForestTree::place` reads of one tree's mesh.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PackedTree {
    pub(crate) bounds: Bounds,
    pub(crate) motion: MotionRig,
    pub(crate) mid_limbs: Vec<MotionLimb>,
    /// Cambial fluting, spiral grain, furrow depth, and `1 / height`.
    pub(crate) curve_shape: [f32; 4],
    pub(crate) section_roundness: f64,
    pub(crate) crown: Option<Bounds>,
    pub(crate) blade: Anatomy,
    /// Whether the curve keeps every twig, as a sapling's does.
    pub(crate) full_wood: bool,
    /// Whether this tree carries real 3D volumetric `sky_visibility`.
    pub(crate) volumetric_sky: bool,
    /// The simplified curve; its segments index `points` from zero.
    pub(crate) points: Vec<CurvePointGpu>,
    pub(crate) segments: Vec<CurveSegmentGpu>,
    /// Its gathered twigs, the last of `points`.
    pub(crate) twigs: TwigSpan,
    pub(crate) wood_vertices: Vec<WoodVertex>,
    pub(crate) wood_indices: Vec<u32>,
    pub(crate) foliage: PackedFoliage,
    /// Its petals and its fruit, those it bears.
    pub(crate) blossoms: Vec<PackedBlossom>,
}

/// A tree's leaves in groups, its twigs gathered, and the crowns beside them.
pub(crate) struct Crowns {
    pub(crate) leaves: Groups,
    pub(crate) twigs: Vec<TwigLevel>,
    blossoms: Vec<Blossom>,
    passing: bool,
}

impl Crowns {
    /// Those of `mesh`, of which `known` widths, found for the same tree, are
    /// not searched for again.
    pub(crate) fn of(mesh: &TreeMesh, passing: bool, known: &GroupWidths) -> Result<Self> {
        joined(&mesh.curve)?;
        let blossoms = blossoms(mesh);
        let borne = blossoms.iter().map(|b| &b.foliage);
        let leaves = borne.chain([&mesh.foliage]).map(leaf_area).sum();
        Ok(Self {
            leaves: Groups::of(&mesh.foliage, passing, &known.crown)?,
            twigs: far_twigs(&mesh.curve, leaves, passing, &known.twigs),
            blossoms,
            passing,
        })
    }

    /// What spares the search for its widths when the tree is packed again;
    /// a `passing` year's are of a rougher look.
    pub(crate) fn widths(&self) -> Option<GroupWidths> {
        (!self.passing).then(|| GroupWidths {
            crown: self.leaves.widths().to_vec(),
            twigs: self.twigs.iter().map(|level| level.widths).collect(),
        })
    }
}

/// Refuses a curve with a run outside its points or its runs, which a mesh
/// from the wire may have: this is where a tree is packed from first.
fn joined(curve: &Curve) -> Result<()> {
    let (points, runs) = (curve.points.len(), curve.runs.len());
    let sound = curve.runs.iter().all(|run| {
        let end = run.first.checked_add(run.count);
        run.count > 0
            && end.is_some_and(|end| end as usize <= points)
            && (run.parent == u32::MAX || (run.parent as usize) < runs)
    });
    sound
        .then_some(())
        .ok_or_else(|| RenderError::InvalidInput("invalid motion run".into()))
}

impl PackedTree {
    pub(crate) fn of(mesh: &TreeMesh, blade: Anatomy, full_wood: bool) -> Result<Self> {
        Self::grouped(
            mesh,
            blade,
            full_wood,
            &Crowns::of(mesh, false, &GroupWidths::default())?,
        )
    }

    /// The same, where the groups of its `crowns` are known.
    pub(crate) fn grouped(
        mesh: &TreeMesh,
        blade: Anatomy,
        full_wood: bool,
        crowns: &Crowns,
    ) -> Result<Self> {
        let curve = &mesh.curve;
        let thin = thinnest_far(curve, full_wood);
        let element = &mesh.foliage.element;
        let (mid_limbs, owners) = super::mid::mid_ownership(curve, mesh.motion, thin)?;
        let (mut points, segments) = pack_tree_curve(curve, full_wood, &owners);
        // A near tree's packet has the finest too (`NearDetail`).
        let coarser = crowns.twigs.get(1..).unwrap_or_default();
        let twigs = append(curve, coarser, &owners, &mut points)?;
        let (mut wood_vertices, mut wood_indices, least) = pack_far_wood(curve, thin, &owners)?;
        let widest = crowns.twigs.last().map_or(&[][..], |level| &level.sticks);
        // A sapling's wood may hold its every twig as it is.
        if least > 0.0 {
            shade(
                widest,
                curve,
                &owners,
                &mut wood_vertices,
                &mut wood_indices,
            );
        }
        let limbs = |of: &Instances| {
            crate::wind::WindSolver::leaf_limb_map(curve, mesh.bounds, of, of.len(), &owners)
        };
        let own = limbs(&mesh.foliage.instances);
        let foliage = PackedFoliage::of(&mesh.foliage, &crowns.leaves, false, &own);
        let packed = |blossom: &Blossom| blossom.packed(crowns.passing, limbs);
        let blossoms = crowns.blossoms.iter().map(packed);
        let blossoms = blossoms.collect::<Result<_>>()?;
        let inverse_height = if curve.height > 1e-4 {
            1.0 / curve.height
        } else {
            0.0
        };
        let volumetric_sky = !mesh.foliage.instances.sky_visibility.is_empty()
            || curve.points.iter().any(|p| p.sky_visibility < 0.999);
        // Flush subnormal f32 values to 0.0 so CPU packing and WGSL (which may
        // flush subnormals to zero on GPUs) agree on the `cambial_f32 > 0.0` discriminator.
        let raw_cambial = curve.cambial_fluting as f32;
        let cambial_f32 = if raw_cambial >= f32::MIN_POSITIVE {
            raw_cambial
        } else {
            0.0
        };
        Ok(Self {
            bounds: mesh.bounds,
            motion: mesh.motion,
            mid_limbs,
            curve_shape: [
                cambial_f32,
                curve.spiral_grain as f32,
                curve.furrow_depth as f32,
                inverse_height as f32,
            ],
            section_roundness: element.section_roundness,
            crown: crate::submit::crown_of(&mesh.foliage),
            blade,
            full_wood,
            volumetric_sky,
            points,
            segments,
            twigs,
            wood_vertices,
            wood_indices,
            foliage,
            blossoms,
        })
    }
}

/// What a family gives its tree beside the mesh: the surface it is drawn
/// with. A growing tree keeps it from one year to the next.
#[derive(Clone)]
pub(crate) struct Dressing {
    pub(crate) phase: [f32; 4],
    pub(crate) leaf_pose: [f32; 4],
    pub(crate) material: MaterialParams,
    pub(crate) bark_seed: u32,
    pub(crate) reflection: Reflection,
    pub(crate) stalk: [f32; 4],
    pub(crate) fruit_load: f32,
}

impl Dressing {
    pub(crate) fn of(family: &Family) -> Self {
        let bloom = &family.applied().bloom;
        Self {
            phase: family.leaf_phase(family.age),
            leaf_pose: crate::scene::leaf_pose_of(family),
            material: family.drawn_material(),
            bark_seed: family.skeleton.seed,
            reflection: family.supernatural.reflection(),
            fruit_load: bloom.fruit_load(),
            stalk: [
                bloom.axis(),
                bloom.droop,
                0.5 * bloom.pedicel_width,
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
        device::Gpu,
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

    /// A forest's stores, whose places need no card but whose contents do.
    struct Stores {
        gpu: Option<Gpu>,
        curve: ForestCurveArena,
        wood: WoodArena,
        foliage: FoliageArena,
        table: ForestGpuTable,
        trees: Vec<ForestTree>,
    }

    impl Stores {
        fn new(gpu: Option<Gpu>) -> Self {
            let limits = wgpu::Limits::default();
            Self {
                gpu,
                curve: ForestCurveArena::with_limits(&limits),
                wood: WoodArena::new(&limits),
                foliage: FoliageArena::new(&limits),
                table: ForestGpuTable::new(&limits),
                trees: Vec::new(),
            }
        }

        fn arenas(&mut self) -> Arenas<'_> {
            Arenas {
                gpu: self.gpu.as_ref(),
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
            let mut packed = PackedTree::of(mesh, blade, full_wood).unwrap();
            let tree = ForestTree::place(
                id as u32,
                &mut packed,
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
                        + tree.curve_span.map_or(0, |s| s.packed_bytes())
                        + tree.crowns().map(|s| s.packed_bytes()).sum::<u64>()
                })
                .sum()
        }

        fn compact(&mut self) {
            let (trees, gpu) = (&mut self.trees, self.gpu.as_ref());
            self.wood
                .compact(gpu, trees.iter_mut().filter_map(|t| t.wood_far.as_mut()));
            self.curve
                .compact(gpu, trees.iter_mut().filter_map(|t| t.curve_span.as_mut()));
            self.foliage
                .compact(gpu, trees.iter_mut().flat_map(ForestTree::crowns_mut));
        }

        /// Every array as the card holds it, page by page.
        fn contents(&self) -> Option<Vec<Vec<u32>>> {
            let gpu = self.gpu.as_ref()?;
            let mut out = Vec::new();
            for page in self.wood.pages() {
                out.push(words(bytemuck::cast_slice(&page.vertices.read(gpu))));
                out.push(page.indices.read(gpu));
            }
            for page in self.curve.pages() {
                out.push(words(bytemuck::cast_slice(&page.points.read(gpu))));
                out.push(words(bytemuck::cast_slice(&page.segments.read(gpu))));
            }
            for page in self.foliage.pages() {
                out.push(words(bytemuck::cast_slice(&page.placements.read(gpu))));
                out.push(words(bytemuck::cast_slice(&page.clusters.read(gpu))));
            }
            Some(out)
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
        const TREES: usize = 8;
        let families: Vec<Family> = (0..TREES)
            .map(|i| {
                let mut family = Family::default();
                family.skeleton.seed = 60 + i as u32;
                family.age = 8. + i as f64;
                family
            })
            .collect();
        let mut sessions: Vec<GrowthSession> = families
            .iter()
            .map(|family| GrowthSession::begin(family.clone()).unwrap())
            .collect();
        let gpu = pollster::block_on(Gpu::request(None)).ok();
        let mut grown = Stores::new(gpu.clone());
        let mut finals = Vec::new();
        let (mut reused, mut peak, mut largest) = (0, 0, 0);
        for age in 1..=15 {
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
        let mut fresh = Stores::new(gpu);
        for (i, mesh, young) in &finals {
            fresh.put(*i, mesh, &families[*i], *young);
        }
        assert_eq!(fresh.live(), grown.live());
        assert_eq!(fresh.spare(), 0);
        assert!(fresh.contents().is_none() || fresh.contents() != grown.contents());
        // Settling moves every live span, from wherever growth left it, to
        // where a fresh forest packs it: the same words in the same places,
        // tree ids included.
        grown.compact();
        assert_eq!(grown.spare(), 0);
        assert_eq!(fresh.contents(), grown.contents());
        for (a, b) in fresh.trees.iter().zip(&grown.trees) {
            assert_eq!(a.curve_span, b.curve_span);
            assert_eq!(a.wood_far, b.wood_far);
            assert_eq!(a.foliage, b.foliage);
            assert_eq!(a.world_bounds, b.world_bounds);
        }
        assert_eq!(fresh.table.trees(), grown.table.trees());
    }

    #[test]
    fn forest_tree_keeps_exact_f32_furrow_across_fluting_and_seed() {
        use telperion_core::presets::Preset;
        let mut oak = Preset::OregonWhiteOak.parameters();
        oak.age = 15.0;
        let mesh = telperion_core::mesh::drawn(&oak).unwrap();
        let blade = crate::material_atlas::Anatomy::from_element(&mesh.foliage.element).unwrap();
        let packed = PackedTree::of(&mesh, blade, true).unwrap();
        assert_eq!(packed.curve_shape[0], 0.0);
        assert_eq!(packed.curve_shape[1], 0.0);
        // Dormant trees store full-precision f32 furrow_depth with zero quantization.
        assert_eq!(
            packed.curve_shape[2].to_bits(),
            (mesh.curve.furrow_depth as f32).to_bits(),
            "dormant furrow depth must stay bit-exact f32"
        );

        // The seed no longer displaces any precision from the depth.
        for seed in [8192, 16383] {
            let mut active = oak.clone();
            active.skeleton.seed = seed;
            active.surface.cambial_fluting = 0.65;
            let m = telperion_core::mesh::drawn(&active).unwrap();
            let p = PackedTree::of(&m, blade, true).unwrap();
            assert_eq!(
                p.curve_shape[2].to_bits(),
                (m.curve.furrow_depth as f32).to_bits()
            );
        }

        // Subnormal or underflowing f64 cambial_fluting flushes cleanly to dormant layout.
        for tiny in [1e-50_f64, f64::from(f32::MIN_POSITIVE) * 0.5] {
            let mut sub = oak.clone();
            sub.skeleton.seed = 8192;
            sub.surface.cambial_fluting = tiny;
            let m = telperion_core::mesh::drawn(&sub).unwrap();
            let p = PackedTree::of(&m, blade, true).unwrap();
            assert_eq!(p.curve_shape[0], 0.0, "tiny={tiny} must flush to 0.0");
            assert_eq!(
                p.curve_shape[2].to_bits(),
                (m.curve.furrow_depth as f32).to_bits(),
                "tiny={tiny} must store raw f32 furrow_depth, never packed seed"
            );
        }
    }

    #[test]
    fn a_curve_run_outside_its_points_is_refused_by_name() {
        let mut family = Family::default();
        family.age = 8.0;
        let mut mesh = telperion_core::mesh::drawn(&family).unwrap();
        let blade = anatomy(&mesh.foliage.element).unwrap();
        mesh.curve.runs.last_mut().unwrap().first = u32::MAX - 9;
        let refused = |e| matches!(e, crate::RenderError::InvalidInput(_));
        assert!(PackedTree::of(&mesh, blade, false).is_err_and(refused));
        let hero = crate::forest::HeroMesh::packed(std::sync::Arc::new(mesh));
        assert!(hero.is_err_and(refused));
    }

    /// A far tree draws no twig, so it keeps neither its wood nor its sway.
    #[test]
    fn a_twig_not_drawn_far_off_costs_a_far_tree_nothing() {
        let mut birch = telperion_core::presets::Preset::SilverBirch.parameters();
        birch.age = 12.0;
        let mesh = telperion_core::mesh::drawn(&birch).unwrap();
        let blade = anatomy(&mesh.foliage.element).unwrap();
        let [far, all] = [false, true].map(|full| PackedTree::of(&mesh, blade, full).unwrap());
        assert!(2 * far.mid_limbs.len() < all.mid_limbs.len());
        assert!(2 * far.wood_vertices.len() < all.wood_vertices.len());
        let radius = |limb: &MotionLimb| mesh.curve.runs[limb.run as usize].largest_radius;
        let twigs = far.mid_limbs.iter().filter(|l| radius(l) < 0.014);
        assert_eq!(twigs.count(), 0);
        let limbs = far.mid_limbs.len() as u32;
        let held = |leaf: &crate::forest::arena::CrownLeaf| leaf.shape & 0xffff < limbs;
        assert!(far.foliage.leaves.iter().all(held));
    }
}
