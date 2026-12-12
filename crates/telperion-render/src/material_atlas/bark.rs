use telperion_core::material::MaterialParams;

pub(super) fn inputs(m: &MaterialParams) -> super::Inputs {
    super::Inputs {
        geometry: 0,
        values: [
            m.ridge_scale,
            m.plate_scale,
            m.furrow_strength,
            m.mature_furrow_strength,
            m.bark_roughness,
            m.roughness_detail,
            m.cavity_strength,
            m.bark_grain_scale,
            m.bark_grain_strength,
            m.lichen_scale,
            m.lichen_coverage,
            m.bark_mottle_scale,
        ]
        .map(|x| x as f32),
    }
}
