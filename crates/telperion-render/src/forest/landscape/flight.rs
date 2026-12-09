//! The 26-second fly-through: an aerial reveal, a swooping descent over the
//! western ridge, a low glide along the creek past the showcase trees, and a
//! crane pull-back over the valley. Eye and aim each run on a centripetal
//! Catmull-Rom curve; time drives each curve's knot through a monotone cubic,
//! so speed is continuous across every key and eases in and out at the ends.
use telperion_core::math::Vec3;

use super::ground::creek_x;
use crate::{Camera, FIELD_OF_VIEW};

/// The flight's length in seconds.
pub const FLIGHT_SECONDS: f64 = 26.0;
/// How close over the ground the eye may pass before the filled trees below
/// its track are cleared: past any tree's top on the slope beneath it.
const CLEAR_BELOW: f64 = 54.0;

/// One key: when, where the eye is, and what it looks at.
struct Key {
    time: f64,
    eye: [f64; 3],
    aim: [f64; 3],
}

const fn key(time: f64, eye: [f64; 3], aim: [f64; 3]) -> Key {
    Key { time, eye, aim }
}

/// The keys. The opening and the finale look out about 11 degrees below
/// level, far across the valley, so the wooded ridge lines and the sky
/// above them fill the upper third of the frame. Low-stretch eyes ride over
/// the creek bed (`creek_x` at their z), with the showcase trees 9 to 13 m
/// to either side.
fn keys() -> Vec<Key> {
    let over = |z: f64, dx: f64, y: f64| [creek_x(z) + dx, y, z];
    vec![
        key(0.0, [-132.0, 93.0, 218.0], [28.0, 56.0, -80.0]),
        key(3.2, [-104.0, 82.0, 174.0], [24.0, 46.0, -60.0]),
        key(6.5, [-72.0, 66.0, 130.0], [14.0, 26.0, -30.0]),
        key(
            9.5,
            [creek_x(96.0) - 10.0, 42.0, 96.0],
            over(40.0, 2.0, 6.0),
        ),
        key(12.5, over(68.0, 0.0, 7.5), over(32.0, 6.0, 6.0)),
        key(14.5, over(44.0, 0.0, 6.0), over(18.0, 4.0, 6.5)),
        key(17.5, over(10.0, 0.5, 5.0), over(-14.0, -5.0, 6.0)),
        key(20.5, over(-30.0, 0.0, 7.0), over(-60.0, 2.0, 9.0)),
        key(23.0, [creek_x(-72.0), 40.0, -72.0], [0.0, 18.0, 20.0]),
        key(26.0, [38.0, 82.0, -124.0], [-14.0, 54.0, 150.0]),
    ]
}

/// A centripetal Catmull-Rom curve through points, each knot the last plus
/// the square root of the chord, with the ends mirrored to close the span.
struct Curve {
    points: Vec<[f64; 3]>,
    knots: Vec<f64>,
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn lerp(a: [f64; 3], b: [f64; 3], ta: f64, tb: f64, t: f64) -> [f64; 3] {
    let w = if (tb - ta).abs() < 1e-12 {
        0.0
    } else {
        (t - ta) / (tb - ta)
    };
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * w)
}

impl Curve {
    fn new(inner: &[[f64; 3]]) -> Self {
        let n = inner.len();
        let mirror = |a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|i| 2.0 * a[i] - b[i]);
        let mut points = vec![mirror(inner[0], inner[1])];
        points.extend_from_slice(inner);
        points.push(mirror(inner[n - 1], inner[n - 2]));
        let mut knots = vec![0.0];
        for pair in points.windows(2) {
            let chord = sub(pair[1], pair[0])
                .iter()
                .map(|v| v * v)
                .sum::<f64>()
                .sqrt();
            knots.push(knots.last().copied().unwrap_or(0.0) + chord.sqrt().max(1e-3));
        }
        Self { points, knots }
    }

    /// The point at knot value `k`, between the second and the next-to-last
    /// point (Barry and Goldman's pyramid).
    fn at(&self, k: f64) -> [f64; 3] {
        let last = self.points.len() - 3;
        let seg = (1..=last).find(|&i| k <= self.knots[i + 1]).unwrap_or(last);
        let (p, t) = (
            &self.points[seg - 1..seg + 3],
            &self.knots[seg - 1..seg + 3],
        );
        let a1 = lerp(p[0], p[1], t[0], t[1], k);
        let a2 = lerp(p[1], p[2], t[1], t[2], k);
        let a3 = lerp(p[2], p[3], t[2], t[3], k);
        let b1 = lerp(a1, a2, t[0], t[2], k);
        let b2 = lerp(a2, a3, t[1], t[3], k);
        lerp(b1, b2, t[1], t[2], k)
    }

    /// The knots of the authored points, one per key.
    fn key_knots(&self) -> &[f64] {
        &self.knots[1..self.knots.len() - 1]
    }
}

