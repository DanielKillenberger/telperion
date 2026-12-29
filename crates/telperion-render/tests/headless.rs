//! The proof the whole path holds on real hardware: a tree from the core, up
//! through its curve, surfaced on the device and out as pixels. Skips with a
//! reason where there is no GPU to ask; it never fails for lack of one.
use telperion_core::mesh;
use telperion_render::{
    hero_pose, pair_offset, pair_pose, render, render_pair, CurveReport, Frame, Gpu, Placement,
    Renderer, Still, View, GROUND_REACH, STILL_FORMAT,
};

use crate::common;
use common::gpu;

/// Every device test here skips where no card answers, and so passes. The gate
/// runs this one before them, to know that they will draw.
#[test]
#[ignore = "release check: a graphics card; scripts/gate.py asks it before the tests that draw"]
fn a_graphics_card_answers() {
    pollster::block_on(Gpu::request(None)).expect("a graphics card");
}

#[test]
fn a_tree_reaches_the_pixels() {
    let Some(gpu) = gpu() else { return };
    let tree = mesh::drawn(&common::ordinary()).expect("the core built");
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).expect("the tree fits the device");

    // The renderer no longer builds a CPU wood surface to count (fn-351):
    // the wood it holds is the curve, checked uploaded below.
    assert!(
        renderer.curve_bytes().is_some_and(|b| b > 0),
        "the curve was not uploaded"
    );

    let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);
    let still = render(&mut renderer, &camera, 256, 256).expect("the frame was drawn");
    assert_eq!(still.rgba.len(), 256 * 256 * 4);
    assert!(
        still.has_subject(),
        "the still is one flat colour: nothing was drawn"
    );
    let report = renderer.curve_report().expect("the wood was surfaced");
    assert!(report.tube_triangles > 0, "no wood was surfaced");
    assert_eq!(report.overrun, 0);
}

#[test]
fn a_still_after_moving_into_the_crown_keeps_the_supporting_twig() {
    use telperion_core::{math::Vec3, presets::Preset};
    use telperion_render::Camera;
    let Some(gpu) = gpu() else { return };
    let mut family = Preset::from_id("oregon-white-oak").unwrap().parameters();
    family.skeleton.seed = 42;
    family.age = 40.;
    let tree = mesh::drawn(&family).unwrap();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_family(&family);
    let hero = hero_pose(tree.bounds, 16. / 9., GROUND_REACH);
    render(&mut renderer, &hero, 1280, 720).unwrap();
    // The twig that reaches furthest out, from 42 cm inside of its tip.
    let ends = tree.curve.runs.iter().filter(|run| !run.root);
    let tips = ends.map(|run| tree.curve.points[(run.first + run.count - 1) as usize].centre);
    let tip = tips.max_by(|a, b| a.x.total_cmp(&b.x)).unwrap();
    let close = Camera {
        position: tip - Vec3::new(0.234, 0.21, 0.279),
        target: tip,
        field_of_view: 2. * (22_f64.to_radians().tan() * 9. / 16.).atan().to_degrees(),
        near: 0.001,
        far: 500.,
    };
    render(&mut renderer, &close, 1280, 720).unwrap();
    let report = renderer.curve_report().unwrap();
    assert_eq!(report.overrun, 0, "{report:?}");
    assert!(report.tube_triangles > 0);
}

/// How many times as coarse as asked a still's wood is, and whether it lacks
/// any.
fn coarseness(report: Option<CurveReport>) -> (f64, u32) {
    let wood = report.expect("the wood was surfaced");
    (wood.scale, wood.overrun)
}

/// A renderer learns from each picture how much room its wood needs. One
/// after a picture that needed less is drawn again until it has it, and not
/// handed over coarser.
#[test]
fn a_still_after_a_smaller_one_has_its_wood_as_fine() {
    let Some(gpu) = gpu() else { return };
    let tree = mesh::drawn(&common::ordinary()).unwrap();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_view(View::Bare);
    let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);
    let mut still = |size| render(&mut renderer, &camera, size, size).unwrap();
    still(64);
    let first = still(512);
    let settled = still(512);
    assert_eq!(first.stats.triangles, settled.stats.triangles);
    // A card may draw one view twice and a few dozen pixels otherwise.
    let pixels = |still: &Still| still.rgba.as_chunks::<4>().0.to_vec();
    let each = pixels(&first).into_iter().zip(pixels(&settled));
    let off = each.filter(|(a, b)| a != b).count();
    assert!(
        off < 512 * 512 / 1000,
        "{off} pixels are not the settled ones"
    );
}

/// As one tree's still, so that of two.
#[test]
fn a_paired_still_after_a_smaller_one_has_its_wood_as_fine() {
    let Some(gpu) = gpu() else { return };
    let tree = mesh::drawn(&common::ordinary()).unwrap();
    let mut pair = [
        Renderer::new(gpu.clone(), STILL_FORMAT),
        Renderer::new(gpu, STILL_FORMAT),
    ];
    for renderer in &mut pair {
        renderer.submit(&tree).unwrap();
    }
    let beside = pair_offset(tree.bounds, tree.bounds);
    let camera = pair_pose(tree.bounds, tree.bounds, beside, 1.0);
    let [first, second] = &mut pair;
    for size in [64, 512] {
        let offset = [beside.x, beside.z];
        render_pair(first, second, offset, &camera, (size, size)).unwrap();
        for tree in [&*first, &*second] {
            assert_eq!(coarseness(tree.curve_report()), (1.0, 0), "at {size}");
        }
    }
}

/// A live frame's reading of the shadow's wood is still on its way when a
/// still asks for more of it: the shadow map is drawn again for the still, and
/// not kept coarse from its first draw.
#[test]
fn a_still_after_a_live_frame_has_its_shadow_as_fine() {
    let Some(gpu) = gpu() else { return };
    let tree = mesh::drawn(&common::ordinary()).unwrap();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_figure(true);
    let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);
    let frame = Frame::new(&renderer, "live", (512, 512));
    // A person far off spreads the map wide, and the tree in it asks little.
    renderer.place_figure(Placement::at(90.0, 300.0, 0.0));
    render(&mut renderer, &camera, 512, 512).unwrap();
    let far = renderer.curve_sun_report().unwrap();
    renderer.place_figure(Placement::at(90.0, 301.0, 0.0));
    renderer.draw(&camera, (512, 512), frame.target());
    renderer.set_figure(false);
    render(&mut renderer, &camera, 512, 512).unwrap();
    let near = renderer.curve_sun_report();
    assert!(near.unwrap().demand[0] > 2 * far.demand[0]);
    assert_eq!(coarseness(near), (1.0, 0));
}
