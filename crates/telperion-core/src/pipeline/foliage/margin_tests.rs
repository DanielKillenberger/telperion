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
    [
        0.0, 0.5, 0.7, 0.8, 0.0, depth, 1.0, 0.5, 8.0, veins, blunt, 0.0, 0.0,
    ]
}

// One test a row: together they stood near the time a test may take.
#[test]
fn no_step_along_the_veins_jumps() {
    no_step_jumps(9, [1.0, 11.0]);
}

#[test]
fn no_step_along_the_lobes_depth_jumps() {
    no_step_jumps(5, [0.0, 1.0]);
}

#[test]
fn no_step_along_the_lobes_bluntness_jumps() {
    no_step_jumps(10, [0.0, 1.0]);
}

#[test]
fn no_step_along_the_notch_jumps() {
    no_step_jumps(11, [0.0, 0.3]);
}

#[test]
fn no_step_along_the_drip_tip_jumps() {
    no_step_jumps(12, [0.0, 0.35]);
}

/// Walks a row from end to end on every leaf it is walked on.
fn no_step_jumps(row: usize, [low, high]: [f32; 2]) {
    let oak = [
        0.0, 0.5, 0.7, 0.8, 4.0, 0.6, 0.0, 0.0, 0.0, 7.0, 0.0, 0.0, 0.0,
    ];
    let mut both = oak;
    (both[6], both[9]) = (0.5, 5.0);
    let hands = [
        hand(5.0, 0.4, 0.0),
        hand(5.0, 0.0, 1.0),
        hand(5.0, 0.95, 0.5),
        both,
        pointed(2.0),
    ];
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

/// How far out the leaf reaches `turn` radians from its middle.
fn edge(turn: f32, v: &Outline) -> f32 {
    let on = |out: f32| {
        let (s, side) = (stalk(v) + out * turn.cos(), out * turn.sin() / 0.61);
        margin(s, side, &ray_frame(s, side, v), v)[1] >= 0.0
    };
    (0..2_000)
        .rev()
        .map(|k| k as f32 / 2_000.0)
        .find(|&out| on(out))
        .unwrap()
}

/// A tooth cut off in a gap, or a vein's own edge past the blade's, stands
/// there as a hook: into a gap the edge only falls, and out of it only rises.
#[test]
fn nothing_hooks_into_a_gap_or_behind_the_last_vein() {
    let falls = |edge: &[f32], v: &Outline| {
        let worst = edge.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
        assert!(worst < 0.002, "{v:?}: {worst} out again in {edge:?}");
    };
    let walk = |from: f32, to: f32, v: &Outline| -> Vec<f32> {
        let at = |k: i32| edge(from + (to - from) * k as f32 / 80.0, v);
        (0..=80).map(at).collect()
    };
    for (depth, teeth, count) in [(0.33, 0.8, 5.0), (0.42, 0.4, 12.0), (0.5, 0.8, 7.0)] {
        let mut leaf = hand(5.0, depth, 0.0);
        (leaf[7], leaf[8]) = (teeth, count);
        let apart = 0.47 * 1.5;
        for gap in [-1.5, -0.5, 0.5, 1.5] {
            let around = walk((gap - 0.1) * apart, (gap + 0.1) * apart, &leaf);
            let deepest = (0..=80).min_by(|&a, &b| around[a].total_cmp(&around[b]));
            // As far as the last tooth on each side reaches.
            let deepest = deepest.unwrap();
            let (into, mut out_of) = (
                around[deepest.saturating_sub(20)..=deepest].to_vec(),
                around[deepest..=(deepest + 20).min(80)].to_vec(),
            );
            out_of.reverse();
            falls(&into, &leaf);
            falls(&out_of, &leaf);
        }
    }
    for side in [-1.0, 1.0] {
        let leaf = hand_without_teeth(7.0);
        falls(&walk(1.2 * side, 1.8 * side, &leaf), &leaf);
    }
}

/// A whole round blade, as a redbud's.
fn hand_without_teeth(veins: f32) -> Outline {
    let mut leaf = hand(veins, 0.0, 1.0);
    leaf[7] = 0.0;
    leaf
}

/// Seven pointed rays cut to the stalk and round side lobes are the leaves the
/// two rows came after: how far inside or outside their edge a few places lie
/// stands as the law before them said.
#[test]
fn a_maple_and_an_oak_are_as_they_were() {
    let maple = [
        0.0, 0.41, 0.72, 1.25, 3.0, 1.0, 1.0, 0.42, 22.0, 7.0, 0.0, 0.0, 0.0,
    ];
    let oak = [
        0.0, 0.55, 0.6, 0.6, 5.0, 0.64, 0.0, 0.0, 0.0, 7.0, 1.0, 0.0, 0.0,
    ];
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

/// A leaf along one midrib whose base is as pointed as `fullness` is high.
fn pointed(fullness: f32) -> Outline {
    let mut leaf = hand(7.0, 0.0, 0.0);
    (leaf[1], leaf[2], leaf[6]) = (0.4, fullness, 0.0);
    leaf
}

/// A pointed leaf's, a lime's, a redbud's, a plane's and a fig's.
fn hearts() -> [Outline; 5] {
    let mut lime = hand(7.0, 0.0, 0.0);
    (lime[1], lime[2], lime[6]) = (0.35, 0.5, 0.0);
    let round = hand_without_teeth(7.0);
    [
        pointed(1.3),
        lime,
        round,
        hand(5.0, 0.33, 0.0),
        hand(5.0, 0.5, 1.0),
    ]
}

/// Where the leaf is drawn that grows `back` past its stalk: its lowest place
/// left and right of the stalk, and its width.
fn extent(mut v: Outline, back: f32) -> ([f32; 2], f32) {
    const FINE: usize = 400;
    v[11] = back;
    let (mut low, mut wide) = ([1.0_f32; 2], [0.0_f32; 2]);
    for k in 0..FINE * FINE {
        let at = |k: usize| (k as f32 + 0.5) / FINE as f32;
        let (s, side) = (at(k % FINE), 2.0 * at(k / FINE) - 1.0);
        let on = margin(s, side, &ray_frame(s, side, &v), &v)[1] >= 0.0;
        if on && side.abs() <= mesh_reach(s, &v) {
            let half = usize::from(side > 0.0);
            low[half] = low[half].min(s);
            wide[half] = wide[half].max(side.abs());
        }
    }
    (low, wide[0] + wide[1])
}

#[test]
fn a_blade_grows_back_past_its_stalk_and_leaves_a_notch() {
    let on = |v: &Outline, s: f32, side: f32| margin(s, side, &ray_frame(s, side, v), v)[1] >= 0.0;
    for leaf in hearts() {
        let (_, was) = extent(leaf, 0.0);
        for back in [0.02_f32, 0.05, 0.1, 0.15, 0.2, 0.3] {
            let mut v = leaf;
            v[11] = back;
            // The blade begins at the stalk's end, and nothing is beside the
            // stalk but the lobes.
            assert!(on(&v, back + 0.01, 0.0), "{v:?}: a gap at the stalk's end");
            // On a palmate leaf it opens as the knob goes.
            assert!(
                v[6] > 0.0 && back < 0.03 || !on(&v, 0.75 * back, 0.0),
                "{v:?}: no notch"
            );
            let (low, wide) = extent(leaf, back);
            assert!((wide / was - 1.0).abs() < 0.03, "{v:?}: {wide} of {was}");
            if back == 0.15 {
                for deep in low.map(|low| back - low) {
                    assert!((0.12..=0.17).contains(&deep), "{v:?}: {deep} deep");
                }
            }
        }
    }
}

/// The knob is where a palmate leaf's edge swells again on its way from the
/// last main vein to the stalk.
#[test]
fn the_knob_at_the_stalk_goes_as_the_blade_grows_back() {
    let knob = |mut v: Outline, back: f32| {
        v[11] = back;
        let turns = (0..=80).map(|k| 1.8 + 1.3 * k as f32 / 80.0);
        let walk: Vec<_> = turns.map(|turn| edge(turn, &v)).collect();
        let swells = walk.windows(2).map(|w| (w[1] - w[0]).max(0.0));
        swells.sum::<f32>()
    };
    for leaf in &hearts()[3..] {
        let [was, half, gone @ ..] = [0.0, 0.004, 0.03, 0.05, 0.15].map(|back| knob(*leaf, back));
        assert!(was > 0.02 && half < was && half > 0.0, "{was} {half}");
        assert!(gone.iter().all(|k| *k < 0.002), "{gone:?}");
    }
}

/// No tab hangs under a pointed base: from the lobes' lowest place the edge
/// widens all the way to the widest place, and turns nowhere at a corner.
#[test]
fn a_pointed_base_grows_broad_and_meets_its_lobes_without_a_corner() {
    const STEP: f32 = 0.005;
    for fullness in [0.25, 0.5, 1.0, 1.3, 2.5, 8.0] {
        for back in [0.01, 0.03, 0.05, 0.1, 0.15, 0.2, 0.3] {
            let mut v = pointed(fullness);
            v[11] = back;
            // Half the blade is about half as wide as it is long.
            let edge: Vec<f32> = (0..80)
                .map(|k| 0.5 * blade_envelope(k as f32 * STEP, &v))
                .collect();
            let turns: Vec<f32> = edge.windows(2).map(|w| (w[1] - w[0]).atan2(STEP)).collect();
            assert!(turns.iter().all(|t| *t > 0.0), "{fullness} {back}: a tab");
            // The lobe's own round is behind it.
            let corner = turns[4..]
                .windows(2)
                .map(|w| w[1] - w[0])
                .fold(0.0, f32::max);
            assert!(corner < 0.1, "{fullness} {back}: a corner of {corner}");
        }
        // As pointed as it was without the row, and broad with it.
        let near = |back: f32| {
            let mut v = pointed(fullness);
            v[11] = back;
            blade_envelope(0.12, &v)
        };
        assert!(near(0.06) > 0.6, "{fullness}: {}", near(0.06));
        assert!(near(0.03) >= near(0.0) && near(0.06) >= near(0.03));
    }
}
