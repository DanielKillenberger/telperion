//! Derive a shoot's far silhouette from the three tapered planes of the
//! grown element. A broad needle cloud can turn. A flat one keeps its pose.
use telperion_core::{foliage::Element, math::Vec3};

fn roundness(points: &[Vec3]) -> f64 {
    let mean = points.iter().fold(Vec3::ZERO, |sum, p| sum + *p) * (1. / points.len() as f64);
    let (mut xx, mut xz, mut zz) = (0., 0., 0.);
    for p in points {
        let v = *p - mean;
        xx += v.x * v.x;
        zz += v.z * v.z;
        xz += v.x * v.z;
    }
    // Ratio of the two principal spreads in the plane across the shoot.
    let d = (xx - zz).hypot(2. * xz);
    let trace = xx + zz;
    ((trace - d).max(0.) / (trace + d).max(f64::MIN_POSITIVE)).sqrt()
}

/// The two half-spans, length and freedom to turn. Other shapes keep
/// their original index range and draw unchanged.
pub(super) fn section(element: &Element) -> Option<[f32; 4]> {
    let range = &element.levels.first()?.indices;
    let indices = element
        .level_indices
        .get(range.start as usize..range.end as usize)?;
    let start = *indices.first()? as usize;
    let pattern = [0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 8, 9, 10, 8, 10, 11];
    if start == 0
        || !indices
            .iter()
            .map(|&i| i as usize)
            .eq(pattern.map(|i| start + i))
    {
        return None;
    }
    // The coarse plane must be a disjoint partner appended after
    // the finer indices. Never trim a level of nested blades.
    let finer = &element.levels.get(1)?.indices;
    let next = element
        .level_indices
        .get(finer.start as usize..finer.end as usize)?;
    if next.is_empty()
        || next
            .iter()
            .any(|&v| (start..start + 12).contains(&(v as usize)))
    {
        return None;
    }
    let p = element.positions.get(start..start + 12)?;
    let uv = element.coords.get(2 * start..2 * start + 8)?;
    if uv != [0., -1., 0., 1., 1., 1., 1., -1.] {
        return None;
    }
    let r = (p[1] - p[0]).length() * 0.5;
    let diagonal = (p[5] - p[4]).length() * 0.5;
    let depth = diagonal * 0.5 * 3_f64.sqrt();
    let length = p[2].y - p[0].y;
    if r.min(depth).min(length) <= 0. {
        return None;
    }
    // A silhouette can be broad with all needles in a single inclined
    // plane. Measure the cloud as well as the two axis-aligned spans.
    let reach = (r.min(depth) / r.max(depth)).min(1.5 * roundness(&element.positions[..start]));
    (reach > 0.35).then_some([r, diagonal, length, reach].map(|v| v as f32))
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{mesh, presets::Preset};

    #[test]
    fn only_a_round_shoot_turns_to_the_eye() {
        let mut family = Preset::NorwaySpruce.parameters();
        family.age = 8.;
        let mut shoot = mesh::drawn(&family).unwrap().foliage.element;
        let shape = section(&shoot).expect("three tapered planes over a round shoot");
        assert!(shape[0] > 0. && shape[1] > 0. && shape[2] > shape[0] && shape[3] > 0.35);
        let start = shoot.level_indices[shoot.levels[0].indices.start as usize] as usize;
        for p in &mut shoot.positions[..start] {
            p.z = 0.6 * p.x;
        }
        assert_eq!(
            section(&shoot),
            None,
            "an inclined, flat spray keeps its planes"
        );
        let mut broad = Preset::OregonWhiteOak.parameters();
        broad.age = 8.;
        assert_eq!(section(&mesh::drawn(&broad).unwrap().foliage.element), None);
    }
}
