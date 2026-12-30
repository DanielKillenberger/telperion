//! The clusters of a crown, on the date palm grown whole.
use crate::{
    mesh,
    pipeline::{build, Request},
    presets::{by_identity, Family},
    tree::{CutTool, Tree, WoodBloom},
    Solid,
};

/// A date palm that flowers in every axil it can, in one spring.
fn palm() -> Family {
    let mut f = by_identity("date-palm").unwrap();
    f.bloom.flowering = 1.;
    f.bloom.axillary_share = 1.;
    f.bloom.axil_delay = 0.2;
    f.bloom.rachis = 1.2;
    f.bloom.peduncle = 0.5;
    f.bloom.pedicel = 0.4;
    f.bloom.florets = 6.;
    f.bloom.fruit_set = 1.;
    f.bloom.opens = 0.15;
    f.bloom.lasts = 0.12;
    f
}

/// The same with a flowering season that never closes, as a coconut's.
fn all_year() -> Family {
    let mut f = palm();
    (f.bloom.opens, f.bloom.lasts, f.bloom.stagger) = (0., 1., 1.);
    f
}

fn grown(f: &Family) -> Tree {
    build(f, Request::drawn()).unwrap().skeleton.tree
}

fn clusters(f: &Family) -> Vec<WoodBloom> {
    grown(f).wood_blooms
}

/// Metres from the top of the stem down to the mean seat.
fn below_top(tree: &Tree) -> f64 {
    let top = tree.nodes.iter().filter(|n| n.stem).map(|n| n.position.y);
    let seats = tree.wood_blooms.iter().map(|b| b.seat.y);
    top.fold(f64::MIN, f64::max) - seats.sum::<f64>() / tree.wood_blooms.len() as f64
}

#[test]
fn a_crown_bears_as_many_clusters_as_it_makes_fronds_in_a_year() {
    let f = palm();
    let yearly = f.canopy.rosette_fronds / f.canopy.frond_life;
    for f in [f, all_year()] {
        let all = clusters(&f).len() as f64;
        assert!(
            (all - yearly).abs() <= 1.,
            "{all} clusters, {yearly} fronds"
        );
    }
    let mut fewer = palm();
    fewer.canopy.rosette_fronds *= 0.5;
    let half = clusters(&fewer).len() as f64;
    assert!((half - 0.5 * yearly).abs() <= 1., "{half} clusters");
    let mut shy = palm();
    shy.bloom.flowering = 0.4;
    let some = clusters(&shy).len() as f64;
    assert!(some > 0. && some < 0.8 * yearly, "{some} clusters");
}

#[test]
fn a_palm_flowers_once_its_crown_has_come_of_age() {
    let mut f = palm();
    let old = clusters(&f).len();
    f.age = 3.;
    let young = clusters(&f).len();
    assert!(young < old / 2, "{young} clusters at 3 years, {old} at 40");
}

#[test]
fn an_older_axil_bears_lower_and_past_a_fronds_life_below_the_crown() {
    let down = |delay: f64| {
        let mut f = palm();
        f.bloom.axil_delay = delay;
        below_top(&grown(&f))
    };
    let (young, old, bare) = (down(0.2), down(0.7), down(1.2));
    assert!(young < old && old < bare, "{young} {old} {bare} m down");
    let depth = palm().canopy.rosette_depth;
    assert!(bare > depth, "{bare} m down in a crown {depth} m deep");
}

#[test]
fn a_season_that_never_closes_shows_flowers_and_fruit_of_every_age() {
    let organ = mesh::drawn(&all_year()).unwrap().organ.unwrap();
    let of = |seen: fn(&[u8; 4]) -> bool| organ.instances.development.iter().any(seen);
    assert!(of(|s| s[0] > 200 && s[1] == 0), "no open flower");
    assert!(of(|s| s[1] > 100 && s[2] == 0), "no green fruit");
    assert!(of(|s| s[1] > 200 && s[2] > 240), "no ripe fruit");
}

#[test]
fn every_seed_has_clusters_of_its_own() {
    let sown = |seed: u32| {
        let mut f = palm();
        f.bloom.flowering = 0.5;
        f.skeleton.seed = seed;
        clusters(&f).iter().map(|b| b.key).collect::<Vec<_>>()
    };
    assert_eq!(sown(1), sown(1));
    assert_ne!(sown(1), sown(2));
}

#[test]
fn a_crown_without_the_share_bears_nothing_and_keeps_its_leaves() {
    let plain = mesh::drawn(&by_identity("date-palm").unwrap()).unwrap();
    let mut f = palm();
    f.bloom.axillary_share = 0.;
    let without = mesh::drawn(&f).unwrap();
    assert!(without.organ.is_none());
    assert_eq!(plain.foliage.instances, without.foliage.instances);
    let with = mesh::drawn(&palm()).unwrap();
    assert!(with.organ.is_some());
    assert_eq!(plain.foliage.instances, with.foliage.instances);
}

/// All that lies above `y`.
fn above(y: f64) -> Solid {
    Solid::from_world([0.0; 3], 0.0, &[([0.0, y, 0.0], [0.0, -1.0, 0.0])])
}

/// A cut under the crown, whose fruit hangs lower than the saw: on an axis, and
/// each on a stalk of its own.
#[test]
fn a_felled_crown_leaves_no_cluster_in_the_air() {
    let mut single = palm();
    (single.bloom.rachis, single.bloom.stalk_branching) = (0., 0.);
    (single.bloom.pedicel, single.bloom.droop) = (1.2, 1.);
    for f in [palm(), single] {
        falls_whole(f);
    }
}

