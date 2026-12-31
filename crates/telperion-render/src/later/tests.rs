use crate::{headless, Place, SceneRow, View, STILL_FORMAT};
use std::collections::BTreeSet;
use telperion_core::presets;

fn made(renderer: &crate::Renderer) -> Vec<&'static str> {
    let made = renderer.gpu().made.lock().unwrap();
    made.iter().map(|program| program.0).collect()
}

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
        let mesh = telperion_core::mesh::drawn(&family).unwrap();
        for view in [View::Whole, View::Clay, View::Bare, View::Leaf] {
            let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
                return;
            };
            let mut renderer = crate::Renderer::new(gpu, STILL_FORMAT);
            renderer.set_view(view);
            let bounds = renderer.submit(&mesh).unwrap().bounds;
            renderer.set_family(&family);
            renderer.set_scene(gusty);
            // On a page a program made here would hold its thread while the
            // browser is still compiling the same one in the background.
            assert_eq!(
                made(&renderer),
                [""; 0],
                "{tree}, {view:?}: made by its upload"
            );
            let mut needed = BTreeSet::new();
            for scene in [SceneRow::default(), gusty] {
                renderer.set_scene(scene);
                renderer.set_wind_time(1.0);
                needed.extend(
                    renderer
                        .needs(Place::Solo, false)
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
        let mesh = telperion_core::mesh::drawn(&family).unwrap();
        let bounds = renderer.submit(&mesh).unwrap().bounds;
        renderer.set_family(&family);
        (renderer, bounds)
    });
    let [(mut first, bounds), (mut second, _)] = trees;
    assert_eq!(made(&first), [""; 0], "made by the uploads");
    let mut needs = first.needs(Place::First, false);
    needs.extend(second.needs(Place::Last, false));
    let needed: BTreeSet<_> = needs.iter().map(|need| need.program()).collect();
    let camera = crate::hero_pose(bounds, 1.0, 30.0);
    headless::render_pair(&mut first, &mut second, [9.0, 0.0], &camera, (64, 64)).unwrap();
    let made = gpu.made.lock().unwrap();
    assert_eq!(*made, needed);
}

/// Dew falls by the instant, so a frame is asked for its programs at the
/// time it will be drawn at.
#[test]
fn a_frame_needs_the_dew_that_falls_at_its_instant() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let family = presets::by_identity("telperion").unwrap();
    let mut renderer = crate::Renderer::new(gpu, STILL_FORMAT);
    let mesh = telperion_core::mesh::drawn(&family).unwrap();
    let bounds = renderer.submit(&mesh).unwrap().bounds;
    renderer.set_family(&family);
    let rows = &mut renderer.bloom.rows;
    (rows.period, rows.phase, rows.depth) = (8.0, 0.0, 1.0);
    let names = |renderer: &crate::Renderer| -> BTreeSet<_> {
        let needs = renderer.needs(Place::Solo, false);
        needs.iter().map(|need| need.program().0).collect()
    };
    renderer.set_time(4.0);
    assert!(!names(&renderer).contains("dew"), "none falls in the dark");
    renderer.set_time(0.0);
    let needed = names(&renderer);
    assert!(needed.contains("dew"));
    let camera = crate::hero_pose(bounds, 1.0, 30.0);
    headless::render(&mut renderer, &camera, 64, 64).unwrap();
    assert!(made(&renderer).iter().all(|name| needed.contains(name)));
}

#[test]
fn canvas_prepares_the_colour_program_before_drawing() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let renderer = crate::Renderer::new(gpu, STILL_FORMAT);
    for place in [Place::Solo, Place::First] {
        let needs = renderer.needs(place, true);
        let names: BTreeSet<_> = needs.iter().map(|need| need.program().0).collect();
        assert!(names.contains("hdr colour"), "{names:?}");
        assert!(!names.contains("hdr composite"));
    }
}
