#[path = "species_metrics_body.rs"]
mod body;
#[path = "../../examples/species_metrics/mod.rs"]
mod species_metrics;
use serde_json::json;
use species_metrics::{compare, measure, specimen};
use telperion_core::{
    foliage::{Element, Instances, Reference},
    math::Vec3,
    tree::{BudFate, Node, NodeKind, Tree},
};
fn fixture() -> (Tree, Element, Instances) {
    let node = |p, parent, radius, start_radius, branch, kind| Node {
        position: p,
        parent,
        radius,
        start_radius,
        base_radius: radius,
        branch,
        kind,
        ..Node::root()
    };
    let tree = Tree {
        nodes: vec![
            node(Vec3::ZERO, None, 0.5, 0.5, 0, NodeKind::Structural),
            node(
                Vec3::new(0., 2., 0.),
                Some(0),
                0.3,
                0.5,
                1,
                NodeKind::Structural,
            ),
            node(
                Vec3::new(0., 4., 0.),
                Some(1),
                0.2,
                0.3,
                2,
                NodeKind::Structural,
            ),
            node(Vec3::new(3., 2., 0.), Some(1), 0.1, 0.1, 3, NodeKind::Twig),
            node(Vec3::new(4., 2., 0.), Some(3), 0.05, 0.1, 3, NodeKind::Twig),
        ],
        crossover: 3,
        ..Tree::default()
    };
    let element = Element {
        positions: vec![Vec3::ZERO, Vec3::new(1., 0., 0.), Vec3::new(0., 2., 0.)],
        indices: vec![0, 1, 2],
        anatomy: None,
        ..Element::default()
    };
    // One rotation, one uniform scale and a point: what a stored leaf carries.
    // The crown is the single station at (1, 5, 0), so the box is that point
    // and the position survives the round trip exactly.
    let mut instances = Instances::new(Reference::spanning(
        Vec3::new(1., 5., 0.),
        Vec3::new(1., 5., 0.),
    ));
    instances.push(&[
        2., 0., 0., 0., 0., 2., 0., 0., 0., 0., 2., 0., 1., 5., 0., 1.,
    ]);
    (tree, element, instances)
}
#[test]
fn analytic_units_dbh_axes_and_retained_area() {
    let (t, e, i) = fixture();
    let m = measure(&t, &[0., 0., 0., 0., 4.25, 0.], &e, 2, &i).unwrap();
    assert!((m["dbh_m"]["value"].as_f64().unwrap() - 0.74).abs() < 1e-12);
    // The rotation is read back through ten bits a component, so the leaf's
    // own tip stands a micron from where it was asked for.
    assert!((m["height_m"]["value"].as_f64().unwrap() - 9.).abs() < 1e-5);
    assert_eq!(m["wood_height_m"]["value"], 4.25);
    assert_eq!(m["branch_count"]["value"], 1);
    assert_eq!(m["branch_lengths_m"]["value"], json!([4.]));
    assert_eq!(m["branch_order"]["value"], json!({"1":1}));
    assert_eq!(m["twig_count"]["value"], 1);
    assert_eq!(m["foliage_units"]["value"], 1);
    assert_eq!(m["discarded_units"]["value"], 1);
    // A rotation and one scale keep an area and a length; what moves is the
    // last bits of the columns the decoder writes back as f32.
    assert!((m["leaf_area_m2"]["value"].as_f64().unwrap() - 4.).abs() < 1e-7);
    assert!((m["foliage_length_m"]["max"].as_f64().unwrap() - 4.).abs() < 1e-7);
    assert!((m["foliage_width_m"]["max"].as_f64().unwrap() - 2.).abs() < 1e-7);
    assert_eq!(
        m,
        measure(&t, &[0., 0., 0., 0., 4.25, 0.], &e, 2, &i).unwrap()
    );
}
#[test]
fn missing_multi_stemmed_reduced_incomplete_and_nonfinite_are_distinct() {
    let (mut t, e, i) = fixture();
    let m = measure(&t, &[], &e, 0, &Instances::default()).unwrap();
    assert_eq!(m["height_m"]["status"], "unavailable");
    assert_eq!(m["crown_width_m"]["status"], "unavailable");
    // A second stem leaving the root crosses breast height on its own edge:
    // the proxy is the largest of them, and it says how many there were.
    t.nodes[3].parent = Some(0);
    t.nodes[3].kind = NodeKind::Structural;
    let clump = measure(&t, &[0., 4., 0.], &e, 1, &i).unwrap();
    assert_eq!(clump["dbh_m"]["status"], "measured_proxy");
    assert_eq!(clump["dbh_m"]["stems"], 2);
    let diameters = clump["dbh_m"]["diameters_m"].as_array().unwrap().clone();
    assert_eq!(
        clump["dbh_m"]["value"].as_f64().unwrap(),
        diameters
            .iter()
            .map(|v| v.as_f64().unwrap())
            .fold(0., f64::max)
    );
    // A tree the budget reduced is whole; one it left unfinished is not, and
    // says why.
    t.diagnostics.twig_detail = Some(20);
    let reduced = &measure(&t, &[0., 4., 0.], &e, 1, &i).unwrap()["growth"];
    assert_eq!(
        (&reduced["status"], &reduced["reduced"]),
        (&json!("reduced"), &json!(true))
    );
    t.diagnostics.node_capped = true;
    let incomplete = &measure(&t, &[0., 4., 0.], &e, 1, &i).unwrap()["growth"];
    assert_eq!(incomplete["status"], "incomplete");
    assert_eq!(
        incomplete["incomplete"],
        "no twig detail fits the node budget"
    );
    t.nodes[1].position.x = f64::NAN;
    assert!(measure(&t, &[0., 4., 0.], &e, 1, &i)
        .unwrap_err()
        .starts_with("non_finite"));
}
#[test]
fn gates_do_not_pass_estimates_missing_values_or_outliers() {
    let profile = json!({"metrics":{"x":{"classification":"gating","range":[1.,2.],"unit":"m"}}});
    for status in ["estimated", "unavailable", "ambiguous"] {
        let (pass, _) = compare(&profile, &json!({"x":{"status":status,"value":1.5}})).unwrap();
        assert!(!pass);
    }
    assert!(
        !compare(
            &profile,
            &json!({"x":{"status":"measured","min":1.5,"max":3.}})
        )
        .unwrap()
        .0
    );
    assert!(
        compare(&profile, &json!({"x":{"status":"measured","value":1.5}}))
            .unwrap()
            .0
    );
    assert!(compare(&json!({"metrics":{}}), &json!({})).is_err());
}

