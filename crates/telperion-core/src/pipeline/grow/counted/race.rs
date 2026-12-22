//! What becomes of the boughs a count would hold as one: the measurement
//! behind the rule that does not move to counts.
use super::super::arena::mark_main_stem;
use super::{gather::feet, reaches, GrowthSession};
use std::collections::HashMap;

/// A bough by the key of its first segment: leaf area it bears, and reach.
pub type Boughs = HashMap<u64, (f64, f64)>;

pub fn boughs(session: &GrowthSession) -> Boughs {
    let arena = session.arena();
    let feet = feet(arena);
    let reach = reaches(arena);
    let mut leaf = vec![0.0; arena.segs.len()];
    for i in (1..leaf.len()).rev().filter(|&i| arena.segs[i].alive()) {
        leaf[i] += arena.seg_leaf_area(i);
        leaf[arena.segs[i].parent as usize] += leaf[i];
    }
    let foot = |&i: &usize| feet[i] == i && arena.segs[i].alive();
    let of = |i: usize| (arena.segs[i].key, (leaf[i], reach[i]));
    (1..leaf.len()).filter(foot).map(of).collect()
}

/// The boughs a count of `size` would hold together now, two or more.
pub fn rivals(session: &GrowthSession, size: f64) -> Vec<Vec<u64>> {
    let arena = session.arena();
    let (feet, main) = (feet(arena), mark_main_stem(&arena.segs));
    let held = boughs(session);
    let mut inside = vec![false; arena.segs.len()];
    let mut groups: HashMap<(usize, [i32; 3]), Vec<u64>> = HashMap::new();
    for i in 1..arena.segs.len() {
        let s = &arena.segs[i];
        inside[i] = inside[s.parent as usize];
        let bough = held.get(&s.key).filter(|b| b.0 > 0.0 && b.1 < size);
        if inside[i] || main[i] || feet[i] != i || bough.is_none() || !s.alive() {
            continue;
        }
        inside[i] = true;
        let cell = s.base.map(|x| (f64::from(x) / size).floor() as i32);
        let axis = feet[s.parent as usize];
        groups.entry((axis, cell)).or_default().push(s.key);
    }
    groups.into_values().filter(|g| g.len() > 1).collect()
}
