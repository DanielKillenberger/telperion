//! Where the cambium deposits water-storing parenchyma, and how much
//! (`cambial-storage-parenchyma`).

use super::arena::{Arena, Segment};
use super::mechanics::TrialSeg;
use super::traits::Traits;
use crate::math::{sort_by, Transcendental};
use crate::pipeline::roots::Collar;

/// Oven-dry density of storage parenchyma, kg/m3. Six baobabs measured 90
/// to 170 for the whole wood, 69 to 88 % of it parenchyma (Chapotin et al.
/// 2006, Am. J. Bot. 93:1251): at 130 with a fifth of it fibre at 400, the
/// parenchyma is left some 60.
pub(crate) const PARENCHYMA_DRY_KG_M3: f64 = 60.0;

/// Exponent on a segment's share of the tree's water flux. Under a quarter
/// power a bough that takes a quarter of the flux keeps seven tenths of its
/// trunk's deposit where it leaves it, and a twig keeps a fifth.
const FLUX_EXP: f64 = 0.25;

/// The year's deposit law for one tree: parenchyma area laid down per unit of
/// structural wood, as each living segment's place in the tree weighs it.
pub(crate) struct Deposit<'a> {
    traits: &'a Traits,
    rate: f64,
    leaf_area: f64,
    path_len: f64,
    half_reach: f64,
}

impl<'a> Deposit<'a> {
    /// Reads the two scales the weight is taken against: the tree's leaf
    /// area and its longest water path, the year's trial shoots counted in
    /// both. `sec_g` is the cambium's activity.
    pub(crate) fn read(
        traits: &'a Traits,
        sec_g: f64,
        segs: &[Segment],
        leaf_by_seg: &[f64],
        extras: &[TrialSeg],
    ) -> Self {
        let rate = traits.storage_parenchyma * sec_g;
        let (mut leaf_area, mut path_len, mut half_reach) = (0.0f64, 0.0f64, 0.0);
        if rate > 0.0 {
            for (s, leaf) in segs.iter().zip(leaf_by_seg) {
                if s.alive() {
                    leaf_area += leaf;
                    path_len = path_len.max(s.path_len);
                }
            }
            for e in extras {
                leaf_area += e.leaf_area;
                path_len = path_len.max(e.path_len);
            }
            // Relative transport distance at half allocation. Focus moves
            // it from the basal caudex through the bole, then beyond the
            // longest path so even the primary arms retain storage tissue.
            let focus = traits.storage_focus;
            half_reach = 0.075 + 0.68 * focus + 0.65 * focus.powi(6);
        }
        Self {
            traits,
            rate,
            leaf_area,
            path_len,
            half_reach,
        }
    }

    /// True where the law deposits anywhere this year.
    pub(crate) fn awake(&self) -> bool {
        self.rate > 0.0
    }

    /// Parenchyma area per unit of new structural wood on `seg`, which
    /// carries the leaf area `a_above`: the rate, by the segment's share of
    /// the tree's water flux and by how near the collar it sits.
    pub(crate) fn gain(&self, seg: &Segment, a_above: f64) -> f64 {
        if self.rate <= 0.0 || self.leaf_area <= 0.0 || self.path_len <= 0.0 {
            return 0.0;
        }
        let flux = (a_above / self.leaf_area).clamp(0.0, 1.0);
        let along = (seg.path_len - 0.5 * seg.length) / self.path_len;
        let x = along.clamp(0.0, 1.0);
        let near = 1.0 - x;
        if flux <= 0.0 || near <= 0.0 {
            return 0.0;
        }
        // A saturating response keeps allocation near full along the
        // lower column before it falls away smoothly with transport distance.
        // At unit cambial activity, full allocation at strength 12 gives
        // (3.5² - 1) / 12 = 0.9375 of the rate to meet the collar contract.
        let distance = 1.0 + (x / self.half_reach).powi(4);
        let flow = flux.powf_fixed(FLUX_EXP);
        let arrest = self.traits.bough_arrest(seg);
        if arrest == 0.0 {
            return self.rate * 0.9375 * flow / distance;
        }
        // A checked node keeps depositing storage even as distal demand
        // falls. The solver still bounds its tissue by the parent's.
        let weight = flow / distance;
        self.rate * 0.9375 * (weight + 0.01 * weight * arrest * (1.0 - weight))
    }
}