#[test]
fn overflow_and_degenerate_geometry_fail_explicitly() {
    let (mut t, mut e, i) = fixture();
    t.nodes[4].position.x = 1e300;
    assert!(measure(&t, &[0., 4., 0.], &e, 1, &i)
        .unwrap_err()
        .starts_with("non_finite"));
    t.nodes[4].position.x = 4.;
    e.positions[2] = e.positions[1];
    assert!(measure(&t, &[0., 4., 0.], &e, 1, &i)
        .unwrap_err()
        .starts_with("degenerate"));
}

#[test]
fn measured_species_subsets_exclude_connectors_and_use_transformed_geometry() {
    use telperion_core::foliage::{build_element, ElementParams};
    let (t, _, fixed) = fixture();
    // Rotate the leaf's own axes into world Z/X/Y.
    let mut instances = Instances::new(fixed.reference);
    instances.push(&[
        0., 0., 3., 0., 3., 0., 0., 0., 0., 3., 0., 0., 1., 5., 0., 1.,
    ]);
    // A flat blade and a shaft rolled shut, each with a station on its widest
    // point so the authored width is the measured one.
    for section_roundness in [0.0, 1.0] {
        let p = ElementParams {
            section_roundness,
            cross_segments: if section_roundness > 0. { 4 } else { 2 },
            widest_at: if section_roundness > 0. { 0.2 } else { 0.4 },
            base_fullness: if section_roundness > 0. { 0.2 } else { 0.85 },
            tip_sharpness: if section_roundness > 0. { 0.2 } else { 1.6 },
            length: 0.02,
            width: 0.002,
            connector_length: 0.001,
            cup: 0.,
            curl: 0.01,
            ..ElementParams::default()
        };
        let e = build_element(p).unwrap();
        let m = measure(&t, &[0., 4., 0.], &e, 3, &instances).unwrap();
        assert_eq!(m["foliage_length_m"]["status"], "measured");
        // Straight from base to tip: the curl lifts the tip a hundredth of the length.
        let length = 0.06_f64.hypot(0.01 * 0.06);
        assert!((m["foliage_length_m"]["max"].as_f64().unwrap() - length).abs() < 1e-8);
        // The blade is measured across its face, the shaft across its section.
        // The mesh is wider than its row by what its chords cut off.
        let xs = e.positions.iter().map(|v| v.x);
        let expected_width = 6. * xs.fold(0.0f64, f64::max);
        assert!((0.006..0.0078).contains(&expected_width));
        assert!((m["foliage_width_m"]["max"].as_f64().unwrap() - expected_width).abs() < 1e-8);
        let longer_connector = build_element(ElementParams {
            connector_length: 0.009,
            ..p
        })
        .unwrap();
        let other = measure(&t, &[0., 4., 0.], &longer_connector, 3, &instances).unwrap();
        assert!(
            (m["leaf_area_m2"]["value"].as_f64().unwrap()
                - other["leaf_area_m2"]["value"].as_f64().unwrap())
            .abs()
                < 1e-10
        );
        assert_eq!(m["units_per_instance"]["value"], 1);
        assert_eq!(m["discarded_units"]["value"], 2);
        if section_roundness > 0. {
            let surface = m["needle_surface_area_m2"]["value"].as_f64().unwrap();
            let projected = m["projected_area_m2"]["value"].as_f64().unwrap();
            assert!(surface > 2. * projected);
            assert!(
                // Five equal intervals; the outline profile at 0, .2, .4, .6,
                // .8, 1 is 0, 1, .98429, .933033, .825217, 0, a trapezoidal
                // mean of .748508 across the mesh's width by (.02 * 3).
                (projected - 0.748507_96 * expected_width * 0.06).abs() < 1e-9,
                "canonical projected polygon area, got {projected}"
            );
            assert_eq!(m["foliage_unit"], "needle");
        }
    }
}
/// The first blade of a leafy shoot or of a compound leaf leans away from the
/// axis it stands on; it is as long as it is, however far it leans, and with a
/// side blade following it as a divided pinna's does.
#[test]
fn a_leaning_blade_is_measured_along_itself() {
    use telperion_core::foliage::{build_element, ElementParams};
    let (t, _, instances) = fixture();
    let leaning = |lean: f64, side_blade: bool| {
        let mut e = build_element(ElementParams::default()).unwrap();
        if side_blade {
            let a = e.anatomy.as_mut().unwrap();
            let (end, middle) = (a.vertices.end, a.sections[a.sections.len() / 2].start);
            a.vertices.end += 1;
            let side = e.positions[middle] + Vec3::X * 0.01;
            e.positions.insert(end, side);
            for i in e.indices.iter_mut().chain(&mut e.level_indices) {
                *i += u32::from(*i as usize >= end);
            }
            if !e.coords.is_empty() {
                e.coords.splice(2 * end..2 * end, [0., 0.]);
            }
        }
        let (sin, cos) = lean.to_radians().sin_cos();
        for v in &mut e.positions {
            *v = Vec3::new(cos * v.x + sin * v.y, cos * v.y - sin * v.x, v.z);
        }
        e
    };
    let length = |e: &Element| {
        let m = measure(&t, &[0., 4., 0.], e, 1, &instances).unwrap();
        m["foliage_length_m"]["max"].as_f64().unwrap()
    };
    let upright = length(&leaning(0., false));
    for lean in [60., 125.] {
        for side_blade in [false, true] {
            let measured = length(&leaning(lean, side_blade));
            assert!((measured - upright).abs() < 1e-6 * upright);
        }
    }
    // A blade folded back onto its own base has no axis to be measured along.
    let mut folded = leaning(0., false);
    let sections = &folded.anatomy.as_ref().unwrap().sections;
    let (base, tip) = (sections[0].start, sections[sections.len() - 1].start);
    folded.positions[tip] = folded.positions[base];
    assert_eq!(
        measure(&t, &[0., 4., 0.], &folded, 1, &instances).unwrap_err(),
        "degenerate: foliage base and tip coincide"
    );
}
/// A trunk that parts into two runs at `fork` metres, the second of them
/// ending at `end` metres up: a codominant sibling if `second` and a limb if
/// not.
fn forked(fork: f64, end: f64, second: bool) -> Tree {
    let node = |x: f64, y: f64, parent: Option<u32>, radius: f64| Node {
        position: Vec3::new(x, y, 0.),
        parent,
        radius,
        start_radius: radius,
        base_radius: radius,
        branch: parent.map_or(0, |p| p + 1),
        stem: true,
        ..Node::root()
    };
    let mut nodes = vec![
        node(0., 0., None, 0.3),
        node(0., fork, Some(0), 0.3),
        node(0., 4., Some(1), 0.2),
        node(1., end, Some(1), 0.15),
    ];
    if second {
        nodes[3].codominant = Some(1.0);
    } else {
        nodes[3].stem = false;
        nodes[3].shoot.bud_fate = BudFate::Lateral;
    }
    Tree {
        crossover: nodes.len(),
        nodes,
        ..Tree::default()
    }
}
#[test]
fn breast_height_counts_every_continuation_system_crossing_it() {
    let (_, e, _) = fixture();
    let stems =
        |t: &Tree| measure(t, &[], &e, 0, &Instances::default()).unwrap()["dbh_m"]["stems"].clone();
    // Parted under the plane, each part crosses it on its own wood, and
    // parted on it too: the plane cuts both parts leaving the fork.
    assert_eq!(stems(&forked(1.0, 4.0, true)), 2);
    assert_eq!(stems(&forked(1.3, 4.0, true)), 2);
    // Parted over it, the plane cuts the one trunk below the fork.
    assert_eq!(stems(&forked(2.0, 4.0, true)), 1);
    // A sibling leaving over the plane and bending down through it crosses
    // it too, on the way down.
    assert_eq!(stems(&forked(2.0, 1.0, true)), 2);
    // And a lateral crossing the plane is no system: it is read by none.
    assert_eq!(stems(&forked(1.0, 4.0, false)), 1);
    // Where laterals alone reach it, the thickest of them is measured.
    let mut low = forked(0.5, 4.0, false);
    low.nodes[2].stem = false;
    low.nodes[2].shoot.bud_fate = BudFate::Lateral;
    let m = measure(&low, &[], &e, 0, &Instances::default()).unwrap();
    assert!((m["dbh_m"]["value"].as_f64().unwrap() - 0.4).abs() < 1e-9);
}
#[test]
fn a_tall_palms_short_fronds_are_its_limbs() {
    let (_, e, _) = fixture();
    let mut palm = forked(1.0, 1.1, false);
    palm.nodes[2].position.y = 40.;
    palm.nodes[3].position.x = 1.0;
    let m = measure(&palm, &[0., 40., 0.], &e, 0, &Instances::default()).unwrap();
    assert_eq!(m["limb_angle_deg"]["limbs"], 1, "{}", m["limb_angle_deg"]);
}
#[test]
fn a_limb_stands_as_a_photograph_shows_it() {
    let (_, e, _) = fixture();
    let read = |out: f64, up: f64| {
        let mut tree = forked(1.0, 4.0, false);
        let foot = tree.nodes[1].position;
        tree.nodes[3].position = foot;
        (tree.nodes[3].position.x, tree.nodes[3].position.y) = (foot.x + out, foot.y + up);
        let m = measure(&tree, &[0., 4., 0.], &e, 0, &Instances::default()).unwrap();
        m["limb_angle_deg"]["low"].as_f64().unwrap()
    };
    let slanting = 55f64.to_radians();
    assert!((read(2.0 * slanting.sin(), 2.0 * slanting.cos()) - 42.3).abs() < 0.1);
    assert!((read(2.0, 0.0) - 90.0).abs() < 1e-6);
    assert!(read(0.0, 2.0).abs() < 1e-6);
}
/// Only wood as thin as a twig is asked how far it hangs, the longer counting more.
#[test]
fn twigs_hang_as_far_as_their_thin_wood_points_down() {
    let (_, e, _) = fixture();
    let read = |radius: f64, down: f64| {
        let mut tree = forked(1.0, 4.0, false);
        let foot = tree.nodes[1].position;
        let tip = &mut tree.nodes[3];
        (tip.parent, tip.radius) = (Some(1), radius);
        tip.position = Vec3::new(foot.x + 1.0, foot.y - down, foot.z);
        let m = measure(&tree, &[0., 4., 0.], &e, 0, &Instances::default()).unwrap();
        m["twig_hang_deg"]["value"].as_f64()
    };
    assert!((read(0.004, 1.0).unwrap() - 45.0).abs() < 1e-6);
    assert!((read(0.004, -1.0).unwrap() + 45.0).abs() < 1e-6);
    assert_eq!(read(0.05, 1.0), None);
}
/// A shrub's stems begin as side shoots at the ground; the thickest of them at
/// breast height is the one reported, and a limb on one of them is not.
#[test]
fn breast_height_reads_the_thickest_stem_that_began_at_the_ground() {
    let (_, e, _) = fixture();
    let mut t = forked(0.05, 4.0, false);
    (t.nodes[3].radius, t.nodes[3].start_radius) = (0.35, 0.35);
    t.nodes[3].stem = true;
    t.basal_reiters = vec![3];
    let mut limb = t.nodes[3].clone();
    limb.parent = Some(3);
    limb.position = Vec3::new(2., 1., 0.);
    (limb.radius, limb.start_radius) = (0.4, 0.4);
    t.nodes.push(limb);
    let m = measure(&t, &[], &e, 0, &Instances::default()).unwrap();
    assert_eq!(m["dbh_m"]["stems"], 2);
    assert!((m["dbh_m"]["value"].as_f64().unwrap() - 0.7).abs() < 1e-9);
}
/// A leaf of a tuft can shrink to nothing. It draws nothing, and the others
/// are measured as they are.
#[test]
fn a_leaf_of_no_size_is_left_out_of_the_measure() {
    use telperion_core::foliage::{build_element, ElementParams};
    let (t, _, instances) = fixture();
    let e = build_element(ElementParams::default()).unwrap();
    let one = measure(&t, &[0., 4., 0.], &e, 1, &instances).unwrap();
    let mut with = instances.clone();
    with.leaves.push([
        with.leaves[0][0],
        with.leaves[0][1],
        with.leaves[0][2] & 0xffff,
    ]);
    let two = measure(&t, &[0., 4., 0.], &e, 2, &with).unwrap();
    for key in ["foliage_length_m", "leaf_area_m2"] {
        assert_eq!(two[key], one[key]);
    }
}

