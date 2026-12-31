//! A cut tree grown again is the tree the player saw.
use super::*;
use crate::foliage::Instances;
use crate::over_seeds::{over_seeds, worst_of};
use crate::presets::{self, Family};
use crate::surface::{Curve, Saw};
use std::collections::HashMap;

/// All that lies above `y`.
fn above(y: f64) -> Solid {
    Solid::from_world([0.0; 3], 0.0, &[([0.0, y, 0.0], [0.0, -1.0, 0.0])])
}

/// How many of `a` have none of `b` within `near` metres.
fn alone(a: &[Vec3], b: &[Vec3], near: f64) -> usize {
    strays(a, b, near).len()
}

/// Which of `a` have none of `b` within `near` metres.
fn strays(a: &[Vec3], b: &[Vec3], near: f64) -> Vec<usize> {
    let cell = |p: Vec3| [p.x, p.y, p.z].map(|v| (v / near).floor() as i64);
    let mut grid = HashMap::<[i64; 3], Vec<Vec3>>::new();
    for &p in b {
        grid.entry(cell(p)).or_default().push(p);
    }
    let found = |p: Vec3| {
        let [x, y, z] = cell(p);
        let by = |k: i64| [k / 9 - 1, k / 3 % 3 - 1, k % 3 - 1];
        (0..27).map(by).any(|[i, j, k]| {
            let there = grid.get(&[x + i, y + j, z + k]);
            there.is_some_and(|there| there.iter().any(|q| q.distance(p) < near))
        })
    };
    (0..a.len()).filter(|&k| !found(a[k])).collect()
}

/// How many leaves differ between a tree as the saw at `height` left it and as
/// it is built again, and how many more than there were stand there now, by
/// where each is stored and was laid. Two laid within a tenth of a millimetre of
/// the saw may: the grower ends a twig at a joint that near below it, and lays
/// it straight where it is drawn as a curve.
fn differ(trees: [&[[Vec3; 2]]; 2], height: f64) -> f64 {
    let [was, is] = trees.map(|of| of.iter().map(|[stored, _]| *stored).collect::<Vec<_>>());
    let odd = [strays(&was, &is, 1e-3), strays(&is, &was, 1e-3)];
    let near = |tree: usize| {
        let by = |k: &&usize| (trees[tree][**k][1].y - height).abs() <= 1e-4;
        odd[tree].iter().filter(by).count()
    };
    let (lost, new) = (near(0), near(1));
    let far = odd[0].len() + odd[1].len() - lost - new;
    let more = is.len().saturating_sub(was.len() + new);
    if lost + new > 0 {
        println!("{} leaves by the saw differ", lost + new);
    }
    (more + far + (lost + new).saturating_sub(2)) as f64
}

/// Where each of the `leaves` of `session` at `age` is stored and was laid,
/// some tenths of a millimetre apart by its key.
fn laid(session: &GrowthSession, age: f64, leaves: &Instances) -> Vec<[Vec3; 2]> {
    let season = session.standing_at(age).unwrap();
    let tree = session.tree_at_season(season, pipeline::Detail::FULL, None);
    let (family, mut tree) = tree.unwrap();
    let request = pipeline::Request {
        season: Some(family.bloom.phase(age)),
        age: Some(age),
        laid: true,
        ..pipeline::Request::mesh()
    };
    let outputs = pipeline::from_tree(&family, &mut tree, request, 0.0).unwrap();
    let laid = outputs.leaves.unwrap().laid.unwrap();
    assert_eq!(laid.len(), leaves.len());
    let place = |(k, p): (usize, [f32; 3])| {
        let [x, y, z] = p.map(f64::from);
        [leaves.position(k), Vec3::new(x, y, z)]
    };
    laid.into_iter().enumerate().map(place).collect()
}

/// What stands of the leaves of `tree`, of `age`, once `cuts` have gone through
/// it one after the other, and the limbs the last ends: as it was parted, and
/// as it is built again.
fn cut(tree: StandingTree, age: f64, cuts: &[f64]) -> [(Vec<Vec3>, Curve); 2] {
    cut_at(tree, age, cuts, |_, _, leaves| {
        (0..leaves.len()).map(|k| leaves.position(k)).collect()
    })
}

/// The same, with each leaf as `places` tells it.
fn cut_at<P: Copy>(
    mut tree: StandingTree,
    age: f64,
    cuts: &[f64],
    places: impl Fn(&GrowthSession, f64, &Instances) -> Vec<P>,
) -> [(Vec<P>, Curve); 2] {
    let tool = CutTool::CHAINSAW;
    let mut limbs = None;
    let was = places(&tree.session, age, &tree.mesh.foliage.instances);
    for &height in cuts {
        let severed = tree.cut(&above(height), &tool).unwrap();
        limbs = severed.map(|severed| severed.limbs);
    }
    for &height in cuts {
        tree.session.cut_with(&above(height), &tool).unwrap();
    }
    let detail = pipeline::Detail::FULL;
    let again = tree.session.mesh_with_detail(age, detail, None);
    let again = again.unwrap().0;
    let is = places(&tree.session, age, &again.foliage.instances);
    let stand = (0..was.len()).filter(|&k| tree.leaves[k].is_some());
    [
        (stand.map(|k| was[k]).collect(), limbs.unwrap()),
        (is, again.curve),
    ]
}