/// The collar's tissue as the roots read it: how much of its radius is
/// structural wood, and how much lighter it is than the shoot it stands
/// under, fine shoots counted as the grower charges their roots. A tree
/// that holds no parenchyma has a collar of wood.
pub(crate) fn collar_tissue(arena: &Arena, traits: &Traits) -> Collar {
    let (Some(collar), st) = (arena.segs.first(), arena.seg_storage(0)) else {
        return Collar::WOOD;
    };
    if st <= 0.0 || !collar.alive() {
        return Collar::WOOD;
    }
    let (rho_c, rho_st) = (traits.rho_c(), traits.rho_storage_c());
    let wood = (collar.section - st) / collar.section;
    let (mut carbon, mut volume) = (0.0, 0.0);
    for (i, s) in arena.segs.iter().enumerate().filter(|(_, s)| s.alive()) {
        let (st, fine) = (arena.seg_storage(i), arena.seg_fine_vol(i));
        carbon += ((s.section - st) * rho_c + st * rho_st) * s.length + fine * rho_c;
        volume += s.section * s.length + fine;
    }
    Collar {
        wood_radius: wood.sqrt(),
        volume: carbon / volume / (wood * rho_c + (1.0 - wood) * rho_st),
    }
}

/// A lost lateral's attachment in its bearer's own coordinates. Only the
/// first segment of a shed subtree leaves a wound on surviving wood.
#[derive(Debug, Clone, Copy)]
pub struct Scar {
    pub parent: u32,
    pub(super) station: f32,
    pub(super) heading: [f32; 3],
    pub(super) radius: f32,
    pub(super) year: u32,
}

pub(super) fn shed(arena: &mut Arena, i: usize, year: u32) {
    use super::rng::{dot, sub};
    let s = &arena.segs[i];
    let Some(p) = arena.segs.get(s.parent as usize) else {
        return;
    };
    let axis = sub(p.tip_v3(), p.base_v3());
    let v = sub(s.base_v3(), p.base_v3());
    arena.scars.push(Scar {
        parent: s.parent,
        station: (dot(v, axis) / dot(axis, axis).max(1e-16)).clamp(0., 1.) as f32,
        heading: s.heading,
        radius: (s.section / std::f64::consts::PI).sqrt() as f32,
        year,
    });
}

pub(super) fn tissue(
    arena: &Arena,
    tree: &mut crate::tree::Tree,
    first: &[u32],
    last: &[u32],
    age: u32,
    scale: f64,
) {
    use super::rng::{from_f32, unit_f64};
    use crate::{math::Vec3, tree::Callus};
    if arena.storage.is_empty() {
        return;
    }
    let yup = |[x, y, z]: [f64; 3]| Vec3::new(x, z, -y);
    tree.tissue.resize(tree.nodes.len(), 0.);
    for (i, s) in arena.segs.iter().enumerate() {
        if first[i] == u32::MAX || last[i] < first[i] {
            continue;
        }
        let fraction = (arena.seg_storage(i) / s.section.max(1e-16)).clamp(0., 1.);
        tree.tissue[first[i] as usize..=last[i] as usize].fill(fraction as f32);
        let node = last[i];
        let r = tree.nodes[node as usize].radius;
        if s.dormant_buds > 0. && r > 0.035 && fraction > 0. {
            let vigour = s.dormant_buds / (1. + s.dormant_buds);
            // Dormant buds are a count. Resolve one azimuth from their lineage
            // in the segment frame, independent of the growth RNG.
            let side = yup(s.side_v3());
            let around = yup(s.heading_v3()).cross(side);
            let angle = std::f64::consts::TAU * unit_f64(s.key.rotate_left(31));
            tree.callus.push(Callus {
                node,
                direction: side * angle.cos_fixed() + around * angle.sin_fixed(),
                radius: r * 0.09,
                healing: vigour * unit_f64(s.key).powi(3),
            });
        }
    }
    for scar in &arena.scars {
        let i = scar.parent as usize;
        if first[i] == u32::MAX || last[i] < first[i] {
            continue;
        }
        let node = first[i] + ((last[i] - first[i]) as f32 * scar.station).round() as u32;
        let years = f64::from(age.saturating_sub(scar.year));
        tree.callus.push(Callus {
            node,
            direction: yup(from_f32(scar.heading)),
            radius: f64::from(scar.radius) * scale,
            healing: years / (years + 2.),
        });
    }
    sort_by(&mut tree.callus, |a, b| a.node.cmp(&b.node));
}
