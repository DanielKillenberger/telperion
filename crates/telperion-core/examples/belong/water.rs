//! The soil's water through the year: two layers filled by rain and melting
//! snow, emptied by evaporation, roots and drainage. The equations and
//! constants are LPJ's (Sitch et al. 2003), as LPJ-GUESS documents them; its
//! medium soil is meant throughout.
use super::climate::Climate;
use std::f32::consts::{PI, TAU};

/// What a tree finds in the ground.
#[derive(Clone, Copy, Debug, Default)]
pub struct Soil {
    /// Share of the full 1.5 m that holds water: rock and steep ground hold less.
    pub depth: f32,
    /// Sun on this slope over sun on level ground, in the growing season.
    pub facing: f32,
    /// Water that gathers here from around, as a share of what drains away.
    pub gathers: f32,
    /// What plants find to feed on, on the scale of EIVE 1.0, 0 to 10; endless
    /// where nobody has looked.
    pub nutrients: f32,
}

impl Soil {
    pub const LEVEL: Self = Self {
        depth: 1.0,
        facing: 1.0,
        gathers: 0.0,
        nutrients: f32::INFINITY,
    };
    pub const METRES: f32 = 1.5;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Water {
    /// Mean share of the upper half metre's water left on days above 5 C.
    pub upper: f32,
    /// What evaporates over what the air could take up, in the growing season.
    pub supply: f32,
    /// Share of the growing season in which the ground stands full.
    pub soaked: f32,
}

/// A place's days, worked out once and used for every soil there.
pub struct Year {
    warmth: [f32; 365],
    rain: [f32; 365],
    /// What the air could take up on level ground, mm a day.
    thirst: [f32; 365],
}

const DEPTHS: [f32; 2] = [500.0, 1000.0];
const HOLDS: f32 = 0.150;
const DRAINS: f32 = 4.0;
const ROOTS: [f32; 2] = [0.6, 0.4];
/// The most that roots lift, mm a day.
const LIFTS: f32 = 5.0;
/// Priestley and Taylor's: wet ground gives off this much more than the balance.
const PRIESTLEY_TAYLOR: f32 = 1.32;
/// A closed wood gives off this share of that: Monteith's law as LPJ has it,
/// for leaves that let 20 mm/s through (Kelliher 1995).
const LEAVES: f32 = 1.391 * 20.0 / (20.0 + 3.26) / PRIESTLEY_TAYLOR;

/// What the air could take up on one day, mm (Prentice et al. 1993).
fn thirst(day: usize, warmth: f32, sun: f32, sine: f32) -> f32 {
    let turn = TAU * (day as f32 + 10.5) / 365.0;
    let declination = -23.4_f32.to_radians() * turn.cos();
    let sunlight = 1360.0 * (1.0 + 2.0 * 0.01675 * (TAU * (day as f32 + 0.5) / 365.0).cos());
    let gain = (0.25 + 0.5 * sun) * (1.0 - 0.17) * sunlight;
    let loss = (0.2 + 0.8 * sun) * (107.0 - warmth);
    let cosine = (1.0 - sine * sine).max(0.0).sqrt();
    let up = gain * sine * declination.sin() - loss;
    let across = gain * cosine * declination.cos();
    let hours = if up >= across {
        PI
    } else if up <= -across {
        return 0.0;
    } else {
        (-up / across).acos()
    };
    let energy = 2.0 * (up * hours + across * hours.sin()) * 13_750.987;
    let steam = 2.495e6 - 2380.0 * warmth;
    let gamma = 65.05 + 0.064 * warmth;
    let s = 2.503e6 * (17.269 * warmth / (237.3 + warmth)).exp() / (237.3 + warmth).powi(2);
    (PRIESTLEY_TAYLOR * s / (s + gamma) / steam * energy).max(0.0)
}

/// What the air could take up in a year, mm.
pub fn potential(climate: &Climate) -> f32 {
    let days = climate.days();
    let each = |(d, t): (usize, &f32)| thirst(d, *t, climate.sun, climate.sine);
    days.iter().enumerate().map(each).sum()
}

impl Year {
    pub fn new(climate: &Climate) -> Self {
        let warmth = climate.days();
        let month = |d: usize| ((d as f32 + 0.5) / 365.0 * 12.0) as usize;
        Self {
            warmth,
            rain: std::array::from_fn(|d| climate.rain[month(d)] * 12.0 / 365.0),
            thirst: std::array::from_fn(|d| thirst(d, warmth[d], climate.sun, climate.sine)),
        }
    }

    /// The third year from full soil: by then it repeats.
    pub fn water(&self, soil: Soil) -> Water {
        let holds = DEPTHS.map(|d| d * HOLDS * soil.depth.max(0.02));
        let (mut full, mut snow) = ([1.0_f32; 2], 0.0_f32);
        let mut out = Water::default();
        let (mut days, mut taken, mut wanted) = (0.0_f32, 0.0, 0.0);
        for round in 0..3 {
            for d in 0..365 {
                let t = self.warmth[d];
                let mut comes = self.rain[d];
                if t < 0.0 {
                    snow += comes;
                    comes = 0.0;
                } else {
                    let melts = ((1.5 + 0.007 * comes) * t).min(snow);
                    snow -= melts;
                    comes += melts;
                }
                let drained = DRAINS * full[1] * full[1];
                comes += soil.gathers * drained;
                let thirst = self.thirst[d] * soil.facing * LEAVES;
                let lifts = [0, 1].map(|k| (LIFTS * ROOTS[k] * full[k]).min(full[k] * holds[k]));
                let most = lifts[0] + lifts[1];
                let share = if most > thirst { thirst / most } else { 1.0 };
                full[0] += (comes - lifts[0] * share) / holds[0];
                let spills = (full[0] - 1.0).max(0.0);
                full[0] = full[0].min(1.0);
                let sinks = (DRAINS * full[0] * full[0] / holds[0]).min(full[0]);
                full[0] -= sinks;
                full[1] += (sinks * holds[0] - lifts[1] * share) / holds[1];
                full[1] = (full[1] - drained / holds[1]).clamp(0.0, 1.0);
                if round == 2 && t > 5.0 {
                    days += 1.0;
                    out.upper += full[0];
                    taken += most * share;
                    wanted += thirst;
                    out.soaked += f32::from(u8::from(spills > 0.0));
                }
            }
        }
        out.upper /= days.max(1.0);
        out.soaked /= days.max(1.0);
        out.supply = if wanted > 0.0 { taken / wanted } else { 0.0 };
        out
    }
}
