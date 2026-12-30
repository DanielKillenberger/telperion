//! Which far groups of leaves are too small to be drawn alone.
use crate::math::Vec3;

/// A group of leaves that may still join another.
#[derive(Debug, Default)]
pub(super) struct Held {
    pub(super) leaves: Vec<u32>,
    /// Their leaf in square metres, and the sum of their places by leaf.
    pub(super) area: f64,
    pub(super) at: Vec3,
}

impl Held {
    fn middle(&self) -> Vec3 {
        self.at / self.area.max(f64::MIN_POSITIVE)
    }
}

/// Gives the leaves of each group with less than `least` to the nearest one,
/// with what that holds by then, and leaves it empty.
pub(super) fn join(groups: &mut [Held], least: f64) {
    for i in 0..groups.len() {
        if groups[i].area >= least {
            continue;
        }
        let from = groups[i].middle();
        let (mut near, mut closest) = (i, f64::INFINITY);
        for (k, group) in groups.iter().enumerate() {
            let far = group.middle().distance(from);
            if k != i && !group.leaves.is_empty() && far < closest {
                (near, closest) = (k, far);
            }
        }
        if near != i {
            let one = std::mem::take(&mut groups[i]);
            let onto = &mut groups[near];
            onto.leaves.extend_from_slice(&one.leaves);
            onto.area += one.area;
            onto.at += one.at;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The leaves of each once groups of these areas have joined.
    fn joined(areas: &[f64]) -> Vec<Vec<u32>> {
        let places = [(0.0, 0.0), (5.0, 9.0), (6.0, 0.0), (11.0, 9.0)];
        let one = |((k, &area), (x, y)): ((u32, &f64), (f64, f64))| Held {
            leaves: vec![k],
            area,
            at: Vec3::new(x, y, 0.0) * area,
        };
        let mut groups: Vec<Held> = (0..).zip(areas).zip(places).map(one).collect();
        join(&mut groups, 1.0);
        groups.into_iter().map(|g| g.leaves).collect()
    }

    /// The nearest is not always the next in the order of the boxes.
    #[test]
    fn a_small_group_joins_the_nearest_of_all() {
        assert_eq!(
            joined(&[0.5, 1.0, 1.0, 1.0]),
            [vec![], vec![1], vec![2, 0], vec![3]]
        );
        // Still too small, they go on together.
        assert_eq!(
            joined(&[0.5, 1.0, 0.4, 1.0]),
            [vec![], vec![1, 2, 0], vec![], vec![3]]
        );
        assert_eq!(
            joined(&[0.5, 1.0, 0.5, 1.0]),
            [vec![], vec![1], vec![2, 0], vec![3]]
        );
        assert_eq!(joined(&[1.0; 4]), [[0], [1], [2], [3]]);
        // Alone it has none to join.
        assert_eq!(joined(&[0.1]), [[0]]);
    }
}
