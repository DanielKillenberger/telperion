use super::*;
use crate::pipeline::foliage::CanopyParams;

const SHOOT: f64 = 0.14;

fn canopy() -> CanopyParams {
    CanopyParams {
        upward: 0.,
        outward: 0.,
        ..Default::default()
    }
}

fn law(canopy: &CanopyParams, appress: f64, flatten: f64, opposite: f64) -> FanLaw<'_> {
    FanLaw {
        canopy,
        appress,
        flatten,
        opposite,
    }
}

/// Every leaf of a shoot that had `n` before it forked.
fn grown(leaf: f64, n: f64, law: &FanLaw) -> Option<(Forks, Vec<Leaf>)> {
    let forks = Forks::new(SHOOT, leaf, n, 1., law)?;
    let leaves = (0..forks.seats.len())
        .map(|s| forks.leaf(s, law))
        .filter(|l| l.size > 1e-6)
        .collect();
    Some((forks, leaves))
}

/// How wide the leaves' feet spread across the shoot, and out of its plane.
fn spread(leaves: &[Leaf]) -> (f64, f64) {
    let over = |of: fn(&Leaf) -> f64| {
        let all = leaves.iter().map(of);
        all.clone().fold(f64::MIN, f64::max) - all.fold(f64::MAX, f64::min)
    };
    (over(|l| l.origin.x), over(|l| l.origin.z))
}

#[test]
fn paired_scales_fork_as_single_ones_do() {
    let canopy = canopy();
    let of = |opposite| grown(0.003, 100., &law(&canopy, 0.92, 1., opposite)).unwrap();
    let ((_, alone), (_, paired)) = (of(0.), of(1.));
    let (wide, deep) = spread(&paired);
    assert!(wide > 0.4 * SHOOT, "{wide} m across");
    assert!(deep < 0.4 * wide, "{deep} m deep on {wide} m");
    assert!((wide - spread(&alone).0).abs() < 0.003);
    assert!(alone.len().abs_diff(paired.len()) <= BRANCHES);
}

#[test]
fn a_pair_stands_on_one_foot_and_the_next_across_it() {
    let canopy = canopy();
    let law = law(&canopy, 0.92, 0., 1.);
    let forks = Forks::new(SHOOT, 0.004, 100., 1., &law).unwrap();
    // The foot of a leaf, and the way it leans from the shoot at its own foot.
    let leaf = |number: usize| {
        let on = |s: &Seat| s.branch == 0 && s.number == number;
        let leaf = forks.leaf(forks.seats.iter().position(on).unwrap(), &law);
        let away = Vec3::new(leaf.dir.x, 0., leaf.dir.z);
        (leaf.origin, away.normalized())
    };
    for pair in 0..12 {
        let [(a, left), (b, right), (_, next)] = [0, 1, 2].map(|k| leaf(2 * pair + k));
        assert!(a.distance(b) < 1e-12);
        assert!(left.dot(right) < -0.8, "{left:?} {right:?}");
        assert!(left.dot(next).abs() < 0.6, "{left:?} {next:?}");
    }
}

#[test]
fn a_shoot_that_is_not_flat_forks_all_round() {
    let canopy = canopy();
    let of = |flatten| {
        let law = law(&canopy, 0.4, flatten, 0.);
        spread(&grown(0.006, 100., &law).unwrap().1)
    };
    let mut last = of(0.);
    assert!(last.0 > 0.4 * SHOOT && last.1 > 0.4 * SHOOT, "{last:?}");
    // It lies down by degree.
    for step in 1..=50 {
        let now = of(f64::from(step) / 50.);
        assert!((now.0 - last.0).abs() < 0.006 && (now.1 - last.1).abs() < 0.006);
        last = now;
    }
    assert!(last.1 < 0.4 * last.0, "{last:?}");
}

#[test]
fn leaves_follow_the_length_of_the_branches_over_their_own() {
    let canopy = canopy();
    let law = law(&canopy, 0.92, 0.9, 1.);
    for leaf in [0.001, 0.002, 0.003] {
        let (forks, leaves) = grown(leaf, 100., &law).unwrap();
        let long: f64 = forks.branches.iter().map(|b| b.length).sum();
        let due = long / (OVERLAP * leaf);
        let n = leaves.len() as f64;
        assert!((n - due).abs() <= 3. * BRANCHES as f64, "{n} for {due}");
    }
}

/// Where a shoot has more leaves than cover its branches, they stand closer.
#[test]
fn a_shoot_loses_no_leaf_by_forking() {
    let canopy = canopy();
    let law = law(&canopy, 0.3, 0., 0.);
    for leaf in [0.008, 0.010, 0.012, 0.014] {
        let n = grown(leaf, 144., &law).map_or(144, |(_, l)| l.len());
        assert!(n >= 144, "{n} leaves of {leaf} m");
    }
}

/// As its leaves lengthen a branch draws back into its bud, and a monkey
/// puzzle's shoot has none.
#[test]
fn branches_draw_back_by_degree_as_leaves_lengthen() {
    let canopy = canopy();
    let law = law(&canopy, 0.92, 0.5, 0.);
    let out = |leaf: f64| -> f64 {
        let forks = Forks::new(SHOOT, leaf, 100., 1., &law);
        forks.map_or(0., |f| f.branches[1..].iter().map(|b| b.length).sum())
    };
    let mut last = out(0.002);
    for step in 21..=350 {
        let now = out(f64::from(step) * 1e-4);
        assert!(now <= last + 1e-12 && last - now < 0.02, "{last} to {now}");
        last = now;
    }
    assert_eq!(last, 0.);
}

#[test]
fn no_two_branches_are_alike() {
    let first: Vec<Fork> = (0..FIRST).map(fork).collect();
    for (k, a) in first.iter().enumerate() {
        for b in &first[k + 1..] {
            let (long, wide) = (a.share / b.share, a.angle / b.angle);
            assert!((long - 1.).abs() > 0.01 || (wide - 1.).abs() > 0.01);
        }
    }
}