/// A shrub whose twigs are shorter than a leafy shoot draws its leaves at the
/// length its parameters set. Its shoots were shrunk to the twig, and the
/// median leaf of this sagebrush came out at 0.06 of that length.
#[test]
fn a_short_twig_carries_leaves_of_the_set_length() {
    use telperion_core::{
        params,
        pipeline::{build, Request},
        presets::Preset,
    };
    let recipe = serde_json::from_str(include_str!("../../tests/sagebrush.json")).unwrap();
    let mut f = params::overlay(&Preset::EuropeanBeech.parameters(), &recipe).unwrap();
    // The smaller leaves at free tips are asked for.
    f.canopy.apical_tuft = 0.;
    for seed in [1, 7] {
        f.skeleton.seed = seed;
        let built = build(&f, Request::mesh()).unwrap();
        let (wood, leaves, element) = (
            built.outputs.wood.unwrap(),
            built.outputs.leaves.unwrap(),
            built.outputs.element.unwrap(),
        );
        let m = measure(
            &built.skeleton.tree,
            &wood.flattened().positions,
            &element,
            leaves.placed,
            &leaves.instances,
        )
        .unwrap();
        let drawn = m["foliage_length_m"]["median"].as_f64().unwrap() / f.element.length;
        assert!((0.8..1.2).contains(&drawn), "seed {seed}: {drawn} of it");
    }
}

