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
    form.tropism_hi = 0.1;
    form.twig_droop_lo = 0.18;
    family
}

/// The shipped cherry with the crown it had before 29 Dec 2026, which the
/// checks of a cut and of the wood round a tree were measured on. Why they do
/// not all hold on the shipped one yet is the open spec
/// `a-cut-cherry-shows-all-its-leaf-and-no-wood-in-the-cut`.
#[allow(dead_code)] // Read by the core's own tests alone.
pub fn narrow_cherry() -> Family {
    let mut family = Preset::YoshinoCherry.parameters();
    let form = &mut family.traits.form;
    form.shoot_max_m = 0.95;
    form.branch_readiness = 3.6;
    form.pa_step_branch = 0.23;
    form.insertion_rad = 0.66;
    form.insertion_pa_slope = 0.35;
    form.lateral_angle_target = 1.1;
    form.tropism = 0.3;
    form.sympodial_abort = 0.25;
    form.sympodial_order_decay = 0.53;
    form.bud_stock_per_m = 60.0;
    form.fine_shoot_leaf_m2 = 0.032;
    form.twig_droop_hi = 0.48;
    family
}
