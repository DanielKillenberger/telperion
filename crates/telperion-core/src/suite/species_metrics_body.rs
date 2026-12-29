//! A crown's width is its body, and a leaf hangs as a whole.
use super::*;

/// Leaves of `fixture`, two metres long, each at a point and turned level
/// towards a side, `turn` radians round.
fn crown(at: &[(Vec3, f64)]) -> serde_json::Value {
    let (tree, element, _) = fixture();
    let far = Vec3::new(20., 20., 20.);
    let mut leaves = Instances::new(Reference::spanning(far * -1., far));
    for (p, turn) in at {
        let (s, c) = turn.sin_cos();
        let (s, c) = (s as f32, c as f32);
        let [x, y, z] = [p.x, p.y, p.z].map(|v| v as f32);
        leaves.push(&[-s, 0., c, 0., c, 0., s, 0., 0., 1., 0., 0., x, y, z, 1.]);
    }
    measure(&tree, &[0., 4., 0.], &element, leaves.len(), &leaves).unwrap()
}

/// `n` turns evenly round.
fn round(n: usize) -> impl Iterator<Item = f64> + Clone {
    (0..n).map(move |i| i as f64 / n as f64 * std::f64::consts::TAU)
}

#[test]
fn a_bough_that_juts_out_widens_the_span_and_not_the_crown() {
    let value = |m: &serde_json::Value, key: &str| m[key]["value"].as_f64().unwrap();
    let out = |turn: f64, by: f64| Vec3::new(by * turn.cos(), 5.5, by * turn.sin());
    let mut at: Vec<_> = round(120)
        .flat_map(|turn| (1..=20).map(move |by| (out(turn, f64::from(by) / 5.), turn)))
        .collect();
    let even = crown(&at);
    let [width, span] = ["crown_width_m", "crown_span_m"].map(|key| value(&even, key));
    assert!((width / span - 1.).abs() < 0.08, "{width} of {span}");
    // One bough with a twentieth of the leaf, whichever way it points: past the
    // four metres of the crown by 5, 7.5 and 10 more.
    let body = at.len();
    for (long, bound) in [(5., 0.005), (7.5, 0.005), (10., 0.02)] {
        for turn in round(24) {
            at.truncate(body);
            at.extend((0..120).map(|i| (out(turn, 4. + long * f64::from(i) / 120.), turn)));
            let jutting = crown(&at);
            assert!(value(&jutting, "crown_span_m") > span + 1.);
            let held = value(&jutting, "crown_width_m") / width - 1.;
            assert!(held < bound, "{held} at {turn}, {long} m out");
        }
    }
    // A palm's few leaves are a crown as wide as they are long.
    let palm: Vec<_> = round(30)
        .map(|turn| (Vec3::new(3., 6., 0.), turn))
        .collect();
    let palm = crown(&palm);
    let share = value(&palm, "crown_width_m") / value(&palm, "crown_span_m");
    assert!((0.8..1.01).contains(&share), "{share}");
}

/// Leaves evenly over a disc of `radius` about `x`, `z`, at `y`.
fn disc(n: usize, radius: f64, [x, y, z]: [f64; 3]) -> impl Iterator<Item = (Vec3, f64)> {
    (0..n).map(move |i| {
        let (turn, out) = (i as f64 * 2.4, radius * (i as f64 / n as f64).sqrt());
        (
            Vec3::new(x + out * turn.cos(), y, z + out * turn.sin()),
            turn,
        )
    })
}

#[test]
fn a_crown_of_any_build_has_a_width() {
    let width = |at: &[(Vec3, f64)]| {
        let m = crown(at);
        ["crown_width_m", "crown_span_m"].map(|key| m[key]["value"].as_f64().unwrap())
    };
    let one: Vec<_> = disc(600, 1.5, [0., 6., 0.]).collect();
    let two: Vec<_> = disc(600, 1.5, [-4., 6., 4.])
        .chain(disc(600, 1.5, [4., 6., -4.]))
        .collect();
    let ([one, _], [two, span]) = (width(&one), width(&two));
    assert!(1.3 * one < two && two < span, "{one}, {two} of {span}");
    // A weeping crown is a curtain with nothing in the middle.
    let curtain: Vec<_> = round(300)
        .flat_map(|turn| (0..4).map(move |down| (turn, 5. - f64::from(down))))
        .map(|(turn, y)| (Vec3::new(4. * turn.cos(), y, 4. * turn.sin()), turn))
        .collect();
    let [body, span] = width(&curtain);
    assert!((0.9..1.01).contains(&(body / span)), "{body} of {span}");
    let [bare, span] = width(&disc(5, 3., [0., 6., 0.]).collect::<Vec<_>>());
    assert!(bare > 0.5 * span && bare < 1.2 * span, "{bare} of {span}");
}

