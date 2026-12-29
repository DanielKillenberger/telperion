//! What a shoot looks like at every level of detail as its side buds open.
use super::*;
use crate::presets::Preset;

/// A shoot of pressed scales with this share of its side buds open.
fn shoot(buds: f64, opposite: f64) -> Element {
    let mut f = Preset::NorwaySpruce.parameters();
    let e = &mut f.element;
    (e.length, e.width, e.scale_appress) = (0.004, 0.0027, 0.92);
    let canopy = CanopyParams {
        side_bud_break: buds,
        opposite_leaves: opposite,
        ..Default::default()
    };
    let blade = crate::pipeline::foliage::build_element(f.element).unwrap();
    let traits = f.traits.to_traits();
    let target = SHOOTLET_TARGET_AREA;
    let (shoot, _) =
        build_composite_spray(blade, target, &traits, &f.element, &canopy, None).unwrap();
    shoot.validate().unwrap();
    shoot
}

/// The middle and the area of every triangle of the level whose leaves each
/// stand for a few.
fn clusters(shoot: &Element) -> Vec<(Vec3, f64)> {
    let level = &shoot.levels[shoot.levels.len() - 3];
    let range = level.indices.start as usize..level.indices.end as usize;
    let corners = shoot.level_indices[range].as_chunks::<3>().0;
    let triangle = |t: &[u32; 3]| {
        let [a, b, c] = t.map(|i| shoot.positions[i as usize]);
        ((a + b + c) / 3., (b - a).cross(c - a).length() / 2.)
    };
    corners.iter().map(triangle).collect()
}

/// The leaves drawn for a few stay the same ones: none of some size comes or
/// goes at once.
#[test]
fn no_cluster_changes_place_at_once_as_the_side_buds_open() {
    for opposite in [0., 1.] {
        let mut last = clusters(&shoot(0., opposite));
        assert!(last.len() > 40, "{} triangles", last.len());
        for step in 1..=2000 {
            let now = clusters(&shoot(f64::from(step) / 2000., opposite));
            for (from, to) in [(&last, &now), (&now, &last)] {
                let mean = from.iter().map(|t| t.1).sum::<f64>() / from.len() as f64;
                let lost = from.iter().filter(|t| t.1 > 0.5 * mean).filter(|t| {
                    let near = |o: &(Vec3, f64)| o.0.distance(t.0) < 0.0015;
                    !to.iter().any(near)
                });
                let lost = lost.count();
                assert_eq!(lost, 0, "of {} at step {step}", from.len());
            }
            last = now;
        }
    }
}
