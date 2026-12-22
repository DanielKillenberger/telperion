use super::{super::traits::ModelConstants, *};
use crate::presets::Preset;

/// Fewer segments, the same leaf, and every copy hung somewhere.
#[test]
fn a_count_keeps_the_leaf_and_holds_fewer_segments() {
    let family = Preset::SilverBirch.parameters();
    let mut session = session(&family, Counting::RESOLVED);
    session.grow_to(30);
    let mut arena = session.arena().clone();
    let leaf = |a: &Arena| {
        let live = (0..a.segs.len()).filter(|&i| a.segs[i].alive());
        live.fold((0.0, 0), |(sum, n), i| {
            (sum + a.copies(i) * a.seg_leaf_area(i), n + 1)
        })
    };
    let before = leaf(&arena);
    assert!(gather(
        &mut arena,
        &Counting::boughs(2.0),
        30,
        session.traits()
    ));
    let after = leaf(&arena);
    assert!(
        (after.0 / before.0 - 1.0).abs() < 1e-9,
        "{before:?} {after:?}"
    );
    assert!(after.1 * 10 < before.1 * 9, "{before:?} {after:?}");
    let (of, lists) = places(&arena);
    for (i, &list) in of
        .iter()
        .enumerate()
        .filter(|(i, _)| arena.segs[*i].alive())
    {
        let hung: f64 = lists[list as usize].iter().map(|p| p.1).sum();
        assert!((hung - arena.copies(i)).abs() < 1e-6 * hung);
    }
}

/// Today's grower and a session that is told to count nothing are one.
#[test]
fn counting_nothing_grows_the_same_tree() {
    let family = Preset::EuropeanBeech.parameters();
    let mut counted = session(&family, Counting::boughs(0.0));
    let mut plain = GrowthSession::begin(
        family.traits.to_traits(),
        ModelConstants::default(),
        u64::from(family.skeleton.seed),
    );
    counted.grow_to(20);
    plain.grow_to(20);
    let key = |s: &GrowthSession| -> Vec<(u64, u64)> {
        let all = s.arena().segs.iter();
        all.map(|s| (s.key, s.section.to_bits())).collect()
    };
    assert_eq!(key(&counted), key(&plain));
    assert!(counted.arena().counts.is_empty());
}