/// Fritsch and Carlson's monotone cubic through (time, knot) pairs, with a
/// slow start and end: speed is continuous at every key and never reverses.
fn monotone(times: &[f64], values: &[f64], t: f64) -> f64 {
    let n = times.len();
    let secant: Vec<f64> = (0..n - 1)
        .map(|i| (values[i + 1] - values[i]) / (times[i + 1] - times[i]))
        .collect();
    let mut slope = vec![0.0; n];
    for i in 1..n - 1 {
        let (a, b) = (secant[i - 1], secant[i]);
        slope[i] = if a * b <= 0.0 {
            0.0
        } else {
            3.0 * a * b / (2.0 * a + b).max(a + 2.0 * b)
        };
        slope[i] = slope[i].min(3.0 * a.min(b));
    }
    // Ease in and out: the ends start and stop at a third of their speed.
    slope[0] = secant[0] / 3.0;
    slope[n - 1] = secant[n - 2] / 3.0;
    let t = t.clamp(times[0], times[n - 1]);
    let i = (0..n - 1).find(|&i| t <= times[i + 1]).unwrap_or(n - 2);
    let h = times[i + 1] - times[i];
    let s = (t - times[i]) / h;
    let (s2, s3) = (s * s, s * s * s);
    values[i] * (2.0 * s3 - 3.0 * s2 + 1.0)
        + slope[i] * h * (s3 - 2.0 * s2 + s)
        + values[i + 1] * (3.0 * s2 - 2.0 * s3)
        + slope[i + 1] * h * (s3 - s2)
}

fn sample(curve: &Curve, times: &[f64], t: f64) -> Vec3 {
    let p = curve.at(monotone(times, curve.key_knots(), t));
    Vec3::new(p[0], p[1], p[2])
}

/// The camera `time_s` seconds into the flight, held at either end.
pub fn landscape_camera_at(time_s: f64) -> Camera {
    let keys = keys();
    let times: Vec<f64> = keys.iter().map(|k| k.time).collect();
    let eyes = Curve::new(&keys.iter().map(|k| k.eye).collect::<Vec<_>>());
    let aims = Curve::new(&keys.iter().map(|k| k.aim).collect::<Vec<_>>());
    Camera {
        position: sample(&eyes, &times, time_s),
        target: sample(&aims, &times, time_s),
        field_of_view: FIELD_OF_VIEW,
        near: 0.3,
        far: 2400.0,
    }
}

/// The ground track of every stretch where the eye flies within
/// `CLEAR_BELOW` of the ground, sampled every twentieth of a second.
pub(super) fn corridor_track() -> Vec<(f64, f64)> {
    let steps = (FLIGHT_SECONDS * 20.0) as u32;
    (0..=steps)
        .map(|i| landscape_camera_at(f64::from(i) * 0.05).position)
        .filter(|eye| eye.y - super::ground::terrain_height(eye.x, eye.z) < CLEAR_BELOW)
        .map(|eye| (eye.x, eye.z))
        .collect()
}

/// How far a place lies from a ground track, in metres.
pub(super) fn track_distance(track: &[(f64, f64)], x: f64, z: f64) -> f64 {
    track
        .iter()
        .map(|&(px, pz)| (px - x).hypot(pz - z))
        .fold(f64::MAX, f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forest::landscape::{landscape_specs, terrain_height, Stand};

    /// Tallest a tree of each stand grows by 62 years, generously, and the
    /// half-width its crown may spread, for clearance.
    fn reach(stand: Stand) -> (f64, f64) {
        match stand {
            Stand::Ridge => (45.0, 5.5),
            Stand::Glade => (32.0, 5.0),
            Stand::Knoll | Stand::Shade => (34.0, 8.0),
        }
    }

    #[test]
    fn the_flight_keeps_above_the_ground_and_clear_of_every_tree() {
        let trees = landscape_specs(1024);
        for step in 0..=260 {
            let t = f64::from(step) * 0.1;
            let camera = landscape_camera_at(t);
            let eye = camera.position;
            let ground = terrain_height(eye.x, eye.z);
            assert!(
                eye.y >= ground + 2.8,
                "at {t:.1} s the eye is {:.2} m up",
                eye.y - ground
            );
            for tree in &trees {
                let p = tree.position;
                let across = (p.x - eye.x).hypot(p.z - eye.z);
                let (height, crown) = reach(tree.stand);
                let above = eye.y - (p.y + height);
                assert!(
                    above > 2.0 || across >= crown,
                    "at {t:.1} s the eye is {across:.1} m from a tree at {p:?}, {above:.1} m over it"
                );
            }
        }
    }

    #[test]
    fn the_flight_moves_smoothly_through_its_four_movements() {
        let at = |t: f64| landscape_camera_at(t).position;
        let alt = |t: f64| {
            let p = at(t);
            p.y - terrain_height(p.x, p.z)
        };
        assert!(alt(0.5) > 60.0 && alt(6.5) > 35.0, "an aerial opening");
        for t in [13.0, 14.5, 16.0, 17.5, 19.0, 20.0] {
            assert!((3.5..=9.0).contains(&alt(t)), "low at {t}: {}", alt(t));
        }
        assert!(alt(25.9) > 50.0, "a crane finale");
        let mut last_speed: Option<f64> = None;
        for step in 1..=520 {
            let (t0, t1) = (f64::from(step - 1) * 0.05, f64::from(step) * 0.05);
            let speed = (at(t1) - at(t0)).length() / 0.05;
            assert!(speed < 45.0, "{speed} m/s at {t1}");
            if let Some(previous) = last_speed {
                assert!(
                    (speed - previous).abs() < 2.5,
                    "a jolt at {t1}: {previous} to {speed}"
                );
            }
            last_speed = Some(speed);
        }
    }
}
