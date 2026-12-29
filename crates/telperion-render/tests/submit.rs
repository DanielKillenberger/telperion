//! The submission contract. What the renderer reports is what the core built,
//! a tree the device cannot hold is refused by name rather than truncated, and
//! each view draws what its name promises.
use telperion_core::pipeline::executor;
use telperion_core::{
    foliage::{Element, ElementParams, Instances, Level as Section, Reference},
    math::Vec3,
    mesh::{self, Foliage, TreeMesh},
    params,
    surface::{Bounds, Curve, CurvePoint, CurveRun},
};
use telperion_render::{
    fits, hero_pose, render, Level, Region, Renderer, View, GROUND_REACH, MAX_LEVELS, STILL_FORMAT,
};

/// `count` leaves at the origin, which is all a fit or a byte-count check
/// reads of them.
fn leaves(count: usize) -> Instances {
    let mut out = Instances::new(Reference::default());
    for _ in 0..count {
        out.push(&[0.0; 16]);
    }
    out
}

use crate::common;
use common::gpu;

/// `runs` straight runs of `points` rings each, side by side: a curve of a
/// chosen number of points and clusters.
fn wood(runs: u32, points: u32) -> Curve {
    let mut all = Vec::new();
    let mut table = Vec::new();
    for r in 0..runs {
        table.push(CurveRun {
            first: r * points,
            count: points,
            trunk: r == 0,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            root: false,
            parent: u32::MAX,
            section: None,
            largest_radius: 0.1,
        });
        for k in 0..points {
            all.push(CurvePoint {
                centre: Vec3::new(f64::from(r), f64::from(k), 0.0),
                radius: 0.1,
                along: f64::from(k),
                normal: Vec3::new(1.0, 0.0, 0.0),
                binormal: Vec3::new(0.0, 0.0, -1.0),
                sky_visibility: 1.0,
            });
        }
    }
    Curve::of_runs(all, table)
}

/// A mesh with no geometry to speak of, so a test can make one buffer of it
/// large and leave the others out of the way.
fn small() -> TreeMesh {
    TreeMesh {
        wood: None,
        curve: wood(1, 2),
        foliage: Foliage {
            element: Element::default(),
            instances: leaves(2),
        },
        organ: None,
        thorns: None,
        bounds: Bounds {
            min: Vec3::ZERO,
            max: Vec3::Y,
        },
        motion: Default::default(),
    }
}

/// A mesh with no wood at all and an element carrying this many levels over
/// this many indices: what the selection buffers are sized from, and nothing
/// else in the way of judging them.
fn crown(levels: usize, indices: usize, instances: usize) -> TreeMesh {
    let mut mesh = small();
    mesh.curve = Curve::default();
    mesh.foliage.element = Element {
        level_indices: vec![0; indices],
        levels: (0..levels)
            .map(|n| Section {
                indices: 0..3,
                deviation: 1.0 / (n + 1) as f64,
            })
            .collect(),
        ..Element::default()
    };
    mesh.foliage.instances = leaves(instances);
    mesh
}

fn limit(bytes: u64) -> wgpu::Limits {
    wgpu::Limits {
        max_buffer_size: bytes,
        max_storage_buffer_binding_size: bytes,
        ..Default::default()
    }
}

#[test]
fn a_tree_is_judged_on_the_allocation_it_needs_not_the_bytes_it_holds() {
    // No wood, so the placements are the first buffer the limit meets.
    let mut mesh = small();
    mesh.curve = Curve::default();
    fits(&limit(4_096), &mesh).expect("a mesh of a few hundred bytes fits four kilobytes");

    // The placements are taken with headroom, and the headroom is what the
    // device has to grant: a payload that exactly fills the limit does not fit.
    let payload = (mesh.foliage_instances() * size_of::<telperion_core::foliage::Leaf>()) as u64;
    assert!(
        Region::capacity_for(payload) > payload,
        "no headroom to judge"
    );
    let error = fits(&limit(payload), &mesh)
        .expect_err("a payload that fills the limit leaves nothing for its headroom");
    assert!(error.to_string().contains("foliage instances"), "{error}");
}

