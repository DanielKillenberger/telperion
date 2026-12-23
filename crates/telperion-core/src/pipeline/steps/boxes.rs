//! Groups by size: things are parted until each group fits a box, so a group
//! is as small at the thin tip of a crown as in its full middle, and the tip
//! is never averaged into the crown below it.
use crate::math::Vec3;
use std::ops::Range;

/// The places `at` parted into groups whose box is at most `size` across,
/// corner to corner: every index, group after group, and each group's range.
/// A group is halved across its longest side.
pub(super) fn boxes(at: &[Vec3], size: f64) -> (Vec<u32>, Vec<Range<usize>>) {
    let mut order: Vec<u32> = (0..at.len() as u32).collect();
    let (mut groups, mut open) = (Vec::new(), Vec::new());
    if !at.is_empty() {
        open.push(0..at.len());
    }
    while let Some(range) = open.pop() {
        let (low, high) = extent(order[range.clone()].iter().map(|&i| at[i as usize]));
        let sides = high - low;
        if range.len() == 1 || sides.length() <= size {
            groups.push(range);
            continue;
        }
        let side: fn(Vec3) -> f64 = if sides.x >= sides.y && sides.x >= sides.z {
            |v| v.x
        } else if sides.y >= sides.z {
            |v| v.y
        } else {
            |v| v.z
        };
        let middle = side(low + sides * 0.5);
        let part = &mut order[range.clone()];
        let mut first = 0;
        for i in 0..part.len() {
            if side(at[part[i] as usize]) <= middle {
                part.swap(first, i);
                first += 1;
            }
        }
        let cut = range.start + first;
        open.extend([cut..range.end, range.start..cut]);
    }
    (order, groups)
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
        let (order, groups) = boxes(&at, 0.4);
        let mut held = order.clone();
        held.sort_unstable();
        assert!(held.into_iter().eq(0..501));
        for g in &groups {
            let (low, high) = extent(order[g.clone()].iter().map(|&i| at[i as usize]));
            assert!((high - low).length() <= 0.4);
        }
        assert!(groups.iter().any(|g| order[g.clone()] == [500]));
        assert!(boxes(&[], 1.0).1.is_empty() && boxes(&at, 9.0).1.len() == 1);
    }
}
