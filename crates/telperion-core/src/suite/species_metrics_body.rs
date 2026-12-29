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
    at.extend((0..120).map(|i| (out(0.1, 4. + f64::from(i) / 20.), 0.1)));
    let jutting = crown(&at);
    assert!(value(&jutting, "crown_span_m") > span + 5.);
    let held = value(&jutting, "crown_width_m");
    assert!((held / width - 1.).abs() < 0.03, "{held} was {width}");
    // A palm's few leaves are a crown as wide as they are long.
    let palm: Vec<_> = round(30)
        .map(|turn| (Vec3::new(3., 6., 0.), turn))
        .collect();
    let palm = crown(&palm);
    let share = value(&palm, "crown_width_m") / value(&palm, "crown_span_m");
    assert!((0.8..1.01).contains(&share), "{share}");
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
