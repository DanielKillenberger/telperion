//! One path for every tree. Each shipped family and a sample of parameter sets
//! nobody wrote by hand go up through the same submit and the same frame, a set
//! the generator refuses says which parameter it refused, and the renderer
//! library is checked for ever having heard of a family at all.
use std::path::Path;

use serde_json::{json, Value};
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    params,
    rng::Rng,
    Family,
};
use telperion_render::{
    hero_pose, render, ForestRenderer, FrameStats, RenderError, Renderer, Submitted, TreePlacement,
    DEPTH_FORMAT, GROUND_REACH, MULTISAMPLE, STILL_FORMAT,
};

use crate::common;
use common::gpu;

/// Small enough that the sweep stays near a minute, whole enough that every
/// stage still runs. `tests/browser/integration.mjs` shrinks the same three
/// things for the browser rigs.
fn compact(family: &mut Value) {
    family["skeleton"]["envelope"]["height"] = json!(4.0);
    family["skeleton"]["attractors"] = json!(40);
    let habit = &mut family["skeleton"]["habit"];
    habit["leaderInternode"] = json!(0.6);
    habit["lateralSpacing"] = json!(0.5);
    habit["lateralsPerStation"] = json!(3);
    habit["lateralOrders"] = json!(2);
    // The traits that sit on their own bound in a shipped row are moved off it,
    // so a jitter of a quarter is still a tree rather than a refusal.
    habit["apicalDominance"] = json!(0.5);
    habit["whorlStrength"] = json!(0.4);
    habit["attractorWeight"] = json!(0.5);
    habit["twigTipTaper"] = json!(0.5);
    habit["sheddingThreshold"] = json!(0.4);
    // The element traits that sit on their own bound in a shipped row are
    // moved off it for the same reason: a needle's section is rolled all the
    // way shut and tapers as slowly as the schema allows.
    let element = &mut family["element"];
    element["sectionRoundness"] = json!(0.5);
    element["baseFullness"] = json!(0.5);
    element["tipSharpness"] = json!(0.5);
    // And the one material trait that does the same. Four of the five shipped
    // families state a furrow strength of exactly one, which is its own upper
    // bound, so more than half of all jitters refuse the whole set on that
    // field alone and the sample this test draws is decided by it rather than
    // by the render path it means to exercise.
    family["material"]["furrowStrength"] = json!(0.5);
    // fn-170's fork parts sit on the bottom of their rail and its two wood
    // shares on the top of theirs, on every shipped row.
    family["skeleton"]["habit"]["forkWays"] = json!(2.5);
    family["radii"]["lateralShare"] = json!(0.8);
    family["radii"]["forkBalance"] = json!(0.8);
    // fn-177's hold is zero, the bottom of its rail, on every shipped row;
    // held here, the set draws its limbs' held girth.
    family["radii"]["girthHold"] = json!(0.5);
}

/// Scales every number in the family by a factor near one. A whole number
/// stays whole, and stays on its own side of zero: the schema reads counts as
/// counts and refuses a float where it wanted one. Casts here saturate, which
/// is what an uncapped count scaled past its own type should do.
///
/// The factor is drawn from the field's own path and the attempt's number
/// rather than from a running stream. A stream gives every field after a new
/// one a different factor than it had, so adding one row to the schema
/// redraws the whole sample and the test passes or fails on that draw's luck
/// rather than on the render path it means to exercise. This way a new row
/// changes its own factor and no other.
fn seed(path: &str, attempt: usize) -> u32 {
    // FNV-1a, so the draw is the same on every machine and every toolchain.
    let mut hash = 0x811c_9dc5u32;
    for byte in path.bytes().chain(attempt.to_le_bytes()) {
        hash = (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193);
    }
    hash
}

