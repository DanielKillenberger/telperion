//! A blade whose tip runs out, on the mesh that carries it.
use super::*;

/// A lime's, a birch's and a sacred fig's leaf, their tips run out by `long`.
fn leaves(long: f64) -> [ElementParams; 3] {
    let birch = Preset::SilverBirch.parameters().element;
    let lime = ElementParams {
        tip_sharpness: 0.75,
        ..hearts(0.1)[0]
    };
    let fig = ElementParams {
        length: 0.17,
        width: 0.125,
        widest_at: 0.32,
        base_fullness: 0.45,
        tip_sharpness: 0.6,
        serration_count: 0.,
        serration_depth: 0.,
        ..lime
    };
    [lime, birch, fig].map(|leaf| ElementParams {
        acumination: long,
        ..leaf
    })
}

/// The mesh draws the leaf its area is counted for, on the triangles it had,
/// and its farthest level no less of it than of the leaf without a drip tip.
#[test]
fn a_drip_tip_is_drawn_on_the_triangles_the_leaf_had() {
    for long in [0.02, 0.1, 0.2, 0.3, 0.35] {
        for (mut p, mut was) in leaves(long).into_iter().zip(leaves(0.)) {
            // The shoulder below the longest tips turns too fast for the
            // birch's ten sections, which cut 3 % of its leaf away there.
            if long > 0.3 {
                p.axial_segments = p.axial_segments.max(16);
                was.axial_segments = p.axial_segments;
            }
            let (e, was) = (build_element(p).unwrap(), build_element(was).unwrap());
            assert_eq!(e.indices, was.indices);
            let (blade, stalk) = drawn(&e);
            let off = (blade + stalk) / e.leaf_area() - 1.;
            // Two columns cut a cupped blade short.
            let most = if p.cross_segments == 2 { 0.022 } else { 0.012 };
            assert!(off.abs() < most, "{long}: {off:+.4} off");
            let far = |e: &Element| {
                let first = e.levels[0].indices.clone();
                let blade = &e.indices[e.anatomy.as_ref().unwrap().indices.clone()];
                inside(
                    e,
                    &e.level_indices[first.start as usize..first.end as usize],
                ) / inside(e, blade)
            };
            assert!(
                far(&e) > far(&was) - 0.05,
                "{long}: {} {}",
                far(&e),
                far(&was)
            );
        }
    }
}

/// A leaf changes by degree as its tip runs out, and has less blade at last.
#[test]
fn a_leaf_changes_by_degree_as_its_tip_runs_out() {
    for k in 0..3 {
        let at = |step: u32| build_element(leaves(f64::from(step) / 200.)[k]).unwrap();
        let areas: Vec<_> = (0..=70).map(|step| at(step).leaf_area()).collect();
        for (step, w) in areas.windows(2).enumerate() {
            let change = w[1] / w[0] - 1.;
            assert!(change.abs() < 0.02, "{k} {step}: {change:+.4}");
        }
        assert!(areas[70] < 0.85 * areas[0], "{k}");
    }
}

#[test]
fn a_needle_and_a_card_have_no_drip_tip() {
    let needle = Preset::NorwaySpruce.parameters().element;
    let card = ElementParams {
        card: true,
        ..leaves(0.)[0]
    };
    for p in [needle, card] {
        let grown = ElementParams {
            acumination: 0.3,
            ..p
        };
        assert_eq!(build_element(grown).unwrap(), build_element(p).unwrap());
    }
}

/// A partly rounded blade has less of its tip and of its notch, and its area
/// is counted with as much as its mesh is wide and its margin leaves of that.
#[test]
fn a_partly_rounded_blade_is_counted_with_the_tip_it_has() {
    const PLACES: u32 = 400;
    let at = |k: u32| (f64::from(k) + 0.5) / f64::from(PLACES);
    for round in [0., 0.1, 0.25, 0.4] {
        for (long, notch) in [(0., 0.), (0.3, 0.), (0., 0.2), (0.3, 0.2)] {
            let p = ElementParams {
                section_roundness: round,
                acumination: long,
                cordation: notch,
                cup: 0.,
                curl: 0.,
                ..leaves(0.)[2]
            };
            let e = build_element(p).unwrap();
            let leaf = margin::outline(p.section_roundness, outline::cut(&p));
            let cover = outline::carrier(&p);
            let strip = |t: f64| {
                let half = outline::half_width(&p, t, cover);
                let edge = 1. + cover * (2. * half / p.width - 1.);
                let within = (0..PLACES).filter(|k| {
                    let [s, side] = [t, edge * (2. * at(*k) - 1.)].map(|v| v as f32);
                    let ray = margin::ray_frame(s, side, &leaf);
                    cover == 0. || margin::margin(s, side, &ray, &leaf)[1] >= 0.
                });
                2. * half * within.count() as f64 / f64::from(PLACES)
            };
            let blade = (0..PLACES).map(|k| strip(at(k))).sum::<f64>() * p.length;
            let off = e.leaf_area() / (blade / f64::from(PLACES) + drawn(&e).1) - 1.;
            assert!(off.abs() < 0.005, "{round} {long} {notch}: {off:+.4} off");
        }
    }
}