#[test]
fn nearly_equal_stems_are_counted_at_half_height_and_at_the_foot() {
    let (_, e, _) = fixture();
    let stems = |t: &Tree| {
        measure(t, &[0., 4., 0.], &e, 0, &Instances::default()).unwrap()["equal_stems"].clone()
    };
    // Parted at one metre of four: two stems at two metres, one at the foot.
    let parted = stems(&forked(1.0, 4.0, true));
    assert_eq!((&parted["value"], &parted["foot"]), (&json!(2), &json!(1)));
    assert_eq!(parted["from"], 0.25, "the fork's own height");
    // One stands upright, the other leans one metre in three.
    let lean = (1. / 3_f64).atan().to_degrees() / 2.;
    assert!((parted["lean_deg"].as_f64().unwrap() - lean).abs() < 1e-9);
    // Parted over half the height, there is one; and a limb counts by its
    // thickness, whatever bud it grew from.
    assert_eq!(stems(&forked(2.5, 4.0, true))["value"], 1);
    assert_eq!(stems(&forked(1.0, 4.0, false))["value"], 2);
    // A thin one does not.
    let mut thin = forked(1.0, 4.0, false);
    thin.nodes[3].radius = 0.05;
    thin.nodes[3].start_radius = 0.05;
    thin.nodes[3].base_radius = 0.05;
    assert_eq!(stems(&thin)["value"], 1);
    assert_eq!(stems(&thin)["from"], 1.0);
    // At the foot a shrub's thinner canes count too, down to a quarter.
    let mut shrub = forked(0.1, 4.0, false);
    shrub.nodes[3].radius = 0.07;
    shrub.nodes[3].start_radius = 0.07;
    let shrub = stems(&shrub);
    assert_eq!((&shrub["foot"], &shrub["canes"]), (&json!(1), &json!(2)));
}
#[test]
fn leaves_are_read_for_their_hang_and_the_gaps_between_them() {
    let (t, e, _) = fixture();
    // A leaf at each point, its axis turned `down` degrees below level.
    let placed = |points: &[(f64, f64, f64)], down: f64| {
        let (sin, cos) = down.to_radians().sin_cos();
        let mut leaves = Instances::new(Reference::spanning(
            Vec3::new(-20., 0., -20.),
            Vec3::new(20., 20., 20.),
        ));
        for &(x, y, z) in points {
            let (s, c) = (sin as f32, cos as f32);
            leaves.push(&[
                s, c, 0., 0., c, -s, 0., 0., 0., 0., -1., 0., x as f32, y as f32, z as f32, 1.,
            ]);
        }
        leaves
    };
    let read = |leaves: &Instances| measure(&t, &[0., 4., 0.], &e, leaves.len(), leaves).unwrap();
    let crown = |points: &[(f64, f64, f64)], down: f64| read(&placed(points, down));
    let block = |keep: fn(i32) -> bool| -> Vec<(f64, f64, f64)> {
        let cells = |n: i32| (0..n).map(|v| f64::from(v) / 2.);
        let layers = (0..32).filter(|y| keep(*y)).map(|y| f64::from(y) / 2.);
        let at = layers.flat_map(|y| cells(32).flat_map(move |x| [(x, y, x), (x, y, 15.5 - x)]));
        at.collect()
    };
    let closed = crown(&block(|_| true), 30.);
    let hang = closed["leaf_hang_deg"]["value"].as_f64().unwrap();
    assert!((hang - 30.).abs() < 0.5, "{hang}");
    let standing = crown(&block(|_| true), -60.)["leaf_hang_deg"]["value"].as_f64();
    assert!((standing.unwrap() + 60.).abs() < 0.5);
    // Whole, it has no gap; in tiers, every second pair of layers is empty.
    let share = |m: &serde_json::Value| m["crown_open_share"]["value"].as_f64().unwrap();
    assert!(share(&closed) < 0.05, "{}", share(&closed));
    let mut tiered = placed(&block(|y| y % 4 < 2), 30.);
    let tiers = share(&read(&tiered));
    assert!((0.4..0.55).contains(&tiers), "{tiers}");
    // Leaves shrunk to nothing close none of the gaps they stand in.
    let gone = placed(&block(|y| y % 4 >= 2), 30.).leaves;
    let no_size = |[a, b, c]: [u32; 3]| [a, b, c & 0xffff];
    tiered.leaves.extend(gone.into_iter().map(no_size));
    assert_eq!(share(&read(&tiered)), tiers);
}
#[test]
fn a_root_plate_short_of_wood_says_by_how_much() {
    let mut oak = telperion_core::presets::Preset::OregonWhiteOak.parameters();
    oak.age = 12.;
    let strives = oak.traits.roots.plate;
    let whole = specimen(&oak).unwrap().metrics["root_plate"].clone();
    assert!((whole["value"].as_f64().unwrap() - strives).abs() < 1e-9);
    assert_eq!(whole["short_by"], 0.);
    oak.traits.wood.coarse_root_ratio = 0.002;
    let poor = specimen(&oak).unwrap().metrics["root_plate"].clone();
    let got = poor["value"].as_f64().unwrap();
    assert!(got > 0. && got < 0.9 * strives, "{poor}");
    assert_eq!(poor["strives_for"], strives);
    assert_eq!(poor["short_by"].as_f64().unwrap(), strives - got);
}

