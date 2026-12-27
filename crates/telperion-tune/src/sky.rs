//! How much sky a crown lets through, as a photograph from the side shows it:
//! within its outline, the mean share of light no leaf stands in the way of.
//! Leaves in one spot shade each other, so it falls with their area by
//! Beer's law and a thin crown reads thin however its leaves are spread.
use telperion_core::{foliage::Instances, math::Vec3};

/// Cells across the crown's longer side.
const CELLS: usize = 32;
/// The share of a leaf's area seen from a side, leaves lying every way.
const FACING: f64 = 0.5;

/// The sky through `leaves`, `area` square metres together, seen along both
/// level axes; none where they have no width and height.
pub fn share(leaves: &Instances, area: f64) -> Option<f64> {
    let at: Vec<Vec3> = (0..leaves.len())
        .filter(|i| leaves.reference.scale(leaves.leaves[*i]) > 0.0)
        .map(|i| leaves.position(i))
        .collect();
    let each = FACING * area / at.len().max(1) as f64;
    let sides = [|p: &Vec3| p.x, |p: &Vec3| p.z];
    let [a, b] = sides.map(|side| through(&at, side, each));
    Some((a? + b?) / 2.0)
}

fn through(at: &[Vec3], side: fn(&Vec3) -> f64, each: f64) -> Option<f64> {
    let least = |of: fn(&Vec3) -> f64| at.iter().map(of).fold(f64::INFINITY, f64::min);
    let most = |of: fn(&Vec3) -> f64| at.iter().map(of).fold(f64::NEG_INFINITY, f64::max);
    let (left, foot) = (least(side), least(|p| p.y));
    let size = (most(side) - left).max(most(|p| p.y) - foot);
    let cell = size / CELLS as f64;
    if !cell.is_finite() || cell <= 0.0 {
        return None;
    }
    let mut area = [[0.0; CELLS]; CELLS];
    let index = |v: f64| ((v / cell) as usize).min(CELLS - 1);
    for p in at {
        area[index(p.y - foot)][index(side(p) - left)] += each;
    }
    let (mut inside, mut sky) = (0.0, 0.0);
    for y in 0..CELLS {
        for x in 0..CELLS {
            let held = |v: &f64| *v > 0.0;
            let across = area[y][..=x].iter().any(held) && area[y][x..].iter().any(held);
            let along = |rows: &[[f64; CELLS]]| rows.iter().any(|row| held(&row[x]));
            if across || (along(&area[..=y]) && along(&area[y..])) {
                inside += 1.0;
                sky += (-area[y][x] / (cell * cell)).exp();
            }
        }
    }
    Some(sky / inside)
}
