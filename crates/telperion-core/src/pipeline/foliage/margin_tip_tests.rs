//! The tip of a blade that runs out in a drip tip.
use super::*;

const STEP: f32 = 0.005;

/// A toothed leaf widest at `widest`, closing as `sharp` says, its tip run out
/// by `long`.
fn leaf(widest: f32, sharp: f32, long: f32) -> Outline {
    [
        0.0, widest, 0.5, sharp, 0.0, 0.0, 0.0, 0.6, 20.0, 7.0, 0.0, 0.0, long,
    ]
}

/// How wide the leaf is at `s` as drawn, from its midrib to its edge.
fn wide(s: f32, v: &Outline) -> f32 {
    let at = |k: u32| k as f32 / 1000.0;
    let on = |side: f32| margin(s, side, &ray_frame(s, side, v), v)[1] >= 0.0;
    (0..=1000)
        .map(at)
        .take_while(|side| on(*side))
        .last()
        .unwrap_or(0.0)
}

/// The tip is narrow for the length asked, and the blade below it broad: what
/// no `tipSharpness` gives, which narrows the whole upper blade.
#[test]
fn the_tip_is_narrow_and_the_blade_below_it_is_not() {
    for (widest, sharp) in [(0.33, 1.5), (0.38, 1.1), (0.4, 0.7), (0.5, 0.9)] {
        for long in [0.1, 0.2, 0.3] {
            let v = leaf(widest, sharp, long);
            let tip = wide(1.0 - 0.8 * long, &v);
            assert!(
                (0.05..0.16).contains(&tip),
                "{widest} {sharp} {long}: {tip}"
            );
            // Halfway from the widest place to the tip's beginning.
            let half = wide(0.5 * (widest + 1.0 - long), &v);
            assert!(half > 0.4, "{widest} {sharp} {long}: {half}");
        }
    }
}

/// The edge runs in all the way to the point, and turns outward into the drip
/// tip nowhere at a corner sharper than the tip's own length asks.
#[test]
fn the_edge_runs_in_to_the_point_without_a_swelling() {
    for (widest, sharp) in [
        (0.05, 1.0),
        (0.33, 1.5),
        (0.4, 0.7),
        (0.6, 3.0),
        (0.95, 0.5),
        (0.05, 8.0),
        (0.4, 8.0),
    ] {
        for long in [0.002, 0.01, 0.05, 0.08, 0.1, 0.2, 0.35] {
            let v = leaf(widest, sharp, long);
            let steps = ((1.0 - widest) / STEP) as u32;
            let edge: Vec<f32> = (0..=steps)
                .map(|k| blade_envelope(1.0 - k as f32 * STEP, &v))
                .collect();
            assert!(
                edge[0] < 1e-3,
                "{widest} {sharp} {long}: ends {} wide",
                edge[0]
            );
            for (k, w) in edge.windows(2).enumerate() {
                assert!(
                    w[1] >= w[0] - 1e-5,
                    "{widest} {sharp} {long}: swells {k} steps in"
                );
            }
        }
    }
}

/// Teeth end where the drip tip begins.
#[test]
fn a_drip_tip_has_no_teeth() {
    let toothed = leaf(0.38, 1.1, 0.2);
    let mut entire = toothed;
    entire[7] = 0.1;
    let apart = |s: f32| (wide(s, &toothed) - wide(s, &entire)).abs();
    let most = |from: f32, to: f32| {
        let places = (0..40).map(|k| from + (to - from) * k as f32 / 40.0);
        places.map(apart).fold(0.0, f32::max)
    };
    assert!(most(0.8, 1.0) < 0.002, "{}", most(0.8, 1.0));
    assert!(most(0.4, 0.6) > 0.02, "{}", most(0.4, 0.6));
}

/// A tip too short for the numbers to tell from none leaves the blade as it
/// is, and one a little longer closes as well.
#[test]
fn the_shortest_tips_close_the_blade() {
    for (widest, sharp) in [(0.05, 8.0), (0.38, 1.1), (0.95, 0.5)] {
        let none = leaf(widest, sharp, 0.0);
        for long in [1e-30, 1e-9, 5e-8, 1e-7, 1e-6, 1e-5] {
            let v = leaf(widest, sharp, long);
            for s in [widest, 0.96, 0.999, 1.0] {
                let [is, was] = [&v, &none].map(|v| {
                    let ray = ray_frame(s, 0.1, v);
                    [blade_envelope(s, v), margin(s, 0.1, &ray, v)[1]]
                });
                for (is, was) in is.into_iter().zip(was) {
                    assert!(
                        (is - was).abs() < 0.03,
                        "{widest} {long} at {s}: {is} {was}"
                    );
                }
            }
        }
    }
}
