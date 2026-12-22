//! The climate of a place on mote's planet, read off what mote already draws:
//! its snow line fixes the summers, its dry belts fix the rain. mote has no
//! seasons and no sea; the seasons here are the Earth's at the same latitude.
//!
//! Sources of the numbers are in RESULT.md, "The climate rule".
use super::{
    mote::{dry_belt, dryness, mix, polar_snow, smoothstep},
    water::{potential, Year},
};

/// A year at a place, and what the soil needs to know of the sky.
#[derive(Clone, Debug)]
pub struct Climate {
    /// Mean of each month, C.
    pub warmth: [f32; 12],
    /// Of each month, mm.
    pub rain: [f32; 12],
    /// Share of the day's hours with sun.
    pub sun: f32,
    /// Sine of the latitude.
    pub sine: f32,
}

/// What a place on mote says about its climate.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub sine: f32,
    /// Metres above the round world.
    pub high: f32,
    /// mote's noise of dryness, without the belt.
    pub dry: f32,
    /// mote's mountains, 0 to 1.
    pub relief: f32,
}

/// Air cools by this much a metre over the year, C (Rolland 2003: 0.54 to 0.58 a 100 m).
const LAPSE: f32 = 0.0056;
/// And by this share more for each degree that a month is warmer than the year
/// (Kunkel 1989: 4.4 C a km in January, 8.1 in July, where the year swings by 12 C).
const STEEPER: f32 = 0.02;
/// Rain at the snow line for which it is read, mm a year.
const SNOW_RAIN: f32 = 1000.0;
/// How far the year swings: Conrad's index of central Europe, and of dry inner Asia.
const INLAND: [f32; 2] = [25.0, 60.0];
/// The dry belts follow the sun by this much either way, radians (7.5 degrees).
const BELT_SWING: f32 = 0.1309;
/// No place gets more than this many times what its air can take up.
const WETTEST: f32 = 2.0;
/// Mean of the three warmest months over the peak of a yearly wave.
const SUMMER: f32 = 0.9003;

/// mote's snow line, metres: half of the level ground white.
pub fn snow_line(sine: f32) -> f32 {
    3200.0 * (0.925 - polar_snow(sine))
}

/// Summer warmth at which a year's snow just melts away (Ohmura 1992), C.
fn melt_warmth(rain: f32) -> f32 {
    let root = (296.0_f32.powi(2) - 36.0 * (645.0 - rain)).sqrt();
    (root - 296.0) / 18.0
}

/// Warmest less coldest month, C, from Conrad's index of how far inland it is.
fn swing(sine: f32, inland: f32) -> f32 {
    (inland + 14.0) * (sine.abs().asin() + 10.0_f32.to_radians()).sin() / 1.7
}

/// The year's rain over what its air could take up. mote's sand begins where
/// drylands do (0.65), is half where deserts begin (0.20) and whole where the
/// driest do (0.05): the classes of the World Atlas of Desertification.
fn wetness(dryness: f32) -> f32 {
    let half = 0.15;
    let log = if dryness < half {
        mix(0.65_f32.ln(), 0.20_f32.ln(), dryness / half)
    } else {
        mix(0.20_f32.ln(), 0.05_f32.ln(), dryness / half - 1.0)
    };
    log.exp().min(WETTEST)
}

/// Share of the day with sun: 0.40 where it is wet, 0.85 in deserts.
fn sunshine(wetness: f32) -> f32 {
    let t = (wetness.max(0.05).ln() / 0.05_f32.ln()).clamp(0.0, 1.0);
    mix(0.40, 0.85, t)
}

/// The inverse of mote's smoothstep between 0 and 1.
fn unsmooth(y: f32) -> f32 {
    0.5 - ((1.0 - 2.0 * y.clamp(0.0, 1.0)).asin() / 3.0).sin()
}

/// A month's warmth `high` metres up, from its warmth on level ground and how
/// far it stands from the year's mean there.
fn lifted(level: f32, apart: f32, high: f32) -> f32 {
    level - LAPSE * (1.0 + STEEPER * apart) * high
}

