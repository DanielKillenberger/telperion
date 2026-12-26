//! Prints how much of a species' foliage comes and goes from year to year.
//! `leaf_years <preset | family.json> <seed | -> <from> <to>`, one JSON line
//! a year: the leaves, the crown's height and width, and the flipping share
//! of the three years ending there.
#[path = "../tests/leaf_years/mod.rs"]
mod leaf_years;
use leaf_years::{crown, flipping_share, over_years, Crown};
use telperion_core::presets::Preset;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let [_, species, seed, from, to] = &args[..] else {
        return Err("leaf_years <preset | family.json> <seed | -> <from> <to>".into());
    };
    let mut family = match Preset::from_id(species) {
        Some(preset) => preset.parameters(),
        None => telperion_core::params::overlay(
            &telperion_core::Family::default(),
            &serde_json::from_str(&std::fs::read_to_string(species)?)?,
        )?,
    };
    if seed != "-" {
        family.skeleton.seed = seed.parse()?;
    }
    let seed = family.skeleton.seed;
    let mut years: Vec<Crown> = Vec::new();
    over_years(family, from.parse()?, to.parse()?, |age, mesh| {
        years.push(crown(mesh));
        let share = match &years[..] {
            [.., a, b, c] => format!("{:.4}", flipping_share([a, b, c])),
            _ => "null".into(),
        };
        let (low, high) = (mesh.bounds.min, mesh.bounds.max);
        println!(
            "{{\"species\":\"{species}\",\"seed\":{seed},\"age\":{age},\"leaves\":{},\"height\":{:.3},\"width\":{:.3},\"flipping\":{share}}}",
            mesh.foliage_instances(),
            high.y,
            (high.x - low.x).max(high.z - low.z),
        );
    });
    Ok(())
}
