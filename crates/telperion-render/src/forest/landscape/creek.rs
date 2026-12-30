//! The creek planting shares the valley's terrain, competition and stand rules.
use super::{ground, stand, LandscapeTree, Stand, Vec3};

pub(crate) fn trees() -> Vec<LandscapeTree> {
    // The rows carry x, z, age, seed, yaw in radians and stand, in planting order.
    let rows: Vec<(f64, f64, u32, u32, f64, String)> =
        serde_json::from_str(include_str!("creek.json")).expect("checked creek planting");
    rows.into_iter()
        .map(|(x, z, age, seed, yaw, name)| {
            let stand = match name.as_str() {
                "glade" => Stand::Glade,
                "knoll" => Stand::Knoll,
                "ridge" => Stand::Ridge,
                "shade" => Stand::Shade,
                other => panic!("unknown creek stand {other}"),
            };
            let mut tree = LandscapeTree {
                stand,
                seed,
                age: age.into(),
                position: Vec3::new(x, 0., z),
                yaw,
                hero: false,
            };
            let (support, _) = stand::support(x, z, tree.root_radius_m());
            tree.position.y = support - 0.045;
            tree
        })
        .collect()
}

pub(crate) fn height(x: f64, z: f64) -> f64 {
    ground::mesh_height(x, z)
}

#[test]
fn creek_has_one_seed_per_place() {
    let trees = trees();
    let mut seeds = std::collections::HashSet::new();
    assert_eq!(trees.len(), 153);
    for tree in trees {
        assert!(seeds.insert(tree.seed));
        let p = tree.position;
        assert!(tree.age > 0. && p.y <= height(p.x, p.z));
    }
}
