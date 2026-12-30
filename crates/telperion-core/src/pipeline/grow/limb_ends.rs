//! The ends of each year's wood on the limbs, where fruit that stays for years
//! stands: the twigs that flower are shed with their leaves.
use super::arena::{Arena, FLAG_SEVERED};
use crate::{
    pipeline::foliage::limb_share,
    support::{contract::child, lineage_keys::LIMB_END},
    tree::{LimbEnd, Tree},
    Error, Result,
};

/// Keeps every end that may bear a fruit which stays for `stay` years: `tip`
/// is each limb's last node, `lit` how readily its light lets it flower.
pub(super) fn keep(
    tree: &mut Tree,
    arena: &Arena,
    tip: &[u32],
    lit: &[f64],
    flowering: f64,
    stay: f64,
) -> Result<()> {
    let Some(year) = tree.year.filter(|_| stay > 1. && flowering > 0.) else {
        return Ok(());
    };
    let segs = &arena.segs;
    let mut last = Vec::new();
    let refused = |needed: usize| Error::Memory {
        store: "limb ends",
        needed: needed as u64,
    };
    last.try_reserve_exact(segs.len())
        .map_err(|_| refused(segs.len() * size_of::<u32>()))?;
    last.resize(segs.len(), u32::MAX);
    for s in segs.iter().filter(|s| s.parent != u32::MAX) {
        let on = s.parent as usize;
        if s.birth_year > segs[on].birth_year {
            last[on] = last[on].min(u32::from(s.birth_year) - 1);
        }
    }
    for (i, s) in segs.iter().enumerate() {
        let standing = s.alive() && s.flags & FLAG_SEVERED == 0 && tip[i] != u32::MAX;
        // Its last fruit may have flowered the year before the last whole one.
        if !standing || f64::from(year.springs) - f64::from(last[i]) > stay + 1. {
            continue;
        }
        let key = child(s.key, LIMB_END);
        let share = flowering * lit[tip[i] as usize];
        if share <= 0. || limb_share(stay, key) <= 0. {
            continue;
        }
        let ends = &mut tree.limb_ends;
        ends.try_reserve(1)
            .map_err(|_| refused((ends.len() + 1) * size_of::<LimbEnd>()))?;
        ends.push(LimbEnd {
            node: tip[i],
            share,
            key,
            born: s.birth_year.into(),
            last: last[i],
        });
    }
    Ok(())
}
