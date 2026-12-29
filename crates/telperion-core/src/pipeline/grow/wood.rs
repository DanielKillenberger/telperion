//! The wood a tree grew up in: neighbours nobody planted, known only by the
//! light they take.
//!
//! The tree stands in the middle of a round gap in a level wood. It is the one
//! that got ahead: the wood reaches a share of its height, and its crown
//! spreads in the light above. The wood's leaves fill its upper half evenly. The closer
//! the wood, the narrower the gap, and the less light comes in from the side.
use super::light::CELL;
use super::rng::V3;

/// The gap's radius at closeness 1, as a share of the tree's height.
const GAP: f64 = 0.1;
/// Where the wood's leaves begin, as a share of its height.
const BASE: f64 = 0.5;
/// Square metres of leaf over each square metre of ground.
const LAYERS: f64 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Wood {
    pub(super) gap: f64,
    pub(super) base: f64,
    pub(super) top: f64,
    /// Optical depth straight down through all of its leaves.
    pub(super) depth: f64,
}

impl Wood {
    /// The wood round a tree `height` tall whose own leaves take light by
    /// `extinction_k`: `share` of that height tall, and none in the open.
    pub fn around(height: f64, [closeness, share]: [f64; 2], extinction_k: f64) -> Option<Self> {
        let top = share * height;
        // A wood lower than a cell of the lattice shades what it fills of it:
        // a seedling stands above its neighbours like any other tree.
        let depth = extinction_k * LAYERS * (top / CELL).min(1.0);
        (height > 0.0 && closeness > 0.0 && depth > 0.0).then(|| Self {
            gap: GAP * height / closeness,
            base: BASE * top,
            top,
            depth,
        })
    }

    /// The optical depth from `p` out along the sky ray `ray`: what of its way
    /// through the wood's leaves is not in the gap.
    fn depth(&self, p: V3, ray: V3) -> f64 {
        let at = |height: f64| ((height - p[2]) / ray[2]).max(0.0);
        let (enters, leaves) = (at(self.base), at(self.top));
        let level = ray[0] * ray[0] + ray[1] * ray[1];
        let along = p[0] * ray[0] + p[1] * ray[1];
        let outside = p[0] * p[0] + p[1] * p[1] - self.gap * self.gap;
        let reach = along * along - level * outside;
        let open = if level == 0.0 {
            if outside < 0.0 {
                leaves - enters
            } else {
                0.0
            }
        } else if reach > 0.0 {
            let [from, to] = [-reach.sqrt(), reach.sqrt()].map(|r| (r - along) / level);
            (to.min(leaves) - from.max(enters)).max(0.0)
        } else {
            0.0
        };
        self.depth * (leaves - enters - open) / (self.top - self.base)
    }