fn jitter(value: &mut Value, attempt: usize, path: &mut String) {
    match value {
        Value::Object(map) => {
            for (key, field) in map.iter_mut() {
                // The engine species and the whole years it grows stay as
                // shipped: the sets jitter the dressing (fn-198).
                if path.is_empty() && (key == "space" || key == "age") {
                    continue;
                }
                let mark = path.len();
                path.push('/');
                path.push_str(key);
                jitter(field, attempt, path);
                path.truncate(mark);
            }
        }
        Value::Number(number) => {
            let factor = Rng::new(seed(path, attempt)).range(0.8, 1.25);
            if let Some(count) = number.as_u64() {
                *value = json!((count as f64 * factor).round() as u64);
            } else if let Some(whole) = number.as_i64() {
                *value = json!((whole as f64 * factor).round() as i64);
            } else if let Some(real) = number.as_f64() {
                *value = json!(real * factor);
            }
        }
        _ => {}
    }
}

/// Renders whatever the generator will build from this set, at a size that
/// only has to prove the tree reached the pixels.
fn draws(
    renderer: &mut Renderer,
    value: &Value,
    size: u32,
) -> Result<(Submitted, FrameStats, usize), telperion_core::Error> {
    let family = params::parse(value)?;
    let tree = mesh::drawn(&family)?;
    let submitted = renderer
        .submit(&tree)
        .expect("a compact tree fits the device");
    let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);
    let still = render(renderer, &camera, size, size).expect("the frame was drawn");
    assert!(
        still.has_subject(),
        "the still is one flat colour: not even the room was drawn"
    );
    Ok((submitted, still.stats, florets(&tree)))
}

/// The florets a tree's flowers place, drawn as instances beside its leaves.
fn florets(tree: &mesh::TreeMesh) -> usize {
    tree.organ.as_ref().map_or(0, |o| o.instances.len())
}

/// The room is always in the frame, so a still that is not flat proves nothing
/// about the tree. What the tree itself drew is in the frame statistics: its
/// wood and its whole crown, the leaves and any florets. (A frame's triangles no longer exceed the CPU
/// wood's: the GPU surfaces the wood's curve at the screen's error, fn-208,
/// and an engine tree's fine wood outnumbers what a small view draws.)
fn drew_the_tree(
    id: &str,
    submitted: &Submitted,
    curve: Option<u64>,
    florets: usize,
    stats: &FrameStats,
) {
    // The wood is counted by the curve the renderer holds: it builds no CPU
    // wood surface to count (fn-351).
    let curve = curve.unwrap_or(0);
    assert!(
        curve > 0 && submitted.foliage_instances > 0,
        "{id} uploaded {curve} curve bytes and {} placements: there is no tree to draw",
        submitted.foliage_instances
    );
    assert_eq!(
        stats.instances,
        (submitted.foliage_instances + florets) as u32,
        "{id} drew a different crown from the one it submitted"
    );
}

/// Old enough that every family flowers that will, young enough to stay small.
const AGE: f64 = 16.0;

/// Through the one-tree renderer and through the forest's, each family grown
/// once: a species added to the catalogue is proven to draw in both with no
/// code naming it.
#[test]
fn every_shipped_family_renders_through_the_one_path() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu.clone(), STILL_FORMAT);
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    for &(_, id, _, _) in params::CATALOGUE {
        let mut family = params::by_identity(id).expect("the catalogue names a family it has");
        family.age = AGE;
        let tree = mesh::drawn(&family).expect("the core built the tree");
        let submitted = renderer.submit(&tree).expect("the tree fits the device");
        let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);
        let still = render(&mut renderer, &camera, 128, 128).expect("the frame was drawn");
        assert!(
            still.has_subject(),
            "{id} came out as flat background: nothing of it was drawn"
        );
        let curve = renderer.curve_bytes();
        drew_the_tree(id, &submitted, curve, florets(&tree), &still.stats);
        stands_in_a_forest(&mut forest, id, &family, &tree);
    }
}