impl Place {
    /// mote draws four fifths less sand in the mountains: they are that much less dry.
    fn mountain_wet(self, dryness: f32) -> f32 {
        let sand = smoothstep(0.0, 0.3, dryness);
        0.3 * (unsmooth(sand) - unsmooth(sand * (1.0 - 0.8 * self.relief)))
    }

    fn dryness(self, sine: f32) -> f32 {
        let all = dryness(self.dry, dry_belt(sine));
        all - self.mountain_wet(all)
    }

    /// 0 on wet ground, 1 on full sand.
    pub fn sand(self) -> f32 {
        smoothstep(0.0, 0.3, self.dryness(self.sine))
    }

    pub fn climate(self) -> Climate {
        let summer = SUMMER * swing(self.sine, INLAND[0]) / 2.0;
        let above = lifted(0.0, summer, snow_line(self.sine));
        let year = melt_warmth(SNOW_RAIN) - above - summer;
        let half = swing(self.sine, mix(INLAND[0], INLAND[1], self.sand())) / 2.0;
        let north = if self.sine < 0.0 { -1.0 } else { 1.0 };
        // 1 in July and -1 in January, in the north.
        let season = |m: usize| -north * (m as f32 * std::f32::consts::TAU / 12.0).cos();
        let months = std::array::from_fn(|m| m);
        let level = months.map(|m| year + half * season(m));

        let wet = wetness(self.dryness(self.sine));
        let sun = sunshine(wet);
        let at_sea = Climate {
            warmth: level,
            rain: [0.0; 12],
            sun,
            sine: self.sine,
        };
        let total = wet * potential(&at_sea);
        let shares = months.map(|m| {
            // The belt stands nearer the pole in summer: the place then sees what lies equatorward.
            let latitude = self.sine.abs().asin() - BELT_SWING * season(m);
            wetness(self.dryness(latitude.sin()))
        });
        let sum: f32 = shares.iter().sum();
        Climate {
            warmth: level.map(|t| lifted(t, t - year, self.high)),
            rain: shares.map(|s| total * s / sum),
            ..at_sea
        }
    }
}

impl Climate {
    /// A real place, from its monthly means. Without a record of the sun, the
    /// rule's own guess from how wet it is.
    pub fn measured(sine: f32, warmth: [f32; 12], rain: [f32; 12], sun: Option<f32>) -> Self {
        let mut climate = Self {
            warmth,
            rain,
            sun: 0.5,
            sine,
        };
        let wet = climate.rainfall() / potential(&climate).max(1.0);
        climate.sun = sun.unwrap_or_else(|| sunshine(wet));
        climate
    }

    pub fn coldest(&self) -> f32 {
        self.warmth.iter().copied().fold(f32::MAX, f32::min)
    }

    pub fn warmest(&self) -> f32 {
        self.warmth.iter().copied().fold(f32::MIN, f32::max)
    }

    pub fn mean(&self) -> f32 {
        self.warmth.iter().sum::<f32>() / 12.0
    }

    pub fn rainfall(&self) -> f32 {
        self.rain.iter().sum()
    }

    /// Each day's mean, straight between the middles of the months.
    pub fn days(&self) -> [f32; 365] {
        std::array::from_fn(|d| {
            let at = (d as f32 + 0.5) / 365.0 * 12.0 + 11.5;
            let (m, t) = (at as usize, at.fract());
            mix(self.warmth[m % 12], self.warmth[(m + 1) % 12], t)
        })
    }

    pub fn day_degrees(&self, above: f32) -> f32 {
        self.days().iter().map(|t| (t - above).max(0.0)).sum()
    }

    /// Mean warmth of the days a tree can grow, and how many there are (Körner 2012: above 0.9 C).
    pub fn season(&self) -> (f32, f32) {
        let days = self.days();
        let warm = days.iter().filter(|t| **t > 0.9);
        let (sum, count) = warm.fold((0.0, 0.0), |(s, n), t| (s + t, n + 1.0));
        (if count > 0.0 { sum / count } else { 0.0 }, count)
    }

    pub fn year(&self) -> Year {
        Year::new(self)
    }
}
