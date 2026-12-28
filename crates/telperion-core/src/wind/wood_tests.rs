//! What the solver makes of wood built by hand: which branches are limbs, and
//! how one past them wakes (`pushing-moves-branches-not-only-twigs`).
use super::{Contact, WindSolver, MAX_LIMBS};
use crate::{
    math::Vec3,
    motion::MotionRig,
    surface::{Bounds, Curve, CurvePoint, CurveRun},
};

/// Wood of straight runs, each `(parent, base, tip, radius)`.
fn sticks(runs: &[(u32, Vec3, Vec3, f64)]) -> Curve {
    let mut curve = Curve::default();
    for &(parent, base, tip, radius) in runs {
        let first = curve.points.len() as u32;
        curve.points.extend((0..5).map(|k| CurvePoint {
            centre: base + (tip - base) * (f64::from(k) / 4.0),
            radius,
            along: 0.0,
            normal: Vec3::new(1.0, 0.0, 0.0),
            binormal: Vec3::new(0.0, 0.0, 1.0),
            sky_visibility: 1.0,
        }));
        curve.runs.push(CurveRun {
            first,
            count: 5,
            trunk: false,
            aerial: false,
            cut: false,
            dead: false,
            fibre: false,
            root: false,
            parent,
            section: None,
            largest_radius: radius,
        });
    }
    curve
}

fn solver_of(curve: &Curve, mut s: WindSolver) -> WindSolver {
    let (min, max) = (Vec3::new(-1.0, 0.0, -1.0), Vec3::new(41.0, 3.0, 1.0));
    s.set_tree(curve, MotionRig::default(), Bounds { min, max }, None, None);
    s
}

/// The last place among a tree's own limbs goes, between branches as
/// prominent, to the one whose wood comes first, whatever bears it.
#[test]
fn equal_branches_are_chosen_in_the_order_of_their_wood() {
    let at = |x: f64, y: f64| Vec3::new(x, y, 0.0);
    let mut runs = vec![(u32::MAX, at(0.0, 0.0), at(0.0, 3.0), 0.1)];
    let boughs = 1..MAX_LIMBS as u32 - 1;
    runs.extend(boughs.map(|_| (0, at(0.0, 1.0), at(1.0, 1.0), 0.02)));
    // Its second bough's shoot first, then its first bough's.
    runs.push((2, at(1.0, 1.0), at(1.0, 1.5), 0.01));
    runs.push((1, at(1.0, 1.0), at(1.0, 1.5), 0.01));
    let (early, late) = (runs.len() - 2, runs.len() - 1);
    for solver in [WindSolver::default(), WindSolver::waking()] {
        let s = solver_of(&sticks(&runs), solver);
        assert_eq!(s.limb_count(), MAX_LIMBS);
        assert_ne!(s.limb_of(early), s.limb_of(2), "the first has its own");
        assert_eq!(s.limb_of(late), s.limb_of(1), "the second rides its bough");
    }
}

/// A stem of its own past the tree's own limbs bends under a hand as any
/// branch does, and goes back to rest.
#[test]
fn a_stem_past_the_own_limbs_bends_and_comes_back() {
    let stem = |k: u32| {
        let foot = Vec3::new(0.1 * f64::from(k), 0.0, 0.0);
        (u32::MAX, foot, foot + Vec3::Y * 2.0, 0.01)
    };
    let curve = sticks(&(0..400).map(stem).collect::<Vec<_>>());
    let mut s = solver_of(&curve, WindSolver::waking());
    let rest = s.poses().to_vec();
    s.set_contacts(&[Contact::new([39.9, 1.2, 0.0], 0.3, [0.0, 0.0, 1.0]).unwrap()]);
    (1..=20).for_each(|k| s.advance(k as f32 / 60.0, 0.0, 0.0, 0.0));
    assert!(s.limb_count() > MAX_LIMBS, "it wakes");
    let tip = s.deform(s.limb_of(399), [39.9, 2.0, 0.0]).unwrap().0;
    assert!(tip[2] > 0.05, "its tip leans {:.3} m", tip[2]);
    s.set_contacts(&[]);
    (21..=3600).for_each(|k| s.advance(k as f32 / 60.0, 0.0, 0.0, 0.0));
    assert_eq!(s.poses(), rest);
    assert!(!s.running(), "at rest no pose is a step's");
}

/// A tree set while another is under the hand takes nothing from it: its poses
/// are its own at rest, no step's, until it is stepped itself.
#[test]
fn a_tree_set_under_a_hand_starts_from_its_own_rest() {
    let at = |x: f64, y: f64| Vec3::new(x, y, 0.0);
    let old = sticks(&[(u32::MAX, at(0.0, 0.0), at(0.0, 2.0), 0.01)]);
    let new = sticks(&[(u32::MAX, at(0.5, 0.0), at(0.5, 2.5), 0.02)]);
    let mut s = solver_of(&old, WindSolver::waking());
    assert!(!s.running());
    let hand = [Contact::new([0.0, 1.2, 0.0], 0.3, [0.0, 0.0, 1.0]).unwrap()];
    s.set_contacts(&hand);
    (1..=20).for_each(|k| s.advance(k as f32 / 60.0, 0.0, 0.0, 0.0));
    assert!(s.running());
    let s = solver_of(&new, s);
    assert!(!s.running() && !s.touched());
    assert_eq!(s.poses(), solver_of(&new, WindSolver::waking()).poses());
}

/// A branch cut half way gives to a push as the half that is left: on even
/// wood a quarter as far, for it turns by the square of its length.
#[test]
fn a_cut_branch_gives_as_the_wood_it_has_left() {
    let at = |x: f64, y: f64| Vec3::new(x, y, 0.0);
    let runs = [
        (u32::MAX, at(0.0, 0.0), at(0.0, 3.0), 0.1),
        (0, at(0.0, 1.0), at(2.0, 1.0), 0.02),
    ];
    let mut s = solver_of(&sticks(&runs), WindSolver::default());
    let whole = s.limbs[1].give;
    s.isolate_limbs(&[1], Some((1, 0.5))).unwrap();
    let share = s.limbs[1].give / whole;
    assert!((share - 0.25).abs() < 1e-3, "it gives {share:.3} as far");
}