/// A sheet chooses by a glimpse and the page that opens the tree reads its
/// measures, so the two must say the same of one tree.
#[test]
fn a_glimpse_says_what_the_measures_say() {
    // In flower too, which makes no tree taller.
    for id in ["silver-birch", "yoshino-cherry"] {
        let family = telperion_core::presets::by_identity(id).unwrap();
        glimpse_agrees(&family);
        // How a leaf hangs is held in degrees: a share of an angle near level
        // means nothing (host, 27 Dec 2026). A glimpse reads every second leaf of
        // a tree with over 4,000, and a cherry has 4,600, so by chance it is up to
        // 3 degrees off: at the mean of eight trees it was 1.2, a birch's 0.6.
        let hang = |m: &serde_json::Value| m["leaf_hang_deg"]["value"].as_f64().unwrap();
        let off = (1..=8).map(|seed| {
            let mut family = family.clone();
            family.skeleton.seed = seed;
            let (tree, mesh) = telperion_core::mesh::drawn_with_tree(&family).unwrap();
            let seen = species_metrics::glimpse::read(&tree, &mesh).unwrap();
            let off = (hang(&specimen(&family).unwrap().metrics) - hang(&seen)).abs();
            assert!(off < 6., "{id} {seed}: {off} degrees");
            off
        });
        let mean = off.sum::<f64>() / 8.;
        println!("{id}: a glimpse's leaf hangs {mean:.2} degrees off");
        assert!(mean < 2., "{id}: {mean} degrees");
    }
}

