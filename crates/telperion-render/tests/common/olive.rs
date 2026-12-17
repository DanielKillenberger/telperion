use telperion_core::presets::{Family, Preset};
pub fn mediterranean_olive(seed: u32, basitony: f64) -> Family {
    let mut f = Preset::OregonWhiteOak.parameters();
    f.skeleton.seed = seed;
    f.age = 45.0;
    f.traits.form.height_scale = 10.0;
    f.traits.form.shoot_max_m = 0.45;
    f.traits.form.apical_control = 0.32;
    f.traits.form.sympodial_abort = 0.42;
    f.traits.form.sympodial_order_decay = 0.45;
    f.traits.form.crown_clear_frac = 0.05;
    f.traits.form.crown_clear_strength = 0.0;
    f.traits.form.wander_rad_per_m = 0.42;
    f.traits.form.wander_hi = 1.05;
    f.traits.wood.storage_parenchyma = 1.2;
    f.traits.wood.storage_focus = 0.35;
    f.traits.form.basitony = basitony;
    // Small lanceolate sage-olive foliage for clear visual differentiation (in-memory only).
    f.element.lobe_count = 0;
    f.element.lobe_depth = 0.0;
    f.element.length = 0.065;
    f.element.width = 0.018;
    f.material.leaf_front_red = 0.095;
    f.material.leaf_front_green = 0.135;
    f.material.leaf_front_blue = 0.075;
    f.material.leaf_back_red = 0.24;
    f.material.leaf_back_green = 0.27;
    f.material.leaf_back_blue = 0.21;
    f
}