#[test]
fn every_buffer_that_will_not_fit_is_refused_by_name_and_by_size() {
    let granted = 4_096;
    // The points are bound in two slices, the clusters in one (fn-208).
    let cases: [(&str, u64, TreeMesh); 3] = [
        ("wood points", 2 * granted, {
            let mut mesh = small();
            mesh.curve = wood(1, 300);
            mesh
        }),
        ("wood clusters", granted, {
            let mut mesh = small();
            mesh.curve = wood(65, 2);
            mesh
        }),
        ("foliage instances", granted, {
            let mut mesh = small();
            // Twelve bytes a leaf, so it takes a third as many leaves to
            // outgrow the grant as it did at sixty-four - which is the whole
            // point of the change, and why this count is derived from the
            // stored width rather than written out.
            mesh.foliage.instances =
                leaves(granted as usize / size_of::<telperion_core::foliage::Leaf>() + 1);
            mesh
        }),
    ];
    for (buffer, limit_named, mesh) in cases {
        let message = fits(&limit(granted), &mesh)
            .expect_err("a buffer over the limit went through")
            .to_string();
        assert!(
            message.contains(buffer),
            "the buffer is not named: {message}"
        );
        assert!(
            message.contains(&limit_named.to_string()),
            "the limit is not in the message: {message}"
        );
        let wanted = message
            .split_whitespace()
            .find_map(|word| word.parse::<u64>().ok())
            .expect("the message carries the size that was wanted");
        assert!(
            wanted > limit_named,
            "the size named is not the one that overflowed: {message}"
        );
    }
}

#[test]
fn every_buffer_selection_needs_is_judged_and_named_before_the_upload() {
    // Each case is the smallest limit that leaves the buffer under test the
    // first one that will not fit, so the name in the message is that
    // buffer's and no earlier one's.
    let cases: [(&str, u64, TreeMesh); 5] = [
        ("foliage level indices", 4_096, crown(3, 2_000, 1)),
        // The lists are one, aligned up to a bindable offset, so a crown of
        // one leaf costs one alignment however many levels it has.
        ("foliage level lists", 300, crown(1, 10, 1)),
        ("foliage level counters", 50, crown(MAX_LEVELS, 4, 0)),
        ("foliage indirect arguments", 100, crown(MAX_LEVELS, 4, 0)),
        // Each level's start word sits at its own bindable offset.
        ("foliage level starts", 800, crown(3, 10, 1)),
    ];
    for (buffer, granted, mesh) in cases {
        let message = fits(&limit(granted), &mesh)
            .expect_err("a selection buffer over the limit went through")
            .to_string();
        assert!(
            message.contains(buffer),
            "{buffer} is not the buffer named: {message}"
        );
    }
    // The same crowns fit a device that grants enough for them.
    for mesh in [crown(3, 2_000, 1), crown(MAX_LEVELS, 4, 0)] {
        fits(&limit(1 << 20), &mesh).expect("a kilobyte-sized crown does not fit a megabyte");
    }
}

#[test]
fn a_ladder_longer_than_selection_can_tally_is_refused_by_its_length() {
    let mesh = crown(MAX_LEVELS + 1, 10, 1);
    let message = fits(&limit(1 << 20), &mesh)
        .expect_err("a ladder past the tally went through")
        .to_string();
    assert!(
        message.contains(&(MAX_LEVELS + 1).to_string())
            && message.contains(&MAX_LEVELS.to_string()),
        "the refusal names neither the ladder nor the limit: {message}"
    );
    fits(&limit(1 << 20), &crown(MAX_LEVELS, 10, 1)).expect("a ladder the tally holds was refused");
}

#[test]
fn a_crown_with_no_leaves_submits_draws_and_frames() {
    let Some(gpu) = gpu() else { return };
    let mut mesh = crown(0, 0, 0);
    mesh.foliage.element =
        executor::element(ElementParams::default()).expect("the core built a leaf");
    mesh.curve = small().curve;
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let submitted = renderer
        .submit(&mesh)
        .expect("an empty crown fits any device");
    assert_eq!(submitted.foliage_instances, 0);

    let camera = hero_pose(mesh.bounds, 1.0, GROUND_REACH);
    let still = render(&mut renderer, &camera, 64, 64).expect("the frame was drawn");
    assert_eq!(
        still.stats.instances, 0,
        "a crown with no leaves drew leaves"
    );
    assert!(
        still.has_subject(),
        "the room around the empty crown was not drawn either"
    );
}

