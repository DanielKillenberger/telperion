//! Which twigs a tree has between bud burst and summer: where it is cut, saved
//! and taken up again, before its first spring, and without a flower.
use super::winter_tests::{fruiting, grown};
use crate::{
    family::Family,
    mesh::{GrowthSession, RestingSession},
    presets::Preset,
    Solid,
};

/// A box across the crown that ends most of its twigs and no trunk.
fn crown() -> Solid {
    Solid::cuboid([0.; 3], 0., [1.4, 1., 0.], [1., 1., 1.], 0.)
}

/// `session` as another worker takes it up from what `saved` leaves of it.
fn reopened(session: GrowthSession, saved: impl Fn(&mut Vec<u8>)) -> GrowthSession {
    let family = session.family().clone();
    let mut state = RestingSession::new(session).carried().unwrap();
    saved(&mut state);
    let mut taken = RestingSession::taken(family, &state).unwrap();
    taken.wake().unwrap().clone()
}

/// In spring the first cut meets last summer's twigs, before the tree is saved
/// and after, and so does the next.
#[test]
fn a_tree_taken_up_in_spring_is_cut_as_the_one_that_stayed() {
    let mut f = fruiting(Preset::NorwaySpruce, 12., 0.5);
    f.bloom.budburst = 0.26;
    let mut stays = GrowthSession::begin(f).unwrap();
    stays.grow_to(10.75).unwrap();
    let mut goes = reopened(stays.clone(), |_| {});
    let told = [&mut stays, &mut goes].map(|tree| tree.cut(&crown()).unwrap());
    assert!(told[0].removed_carbon > 0.);
    assert_eq!(told[0], told[1]);
    for at in [10.75, 11.] {
        let [a, b] = [&mut stays, &mut goes].map(|tree| {
            tree.grow_to(at).unwrap();
            tree.drawn(at).unwrap()
        });
        assert!(a.curve == b.curve, "wood at {at}");
        assert!(a.foliage.instances == b.foliage.instances, "leaves at {at}");
    }
}

/// A tree saved before the day was is opened still, as of its family's age.
#[test]
fn a_tree_saved_without_its_day_is_taken_up() {
    let f = fruiting(Preset::NorwaySpruce, 8., 0.5);
    let mut stays = GrowthSession::begin(f).unwrap();
    stays.grow_to(8.).unwrap();
    let mut goes = reopened(stays.clone(), |state| state.truncate(state.len() - 8));
    let told = [&mut stays, &mut goes].map(|tree| tree.cut(&crown()).unwrap());
    assert_eq!(told[0], told[1]);
    assert!(stays.drawn(8.).unwrap().curve == goes.drawn(8.).unwrap().curve);
}

/// A seedling whose first buds are not grown yet has no summer to remember.
#[test]
fn a_seedling_is_drawn_in_its_first_spring() {
    let mut f = Preset::SilverBirch.parameters();
    (f.age, f.bloom.budburst) = (1., 0.26);
    (f.bloom.display_phase, f.bloom.season_advance) = (0., 0.);
    let mut session = GrowthSession::begin(f).unwrap();
    for at in [0.1, 0.3, 0.9] {
        assert_eq!(session.grow_to(at).unwrap(), 0);
        assert!(session.drawn(at).unwrap().bounds.max.y > 0., "{at}");
    }
}

/// Without a flower the rows of its fruit change nothing: not the tree, not
/// what a cut of it takes, nor what it remembers.
#[test]
fn fruit_rows_leave_a_tree_without_flowers_as_it_is() {
    let bare = |fruit_set: f64| -> Family {
        let mut f = fruiting(Preset::NorwaySpruce, 9., 0.5);
        let b = &mut f.bloom;
        (b.budburst, b.opens, b.fruit_set) = (0.26, 0.6, fruit_set);
        (b.flowering, b.lateral_flowering, b.old_wood_flowering) = (0., 0., 0.);
        f
    };
    assert!(grown(&bare(0.)).1.curve == grown(&bare(1.)).1.curve);
    let [none, all] = [0., 1.].map(|fruit_set| {
        let mut tree = GrowthSession::begin(bare(fruit_set)).unwrap();
        tree.step_to(8.).unwrap();
        tree.step_to(9.).unwrap();
        let told = tree.cut(&crown()).unwrap();
        (told, tree.drawn(9.).unwrap().curve)
    });
    assert!(none.0.removed_carbon > 0. && none == all);
}