fn glimpse_agrees(family: &telperion_core::Family) {
    let whole = specimen(family).unwrap().metrics;
    let (tree, mesh) = telperion_core::mesh::drawn_with_tree(family).unwrap();
    let seen = species_metrics::glimpse::read(&tree, &mesh).unwrap();
    for (key, part, off) in [
        ("height_m", "value", 1e-3),
        ("crown_width_m", "value", 1e-6),
        ("crown_base_m", "value", 1e-6),
        ("dbh_m", "value", 1e-9),
        ("retained_instances", "value", 0.),
        ("leaf_area_m2", "value", 0.03),
        ("foliage_length_m", "median", 0.03),
        ("foliage_width_m", "median", 0.03),
    ] {
        let (a, b) = (
            whole[key][part].as_f64().unwrap(),
            seen[key][part].as_f64().unwrap(),
        );
        assert!((a - b).abs() <= off * a.abs() + 1e-9, "{key}: {a} and {b}");
    }
    let fills = seen["crown_fills"]["value"].as_f64().unwrap();
    assert!(
        (0.001..0.7).contains(&fills),
        "it fills {fills} of its picture"
    );
    let counts: Vec<usize> = ["size", "fork", "limb", "angle", "crown"]
        .iter()
        .map(|aspect| seen["structure"][aspect].as_array().unwrap().len())
        .collect();
    assert_eq!(counts, [3, 7, 10, 6, 13]);
}
