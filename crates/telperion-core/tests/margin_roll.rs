use telperion_core::{foliage::ElementParams, pipeline::executor};

#[test]
fn rolled_margins_keep_the_midrib_and_nested_levels() {
    for cup in [-0.35, 0., 0.35] {
        let p = ElementParams {
            cup,
            cross_segments: 32,
            ..Default::default()
        };
        let plain = executor::element(p).unwrap();
        for margin_roll in [-1., -0.5, -0.1, 0., 0.1, 0.5, 1.] {
            let blade = executor::element(ElementParams { margin_roll, ..p }).unwrap();
            blade.validate().unwrap();
            assert!(blade.levels.len() > 1);
            for row in &blade.anatomy.as_ref().unwrap().sections {
                if row.len() == 1 {
                    continue;
                }
                let v = &blade.positions[row.clone()];
                assert_eq!(v[8..=24], plain.positions[row.clone()][8..=24]);
                let edge = v[32] - v[24];
                if margin_roll.abs() == 1. {
                    assert!(edge.x.abs() < 1e-7 && edge.z * margin_roll > 0.);
                    assert!(v[32].x < v[31].x);
                }
                // Each wing stays on its side. The tangent turns smoothly.
                for w in v.windows(3) {
                    assert!((w[1] - w[0]).normalized().dot((w[2] - w[1]).normalized()) > 0.75);
                }
                for i in 0..32 {
                    assert!(i >= 16 || v[i].x < 0.);
                    assert!(i < 16 || v[i + 1].x > 0.);
                    for j in i + 2..32 {
                        let side = |a: usize, b: usize| (v[a + 1] - v[a]).cross(v[b] - v[a]).y;
                        assert!(
                            side(i, j) * side(i, j + 1) >= 0. || side(j, i) * side(j, i + 1) >= 0.
                        );
                    }
                }
            }
        }
    }
    let shaft = ElementParams {
        section_roundness: 1.,
        ..Default::default()
    };
    assert_eq!(
        executor::element(shaft),
        executor::element(ElementParams {
            margin_roll: -1.,
            ..shaft
        })
    );
}

#[test]
fn refining_a_coarse_cup_starts_on_the_authored_chords() {
    let p = ElementParams {
        cross_segments: 2,
        ..Default::default()
    };
    let plain = executor::element(p).unwrap();
    let onset = executor::element(ElementParams {
        margin_roll: -1e-8,
        ..p
    })
    .unwrap();
    let sections =
        |e: &telperion_core::foliage::Element| e.anatomy.as_ref().unwrap().sections.clone();
    for (a, b) in sections(&plain).into_iter().zip(sections(&onset)) {
        if a.len() == 1 {
            continue;
        }
        let old = &plain.positions[a];
        let new = &onset.positions[b];
        for (i, v) in new.iter().enumerate() {
            let t = 2. * i as f64 / (new.len() - 1) as f64;
            let predicted = if t < 1. {
                old[0].lerp(old[1], t)
            } else {
                old[1].lerp(old[2], t - 1.)
            };
            assert!(predicted.distance(*v) < 1e-8);
        }
    }
}