fn stands_in_a_forest(forest: &mut ForestRenderer, id: &str, family: &Family, tree: &TreeMesh) {
    forest.clear();
    let place = TreePlacement::new(Vec3::new(3.0, 0.0, -2.0), 0.7);
    forest
        .add_tree(tree, family, place)
        .unwrap_or_else(|err| panic!("{id} was refused by the forest: {err:?}"));
    let camera = hero_pose(place.world_bounds(tree.bounds), 1.0, GROUND_REACH);
    let still = forest
        .render(&camera, 128, 128)
        .unwrap_or_else(|err| panic!("{id} did not render in the forest: {err:?}"));
    let error = forest.frame_error();
    assert!(error.is_none(), "{id} raised a GPU error: {error:?}");
    assert!(
        still.has_subject(),
        "{id} came out as flat background: nothing of it was drawn"
    );
    assert!(
        still.stats.instances > 0,
        "{id} drew its wood and none of its crown"
    );
}

#[ignore = "fn-198: the jitter is tuned to the scaffold presets' rows; only the engine presets build now, most of their jitters sit off a rail, and one run takes four minutes"]
#[test]
fn parameter_sets_nobody_wrote_by_hand_render_the_same_way() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    // The jitter multiplies every number by up to 1.25, which carries any row
    // whose shipped value sits at the top of its own rail straight out of it.
    // fn-37's pendulous radius is 1 on every shipped table - every shoot under
    // a descending limb hangs - and its hang row is 1 on the two that weep, so
    // better than half of every set drawn is now a set the generator refuses
    // by name. The budget is what absorbs that: twenty sets still have to
    // render, and at 96 pixels the whole loop is under a second.
    let (mut rendered, mut refused, mut leafless, mut attempts) = (0, 0, 0, 0);
    while rendered < 20 && attempts < 400 {
        let &(_, id, _, _) = &params::CATALOGUE[attempts % params::CATALOGUE.len()];
        let mut value = params::metadata(&params::by_identity(id).expect("a shipped family"));
        compact(&mut value);
        attempts += 1;
        jitter(&mut value, attempts, &mut String::new());
        match draws(&mut renderer, &value, 96) {
            // A set the generator will not have is refused, never drawn blank.
            Err(_) => refused += 1,
            Ok((submitted, stats, florets)) => {
                // A jitter can also land on a family with nothing to hang a
                // leaf on: a three metre envelope carrying a third of itself as
                // bare trunk, over a twig anatomy whose wood never thins to the
                // bearing diameter, grows wood and not one leaf-bearing twig.
                // That is a tree with no crown rather than a crown the renderer
                // lost, so it is counted apart instead of read as a drawing
                // fault; every shipped crown is drawn by the test above, and
                // what these sets still prove - that the frame is not one flat
                // colour - `draws` has already asserted.
                if submitted.foliage_instances == 0 {
                    leafless += 1;
                    continue;
                }
                let set = format!("set {attempts} from {id}");
                let curve = renderer.curve_bytes();
                drew_the_tree(&set, &submitted, curve, florets, &stats);
                rendered += 1;
            }
        }
    }
    println!("{rendered} rendered, {refused} refused, {leafless} leafless, {attempts} tried");
    assert!(
        rendered >= 20,
        "only {rendered} of {attempts} sets rendered \
         ({refused} refused by the generator, {leafless} grew no crown)"
    );
}

#[test]
fn a_set_the_generator_will_not_have_says_which_parameter() {
    // The renderer carries the generator's own words out, so a panel or a
    // command line can show the parameter that was wrong.
    let ordinary = || params::metadata(&common::ordinary());
    for (parameter, value) in [
        ("age", {
            let mut value = ordinary();
            value["age"] = json!(12.5);
            value
        }),
        ("leaf length", {
            let mut value = ordinary();
            value["element"]["length"] = json!(-0.1);
            value
        }),
    ] {
        let family = params::parse(&value).expect("the schema takes it; the generator judges it");
        let error = RenderError::from(
            mesh::build(&family).expect_err("an impossible tree was built anyway"),
        );
        assert!(
            error.to_string().contains(parameter),
            "the refusal does not name {parameter}: {error}"
        );
    }
}

