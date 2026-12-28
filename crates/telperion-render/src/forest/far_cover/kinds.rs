//! Kinds held to their bars by the mean of many trees.
use super::*;

/// How full a tree is by itself, for the full tree or for what it truly is.
const ONE: RangeInclusive<f64> = 0.95..=1.05;

fn covers(subject: &Subject, distances: &[f64]) -> Covers {
    let scene = under(SUNS[0]);
    let mut forest = subject.stood(0.0, TierPolicy::default(), scene);
    let at = |&distance: &f64| {
        let (bare, whole) = subject.bounds(scene, distance);
        [1.0, COARSER].map(|coarser| {
            forest.coarser = coarser;
            let seen = drawn(&mut forest, subject, distance);
            let cover = Shown::of(&bare, &seen).beside(&whole).hides;
            if !ONE.contains(&cover) {
                let close = subject.close_up(scene, distance);
                let truly = close.beside(&bare, &seen).hides;
                println!("{distance} m x{coarser}: cover {cover:.3}, truly {truly:.3}");
                assert!(!astray(&ONE, [cover, truly]));
            }
            cover
        })
    };
    distances.iter().map(at).collect()
}

/// The mean of so many trees of a kind, the preset's own seed among them, at
/// the last `many` of `DISTANCES`; nearer it stands by itself. It is seen from
/// all of them in turn, so farther off it has been near.
fn a_far_kind_is_as_full(preset: Preset, trees: u32, many: usize, begun: Bar) {
    let distances = &DISTANCES[DISTANCES.len() - many..];
    let tree = |seed: Option<u32>| {
        let mut family = preset.parameters();
        family.age = 40.0;
        family.skeleton.seed = seed.unwrap_or(family.skeleton.seed);
        Subject::of(family)
    };
    let Some(own) = tree(None) else {
        return;
    };
    let mut all = vec![covers(&own, distances)];
    let other = |seed| {
        covers(
            &tree(Some(seed)).expect("the card answered before"),
            distances,
        )
    };
    all.extend((1..trees).map(other));
    println!("{all:.3?}");
    let lead = |d: usize| {
        let mean = |c: usize| all.iter().map(|of| of[d][c]).sum::<f64>() / all.len() as f64;
        Some([0, 1].map(|c| mean(c) - all[0][d][c]))
    };
    let mut leads = vec![None; DISTANCES.len() - many];
    leads.extend((0..many).map(lead));
    let name = format!("{preset:?}");
    a_far_tree_of_many_is_as_full(&name, Some(own), &DISTANCES, begun, &leads);
}

/// The mean of sixteen, the preset's own seed among them: a pine by itself covers
/// 0.95 to 1.04 at 100 m as a forest begins, and the shipped one lay 0.0002
/// over the bar. Twigs that lose their way round their limb move the mean of 48
/// by 0.0009 only, which this test does not see. Without its gathered twigs each
/// pine leaves its own bar (`ONE`). Since twigs are drawn gathered, 32 average
/// 1.029 at 25 m and 1.031 at 200 m, where eight reach 1.037 by chance.
#[test]
fn a_far_scots_pine_is_as_full_as_the_tree_it_is() {
    let begun = [0.99..=1.035, 0.9..=1.1];
    a_far_kind_is_as_full(Preset::ScotsPine, 16, DISTANCES.len(), begun);
}

/// By itself as near as 100 m. At 200 m, thirteen metres tall, one covers 0.97
/// to 1.03 of the full tree, the shipped one least of nine: so their mean is asked.
#[test]
fn a_far_silver_birch_is_as_full_as_the_tree_it_is() {
    let begun = [0.985..=1.055, 0.9..=1.22];
    a_far_kind_is_as_full(Preset::SilverBirch, 9, 1, begun);
}
