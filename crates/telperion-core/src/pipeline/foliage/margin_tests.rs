//! The outline by degree, and the leaves that were there before its last rows.
use super::*;

const EDGE: usize = 64;

/// What the law before `mainVeins` said at the places of the last test here.
const MAPLE: [f32; 5] = [
    0.12828958,
    0.14750594,
    -0.074977994,
    0.26278937,
    -0.15173697,
];
const OAK: [f32; 5] = [0.36278903, 0.56268066, -0.10076392, 0.455962, 0.4246527];

/// Where the leaf is drawn, over its mesh.
fn drawn(v: &Outline) -> Vec<bool> {
    let at = |k: usize| (k as f32 + 0.5) / EDGE as f32;
    let place = |k: usize| (at(k % EDGE), 2.0 * at(k / EDGE) - 1.0);
    (0..EDGE * EDGE)
        .map(place)
        .map(|(s, side)| {
            side.abs() <= mesh_reach(s, v) && margin(s, side, &ray_frame(s, side, v), v)[1] >= 0.0
        })
        .collect()
}

fn area(leaf: &[bool]) -> f64 {
    leaf.iter().filter(|&&inside| inside).count() as f64
}

/// A palmate leaf of `veins` main veins, open `depth` deep, `blunt` lobes and
/// a few teeth.
fn hand(veins: f32, depth: f32, blunt: f32) -> Outline {
    [0.0, 0.5, 0.7, 0.8, 0.0, depth, 1.0, 0.5, 8.0, veins, blunt]
}

#[test]
fn no_step_along_a_row_jumps() {
    // A row, its ends, and the leaves it is walked on.
    let oak = [0.0, 0.5, 0.7, 0.8, 4.0, 0.6, 0.0, 0.0, 0.0, 7.0, 0.0];
    let mut both = oak;
    (both[6], both[9]) = (0.5, 5.0);
    let hands = [
        hand(5.0, 0.4, 0.0),
        hand(5.0, 0.0, 1.0),
        hand(5.0, 0.95, 0.5),
        both,
    ];
    for (row, [low, high]) in [(9, [1.0, 11.0]), (5, [0.0, 1.0]), (10, [0.0, 1.0])] {
        for mut leaf in hands.into_iter().chain((row != 9).then_some(oak)) {
            const STEPS: usize = 1_000;
            let mut last: Option<Vec<bool>> = None;
            for step in 0..=STEPS {
                leaf[row] = low + (high - low) * step as f32 / STEPS as f32;
                let now = drawn(&leaf);
                if let Some(last) = last {
                    let moved = last.iter().zip(&now).filter(|(a, b)| a != b).count();
                    let share = moved as f64 / area(&now);
                    assert!(share < 0.02, "row {row} at {}: {share} moved", leaf[row]);
                }
                last = Some(now);
            }
        }
    }
}

#[test]
fn a_blade_closes_between_its_veins_and_its_lobes_grow_blunt() {
    let of = |veins, depth, blunt| area(&drawn(&hand(veins, depth, blunt)));
    let open = [0.0, 0.25, 0.5, 0.75, 1.0].map(|depth| of(5.0, depth, 0.3));
    assert!(open.is_sorted_by(|a, b| a > b), "{open:?}");
    assert!(open[4] < 0.6 * open[0], "{open:?}");
    // A round lobe is broader near its end than a pointed one.
    assert!(of(5.0, 0.5, 1.0) > 1.1 * of(5.0, 0.5, 0.0));
    // As many rays as veins, counted near their ends.
    for veins in [1.0, 3.0, 5.0, 7.0, 9.0] {
        let leaf = hand(veins, 1.0, 0.0);
        let (mut rays, mut was) = (0, false);
        for k in 0..2_000 {
            let turn = (k as f32 / 1_000.0 - 1.0) * 1.75;
            let out = 0.85 * reach((turn / 0.47).clamp(-3.0, 3.0), &leaf);
            let (s, side) = (stalk(&leaf) + out * turn.cos(), out * turn.sin() / 0.61);
            let on = margin(s, side, &ray_frame(s, side, &leaf), &leaf)[1] >= 0.0;
            rays += i32::from(on && !was);
            was = on;
        }
        assert_eq!(rays, veins as i32);
    }
}

/// Seven pointed rays cut to the stalk and round side lobes are the leaves the
/// two rows came after: how far inside or outside their edge a few places lie
/// stands as the law before them said.
#[test]
fn a_maple_and_an_oak_are_as_they_were() {
    let maple = [0.0, 0.41, 0.72, 1.25, 3.0, 1.0, 1.0, 0.42, 22.0, 7.0, 0.0];
    let oak = [0.0, 0.55, 0.6, 0.6, 5.0, 0.64, 0.0, 0.0, 0.0, 7.0, 1.0];
    let places = [
        [0.08, 0.1],
        [0.3, 0.3],
        [0.45, -0.6],
        [0.6, 0.02],
        [0.9, 0.1],
    ];
    let at = |v: &Outline| places.map(|[s, side]| margin(s, side, &ray_frame(s, side, v), v)[1]);
    for (leaf, was) in [(maple, MAPLE), (oak, OAK)] {
        for (now, was) in at(&leaf).into_iter().zip(was) {
            assert!((now - was).abs() < 1e-5, "{:?}", at(&leaf));
        }
    }
}
