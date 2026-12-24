//! Groups by size: things are parted until each group fits a box, so a group
//! is as small at the thin tip of a crown as in its full middle, and the tip
//! is never averaged into the crown below it.
use crate::math::Vec3;
use std::ops::Range;

/// How many times wider a group may be whose best lit member sees the share
/// `sky` of the sky: that share is also how often a view reaches it, so deep
/// in a crown twice as wide a group is seen no more than one at its outside.
pub(super) fn deep(sky: impl Iterator<Item = f64>) -> f64 {
    (0.5 / sky.fold(0.125, f64::max)).sqrt().max(1.0)
}

/// The places `at` parted into groups whose box is at most `size` across,
/// corner to corner, and wider where `sky` says they are `deep`: every index,
/// group after group and rising in each, and each group's range.
/// A group is halved across its longest side.
pub(super) fn boxes(
    at: &[Vec3],
    sky: impl Fn(u32) -> f64,
    size: f64,
) -> (Vec<u32>, Vec<Range<usize>>) {
    let mut order: Vec<u32> = (0..at.len() as u32).collect();
    let (mut groups, mut open) = (Vec::new(), Vec::new());
    if !at.is_empty() {
        open.push(0..at.len());
    }
    while let Some(range) = open.pop() {
        let (low, high) = extent(order[range.clone()].iter().map(|&i| at[i as usize]));
        let sides = high - low;
        let wide = || deep(order[range.clone()].iter().map(|&i| sky(i)));
        if range.len() == 1 || sides.length() <= size || sides.length() <= size * wide() {
            groups.push(range);
            continue;
        }
        let first = halved(&mut order[range.clone()], (low, sides), |i| at[*i as usize]);
        let cut = range.start + first;
        open.extend([cut..range.end, range.start..cut]);
    }
    (order, groups)
}

/// Parts `things` across the longest side of their box, its corner and its
/// sides, by where each is, and keeps their order in each half; returns how
/// many lie in the first.
pub(super) fn halved<T: Copy>(
    things: &mut [T],
    (low, sides): (Vec3, Vec3),
    at: impl Fn(&T) -> Vec3,
) -> usize {
    let side = if sides.x >= sides.y && sides.x >= sides.z {
        Vec3::X
    } else if sides.y >= sides.z {
        Vec3::Y
    } else {
        Vec3::Z
    };
    let middle = (low + sides * 0.5).dot(side);
    let mut later = Vec::with_capacity(things.len());
    let mut first = 0;
    for i in 0..things.len() {
        let thing = things[i];
        if at(&thing).dot(side) <= middle {
            things[first] = thing;
            first += 1;
        } else {
            later.push(thing);
        }
    }
    things[first..].copy_from_slice(&later);
    first
}

/// The box round `points`; nothing in it where there are none.
pub(super) fn extent(points: impl Iterator<Item = Vec3>) -> (Vec3, Vec3) {
    let far = Vec3::new(f64::MAX, f64::MAX, f64::MAX);
    points.fold((far, -far), |(a, b), p| {
        (
            Vec3::new(a.x.min(p.x), a.y.min(p.y), a.z.min(p.z)),
            Vec3::new(b.x.max(p.x), b.y.max(p.y), b.z.max(p.z)),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_group_fits_its_box_and_holds_each_place_once() {
        // Dense low down, one place far above: the tip keeps its own group.
        let mut at: Vec<Vec3> = (0..500)
            .map(|i| {
                let t = f64::from(i);
                Vec3::new(
                    (t * 0.618).fract(),
                    (t * 0.414).fract(),
                    (t * 0.732).fract(),
                )
            })
            .collect();
        at.push(Vec3::new(0.5, 3.0, 0.5));
        let (order, groups) = boxes(&at, |_| 1.0, 0.4);
        assert!(groups.iter().all(|g| order[g.clone()].is_sorted()));
        let mut held = order.clone();
        held.sort_unstable();
        assert!(held.into_iter().eq(0..501));
        for g in &groups {
            let (low, high) = extent(order[g.clone()].iter().map(|&i| at[i as usize]));
            assert!((high - low).length() <= 0.4);
        }
        assert!(groups.iter().any(|g| order[g.clone()] == [500]));
        // Out of the light the groups are up to twice as wide.
        let dark = boxes(&at, |_| 0.1, 0.2);
        assert_eq!(dark, (order, groups));
        assert!(boxes(&[], |_| 1.0, 1.0).1.is_empty());
        assert!(boxes(&at, |_| 1.0, 9.0).1.len() == 1);
    }
}