#[test]
fn a_submitted_tree_is_the_tree_the_core_counted() {
    let Some(gpu) = gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    // The two species the spec judges: one broad crown and one evergreen
    // composite shoot. Both species' coarsest levels deviate > 10 mm from
    // their outline (oak ~13 mm, spruce far shoot envelope ~17 mm, fn-391),
    // so eight times the pixels outgrows the coarsest level on both.
    for (id, outgrows) in [("oregon-white-oak", true), ("norway-spruce", true)] {
        let family = params::by_identity(id).expect("a shipped family");
        let tree = mesh::drawn(&family).expect("the core built the tree");
        let submitted = renderer.submit(&tree).expect("the tree fits the device");

        // The renderer no longer builds a CPU wood surface to count
        // (fn-351); its wood is the curve, whose buffers the fit holds.
        assert_eq!(
            submitted.foliage_instances,
            tree.foliage_instances(),
            "{id} instances"
        );
        assert_eq!(submitted.bounds, tree.bounds, "{id} bounds");

        let instances = renderer
            .foliage_region()
            .expect("the placements were uploaded");
        assert_eq!(
            instances.used(),
            (tree.foliage_instances() * size_of::<telperion_core::foliage::Leaf>()) as u64,
            "{id}: the live instance range is not the crown that was built"
        );

        // Every leaf leaves the pass in exactly one place: a level, or the
        // bucket for the ones the frame does not show.
        let levels = tree.foliage.element.levels.len();
        let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);
        // The whole tree in 192 pixels puts every leaf's deviation under half
        // a pixel (even at the upper tail of authored `/canopy/sizeVariation`),
        // so the coarsest level is the one that can carry it.
        render(&mut renderer, &camera, 192, 192).expect("the frame was drawn");
        let counted = renderer.level_counts().expect("the pass counted");
        assert_eq!(
            counted.len(),
            levels + 1,
            "{id}: a counter per level and one"
        );
        assert_eq!(
            counted.iter().sum::<u32>(),
            tree.foliage_instances() as u32,
            "{id}: the levels and the unseen bucket do not account for the crown: {counted:?}"
        );
        assert_eq!(
            counted[0] + counted[levels],
            tree.foliage_instances() as u32,
            "{id}: a leaf under half a pixel was drawn finer than the coarsest: {counted:?}"
        );

        // The same tree in eight times the pixels does not fit in the coarsest
        // level any more: the decision is the projected deviation, not a
        // constant.
        // Leaves under a pixel are thinned into the bucket (fn-246), so the
        // levels are read as shares of the leaves each frame drew.
        render(&mut renderer, &camera, 1_536, 1_536).expect("the larger frame was drawn");
        let near = renderer.level_counts().expect("the pass counted");
        let coarsest = |c: &[u32]| f64::from(c[0]) / f64::from(c[..levels].iter().sum::<u32>());
        assert!(
            coarsest(&near) <= coarsest(&counted),
            "{id}: more pixels chose a coarser level: {near:?}"
        );
        assert_eq!(
            coarsest(&near) < coarsest(&counted),
            outgrows,
            "{id}: eight times the pixels was expected to outgrow the coarsest level: \
             {outgrows}, and the counts went {counted:?} to {near:?}"
        );

        // Forcing a level puts every leaf the frame shows in it and nowhere
        // else, which is how a measurement asks what one level costs.
        let forced = levels - 1;
        renderer
            .submit_at(&tree, Level::Forced(forced as u32))
            .expect("the tree fits the device");
        render(&mut renderer, &camera, 256, 256).expect("the forced frame was drawn");
        let held = renderer.level_counts().expect("the pass counted");
        assert_eq!(
            held[forced] + held[levels],
            tree.foliage_instances() as u32,
            "{id}: forcing level {forced} left leaves elsewhere: {held:?}"
        );
    }
}

#[test]
fn each_view_draws_what_its_name_promises() {
    let Some(gpu) = gpu() else { return };
    let family = common::ordinary();
    let tree = mesh::drawn(&family).expect("the core built the tree");
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let submitted = renderer.submit(&tree).expect("the tree fits the device");
    assert!(
        submitted.foliage_instances > 0,
        "the tree has no crown to hide"
    );

    let mut selected = None;
    for (view, instances) in [
        (View::Whole, submitted.foliage_instances as u32),
        (View::Bare, 0),
        (View::Leaf, 1),
    ] {
        renderer.set_view(view);
        let bounds = renderer.bounds().expect("the view has something to frame");
        let camera = hero_pose(bounds, 1.0, GROUND_REACH);
        let still = render(&mut renderer, &camera, 256, 256).expect("the frame was drawn");
        assert!(
            still.has_subject(),
            "{view:?} is one flat colour: nothing was drawn"
        );
        assert_eq!(
            still.stats.instances, instances,
            "{view:?} drew the wrong crown"
        );
        // Only the whole view selects. The counters the whole view left behind
        // are still there after the other two, because neither ran the pass
        // that clears and fills them.
        let counted = renderer.level_counts().expect("the crown has counters");
        match view {
            View::Whole => selected = Some(counted),
            _ => assert_eq!(
                selected.as_ref(),
                Some(&counted),
                "{view:?} ran the selection pass"
            ),
        }
    }
    // The leaf view is one instance of the element whole, in one draw, with
    // no room and no wood around it.
    renderer.set_view(View::Leaf);
    let bounds = renderer.bounds().expect("the leaf frames itself");
    let leaf = render(
        &mut renderer,
        &hero_pose(bounds, 1.0, GROUND_REACH),
        256,
        256,
    )
    .expect("the frame was drawn");
    assert_eq!(leaf.stats.draw_calls, 1, "the leaf view is one draw");
    assert_eq!(
        leaf.stats.triangles,
        (tree.foliage.element.indices.len() / 3) as u32,
        "the leaf view drew something other than the element whole"
    );

    // The leaf is framed on the element itself, which is centimetres across,
    // not on the tree it was taken from.
    renderer.set_view(View::Leaf);
    let leaf = renderer.bounds().expect("the element bounds a leaf view");
    assert!(
        leaf.max.y - leaf.min.y < (tree.bounds.max.y - tree.bounds.min.y) / 10.0,
        "the leaf view frames the whole tree"
    );
}