    /// Darkens a level slice of the light lattice, `nx` wide from `origin`,
    /// where the wood takes more than what already stands in `shade`: a
    /// neighbour that is really there is not counted twice.
    pub fn darken(&self, shade: &mut [f32], nx: usize, origin: V3, ray: V3) {
        if origin[2] >= self.top {
            return;
        }
        for (j, row) in shade.chunks_mut(nx).enumerate() {
            let y = origin[1] + j as f64 * CELL;
            for (i, depth) in row.iter_mut().enumerate() {
                let p = [origin[0] + i as f64 * CELL, y, origin[2]];
                *depth = depth.max(self.depth(p, ray) as f32);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: V3 = [0.0, 0.0, 1.0];

    fn at(elevation_deg: f64) -> V3 {
        let e = elevation_deg.to_radians();
        [e.cos(), 0.0, e.sin()]
    }

    #[test]
    fn there_is_no_wood_in_the_open_or_round_a_leafless_seed() {
        assert_eq!(Wood::around(20.0, [0.0, 0.5], 0.5), None);
        assert_eq!(Wood::around(0.0, [1.0, 0.5], 0.5), None);
        assert_eq!(Wood::around(20.0, [1.0, 0.0], 0.5), None);
    }

    #[test]
    fn a_ray_pays_for_the_leaf_above_where_it_leaves_the_gap() {
        // 20 m tall, closeness 1, a wood half as tall: a gap of 2 m, leaves from 5 to 10 m.
        let wood = Wood::around(20.0, [1.0, 0.5], 0.5).unwrap();
        assert_eq!(wood.depth([0.0; 3], UP), 0.0, "straight up is open");
        assert_eq!(wood.depth([7.0, 0.0, 0.0], UP), 2.5, "under the wood");
        // At 45 degrees a ray from the foot leaves at 2 m, below every leaf.
        let slant = 2.0_f64.sqrt();
        assert!((wood.depth([0.0; 3], at(45.0)) - 2.5 * slant).abs() < 1e-12);
        // From 5.5 m it leaves at 7.5 m, halfway up the leaves.
        assert!((wood.depth([0.0, 0.0, 5.5], at(45.0)) - 1.25 * slant).abs() < 1e-12);
        assert!(
            wood.depth([0.0, 0.0, 8.0], at(45.0)) < 1e-12,
            "over the wood"
        );
        // From the gap's near edge it leaves at once, from the far one late.
        assert!(wood.depth([1.9, 0.0, 8.0], at(45.0)) > 0.0);
        assert_eq!(wood.depth([-1.9, 0.0, 8.0], at(45.0)), 0.0);
    }

    #[test]
    fn a_limb_that_reached_into_the_wood_sees_the_sky_over_the_gap() {
        let wood = Wood::around(20.0, [1.0, 0.5], 0.5).unwrap();
        // Back over the trunk it is in the gap from below the leaves to above.
        assert_eq!(wood.depth([-2.25, 0.25, 4.0], at(60.0)), 0.0);
        // Outward it is not, and to the side it passes the gap by.
        let whole = 2.5 / 60_f64.to_radians().sin();
        for p in [[2.25, 0.25, 4.0], [-2.25, 2.25, 4.0]] {
            assert!((wood.depth(p, at(60.0)) - whole).abs() < 1e-12);
        }
        // The gap's edge is no step.
        let beside = |x: f64| wood.depth([x, 0.0, 6.0], at(60.0));
        assert!((beside(-2.0 - 1e-9) - beside(-2.0 + 1e-9)).abs() < 1e-6);
    }

    #[test]
    fn a_wood_lower_than_a_cell_shades_the_share_it_fills() {
        let foot = |height| {
            let wood = Wood::around(height, [1.0, 0.5], 0.5).unwrap();
            wood.depth([0.0; 3], at(30.0))
        };
        let full = foot(2.0 * CELL);
        assert!((foot(0.2 * CELL) - 0.1 * full).abs() < 1e-12);
        assert!(
            (foot(20.0) - full).abs() < 1e-9,
            "one shape at every height"
        );
    }

    #[test]
    fn a_closer_or_a_taller_wood_never_lets_in_more_light() {
        let closer = |share| [share, 0.5];
        let taller = |share| [0.7, share];
        for wood in [closer, taller] {
            for elevation in [30.0, 60.0] {
                for z in 0..20 {
                    let mut before = 0.0;
                    for step in 1..=20 {
                        let wood = Wood::around(20.0, wood(f64::from(step) / 20.0), 0.5).unwrap();
                        let now = wood.depth([0.0, 0.0, f64::from(z)], at(elevation));
                        assert!(now >= before - 1e-12, "{elevation} {z} {step}");
                        before = now;
                    }
                }
            }
        }
    }

    #[test]
    fn a_slice_takes_the_darker_of_the_wood_and_what_stands_there() {
        let wood = Wood::around(20.0, [1.0, 0.5], 0.5).unwrap();
        let ray = at(30.0);
        let origin = [-1.0, -1.0, 2.0];
        let mut alone = vec![0.0f32; 12];
        wood.darken(&mut alone, 4, origin, ray);
        assert!(alone.iter().all(|d| *d > 0.0));
        let mut thin = vec![0.1f32; 12];
        wood.darken(&mut thin, 4, origin, ray);
        assert_eq!(thin, alone);
        let mut thick = vec![99.0f32; 12];
        wood.darken(&mut thick, 4, origin, ray);
        assert_eq!(thick, vec![99.0f32; 12]);
    }
}