/// Each leaf of `again` stands where one of `parted` does, and the other way
/// round, but for two in a thousand. One at the very end of a sawn twig may go
/// either way.
fn same(parted: &[Vec3], again: &[Vec3]) {
    let (new, lost) = (alone(again, parted, 1e-3), alone(parted, again, 1e-3));
    let (was, is) = (parted.len(), again.len());
    println!("  {was} leaves, {is} again, {new} new, {lost} lost");
    let few = 1 + was / 500;
    assert!(was.abs_diff(is) <= 1 && new <= few && lost <= few);
}

/// The cut faces.
fn sawn(curve: &Curve) -> Vec<&Saw> {
    curve.saws.iter().filter(|saw| saw.years > 0).collect()
}

/// The area of each cut face, in cm².
fn faces(curve: &Curve) -> Vec<f64> {
    let slant = |saw: &Saw| saw.plane.normal.dot(saw.axis);
    let area = |saw: &Saw| std::f64::consts::PI * (100.0 * saw.radius).powi(2) / slant(saw);
    sawn(curve).into_iter().map(area).collect()
}

/// Whether it ends a stub of under two millimetres, which lies within the wood
/// it stands in.
fn stub(curve: &Curve, saw: &Saw) -> bool {
    let run = curve.run_points(&curve.runs[saw.run as usize]);
    run[0].centre.distance(saw.centre) < 2e-3
}

/// The faces of `parted` that `again` lacks: each of its own is one of them. A
/// long twig the saw met at a slant may be met some millimetres along. A face
/// whose middle lies within a thicker limb's may be that limb's, and a stub's
/// lies within its bearer.
fn missing<'a>(parted: &'a Curve, again: &Curve) -> Vec<&'a Saw> {
    let (is, mut left) = (sawn(again), sawn(again));
    let apart = |a: &Saw, b: &Saw| a.centre.distance(b.centre);
    let mut gone = Vec::new();
    for face in sawn(parted) {
        let alike =
            |at: &Saw| apart(at, face) < 8e-3 && (at.radius / face.radius - 1.0).abs() < 0.15;
        let near = (0..left.len()).filter(|&k| alike(left[k]));
        let near = near.min_by(|&a, &b| apart(left[a], face).total_cmp(&apart(left[b], face)));
        let inside = |at: &&Saw| at.radius > face.radius && apart(at, face) < at.radius;
        match near {
            Some(k) => drop(left.swap_remove(k)),
            None if stub(parted, face) || is.iter().any(inside) => {}
            None => gone.push(face),
        }
    }
    gone
}

fn birch(age: f64) -> Family {
    let mut family = presets::by_identity("silver-birch").unwrap();
    family.age = age;
    family.skeleton.seed = 7;
    family
}

/// The birch the spec was measured on, with its own wood and with stiff wood.
#[test]
fn a_cut_tree_grown_again_has_the_leaves_and_the_faces_it_had() {
    for (height, stiff) in [
        (3.46, true),
        (1.3, true),
        (3.46, false),
        (3.4371843, false),
        (1.3, false),
    ] {
        let mut family = birch(20.0);
        if stiff {
            family.traits.wood.moe_gpa = 40.0;
            family.traits.wood.rho_green = 100.0;
        }
        println!("{height} m, stiff {stiff}");
        let tree = StandingTree::grow(family).unwrap();
        let [(parted, ends), (again, curve)] = cut(tree, 20.0, &[height]);
        same(&parted, &again);
        let (cut, shown) = (faces(&ends), faces(&curve));
        let [all, now] = [&cut, &shown].map(|f| f.iter().sum::<f64>());
        let (faces, left) = (cut.len(), shown.len());
        println!("  {faces} faces of {all:.1} cm2, {left} of {now:.1}");
        assert!((now / all - 1.0).abs() < 0.05, "{now} cm2 for {all}");
        assert!(left <= faces, "{left} for {faces}");
        assert!(missing(&ends, &curve).is_empty());
    }
}

#[test]
fn a_tree_cut_twice_grown_again_has_the_leaves_it_had() {
    for (id, cuts) in [
        ("norway-spruce", [8.0, 5.0]),
        ("oregon-white-oak", [5.0, 3.5]),
        ("scots-pine", [6.0, 4.0]),
    ] {
        let mut family = presets::by_identity(id).unwrap();
        family.age = 25.0;
        println!("{id}");
        let tree = StandingTree::grow(family).unwrap();
        let [(parted, _), (again, _)] = cut(tree, 25.0, &cuts);
        assert!(parted.len() > 100);
        same(&parted, &again);
    }
}

