//! Who holds the ground: every tree seeds into openings as well as the place
//! suits it, and grows on under the others by the light it needs. Openings
//! come at a steady rate, so young ground belongs to those that love light and
//! old ground to those that bear shade.
use super::{species::{Site, Species}, water::Soil};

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

/// What grows on ground last cleared `age` years ago.
pub fn at_age(species: &[Species], site: &Site, age: f32) -> Shares {
    let suits: Vec<f32> = species
        .iter()
        .map(|s| if s.sown { s.suits(site) } else { 0.0 })
        .collect();
    let best = suits.iter().copied().fold(0.0, f32::max);
    // Openings are taken at TAKES and made at OPENINGS: what stays covered (Levins 1969).
    let closed = if best > 0.0 { (1.0 - OPENINGS / (TAKES * best)).max(0.0) } else { 0.0 };
    // Dry ground carries the leaves its water keeps; bare rock carries none.
    let cover = closed * site.water.supply;
    let floor = 1.0 - cover * (1.0 - (-DIMS * LEAVES).exp());
    let mut part: Vec<f32> = species
        .iter()
        .zip(&suits)
        .map(|(s, &suits)| {
            let gains = TAKES * suits * growth(floor, s.shade) - 1.0 / s.life;
            if suits > OPENINGS / TAKES {
                suits * growth(1.0, s.shade) * (gains * age).exp()
            } else {
                0.0
            }
        })
        .collect();
    let sum: f32 = part.iter().sum();
    if sum > 0.0 {
        part.iter_mut().for_each(|p| *p /= sum);
    }
    Shares { cover: if sum > 0.0 { cover } else { 0.0 }, part }
}

/// The mean over a forest whose openings came at a steady rate: eight ages,
/// each standing for an eighth of the ground.
pub fn usual(species: &[Species], site: &Site) -> Shares {
    const AGES: usize = 8;
    let mut mean = Shares { cover: 0.0, part: vec![0.0; species.len()] };
    for k in 0..AGES {
        let age = -(1.0 - (k as f32 + 0.5) / AGES as f32).ln() / OPENINGS;
        let one = at_age(species, site, age);
        mean.cover += one.cover / AGES as f32;
        for (m, p) in mean.part.iter_mut().zip(one.part) {
            *m += p / AGES as f32;
        }
    }
    mean
}

/// A place asked about without its slope or rock.
pub fn on_level(species: &[Species], climate: &super::climate::Climate) -> (Site, Shares) {
    let water = climate.year().water(Soil::LEVEL);
    let site = Site::new(climate, water, Soil::LEVEL);
    let shares = usual(species, &site);
    (site, shares)
}
