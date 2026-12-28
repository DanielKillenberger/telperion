//! How flat a crown's leafy masses lie: near nothing where they stand in
//! rounded masses, more where they lie in level layers with gaps between, below
//! nothing where they stand in upright plumes. A crown of the right width,
//! height and sky can be either, and is another tree for it.
use telperion_core::{foliage::Instances, math::Vec3};

/// Cells over the leaves' height.
const CELLS: f64 = 30.0;
/// How far round a cell its mass is read, in cells.
const REACH: i64 = 2;
/// The most cells along one level axis: a flatter crown is read coarser.
const WIDEST: f64 = 120.0;

/// The layers of the masses `leaves` form; none where they have no height.
pub fn share(leaves: &Instances) -> Option<f64> {
    let kept = (0..leaves.len()).filter(|i| leaves.reference.scale(leaves.leaves[*i]) > 0.0);
    of(&kept.map(|i| leaves.position(i)).collect::<Vec<_>>())
}

/// One less how far the mass round a leaf reaches up, as a share of how far it
/// reaches along the ground.
fn of(at: &[Vec3]) -> Option<f64> {
    let span = |of: fn(&Vec3) -> f64| {
        let ends = (at.iter().map(of)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| {
            (l.min(v), h.max(v))
        });
        (ends.0, ends.1 - ends.0)
    };
    let [x, y, z] = [span(|p| p.x), span(|p| p.y), span(|p| p.z)];
    let cell = (y.1 / CELLS).max(x.1.max(z.1) / WIDEST);
    if !cell.is_finite() || cell <= 0.0 {
        return None;
    }
    // An empty rim round the crown spares every look past its edge.
    let wide = |(_, long): (f64, f64)| (long / cell) as i64 + 1 + 2 * REACH;
    let (across, up) = (wide(x), wide(y));
    let index = |x: i64, y: i64, z: i64| ((z * up + y) * across + x) as usize;
    let mut mass = vec![0.0_f64; index(0, 0, wide(z))];
    let place = |v: f64, from: f64| ((v - from) / cell) as i64 + REACH;
    for p in at {
        mass[index(place(p.x, x.0), place(p.y, y.0), place(p.z, z.0))] += 1.0;
    }
    // A cell of many leaves is darker than one of few, not as many times so.
    mass.iter_mut().for_each(|m| *m = m.sqrt());
    let ball: Vec<[i64; 3]> = (-REACH..=REACH)
        .flat_map(|x| (-REACH..=REACH).flat_map(move |y| (-REACH..=REACH).map(move |z| [x, y, z])))
        .filter(|d| d.iter().map(|v| v * v).sum::<i64>() <= REACH * REACH)
        .collect();
    let near: Vec<(isize, f64, f64)> = (ball.iter())
        .map(|[x, y, z]| {
            let step = (z * up + y) * across + x;
            (step as isize, (y * y) as f64, (x * x + z * z) as f64 / 2.0)
        })
        .collect();
    let (mut tall, mut broad) = (0.0, 0.0);
    for (i, own) in mass.iter().enumerate().filter(|(_, m)| **m > 0.0) {
        let (mut rises, mut runs, mut all) = (0.0, 0.0, 0.0);
        for (step, up, out) in &near {
            let m = mass[i.wrapping_add_signed(*step)];
            rises += m * up;
            runs += m * out;
            all += m;
        }
        tall += own * rises / all;
        broad += own * runs / all;
    }
    (broad > 0.0).then(|| 1.0 - (tall / broad).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A crown of leaves on a grid, those `held` tells of.
    fn crown(held: fn(i32, i32, i32) -> bool) -> f64 {
        let each = |v: i32| f64::from(v) * 0.1 + 0.05;
        let all = (0..60).flat_map(|x| (0..60).flat_map(move |y| (0..60).map(move |z| (x, y, z))));
        let kept = all.filter(|(x, y, z)| held(*x, *y, *z));
        of(&kept
            .map(|(x, y, z)| Vec3::new(each(x), each(y), each(z)))
            .collect::<Vec<_>>())
        .unwrap()
    }

    #[test]
    fn layers_plumes_and_a_full_crown_are_told_apart() {
        let full = crown(|_, _, _| true);
        let layered = crown(|_, y, _| y % 12 < 3);
        let plumes = crown(|x, _, z| x % 12 < 3 && z % 12 < 3);
        assert!(full.abs() < 0.03, "{full}");
        assert!(layered > 0.2, "{layered}");
        assert!(plumes < -0.1, "{plumes}");
    }
}
