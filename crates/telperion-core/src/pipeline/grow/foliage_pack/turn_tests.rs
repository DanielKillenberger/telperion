//! The leaves of an evergreen over the days its buds open: a year's leaf comes
//! and goes by degree.
use super::{key_mix, TAG_LEAF};
use crate::{
    mesh::GrowthSession,
    pipeline::{
        clothe, drawn,
        grow::{budburst::opening, environment_tests::beyond, SeasonPose},
        stage, Detail, Inputs, Request,
    },
    presets::Preset,
};
use std::collections::{BTreeMap, BTreeSet};

/// The area of each leaf of `session` in `season`, by its key, in whole ones: of
/// a shoot the saw went through, what stands of its length.
fn leaves(session: &GrowthSession, season: SeasonPose) -> BTreeMap<u64, f64> {
    let (f, mut tree) = session.tree_at_season(season, Detail::FULL, None).unwrap();
    let inputs = Inputs::grown(&f, &tree);
    clothe(&mut tree, &inputs, Request::drawn()).unwrap();
    let plan = stage::prepare(&tree, &inputs.plan, Request::drawn(), true).unwrap();
    let carried = tree.carried.as_ref().unwrap();
    let (mut keys, mut owners, mut laid) = (Vec::new(), Vec::new(), Vec::new());
    let placed = drawn::carried_sprays(
        &tree,
        carried,
        &inputs.plan,
        &plan,
        1.,
        Some(&mut owners),
        None,
        None,
        Some(&mut keys),
        Some(&mut laid),
    )
    .unwrap();
    let ends: BTreeSet<u32> = tree.past.iter().map(|end| end.0).collect();
    let areas = placed.leaves.iter().zip(&owners).zip(&laid);
    let areas = areas.map(|((&leaf, on), &[x, y, z])| {
        let size = placed.reference.scale(leaf);
        let left = tree.nodes[*on as usize]
            .position
            .distance(crate::math::Vec3 {
                x: x.into(),
                y: y.into(),
                z: z.into(),
            });
        let long = plan.axis.shoot.length * size;
        let sawn = ends.contains(on) && left < long;
        (size / carried.scale).powi(2) * if sawn { left / long } else { 1. }
    });
    keys.into_iter().zip(areas).collect()
}

/// The share of the leaves that come, go or change by a quarter of their area
/// between two days. A limb that dies drops all it has: those are `gone`.
fn sudden(before: &BTreeMap<u64, f64>, after: &BTreeMap<u64, f64>, gone: &BTreeSet<u64>) -> f64 {
    let of = |leaves: &BTreeMap<u64, f64>, key| leaves.get(key).copied().unwrap_or(0.);
    let keys: BTreeSet<_> = before.keys().chain(after.keys()).collect();
    let stand = keys.into_iter().filter(|key| !gone.contains(key));
    let moved = stand.filter(|key| (of(before, key) - of(after, key)).abs() > 0.25);
    moved.count() as f64 / before.len() as f64
}

/// Every key a leaf can have on the limbs of `session` in `season`.
fn limbs(session: &GrowthSession, season: SeasonPose) -> BTreeSet<u64> {
    let (_, tree) = session.tree_at_season(season, Detail::FULL, None).unwrap();
    let limbs = tree.carried.unwrap().bearers.into_iter();
    limbs
        .flat_map(|b| (0..500).map(move |slot| key_mix(b.seg_key, TAG_LEAF, slot, 0)))
        .collect()
}

#[test]
fn an_evergreen_s_leaves_do_not_blink_as_its_buds_open() {
    for seed in 1..=3 {
        let mut f = Preset::ScotsPine.parameters();
        (f.age, f.skeleton.seed) = (14., seed);
        let mut session = GrowthSession::begin(f.clone()).unwrap();
        let turn = 12. + opening(&f.bloom) - f.bloom.phase(0.);
        let mut on = |day: f64| {
            session.grow_to(turn + day).unwrap();
            let season = session.season_pose(turn + day).unwrap();
            let all = SeasonPose {
                leaf_in: 1.,
                ..season
            };
            let at_once = leaves(&session, all);
            let years = session.committed();
            let limbs = limbs(&session, season);
            (leaves(&session, season), limbs, at_once, years)
        };
        let (closed, had, _, before) = on(-1e-6);
        let (open, has, at_once, after) = on(1e-6);
        assert_eq!(after, before + 1, "the buds opened between");
        let gone = had.difference(&has).copied().collect();
        let turned = sudden(&closed, &open, &gone);
        let without = sudden(&closed, &at_once, &gone);
        println!("{seed}: {turned:.4} of the leaves, {without:.4} were the year's there at once");
        assert!(turned < 0.01, "{turned} of the leaves blink");
        assert!(without > 0.1, "the year brings {without}");
        for day in [0.02, 0.06, 0.1, 0.15] {
            let (was, is) = (on(day).0, on(day + 1e-5).0);
            let moved = sudden(&was, &is, &BTreeSet::new());
            assert!(moved < 0.01, "{moved} of the leaves blink at {day}");
        }
    }
}

/// The leaf area of each limb of `session` `at` an age, in whole shoots.
fn by_limb(session: &mut GrowthSession, at: f64) -> BTreeMap<u64, f64> {
    session.grow_to(at).unwrap();
    let season = session.season_pose(at).unwrap();
    let leaves = leaves(session, season);
    let (_, tree) = session.tree_at_season(season, Detail::FULL, None).unwrap();
    let limbs = tree.carried.unwrap().bearers.into_iter();
    let shoots = |limb| (0..500).map(move |slot| key_mix(limb, TAG_LEAF, slot, 0));
    limbs
        .map(|b| (b.seg_key, shoots(b.seg_key)))
        .map(|(limb, keys)| (limb, keys.filter_map(|key| leaves.get(&key)).sum()))
        .collect()
}

#[test]
fn a_limb_sawn_in_summer_keeps_its_leaves_as_the_buds_open() {
    let mut sums = [0.; 3];
    for seed in 1..=12 {
        let mut f = Preset::ScotsPine.parameters();
        (f.age, f.skeleton.seed) = (14., seed);
        let mut session = GrowthSession::begin(f.clone()).unwrap();
        let turn = 12. + opening(&f.bloom) - f.bloom.phase(0.);
        let whole = by_limb(&mut session, turn - 0.5);
        session.cut(&beyond(0.4)).unwrap();
        let closed = by_limb(&mut session, turn - 1e-6);
        let open = by_limb(&mut session, turn + 1e-6);
        // The limbs the saw left some of, and that live on.
        let sawn = |limb: &&u64| (0.05..0.95).contains(&(closed[*limb] / whole[*limb]));
        for limb in closed
            .keys()
            .filter(sawn)
            .filter(|limb| open.contains_key(limb))
        {
            let had = [&whole, &closed, &open].map(|of| of[limb]);
            sums = [0, 1, 2].map(|i| sums[i] + had[i]);
        }
    }
    let [whole, closed, open] = sums;
    println!("{whole:.0} shoots whole, {closed:.1} as sawn, {open:.1} as the buds open");
    assert!(closed > 100., "{closed} shoots on sawn limbs");
    // A new shoot on what the saw left of a length is smaller all round, so it
    // has less leaf than stood there of the old one.
    let kept = open / closed;
    assert!((0.75..1.05).contains(&kept), "{closed} became {open}");
}
