//! Which way the blades drawn for round needles face.
//!
//! A needle is as wide from every side, a blade from two alone. So each blade
//! is turned to where the shoot has been covered least by the ones before it,
//! and however few are drawn, they thin the shoot from no side.
use super::{part::Part, Vec3};

/// Sheets summed by the way they face: square metres times the outer product
/// of their unit normals, a row an axis.
#[derive(Clone, Copy)]
pub(super) struct Facing([Vec3; 3]);

impl Facing {
    /// The way a square metre of the triangles faces, over all of them.
    pub fn of(points: &[Vec3], triangles: &[u32]) -> Self {
        let mut all = Self([Vec3::ZERO; 3]);
        let mut sheet = 0.;
        for t in triangles.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| points[i as usize]);
            let normal = (b - a).cross(c - a);
            if normal.length_squared() > 0. {
                all.add(normal.normalized(), normal.length());
                sheet += normal.length();
            }
        }
        Self(
            all.0
                .map(|row| row * (1. / f64::max(sheet, f64::MIN_POSITIVE))),
        )
    }

    /// How far two such means stand apart: 0 where they face alike, the root
    /// of two where each is flat and they stand square to one another.
    pub fn apart(&self, other: &Self) -> f64 {
        let rows = self.0.iter().zip(other.0);
        let each = rows.map(|(a, b)| (*a - b).length_squared());
        each.sum::<f64>().sqrt()
    }

    fn add(&mut self, normal: Vec3, sheet: f64) {
        let Vec3 { x, y, z } = normal * sheet;
        for (row, along) in self.0.iter_mut().zip([x, y, z]) {
            *row += normal * along;
        }
    }

    fn plus(&mut self, other: &Self, times: f64) {
        for (row, more) in self.0.iter_mut().zip(other.0) {
            *row += more * times;
        }
    }

    /// How much of the sheets faces along both `a` and `b`.
    fn between(&self, a: Vec3, b: Vec3) -> f64 {
        let [x, y, z] = self.0.map(|row| row.dot(b));
        a.dot(Vec3::new(x, y, z))
    }

    /// The normal across `axis` that most of the sheets face along.
    fn most_across(&self, axis: Vec3) -> Vec3 {
        let u = axis.perpendicular();
        let w = axis.cross(u);
        let lean = self.between(u, w);
        let apart = 0.5 * (self.between(u, u) - self.between(w, w));
        let far = (apart * apart + lean * lean).sqrt();
        let normal = match apart >= 0. {
            true => u * (apart + far) + w * lean,
            false => u * lean + w * (far - apart),
        };
        match normal.length_squared() > 0. {
            true => normal.normalized(),
            false => u,
        }
    }
}

/// The direction across for the blade of each picked part, which stands for
/// so many square metres of the shoot. A part with a face of its own keeps it.
/// The first of the `turns` lays each to what those before it left open, every
/// further one lifts it and lays it to what all the others do.
pub(super) fn sides(parts: &[Part], picked: &[(&Part, f64)], turns: usize) -> Vec<Vec3> {
    // What a square metre of the shoot's needles shows to every side.
    let mut whole = Facing([Vec3::ZERO; 3]);
    let round = || parts.iter().filter_map(|p| Some((p.shaft()?, p.sheet)));
    let sheet: f64 = round().map(|(_, sheet)| sheet).sum();
    for (axis, own) in round() {
        let across = axis.perpendicular();
        for normal in [across, axis.cross(across)] {
            whole.add(normal, 0.5 * own / sheet);
        }
    }
    let mut owed = Facing([Vec3::ZERO; 3]);
    let mut sides: Vec<Vec3> = picked.iter().map(|(p, _)| p.side).collect();
    for turn in 0..turns {
        for (&(part, share), side) in picked.iter().zip(&mut sides) {
            let Some(axis) = part.shaft() else {
                continue;
            };
            match turn {
                0 => owed.plus(&whole, share),
                _ => owed.add(side.cross(axis), share),
            }
            let normal = owed.most_across(axis);
            owed.add(normal, -share);
            *side = axis.cross(normal);
        }
    }
    sides
}
