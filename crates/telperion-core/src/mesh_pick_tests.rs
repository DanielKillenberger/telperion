//! A ray on the drawn wood answers with the place a cut acts on
//! (studio-environment-and-pruning R8).
use super::super::GrowthSession;
use crate::presets::{Family, Preset};
use crate::Solid;

fn grown(change: impl FnOnce(&mut Family)) -> GrowthSession {
    let mut family = Preset::Ordinary.parameters();
    family.skeleton.seed = 1001;
    family.age = 10.0;
    change(&mut family);
    let mut tree = GrowthSession::begin(family).unwrap();
    tree.grow_to(8.0).unwrap();
    tree
}

/// A cube of `half` about `at`, in the frame of a tree at the origin.
fn cube(at: [f64; 3], half: f64) -> Solid {
    Solid::cuboid([0.; 3], 0., at, [half; 3], 0.)
}

/// The drawn wood's top, which a cut below it lowers.
fn top(tree: &GrowthSession) -> f64 {
    let curve = tree.drawn(8.0).unwrap().curve;
    let ys = curve.points.iter().map(|p| p.centre.y);
    ys.fold(0.0, f64::max)
}

#[test]
fn a_ray_at_the_trunk_meets_it_where_a_cut_there_severs_it() {
    let mut tree = grown(|_| {});
    let curve = tree.drawn(8.0).unwrap().curve;
    let height = curve.points.iter().map(|p| p.centre.y).fold(0.0, f64::max);
    let aim = 0.28 * height;
    // Aim along the trunk's actual curved centerline on the lower bole near `aim`
    // so an organic bole sweep neither misses `z = 0` nor is occluded by a side limb.
    let trunk = curve.runs.iter().find(|r| r.trunk && !r.root).unwrap();
    let aim_z = curve.points[trunk.first as usize..][..trunk.count as usize]
        .iter()
        .min_by(|a, b| {
            (a.centre.y - aim)
                .abs()
                .total_cmp(&(b.centre.y - aim).abs())
        })
        .map_or(0.0, |p| p.centre.z);
    let hit = tree.pick_wood([6.0, aim, aim_z], [-1.0, 0.0, 0.0], 0.0);
    let hit = hit.unwrap().expect("the trunk stands on the ray");
    // An unscaled, unbent tree is drawn where it is held.
    for k in 0..3 {
        assert!((hit.drawn[k] - hit.structural[k]).abs() < 0.02, "{hit:?}");
    }
    assert!((hit.drawn[1] - aim).abs() < 0.05 && hit.drawn[0].abs() < 0.3);
    assert!((0.0..=1.0).contains(&hit.fraction) && hit.radius > 0.0);
    assert!(hit.axis[1] > 0.7, "a trunk runs up: {:?}", hit.axis);
    assert!(hit.distance > 5.0 && hit.distance < 6.5);
    // The second pick reads the wood the first one converted.
    let again = tree.pick_wood([6.0, aim, aim_z], [-2.0, 0.0, 0.0], 0.0);
    assert_eq!(again.unwrap(), Some(hit));
    let out = tree
        .cut(&cube(hit.structural, hit.radius.max(0.02)))
        .unwrap();
    assert!(out.severed >= 1 && out.removed_segments > 0, "{out:?}");
    // Limbs from below the cut still rise past it; the leader is gone.
    assert!(top(&tree) < 0.75 * height, "{} of {height}", top(&tree));
    // The cut changed the wood, and the next pick sees what is left.
    let above = tree.pick_wood([6.0, 0.8 * height, aim_z], [-1.0, 0.0, 0.0], 0.0);
    assert_eq!(above.unwrap(), None);
}

#[test]
fn a_second_cut_on_a_cut_limb_lands_where_it_is_picked() {
    let mut tree = grown(|_| {});
    let mut aim = 0.28 * top(&tree);
    let mut hit = None;
    for _ in 0..2 {
        // Down from the aim until a level ray meets the trunk.
        let trunk = (0..40).find_map(|step| {
            let z = f64::from(step - 20) * 0.01;
            let hit = tree.pick_wood([6.0, aim, z], [-1.0, 0.0, 0.0], 0.0);
            hit.unwrap().filter(|h| h.radius > 0.01 && h.axis[1] > 0.7)
        });
        let trunk = trunk.expect("the trunk stands on a ray");
        let saw = cube(trunk.structural, trunk.radius.max(0.02));
        assert!(tree.cut(&saw).unwrap().severed >= 1);
        aim -= 3.0 * trunk.radius;
        hit = Some(trunk);
    }
    // An unscaled, unbent tree is held where it is drawn.
    let hit = hit.unwrap();
    for k in 0..3 {
        assert!((hit.drawn[k] - hit.structural[k]).abs() < 1e-6, "{hit:?}");
    }
}