fn falls_whole(f: Family) {
    let tree = grown(&f);
    let seats = tree.wood_blooms.iter().map(|b| b.seat.y);
    let height = seats.fold(f64::MAX, f64::min) - 0.05;
    let saw = above(height);

    let mut standing = mesh::StandingTree::grow(f.clone()).unwrap();
    let placed = standing.mesh.organ.as_ref().unwrap().instances.clone();
    let hangs = (0..placed.len()).any(|k| placed.position(k).y < height);
    assert!(hangs, "no fruit hangs below the cut");
    let cut = standing.cut(&saw, &CutTool::CHAINSAW).unwrap().unwrap();
    assert_eq!(cut.flowers.len(), placed.len());

    let mut session = mesh::GrowthSession::begin(f.clone()).unwrap();
    session.grow_to(f.age).unwrap();
    session.cut(&saw).unwrap();
    let left = session.drawn(f.age).unwrap();
    assert!(left.organ.is_none_or(|o| o.instances.is_empty()));
}

/// The clusters `tree` bears when the family's year stands at `at`.
fn borne(tree: &mut Tree, f: &Family, at: f64) -> Vec<u64> {
    let when = (Some(f.bloom.phase(at)), Some(at));
    super::place(tree, (&f.bloom, &f.canopy), 1., when).unwrap();
    tree.wood_blooms.iter().map(|b| b.key).collect()
}

/// A growing tree is drawn at any day of the year it is in.
#[test]
fn a_cluster_stays_from_one_day_to_the_next() {
    let f = all_year();
    let mut older = f.clone();
    older.age += 1.;
    let (mut tree, mut next) = (grown(&f), grown(&older));
    let shared = |a: &[u64], b: &[u64]| {
        let kept = a.iter().filter(|key| b.contains(key)).count();
        assert!(kept + 1 >= a.len(), "{kept} of {} stay", a.len());
    };
    for day in [39.1, 39.49, 39.8] {
        let was = borne(&mut tree, &f, day);
        shared(&was, &borne(&mut tree, &f, day + 0.02));
    }
    for (last, first) in [(39.99, 40.01), (40., 40.000_000_5), (40., 40.000_002)] {
        let was = borne(&mut tree, &f, last);
        shared(&was, &borne(&mut next, &older, first));
    }
}

/// A season asked for is the one drawn, whatever the family's own advance.
#[test]
fn an_explicit_season_overrides_the_advance() {
    let borne = |advance: f64| {
        let mut f = all_year();
        f.bloom.season_advance = advance;
        let request = Request {
            season: Some(0.4),
            ..Request::drawn()
        };
        build(&f, request).unwrap().skeleton.tree.wood_blooms
    };
    assert!(!borne(0.).is_empty());
    assert_eq!(borne(0.), borne(0.3));
}

/// A whole year's advance is none.
#[test]
fn a_season_advanced_by_a_year_is_the_same_season() {
    let borne = |advance: f64| {
        let mut f = all_year();
        (f.bloom.axil_delay, f.bloom.season_advance) = (0., advance);
        clusters(&f)
    };
    assert!(!borne(0.).is_empty());
    assert_eq!(borne(0.), borne(1.));
}

/// A flower whose draw is past 1 would still stand after its window closed.
#[test]
fn only_a_season_without_an_end_opens_past_its_spread() {
    let latest = |lasts: f64| {
        let mut f = all_year();
        (f.bloom.lasts, f.bloom.axil_delay) = (lasts, 1.);
        let all = clusters(&f);
        let drawn = all.iter().filter_map(|b| b.opening);
        drawn.fold(0., f64::max)
    };
    assert!(latest(0.8) <= 1.);
    assert!(latest(1.) > 1.);
}

/// Before its second shoot a palm's stem is one node.
#[test]
fn a_stem_of_one_node_can_flower() {
    let mut f = all_year();
    f.age = 1.;
    f.traits.form.shoot_max_m = 0.05;
    f.canopy.frond_establishment = 0.;
    f.bloom.axil_delay = 0.;
    f.bloom.display_phase = 0.1;
    let tree = grown(&f);
    let stem = tree.nodes.iter().filter(|n| n.stem).count();
    assert_eq!(stem, 1, "nodes of stem");
}

/// Without an axis there is nothing of it to keep bare.
#[test]
fn a_cluster_without_an_axis_has_no_bare_share() {
    let of = |peduncle: f64| {
        let mut f = palm();
        (f.bloom.rachis, f.bloom.peduncle) = (0., peduncle);
        mesh::drawn(&f).unwrap().organ.unwrap().instances
    };
    assert_eq!(of(0.), of(0.8));
}

/// The rows laid over the family's own decide whether its fronds flower.
#[test]
fn an_overridden_season_flowers_in_full_phenology() {
    let mut f = palm();
    f.bloom.lasts = 0.;
    f.supernatural.enabled = true;
    f.supernatural.bloom.lasts = Some(0.1);
    let mut session = mesh::GrowthSession::begin(f.clone()).unwrap();
    session.grow_to(f.age).unwrap();
    let detail = crate::pipeline::Detail::FULL;
    let full = session.mesh_with_detail_full_phenology(f.age, detail, None);
    let (tree, _, clusters) = full.unwrap();
    assert_eq!(
        clusters.unwrap().years.len(),
        tree.organ.unwrap().instances.len()
    );
}
