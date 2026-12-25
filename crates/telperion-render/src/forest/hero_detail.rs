//! A near tree's full detail as the card reads it, made ready without a card:
//! its wood packed per run, its leaves in cluster order with the limb and sky
//! light of each, and the solver its sway comes from. `HeroPool` puts it into
//! a slot's pages; nothing here needs a device, so any thread can do it.

use telperion_core::{
    foliage::{Leaf, Reference},
    mesh::{self, TreeMesh},
    surface::POINT_WORDS,
    wind::WindSolver,
};

use crate::{
    device::{RenderError, Result},
    forest::{
        arena::{
            build_morton_clusters, element_mean_normal, f16_abs, ClusterNodeGpu, ClusterSpan,
            CLUSTER_NODE_BYTES,
        },
        curve_arena::{
            pack_detail_tree_curve, CurveSegmentGpu, PAGE_SEGMENT_CEILING, POINT_BYTES,
            SEGMENT_BYTES,
        },
    },
    select::frame::cull_sphere,
};

pub(super) const LEAF_BYTES: u64 = size_of::<Leaf>() as u64;

pub(super) struct DetailCurve {
    pub points: Vec<[u32; POINT_WORDS]>,
    pub segments: Vec<CurveSegmentGpu>,
}

pub(super) struct DetailFoliage {
    pub placements: Vec<Leaf>,
    pub leaf_limbs: Vec<u32>,
    pub sky_vis: Vec<u8>,
    pub clusters: Vec<ClusterNodeGpu>,
    /// The leading placements the tree also draws as `Mid`.
    pub base_count: u32,
    pub base_clusters: ClusterSpan,
    pub extra_clusters: ClusterSpan,
    pub reference: Reference,
    pub max_leaf_scale: f32,
}

pub(super) struct HeroDetail {
    pub curve: Option<DetailCurve>,
    pub foliage: Option<DetailFoliage>,
    pub wind: WindSolver,
    /// The limb each organ of the mesh rides.
    pub organ_limbs: Option<Vec<u32>>,
}

impl HeroDetail {
    /// The detail of `mesh`, whose first `base_count` leaves the tree also
    /// draws as `Mid`.
    pub fn of(mesh: &TreeMesh, base_count: usize) -> Self {
        let mut wind = WindSolver::default();
        wind.set_tree(
            &mesh.curve,
            mesh.motion,
            mesh.bounds,
            Some(&mesh.foliage.instances),
            mesh.organ.as_ref().map(|o| &o.instances),
        );
        let (leaf_limbs, organ_limbs) = wind.take_lazy_maps();
        let (points, segments) = pack_detail_tree_curve(&mesh.curve, wind.run_to_limb());
        let curve = (!points.is_empty() && !segments.is_empty())
            .then_some(DetailCurve { points, segments });
        let foliage = (!mesh.foliage.instances.is_empty())
            .then(|| DetailFoliage::of(&mesh.foliage, leaf_limbs.unwrap_or_default(), base_count));
        Self {
            curve,
            foliage,
            wind,
            organ_limbs,
        }
    }

    /// Refuses, by name, an array no buffer of `hard_limit` bytes holds.
    pub fn validate(&self, hard_limit: u64) -> Result<()> {
        let fits = |buffer, count: usize, width: u64, most: u64| {
            let bytes = (count as u64).checked_mul(width).unwrap_or(u64::MAX);
            if count as u64 > most || bytes > hard_limit {
                return Err(RenderError::Oversize {
                    buffer,
                    bytes,
                    limit: hard_limit.min(most.saturating_mul(width)),
                });
            }
            Ok(())
        };
        let any = u64::from(u32::MAX);
        if let Some(curve) = &self.curve {
            let (points, segments) = (curve.points.len(), curve.segments.len());
            fits("forest detail curve points", points, POINT_BYTES, any)?;
            let most = PAGE_SEGMENT_CEILING;
            fits(
                "forest detail curve segments",
                segments,
                SEGMENT_BYTES,
                most,
            )?;
        }
        if let Some(leaves) = &self.foliage {
            let (count, nodes) = (leaves.placements.len(), leaves.clusters.len());
            fits("detail foliage placements", count, LEAF_BYTES, any)?;
            fits("detail foliage limbs", count, 4, any)?;
            fits("detail foliage clusters", nodes, CLUSTER_NODE_BYTES, any)?;
        }
        Ok(())
    }
}

impl DetailFoliage {
    fn of(foliage: &mesh::Foliage, mut leaf_limbs: Vec<u32>, base_count: usize) -> Self {
        let (sphere, normal) = (
            cull_sphere(&foliage.element),
            element_mean_normal(&foliage.element),
        );
        let reference = foliage.instances.reference;
        let mut placements = foliage.instances.leaves.clone();
        let total = placements.len();
        let mut sky_vis = if foliage.instances.sky_visibility.len() == total {
            foliage.instances.sky_visibility.clone()
        } else {
            Vec::new()
        };
        let max_leaf_scale = placements
            .iter()
            .map(|w| f16_abs((w[2] >> 16) as u16))
            .filter(|s| s.is_finite())
            .fold(0.0_f32, f32::max);
        let base_count = base_count.min(total);
        let has_limbs = leaf_limbs.len() == total;
        let has_sky = sky_vis.len() == total;
        let mut clusters = Vec::new();
        let mut cluster = |range: std::ops::Range<usize>| {
            build_morton_clusters(
                &mut placements[range.clone()],
                has_limbs.then(|| &mut leaf_limbs[range.clone()]),
                has_sky.then(|| &mut sky_vis[range.clone()]),
                reference,
                sphere,
                normal,
                &mut clusters,
            )
        };
        let base_clusters = cluster(0..base_count);
        let extra_clusters = if base_count < total {
            cluster(base_count..total)
        } else {
            ClusterSpan::default()
        };
        Self {
            placements,
            leaf_limbs,
            sky_vis,
            clusters,
            base_count: base_count as u32,
            base_clusters,
            extra_clusters,
            reference,
            max_leaf_scale,
        }
    }
}
