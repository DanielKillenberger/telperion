//! The near trees' wood beside the standing groups' in a whole forest.
use super::*;
use crate::{
    forest::{
        curve_arena::standing::{apart, GROUPS, LEAST_TREES, NEAR_M},
        ForestRenderer,
    },
    STILL_FORMAT,
};

/// `LEAST_TREES` young birches.
fn birches(forest: &mut ForestRenderer) {
    let mut family = Preset::SilverBirch.parameters();
    family.age = 4.0;
    let birch = mesh::drawn(&family).expect("the birch grows");
    for i in 0..LEAST_TREES {
        let at = Vec3::new(
            (i % 16) as f64 * 5.0 - 40.0,
            0.0,
            -20.0 - (i / 16) as f64 * 5.0,
        );
        forest
            .add_tree(&birch, &family, TreePlacement::new(at, i as f64))
            .expect("a birch is added");
    }
    for tree in &mut forest.trees {
        tree.spawn_blend = 1.0;
    }
}

/// A clearing of `LEAST_TREES` young birches with an old oak in it, and an eye
/// by the oak's trunk.
fn clearing(gpu: Gpu) -> (ForestRenderer, Camera) {
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let grown = |preset: Preset, age| {
        let mut family = preset.parameters();
        family.age = age;
        (mesh::drawn(&family).expect("the tree grows"), family)
    };
    birches(&mut forest);
    let (oak, family) = grown(Preset::OregonWhiteOak, 60.0);
    forest
        .add_tree(&oak, &family, TreePlacement::default())
        .expect("the oak is added");
    for tree in &mut forest.trees {
        tree.spawn_blend = 1.0;
    }
    (
        forest,
        Camera {
            position: Vec3::new(0.0, 1.7, 2.0),
            target: Vec3::new(0.0, 1.7, -40.0),
            field_of_view: FIELD_OF_VIEW,
            near: 0.1,
            far: 500.0,
        },
    )
}

#[test]
fn a_forests_first_picture_holds_all_its_wood_and_later_ones_follow_the_eye() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (mut forest, mut camera) = clearing(gpu.clone());
    // None in full detail: which trees were would change with the oak there.
    forest.policy.max_heroes = 0;
    let size = (1280, 720);
    let frame = forest.frame("clearing", size);
    let wood = |forest: &mut ForestRenderer, camera: &Camera| {
        forest.draw(camera, size, frame.target());
        let drawn = forest.curve_arena.read_drawn_triangles_blocking(&gpu);
        let (triangles, cut_off) = drawn.expect("the wood is read");
        assert!(!cut_off, "wood is cut off in the picture");
        let standing = forest.curve_arena.standing.outputs();
        let slots = standing.flat_map(|out| &out.slots);
        (
            triangles,
            slots.map(|(s, _)| s.active_segments()).sum::<u32>(),
        )
    };
    let (first, standing) = wood(&mut forest, &camera);
    assert!(first > 0 && standing > 0);
    // The oak by the eye is made again for a step the others wait out.
    camera.position.z -= 0.4;
    let nearer = wood(&mut forest, &camera).0;
    assert!(nearer > first, "{nearer} triangles after {first}");

    // From 25 m the oak stands too, in a group of its own size.
    camera.position.z = 25.0;
    // Once every group has been made again for the eye there.
    let settled = |forest: &mut ForestRenderer| (0..GROUPS).map(|_| wood(forest, &camera).1).last();
    let stood = settled(&mut forest);
    let mut without = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    without.policy.max_heroes = 0;
    birches(&mut without);
    let birches = settled(&mut without);
    assert!(
        stood > birches,
        "{stood:?} segments stand, {birches:?} of birches"
    );

    forest.policy.forced = Some(ForestTier::Culled);
    assert_eq!(wood(&mut forest, &camera), (0, 0));
    forest.policy.forced = None;
    assert!(wood(&mut forest, &camera).1 > 0);
    forest.set_lod_frozen(true);
    assert_eq!(wood(&mut forest, &camera).1, 0);
}

