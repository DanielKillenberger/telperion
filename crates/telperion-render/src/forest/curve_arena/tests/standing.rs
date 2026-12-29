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
