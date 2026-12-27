//! Which way the leaves behind a blade face. A shoot's coarse blades look every
//! way round it, and all of them square to it, where the needles they stand for
//! lean along it: on a hanging shoot half of those look up at the sun.
use super::{parts::Mesh, spread::Spread};
use crate::{
    foliage::Element,
    math::{Transcendental, Vec3},
};
use std::f64::consts::FRAC_1_SQRT_2;

/// How the faces of an element's finest mesh lean along it, for its coarsest
/// mesh's blades to lean as they do.
pub(super) struct Facing {
    along: Vec3,
    /// Which way each blade looks, square to the element.
    looks: Vec<Vec3>,
    /// How far each face leans, as the sine. One that leans past 45 degrees
    /// shows more of itself to the ends, where a blade shows nothing, and
    /// leaves the blade its own way.
    leans: Vec<f64>,
    /// What the faces up to the end of each show to all sides of the element.
    shown: Vec<f64>,
}

impl Facing {
    /// Of `element`, which lies `along`, for the blades that look along `looks`;
    /// none where one of them has no side to look from, as a round needle has.
    pub(super) fn of(
        element: &Element,
        along: Vec3,
        looks: impl Iterator<Item = Vec3>,
    ) -> Option<Self> {
        let square = |v: Vec3| v - along * v.dot(along);
        let looks: Vec<_> = looks.map(square).collect();
        if looks.iter().any(|look| look.length() < 0.1) {
            return None;
        }
        // As a consumer lights the element: smoothly over its faces.
        let smooth = normals(&element.positions, &element.indices);
        let (mut leans, mut shown, mut sum) = (Vec::new(), Vec::new(), 0.0);
        for t in element.indices.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| element.positions[i as usize]);
            sum += square((b - a).cross(c - a)).length();
            let [a, b, c] = t.map(|i| smooth[i as usize]);
            let lean = (a + b + c).normalized().dot(along);
            leans.push(if lean.abs() < FRAC_1_SQRT_2 {
                lean
            } else {
                0.0
            });
            shown.push(sum);
        }
        Some(Self {
            along,
            looks: looks.into_iter().map(Vec3::normalized).collect(),
            leans,
            shown,
        })
    }

    /// The way `blade` looks when it leans as the face a share `at` of the way
    /// through all that is shown.
    pub(super) fn at(&self, blade: usize, at: f64) -> Vec3 {
        let at = at * self.shown.last().copied().unwrap_or(0.0);
        let face = self.shown.partition_point(|&s| s <= at);
        let lean = self.leans.get(face).copied().unwrap_or(0.0);
        self.leaning(blade, lean)
    }

    fn leaning(&self, blade: usize, lean: f64) -> Vec3 {
        self.along * lean + self.looks[blade] * (1.0 - lean * lean).max(0.0).sqrt()
    }

    /// The leans between which an even spread has the mean and the width of
    /// all that the faces have.
    fn ends(&self) -> [f64; 2] {
        let mean = self.mean(|lean| lean);
        let half = (3.0 * self.mean(|lean| (lean - mean).powi(2))).sqrt();
        [mean - half, mean + half]
    }

    /// The mean of what `of` makes of each face's lean, by what the face shows.
    fn mean(&self, of: impl Fn(f64) -> f64) -> f64 {
        let (mut from, mut sum) = (0.0, 0.0);
        for (lean, to) in self.leans.iter().zip(&self.shown) {
            sum += of(*lean) * (to - from);
            from = *to;
        }
        match from > 0.0 {
            true => sum / from,
            false => 0.0,
        }
    }
}

