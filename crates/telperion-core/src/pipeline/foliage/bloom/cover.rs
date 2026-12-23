//! A coarse level's own corners. Chords cut a round outline short, so a
//! level of few of them would hide less than the flower it stands for.
use super::super::{levels::distance_to_triangle, steps::sky::Sky};
use super::{Element, Vec3};

/// The share of a surface that may stand farther off than its error says: a
/// spike on a fruit does not speak for its skin.
const STRAY: f64 = 0.1;

fn area(e: &Element, triangles: &[u32]) -> f64 {
    let each = triangles.as_chunks::<3>().0.iter();
    each.map(|t| 0.5 * face(e, t).length()).sum()
}

fn face(e: &Element, t: &[u32; 3]) -> Vec3 {
    let [a, b, c] = t.map(|i| e.positions[i as usize]);
    (b - a).cross(c - a)
}

/// Gives `coarse` corners of its own, as much farther from `centre` than the
/// ones it was given as hides the sky `whole` does, and as far up the surface on the mean, which sets its colour.
/// Returns the farthest any moved.
pub(super) fn over(e: &mut Element, coarse: &mut [u32], whole: &[u32], centre: Vec3) -> f64 {
    let sky = Sky::over(&e.positions, whole);
    let grown = |p: Vec3, size: f64| {
        let p = centre + (p - centre) * size;
        Vec3::new(p.x as f32 as f64, p.y as f32 as f64, p.z as f32 as f64)
    };
    let hidden = sky.hidden(&e.positions, whole);
    let (mut low, mut high) = (0.7_f64, 1.5_f64);
    let mut moved = e.positions.clone();
    for _ in 0..9 {
        let size = (low * high).sqrt();
        for i in coarse.iter().map(|i| *i as usize) {
            moved[i] = grown(e.positions[i], size);
        }
        match sky.hidden(&moved, coarse) < hidden {
            true => low = size,
            false => high = size,
        }
    }
    let size = (low * high).sqrt();
    // A fruit's skin is named by that coordinate and keeps it.
    let up = match whole.iter().all(|i| e.coords[2 * *i as usize] == 2.) {
        true => 1.,
        false => (along(e, whole) / along(e, coarse)).min(1.) as f32,
    };
    let mut kept = coarse.to_vec();
    kept.sort_unstable();
    kept.dedup();
    let first = e.positions.len();
    let mut farthest = 0.0_f64;
    for i in kept.iter().map(|i| *i as usize) {
        let to = grown(e.positions[i], size);
        farthest = farthest.max((to - e.positions[i]).length());
        e.positions.push(to);
        e.coords.extend([e.coords[2 * i] * up, e.coords[2 * i + 1]]);
    }
    for i in coarse.iter_mut() {
        *i = (first + kept.partition_point(|k| *k < *i)) as u32;
    }
    farthest
}

/// How far along itself the mean of a surface stands.
fn along(e: &Element, triangles: &[u32]) -> f64 {
    let each = triangles.as_chunks::<3>().0.iter().map(|t| {
        let sum: f32 = t.iter().map(|i| e.coords[2 * *i as usize]).sum();
        f64::from(sum) / 3. * 0.5 * face(e, t).length()
    });
    each.sum::<f64>() / area(e, triangles)
}

/// How far all but `STRAY` of the surface of `whole` stands off `coarse`.
pub(super) fn off(e: &Element, coarse: &[u32], whole: &[u32]) -> f64 {
    let from = |p: Vec3| {
        let faces = coarse.as_chunks::<3>().0.iter().map(|t| {
            let [a, b, c] = t.map(|i| e.positions[i as usize]);
            distance_to_triangle(p, a, b, c)
        });
        faces.fold(f64::INFINITY, f64::min)
    };
    let each = whole.as_chunks::<3>().0.iter().map(|t| {
        let middle = t
            .iter()
            .fold(Vec3::ZERO, |m, &i| m + e.positions[i as usize])
            / 3.;
        (from(middle), 0.5 * face(e, t).length())
    });
    super::super::steps::usual(each.collect(), STRAY)
}
