//! The size, the hang and the area of each leaf as it is drawn.
use super::form;
use telperion_core::{
    foliage::{transform_point, Element, FoliageUnit, Instances},
    math::Vec3,
};

pub struct Sizes {
    pub area: f64,
    pub projected: f64,
    pub projection_available: bool,
    pub lengths: Vec<f64>,
    pub widths: Vec<f64>,
    pub hangs: Vec<f64>,
}

/// The middle of the surface `element` draws.
fn middle(element: &Element) -> Vec3 {
    let (mut sum, mut all) = (Vec3::ZERO, 0.);
    for t in element.indices.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| element.positions[i as usize]);
        let area = (b - a).cross(c - a).length();
        sum = sum + (a + b + c) * (area / 3.);
        all += area;
    }
    sum * (1. / f64::max(all, f64::MIN_POSITIVE))
}

/// `most` of `all` leaves, evenly spread, or every one of fewer. A whole step
/// would read but half of a tree with one leaf too many.
pub fn some(all: usize, most: usize) -> impl ExactSizeIterator<Item = usize> {
    let picked = all.min(most);
    (0..picked).map(move |k| (k as u64 * all as u64 / picked as u64) as usize)
}

/// How many of `all` leaves each of `most` stands for.
pub fn each_stands_for(all: usize, most: usize) -> f64 {
    all as f64 / some(all, most).len().max(1) as f64
}

/// Measures `most` of the leaves; `area` is of those alone.
pub fn sizes(element: &Element, kept: &Instances, most: usize) -> Result<Sizes, String> {
    let mut area = 0.;
    let mut projected = 0.;
    let mut projection_available = true;
    let mut lengths = Vec::new();
    let mut widths = Vec::new();
    let mut hangs = Vec::new();
    let extent = |component: fn(&Vec3) -> f64| {
        let lo = element
            .positions
            .iter()
            .map(component)
            .reduce(f64::min)
            .unwrap_or(0.);
        let hi = element
            .positions
            .iter()
            .map(component)
            .reduce(f64::max)
            .unwrap_or(0.);
        hi - lo
    };
    let whole = middle(element);
    for i in some(kept.len(), most) {
        let mat = kept.matrix(i);
        // A leaf shrunk to nothing draws nothing, so it has no size to measure.
        if kept.reference.scale(kept.leaves[i]) == 0. {
            continue;
        }
        let scale = |c: usize| {
            ((mat[c] as f64).powi(2) + (mat[c + 1] as f64).powi(2) + (mat[c + 2] as f64).powi(2))
                .sqrt()
        };
        let column = |c| Vec3::new(mat[c] as f64, mat[c + 1] as f64, mat[c + 2] as f64);
        let view = column(8).normalized();
        let triangles = if let Some(anatomy) = &element.anatomy {
            let axis = column(4).normalized();
            if axis.length_squared() == 0.
                || column(0).length_squared() == 0.
                || column(8).length_squared() == 0.
            {
                return Err("degenerate: foliage transform".into());
            }
            let transformed: Vec<_> = element.positions[anatomy.vertices.clone()]
                .iter()
                .map(|v| transform_point(&mat, *v))
                .collect();
            // Those the leaf itself draws, not a far level's own.
            let mut drawn = vec![false; transformed.len()];
            for i in &element.indices[anatomy.indices.clone()] {
                drawn[*i as usize - anatomy.vertices.start] = true;
            }
            // The blade's own axis, not the instance's: in a spray or a compound
            // leaf the first blade leans away from the axis it stands on. Its
            // end sections are its base and tip; a divided pinna's side blades
            // follow them in the same vertices.
            let end = |s: &std::ops::Range<usize>| transformed[s.start - anatomy.vertices.start];
            let sections = &anatomy.sections;
            let origin = end(&sections[0]);
            let blade = (end(&sections[sections.len() - 1]) - origin).normalized();
            if blade.length_squared() == 0. {
                return Err("degenerate: foliage base and tip coincide".into());
            }
            let along = || {
                let each = transformed.iter().zip(&drawn).filter(|(_, d)| **d);
                each.map(|(v, _)| (*v - origin).dot(blade))
            };
            let lo = along().reduce(f64::min).unwrap();
            let hi = along().reduce(f64::max).unwrap();
            lengths.push(hi - lo);
            // A leaf hangs with all its blades, not as one finger of a hand:
            // from where they meet to the middle of what they draw. A spray
            // is no leaf: its needles each hang for themselves.
            let run = match anatomy.unit {
                FoliageUnit::Leaf => transform_point(&mat, whole) - origin,
                FoliageUnit::Needle => blade,
            };
            hangs.push(form::hang(run.normalized()));
            let mut width: f64 = 0.;
            for row in &anatomy.sections {
                let row = &transformed
                    [row.start - anatomy.vertices.start..row.end - anatomy.vertices.start];
                for (i, a) in row.iter().enumerate() {
                    for b in &row[i + 1..] {
                        width = width.max(a.distance(*b));
                    }
                }
            }
            widths.push(width);
            projection_available &= column(0).normalized().dot(axis).abs() < 1e-6
                && column(0).normalized().dot(view).abs() < 1e-6
                && axis.dot(view).abs() < 1e-6;
            &element.indices[anatomy.indices.clone()]
        } else {
            lengths.push(extent(|p| p.y) * scale(4));
            widths.push(extent(|p| p.x) * scale(0));
            hangs.push(form::hang(column(4).normalized()));
            &element.indices[..]
        };
        for tri in triangles.as_chunks::<3>().0.iter() {
            let a = transform_point(&mat, element.positions[tri[0] as usize]);
            let b = transform_point(&mat, element.positions[tri[1] as usize]);
            let c = transform_point(&mat, element.positions[tri[2] as usize]);
            let normal = (b - a).cross(c - a);
            projected += normal.dot(view).abs() / 4.;
            let triangle = normal.length() / 2.;
            if !triangle.is_finite() {
                return Err("non_finite: triangle area".into());
            }
            if triangle <= 0. {
                return Err("degenerate: foliage triangle".into());
            }
            area += triangle;
        }
    }
    Ok(Sizes {
        area,
        projected,
        projection_available,
        lengths,
        widths,
        hangs,
    })
}
