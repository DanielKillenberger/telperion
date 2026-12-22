//! When a spot last lost its trees. Openings are balls thrown through space
//! and time by a hash; where one cuts the ground, the trees there fell.
use super::{
    mote::{corner_hash, hash, unit},
    share::OPENINGS,
};
use std::f32::consts::PI;

/// Runkle's smallest and largest opening, m2; each doubling is as common as the next.
const AREA: [f32; 2] = [50.0, 2009.0];
/// Years looked back: 1 spot in 50 has seen no opening for as long.
const YEARS: f32 = 400.0;
/// Edge of the cubes the balls are thrown in, metres: wider than any ball reaches.
const CUBE: f64 = 32.0;

#[derive(Clone, Copy, Debug)]
pub struct Opening {
    /// Years since.
    pub age: f32,
    /// Of the ball's own circle, m2.
    pub area: f32,
}

/// Balls to a cube, on average, so that OPENINGS of the ground opens each year.
fn thrown() -> f32 {
    let cubed = |a: f32| (a / PI).powf(1.5) / 1.5;
    let mean = (cubed(AREA[1]) - cubed(AREA[0])) / (AREA[1] / AREA[0]).ln();
    OPENINGS * YEARS * (CUBE as f32).powi(3) / (4.0 / 3.0 * PI * mean)
}

/// A whole number that is `mean` on average, as Poisson's law scatters it.
fn scattered(mean: f32, seed: u32) -> u32 {
    let (stop, mut product, mut count) = ((-mean).exp(), 1.0, 0);
    loop {
        product *= unit(hash(seed.wrapping_add(count)));
        if product <= stop {
            return count;
        }
        count += 1;
    }
}

/// The last opening at a place in metres from the middle of the world.
pub fn last(place: [f64; 3]) -> Opening {
    let cube = place.map(|v| (v / CUBE).floor() as i32);
    let within = [0, 1, 2].map(|k| (place[k] - f64::from(cube[k]) * CUBE) as f32);
    let mean = thrown();
    let mut last = Opening {
        age: YEARS,
        area: AREA[1],
    };
    for k in 0..27 {
        let to = [k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1];
        let own = corner_hash([0, 1, 2].map(|a| cube[a] + to[a]), 7002);
        for ball in 0..scattered(mean, own) {
            let draw = |n: u32| unit(hash(own ^ hash(ball * 8 + n + 1000)));
            let area = AREA[0] * (AREA[1] / AREA[0]).powf(draw(3));
            let off = [0, 1, 2].map(|a| (to[a] as f32 + draw(a as u32)) * CUBE as f32 - within[a]);
            let far = off[0] * off[0] + off[1] * off[1] + off[2] * off[2];
            let age = YEARS * draw(4);
            if far < area / PI && age < last.age {
                last = Opening { age, area };
            }
        }
    }
    last
}
