pub(crate) use crate::support::Transcendental;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    pub fn dot(self, b: Self) -> f64 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
    pub fn cross(self, b: Self) -> Self {
        Self::new(
            self.y * b.z - self.z * b.y,
            self.z * b.x - self.x * b.z,
            self.x * b.y - self.y * b.x,
        )
    }
    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }
    pub fn distance_squared(self, b: Self) -> f64 {
        (self - b).length_squared()
    }
    pub fn distance(self, b: Self) -> f64 {
        (self - b).length()
    }
    pub fn normalized(self) -> Self {
        let n = self.length();
        if n > 0.0 {
            self / n
        } else {
            Self::ZERO
        }
    }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
    pub fn lerp(self, b: Self, t: f64) -> Self {
        self + (b - self) * t
    }
    // One copy each on wasm: the package has a size ceiling, and a tree grows
    // as fast through the call.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn perpendicular(self) -> Self {
        let a = Self::new(self.x.abs(), self.y.abs(), self.z.abs());
        let reference = if a.x <= a.y && a.x <= a.z {
            Self::X
        } else if a.y <= a.z {
            Self::Y
        } else {
            Self::Z
        };
        reference.cross(self).normalized()
    }
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn rotate(self, axis: Self, angle: f64) -> Self {
        self.rotate_sin_cos(axis, angle.sin_cos_fixed())
    }
    pub(crate) fn rotate_sin_cos(self, axis: Self, (s, c): (f64, f64)) -> Self {
        self * c + axis.cross(self) * s + axis * (axis.dot(self) * (1.0 - c))
    }
}
impl Add for Vec3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}
impl Div<f64> for Vec3 {
    type Output = Self;
    fn div(self, s: f64) -> Self {
        Self::new(self.x / s, self.y / s, self.z / s)
    }
}
impl Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}
impl AddAssign for Vec3 {
    fn add_assign(&mut self, b: Self) {
        *self = *self + b;
    }
}
impl SubAssign for Vec3 {
    fn sub_assign(&mut self, b: Self) {
        *self = *self - b;
    }
}

/// Sorts `items` by `by`; equals keep their order. The standard library's sort
/// is six kilobytes more in the browser's module for each type and order it
/// sorts by, so sorts come here. This takes two words more an item, which
/// `sort_unstable_by` does not, so the longest lists keep that: what `ranked`
/// ranks, a crown's leaves, its limbs' light and flowers, and the field's cells.
pub fn sort_by<T>(items: &mut [T], by: impl Fn(&T, &T) -> Ordering) {
    let mut order = merge_sort(items.len(), &|a, b| by(&items[a], &items[b]).is_gt());
    // Each round of places that pass their items on, once.
    for start in 0..order.len() {
        let mut to = start;
        loop {
            let from = std::mem::replace(&mut order[to], to);
            if from == start {
                break;
            }
            items.swap(to, from);
            to = from;
        }
    }
}

/// The first `len` places sorted by `after`, whether the first belongs behind
/// the second: ever longer sorted stretches, merged two by two.
fn merge_sort(len: usize, after: &dyn Fn(usize, usize) -> bool) -> Vec<usize> {
    let mut order: Vec<usize> = (0..len).collect();
    let mut merged = Vec::with_capacity(len);
    let mut sorted = 1;
    while sorted < order.len() {
        for pair in order.chunks(2 * sorted) {
            let (mut a, mut b) = pair.split_at(sorted.min(pair.len()));
            while let (Some(&first), Some(&second)) = (a.first(), b.first()) {
                let side = if after(first, second) { &mut b } else { &mut a };
                merged.push(side[0]);
                *side = &side[1..];
            }
            merged.extend(a.iter().chain(b));
        }
        std::mem::swap(&mut order, &mut merged);
        merged.clear();
        sorted *= 2;
    }
    order
}

/// `pairs` as a map; of two with one key the later stays. The standard library's
/// `collect` sorts them first, by a sort of its own for each type.
pub(crate) fn mapped<K: Ord, V>(pairs: impl IntoIterator<Item = (K, V)>) -> BTreeMap<K, V> {
    let mut map = BTreeMap::new();
    map.extend(pairs);
    map
}

/// The names of `keyed`, smallest key first and then smallest name, by the
/// standard library's sort: for lists that may be long.
pub(crate) fn ranked(keyed: impl IntoIterator<Item = (f64, usize)>) -> Vec<usize> {
    // Whole numbers in the order of `total_cmp`.
    let whole = |key: f64| match key.is_sign_negative() {
        true => !key.to_bits(),
        false => key.to_bits() | 1 << 63,
    };
    ranked_whole(keyed.into_iter().map(|(k, i)| (whole(k), i)).collect())
}

/// `ranked`, by whole numbers.
pub(crate) fn ranked_whole(mut keyed: Vec<(u64, usize)>) -> Vec<usize> {
    keyed.sort_unstable();
    keyed.into_iter().map(|k| k.1).collect()
}

#[cfg_attr(target_arch = "wasm32", inline(never))]
pub fn smoothstep(low: f64, high: f64, x: f64) -> f64 {
    if high <= low {
        return if x < low { 0.0 } else { 1.0 };
    }
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_made_a_pair_at_a_time_is_the_collected_one() {
        let pairs = || (0..500u32).map(|i| (i * 7919 % 211, i));
        assert_eq!(mapped(pairs()), pairs().collect());
    }

    #[test]
    fn a_sort_agrees_with_the_standard_one_and_keeps_equals_in_order() {
        for n in (0..70).chain([1000, 1025]) {
            for kinds in [1, 3, 11, 5000] {
                let made = |i: u64| ((i * 7919 + 13) * 104_729 % 1_000_003 % kinds, i);
                let mut ours: Vec<_> = (0..n).map(made).collect();
                let mut theirs = ours.clone();
                sort_by(&mut ours, |a, b| a.0.cmp(&b.0));
                theirs.sort_by_key(|a| a.0);
                assert_eq!(ours, theirs, "{n} of {kinds} kinds");
                sort_by(&mut ours, |a, b| b.1.cmp(&a.1));
                assert!(ours.is_sorted_by(|a, b| a.1 > b.1), "{n} turned round");
            }
        }
    }
}
