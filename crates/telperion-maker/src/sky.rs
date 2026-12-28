//! How much sky a crown lets through, as a photograph from the side shows it:
//! the holes in its outline that leaves close on every side. A notch between two
//! limbs is no hole, and where leaves fill some of a spot the eye sees crown.
//! And how much of that outline is lone shoots that stand out of its masses.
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

/// Half the breadth, in cells, up to which a part of the outline is no mass but
/// a shoot: with `CELLS`, a twentieth of the crown's longer side across.
const SHOOT: usize = 3;

type Side = fn(&Vec3) -> f64;
type Outline = [[bool; CELLS]];

/// What a crown's outline shows from the side, as shares of its area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shares {
    pub sky: f64,
    pub shoots: f64,
}

/// The outline of `leaves`, `area` square metres together, seen along both
/// level axes; none where they have no width and height.
pub fn shares(leaves: &Instances, area: f64) -> Option<Shares> {
    let kept = (0..leaves.len()).filter(|i| leaves.reference.scale(leaves.leaves[*i]) > 0.0);
    of(&kept.map(|i| leaves.position(i)).collect::<Vec<_>>(), area)
}

fn of(at: &[Vec3], area: f64) -> Option<Shares> {
    let each = FACING * area / at.len().max(1) as f64;
    let sides: [Side; 2] = [|p| p.x, |p| p.z];
    let [a, b] = sides.map(|side| {
        let crown = crown(at, side, each)?;
        let whole = closed(&crown);
        let all = cells(&whole).max(1.0);
        let masses = near(&near(&whole, false), true);
        Some((
            1.0 - cells(&crown) / all,
            1.0 - cells(&masses).min(all) / all,
        ))
    });
    let (a, b) = (a?, b?);
    Some(Shares {
        sky: (a.0 + b.0) / 2.0,
        shoots: (a.1 + b.1) / 2.0,
    })
}

fn cells(outline: &Outline) -> f64 {
    outline.iter().flatten().filter(|held| **held).count() as f64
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

/// The crown and the holes in it.
fn closed(crown: &Outline) -> Vec<[bool; CELLS]> {
    let of = |y: usize, x: usize| {
        let before = |v: usize| v.saturating_sub(REACH)..v;
        let after = |v: usize| v + 1..(v + 1 + REACH).min(CELLS);
        crown[y][x]
            || before(x).any(|x| crown[y][x])
                && after(x).any(|x| crown[y][x])
                && before(y).any(|y| crown[y][x])
                && after(y).any(|y| crown[y][x])
    };
    (0..CELLS)
        .map(|y| std::array::from_fn(|x| of(y, x)))
        .collect()
}

/// The cells with one that is `held` within `SHOOT` of them, or, for `false`,
/// those with none that is not. The first after the second leaves the masses.
fn near(outline: &Outline, held: bool) -> Vec<[bool; CELLS]> {
    let about = |v: usize| v.saturating_sub(SHOOT)..(v + SHOOT + 1).min(CELLS);
    let of = |y: usize, x: usize| {
        let any = about(y).any(|y| outline[y][about(x)].contains(&held));
        any == held
    };
    (0..CELLS)
        .map(|y| std::array::from_fn(|x| of(y, x)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wall of leaves a tenth of a metre apart, ten metres each way, without
    /// those `gone` says are missing.
    fn wall(gone: impl Fn(f64, f64) -> bool) -> Shares {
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
        assert_eq!(wall(|_, _| false).sky, 0.0);
        let hole = wall(|a, y| (a - 5.0).abs() < 0.35 && (y - 5.0).abs() < 0.35).sky;
        assert!((0.002..0.01).contains(&hole), "{hole}");
        assert_eq!(wall(|a, y| (a - 5.0).abs() < 0.35 && y > 5.0).sky, 0.0);
        assert_eq!(of(&[Vec3::ZERO], 1.0), None);
    }

    #[test]
    fn a_lone_shoot_is_told_from_a_mass() {
        assert_eq!(wall(|_, _| false).shoots, 0.0);
        // Four metres of a shoot a third of a metre broad, over a mass.
        let shoot = wall(|a, y| y > 6.0 && (a - 5.0).abs() > 0.16).shoots;
        assert!((0.01..0.05).contains(&shoot), "{shoot}");
        assert_eq!(wall(|a, y| y > 6.0 && (a - 5.0).abs() > 1.5).shoots, 0.0);
    }
}