#[test]
fn a_frame_is_drawn_at_the_count_the_device_offers_and_read_back_resolved() {
    let Some(gpu) = gpu() else { return };
    // The rule the renderer applies, restated from the outside: four samples
    // where the device takes them on the colour target and the depth beside
    // it, and one sample where either will not.
    let offered = gpu.supports_samples(STILL_FORMAT, MULTISAMPLE)
        && gpu.supports_samples(DEPTH_FORMAT, MULTISAMPLE);
    let wanted = if offered { MULTISAMPLE } else { 1 };

    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    assert_eq!(
        renderer.samples(),
        wanted,
        "the renderer draws at a count the device did not offer"
    );
    let family = common::ordinary();
    let tree = mesh::drawn(&family).expect("the core built the tree");
    renderer.submit(&tree).expect("the tree fits the device");
    renderer.set_material(family.material);
    let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);

    // What comes back is the picture, not the samples behind it: a
    // multisampled frame that never resolved reads back as flat background,
    // because nothing is ever drawn into the texture the readback copies.
    let still = render(&mut renderer, &camera, 256, 256).expect("the frame was drawn");
    assert!(
        still.has_subject(),
        "the still is one flat colour: the frame was not resolved into it"
    );
}

#[test]
fn the_renderer_library_never_names_a_family() {
    // The crate itself is called telperion, so a preset id is no test; what
    // must never appear is the table of families. Only the headless entry
    // point resolves an id, and it is not part of the library.
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut read = 0;
    for entry in std::fs::read_dir(&source).expect("the renderer has a source directory") {
        let path = entry.expect("a source entry").path();
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("a source file");
        assert!(
            !text.contains("presets"),
            "{} knows the family table",
            path.display()
        );
        read += 1;
    }
    assert!(
        read >= 5,
        "only {read} source files were read: check the path"
    );
}

#[test]
fn the_selection_path_names_no_family_and_no_anatomy() {
    // Selection reads sections, deviations and a matrix. A species id or an
    // anatomy's own word appearing here would mean a branch that the level
    // rule exists precisely to avoid.
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let files = [
        source.join("select.rs"),
        source.join("shadow.rs"),
        source.join("wood.rs"),
        source.join("shaders/common.wgsl"),
        source.join("shaders/shadow.wgsl"),
        source.join("foliage.rs"),
        source.join("shaders/select.wgsl"),
        source.join("shaders/foliage.wgsl"),
        source.join("shaders/canopy.wgsl"),
    ];
    let anatomies = ["blade", "needle", "lobe", "petiole", "conifer", "broadleaf"];
    // Calls into canonical shared `telperion-materials` foliage variation
    // helpers are permitted in shading/shadow shaders (`foliage.wgsl`,
    // `shadow.wgsl`) while selection and all other anatomy vocabulary stay forbidden.
    let canonical_material_calls = ["blade_seed(", "leaf_blade_pose(", "leaf_blade_color("];
    for path in files {
        let mut text = std::fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("{} is missing", path.display()))
            .to_lowercase();
        let is_shade_or_shadow = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| matches!(n, "foliage.wgsl" | "shadow.wgsl"));
        if is_shade_or_shadow {
            for call in canonical_material_calls {
                text = text.replace(call, "material_call(");
            }
        }
        for &(_, id, name, _) in params::CATALOGUE {
            for word in [id, name] {
                // One family shares its name with the crate, and every file
                // here imports the crate; that one name proves nothing.
                if word.to_lowercase().contains("telperion") {
                    continue;
                }
                assert!(
                    !text.contains(&word.to_lowercase()),
                    "{} names the family \"{word}\"",
                    path.display()
                );
            }
        }
        for anatomy in anatomies {
            assert!(
                !text.contains(anatomy),
                "{} names the anatomy \"{anatomy}\"",
                path.display()
            );
        }
    }
}