/// A limb an earlier year cut bears on what stands of it what it bore. A limb
/// near the saw may bear a few leaves more or fewer: of 24 birches 22 keep to
/// `same`, the worst off by 5 leaves of 27,781.
#[test]
fn a_tree_cut_again_in_a_later_year_has_the_leaves_it_had() {
    let birch = |seed| {
        let mut family = birch(22.0);
        family.skeleton.seed = seed;
        let mut session = GrowthSession::begin(family).unwrap();
        session.grow_to(20.0).unwrap();
        session.cut_with(&above(3.46), &CutTool::CHAINSAW).unwrap();
        session.grow_to(22.0).unwrap();
        let tree = StandingTree::of(session, 22.0).unwrap();
        let [(parted, _), (again, _)] = cut(tree, 22.0, &[3.3]);
        let (new, lost) = (alone(&again, &parted, 1e-3), alone(&parted, &again, 1e-3));
        let few = 1.0 + (parted.len() / 500) as f64;
        let count = parted.len().abs_diff(again.len()) as f64;
        worst_of([count, new as f64 / few, lost as f64 / few])
    };
    over_seeds("a birch cut again", 24, 1.0, birch).holds(19, 8.0);
}

/// At its birthday a cherry is not in full leaf, and its wood stands higher by
/// the leaf that is not there. A cut takes some of that leaf, and what stays
/// keeps still. The cut is made on the tree as it hangs in summer, so a few
/// leaves near the saw go the other way.
#[test]
fn a_cherry_not_in_full_leaf_keeps_still_when_it_is_cut() {
    let mut family = presets::by_identity("yoshino-cherry").unwrap();
    family.age = 20.0;
    for (seed, height) in [(3, 2.63), (11, 2.34)] {
        family.skeleton.seed = seed;
        let tree = StandingTree::grow(family.clone()).unwrap();
        let [(parted, _), (again, _)] = cut(tree, 20.0, &[height]);
        let (new, lost) = (alone(&again, &parted, 1e-3), alone(&parted, &again, 1e-3));
        println!("{} leaves, {new} new, {lost} lost", parted.len());
        assert!(parted.len() > 100 && 50 * new < parted.len() && 20 * lost < parted.len());
    }
}

/// A branch that is given the lead bears its needles as a side branch until the
/// next year. As a leader it would lay some 20 of them elsewhere at once.
#[test]
fn a_new_leader_keeps_its_needles_for_the_year() {
    let mut family = presets::by_identity("norway-spruce").unwrap();
    (family.age, family.skeleton.seed) = (25.0, 3);
    for height in [2.34, 3.12, 4.68] {
        let tree = StandingTree::grow(family.clone()).unwrap();
        let [(parted, _), (again, _)] = cut(tree, 25.0, &[height]);
        let (new, lost) = (alone(&again, &parted, 1e-3), alone(&parted, &again, 1e-3));
        assert!(parted.len() > 5000);
        assert_eq!((new, lost), (0, 0), "cut at {height} m");
        let moved = |seed| {
            let mut family = family.clone();
            family.skeleton.seed = seed;
            let tree = StandingTree::grow(family).unwrap();
            let [(parted, _), (again, _)] = cut_at(tree, 25.0, &[height], laid);
            assert!(parted.len() > 1000);
            differ([&parted, &again], height)
        };
        over_seeds(&format!("needles over {height} m"), 24, 0.0, moved).holds(24, 0.0);
    }
}

/// Which limbs are too thick and shaded to bear a leaf is not told anew by a
/// cut that takes the last leafy one: this oak would put out 42 leaves.
#[test]
fn a_tree_cut_to_its_last_leaf_bears_none() {
    let mut family = presets::by_identity("oregon-white-oak").unwrap();
    (family.age, family.skeleton.seed) = (20.0, 11);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(20.0).unwrap();
    let whole = session.mesh_with_detail(20.0, pipeline::Detail::FULL, None);
    let leaves = &whole.unwrap().0.foliage.instances;
    let places = (0..leaves.len()).map(|k| leaves.position(k));
    let last = places.min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
    let sides = [Vec3::X, Vec3::Y, Vec3::Z, -Vec3::X, -Vec3::Y, -Vec3::Z].map(|n| {
        let at = last + n * 0.15;
        ([at.x, at.y, at.z], [n.x, n.y, n.z])
    });
    let around = Solid::from_world([0.0; 3], 0.0, &sides);
    let leaves = [above(last.y + 0.01), around].map(|region| {
        session.cut_with(&region, &CutTool::CHAINSAW).unwrap();
        let mesh = session.mesh_with_detail(20.0, pipeline::Detail::FULL, None);
        mesh.unwrap().0.foliage.instances.len()
    });
    assert!(leaves[0] > 0);
    assert_eq!(leaves[1], 0, "{} before", leaves[0]);
}

