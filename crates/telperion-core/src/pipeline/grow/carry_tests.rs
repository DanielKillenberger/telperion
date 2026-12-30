use super::super::arena::compute_arena_stocks;
use super::super::environment_tests::{above, height};
use super::super::ModelConstants;
use super::*;
use crate::presets::{Family, Preset, CATALOGUE};

const SEED: u64 = 7;

fn begin(family: &Family) -> GrowthSession {
    GrowthSession::begin(family.traits.to_traits(), ModelConstants::default(), SEED)
}

/// `tree` as another worker takes it up from its bytes and its family.
fn handed_over(mut tree: GrowthSession, family: &Family) -> GrowthSession {
    let small = Small::take(&mut tree).unwrap();
    let bytes = write(&tree, &small).unwrap();
    let mut taken = begin(family);
    let small = read(&mut taken, &mut bytes.as_slice()).unwrap();
    small.give(&mut taken).unwrap();
    taken
}

/// A neighbour that moves a little every year.
fn neighbour(year: u32) -> Vec<ExternalCanopy> {
    let crown = CrownSummary {
        center: [0., 0., 3.],
        radius: 2.,
        half_height: 2.5,
        leaf_area: 40.,
        extinction_k: 0.5,
    };
    let at = [4. + 0.01 * f64::from(year), 0., 1.];
    vec![ExternalCanopy::from_world([0.; 3], 0.3, at, 1.1, crown)]
}

/// Grows one tree that stays and one that is handed over every year, and
/// returns it.
fn grown_both_ways(name: &str, family: &Family, years: u32) -> GrowthSession {
    let mut stays = begin(family);
    let mut goes = handed_over(begin(family), family);
    for year in 1..=years {
        for tree in [&mut stays, &mut goes] {
            tree.set_external_canopies(neighbour(year));
            tree.grow_to(year);
        }
        assert!(stays.state() == goes.state(), "{name} {year}");
        goes = handed_over(goes, family);
        assert!(stays.state() == goes.state(), "{name} {year}, handed over");
    }
    goes
}

#[test]
fn a_tree_handed_over_every_year_is_the_tree_that_stayed() {
    for (_, preset, ..) in CATALOGUE {
        let family = Preset::from_id(preset).unwrap().parameters();
        grown_both_ways(preset, &family, 26);
    }
}

/// What no shipped species holds: stored water, the scars on such wood and
/// the frames aerial roots hang from.
#[test]
fn a_tree_of_every_organ_is_handed_over_whole() {
    let mut family = Preset::OregonWhiteOak.parameters();
    family.traits.wood.storage_parenchyma = 6.;
    family.traits.roots.adventitious_rooting = 1.;
    let tree = grown_both_ways("every organ", &family, 40);
    let arena = tree.arena();
    assert!(!arena.storage.is_empty(), "no stored water");
    assert!(!arena.scars.is_empty(), "no scar");
    assert!(!arena.root_frames.is_empty(), "no root frame");
}

#[test]
fn a_cut_tree_is_handed_over_with_its_wounds() {
    for preset in [Preset::OregonWhiteOak, Preset::JapaneseMaple] {
        let family = preset.parameters();
        let cut = || {
            let mut tree = begin(&family);
            tree.grow_to(20);
            let region = above(0.6 * height(&tree));
            tree.cut(&region, &family.canopy).unwrap();
            tree
        };
        let (mut stays, mut goes) = (cut(), cut());
        assert!(!goes.arena().sawn.is_empty(), "{preset:?}: no face");
        for year in 21..=26 {
            goes = handed_over(goes, &family);
            assert!(stays.state() == goes.state(), "{preset:?} {year}");
            stays.grow_to(year);
            goes.grow_to(year);
        }
        // The faces keep how their limbs were drawn, and the years they show.
        let drawn = |tree: &GrowthSession| {
            let faces = tree.arena().sawn.iter();
            faces.map(|face| face.drawn).collect::<Vec<_>>()
        };
        assert_eq!(drawn(&stays), drawn(&goes));
        assert!(drawn(&goes).iter().all(|drawn| drawn.girth > 0.0));
        let rings = |tree: &GrowthSession| {
            let all = tree.arena();
            let of = |face: &Sawn| all.rings.of(face.seg as usize).collect::<Vec<_>>();
            all.sawn.iter().map(of).collect::<Vec<_>>()
        };
        assert_eq!(rings(&stays), rings(&goes));
        assert!(rings(&goes).iter().any(|of| of.iter().sum::<f64>() > 0.01));
    }
}

#[test]
fn a_tree_in_an_unfinished_year_is_not_handed_over() {
    let mut tree = begin(&Preset::SilverBirch.parameters());
    tree.grow_to(3);
    tree.mark_pending_creep_for_test();
    let small = Small::take(&mut tree).unwrap();
    assert!(matches!(write(&tree, &small), Err(Error::InvalidInput(_))));
}

/// What is written fits the room asked for before, so no write asks for more.
#[test]
fn a_value_takes_the_bytes_it_says() {
    fn takes<T: Plain>(value: T) -> usize {
        let mut out = Vec::new();
        value.put(&mut out);
        assert_eq!(out.len(), value.bytes());
        out.len()
    }
    assert_eq!(takes(7_usize), 8);
    assert_eq!(takes(true), 1);
    assert_eq!(takes([[1_usize; 3]; 2]), 48);
    let mut tree = begin(&Preset::OregonWhiteOak.parameters());
    tree.grow_to(4);
    takes(tree.crown_summary());
    takes(compute_arena_stocks(tree.arena(), tree.traits()));
}
