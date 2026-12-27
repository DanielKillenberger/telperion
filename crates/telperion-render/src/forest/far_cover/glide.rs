//! A tree whose own detail comes in as one nears it stays as full.
use super::*;

/// Every tree near, its detail wherever a test puts it.
pub(super) fn gliding() -> TierPolicy {
    TierPolicy {
        hero_px: 1.0,
        hero_ramp: 0.25,
        hero_ramp_rate: 1e-9,
        ..TierPolicy::default()
    }
}

/// So small that only the far page holds the groups it is drawn by.
#[test]
fn a_tree_whose_detail_begins_far_away_stays_as_it_is() {
    let Some(subject) = Subject::grown(Preset::NorwaySpruce, 30.0) else {
        return;
    };
    let scene = under(SUNS[0]);
    let alone = TierPolicy {
        max_heroes: 0,
        ..gliding()
    };
    let mut forest = subject.stood(0.0, gliding(), scene);
    let mut far = subject.stood(0.0, alone, scene);
    let mut wrong = Vec::new();
    for distance in [600.0, 800.0] {
        let bare = subject.bare(scene, distance);
        for coarser in [1.0, COARSER] {
            (forest.coarser, far.coarser) = (coarser, coarser);
            let before = drawn(&mut far, &subject, distance);
            settle(&mut forest, &subject, distance);
            forest.trees[0].detail_blend = 0.01;
            let after = drawn(&mut forest, &subject, distance);
            assert!((forest.trees[0].detail_blend - 0.01).abs() < 1e-6);
            let step = apart(&before, &after) / apart(&before, &bare);
            println!("{distance} m x{coarser}: a step of {step:.4} of the cover");
            if step > 0.01 {
                wrong.push((distance, coarser, step));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Its leaves come out of their groups and its twigs in: it begins as the far
/// tree it was and ends as the near one it becomes, picture for picture, and
/// nowhere on the way may two crowns stand in the same place, or neither whole.
/// How full those two are is held by the trees that stand still.
#[test]
fn a_tree_whose_detail_glides_in_goes_from_the_far_tree_to_the_near() {
    // The young birch holds every leaf on both its pages, so it is drawn from
    // the near one as soon as that is there, and begins as neither tree.
    for (preset, age) in [
        (Preset::NorwaySpruce, 30.0),
        (Preset::SilverBirch, 5.0),
        (Preset::SilverBirch, 40.0),
    ] {
        let Some(subject) = Subject::grown(preset, age) else {
            return;
        };
        glides(&format!("{preset:?} of {age}"), &subject);
    }
}

fn glides(name: &str, subject: &Subject) {
    let scene = under(SUNS[0]);
    let far = TierPolicy {
        max_heroes: 0,
        ..gliding()
    };
    let near = TierPolicy {
        hero_ramp: 0.0,
        ..gliding()
    };
    let mut forest = subject.stood(0.0, gliding(), scene);
    let mut ends = [far, near].map(|policy| subject.stood(0.0, policy, scene));
    let mut wrong = Vec::new();
    for distance in [30.0, 60.0] {
        let bare = subject.bare(scene, distance);
        let hides = |seen: &Seen| Shown::of(&bare, seen).hides;
        for coarser in [1.0, COARSER] {
            forest.coarser = coarser;
            let ends = ends.each_mut().map(|end| {
                end.coarser = coarser;
                drawn(end, subject, distance)
            });
            let covers = ends.each_ref().map(hides);
            let least = covers[0].min(covers[1]);
            let most = covers[0].max(covers[1]);
            for blend in [0.0, 0.25, 0.5, 0.75, 1.0] {
                settle(&mut forest, subject, distance);
                forest.trees[0].detail_blend = blend;
                let seen = drawn(&mut forest, subject, distance);
                assert!((forest.trees[0].detail_blend - blend).abs() < 1e-6);
                draws_its_near_page(&forest, subject);
                let cover = hides(&seen);
                let [low, high] = [cover / least, cover / most];
                let step = ends
                    .each_ref()
                    .map(|end| apart(&seen, end) / apart(end, &bare));
                println!(
                    "{name} {distance} m x{coarser}, {blend} in: {low:.3} of the lesser, \
                     {high:.3} of the fuller, {step:.4?} from them"
                );
                let there = match blend {
                    0.0 if subject.family.age > 10.0 => step[0] < 0.01,
                    1.0 => step[1] < 0.01,
                    _ => low > 0.95 && high < 1.05,
                };
                if !there {
                    wrong.push((distance, coarser, blend, [low, high], step));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{name}: {wrong:.3?}");
}

/// The near page's leaves know which twigs they move with.
fn draws_its_near_page(forest: &ForestRenderer, subject: &Subject) {
    let (tree, row) = (&forest.trees[0], &forest.gpu_table.trees()[0]);
    let drawing = (&forest.policy, forest.coarser);
    let pages = drawn_pages(0, tree, &forest.hero_pool, row, 50.0, drawing);
    assert_eq!(pages.map(|page| page.3), [0.0, 1.0]);
    // In water it stays as coarse as the far page was.
    let [far, near] = [tree.foliage, pages[1].1.map(|(span, _)| span)];
    let [far, near] = [far, near].map(Option::unwrap);
    let more = usize::from(near.resident_count > far.resident_count);
    assert_eq!([&far, &near].map(|page| coarsest(tree, page)), [0, more]);
    assert_eq!(more == 0, subject.family.age < 10.0);
}

/// How far two pictures lie apart, in pixels of black.
pub(super) fn apart(a: &Seen, b: &Seen) -> f64 {
    let pairs = a.black.iter().zip(b.black.iter());
    pairs.map(|(a, b)| (a[1] - b[1]).abs()).sum()
}