/// How many times as wide each face of `again` is as the likest of `parted`
/// at its place, where there is one, stubs left out.
fn widths(parted: &Curve, again: &Curve) -> Vec<f64> {
    let shown = sawn(parted);
    let of = |saw: &Saw| {
        let beside = shown
            .iter()
            .filter(|at| at.centre.distance(saw.centre) < 1e-3);
        let wide = beside.map(|was| saw.radius / was.radius);
        wide.min_by(|a, b| (a - 1.0).abs().total_cmp(&(b - 1.0).abs()))
    };
    let clear = sawn(again).into_iter().filter(|saw| !stub(again, saw));
    clear.filter_map(of).collect()
}

/// A twig sawn in its first internode is drawn from inside its limb. Between two
/// rings the shown face follows the curve of the whole twig, and a tree built
/// again the straight way, a few tenths of a millimetre off.
#[test]
fn a_sawn_twig_grown_again_is_as_thick_as_it_was() {
    for (id, age, height) in [
        ("weeping-willow", 15.0, 2.594),
        ("silver-birch", 20.0, 4.376),
        ("scots-pine", 25.0, 3.574),
    ] {
        let mut family = presets::by_identity(id).unwrap();
        (family.age, family.skeleton.seed) = (age, 11);
        let tree = StandingTree::grow(family).unwrap();
        let [(_, ends), (_, curve)] = cut(tree, age, &[height]);
        let (cut, wide) = (faces(&ends).len(), widths(&ends, &curve));
        let off = wide.iter().map(|w| (w - 1.0).abs()).fold(0.0, f64::max);
        println!("{id}: {} of {cut} faces, {off:.4} off at most", wide.len());
        assert!(cut > 20 && wide.len() + 3 >= cut, "{id}");
        assert!(off < 0.07, "{id}: {off}");
    }
}

/// A twig that stands under the saw keeps its stub and its face, though every
/// leaf of its limb went.
#[test]
fn every_twig_the_saw_met_shows_its_face() {
    for (id, age) in [
        ("silver-birch", 20.0),
        ("norway-spruce", 25.0),
        ("scots-pine", 25.0),
        ("weeping-willow", 15.0),
        ("european-beech", 25.0),
        ("oregon-white-oak", 30.0),
    ] {
        for (seed, part) in [(7, 0.5), (11, 0.35), (11, 0.7)] {
            let mut family = presets::by_identity(id).unwrap();
            (family.age, family.skeleton.seed) = (age, seed);
            let tree = StandingTree::grow(family).unwrap();
            let points = tree.mesh.curve.points.iter();
            let height = part * points.map(|p| p.centre.y).fold(0.0, f64::max);
            let [(_, ends), (_, curve)] = cut(tree, age, &[height]);
            let (cut, gone) = (faces(&ends).len(), missing(&ends, &curve));
            let gone: Vec<_> = gone.iter().map(|saw| (saw.centre, saw.radius)).collect();
            println!(
                "{id} {seed} at {height:.3}: {cut} faces, {} gone",
                gone.len()
            );
            assert!(cut > 0 && gone.is_empty(), "{id} {seed}: {gone:?}");
        }
    }
}

/// A side shoot is drawn from inside its bearer, and a saw may go through that
/// hidden part of it alone. It takes nothing then.
#[test]
fn a_shoot_the_saw_meets_inside_its_bearer_stays() {
    let mut family = birch(20.0);
    family.skeleton.seed = 22;
    let tree = StandingTree::grow(family).unwrap();
    let [(parted, _), (again, _)] = cut_at(tree, 20.0, &[3.46], laid);
    assert!(parted.len() > 1000);
    assert_eq!(differ([&parted, &again], 3.46), 0.0);
}

/// Leaves that stand on the limb's own wood, as a hawthorn's do. A cut sets the
/// limb's joints anew there.
#[test]
fn leaves_on_a_limb_s_own_wood_stay_where_the_saw_left_them() {
    let mut family = birch(20.0);
    family.canopy.cauline_stem_share = 0.9;
    for height in [3.0, 3.46, 3.6] {
        let tree = StandingTree::grow(family.clone()).unwrap();
        let [(parted, _), (again, _)] = cut(tree, 20.0, &[height]);
        assert!(parted.len() > 1000);
        let (is, lost) = (again.len(), alone(&parted, &again, 1e-3));
        println!("{} leaves, {is} again, {lost} lost", parted.len());
        assert!(is <= parted.len() && lost <= 10);
        let gone = |seed| {
            let mut family = family.clone();
            family.skeleton.seed = seed;
            let tree = StandingTree::grow(family).unwrap();
            let [(parted, _), (again, _)] = cut_at(tree, 20.0, &[height], laid);
            assert!(parted.len() > 1000);
            differ([&parted, &again], height)
        };
        over_seeds(&format!("leaves under {height} m"), 24, 0.0, gone).holds(24, 0.0);
    }
}

