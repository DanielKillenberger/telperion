//! Where one inflorescence stands: everything of its tree that laying it
//! reads, so a cluster can be laid again for another day without the tree.
use super::{or, unit, BloomParams, PRESENCE};
use crate::{
    math::Vec3,
    pipeline::foliage::bloom_params::{bud_presence, limb_share, presence, twig_share},
    tree::{Bloom, Stay, Tree, WoodBloom},
};

/// The bud a cluster breaks from where it does not end a shoot.
#[derive(Debug, Clone, Copy)]
pub(super) struct Bud {
    pub outward: Vec3,
    pub radius: f64,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Site {
    pub key: u64,
    /// How far it has grown in, by its draws and the rows.
    pub grown: f64,
    pub seat: Vec3,
    pub heading: Vec3,
    /// The half width of the wood it stands on.
    pub radius: f64,
    pub bud: Option<Bud>,
    /// The way the shoot runs that bears its bud.
    pub shoot: Option<Vec3>,
    /// The upper face of the leaf in whose axil it stands.
    pub up: Option<Vec3>,
    /// Where in the spread of openings all of it opens at once.
    pub together: Option<f64>,
    pub stay: Option<Stay>,
}

impl Site {
    /// That of `bloom`, at a shoot's tip or at `bud`, in the axil of a leaf
    /// whose upper face is given; none where nothing grows.
    pub(super) fn of(
        tree: &Tree,
        bloom: &Bloom,
        p: &BloomParams,
        bud: Option<(&WoodBloom, Option<Vec3>)>,
    ) -> Option<Self> {
        let node = &tree.nodes[bloom.node as usize];
        let up = bud.and_then(|(_, up)| up);
        let bud = bud.map(|(b, _)| b);
        let key = bud.map_or_else(|| node.identity.birth_order(), |b| b.key);
        let stay = bud.and_then(|b| b.stay);
        let drawn = || unit(key, PRESENCE);
        let grown = match bud {
            Some(_) if up.is_some() => bloom.share * p.axillary_share * twig_share(p.stay(), key),
            Some(_) if stay.is_some() => presence(bloom.share, drawn()) * limb_share(p.stay(), key),
            Some(_) => bud_presence(bloom.share, drawn()),
            None => {
                let open = presence(bloom.share, drawn()) * (1. - p.axillary_share);
                open * twig_share(p.stay(), key)
            }
        };
        let from = node.parent.map(|q| tree.nodes[q as usize].position);
        let tip = || or(node.position - from.unwrap_or(node.position), Vec3::Y);
        (grown > 0.).then(|| Self {
            key,
            grown,
            seat: bud.map_or(node.position, |b| b.seat),
            heading: bud.map_or_else(tip, |b| b.heading),
            radius: bud.map_or(node.radius, |b| b.radius),
            bud: bud.map(|b| Bud {
                outward: b.outward,
                radius: b.radius,
            }),
            shoot: bud.and(from).map(|from| or(node.position - from, Vec3::Y)),
            up,
            together: bud.and_then(|b| b.opening),
            stay,
        })
    }
}
