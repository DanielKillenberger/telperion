//! A near tree's full detail as the card reads it, made ready without a card:
//! its wood packed per run, its crown leaf by leaf, and the solver its sway
//! comes from. It travels as a packet (`wire::detail`); nothing here needs a
//! device, so any thread can do it.
use std::{borrow::Cow, sync::Arc};

use telperion_core::{mesh, surface::POINT_WORDS, wind::WindSolver};

use crate::{
    device::Result,
    forest::{
        arena::PackedFoliage,
        curve_arena::{
            pack_detail_tree_curve,
            twigs::{append, TwigSpan},
            CurveSegmentGpu,
        },
        hero_pool::HeroMesh,
        tree::{Crowns, GroupWidths},
    },
    select::{states, CrownHead},
};

/// Wood and leaves are empty where the tree has none.
pub(super) struct HeroDetail<'m> {
    pub points: Vec<[u32; POINT_WORDS]>,
    pub segments: Vec<CurveSegmentGpu>,
    /// Its gathered twigs, the last of `points`.
    pub twigs: TwigSpan,
    pub crown: Arc<PackedFoliage>,
    pub wind: WindSolver,
    pub organ: Option<OrganDetail<'m>>,
}

/// The flowers or fruit of the mesh and its prickles.
pub(super) struct OrganDetail<'m> {
    pub foliage: Cow<'m, mesh::Foliage>,
    pub head: CrownHead,
    pub states: Vec<u8>,
    /// The limb each rides, where any moves.
    pub limbs: Vec<u32>,
    pub masses: Vec<f32>,
}

impl<'m> OrganDetail<'m> {
    fn of(foliage: Cow<'m, mesh::Foliage>, limbs: Option<Vec<u32>>) -> Self {
        Self {
            head: CrownHead::of(&foliage.instances),
            states: states(&foliage.instances),
            limbs: limbs.unwrap_or_default(),
            masses: crate::mass::grid(&foliage.instances, crate::submit::crown_of(&foliage)),
            foliage,
        }
    }
}

impl<'m> HeroDetail<'m> {
    pub fn of(hero: &'m HeroMesh) -> Result<Self> {
        let mesh = &hero.mesh;
        let organ = crate::thorn::borne(mesh);
        let mut wind = WindSolver::default();
        wind.set_tree(
            &mesh.curve,
            mesh.motion,
            mesh.bounds,
            hero.crown.is_none().then_some(&mesh.foliage.instances),
            organ.as_ref().map(|o| &o.instances),
        );
        wind.stand_on(crate::thorn::runs(mesh));
        let (limbs, organ_limbs) = wind.take_lazy_maps();
        let (crown, twigs) = match &hero.crown {
            Some((crown, twigs)) => (Arc::clone(crown), Arc::clone(twigs)),
            None => {
                let Crowns { leaves, twigs, .. } =
                    Crowns::of(mesh, false, &GroupWidths::default())?;
                let limbs = limbs.unwrap_or_default();
                let crown = PackedFoliage::of(&mesh.foliage, &leaves, true, &limbs);
                (Arc::new(crown), twigs.into())
            }
        };
        let (mut points, mut segments) = pack_detail_tree_curve(&mesh.curve, wind.run_to_limb());
        if points.is_empty() || segments.is_empty() {
            (points, segments) = Default::default();
        }
        let twigs = append(&mesh.curve, &twigs, wind.run_to_limb(), &mut points)?;
        let bearing = organ.filter(|o| !o.instances.is_empty());
        Ok(Self {
            points,
            segments,
            twigs,
            crown,
            organ: bearing.map(|organ| OrganDetail::of(organ, organ_limbs)),
            wind,
        })
    }
}
