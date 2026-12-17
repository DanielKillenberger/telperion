use super::*;
use crate::{
    pipeline::{self, executor, FieldRequest, Request},
    presets::Preset,
};

fn sample() -> (ElementParams, CanopyParams) {
    let e = ElementParams {
        length: 0.034,
        width: 0.014,
        connector_length: 0.022,
        axial_segments: 10,
        ..ElementParams::default()
    };
    let p = CanopyParams {
        leaflet_count: 26.,
        rachis_length: 0.26,
        pinna_continuation: 1.,
        ..CanopyParams::default()
    };
    (e, p)
}

#[test]
fn pinna_walk_retains_the_midrib_and_continuously_opens_pairs() {
    let (leaf, mut p) = sample();
    let raw = executor::element(leaf).unwrap();
    let a = raw.anatomy.as_ref().unwrap();
    let first = a.vertices.end;
    let mut last = 0.;
    for step in 1..=512 {
        p.pinna_continuation = step as f64 / 512.;
        let e = divide(raw.clone(), &leaf, &p, 1).unwrap();
        e.validate().unwrap();
        assert_eq!(e.levels.len(), raw.levels.len());
        assert_eq!(e.indices.len(), raw.indices.len() + 8 * 24);
        assert_eq!(e.positions[0], raw.positions[0]);
        let mut previous = f64::INFINITY;
        for pair in e.positions[first..first + 96].chunks_exact(12) {
            let t = (pair[0].y - raw.positions[0].y) / leaf.length;
            assert!((0.0..1.0).contains(&t));
            assert_eq!(pair[0], pair[6]);
            assert!(pair[5].x < 0. && pair[11].x > 0.);
            let length = (pair[5] - pair[0]).length();
            assert!(length < previous);
            previous = length;
        }
        let length = (e.positions[first + 5] - e.positions[first]).length();
        assert!(length > last && length - last <= leaf.width / 512.);
        last = length;
    }
    for fraction in [1e-14, 1e-9, 1e-5, 0.5, 1.] {
        p.pinna_continuation = fraction;
        for fan in [0., 1.] {
            p.leaflet_fan_spread = fan;
            let e = divide(raw.clone(), &leaf, &p, 26).unwrap();
            e.validate().unwrap();
            assert_eq!(e.levels.len(), raw.levels.len());
            let lo = &e.levels[0].indices;
            let max = e.indices.iter().copied().max().unwrap();
            assert!(e.level_indices[lo.start as usize..lo.end as usize]
                .iter()
                .all(|&v| v > max));
        }
    }
}

#[test]
fn pinna_birth_and_real_index_limit() {
    let (mut leaf, p) = sample();
    leaf.width = 0.015;
    for delta in [-1e-7, 0., 1e-7, 0.01] {
        leaf.length = 0.04 + delta;
        let raw = executor::element(leaf).unwrap();
        let e = divide(raw.clone(), &leaf, &p, 1).unwrap();
        e.validate().unwrap();
        let first = raw.anatomy.unwrap().vertices.end;
        if e.indices.len() > raw.indices.len() + 8 * 24 {
            let end = first + 96;
            assert!((e.positions[end + 5] - e.positions[end]).length() <= delta * 2.);
        } else {
            assert!(delta <= 1e-7);
        }
    }
    leaf.length = 1000.;
    leaf.width = 0.0001;
    let raw = executor::element(leaf).unwrap();
    assert!(matches!(
        divide(raw, &leaf, &p, 26),
        Err(Error::Memory { store: STORE, .. })
    ));
}

#[test]
fn pinna_carried_and_rosette_use_the_same_sites_and_planned_geometry() {
    let _turn = crate::one_tree::turn();
    for preset in [Preset::YoshinoCherry, Preset::DatePalm] {
        let mut f = preset.parameters();
        let rose = preset == Preset::DatePalm;
        f.age = if rose { 13. } else { 8. };
        f.skeleton.seed = 1;
        f.canopy.acanthophylls = 0.;
        f.canopy.leaflet_count = if rose { 92. } else { 26. };
        f.canopy.rachis_length = if rose { 2.7 } else { 0.26 };
        if rose {
            f.canopy.rosette_fronds = 24.;
            f.canopy.skirt_fronds = 4.;
        } else {
            f.element = sample().0;
        }
        let request = Request {
            curve: true,
            leaves: true,
            motion: true,
            field: Some(FieldRequest {
                n: 12,
                limb_order: None,
            }),
            ..Request::default()
        };
        let zero = pipeline::build(&f, request).unwrap().outputs;
        f.canopy.pinna_continuation = 1.;
        let active = pipeline::build(&f, request).unwrap().outputs;
        let blade = active.element.as_ref().unwrap();
        blade.validate().unwrap();
        assert!(
            blade.indices.len() > zero.element.as_ref().unwrap().indices.len(),
            "{preset:?}"
        );
        assert_eq!(blade.levels.len(), zero.element.unwrap().levels.len());
        let sites = active.leaves.unwrap().instances;
        assert!(!sites.leaves.is_empty());
        let old = zero.leaves.unwrap().instances;
        assert_eq!(old.leaves.len(), sites.leaves.len());
        if !rose {
            assert_eq!(old.leaves, sites.leaves);
        }
        assert_eq!(
            active.motion.unwrap().foliage_limbs,
            zero.motion.unwrap().foliage_limbs
        );
        let direct = executor::grow(&f).unwrap().expansion().unwrap();
        assert_eq!(direct.element(), blade);
        let only = pipeline::build(
            &f,
            Request {
                field: request.field,
                ..Request::default()
            },
        )
        .unwrap()
        .outputs;
        assert_eq!(only.plan.unwrap().total, active.plan.unwrap().total);
        if rose {
            for (cauline, spines, years) in [(1., 0., 0.), (0., 2., 0.), (0., 0., 30.)] {
                f.canopy.cauline = cauline;
                f.canopy.acanthophylls = spines;
                f.canopy.frond_establishment = years;
                let x = executor::grow(&f).unwrap().expansion().unwrap();
                assert!(x.element().indices.len() < blade.indices.len());
            }
        }
    }
}