/// A tree drawn at twice its size is cut and built again like any other.
#[test]
fn a_tree_drawn_larger_is_cut_as_wide() {
    let mut family = birch(20.0);
    family.supernatural.enabled = true;
    family.supernatural.scale = 2.0;
    let tree = StandingTree::grow(family).unwrap();
    let [(parted, ends), (again, curve)] = cut(tree, 20.0, &[6.92]);
    same(&parted, &again);
    let wide = widths(&ends, &curve);
    let off = wide.iter().map(|w| (w - 1.0).abs()).fold(0.0, f64::max);
    assert!(wide.len() > 20 && off < 0.07, "{off} of {}", wide.len());
}

/// Half the leaves of a cut tree say by how much to enlarge them: by what
/// stands, and nothing that fell.
#[test]
fn half_the_leaves_of_a_cut_tree_stand_for_all_of_them() {
    let mut session = GrowthSession::begin(birch(20.0)).unwrap();
    session.grow_to(20.0).unwrap();
    session.cut_with(&above(1.3), &CutTool::CHAINSAW).unwrap();
    let drawn = |foliage_prefix| {
        let detail = pipeline::Detail {
            foliage_prefix,
            ..pipeline::Detail::FULL
        };
        let mesh = session.mesh_with_detail(20.0, detail, None).unwrap().0;
        let leaves = mesh.foliage.instances;
        (leaves.len(), f64::from(leaves.source_prefix))
    };
    let (all, _) = drawn(1.0);
    let (half, share) = drawn(0.5);
    println!("{half} leaves, {share} of {all}");
    assert!(half < all);
    assert!((half as f64 / share - all as f64).abs() < 1.5);
}

/// The crest of a drooping limb is all of it that the saw meets. The limb is
/// drawn round there, and a hair higher than its joints stand.
#[test]
fn a_limb_the_saw_grazes_falls_as_it_was_shown() {
    let mut family = presets::by_identity("norway-spruce").unwrap();
    (family.age, family.skeleton.seed) = (25.0, 11);
    for height in [2.683, 2.69] {
        let tree = StandingTree::grow(family.clone()).unwrap();
        let mut again = tree.session.clone();
        let [(parted, ends), (leaves, curve)] = cut(tree, 25.0, &[height]);
        // A shoot that hangs from a limb just under the saw is drawn from a foot
        // within that limb, which the saw may meet. It stands again.
        let (new, lost) = (alone(&leaves, &parted, 1e-3), alone(&parted, &leaves, 1e-3));
        println!("  {} leaves, {new} new, {lost} lost", parted.len());
        assert!(new <= parted.len() / 250 && lost == 0);
        let gone = missing(&ends, &curve);
        println!("  {} faces, {} gone", faces(&ends).len(), gone.len());
        assert!(gone.is_empty());
        let (region, tool) = (above(height), CutTool::CHAINSAW);
        assert!(again.cut_with(&region, &tool).unwrap().removed_carbon > 0.0);
        assert_eq!(again.cut_with(&region, &tool).unwrap(), Default::default());
    }
}

/// A cut at or under the root's collar is refused, and the tree stays whole.
#[test]
fn a_cut_that_leaves_no_tree_is_refused() {
    let mut palm = presets::by_identity("date-palm").unwrap();
    palm.age = 25.0;
    (palm.supernatural.enabled, palm.supernatural.scale) = (true, 0.5);
    for family in [birch(8.0), palm] {
        let age = family.age;
        let mut session = StandingTree::grow(family).unwrap().session;
        let leaves = |session: &GrowthSession| {
            let mesh = session.mesh_with_detail(age, pipeline::Detail::FULL, None);
            mesh.unwrap().0.foliage.instances.len()
        };
        let whole = leaves(&session);
        let around = Solid::cuboid([0.0; 3], 0.0, [0.0; 3], [1.0; 3], 0.0);
        // Round no more than the foot, which the trunk leaves within its own width.
        let foot = Solid::from_world([0.0; 3], 0.0, &[([0.0, 0.02, 0.0], [0.0, 1.0, 0.0])]);
        for region in [above(-1.0), above(0.0), around, foot] {
            let refused = session.cut_with(&region, &CutTool::CHAINSAW);
            assert_eq!(refused, Err(Error::InvalidInput("the cut leaves no tree")));
        }
        assert_eq!(leaves(&session), whole);
    }
}

