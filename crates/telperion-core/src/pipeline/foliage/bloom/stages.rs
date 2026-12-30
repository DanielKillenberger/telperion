//! How far a flower and its fruit have come at every age, as a table a shader
//! reads: filled by the rule the core draws by, never by a second one.
use super::{fruit::Course, scales, season, BloomParams};
use crate::tree::Stay;

/// The samples of one stretch between two turns, its ends included.
pub const SAMPLES: usize = 17;

/// A flower wide open at one, at one age.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stage {
    /// The size of its petals.
    pub petals: f64,
    /// That of its fruit where it sets a whole one.
    pub fruit: f64,
    pub ripe: f64,
    /// How much of that fruit's scales still stands.
    pub held: f64,
    /// How far its scales stand open.
    pub open: f64,
}

/// One stretch in which nothing turns: `at` it begins and `long` it lasts.
#[derive(Debug, Clone, PartialEq)]
pub struct Stretch {
    pub at: f64,
    pub long: f64,
    pub stages: [Stage; SAMPLES],
}

/// A flower's life from its opening to the day its fruit is gone.
#[derive(Debug, Clone, PartialEq)]
pub struct Stages {
    pub stretches: Vec<Stretch>,
}

impl BloomParams {
    /// A flower `age` years after it opened, whose fruit `falls` at an age of
    /// its own or within the year.
    pub fn stage(&self, age: f64, falls: Option<f64>) -> Stage {
        let stay = falls.map(|falls| Stay {
            age,
            falls,
            before: None,
        });
        let fruit = Course::of(self, falls).ovary(self, age, 1.);
        let open = 1. + (fruit.open - 1.) * scales::kept(self);
        Stage {
            petals: season(self, self.opens + age, 0., stay),
            fruit: fruit.scale,
            ripe: fruit.ripe,
            held: fruit.scale * fruit.held,
            open,
        }
    }

    /// How far the inner petals are scales of the fruit.
    pub fn scales_kept(&self) -> f64 {
        scales::kept(self)
    }

    /// The table of a fruit that `falls` at an age of its own, or within the year.
    pub fn stages(&self, falls: Option<f64>) -> Stages {
        let turns = Course::of(self, falls).turns(self);
        let stretches = turns.windows(2).map(|w| {
            let long = w[1] - w[0];
            let within = |i: usize| {
                // At its two ends it is what it is just inside.
                w[0] + long * (1e-9 + (1. - 2e-9) * i as f64 / (SAMPLES - 1) as f64)
            };
            Stretch {
                at: w[0],
                long,
                stages: std::array::from_fn(|i| self.stage(within(i), falls)),
            }
        });
        Stages {
            stretches: stretches.collect(),
        }
    }
}

impl Stages {
    /// What the table says of the age `age`: nothing before and after its life.
    pub fn read(&self, age: f64) -> Stage {
        let Some(s) = self.stretches.iter().rev().find(|s| s.at <= age) else {
            return Stage::default();
        };
        let x = (age - s.at) / s.long * (SAMPLES - 1) as f64;
        let (Some(a), Some(b)) = (s.stages.get(x as usize), s.stages.get(x as usize + 1)) else {
            return Stage::default();
        };
        let mix = |a: f64, b: f64| a + (b - a) * x.fract();
        Stage {
            petals: mix(a.petals, b.petals),
            fruit: mix(a.fruit, b.fruit),
            ripe: mix(a.ripe, b.ripe),
            held: mix(a.held, b.held),
            open: mix(a.open, b.open),
        }
    }
}
