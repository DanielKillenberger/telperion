//! A cherry in blossom is as full, and of the same colour, far away as it is
//! with every petal drawn: through its season, and on the way to it.
use super::{a_far_tree_is_as_full, colour, drawn, gliding, hidden, hides, under, Subject};
use super::{TierPolicy, DISTANCES, SUNS};
use crate::forest::tree::{blossoms, Part};
use telperion_core::{mesh::TreeMesh, params, presets::Preset, Family};

/// The Sargent cherry of Studio, as its page saves it.
fn sargent() -> Family {
    let saved = include_str!("sargent-cherry.family.json");
    params::parse(&serde_json::from_str(saved).unwrap()).unwrap()
}

#[test]
fn a_far_sargent_cherry_in_blossom_is_as_full_as_the_tree_it_is() {
    a_far_tree_is_as_full("Sargent cherry", Subject::of(sargent()), &DISTANCES);
}

#[test]
fn a_far_yoshino_cherry_in_blossom_is_as_full_as_the_tree_it_is() {
    let family = Preset::YoshinoCherry.parameters();
    a_far_tree_is_as_full("Yoshino cherry", Subject::of(family), &DISTANCES);
}

/// Open flowers, closed buds, falling petals, the last ones left and ripe
/// fruit, by themselves: a few buds do not stand for the twigs a far tree is
/// drawn without, nor did its few leaves. Their stalks are drawn near by only.
#[test]
fn a_far_cherry_goes_through_its_season_as_the_tree_it_is() {
    let stages = [
        ("in blossom", 0.275, Part::Petals),
        ("in bud", 0.24, Part::Petals),
        ("dropping petals", 0.305, Part::Petals),
        ("with its last petals", 0.315, Part::Petals),
        ("in fruit", 0.7, Part::Fruit),
    ];
    let alone = TierPolicy {
        max_heroes: 0,
        ..TierPolicy::default()
    };
    let scene = under(SUNS[0]);
    let (mut wrong, mut most) = (Vec::new(), [0.0; 2]);
    for (stage, phase, part) in stages {
        let mut family = sargent();
        family.age = 12.0;
        family.bloom.fruit_set = 0.6;
        family.bloom.display_phase = phase;
        let Some(mut subject) = Subject::of(family) else {
            return;
        };
        let borne = blossoms(&subject.tree);
        assert!(borne.iter().any(|b| b.part == part), "{stage}");
        without_wood_and_leaves(&mut subject.tree);
        let mut forest = subject.stood(0.0, alone, scene);
        without_stalks(&mut subject.tree);
        for (at, distance) in [50.0, 100.0].into_iter().enumerate() {
            let [bare, whole] = subject.bounds(scene, distance);
            let seen = drawn(&mut forest, subject.tall(), distance);
            let [cover, _] = hidden(&bare, &whole, &seen);
            let full = hides(&bare, &whole);
            most[at] = full.max(most[at]);
            let (share, hue) = (full / most[at], colour(&bare, &whole, &seen));
            println!("{stage} {distance} m: {share:.3} of all, cover {cover:.3}, colour {hue:.2?}");
            // Too few to see have no colour to speak of.
            let off = match part {
                _ if share < 0.01 => false,
                Part::Petals => hue.into_iter().any(|c| !(0.9..=1.1).contains(&c)),
                // Fruit near by darken as their mesh coarsens, and no haze
                // lies before them: hardly any blue is left to compare.
                Part::Fruit => hue[..2].iter().any(|c| !(0.9..=1.3).contains(c)),
            };
            if off || ((cover - 1.0) * share).abs() > 0.07 {
                wrong.push((stage, distance, share, cover, hue));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// What of `mesh` hangs on its twigs but is no leaf.
fn without_wood_and_leaves(mesh: &mut TreeMesh) {
    for point in &mut mesh.curve.points {
        point.radius *= 1e-3;
        point.centre = point.centre * 1e-3;
    }
    mesh.foliage.instances.leaves.clear();
    mesh.foliage.instances.sky_visibility.clear();
}

/// Draws every triangle of a stalk in one point.
fn without_stalks(mesh: &mut TreeMesh) {
    let Some(organ) = &mut mesh.organ else {
        return;
    };
    let element = &mut organ.element;
    let stalk = |v: &u32| element.coords[2 * *v as usize] < 0.0;
    for indices in [&mut element.indices, &mut element.level_indices] {
        for triangle in indices.as_chunks_mut::<3>().0 {
            if triangle.iter().any(stalk) {
                *triangle = [triangle[0]; 3];
            }
        }
    }
}

/// Its petals grow in as the groups that stand for them shrink away, and its
/// twigs' shadows with them: no step changes much of either.
#[test]
fn a_cherry_whose_flowers_glide_in_stays_as_full() {
    let mut family = sargent();
    family.age = 12.0;
    let Some(subject) = Subject::of(family) else {
        return;
    };
    let scene = under(SUNS[0]);
    let mut forest = subject.stood(0.0, gliding(), scene);
    let [bare, whole] = subject.bounds(scene, 30.0);
    let (mut wrong, mut before) = (Vec::new(), None);
    for step in 0..=16 {
        let blend = step as f32 / 16.0;
        drawn(&mut forest, subject.tall(), 30.0);
        forest.trees[0].detail_blend = blend;
        let seen = drawn(&mut forest, subject.tall(), 30.0);
        assert!((forest.trees[0].detail_blend - blend).abs() < 1e-6);
        let [cover, _] = hidden(&bare, &whole, &seen);
        let hue = colour(&bare, &whole, &seen);
        println!("{blend} in at 30 m : cover {cover:.3}, colour {hue:.2?}");
        let jump = before.is_some_and(|before: [f64; 3]| {
            let mut moved = hue.iter().zip(before);
            moved.any(|(now, then)| (now / then - 1.0).abs() > 0.12)
        });
        if jump || !(0.95..=1.05).contains(&cover) {
            wrong.push((blend, cover, hue));
        }
        before = Some(hue);
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