/// The normals of the blades a shoot is drawn as far off, for a renderer that
/// draws one mesh for all shoots: from end to end each leans along the shoot as
/// its needles do between them. None for a leaf whose coarsest mesh is made of
/// its finest one's corners, which keep their own.
pub fn blade_normals(element: &Element) -> Vec<(u32, Vec3)> {
    let drawn = element.levels.first().filter(|l| !l.indices.is_empty());
    let Some(coarsest) = drawn else {
        return Vec::new();
    };
    let mesh = Mesh::of(element, coarsest, false);
    let (sources, _) = mesh.first(mesh.len());
    if element.indices.iter().any(|i| sources.contains(i)) {
        return Vec::new();
    }
    let points: Vec<Vec3> = sources
        .iter()
        .map(|&v| element.positions[v as usize])
        .collect();
    let along = Spread::of(&points).axes(Vec3::Y, Vec3::Z).0[0];
    let Some(facing) = Facing::of(element, along, mesh.looks(&points)) else {
        return Vec::new();
    };
    let ends = facing.ends();
    let far = |of: fn(f64, f64) -> f64, from| points.iter().map(|p| p.dot(along)).fold(from, of);
    let (low, high) = (far(f64::min, f64::MAX), far(f64::max, f64::MIN));
    let normal = |(v, p): (usize, &Vec3)| {
        let up = (p.dot(along) - low) / (high - low);
        let lean = ends[0] + (ends[1] - ends[0]) * up;
        (sources[v], facing.leaning(mesh.part(v), lean).normalized())
    };
    points.iter().enumerate().map(normal).collect()
}

/// Of the leaves an eye sees of a group, the share the sun behind it still
/// reaches. Leaves strewn over a place cover `1 - e^-d` of it where they are
/// `d` thick, and so stand `d / (1 - e^-d)` deep on what they cover. An eye
/// and a sun on opposite sides both reach a leaf through all the others,
/// `d e^-d` of them, which is `layers - d` of what is seen.
pub(super) fn lit(layers: f64) -> f64 {
    if layers <= 1.0 {
        return 1.0;
    }
    // Newton's steps down to the only depth above none.
    let mut d = layers;
    for _ in 0..12 {
        let past = (-d).exp_fixed();
        d -= (d - layers * (1.0 - past)) / (1.0 - layers * past).max(1e-9);
    }
    (layers - d).clamp(0.0, 1.0)
}

/// Smooth normals, each triangle counting by its area.
pub(super) fn normals(points: &[Vec3], indices: &[u32]) -> Vec<Vec3> {
    let mut out = vec![Vec3::ZERO; points.len()];
    for t in indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| points[i as usize]);
        let face = (b - a).cross(c - a);
        t.iter().for_each(|&i| out[i as usize] += face);
    }
    out.into_iter().map(Vec3::normalized).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_far_shoots_blades_lean_as_its_needles_do_and_no_leaf_is_touched() {
        use crate::{mesh, presets::Preset};
        let element = |preset: Preset| {
            let mut f = preset.parameters();
            f.age = 8.0;
            mesh::drawn(&f).unwrap().foliage.element
        };
        assert!(blade_normals(&element(Preset::EuropeanBeech)).is_empty());
        let spruce = element(Preset::NorwaySpruce);
        let normals = blade_normals(&spruce);
        assert_eq!(normals.len(), 12, "three blades of four corners");
        let (mut low, mut high) = (f64::MAX, f64::MIN);
        for (_, n) in &normals {
            assert!((n.length() - 1.0).abs() < 1e-9);
            (low, high) = (low.min(n.y), high.max(n.y));
        }
        println!("they lean from {low:.2} to {high:.2}");
        assert!(low < -0.1 && high > 0.1, "{low} to {high}");
    }

    #[test]
    fn a_deeper_group_lets_less_sun_through() {
        for depth in [0.01, 0.5, 1.5, 4.0f64] {
            let past = (-depth).exp_fixed();
            let layers = depth / (1.0 - past);
            assert!((lit(layers) - layers * past).abs() < 1e-6, "{depth} deep");
        }
        assert_eq!([lit(0.4), lit(1.0)], [1.0, 1.0]);
    }
}