/// A stump of a millimetre or two is cut again, or refused, or left as it is.
#[test]
fn a_sliver_of_a_stump_is_cut_again() {
    for scale in [1.0, 10.0] {
        for [first, second] in [[1.6e-3, 1.2e-3], [2.2e-3, 1.1e-3], [1.05e-3, 1e-3]] {
            let mut family = birch(8.0);
            (family.supernatural.enabled, family.supernatural.scale) = (true, scale);
            let mut session = StandingTree::grow(family).unwrap().session;
            for height in [first, second] {
                let cut = session.cut_with(&above(height), &CutTool::CHAINSAW);
                println!("scale {scale}, {height} m: {cut:?}");
                let refused = Err(Error::InvalidInput("the cut leaves no tree"));
                assert!(cut.is_ok() || cut == refused);
                // Less than the grower's sliver of wood would go.
                if (scale, height) == (10.0, 1.2e-3) {
                    assert_eq!(cut, Ok(Default::default()));
                }
            }
        }
    }
}

/// A palm cut a hair above the ground, which used to leave a stem of one joint,
/// is meshed.
#[test]
fn a_palm_cut_at_its_foot_can_be_meshed() {
    for scale in [1.0, 0.5] {
        let mut palm = presets::by_identity("date-palm").unwrap();
        palm.age = 25.0;
        (palm.supernatural.enabled, palm.supernatural.scale) = (true, scale);
        let mut session = StandingTree::grow(palm).unwrap().session;
        let cut = session.cut_with(&above(5e-5), &CutTool::CHAINSAW);
        assert!(cut.unwrap().removed_carbon > 0.0);
        let mesh = session.mesh_with_detail(25.0, pipeline::Detail::FULL, None);
        assert!(!mesh.unwrap().0.wood.unwrap().chunks.is_empty());
    }
}

/// A palm whose stem is cut within its crown loses the crown, the fronds that
/// hang below the cut too.
#[test]
fn a_palm_cut_through_its_crown_keeps_no_frond() {
    let mut palm = presets::by_identity("date-palm").unwrap();
    palm.age = 25.0;
    // Where the stem ends: leaf bases stand higher.
    let top = |tree: &StandingTree| {
        let curve = &tree.mesh.curve;
        let stem = curve.runs.iter().find(|run| run.parent == u32::MAX);
        curve.run_points(stem.unwrap()).last().unwrap().centre.y
    };
    for below in [0.1, 0.5] {
        let tree = StandingTree::grow(palm.clone()).unwrap();
        let height = top(&tree) - below;
        let hang = &tree.mesh.foliage.instances;
        let low = (0..hang.len()).filter(|&k| hang.position(k).y < height);
        println!(
            "{} of {} leaves hang below the cut",
            low.count(),
            hang.len()
        );
        let [(parted, _), (again, _)] = cut(tree, 25.0, &[height]);
        assert_eq!([parted.len(), again.len()], [0, 0], "{below} m below");
    }
}

/// Leaves along a palm's stem, with its crown and without: each falls by where
/// it stands on the stem.
#[test]
fn a_palm_leaved_along_its_stem_keeps_the_leaves_below_the_cut() {
    let mut palm = presets::by_identity("date-palm").unwrap();
    palm.age = 25.0;
    (palm.canopy.cauline, palm.canopy.shoot_radius) = (1.0, 1.0);
    for fronds in [palm.canopy.rosette_fronds, 0.0] {
        palm.canopy.rosette_fronds = fronds;
        let tree = StandingTree::grow(palm.clone()).unwrap();
        let stem = tree.mesh.curve.run_points(&tree.mesh.curve.runs[0]);
        println!("{fronds} fronds, {} leaves", tree.leaves.len());
        for share in [0.31, 0.5, 0.83] {
            let tree = StandingTree::grow(palm.clone()).unwrap();
            let height = stem.last().unwrap().centre.y * share;
            let [(parted, _), (again, _)] = cut(tree, 25.0, &[height]);
            let (stand, stood) = (parted.len(), again.len());
            println!("  {share}: {stand} leaves, {stood} again");
            assert!(stand > 1000 && stand == stood);
            // Two boxes of up to half a millimetre a step store one leaf.
            let near = 4e-3;
            let apart = [alone(&again, &parted, near), alone(&parted, &again, near)];
            assert_eq!(apart, [0, 0]);
        }
    }
}

/// Where each leaf was laid is told with the motion rig and without, and a
/// request for no leaves tells none.
#[test]
fn a_palm_tells_where_its_leaves_were_laid_without_the_motion_rig() {
    let mut palm = presets::by_identity("date-palm").unwrap();
    palm.age = 10.0;
    let laid = |motion, leaves| {
        let request = pipeline::Request {
            laid: true,
            motion,
            leaves,
            ..pipeline::Request::mesh()
        };
        let leaves = pipeline::build(&palm, request).unwrap().outputs.leaves;
        leaves.map(|l| (l.instances.len(), l.laid.unwrap_or_default()))
    };
    let (count, places) = laid(false, true).unwrap();
    assert!(count > 1000 && places.len() == count);
    assert!(laid(true, true).unwrap().1 == places);
    assert!(laid(false, false).is_none_or(|(_, places)| places.is_empty()));
}