#[test]
fn bending_the_drawn_tree_moves_no_joint_along_its_segment() {
    let shares = |amplitude: f64| {
        let tree = grown(|family| {
            family.skeleton.bias.supernatural.enabled = true;
            family.skeleton.bias.supernatural.writhe_amplitude = amplitude;
        });
        let pieces = super::Wood::of(&tree).unwrap().pieces;
        pieces.iter().map(|p| (p.from, p.to)).collect::<Vec<_>>()
    };
    let straight = shares(0.0);
    assert!(straight.iter().any(|&(from, _)| from > 0.0));
    assert!(straight.iter().all(|&(from, to)| from < to && to <= 1.0));
    assert_eq!(straight, shares(0.165));
}

#[test]
fn a_ray_beside_the_tree_meets_nothing_and_a_wide_one_reaches_it() {
    let mut tree = grown(|_| {});
    let aim = 0.2 * top(&tree);
    let beside = [6.0, aim, 0.6];
    assert_eq!(tree.pick_wood(beside, [-1.0, 0.0, 0.0], 0.0).unwrap(), None);
    // A finger's reach: 0.12 m at each metre meets wood 0.6 m off at 6 m.
    assert!(tree
        .pick_wood(beside, [-1.0, 0.0, 0.0], 0.12)
        .unwrap()
        .is_some());
    for bad in [[0.0; 3], [f64::NAN, 0.0, 0.0]] {
        assert!(tree.pick_wood(beside, bad, 0.0).is_err());
    }
    assert!(tree.pick_wood(beside, [-1.0, 0.0, 0.0], -1.0).is_err());
    let mut seed = GrowthSession::begin(Preset::Ordinary.parameters()).unwrap();
    assert_eq!(seed.pick_wood(beside, [-1.0, 0.0, 0.0], 0.0).unwrap(), None);
}

#[test]
fn a_scaled_and_bent_tree_is_cut_where_it_is_held_not_where_it_is_drawn() {
    let change = |family: &mut Family| {
        family.supernatural.enabled = true;
        family.supernatural.scale = 2.0;
        family.skeleton.bias.supernatural.enabled = true;
        family.skeleton.bias.supernatural.writhe_amplitude = 0.08;
    };
    let mut tree = grown(change);
    let plain = top(&grown(|_| {}));
    let height = top(&tree);
    assert!(
        height > 1.7 * plain,
        "drawn at twice the size: {height} of {plain}"
    );
    // Aim above the unscaled tree's whole height, at wood only the drawn tree has.
    let aim = 0.6 * height;
    assert!(aim > plain);
    let (eye, ray) = ([9.0, aim, 0.0], [-1.0, 0.0, 0.0]);
    let hit = tree.pick_wood(eye, ray, 0.1).unwrap();
    let hit = hit.expect("drawn wood stands near the ray");
    assert!((hit.drawn[1] - aim).abs() < 1.0, "{hit:?}");
    // The grower holds that wood at half the drawn height.
    assert!(
        (hit.structural[1] - hit.drawn[1] / 2.0).abs() < 0.05,
        "{hit:?}"
    );
    // A cut placed where the wood is drawn meets no wood at all.
    let mut misplaced = grown(change);
    let none = misplaced.cut(&cube(hit.drawn, 0.05)).unwrap();
    assert_eq!((none.severed, none.removed_segments), (0, 0));
    // The cut placed where the wood is held severs the axis picked.
    let out = tree
        .cut(&cube(hit.structural, hit.radius.max(0.02)))
        .unwrap();
    assert!(out.severed >= 1, "{out:?}");
    let left = tree.pick_wood(eye, ray, 0.1).unwrap();
    assert!(left.is_none_or(|l| l.drawn != hit.drawn), "{left:?}");
}