#[test]
fn wood_cells_include_the_fillet_rows() {
    let mut mesh = small();
    let record = telperion_core::surface::Fillet {
        first: 0,
        header: [0.; 7],
        meridians: [[0.; 16]; 32],
    };
    mesh.curve.fillets = vec![record; 3];
    let message = fits(&limit(4096), &mesh).unwrap_err().to_string();
    assert!(
        message.contains("wood cells") && message.contains("6384"),
        "{message}"
    );
    fits(&limit(6384), &mesh).unwrap();
}

#[test]
fn set_material_invalidates_selection_when_form_variation_crosses_zero() {
    let Some(gpu) = gpu() else { return };
    use telperion_core::foliage::{Element, Instances, Level as Section, Reference};
    use telperion_core::material::MaterialParams;
    use telperion_core::math::Vec3;
    use telperion_render::Camera;

    let mut tree = small();
    // Asymmetric element on +X only (`x in [0.5, 1.5]`): exact sphere radius is
    // 0.5 at `x = 1.0`, while conservative mirrored/posed cull radius exceeds 1.1.
    tree.foliage.element = Element {
        positions: vec![
            Vec3::new(0.5, 0.0, 0.0),
            Vec3::new(1.5, 0.0, 0.0),
            Vec3::new(1.0, 0.5, 0.0),
        ],
        coords: vec![0.5, 0.0, 0.5, 0.0, 0.5, 0.0],
        indices: vec![0, 1, 2],
        level_indices: vec![0, 1, 2],
        levels: vec![Section {
            indices: 0..3,
            deviation: 0.0,
        }],
        ..Element::default()
    };
    let mut instances = Instances::new(Reference::spanning(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 2.0),
    ));
    let mut m = [0.0f32; 16];
    (m[0], m[5], m[10], m[14], m[15]) = (1.0, 1.0, 1.0, 1.0, 1.0);
    instances.push(&m);
    tree.foliage.instances = instances;

    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let mut mat = MaterialParams::default();
    mat.leaf_form_variation = 0.0;
    renderer.set_material(mat);
    renderer.submit(&tree).expect("submitted");

    let camera = Camera {
        position: Vec3::ZERO,
        target: Vec3::new(0.0, 0.0, -1.0),
        field_of_view: 90.0,
        near: 0.1,
        far: 10.0,
    };

    // Dormant (`leaf_form_variation = 0.0`): placement at z = +1.0 (r = 0.5)
    // stays behind the near plane (z = -0.1) and is culled.
    render(&mut renderer, &camera, 128, 128).expect("dormant frame");
    assert_eq!(renderer.level_counts().unwrap(), vec![0, 1]);

    // Stationary camera: enabling form variation invalidates `last_selection`,
    // re-runs selection with conservative frustum padding, and retains the spray.
    mat.leaf_form_variation = 0.4;
    renderer.set_material(mat);
    render(&mut renderer, &camera, 128, 128).expect("active frame");
    assert_eq!(renderer.level_counts().unwrap(), vec![1, 0]);

    // Returning to zero invalidates `last_selection` again and restores culling.
    mat.leaf_form_variation = 0.0;
    renderer.set_material(mat);
    render(&mut renderer, &camera, 128, 128).expect("dormant frame again");
    assert_eq!(renderer.level_counts().unwrap(), vec![0, 1]);
}
