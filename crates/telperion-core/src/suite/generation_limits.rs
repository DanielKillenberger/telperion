use telperion_core::presets::Preset;

#[test]
fn new_limits_are_named_validated_and_walked() {
    use serde_json::json;
    use telperion_core::{blend, envelope::Envelope, params};
    let a = Preset::Ordinary.parameters();
    let overlay = json!({
        "canopy": {"clumpSystemOrder": 4, "clumpNeighbours": 24},
        "surface": {"socketContainment": 0.5},
        "skeleton": {"bias": {"supernatural": {"maxWritheMagnitude": 2}}}
    });
    let b = params::overlay(&a, &overlay).unwrap();
    let walk = params::metadata(&blend::families(&a, &b, 0.5).unwrap());
    for (path, expected) in [
        ("/canopy/clumpSystemOrder", 3.),
        ("/canopy/clumpNeighbours", 18.),
        ("/surface/socketContainment", 0.7),
        ("/skeleton/bias/supernatural/maxWritheMagnitude", 1.45),
    ] {
        assert!(
            (walk.pointer(path).unwrap().as_f64().unwrap() - expected).abs() < 1e-12,
            "{path}"
        );
    }
    let mut f = a;
    f.skeleton.bias.supernatural.max_writhe_magnitude = 9.;
    assert!(f
        .skeleton
        .bias
        .validate()
        .unwrap_err()
        .to_string()
        .contains("maxWritheMagnitude"));
    f.surface.socket_containment = 1.1;
    assert!(f
        .surface
        .validate()
        .unwrap_err()
        .to_string()
        .contains("socketContainment"));
    f.canopy.clump_neighbours = 0;
    let error = telperion_core::foliage::place(
        &Default::default(),
        Envelope::default(),
        1,
        f.canopy,
        None,
        Default::default(),
    )
    .unwrap_err();
    assert!(error.to_string().contains("clumpNeighbours"));
    let error = params::overlay(&b, &json!({"canopy":{"clumpSystemOrder":-1}})).unwrap_err();
    assert!(error.to_string().contains("clumpSystemOrder"));
}

#[test]
fn envelope_endpoints_and_small_shoulders_take_effect() {
    use telperion_core::envelope::Envelope;
    for fullness in [0., 1.] {
        let e = Envelope {
            fullness,
            shoulder: 0.05,
            ..Default::default()
        };
        e.validate().unwrap();
        let y = e.height * (e.crown_base + (1. - e.crown_base) * 0.5);
        let expected = e.max_radius() * (1. - 0.5_f64.powf(0.05)).powf(20.);
        assert!((e.radius_at(y) - expected).abs() < 1e-14);
    }
}