#[test]
fn a_cut_tree_grown_again_has_the_dead_limbs_it_had() {
    let family = pine_with_dead_limbs();
    let height = 5.0;
    // Where each dead limb that stands below the cut ends.
    let ends = |curve: &Curve, stands: &dyn Fn(u32, Vec3) -> bool| -> Vec<Vec3> {
        let dead = curve.runs.iter().enumerate().filter(|(_, run)| run.dead);
        let end = dead.map(|(k, run)| (k as u32, curve.run_points(run).last().unwrap().centre));
        let below = end.filter(|&(k, p)| p.y < height - 0.05 && stands(k, p));
        below.map(|(_, p)| p).collect()
    };
    let mut tree = StandingTree::grow(family).unwrap();
    let tool = CutTool::CHAINSAW;
    let severed = tree.cut(&above(height), &tool).unwrap().unwrap();
    let shown = &tree.mesh.curve;
    let was = ends(shown, &|run, p| !severed.parting.takes(shown, run, p));
    tree.session.cut_with(&above(height), &tool).unwrap();
    let is = ends(&tree.session.drawn(50.0).unwrap().curve, &|_, _| true);
    let (new, lost) = (alone(&is, &was, 2e-3), alone(&was, &is, 2e-3));
    println!(
        "  {} dead limbs, {} again, {new} new, {lost} lost",
        was.len(),
        is.len()
    );
    assert!(was.len() > 5 && new == 0 && lost == 0);
}

fn pine_with_dead_limbs() -> Family {
    let mut family = presets::by_identity("scots-pine").unwrap();
    (family.age, family.skeleton.seed) = (50.0, 1);
    family.traits.form.dead_wood_years_per_cm = 8.0;
    family
}

/// How far along its bearer a dead limb is said to stand is where it stands, so
/// a cut just past it on the drawn tree leaves it, as it does in the grower.
#[test]
fn a_dead_limb_stands_as_far_along_its_bearer_as_it_is_drawn() {
    let session = StandingTree::grow(pine_with_dead_limbs()).unwrap().session;
    let curve = session.drawn(50.0).unwrap().curve;
    let mut told = 0;
    for run in curve.runs.iter().filter(|run| run.dead) {
        let bearer = &curve.runs[run.parent as usize];
        if bearer.dead {
            continue;
        }
        let foot = curve.run_points(run)[0];
        let place = curve.run_points(bearer).windows(2).map(|ends| {
            let way = ends[1].centre - ends[0].centre;
            let share = (foot.centre - ends[0].centre).dot(way) / way.dot(way).max(1e-18);
            let share = share.clamp(0.0, 1.0);
            let along = ends[0].along + (ends[1].along - ends[0].along) * share;
            let gap = foot.centre.distance(ends[0].centre + way * share);
            (gap, along, ends[0].radius)
        });
        let (_, along, radius) = place.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        // Its foot is drawn sunk into the bearer against its own way, which on a
        // steep limb is down along the bearer.
        let slack = 0.01 + 0.5 * radius;
        let off = (foot.along - along).abs();
        assert!(off < slack, "{off} m off at {along}, within {slack}");
        told += 1;
    }
    assert!(told > 5);
}

/// A saw put to a dead limb finds it, cuts it alone, and leaves a face with the
/// limb's own rings, which is there again when the tree is drawn anew.
#[test]
fn a_sawn_dead_limb_shows_its_own_rings_and_shows_them_again() {
    let faults = |seed| f64::from(u8::from(!rings_stay(seed)));
    over_seeds("a pine's dead limb", 24, 0.0, faults).holds(24, 0.0);
}