#[test]
fn a_carved_trunk_is_whole_in_the_first_picture_of_a_forest() {
    use crate::carving::{TrunkCarving, CARVING_SIDE};
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
    birches(&mut forest);
    let mut family = Preset::SilverBirch.parameters();
    family.age = 15.0;
    let birch = mesh::drawn(&family).expect("the birch grows");
    forest
        .add_tree(&birch, &family, TreePlacement::default())
        .expect("the birch is added");
    forest.trees[LEAST_TREES].spawn_blend = 1.0;
    let carving = TrunkCarving {
        y_min: 0.3,
        y_max: 1.3,
        yaw_center: 0.0,
        half_angle: 0.6,
        relief_strength: 1.0,
        burn_strength: 1.0,
    };
    let picture = vec![200; (CARVING_SIDE * CARVING_SIDE * 4) as usize];
    forest
        .set_tree_trunk_carving(LEAST_TREES, &picture, carving)
        .expect("the birch is carved");
    // No near tree's own mesh: the base wood carries the carving.
    forest.policy.max_heroes = 0;

    // Before its crown, just so far that it stands.
    let edge = forest.trees[LEAST_TREES].world_bounds.max.z;
    let camera = Camera {
        position: Vec3::new(0.0, 1.7, edge + NEAR_M + 0.5),
        target: Vec3::new(0.0, 1.7, -40.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.1,
        far: 500.0,
    };
    assert!(apart(forest.trees[LEAST_TREES].world_bounds, &camera) > NEAR_M);
    let size = (2560, 1440);
    let frame = forest.frame("carved", size);
    forest.draw(&camera, size, frame.target());
    let drawn = forest.curve_arena.read_drawn_triangles_blocking(&gpu);
    let (triangles, cut_off) = drawn.expect("the wood is read");
    assert!(triangles > 25_000, "{triangles} triangles carry no carving");
    assert!(!cut_off, "the carved trunk is cut off");
}

/// After grouping the stand, turn from the empty sky behind the oak to its
/// bark and back. Read each first draw, before a second one can repair it.
#[test]
fn abrupt_turn_keeps_the_first_draw_whole() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let (mut forest, mut eye) = clearing(gpu.clone());
    forest.policy.max_heroes = 0;
    let size = (1280, 720);
    let frame = forest.frame("turn", size);
    let mut draws = Vec::new();
    for z in [40., -40., 40., -40.] {
        eye.target.z = z;
        forest.draw(&eye, size, frame.target());
        let (count, clipped) = forest
            .curve_arena
            .read_drawn_triangles_blocking(&gpu)
            .unwrap();
        assert!(!clipped, "a turn to {z} ran out of wood");
        draws.push(count);
    }
    assert!(draws[1] > draws[0]);
    assert_eq!(draws[..2], draws[2..]);
}

/// The eye turns from young birches to an old oak. One group is made again a
/// picture, so the others wait while the workspace grows for the oak's; the
/// picture that comes of it is a fresh forest's.
#[test]
fn groups_that_wait_while_the_workspace_grows_are_made_as_fresh_ones() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let size = (1280, 720);
    let mut family = Preset::OregonWhiteOak.parameters();
    family.age = 60.0;
    let oak = mesh::drawn(&family).expect("the oak grows");
    let planted = || {
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        forest.policy.max_heroes = 0;
        birches(&mut forest);
        let at = TreePlacement::new(Vec3::new(60.0, 0.0, 0.0), 0.0);
        forest
            .add_tree(&oak, &family, at)
            .expect("the oak is added");
        for tree in &mut forest.trees {
            tree.spawn_blend = 1.0;
        }
        forest
    };
    let mut forest = planted();
    let frame = forest.frame("turning", size);
    let draw = |forest: &mut ForestRenderer, degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let position = Vec3::new(0.0, 1.7, 10.0);
        let camera = Camera {
            position,
            target: position + Vec3::new(sin, 0.0, -cos) * 40.0,
            field_of_view: FIELD_OF_VIEW,
            near: 0.1,
            far: 500.0,
        };
        forest.draw(&camera, size, frame.target());
        let drawn = forest.curve_arena.read_drawn_triangles_blocking(&gpu);
        assert!(!drawn.expect("the wood is read").1, "wood is cut off");
        assert_eq!(forest.frame_error(), None);
    };
    draw(&mut forest, 0.0);
    let before = forest.curve_arena.workspace_bytes();
    (1..=70).for_each(|degrees| draw(&mut forest, f64::from(degrees)));
    assert!(forest.curve_arena.workspace_bytes() > before);

    let settled = |forest: &mut ForestRenderer| {
        (0..GROUPS).for_each(|_| draw(forest, 70.0));
        let still = crate::headless::readback(&gpu, &frame, size.0, size.1, Default::default());
        still.expect("the picture is read").rgba
    };
    let turned = settled(&mut forest);
    assert!(turned == settled(&mut planted()));
}
