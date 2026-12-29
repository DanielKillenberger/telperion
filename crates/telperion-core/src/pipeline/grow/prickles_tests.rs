//! What bark bears by degree, and what becomes of one prickle over the years.
use crate::{
    mesh::GrowthSession,
    pipeline::{grow::SeasonPose, skeleton, Detail, GrowInput},
    presets::{Family, Preset},
    tree::Tree,
    Solid,
};
use std::collections::HashMap;

fn bark(density: f64, age: f64, seed: u32) -> Family {
    let mut f = Preset::EuropeanBeech.parameters();
    f.age = age;
    f.skeleton.seed = seed;
    f.traits.form.prickle_density = density;
    f
}

fn grown(f: &Family) -> Tree {
    skeleton(GrowInput::of(f).unwrap()).unwrap().tree
}

/// Each prickle by its turn, which is its own, with where it stands and its size.
fn stand(tree: &Tree) -> HashMap<u32, (crate::math::Vec3, f64)> {
    let each = tree.prickles.each.iter();
    let of = |p: &super::Prickle| (p.seat(tree).unwrap().seat, f64::from(p.size));
    let all: HashMap<_, _> = each.map(|p| (p.turn.to_bits(), of(p))).collect();
    // A turn two share is one in a hundred thousand or so.
    assert!(all.len() * 1000 >= tree.prickles.each.len() * 999);
    all
}

#[test]
fn at_nought_bark_bears_none_and_prickles_move_no_wood() {
    let bare = grown(&bark(0., 12., 1));
    let mut unread = bark(0., 12., 1);
    let form = &mut unread.traits.form;
    (form.prickle_length, form.prickle_hook, form.prickle_life) = (0.1, 1., 2.);
    let prickly = grown(&bark(300., 12., 1));
    assert!(bare.prickles.is_empty() && !prickly.prickles.is_empty());
    for other in [grown(&unread), prickly] {
        assert_eq!(bare.nodes, other.nodes);
    }
}

/// Young bark holds what the row says, and slow old bark far less.
#[test]
fn a_trunk_is_dense_when_young_and_nearly_bare_when_old() {
    let on_trunk = |age: f64, life: f64| {
        let mut f = bark(300., age, 3);
        f.traits.form.prickle_life = life;
        let tree = grown(&f);
        let trunk = tree.nodes[1].branch;
        let low = |n: usize| tree.nodes[n].branch == trunk && tree.nodes[n].position.y < 2.;
        let area: f64 = (1..tree.nodes.len())
            .filter(|&n| low(n))
            .map(|n| std::f64::consts::TAU * tree.nodes[n].radius * tree.grown[n])
            .sum();
        let each = tree.prickles.each.iter();
        let large = each.filter(|p| low(p.node as usize)).count();
        large as f64 / area
    };
    let (always, young, old) = (on_trunk(12., 40.), on_trunk(12., 15.), on_trunk(70., 15.));
    assert!(
        (240.0..330.).contains(&always),
        "{always} on a square metre"
    );
    assert!(young > 0.6 * always, "{young} of {always} at 12 years");
    assert!(old < 0.3 * young, "{old} at 70 years, {young} at 12");
}

/// Through the years each prickle keeps its place on the bark, and none
/// comes or goes at a size anyone sees.
#[test]
fn a_prickle_never_slides_and_never_blinks() {
    let mut f = bark(300., 16., 5);
    f.traits.form.prickle_life = 12.;
    let mut session = GrowthSession::begin(f).unwrap();
    let mut before: Option<HashMap<u32, (crate::math::Vec3, f64)>> = None;
    let (mut came, mut went) = (0, 0);
    for step in 0..60 {
        let at = 10. + 0.1 * f64::from(step);
        session.grow_to(at).unwrap();
        let season = SeasonPose::growth_unfold(at, session.committed());
        let (_, tree) = session.tree_at_season(season, Detail::FULL, None).unwrap();
        // A limb the tree sheds takes its own with it, and another may become
        // the leader, so the lowest metre of the trunk is asked.
        let mut trunk = tree.clone();
        let on = |p: &super::Prickle| {
            let node = &tree.nodes[p.node as usize];
            node.branch == tree.nodes[1].branch && node.position.y < 1.
        };
        trunk.prickles.each.retain(on);
        let now = stand(&trunk);
        if let Some(was) = &before {
            for (turn, &(here, size)) in &now {
                let Some(&(there, had)) = was.get(turn) else {
                    came += 1;
                    assert!(size < 0.35, "one came at {size} in year {at}");
                    continue;
                };
                assert!(
                    (size - had).abs() < 0.35,
                    "{had} became {size} in year {at}"
                );
                // The trunk widens under it and sways a little: no more.
                assert!(there.distance(here) < 0.02, "year {at}: {there:?} {here:?}");
            }
            for (turn, &(_, had)) in was {
                if !now.contains_key(turn) {
                    went += 1;
                    assert!(had < 0.35, "one of {had} went in year {at}");
                }
            }
        }
        before = Some(now);
    }
    assert!(came > 10 && went > 10, "{came} came, {went} went");
}

/// More of them stand among those that stood there already.
#[test]
fn density_adds_by_degree() {
    let mut last: Option<HashMap<_, _>> = None;
    for density in [100., 120., 140., 160.] {
        let mut f = bark(density, 12., 2);
        f.traits.form.prickle_life = 40.;
        let now = stand(&grown(&f));
        if let Some(was) = last {
            let kept = was.keys().filter(|turn| now.contains_key(turn)).count();
            assert!(
                kept as f64 > 0.97 * was.len() as f64,
                "{kept} of {}",
                was.len()
            );
            let more = now.len() as f64 / was.len() as f64;
            assert!((1.05..1.3).contains(&more), "{more} at {density}");
        }
        last = Some(now);
    }
}

#[test]
fn seeds_place_their_own() {
    let [a, b, again] = [1, 2, 1].map(|seed| stand(&grown(&bark(200., 10., seed))));
    assert_eq!(a, again);
    assert!(a.keys().filter(|turn| b.contains_key(turn)).count() * 100 < a.len());
}

/// A saw takes the prickles above it, and those below keep their places.
#[test]
fn a_saw_takes_the_bark_and_what_stands_on_it() {
    let mut session = GrowthSession::begin(bark(300., 12., 4)).unwrap();
    session.grow_to(12.).unwrap();
    let whole = session.drawn_growth(12.).unwrap().thorns.unwrap();
    // All above a plane through the trunk.
    let up = [0.5, 0.75_f64.sqrt(), 0.];
    let slant = Solid::from_world([0.; 3], 0., &[([0., 1.5, 0.], up.map(|c| -c))]);
    session.cut(&slant).unwrap();
    let left = session.drawn_growth(12.).unwrap().thorns.unwrap();
    let past = |t: &crate::mesh::Thorns| {
        let places = (0..t.foliage.instances.len()).map(|k| t.foliage.instances.position(k));
        places
            .filter(|p| up[0] * p.x + up[1] * (p.y - 1.5) > 0.)
            .count()
    };
    let (all, stay) = (whole.foliage.instances.len(), left.foliage.instances.len());
    assert!(
        past(&whole) > 0 && past(&left) == 0,
        "{} stand on air",
        past(&left)
    );
    assert_eq!(stay, all - past(&whole));
}