#[test]
fn a_leaf_flat_on_the_ground_is_glimpsed_without_a_width() {
    let mut mesh = telperion_core::mesh::drawn(&{
        let mut young = telperion_core::presets::by_identity("european-beech").unwrap();
        young.age = 3.;
        young
    })
    .unwrap();
    let (tree, element, _) = fixture();
    mesh.foliage.element = element;
    mesh.curve.clusters.clear();
    let far = Vec3::new(5., 5., 5.);
    let mut leaves = Instances::new(Reference::spanning(far * -1., far));
    leaves.push(&[
        1., 0., 0., 0., 0., 0., 1., 0., 0., -1., 0., 0., 0., -1., 0., 1.,
    ]);
    mesh.foliage.instances = leaves;
    let m = species_metrics::glimpse::read(&tree, &mesh).unwrap();
    let height = m["height_m"]["value"].as_f64().unwrap();
    assert_eq!(height, 0.);
    assert!(m["crown_width_m"]["value"].is_null(), "{m}");
}

#[test]
fn a_leaf_hangs_with_all_its_blades_and_a_needle_for_itself() {
    // The hang read of a tree's leaves, and of the first blade of each alone.
    let read = |mut tree: telperion_core::Family| {
        tree.age = 8.;
        let mut foliage = telperion_core::mesh::drawn(&tree).unwrap().foliage;
        foliage.element.levels.clear();
        foliage.element.level_indices.clear();
        let (wood, ..) = fixture();
        let hang = |element: &Element| {
            let at = &foliage.instances;
            let m = measure(&wood, &[0., 4., 0.], element, at.len(), at).unwrap();
            m["leaf_hang_deg"]["value"].as_f64().unwrap()
        };
        let mut first = foliage.element.clone();
        first.indices = first.indices[first.anatomy.as_ref().unwrap().indices.clone()].to_vec();
        let start = foliage.element.anatomy.as_ref().unwrap().indices.start;
        let anatomy = first.anatomy.as_mut().unwrap();
        anatomy.indices = 0..anatomy.indices.end - start;
        (hang(&foliage.element) - hang(&first)).abs()
    };
    let preset = |id| telperion_core::presets::by_identity(id).unwrap();
    let spruce = preset("norway-spruce");
    // The broad needles of a kauri: flat, and many on a shoot all the same.
    let mut kauri = spruce.clone();
    kauri.element.section_roundness = 0.15;
    for needled in [spruce, kauri] {
        assert_eq!(read(needled), 0.);
    }
    let mut hand = preset("european-beech");
    let c = &mut hand.canopy;
    (c.upward, c.axillary_flush) = (-2., 0.);
    (c.leaflet_count, c.leaflet_pitch, c.rachis_length) = (7., 60., 0.1);
    (c.leaflet_fan_spread, c.leaflet_fan_arc, c.terminal_leaflet) = (1., 252., 1.);
    let moved = read(hand);
    assert!(moved > 10., "{moved}");
}

#[test]
fn a_hand_hangs_as_one_leaf_and_not_as_its_first_finger() {
    let mut tree = telperion_core::presets::by_identity("european-beech").unwrap();
    tree.age = 8.;
    let hang = |upward: f64, fingers: bool| {
        let mut tree = tree.clone();
        let c = &mut tree.canopy;
        (c.upward, c.axillary_flush) = (upward, 0.);
        if fingers {
            (c.leaflet_count, c.leaflet_pitch, c.rachis_length) = (7., 60., 0.1);
            (c.leaflet_fan_spread, c.leaflet_fan_arc, c.terminal_leaflet) = (1., 252., 1.);
        }
        let m = specimen(&tree).unwrap().metrics;
        m["leaf_hang_deg"]["value"].as_f64().unwrap()
    };
    for fingers in [false, true] {
        let [up, level, down] = [1., 0., -2.].map(|upward| hang(upward, fingers));
        assert!(up < level && level < down, "{up}, {level}, {down}");
    }
}
