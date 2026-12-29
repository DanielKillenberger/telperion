use super::{element, fruit, petal, scales, BloomParams, Vec3};

/// A cone of 64 scales, 5 cm long.
pub(super) fn cone() -> BloomParams {
    BloomParams {
        petals: 1.,
        petal_length: 0.002,
        petal_width: 0.002,
        stamens: 64.,
        stamen_length: 0.02,
        stamen_width: 0.015,
        petalody: 1.,
        open: 70.,
        fruit_set: 1.,
        ovary_expansion: 1.,
        ovary_elongation: 23.,
        fruit_ripening: 0.6,
        fruit_hang: 0.4,
        lasts: 0.05,
        stagger: 0.,
        axis_growth: 1.,
        persistence: 1.,
        ..Default::default()
    }
}

/// The tips of the scales the finest level draws, `open`.
fn tips(p: &BloomParams, open: f64) -> Vec<Vec3> {
    let e = element(p).unwrap();
    let mut tips = std::collections::BTreeMap::new();
    for &i in &e.indices {
        let i = i as usize;
        let Some(&[foot, turn]) = e.hinges.get(i) else {
            continue;
        };
        if turn == [0.; 3] {
            continue;
        }
        let tip = tips
            .entry((foot.map(f32::to_bits), turn.map(f32::to_bits)))
            .or_insert((0., Vec3::ZERO));
        if e.coords[2 * i] > tip.0 {
            *tip = (e.coords[2 * i], e.posed(i, open));
        }
    }
    tips.into_values().map(|(_, at)| at).collect()
}

fn wide(tips: &[Vec3]) -> f64 {
    tips.iter().map(|v| v.x.hypot(v.z)).fold(0., f64::max)
}

#[test]
fn a_cone_has_every_scale_and_opens_by_degree() {
    let p = cone();
    assert_eq!(tips(&p, 1.).len(), 64);
    let widths: Vec<_> = (0..=20).map(|k| wide(&tips(&p, k as f64 / 20.))).collect();
    assert!(widths.windows(2).all(|w| w[1] >= w[0]), "{widths:?}");
    assert!(widths[20] > 1.35 * widths[0], "{widths:?}");
    // Closed or open it is widest below its middle, and as long as its fruit.
    let closed = tips(&p, 0.);
    let most = closed.iter().map(|v| v.y).fold(0., f64::max);
    let widest = closed
        .iter()
        .max_by(|a, b| a.x.hypot(a.z).total_cmp(&b.x.hypot(b.z)))
        .unwrap();
    assert!(widest.y < 0.6 * most && most > 0.045, "{widest:?} {most}");
}

#[test]
fn scales_grow_out_of_a_flower_whose_petals_all_fall() {
    let none = BloomParams {
        axis_growth: 0.,
        persistence: 0.,
        ..cone()
    };
    let flower = element(&none).unwrap();
    assert!(flower.hinges.is_empty());
    for row in [
        |p: &mut BloomParams| p.axis_growth = 1e-6,
        |p: &mut BloomParams| p.persistence = 1e-6,
    ] {
        let mut p = none;
        row(&mut p);
        let e = element(&p).unwrap();
        // A scale draws other corners of the sheet every petal is laid from.
        let laid = 65 * petal::sheet(&super::blade(&p), 0.).positions.len();
        for (a, b) in e.positions[..laid].iter().zip(&flower.positions) {
            assert!((*a - *b).length() < 1e-6);
        }
    }
    // Without a fruit there is nothing to stand along or to stay with.
    let barren = BloomParams {
        fruit_set: 0.,
        ..none
    };
    let staying = BloomParams {
        fruit_set: 0.,
        ..cone()
    };
    assert_eq!(element(&barren).unwrap(), element(&staying).unwrap());
}

/// Scales fall with the petals, with the fruit or in between, and neither
/// their size nor their lean jumps in a cone's year or between two rows.
#[test]
fn a_cone_lives_by_degree() {
    let at = |persistence: f64, now: f64| {
        let p = BloomParams {
            persistence,
            ..cone()
        };
        let fruit = fruit::develop(&p, (7, 0.), (p.opens + now, None), 1.);
        let petals = super::season(&p, p.opens + now, 0., None);
        (scales::state(&p, petals, &fruit), fruit)
    };
    let (step, hair) = (1. / 4000., 1e-6);
    for share in 0..=20 {
        let share = share as f64 / 20.;
        for k in 0..3999 {
            let now = k as f64 * step;
            let ([size, open], fruit) = at(share, now);
            let ([size1, open1], _) = at(share, now + step);
            assert!((size1 - size).abs() < 0.035 && (open1 - open).abs() < 0.01);
            let ([near, _], _) = at((share - hair).abs(), now);
            assert!((near - size).abs() < 1e-3);
            if share == 1. {
                assert!(
                    (size - fruit.scale).abs() < 1e-12,
                    "a cone's scales grow with it"
                );
                assert!(open == 0. || fruit.ripe == 1., "and open once it is ripe");
            }
        }
    }
}

#[test]
fn a_cone_near_by_and_far_off_keeps_the_budget() {
    let e = element(&BloomParams {
        petals: 12.,
        carpels: 2.,
        ..cone()
    })
    .unwrap();
    assert!(e.indices.len() / 3 <= 3297, "{}", e.indices.len() / 3);
    let far = |e: &super::Element| {
        let l = e.levels.iter().find(|l| l.deviation < 1.).unwrap();
        l.indices.len() / 3
    };
    let berry = element(&BloomParams {
        petalody: 0.,
        ..cone()
    });
    assert!(far(&element(&cone()).unwrap()) <= far(&berry.unwrap()) + 22);
}
