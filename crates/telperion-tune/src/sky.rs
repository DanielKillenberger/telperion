//! How much sky a crown lets through, as a photograph from the side shows it:
//! the holes in its outline that leaves close on every side. A notch between two
//! limbs is no hole, and where leaves fill some of a spot the eye sees crown.
use telperion_core::{foliage::Instances, math::Vec3};

/// Cells across the crown's longer side, about what a picture of it resolves.
const CELLS: usize = 128;
/// How far off leaves may stand and still close a hole, in cells.
const REACH: usize = CELLS / 10;
/// The share of a leaf's area seen from a side, leaves lying every way.
const FACING: f64 = 0.5;
/// The share of a cell leaves cover from which it reads as crown. With `CELLS`
/// this comes within a few hundredths of the holes counted in drawn trees.
const CROWN: f64 = 0.3;

type Side = fn(&Vec3) -> f64;

/// The sky through `leaves`, `area` square metres together, seen along both
/// level axes; none where they have no width and height.
pub fn share(leaves: &Instances, area: f64) -> Option<f64> {
    let kept = (0..leaves.len()).filter(|i| leaves.reference.scale(leaves.leaves[*i]) > 0.0);
    of(&kept.map(|i| leaves.position(i)).collect::<Vec<_>>(), area)
}

fn of(at: &[Vec3], area: f64) -> Option<f64> {
    let each = FACING * area / at.len().max(1) as f64;
    let sides: [Side; 2] = [|p| p.x, |p| p.z];
    let [a, b] = sides.map(|side| Some(holes(&crown(at, side, each)?)));
    Some((a? + b?) / 2.0)
}

/// Which cells read as crown, each leaf covering a square of its size and
/// leaves in one spot shading each other by Beer's law.
fn crown(at: &[Vec3], side: Side, each: f64) -> Option<Vec<[bool; CELLS]>> {
    let ends = |of: Side| {
        let all = at.iter().map(of);
        all.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| {
            (l.min(v), h.max(v))
        })
    };
    let ((left, right), (foot, top)) = (ends(side), ends(|p| p.y));
    let cell = (right - left).max(top - foot) / CELLS as f64;
    if !cell.is_finite() || cell <= 0.0 {
        return None;
    }
    let half = each.sqrt() / 2.0;
    let index = |v: f64| ((v / cell).max(0.0) as usize).min(CELLS - 1);
    let span = |v: f64| index(v - half)..=index(v + half);
    let mut layers = vec![[0.0; CELLS]; CELLS];
    for p in at {
        let (rows, columns) = (span(p.y - foot), span(side(p) - left));
        let cells = (rows.clone().count() * columns.clone().count()) as f64;
        for row in &mut layers[rows] {
            for held in &mut row[columns.clone()] {
                *held += each / (cells * cell * cell);
            }
        }
    }
    let covered = |held: f64| 1.0 - (-held).exp() > CROWN;
    Some(layers.into_iter().map(|row| row.map(covered)).collect())
}

/// The share of the outline that is holes.
fn holes(crown: &[[bool; CELLS]]) -> f64 {
    let (mut held, mut open) = (0.0, 0.0);
    for y in 0..CELLS {
        for x in 0..CELLS {
            let before = |v: usize| v.saturating_sub(REACH)..v;
            let after = |v: usize| v + 1..(v + 1 + REACH).min(CELLS);
            if crown[y][x] {
                held += 1.0;
            } else if before(x).any(|x| crown[y][x])
                && after(x).any(|x| crown[y][x])
                && before(y).any(|y| crown[y][x])
                && after(y).any(|y| crown[y][x])
            {
                open += 1.0;
            }
        }
    }
    open / f64::max(held + open, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wall of leaves a tenth of a metre apart, ten metres each way, without
    /// those `gone` says are missing.
    fn wall(gone: impl Fn(f64, f64) -> bool) -> f64 {
        let ticks = || (0..=100).map(|i| f64::from(i) / 10.0);
        let at = ticks().flat_map(|a| ticks().map(move |y| (a, y)));
        let at: Vec<Vec3> = at
            .filter(|(a, y)| !gone(*a, *y))
            .map(|(a, y)| Vec3::new(a, y, a))
            .collect();
        of(&at, 0.04 * at.len() as f64).unwrap()
    }

    #[test]
    fn a_hole_is_sky_and_a_notch_is_not() {
        assert_eq!(wall(|_, _| false), 0.0);
        let hole = wall(|a, y| (a - 5.0).abs() < 0.35 && (y - 5.0).abs() < 0.35);
        assert!((0.002..0.01).contains(&hole), "{hole}");
        assert_eq!(wall(|a, y| (a - 5.0).abs() < 0.35 && y > 5.0), 0.0);
        assert_eq!(of(&[Vec3::ZERO], 1.0), None);
    }
}
