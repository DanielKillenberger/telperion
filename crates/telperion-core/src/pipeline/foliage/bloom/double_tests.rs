use super::{element, BloomParams, Element};

fn flower(petals: f64, stamens: f64, petalody: f64) -> BloomParams {
    BloomParams {
        petals,
        stamens,
        petalody,
        stamen_length: 0.006,
        ..Default::default()
    }
}

/// The triangles of every level that draws the flower.
fn costs(e: &Element) -> Vec<usize> {
    let florets = e.levels.iter().filter(|l| l.deviation < 1.);
    florets.map(|l| l.indices.len() / 3).collect()
}

#[test]
fn stamens_become_petals_one_after_another() {
    let far = |share: f64| {
        let e = element(&flower(5., 20., share)).unwrap();
        let area: f64 = (e.indices.as_chunks::<3>().0.iter())
            .map(|t| {
                let [a, b, c] = t.map(|i| e.positions[i as usize]);
                (b - a).cross(c - a).length()
            })
            .sum();
        area
    };
    let steps: Vec<f64> = (0..=40).map(|k| far(k as f64 / 40.)).collect();
    assert!(steps.windows(2).all(|w| w[1] > w[0]), "{steps:?}");
    // No petal comes at once: none adds more than its share of the whole.
    let most = steps.windows(2).map(|w| w[1] - w[0]).fold(0., f64::max);
    assert!(most < 0.08 * (steps[40] - steps[0]), "{most} {steps:?}");
    assert!(
        steps[40] > 2. * steps[0],
        "a double flower is full of petals"
    );
    let whole = element(&flower(5., 0., 1.)).unwrap();
    assert_eq!(whole, element(&flower(5., 0., 0.)).unwrap());
}

#[test]
fn the_inner_rings_are_smaller_and_more_upright() {
    let e = element(&flower(5., 15., 1.)).unwrap();
    // Every petal is one sheet of 73 corners, the first ring's first.
    let tip = |ring: usize| e.positions[73 * 5 * ring + 72 - 4];
    let long = |ring| tip(ring).length();
    let upright = |ring| tip(ring).y / long(ring);
    for ring in 0..3 {
        assert!(long(ring + 1) < long(ring) && upright(ring + 1) > upright(ring));
    }
    assert!(long(3) > 0.006, "and none is shorter than a stamen");
}

/// The fullest double flower costs half again as much as the fullest single
/// one near by, and no more than it far off.
#[test]
fn a_double_flower_is_as_cheap_far_off_as_a_single_one() {
    for corolla_fusion in [0., 0.4] {
        let at = |petalody| BloomParams {
            corolla_fusion,
            fruit_set: 1.,
            ..flower(12., 64., petalody)
        };
        let single = costs(&element(&at(0.)).unwrap());
        for petalody in [0.3, 1.] {
            let double = costs(&element(&at(petalody)).unwrap());
            assert!(2 * double.last().unwrap() <= 3 * single.last().unwrap());
            let far = |k: usize| double[k] <= single[k];
            assert!(
                far(0) && (far(1) || corolla_fusion > 0.),
                "{double:?} beside {single:?}"
            );
        }
    }
}
