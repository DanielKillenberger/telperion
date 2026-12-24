use crate::{headless, Place, SceneRow, View, STILL_FORMAT};
use std::collections::BTreeSet;
use telperion_core::presets;

/// A page draws a frame once every program in `Renderer::needs` is there. One
/// missing from that list would be compiled in the middle of the frame, on the
/// page's own thread; one too many keeps a frame waiting for nothing.
#[test]
fn a_frame_makes_the_programs_it_needs_and_no_other() {
    let gusty = SceneRow {
        wind_strength: 0.6,
        ..Default::default()
    };
    for (_, tree, ..) in presets::CATALOGUE {
        let family = presets::by_identity(tree).unwrap();
        let mesh = telperion_core::mesh::build(&family).unwrap();
        for view in [View::Whole, View::Clay, View::Bare, View::Leaf] {
            let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
                return;
            };
            let mut renderer = crate::Renderer::new(gpu, STILL_FORMAT);
            renderer.set_view(view);
            let bounds = renderer.submit(&mesh).unwrap().bounds;
            renderer.set_family(&family);
            let mut needed = BTreeSet::new();
            for scene in [SceneRow::default(), gusty] {
                renderer.set_scene(scene);
                renderer.set_wind_time(1.0);
                needed.extend(
                    renderer
                        .needs(Place::Solo)
                        .iter()
                        .map(|need| need.program()),
                );
                let camera = crate::hero_pose(bounds, 1.0, 30.0);
                headless::render(&mut renderer, &camera, 64, 64).unwrap();
            }
            let made = renderer.gpu().made.lock().unwrap().clone();
            let names = |of: &BTreeSet<_>, but: &BTreeSet<(&'static str, usize)>| {
                of.difference(but).map(|p| p.0).collect::<Vec<_>>()
            };
            let (unasked, idle) = (names(&made, &needed), names(&needed, &made));
            assert!(
                unasked.is_empty() && idle.is_empty(),
                "{tree}, {view:?}: made unasked {unasked:?}, asked for nothing {idle:?}"
            );
        }
    }
}

/// Two trees on one canvas light each other and skip what a frame of one
/// does alone.
#[test]
fn a_pair_makes_the_programs_its_trees_need() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let trees = ["yoshino-cherry", "norway-spruce"].map(|tree| {
        let family = presets::by_identity(tree).unwrap();
        let mut renderer = crate::Renderer::new(gpu.clone(), STILL_FORMAT);
        let mesh = telperion_core::mesh::build(&family).unwrap();
        let bounds = renderer.submit(&mesh).unwrap().bounds;
        renderer.set_family(&family);
        (renderer, bounds)
    });
    let [(mut first, bounds), (mut second, _)] = trees;
    let mut needs = first.needs(Place::First);
    needs.extend(second.needs(Place::Last));
    let needed: BTreeSet<_> = needs.iter().map(|need| need.program()).collect();
    let camera = crate::hero_pose(bounds, 1.0, 30.0);
    headless::render_pair(&mut first, &mut second, [9.0, 0.0], &camera, (64, 64)).unwrap();
    let made = gpu.made.lock().unwrap();
    assert_eq!(*made, needed);
}