/// Whether the longest dead limb of the pine of `seed`, sawn half way, has the
/// same rings at the same place when it is drawn anew.
fn rings_stay(seed: u32) -> bool {
    let mut family = pine_with_dead_limbs();
    family.skeleton.seed = seed;
    let mut tree = StandingTree::grow(family).unwrap();
    let curve = &tree.mesh.curve;
    let long = |run: &&crate::surface::CurveRun| {
        let points = curve.run_points(run);
        points[0].centre.distance(points.last().unwrap().centre)
    };
    let dead = curve.runs.iter().filter(|run| run.dead);
    let limb = dead.max_by(|a, b| long(a).total_cmp(&long(b))).unwrap();
    let points = curve.run_points(limb);
    let half = points.len() / 2;
    let middle = points[half].centre;
    let way = (middle - points[half - 1].centre).normalized();
    // The outer half of it, and little else.
    let around = |p: Vec3, facing: Vec3| ([p.x, p.y, p.z], [facing.x, facing.y, facing.z]);
    let side = way.cross(Vec3::new(0.0, 1.0, 0.0)).normalized();
    let faces = [
        around(middle, way * -1.0),
        around(middle + side * 0.2, side),
        around(middle - side * 0.2, side * -1.0),
    ];
    let region = Solid::from_world([0.0; 3], 0.0, &faces);

    let segments = tree.session.inner.arena().segs.len() as u32;
    let eye = middle + side * 0.05;
    let [eye, ray] = [eye, side * -1.0].map(|v| [v.x, v.y, v.z]);
    let hit = tree.session.pick_wood(eye, ray, 0.0).unwrap().unwrap();
    assert!(hit.segment >= segments, "{hit:?} of {segments}");

    let tool = CutTool::CHAINSAW;
    let severed = tree.cut(&region, &tool).unwrap().unwrap();
    let done = tree.session.cut_with(&region, &tool).unwrap();
    assert!(done.severed > 0);
    let again = tree.session.drawn(50.0).unwrap().curve;
    let near = |curve: &Curve| {
        let mut saws = sawn(curve);
        saws.sort_by(|a, b| {
            a.centre
                .distance(middle)
                .total_cmp(&b.centre.distance(middle))
        });
        let saw = saws[0];
        (saw.centre, curve.face_of(saw).unwrap().clone())
    };
    let ((was_at, was), (is_at, is)) = (near(&severed.limbs), near(&again));
    let there = was_at.distance(is_at) < 5e-3 && is_at.distance(middle) < 0.05;
    let own = is.rings.len() > 3 && is.sawn == is.rings.len();
    let same = (was.rings, was.wood, was.seed) == (is.rings, is.wood, is.seed);

    // The saw put to the same place takes nothing more.
    let more = tree.session.cut_with(&region, &tool).unwrap();
    assert_eq!(more.severed, 0);
    there && own && same
}

/// A saw less than a sliver over a joint leaves nothing of the piece above it.
/// The face shows the rings of the piece below, at once and after, and the limb
/// ends where the saw met it. A sliver is one of the wood before its scale: at
/// half the size the same saw may leave some of the piece above.
#[test]
fn a_cut_a_hair_past_a_joint_shows_the_wood_that_stays() {
    for (scale, over) in [(1.0, 5e-5), (0.5, 7.5e-5), (0.5, 2.5e-5), (2.0, 1.5e-4)] {
        past_the_joints(scale, over);
    }
}

fn past_the_joints(scale: f64, over: f64) {
    let mut family = birch(20.0);
    (family.supernatural.enabled, family.supernatural.scale) = (true, scale);
    let mut session = GrowthSession::begin(family.clone()).unwrap();
    session.grow_to(20.0).unwrap();
    let pieces = super::DrawnWood::of(&session).unwrap().pick;
    let stem = pieces.pieces().iter().filter(|p| p.to == 1.0);
    let joints: Vec<_> = stem.take(8).map(|p| (p.a, p.b)).collect();
    assert_eq!(joints.len(), 8);
    for (a, b) in joints {
        let way = Vec3::new(b[0] - a[0], b[1] - a[1], b[2] - a[2]).normalized();
        let at = Vec3::new(b[0], b[1], b[2]) + way * over;
        let mut tree = StandingTree::grow(family.clone()).unwrap();
        let tool = CutTool::CHAINSAW;
        let region = Solid::from_world(
            [0.0; 3],
            0.0,
            &[([at.x, at.y, at.z], [-way.x, -way.y, -way.z])],
        );
        let severed = tree.cut(&region, &tool).unwrap().unwrap();
        let shown = &severed.limbs;
        for (run, end) in shown.runs.iter().zip(&severed.parting.ends) {
            let last = shown.run_points(run).last().unwrap();
            assert!(
                last.centre.distance(end.centre) < 1e-9,
                "scale {scale}, at {at:?}"
            );
            assert!(
                (last.radius - end.radius).abs() < 1e-9,
                "scale {scale}, at {at:?}"
            );
        }
        tree.session.cut_with(&region, &tool).unwrap();
        let again = tree.session.drawn(20.0).unwrap().curve;
        let face = |curve: &Curve| {
            let near = |s: &&Saw| s.centre.distance(at) < 0.1 && curve.face_of(s).is_some();
            let saw = curve.saws.iter().filter(near);
            let saw = saw.max_by(|a, b| a.radius.total_cmp(&b.radius)).unwrap();
            let face = curve.face_of(saw).unwrap();
            (face.rings.clone(), face.wood, face.seed)
        };
        assert_eq!(face(shown), face(&again), "scale {scale}, at {at:?}");
    }
}
