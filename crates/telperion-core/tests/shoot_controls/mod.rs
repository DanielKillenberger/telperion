//! Fixed growth and rendering controls from 9a8fd210c, before the
//! catalogue retune. Keep these independent of the live artistic inputs.
use telperion_core::presets::{values, Family, Preset};

pub fn family(preset: Preset) -> Family {
    let rows = match preset {
        Preset::OregonWhiteOak => include_str!("oregon-white-oak.txt"),
        Preset::NorwaySpruce => include_str!("norway-spruce.txt"),
        Preset::JapaneseMaple => include_str!("japanese-maple.txt"),
        Preset::EuropeanBeech => include_str!("european-beech.txt"),
        Preset::SilverBirch => include_str!("silver-birch.txt"),
        Preset::WeepingWillow => include_str!("weeping-willow.txt"),
        Preset::DatePalm => include_str!("date-palm.txt"),
        Preset::Telperion => include_str!("telperion.txt"),
        Preset::Laurelin => include_str!("laurelin.txt"),
        _ => return preset.parameters(),
    };
    values::read(rows).unwrap()
}
