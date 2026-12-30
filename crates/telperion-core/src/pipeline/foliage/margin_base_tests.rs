//! The base of a blade that grows back past its stalk, at its most extreme.
use super::*;

fn depth(s: f32, side: f32, v: &Outline) -> f32 {
    margin(s, side, &ray_frame(s, side, v), v)[1]
}

/// A leaf between side lobes and rays, whose pointed crest is as wide as a
/// blade gets: it lies as deep inside its edge as before `cordation`.
#[test]
fn a_pointed_crest_is_as_it_was_without_a_notch() {
    let leaf = [
        0.0, 0.68, 0.7, 0.8, 1.0, 1.0, 0.42, 0.0, 0.0, 7.0, 0.0, 0.0, 0.0,
    ];
    let place = |x: f32, y: f32| ((x + 0.5) / 1024.0, 2.0 * (y + 0.5) / 1024.0 - 1.0);
    let (s, side) = place(696.0, 512.0);
    assert_eq!(depth(s, side, &leaf), 0.692_082_76);
}

/// Rays cut all the way still stand on the stalk where the knob is gone, on a
/// neck no wider than they are.
#[test]
fn a_divided_leaf_stands_on_its_stalk_without_a_knob() {
    for veins in [3.0, 5.0, 7.0, 11.0] {
        for open in [0.9, 0.97, 1.0] {
            for back in [0.004, 0.015, 0.03, 0.05, 0.08, 0.1, 0.2] {
                let leaf = [
                    0.0, 0.5, 0.7, 0.8, 0.0, open, 1.0, 0.0, 0.0, veins, 0.0, back, 0.0,
                ];
                for k in 1..60 {
                    let s = back + k as f32 * 0.002;
                    let on = depth(s, 0.0, &leaf) >= 0.0;
                    assert!(on, "{veins} veins {open} at {back}: a gap at {s}");
                }
            }
        }
    }
    let mut one = [
        0.0, 0.5, 0.7, 0.8, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.03, 0.0,
    ];
    for back in [0.03, 0.05, 0.08] {
        one[11] = back;
        let below = 0.5 * (back + stalk(&one));
        assert!(depth(below, 0.08, &one) < 0.0, "{back}: a knob");
    }
}
