//! A stem end bears a crown by the rule of a branch tip: only while its bud
//! lives or its shoot is still opening.
use super::rosette::placed;
use crate::{
    over_seeds::over_seeds,
    pipeline::{
        branching::leaf_bases,
        grow::{
            arena::{Arena, FLAG_SEVERED, FLAG_TERMINAL_ALIVE},
            tree_from_parts_with_env, tree_with_owners, GrownTree, GrowthSession, ModelConstants,
            SeasonPose,
        },
        GrowInput,
    },
    presets::{Family, Preset},
    tree::Tree,
    Solid,
};
use std::{collections::BTreeSet, sync::Arc};

fn frangipani() -> Family {
    let rows = include_str!("../../../tests/red-frangipani.json");
    crate::params::parse(&serde_json::from_str(rows).unwrap()).unwrap()
}

fn begin(f: &Family, seed: u64) -> GrowthSession {
    GrowthSession::begin(f.traits.to_traits(), ModelConstants::default(), seed)
}

/// The summer tree and the arena segment each of its nodes stands for.
fn summer(g: &GrownTree, f: &Family) -> (Tree, Vec<(u32, f64)>) {
    let input = GrowInput::of(f).unwrap();
    let traits = f.traits.to_traits();
    let (tree, owners) =
        tree_with_owners(&g.arena, &g.light, &g.sagged, g.age, &traits, &input).unwrap();
    (tree, owners)
}

/// The ends the placement hangs a frond at, living or dead.
fn bearing(tree: &Tree, f: &Family) -> BTreeSet<usize> {
    placed(tree, &f.canopy, 1.)
        .map(|frond| frond.rosette.apex)
        .collect()
}

fn grows(arena: &Arena, segment: u32) -> bool {
    let flags = arena.segs[segment as usize].flags;
    flags & FLAG_TERMINAL_ALIVE != 0 && flags & FLAG_SEVERED == 0
}

/// Every stem end bears a tuft exactly when it grows; the heights of those
/// that do not.
fn bare_ends(g: &GrownTree, f: &Family) -> Vec<f64> {
    let (tree, owners) = summer(g, f);
    let bearing = bearing(&tree, f);
    let mut bare = Vec::new();
    for end in tree.stem_apices() {
        let height = tree.nodes[end].position.y;
        let grows = grows(&g.arena, owners[end].0);
        assert_eq!(bearing.contains(&end), grows, "stem end at {height:.2} m");
        if !grows {
            bare.push(height);
        }
    }
    bare
}

#[test]
fn a_dead_stem_end_bears_no_tuft() {
    let f = frangipani();
    // Trees that have a dead end at the foot, as 47 of seeds 1 to 60 do.
    for seed in [1, 103, 903] {
        let mut tree = begin(&f, seed);
        tree.grow_to(31);
        let bare = bare_ends(&tree.snapshot(), &f);
        assert!(
            bare.iter().any(|&h| h < 0.6),
            "seed {seed}: no dead end at the foot, {bare:?}"
        );
    }
}

/// A side branch that can still grow keeps its tuft, however short its last
/// shoot was: the frangipani's branches end in leaves all over its crown.
#[test]
fn most_side_branches_that_grow_end_in_a_tuft() {
    let f = frangipani();
    let bare = over_seeds(
        "side branches of a frangipani without a tuft",
        24,
        0.4,
        |seed| {
            let mut tree = begin(&f, seed.into());
            tree.grow_to(25);
            let g = tree.snapshot();
            let (tree, _) = summer(&g, &f);
            let growing = (0..g.arena.segs.len() as u32).filter(|&i| grows(&g.arena, i));
            let stems = tree.stem_apices().len() - tree.ended.len();
            1. - tree.branch_crowns.len() as f64 / (growing.count() - stems) as f64
        },
    );
    bare.holds(24, 0.4);
}

/// Every cane of a clump is a stem, the leading one or not.
#[test]
fn a_cut_cane_bears_no_tuft() {
    let mut f = frangipani();
    f.traits.form.basitony = 1.;
    f.traits.form.basal_bud_release = 1.;
    let mut tree = begin(&f, 3);
    tree.grow_to(12);
    let above = Solid::from_world([0.; 3], 0., &[([0., 0.4, 0.], [0., -1., 0.])]);
    assert!(tree.cut(&above, &f.canopy).unwrap().severed > 1);
    assert!(bare_ends(&tree.snapshot(), &f).len() > 1);
}

/// When the buds open, the shoot that goes on from the leading end takes over
/// its whole crown.
#[test]
fn the_leading_end_keeps_its_tuft_at_budburst() {
    let f = frangipani();
    let input = GrowInput::of(&f).unwrap();
    let traits = f.traits.to_traits();
    let open: Arc<[_]> = Arc::new([]);
    let season = SeasonPose {
        shoot_elong: 0.011,
        ..SeasonPose::summer()
    };
    let mut tree = begin(&f, 3);
    for year in 2..=20 {
        tree.grow_to(year);
        let g = tree.snapshot();
        let (light, pose) = (&g.light, &g.sagged);
        let tree = tree_from_parts_with_env(
            &g.arena,
            light,
            pose,
            year,
            &traits,
            &input,
            season,
            &[],
            &open,
            None,
        )
        .unwrap();
        let ends = tree.stem_apices();
        let height = |&&i: &&usize| (tree.nodes[i].position.y * 1e9) as i64;
        let leading = ends.iter().max_by_key(height).unwrap();
        assert!(bearing(&tree, &f).contains(leading), "year {year}");
    }
}

/// A palm that dies loses its fronds and its skirt of dead ones, which only
/// a living crown renews. The bases on its trunk are wood: they stay, and
/// no year moves them or adds one.
#[test]
fn a_dead_palm_keeps_its_leaf_bases_and_grows_nothing_new() {
    let mut f = Preset::DatePalm.parameters();
    assert!(f.canopy.skirt_fronds > 0. && f.canopy.leaf_bases > 0.);
    let mut tree = begin(&f, 1);
    tree.grow_to(20);
    let mut palm = tree.snapshot();
    let (living, _) = summer(&palm, &f);
    assert!(placed(&living, &f.canopy, 1.).any(|frond| frond.frond.dead));
    assert!(bare_ends(&palm, &f).is_empty());

    for s in &mut palm.arena.segs {
        s.flags &= !FLAG_TERMINAL_ALIVE;
    }
    let bases = leaf_bases(&living, &f.canopy);
    for age in [20, 21, 40] {
        (palm.age, f.age) = (age, f64::from(age));
        assert_eq!(bare_ends(&palm, &f).len(), 1);
        let (dead, _) = summer(&palm, &f);
        assert_eq!(bearing(&dead, &f), BTreeSet::new());
        assert_eq!(leaf_bases(&dead, &f.canopy), bases);
    }
}
