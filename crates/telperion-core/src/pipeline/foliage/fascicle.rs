//! A flush grows between the primary blade (+Y) and the shoot (+Z).
//! The two outer blades diverge across the shoot and the youngest rises
//! through their gap. Scale grows from zero without changing the primary.
use crate::{math::Vec3, rng::Rng};

pub(crate) fn blades(flush: f64, rng: &mut Rng) -> [(Vec3, f64); 3] {
    let bank = rng.range(-0.16, 0.16);
    let side = if rng.next_f64() < 0.5 { -1. } else { 1. };
    [
        (Vec3::new(bank + side * 0.82, 1., 0.38), flush * 0.75),
        (Vec3::new(bank - side * 0.96, 1., 0.56), flush * 0.62),
        (Vec3::new(bank, 1., 1.25), flush * 0.48),
    ]
}

#[cfg(test)]
#[test]
fn carried_axillary_flush_preserves_spray_allocation_and_levels() {
    use crate::{mesh, presets::Preset};
    for (preset, opp, cap) in [
        (Preset::EuropeanBeech, 1., 0.001),
        (Preset::NorwaySpruce, 0., 0.),
        (Preset::EuropeanBeech, 0.4, 0.),
    ] {
        let mut f = preset.parameters();
        f.canopy.axillary_flush = 0.;
        f.age = 8.;
        f.canopy.opposite_leaves = opp;
        f.traits.form.rosette_leaf_cap = cap;
        let base = mesh::drawn(&f).unwrap().foliage;
        assert!(!base.instances.leaves.is_empty());
        // The grower's own levels: a fuller shoot may get a step more, and a
        // simpler one corners of its own.
        let own = |f: &_| crate::pipeline::executor::own_element(f);
        let bare = own(&f);
        for strength in [0.001, 0.5, 1.] {
            f.canopy.axillary_flush = strength;
            let tuft = mesh::drawn(&f).unwrap().foliage;
            assert_eq!(base.instances.leaves, tuft.instances.leaves);
            assert_eq!(base.instances.sky_visibility, tuft.instances.sky_visibility);
            tuft.element.validate().unwrap();
            assert!(tuft.element.indices.len() > base.element.indices.len());
            let full = own(&f);
            assert_eq!(full.levels.len(), bare.levels.len());
            if cap > 0. {
                let n = bare.positions.len();
                assert_eq!(full.positions[..n], bare.positions);
                for level in &full.levels {
                    let span = level.indices.start as usize..level.indices.end as usize;
                    let per = full.positions.len() / 4;
                    for i in 0..4 {
                        assert!(full.level_indices[span.clone()]
                            .iter()
                            .any(|&v| v as usize / per == i));
                    }
                }
                // The delivered levels keep each blade up to its tip.
                let all = &tuft.element.positions;
                let far = |p: &Vec3| p.length();
                for blade in full.positions.chunks(full.positions.len() / 4) {
                    let tip = blade
                        .iter()
                        .max_by(|a, b| far(a).total_cmp(&far(b)))
                        .unwrap();
                    for level in &tuft.element.levels {
                        let span = level.indices.start as usize..level.indices.end as usize;
                        assert!(tuft.element.level_indices[span].iter().any(|&v| (all
                            [v as usize]
                            - *tip)
                            .length()
                            < 1e-3 * far(tip)));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn axillary_flush_below_float_resolution_keeps_sprays_valid() {
    use crate::{mesh, presets::Preset};
    let mut f = Preset::NorwaySpruce.parameters();
    f.age = 8.;
    f.element.scale_appress = 1.;
    f.canopy.spray_flatten = 1.;
    let base = mesh::drawn(&f).unwrap().foliage;
    for strength in [f64::MIN_POSITIVE, 1e-15, f64::from(f32::EPSILON)] {
        f.canopy.axillary_flush = strength;
        let tuft = mesh::drawn(&f).unwrap().foliage;
        tuft.element.validate().unwrap();
        assert_eq!(base.instances.leaves, tuft.instances.leaves);
        assert_eq!(
            base.element.positions == tuft.element.positions,
            strength < f64::from(f32::EPSILON)
        );
    }
}

#[cfg(test)]
#[test]
fn species_spray_element_deduplicates_across_seeds() {
    use crate::{mesh, presets::Preset};
    for preset in [
        Preset::SilverBirch,
        Preset::EuropeanBeech,
        Preset::WeepingWillow,
        Preset::YoshinoCherry,
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
    ] {
        let mut f = preset.parameters();
        f.age = 8.;
        f.skeleton.seed = 1;
        let first = mesh::drawn(&f).unwrap().foliage;
        for seed in [7, 42, 99] {
            f.skeleton.seed = seed;
            let other = mesh::drawn(&f).unwrap().foliage;
            assert_eq!(
                first.element, other.element,
                "{preset:?} seed {seed} diverged in canonical spray Element"
            );
            assert_ne!(
                first.instances.leaves, other.instances.leaves,
                "{preset:?} seed {seed} should still diverge in crown leaf placement"
            );
        }
    }
}
