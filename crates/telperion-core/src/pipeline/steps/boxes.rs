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

/// A box and those it was halved into, which lie after it up to `past`.
struct Held {
    places: Range<u32>,
    /// The size of group it is small enough for.
    fits: f64,
    past: u32,
}

/// Places halved across the longest side of their box, and each half again.
pub(super) struct Boxes {
    /// Every place, box after box.
    pub(super) order: Vec<u32>,
    held: Vec<Held>,
}

impl Boxes {
    /// The places `at`, parted until each box serves groups of `finest`.
    pub(super) fn new(at: &[Vec3], sky: impl Fn(u32) -> f64, finest: f64) -> Self {
        let mut things: Vec<(Vec3, u32)> = at.iter().copied().zip(0..).collect();
        let mut held = Vec::new();
        if !at.is_empty() {
            halves(&mut things, 0, &sky, finest, &mut held);
            held.shrink_to_fit();
        }
        Self {
            order: things.into_iter().map(|(_, i)| i).collect(),
            held,
        }
    }

    /// Every place, box after box; the boxes themselves go.
    pub(super) fn into_order(self) -> Vec<u32> {
        self.order
    }

    /// The widest boxes that fit groups of `size`, or the finest there are.
    pub(super) fn groups(&self, size: f64) -> Vec<Range<usize>> {
        let (mut groups, mut at) = (Vec::new(), 0);
        while let Some(held) = self.held.get(at) {
            let whole = held.fits <= size || held.past as usize == at + 1;
            at = if whole { held.past as usize } else { at + 1 };
            if whole {
                groups.push(held.places.start as usize..held.places.end as usize);
            }
        }
        groups
    }
}

/// Parts the box round `things`, which lie at `from`, and what it is parted
/// into until each serves groups of `finest`.
fn halves(
    things: &mut [(Vec3, u32)],
    from: usize,
    sky: &impl Fn(u32) -> f64,
    finest: f64,
    held: &mut Vec<Held>,
) {
    let (low, high) = extent(things.iter().map(|t| t.0));
    let sides = high - low;
    let fits = match things.len() {
        1 => 0.0,
        _ => sides.length() / deep(things.iter().map(|t| sky(t.1))),
    };
    let at = held.len();
    held.push(Held {
        places: from as u32..(from + things.len()) as u32,
        fits,
        past: at as u32 + 1,
    });
    if fits > finest {
        let first = halved(things, (low, sides), |t| t.0);
        let (one, other) = things.split_at_mut(first);
        halves(one, from, sky, finest, held);
        halves(other, from + first, sky, finest, held);
        held[at].past = held.len() as u32;
    }
}

/// The places `at` parted into groups whose box is at most `size` across,
/// corner to corner, and wider where `sky` says they are `deep`: every index,
/// group after group and rising in each, and each group's range.
pub(super) fn boxes(
    at: &[Vec3],
    sky: impl Fn(u32) -> f64,
    size: f64,
) -> (Vec<u32>, Vec<Range<usize>>) {
    let boxes = Boxes::new(at, sky, size);
    let groups = boxes.groups(size);
    (boxes.order, groups)
}

/// Parts `things` across the longest side of their box, its corner and its
/// sides, by where each is, and keeps their order in each half; returns how
/// many lie in the first: never all, unless they lie in one place.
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
    // Between two neighbouring numbers it may round to the higher, and all
    // would lie in the first half.
    let (foot, middle) = (low.dot(side), (low + sides * 0.5).dot(side));
    let middle = if middle < (low + sides).dot(side) {
        middle
    } else {
        foot
    };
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
        // Parted once, the finest boxes hold those of every size.
        let all = Boxes::new(&at, |_| 1.0, 0.0);
        for size in [0.4, 0.8] {
            let known = boxes(&at, |_| 1.0, size);
            let sorted = |order: &[u32], groups: Vec<Range<usize>>| {
                groups
                    .into_iter()
                    .map(|g| {
                        let mut held = order[g].to_vec();
                        held.sort_unstable();
                        held
                    })
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                sorted(&all.order, all.groups(size)),
                sorted(&known.0, known.1)
            );
        }
        // Out of the light the groups are up to twice as wide.
        let dark = boxes(&at, |_| 0.1, 0.2);
        assert_eq!(dark, (order, groups));
        assert!(boxes(&[], |_| 1.0, 1.0).1.is_empty());
        assert!(boxes(&at, |_| 1.0, 9.0).1.len() == 1);
    }

    /// Halfway between two neighbouring numbers rounds to one of them, at
    /// times the higher.
    #[test]
    fn the_nearest_two_points_there_are_part() {
        let mut low = 0.03_f64;
        for _ in 0..4 {
            let at = [low, low.next_up()].map(|y| Vec3::new(0.0, y, 0.0));
            assert_eq!(boxes(&at, |_| 1.0, 0.0).1.len(), 2);
            low = low.next_up();
        }
    }

    /// The deepest halving numbers allow, on the stack a browser gives.
    #[test]
    fn boxes_within_boxes_never_run_out_of_stack() {
        let halving = || {
            let axes = [Vec3::X, Vec3::Y, Vec3::Z];
            let shrinking = (0..500).flat_map(|k| axes.map(|a| a * 0.5f64.powi(k)));
            let at: Vec<Vec3> = shrinking.collect();
            assert_eq!(boxes(&at, |_| 1.0, 0.0).1.len(), at.len());
        };
        let small = std::thread::Builder::new().stack_size(1 << 20);
        small.spawn(halving).unwrap().join().unwrap();
    }
}
