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

/// The shipped spruce with the limbs it had before 25 Dec 2026, which rise at
/// their ends. The shipped tree's all fall, so a level cut that takes a limb
/// takes it at the stem and leaves no cut twig to look at.
#[allow(dead_code)] // Read by the core's own tests alone.
pub fn rising_spruce() -> Family {
    let mut family = Preset::NorwaySpruce.parameters();
    let form = &mut family.traits.form;
    form.lateral_angle_target = -0.34;
    form.lateral_pitch_hi = -0.75;
    form.bough_upturn = 1.45;
    form.upturn_half_m = 1.18;
    form.limb_lift = 0.105;
    form.tropism_hi = 0.1;
    form.twig_droop_lo = 0.18;
    family
}
