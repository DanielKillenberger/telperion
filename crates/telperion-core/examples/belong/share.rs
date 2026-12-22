//! Who holds the ground: every tree seeds into openings as well as the place
//! suits it, and grows on under the others by the light it needs. Openings
//! come at a steady rate, so young ground belongs to those that love light and
//! old ground to those that bear shade.
use super::{
    climate::Climate,
    species::{Site, Species},
    water::Soil,
};

/// New openings a year, as a share of the forest (Runkle 1982).
pub const OPENINGS: f32 = 0.01;
/// How fast a species that nothing holds back takes an opening, a year. Chosen, not measured.
const TAKES: f32 = 0.1;
/// Leaf area of a closed forest over the ground (Asner 2003), and how leaves dim light.
const LEAVES: f32 = 5.1;
const DIMS: f32 = 0.5;

/// How trees share a place.
#[derive(Clone, Debug)]
pub struct Shares {
    /// Of the ground under crowns, 0 to 1.
    pub cover: f32,
    /// Each species' part of that cover, by its place in the table.
    pub part: Vec<f32>,
}

/// Growth in part of full sun, for a shade score of 1 to 5 (JABOWA's two curves, 1972).
fn growth(light: f32, shade: f32) -> f32 {
    let bears = 1.0 - (-4.64 * (light - 0.05)).exp();
    let loves = 2.24 * (1.0 - (-1.136 * (light - 0.08)).exp());
    let t = ((shade - 1.0) / 4.0).clamp(0.0, 1.0);
    bears.max(0.0) * t + loves.max(0.0) * (1.0 - t)
}

/// An opening a tree or a few leave when they fall, m2: the middle of the 50
/// to 2009 that Runkle measured, by ratio.
const OPENING: f32 = 317.0;
/// Ages that stand for the whole forest, each for an equal part of its ground.
const AGES: usize = 8;

/// Light in the middle of an opening of `area` among trees `tall` metres high,
/// over a floor that has `floor` of it: the round piece of sky above the trees.
fn light_in(area: f32, tall: f32, floor: f32) -> f32 {
    let wide = area / std::f32::consts::PI;
    let sky = wide / (wide + tall * tall);
    sky + (1.0 - sky) * floor
}

/// A place's forest before asking how old one spot of it is.
pub struct Forest<'a> {
    species: &'a [Species],
    suits: Vec<f32>,
    /// Each species' share of the seed that falls here.
    seed: Vec<f32>,
    pub cover: f32,
    floor: f32,
    tall: f32,
}

impl<'a> Forest<'a> {
    /// The forest a place comes to: first sown evenly, then with its own seed.
    pub fn new(species: &'a [Species], site: &Site) -> Self {
        let suits: Vec<f32> = species
            .iter()
            .map(|s| if s.sown { s.suits(site) } else { 0.0 })
            .map(|s| if s > OPENINGS / TAKES { s } else { 0.0 })
            .collect();
        let best = suits.iter().copied().fold(0.0, f32::max);
        // Openings are taken at TAKES and made at OPENINGS: what stays covered (Levins 1969).
        let closed = if best > 0.0 {
            1.0 - OPENINGS / (TAKES * best)
        } else {
            0.0
        };
        // Dry ground carries the leaves its water keeps.
        let cover = closed * site.water.supply;
        let heights = species
            .iter()
            .zip(&suits)
            .map(|(s, suits)| s.height * suits);
        let mut forest = Self {
            species,
            seed: vec![1.0; species.len()],
            cover,
            floor: 1.0 - cover * (1.0 - (-DIMS * LEAVES).exp()),
            tall: heights.fold(0.0, f32::max),
            suits,
        };
        forest.seed = forest.usual();
        forest
    }

    /// Each species' part of the crowns on ground that an opening of `area`
    /// cleared `age` years ago.
    pub fn at_age(&self, age: f32, area: f32) -> Vec<f32> {
        let light = light_in(area, self.tall, self.floor);
        let each = self.species.iter().zip(&self.suits).zip(&self.seed);
        let mut part: Vec<f32> = each
            .map(|((s, suits), seed)| {
                let gains = TAKES * suits * growth(self.floor, s.shade) - 1.0 / s.life;
                seed * suits * growth(light, s.shade) * (gains * age).exp()
            })
            .collect();
        let sum: f32 = part.iter().sum();
        if sum > 0.0 {
            part.iter_mut().for_each(|p| *p /= sum);
        }
        part
    }

    /// The mean over a forest whose openings came at a steady rate.
    pub fn usual(&self) -> Vec<f32> {
        let mut mean = vec![0.0; self.species.len()];
        for k in 0..AGES {
            let age = -(1.0 - (k as f32 + 0.5) / AGES as f32).ln() / OPENINGS;
            for (m, p) in mean.iter_mut().zip(self.at_age(age, OPENING)) {
                *m += p / AGES as f32;
            }
        }
        mean
    }
}

/// How trees share a place, over all ages.
pub fn usual(species: &[Species], site: &Site) -> Shares {
    let forest = Forest::new(species, site);
    Shares {
        cover: forest.cover,
        part: forest.usual(),
    }
}

/// A place asked about without its slope or rock.
pub fn on_level(species: &[Species], climate: &Climate, nutrients: f32) -> (Site, Shares) {
    let soil = Soil {
        nutrients,
        ..Soil::LEVEL
    };
    let site = Site::new(climate, climate.year().water(soil), soil);
    let shares = usual(species, &site);
    (site, shares)
}
