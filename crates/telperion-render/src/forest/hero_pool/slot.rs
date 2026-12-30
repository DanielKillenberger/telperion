//! What one near tree holds: where its detail comes from, the detail on its
//! way to the card, and the slot it draws from once it is there.

use std::sync::Arc;
#[cfg(any(test, target_arch = "wasm32"))]
use telperion_core::foliage::Develops;

use telperion_core::{
    foliage::{Element, Reference},
    mesh::{self, TreeMesh},
    steps::TwigLevel,
    Family,
};

use crate::{
    buffer::Owned,
    device::{Gpu, RenderError, Result},
    foliage::Foliage,
    forest::{
        arena::{FoliageSpan, PackedFoliage},
        curve_arena::CurveSpan,
        near_wind::SlotWind,
        tree::{Crowns, GroupWidths},
        wire::{encode_detail, DetailOrgan, DetailPacket, PacketBytes},
    },
    scene::Scene,
    wind::WindSolver,
};

/// Backing source for detail promotion: a retained mesh, its encoded detail, a
/// lightweight `Family` recipe regenerated on demand via `mesh::drawn`, or
/// nothing at all for a streamed tree, whose detail is made ready off the
/// render thread and handed in through `ForestRenderer::submit_hero_mesh`.
#[derive(Clone)]
pub(crate) enum HeroSource {
    Mesh(Arc<TreeMesh>),
    #[cfg(any(test, target_arch = "wasm32"))]
    Prepared {
        bytes: Arc<[u8]>,
        element: Box<Element>,
        flowers: Option<Develops>,
    },
    Recipe(Box<Family>),
    Streaming {
        full_wood: bool,
    },
}

impl HeroSource {
    /// Pay the cost of packing once at placement for a small, fixed plant
    /// which will enter and leave close slots during a walk.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn prepared(mesh: Arc<TreeMesh>, limits: &wgpu::Limits) -> Result<Self> {
        crate::submit::fits(limits, &mesh)?;
        let flowers = Self::Mesh(Arc::clone(&mesh)).flowers();
        Ok(Self::Prepared {
            element: Box::new(mesh.foliage.element.clone()),
            bytes: encode_detail(&mesh.into())?.into(),
            flowers,
        })
    }

    pub(super) fn resolve(&self, tree_id: usize, limits: &wgpu::Limits) -> Result<NearDetail> {
        let mesh = match self {
            Self::Mesh(mesh) => Arc::clone(mesh),
            Self::Recipe(family) => Arc::new(mesh::drawn(family)?),
            #[cfg(any(test, target_arch = "wasm32"))]
            Self::Prepared { bytes, element, .. } => {
                return NearDetail::retained(tree_id, Arc::clone(bytes), element);
            }
            Self::Streaming { .. } => {
                return Err(RenderError::InvalidInput(
                    "a streamed tree is promoted only from a submitted Hero mesh".into(),
                ))
            }
        };
        crate::submit::fits(limits, &mesh)?;
        NearDetail::of(tree_id, &mesh.into())
    }

    /// Whether the detail bears flowers, fruit or prickles, and then what they
    /// carry of their own. A streamed tree's says so itself, once handed in.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn flowers(&self) -> Option<Develops> {
        match self {
            Self::Mesh(mesh) => match &mesh.organ {
                Some(organ) => Some(crate::select::CrownHead::of(&organ.instances).develops),
                None => mesh.thorns.as_ref().map(|_| Develops::Not),
            },
            Self::Recipe(family) => {
                let family = family.applied();
                let prickly = family.traits.form.prickle_density > 0.0;
                family.bloom.flowers().or(prickly.then_some(Develops::Not))
            }
            Self::Prepared { flowers, .. } => *flowers,
            Self::Streaming { .. } => None,
        }
    }

    pub(crate) fn is_streaming(&self) -> bool {
        matches!(self, Self::Streaming { .. })
    }

    pub(crate) fn full_wood(&self) -> bool {
        matches!(self, Self::Streaming { full_wood: true })
    }
}

/// A tree's full mesh, and the crown in it packed for the forest's arenas.
/// Packing takes many times as long as a frame: `packed` belongs off the
/// render thread, and a mesh that comes without waits for it as it is handed
/// in.
#[derive(Clone)]
pub struct HeroMesh {
    pub(crate) mesh: Arc<TreeMesh>,
    pub(crate) crown: Option<(Arc<PackedFoliage>, Arc<[TwigLevel]>)>,
}

impl HeroMesh {
    pub fn packed(mesh: Arc<TreeMesh>) -> Result<Self> {
        Self::packed_with(mesh, &GroupWidths::default())
    }

    /// The same, where `widths` were found when its far crown was packed.
    pub(crate) fn packed_with(mesh: Arc<TreeMesh>, widths: &GroupWidths) -> Result<Self> {
        let crowns = Crowns::of(&mesh, false, widths)?;
        Ok(Self::grouped(mesh, &crowns))
    }

    /// The same, where its `crowns` are known.
    pub(crate) fn grouped(mesh: Arc<TreeMesh>, crowns: &Crowns) -> Self {
        let mut wind = WindSolver::default();
        let leaves = &mesh.foliage.instances;
        wind.set_tree(&mesh.curve, mesh.motion, mesh.bounds, Some(leaves), None);
        let limbs = wind.take_lazy_maps().0.unwrap_or_default();
        let crown = PackedFoliage::of(&mesh.foliage, &crowns.leaves, true, &limbs);
        Self {
            mesh,
            crown: Some((Arc::new(crown), crowns.twigs.clone().into())),
        }
    }
}

impl From<Arc<TreeMesh>> for HeroMesh {
    fn from(mesh: Arc<TreeMesh>) -> Self {
        Self { mesh, crown: None }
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

    /// The detail of a mesh at hand.
    pub(crate) fn of(tree_id: usize, hero: &HeroMesh) -> Result<Self> {
        Self::retained(
            tree_id,
            encode_detail(hero)?.into(),
            &hero.mesh.foliage.element,
        )
    }

    fn retained(tree_id: usize, bytes: Arc<[u8]>, element: &Element) -> Result<Self> {
        let bytes = PacketBytes::Here(bytes);
        Ok(Self {
            element: Some(element.clone()),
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

/// Compact full-detail GPU/CPU state for one promoted forest tree.
pub(crate) struct HeroSlot {
    pub(crate) tree_id: usize,
    pub(crate) last_used_frame: u64,
    pub(crate) detail_curve: Option<CurveSpan>,
    /// Its crown leaf by leaf, and the box that is stored against.
    pub(crate) detail_foliage: Option<(FoliageSpan, Reference)>,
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
