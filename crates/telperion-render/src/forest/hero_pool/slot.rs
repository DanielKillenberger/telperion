//! What one near tree holds: where its detail comes from, the detail on its
//! way to the card, and the slot it draws from once it is there.

use std::sync::Arc;

use telperion_core::{
    foliage::{Element, Reference},
    mesh::{self, TreeMesh},
    Family,
};

use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    foliage::Foliage,
    forest::{
        arena::{ClusterSpan, FoliageSpan},
        curve_arena::CurveSpan,
        near_wind::SlotWind,
        wire::{encode_detail, DetailOrgan, DetailPacket, PacketBytes},
    },
    scene::Scene,
};

/// Backing source for detail promotion: a retained `Arc<TreeMesh>`, a
/// lightweight `Family` recipe regenerated on demand via `mesh::drawn`, or
/// nothing at all for a streamed tree, whose detail is made ready off the
/// render thread and handed in through `ForestRenderer::submit_hero_mesh`.
#[derive(Clone)]
pub(crate) enum HeroSource {
    Mesh(Arc<TreeMesh>),
    Recipe(Box<Family>),
    Streaming { full_wood: bool },
}

pub(super) enum ResolvedMesh<'a> {
    Borrowed(&'a TreeMesh),
    Owned(Box<TreeMesh>),
}

impl std::ops::Deref for ResolvedMesh<'_> {
    type Target = TreeMesh;
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Borrowed(m) => m,
            Self::Owned(m) => m,
        }
    }
}

impl HeroSource {
    pub(super) fn resolve(&self) -> Result<ResolvedMesh<'_>> {
        match self {
            Self::Mesh(arc) => Ok(ResolvedMesh::Borrowed(arc.as_ref())),
            Self::Recipe(family) => Ok(ResolvedMesh::Owned(Box::new(mesh::drawn(family)?))),
            Self::Streaming { .. } => Err(RenderError::InvalidInput(
                "a streamed tree is promoted only from a submitted Hero mesh".into(),
            )),
        }
    }

    pub(crate) fn is_streaming(&self) -> bool {
        matches!(self, Self::Streaming { .. })
    }

    pub(crate) fn full_wood(&self) -> bool {
        matches!(self, Self::Streaming { full_wood: true })
    }
}

/// A tree's detail on its way into a slot.
pub(crate) struct NearDetail {
    pub(crate) tree_id: usize,
    pub(crate) detail: DetailPacket,
    pub(crate) wind: SlotWind,
    /// The detail of the tree's next year: it goes resident only together
    /// with that year (`update_packed_tree`), never by itself.
    pub(crate) next: bool,
    /// The frame it was handed in, or for a next year last asked about.
    pub(crate) asked: u64,
    /// The leaf element with its sections, where the mesh is of this side.
    pub(crate) element: Option<Element>,
    /// Bytes of its arrays the spare pages and `organ` hold.
    pub(super) sent: usize,
    /// Its flowers or fruit, on their way to the card.
    pub(super) organ: Option<Foliage>,
}

impl NearDetail {
    pub(crate) fn new(tree_id: usize, mut detail: DetailPacket, next: bool, asked: u64) -> Self {
        Self {
            tree_id,
            wind: SlotWind::here(std::mem::take(&mut detail.wind)),
            detail,
            next,
            asked,
            element: None,
            sent: 0,
            organ: None,
        }
    }

    /// The detail of a `mesh` at hand, whose first `base` leaves the tree
    /// also draws as `Mid`.
    pub(crate) fn of(tree_id: usize, mesh: &TreeMesh, base: usize) -> Result<Self> {
        let bytes = PacketBytes::Here(encode_detail(mesh, base)?.into());
        Ok(Self {
            element: Some(mesh.foliage.element.clone()),
            ..Self::new(tree_id, DetailPacket::read(bytes)?, false, 0)
        })
    }

    /// Lets go of what the card holds of it: it is written anew.
    pub(crate) fn restart(&mut self) {
        (self.sent, self.organ) = (0, None);
    }

    /// Whether the card holds all of it.
    pub(crate) fn whole(&self) -> bool {
        self.sent == self.detail.size()
    }
}

pub(crate) struct DetailFoliageMeta {
    pub(crate) reference: Reference,
    pub(crate) span: FoliageSpan,
    pub(crate) base_count: u32,
    pub(crate) base_clusters: ClusterSpan,
    pub(crate) extra_clusters: ClusterSpan,
}

/// Compact full-detail GPU/CPU state for one promoted forest tree.
pub(crate) struct HeroSlot {
    pub(crate) tree_id: usize,
    pub(crate) last_used_frame: u64,
    pub(crate) detail_curve: Option<CurveSpan>,
    pub(crate) detail_foliage: Option<DetailFoliageMeta>,
    pub(crate) organ: Option<Foliage>,
    pub(crate) organ_reference: Option<(Reference, f32)>,
    pub(crate) wind: SlotWind,
    pub(crate) wind_revision: u64,
    pub(crate) organ_uniform: Option<Owned>,
    pub(crate) organ_group: Option<wgpu::BindGroup>,
}

impl HeroSlot {
    /// A slot for tree `tree_id`, whose pages are in place, and where it
    /// bears one its `organ`, on the card.
    pub(super) fn new(
        (gpu, scene): (&Gpu, &Scene),
        (tree_id, stalk): (usize, [f32; 4]),
        organ: Option<(Foliage, DetailOrgan)>,
        wind: SlotWind,
        last_used_frame: u64,
    ) -> Self {
        let mut slot = Self {
            tree_id,
            last_used_frame,
            detail_curve: None,
            detail_foliage: None,
            organ: None,
            organ_reference: None,
            wind,
            wind_revision: 0,
            organ_uniform: None,
            organ_group: None,
        };
        let Some((mut organ, DetailOrgan { element, head })) = organ else {
            return slot;
        };
        organ.set_emerge_coeff(crate::forest::tree::HERO_EMERGE_BAND_COEFF);
        organ.set_stalk(stalk[0], stalk[3], stalk[1]);
        let radius = crate::select::frame::sphere(&crate::card::carded(&element))[3];
        let (uniform, group) = scene.create_uniform_buffer(gpu, "hero organ uniforms");
        slot.organ = Some(organ);
        slot.organ_reference = Some((head.reference, radius));
        slot.organ_uniform = Some(uniform);
        slot.organ_group = Some(group);
        slot
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.organ.as_ref().map_or(0, Foliage::bytes)
            + self.organ_uniform.as_ref().map_or(0, |b| b.size())
    }
}
