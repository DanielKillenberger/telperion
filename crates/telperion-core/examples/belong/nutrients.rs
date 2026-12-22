//! How much the ground feeds a tree: a field of our own beside mote's, fixed by
//! the place. Parent rock changes over kilometres; thin, steep and stony ground
//! is poorer than it, hollows are richer.
use super::{
    mote::{mix, noise_in, Spot},
    water::Soil,
};

/// The nutrient value of the plants under a tenth, three, seven and nine
/// tenths of Germany's forests, on Ellenberg's scale (Ewald and Ziche 2017).
const FORESTS: [[f32; 2]; 4] = [[0.1, 3.38], [0.3, 4.80], [0.7, 5.75], [0.9, 6.21]];
/// Ellenberg's scale read on that of EIVE 1.0: the line through the 2,286
/// plants that have a value on both.
const TO_EIVE: [f32; 2] = [0.755, 0.875];

/// Waves of the parent rock, as bits of mote's steps, with their weights: 16, 4
/// and 1 km. Chosen, not measured.
const ROCK: [(u32, u32, f32); 3] = [(22, 301, 1.0), (20, 302, 0.5), (18, 303, 0.25)];
/// The spread of that sum over the planet.
const SPREAD: f32 = 0.31;

/// What plants find where a share `rank` of Germany's forests is poorer, on the
/// scale of EIVE 1.0, 0 to 10.
pub fn of_rank(rank: f32) -> f32 {
    let last = FORESTS.len() - 2;
    let k = (0..last).find(|&k| rank < FORESTS[k + 1][0]);
    let [[a, low], [b, high]] = [0, 1].map(|n| FORESTS[k.unwrap_or(last) + n]);
    let value = mix(low, high, (rank - a) / (b - a));
    TO_EIVE[0] + TO_EIVE[1] * value
}

/// The parent rock alone, in spreads from its middle.
pub fn rock(spot: Spot) -> f32 {
    let waves = ROCK.map(|(bits, seed, weight)| weight * noise_in(spot, bits, seed));
    waves.iter().sum::<f32>() / SPREAD
}

/// Where a place ranks among Germany's forests, 0 the poorest to 1. Bare rock
/// costs a whole spread and a hollow gives one: chosen, not measured.
pub fn rank(spot: Spot, soil: &Soil) -> f32 {
    let spreads = rock(spot) - (1.0 - soil.depth) + soil.gathers;
    // The normal curve's share below, to within a hundredth.
    1.0 / (1.0 + (-1.702 * spreads).exp())
}
