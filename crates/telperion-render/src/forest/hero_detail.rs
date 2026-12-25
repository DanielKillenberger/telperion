//! A near tree's full detail as the card reads it, made ready without a card:
//! its wood packed per run, its leaves in cluster order with the limb and sky
//! light of each, and the solver its sway comes from. It travels as a packet
//! (`wire::detail`); nothing here needs a device, so any thread can do it.

use telperion_core::{
    foliage::{Leaf, Reference},
    mesh::{self, TreeMesh},
    surface::POINT_WORDS,
    wind::WindSolver,
};

use crate::{
    forest::{
        arena::{build_morton_clusters, element_mean_normal, f16_abs, ClusterNodeGpu, ClusterSpan},
        curve_arena::{pack_detail_tree_curve, CurveSegmentGpu},
    },
    select::{frame::cull_sphere, states, CrownHead},
};

pub(super) const LEAF_BYTES: u64 = size_of::<Leaf>() as u64;

/// Wood and leaves are empty where the tree has none.
#[derive(Default)]
pub(super) struct HeroDetail {
    pub points: Vec<[u32; POINT_WORDS]>,
    pub segments: Vec<CurveSegmentGpu>,
    pub placements: Vec<Leaf>,
    /// The limb each leaf rides, and the sky it sees: opaque white past what
    /// was measured, in whole words.
    pub leaf_limbs: Vec<u32>,
    pub sky_vis: Vec<u8>,
    pub clusters: Vec<ClusterNodeGpu>,
    /// The leading placements the tree also draws as `Mid`.
    pub base_count: u32,
    pub base_clusters: ClusterSpan,
    pub extra_clusters: ClusterSpan,
    pub reference: Reference,
    pub max_leaf_scale: f32,
    pub wind: WindSolver,
    pub organ: Option<OrganDetail>,
}

/// The flowers or fruit of the mesh, beside their placements.
pub(super) struct OrganDetail {
    pub head: CrownHead,
    pub states: Vec<u8>,
    /// The limb each rides, where any moves.
    pub limbs: Vec<u32>,
    pub masses: Vec<f32>,
}

impl OrganDetail {
    fn of(foliage: &mesh::Foliage, limbs: Option<Vec<u32>>) -> Self {
        Self {
            head: CrownHead::of(&foliage.instances),
            states: states(&foliage.instances),
            limbs: limbs.unwrap_or_default(),
            masses: crate::mass::grid(&foliage.instances, crate::submit::crown_of(foliage)),
        }
    }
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
        let bearing = mesh.organ.as_ref().filter(|o| !o.instances.is_empty());
        let (points, segments) = pack_detail_tree_curve(&mesh.curve, wind.run_to_limb());
        let mut detail = Self {
            points,
            segments,
            wind,
            organ: bearing.map(|organ| OrganDetail::of(organ, organ_limbs)),
            ..Self::default()
        };
        if detail.points.is_empty() || detail.segments.is_empty() {
            (detail.points, detail.segments) = Default::default();
        }
        if !mesh.foliage.instances.is_empty() {
            detail.take_leaves(&mesh.foliage, leaf_limbs.unwrap_or_default(), base_count);
        }
        detail
    }

    fn take_leaves(&mut self, foliage: &mesh::Foliage, mut limbs: Vec<u32>, base_count: usize) {
        let (sphere, normal) = (
            cull_sphere(&foliage.element),
            element_mean_normal(&foliage.element),
        );
        let reference = foliage.instances.reference;
        let mut placements = foliage.instances.leaves.clone();
        let total = placements.len();
        limbs.resize(total, 0);
        let mut sky_vis = foliage.instances.sky_visibility.clone();
        if sky_vis.len() != total {
            sky_vis = vec![255; total];
        }
        let base_count = base_count.min(total);
        let mut cluster = |range: std::ops::Range<usize>| {
            build_morton_clusters(
                &mut placements[range.clone()],
                Some(&mut limbs[range.clone()]),
                Some(&mut sky_vis[range]),
                reference,
                sphere,
                normal,
                &mut self.clusters,
            )
        };
        self.base_clusters = cluster(0..base_count);
        self.extra_clusters = cluster(base_count..total);
        self.max_leaf_scale = placements
            .iter()
            .map(|w| f16_abs((w[2] >> 16) as u16))
            .filter(|s| s.is_finite())
            .fold(0.0_f32, f32::max);
        sky_vis.resize(total.div_ceil(4) * 4, 255);
        (self.placements, self.leaf_limbs, self.sky_vis) = (placements, limbs, sky_vis);
        (self.base_count, self.reference) = (base_count as u32, reference);
    }
}
