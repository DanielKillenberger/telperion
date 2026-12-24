use super::super::prefix::morton3d;
use super::*;
use crate::foliage::Reference;
use crate::math::Vec3;
use crate::pipeline::{self, Detail, Request};
use crate::presets::Preset;

fn crown(preset: Preset, age: f64, share: f64) -> Instances {
    let mut family = preset.parameters();
    family.age = age;
    let request = Request {
        leaves: true,
        detail: Detail {
            foliage_prefix: share,
            ..Detail::FULL
        },
        ..Request::default()
    };
    let built = pipeline::build(&family, request).unwrap();
    built.outputs.leaves.unwrap().instances
}

#[test]
fn leaves_sharing_a_cell_are_counted_by_the_mean_leaf() {
    let at = |x: u64| morton3d(x << 6, 0, 0);
    // Three in one cell of sixteen and one alone: (3·3 + 1) / 4.
    let codes = [at(2), at(2), at(2), at(9)];
    assert_eq!(sharing(codes.into_iter(), 4), 2.5);
    assert_eq!(sharing(codes.into_iter(), 0), 4.0);
    assert_eq!(sharing(std::iter::empty(), 4), 0.0);
}

/// A blade a metre square, at a grid's corners or `stacked` on them.
fn blades(stacked: usize) -> f32 {
    let mut element = Element::default();
    element.positions = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)]
        .map(|(x, y)| Vec3::new(x, y, 0.0))
        .to_vec();
    element.indices = vec![0, 1, 2, 0, 2, 3];
    let reference = Reference {
        min: Vec3::ZERO,
        extent: Vec3::new(64.0, 64.0, 64.0),
    };
    let mut instances = Instances::new(reference);
    let mut codes = Vec::new();
    for i in 0..8 * stacked {
        let [x, y, z] = [0, 1, 2].map(|k| (((i / stacked) >> k) & 1) as f32 * 60.0);
        #[rustfmt::skip]
        instances.push(&[1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., x, y, z, 1.]);
        let leaf = instances.leaves[i];
        let axis = |w: u32| u64::from((w & 0xffff) >> 6);
        codes.push(morton3d(axis(leaf[1]), axis(leaf[1] >> 16), axis(leaf[2])));
    }
    codes.sort_unstable();
    overlap(&instances, &element, codes.into_iter())
}

#[test]
fn leaves_apart_keep_their_area_and_crowded_ones_need_less() {
    assert_eq!(blades(1), 0.0);
    let eight = f64::from(blades(8));
    assert!((eight - PER_CROWDING * 8_f64.ln()).abs() < 1e-6, "{eight}");
    assert_eq!(enlarged(0.25, 0.0), 2.0);
    assert!(enlarged(0.25, 0.2) < 2.0);
    assert_eq!(enlarged(1.0, 0.2), 1.0);
}

#[test]
fn a_share_of_a_crown_knows_the_full_crowns_overlap() {
    // The birch bears five leaves to a shoot, and a share keeps them one by one.
    for (preset, part) in [
        (Preset::OregonWhiteOak, 0.3),
        (Preset::NorwaySpruce, 0.3),
        (Preset::SilverBirch, 0.1),
    ] {
        let full = crown(preset, 30.0, 1.0).overlap;
        let share = crown(preset, 30.0, part).overlap;
        println!("{preset:?}: {full} of the full crown, {share} of a share");
        assert!((0.03..0.4).contains(&full), "{preset:?} {full}");
        assert!((share - full).abs() < 0.02, "{preset:?} {share} {full}");
    }
}
