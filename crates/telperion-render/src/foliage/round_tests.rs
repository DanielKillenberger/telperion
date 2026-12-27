//! The leaves are laid for their depth and then shaded where that depth is
//! their own.
use telperion_core::{
    foliage::Instances, material::MaterialParams, math::Vec3, mesh, presets::Preset,
};

use crate::{render, Camera, Gpu, Renderer, STILL_FORMAT};

/// Every leaf has another in its place, exactly as near and cut out by chances
/// of its own: a sample is given only by a leaf that holds it.
#[test]
fn a_leaf_is_shaded_at_none_of_another_ones_samples() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 12.0;
    let mut tree = mesh::drawn(&family).expect("the tree grows");
    let once = std::mem::replace(
        &mut tree.foliage.instances,
        Instances::new(Default::default()),
    );
    let mut twice = Instances::new(once.reference);
    for leaf in once.matrices().chain(once.matrices()) {
        twice.push(&leaf);
    }
    tree.foliage.instances = twice;
    let camera = Camera {
        position: Vec3::new(0.0, 3.0, 9.0),
        target: Vec3::new(0.0, 3.0, 0.0),
        field_of_view: 40.0,
        near: 0.1,
        far: 200.0,
    };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).expect("room");
    // Too thick to curl, or each would bend its own way and leave the other's
    // place. Their colours still differ.
    renderer.set_material(MaterialParams {
        thickness: 8.0,
        ..Default::default()
    });
    let two_rounds = render(&mut renderer, &camera, 640, 480).unwrap().rgba;
    renderer.foliage.test_by_nearness = true;
    let by_nearness = render(&mut renderer, &camera, 640, 480).unwrap().rgba;
    let pixels = two_rounds.chunks(4).zip(by_nearness.chunks(4));
    let apart = pixels.filter(|(a, b)| a != b).count();
    assert_eq!(apart, 0, "pixels apart");
}
