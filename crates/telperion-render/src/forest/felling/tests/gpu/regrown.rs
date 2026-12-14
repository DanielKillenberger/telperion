//! A felled tree whose last year reaches the forest after the cut
//! (`update_packed_tree`): the fall is refitted to the tree that is drawn.
use telperion_core::math::Vec3;

use super::{camera, rendered, FRAME};
use crate::{
    forest::{
        felling::{shape::shape_of, tests::oak_at, Fall, FellCut, FellState},
        renderer::ForestRenderer,
        TreePlacement,
    },
    Gpu, SceneRow, STILL_FORMAT,
};

/// How far the falling tree's spheres press from its hinge.
fn pressed_to(forest: &ForestRenderer, pivot: Vec3) -> f64 {
    let far = |s: &crate::forest::felling::FellSphere| {
        let [x, y, z] = s.centre.map(f64::from);
        (Vec3::new(x, y, z) - pivot).length() + f64::from(s.radius)
    };
    forest
        .felling_contacts()
        .iter()
        .map(far)
        .fold(0.0, f64::max)
}

/// The page fells a tree drawn at one year whose worker stands at a later
/// one. That year arrives mid-fall: the log drawn, the spheres that press
/// and the angle it will lie at are the later tree's, and the fall goes on
/// from where it was.
#[test]
fn a_fall_takes_the_envelope_of_the_year_that_arrives_after_the_cut() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (family, shown) = oak_at(8.0);
    let (_, last) = oak_at(20.0);
    let (low, high) = (shown.bounds.max.y, last.bounds.max.y);
    assert!(high > 1.3 * low, "the years differ: {low} and {high} m");
    let pack = |mesh| ForestRenderer::pack_tree(mesh, &family, false).expect("packed");
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest
        .add_packed_tree(&pack(&shown), &family, TreePlacement::new(Vec3::ZERO, 0.7))
        .expect("placed");
    forest.set_scene(SceneRow::default());
    let view = camera(Vec3::new(4.0, 6.0, 30.0), Vec3::new(4.0, 4.0, 0.0));
    rendered(&mut forest, &view, (320, 180));

    let cut = FellCut {
        aim: [1.0, 0.0],
        ..FellCut::default()
    };
    forest.fell_tree(0, cut, view.position).expect("felled");
    for _ in 0..60 {
        forest.step_felling(FRAME);
    }
    let before = forest.felling_states()[0];
    let pivot = Vec3::new(0.0, before.cut_height_m, 0.0);
    let short = pressed_to(&forest, pivot);
    assert!(short < low + 1.0, "{short} m of a {low} m tree");

    forest
        .update_packed_tree(0, &pack(&last), None)
        .expect("its last year");
    let after = forest.felling_states()[0];
    let own = |s: &crate::forest::felling::TreeFell| {
        (s.state, s.tilt_rad, s.speed_rad_s, s.cut_height_m, s.aim)
    };
    assert_eq!(own(&after), own(&before), "the fall goes on as it was");
    let flat = |_: f64, _: f64| 0.0;
    let fitted = Fall::begin(
        shape_of(&forest.trees[0]),
        before.cut_height_m,
        before.aim,
        &flat,
    );
    assert_eq!(after.rest_tilt_rad, fitted.rest_tilt());
    assert_ne!(after.rest_tilt_rad, before.rest_tilt_rad);

    forest.step_felling(FRAME);
    let long = pressed_to(&forest, pivot);
    assert!(
        long > 0.85 * (high - before.cut_height_m),
        "{long} m of {high}"
    );
    let bounds = forest.trees[0].world_bounds;
    for sphere in forest.felling_contacts() {
        let [x, y, z] = sphere.centre.map(f64::from);
        let inside = (bounds.min.x..=bounds.max.x).contains(&x)
            && (bounds.min.y..=bounds.max.y).contains(&y)
            && (bounds.min.z..=bounds.max.z).contains(&z);
        assert!(inside, "{:?} outside {bounds:?}", sphere.centre);
    }
    while forest.fell_state(0) == FellState::Falling {
        forest.step_felling(FRAME);
    }
    let lying = forest.felling_states()[0];
    assert_eq!(lying.tilt_rad, fitted.rest_tilt());
    rendered(&mut forest, &view, (320, 180));
    println!(
        "felled at {low:.2} m, its last year {high:.2} m: pressed to {short:.2} then {long:.2} m, \
         lies at {:.1} deg ({:.1} for the year it was cut at)",
        lying.tilt_rad.to_degrees(),
        before.rest_tilt_rad.to_degrees()
    );
}
