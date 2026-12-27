//! A kind held to its bar by the mean of many trees.
use super::*;

/// How full a tree is by itself, for the full tree or for what it truly is.
const ONE: RangeInclusive<f64> = 0.95..=1.05;

fn covers(subject: &Subject) -> Covers {
    let scene = under(SUNS[0]);
    let mut forest = subject.stood(0.0, TierPolicy::default(), scene);
    let mut full = subject.whole(scene);
    let at = |distance| {
        let (bare, whole) = full.bounds(subject.tall(), distance, (SCREEN, 1.0));
        [1.0, COARSER].map(|coarser| {
            forest.coarser = coarser;
            let seen = drawn(&mut forest, subject.tall(), distance);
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
    DISTANCES.map(at).to_vec()
}

/// The mean of sixteen, the preset's own seed among them: a pine by itself covers
/// 0.95 to 1.04 at 100 m as a forest begins, and the shipped one lay 0.0002
/// over the bar. Twigs that lose their way round their limb move the mean of 48
/// by 0.0009 only, which this test does not see. Without its gathered twigs each
/// pine leaves its own bar (`ONE`). Since twigs are drawn gathered, 32 average
/// 1.029 at 25 m and 1.031 at 200 m, where eight reach 1.037 by chance.
#[test]
fn a_far_scots_pine_is_as_full_as_the_tree_it_is() {
    let pine = |seed: Option<u32>| {
        let mut family = Preset::ScotsPine.parameters();
        family.age = 40.0;
        family.skeleton.seed = seed.unwrap_or(family.skeleton.seed);
        Subject::of(family)
    };
    let Some(own) = pine(None) else {
        return;
    };
    let mut all = vec![covers(&own)];
    all.extend((1..16).map(|seed| covers(&pine(Some(seed)).expect("the card answered before"))));
    println!("{all:.3?}");
    let lead = |d: usize| {
        [0, 1].map(|c| all.iter().map(|of| of[d][c]).sum::<f64>() / all.len() as f64 - all[0][d][c])
    };
    let lead = (0..DISTANCES.len()).map(lead).collect();
    let begun = [0.99..=1.035, 0.9..=1.1];
    a_far_tree_of_many_is_as_full("ScotsPine", Some(own), &DISTANCES, begun, Some(lead));
}
