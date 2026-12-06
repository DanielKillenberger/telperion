//! A still that imitates a photograph: an authored shot poses the same tree,
//! and the room keeps its floor and leaves its figure out. The fixed views are
//! not touched by either flag being off.
mod common;
use telperion_core::mesh;
use telperion_render::{
    figure_counts, hero_pose, render, shot_pose, Renderer, Shot, View, GROUND_REACH, STILL_FORMAT,
};

#[test]
fn a_shot_poses_the_frame_and_the_figure_leaves_when_asked() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = common::ordinary();
    family.skeleton.growth.max_nodes = Some(400);
    let tree = mesh::build(&family).unwrap();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_material(family.material);
    renderer.set_view(View::Bare);
    let bounds = renderer.bounds().unwrap();
    let (width, height) = (160u32, 200u32);
    let aspect = f64::from(width) / f64::from(height);

    let hero = render(
        &mut renderer,
        &hero_pose(bounds, aspect, GROUND_REACH),
        width,
        height,
    )
    .unwrap();
    let hero_wood = {
        let c = renderer.curve_report().unwrap();
        c.tube_triangles + c.ribbon_triangles
    };
    let shot = Shot {
        azimuth: 200.0,
        elevation: -5.0,
        fill: 0.95,
        ..Default::default()
    };
    let shot_cam = shot_pose(bounds, aspect, GROUND_REACH, &shot);
    // Warm the dynamic wood curve budget at the closer shot pose (fn-258) so
    // `posed` and `unfurnished` compare the exact same wood tessellation.
    let _ = render(&mut renderer, &shot_cam, width, height).unwrap();
    let posed = render(&mut renderer, &shot_cam, width, height).unwrap();
    assert!(posed.stats.triangles > 0, "the shot drew nothing");
    assert_ne!(
        hero.rgba, posed.rgba,
        "a different shot is a different picture"
    );
    // The wood is surfaced for each view at its own error (fn-208), so its
    // triangles move with the pose; the room's and the leaves' do not.
    let wood = |r: &Renderer| {
        let c = r.curve_report().unwrap();
        c.tube_triangles + c.ribbon_triangles
    };
    let posed_wood = wood(&renderer);
    assert_eq!(
        hero.stats.triangles - hero_wood,
        posed.stats.triangles - posed_wood,
        "the pose changes no geometry"
    );

    renderer.set_figure(false);
    let unfurnished = render(
        &mut renderer,
        &shot_pose(bounds, aspect, GROUND_REACH, &shot),
        width,
        height,
    )
    .unwrap();
    assert_eq!(
        posed.stats.triangles - unfurnished.stats.triangles,
        figure_counts().1,
        "leaving the figure out removes exactly the figure"
    );
    assert_eq!(
        posed.stats.draw_calls, unfurnished.stats.draw_calls,
        "the floor still draws"
    );

    renderer.set_figure(true);
    let again = render(
        &mut renderer,
        &hero_pose(bounds, aspect, GROUND_REACH),
        width,
        height,
    )
    .unwrap();
    assert_eq!(
        hero.rgba, again.rgba,
        "the fixed view is byte-identical after a shot"
    );
}
