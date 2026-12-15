//! Where the cambium deposits water-storing parenchyma, and how much
//! (`cambial-storage-parenchyma`).

use super::arena::{Arena, Segment};
use super::mechanics::TrialSeg;
use super::traits::Traits;
use crate::math::Transcendental;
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
/// Exponent on a segment's distance from the far end of the water column, at
/// `storageFocus` 0 and 1, met geometrically between: 12 holds the deposit
/// to the collar's tenth of the column, 0.7 at the middle carries it through
/// the bole, and a twenty-fourth leaves the whole column its share.
const PATH_EXP: [f64; 2] = [12.0, 1.0 / 24.0];

/// The year's deposit law for one tree: parenchyma area laid down per unit of
/// structural wood, as each living segment's place in the tree weighs it.
pub(crate) struct Deposit {
    rate: f64,
    leaf_area: f64,
    path_len: f64,
    path_exp: f64,
}

impl Deposit {
    /// Reads the two scales the weight is taken against: the tree's leaf
    /// area and its longest water path, the year's trial shoots (which
    /// follow their parents in `extras`) counted in both. `sec_g` is the
    /// cambium's activity.
    pub(crate) fn read(
        traits: &Traits,
        sec_g: f64,
        segs: &[Segment],
        leaf_by_seg: &[f64],
        extras: &[TrialSeg],
    ) -> Self {
        let rate = traits.storage_parenchyma * sec_g;
        let (mut leaf_area, mut path_len, mut path_exp) = (0.0f64, 0.0f64, 0.0);
        if rate > 0.0 {
            for (s, leaf) in segs.iter().zip(leaf_by_seg) {
                if s.alive() {
                    leaf_area += leaf;
                    path_len = path_len.max(s.path_len);
                }
            }
            let mut reach = Vec::with_capacity(extras.len());
            for e in extras {
                let from = match e.parent.checked_sub(segs.len()) {
                    Some(trial) => reach[trial],
                    None => segs[e.parent].path_len,
                };
                reach.push(from + e.length);
                leaf_area += e.leaf_area;
                path_len = path_len.max(from + e.length);
            }
            let span = PATH_EXP[1] / PATH_EXP[0];
            path_exp = PATH_EXP[0] * span.powf_fixed(traits.storage_focus);
        }
        Self {
            rate,
            leaf_area,
            path_len,
            path_exp,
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
        let near = 1.0 - along.clamp(0.0, 1.0);
        if flux <= 0.0 || near <= 0.0 {
            return 0.0;
        }
        self.rate * flux.powf_fixed(FLUX_EXP) * near.powf_fixed(self.path_exp)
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
