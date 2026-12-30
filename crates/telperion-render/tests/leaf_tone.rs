//! A leaf's colour, form and pose are its own, wherever it stands in the
//! tree's list of leaves.
use crate::common;
use telperion_core::{
    foliage::{Instances, Reference},
    math::Vec3,
    mesh::{Foliage, TreeMesh},
    pipeline::executor,
    presets::Preset,
    surface::Bounds,
};
use telperion_render::{render, Camera, Renderer, STILL_FORMAT};

/// Eight birch leaves in a row, facing the eye, listed in `order`.
fn row(order: impl Iterator<Item = usize>) -> TreeMesh {
    let (min, max) = (Vec3::new(-1., 9., -1.), Vec3::new(1., 11., 1.));
    let mut instances = Instances::new(Reference::spanning(min, max));
    for k in order {
        let x = 0.0613 * (k as f32 - 3.5);
        let y = 10. + 0.0017 * k as f32;
        instances.push(&[1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., x, y, 0., 1.]);
    }
    let element = executor::element(Preset::SilverBirch.parameters().element).unwrap();
    TreeMesh {
        wood: None,
        curve: Default::default(),
        foliage: Foliage { element, instances },
        organ: None,
        thorns: None,
        bounds: Bounds { min, max },
        motion: Default::default(),
    }
}

#[test]
fn leaves_listed_the_other_way_round_look_the_same() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_figure(false);
    let target = Vec3::new(0., 10.02, 0.);
    let camera = Camera {
        position: target + Vec3::new(0., 0., 1.),
        target,
        field_of_view: 30.,
        near: 0.01,
        far: 100.,
    };
    let mut picture = |tree: &TreeMesh| {
        renderer.submit(tree).unwrap();
        renderer.set_family(&Preset::SilverBirch.parameters());
        render(&mut renderer, &camera, 960, 320).unwrap().rgba
    };
    let [one, other] = [row(0..8), row((0..8).rev())].map(|tree| picture(&tree));
    let bare = picture(&row(0..0));
    let differ = |a: &[u8], b: &[u8]| a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a != b).count();
    let shown = differ(&one, &bare);
    assert!(shown > 2000, "the leaves cover {shown} pixels");
    // Which samples of a pixel a leaf's very edge takes still goes by its place
    // in the list (`leaf_of`): 4 pixels here.
    let moved = differ(&one, &other);
    assert!(
        200 * moved < shown,
        "{moved} pixels changed of {shown} of leaf"
    );
}
