//! No view shows the inside of wood. A limb nearer than the near plane is cut
//! open by it, and an eye may stand in the middle of a bole: what shows there
//! is whatever stands behind, never the far wall. From outside every limb is
//! as whole as it was: a tube, its two ends, and a twig too thin for one.
use crate::common;
use crate::ramp::{draw, limb, ramp, side};
use telperion_core::{material::MaterialParams, math::Vec3, Family};
use telperion_render::{
    hero_pose, Camera, ForestRenderer, Renderer, Still, TreePlacement, View, GROUND_REACH,
    STILL_FORMAT,
};

fn bark(shade: f64) -> MaterialParams {
    MaterialParams {
        bark_red: shade,
        bark_green: shade,
        bark_blue: shade,
        ..Default::default()
    }
}

/// The pixels that change when the bark's colour does: those that show wood.
fn shown([dark, light]: [Still; 2]) -> usize {
    let pixels = dark.rgba.chunks_exact(4).zip(light.rgba.chunks_exact(4));
    pixels
        .filter(|(a, b)| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 24))
        .count()
}

fn look(position: Vec3, way: Vec3, near: f64) -> Camera {
    Camera {
        position,
        target: position + way,
        near,
        ..side()
    }
}

/// Looks along the limb, across it, and to both sides of that.
fn ways() -> [Vec3; 6] {
    let [x, y, z] = [Vec3::new(1., 0., 0.), Vec3::Y, Vec3::new(0., 0., 1.)];
    [
        x,
        x * -1.,
        z,
        z * -1.,
        (x + z).normalized(),
        (y + z).normalized(),
    ]
}

/// The middle of the thick half of the limb, well inside its bark.
const WITHIN: Vec3 = Vec3::new(1.0, 2.0, 0.0);

/// Where a limb is looked at from outside: beside it, at its thin end and at
/// its thick one, and from so far off that it is one flat ribbon.
fn outside() -> [Camera; 4] {
    let at = |x: f64, z: f64| {
        let position = Vec3::new(x, 2.0, z);
        look(position, Vec3::new(0., 2., 0.) - position, 0.01)
    };
    [at(0., 3.2), at(-2.5, 0.), at(2.5, 0.), at(0., 90.)]
}

#[test]
fn an_eye_within_a_limb_sees_none_of_it_and_one_outside_sees_it_whole() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&ramp()).unwrap();
    renderer.set_figure(false);
    for view in [View::Bare, View::Whole] {
        renderer.set_view(view);
        let mut wood =
            |camera: &Camera| shown([0.02, 0.9].map(|s| draw(&mut renderer, camera, bark(s))));
        for way in ways() {
            assert_eq!(
                wood(&look(WITHIN, way, 0.01)),
                0,
                "{view:?} from within along {way:?}"
            );
        }
        for (camera, least) in outside().iter().zip([4000, 60, 2500, 8]) {
            let seen = wood(camera);
            assert!(seen >= least, "{view:?} from {:?}: {seen}", camera.position);
        }
    }
}

/// A limb is drawn in pieces of 32 points, each from the last of the one before.
/// Where it is so thin just past such a point that it goes on as a flat ribbon,
/// the ribbon's piece closes the tube, whichever of the two comes first; where
/// it thins out later, an eye in the second piece looks back at no lid.
#[test]
fn a_tube_is_closed_only_where_the_next_piece_is_a_ribbon() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_figure(false);
    let mut seen = |thick: std::ops::Range<usize>, points: usize, x: f64, way: f64| {
        let radius = |k| if thick.contains(&k) { 0.03 } else { 0.001 };
        renderer
            .submit(&limb(&(0..points).map(radius).collect::<Vec<_>>()))
            .unwrap();
        renderer.set_view(View::Bare);
        let eye = look(Vec3::new(x, 2., 0.), Vec3::new(way, 0., 0.), 0.01);
        shown([0.02, 0.9].map(|s| draw(&mut renderer, &eye, bark(s))))
    };
    let (ends, starts) = (seen(0..32, 33, 4.5, -1.), seen(31..43, 43, -2.5, 1.));
    assert!(ends >= 12 && starts >= 12, "from outside: {ends}, {starts}");
    let back = [seen(0..62, 63, 0.15, -1.), seen(1..63, 63, -0.15, 1.)];
    assert_eq!(back, [0, 0], "from within");
}

#[test]
fn a_forest_shows_no_inside_of_wood_either() {
    if common::gpu().is_none() {
        return;
    }
    let mut stands = [0.02, 0.9].map(|shade| {
        let mut forest = ForestRenderer::new(common::gpu().unwrap(), STILL_FORMAT);
        let family = Family {
            material: bark(shade),
            ..common::ordinary()
        };
        forest
            .add_tree(&ramp(), &family, TreePlacement::new(Vec3::ZERO, 0.0))
            .unwrap();
        forest
    });
    let mut wood = |camera: &Camera| {
        shown(stands.each_mut().map(|f| {
            for _ in 0..2 {
                f.render(camera, 320, 160).unwrap();
            }
            f.render(camera, 320, 160).unwrap()
        }))
    };
    for way in ways() {
        assert_eq!(
            wood(&look(WITHIN, way, 0.01)),
            0,
            "from within along {way:?}"
        );
    }
    // It draws no end on a limb as thick as this one's, sawn or not.
    for (camera, least) in outside().iter().zip([4000, 60, 0, 8]) {
        let seen = wood(camera);
        assert!(seen >= least, "from {:?}: {seen}", camera.position);
    }
}

#[test]
fn a_limb_a_hand_before_the_eye_stays_whole() {
    let Some(gpu) = common::gpu() else { return };
    let tree = ramp();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_figure(false);
    renderer.set_view(View::Bare);
    // As a hand brings the eye there: the planes stay those of the whole tree.
    let near = hero_pose(tree.bounds, 2.0, GROUND_REACH).near;
    // Six centimetres off the bark, looking across the limb.
    let mut seen = |near: f64| {
        let camera = look(Vec3::new(-1.2, 2.0, 0.124), Vec3::new(0.0, 0.0, -1.0), near);
        draw(&mut renderer, &camera, bark(0.4))
    };
    let changed = shown([seen(near), seen(0.001)]);
    assert!(changed < 50, "the near plane changes {changed} pixels");
}
