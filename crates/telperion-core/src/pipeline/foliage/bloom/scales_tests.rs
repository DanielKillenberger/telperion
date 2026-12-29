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
        |p: &mut BloomParams| p.persistence = f64::MIN_POSITIVE,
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

/// Twelve petals leave no room for a scale from afar but for its persistence,
/// so a trace of it, or of what makes the scales, is a trace of a scale.
#[test]
fn a_trace_of_a_scale_is_drawn_or_left_out_and_refuses_no_tree() {
    for trace in [f64::MIN_POSITIVE, 1e-300, 1e-60, 1e-12, 2e-9, 1e-6] {
        for row in [
            |p: &mut BloomParams, trace| p.persistence = trace,
            |p: &mut BloomParams, trace| p.petalody = trace,
        ] {
            let mut p = BloomParams {
                petals: 12.,
                ..cone()
            };
            row(&mut p, trace);
            let e = element(&p).unwrap_or_else(|e| panic!("{trace:e}: {e:?}"));
            assert!(e.positions.iter().all(|v| v.is_finite()), "{trace:e}");
        }
    }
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

/// The same with the few petals of a pine's flower and a magnolia's many, and
/// neither is a bare core from afar.
#[test]
fn a_cone_near_by_and_far_off_keeps_the_budget() {
    for petals in [1., 9., 12.] {
        let p = BloomParams {
            petals,
            carpels: 2.,
            ..cone()
        };
        let e = element(&p).unwrap();
        assert!(e.indices.len() / 3 <= 3297, "{}", e.indices.len() / 3);
        let far = |e: &super::Element| {
            let l = e.levels.iter().find(|l| l.deviation < 1.).unwrap();
            l.indices.len() / 3
        };
        let berry = element(&BloomParams { petalody: 0., ..p });
        assert!(
            far(&e) <= far(&berry.unwrap()) + 22,
            "{petals}: {}",
            far(&e)
        );
        for l in &e.levels[super::stalk::RACHIS_LEVELS..] {
            let own = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
            let scale = |i: &&u32| e.hinges[**i as usize][1] != [0.; 3];
            let feet: std::collections::BTreeSet<_> = own
                .iter()
                .filter(scale)
                .map(|&i| e.hinges[i as usize].map(|v| v.map(f32::to_bits)))
                .collect();
            assert!(
                feet.len() >= 10,
                "{petals}: {} at {}",
                feet.len(),
                l.deviation
            );
        }
    }
}

/// The face a closed scale shows swells with its cup, from a thin scale to a
/// pine's thick one, and costs no triangle more.
#[test]
fn a_cupped_scale_is_thick_by_degree() {
    // How far the middle of a scale's face stands out over its end.
    let at = |petal_cup: f64| {
        let p = BloomParams {
            petal_cup,
            ..cone()
        };
        let e = element(&p).unwrap();
        let mut middles = std::collections::BTreeMap::<_, Vec<_>>::new();
        for i in e.indices.iter().map(|&i| i as usize) {
            let [foot, turn] = e.hinges[i];
            if turn != [0.; 3] && e.coords[2 * i + 1] == 0. {
                let v = e.posed(i, 0.);
                let row = (e.coords[2 * i], v.x.hypot(v.z));
                middles.entry(foot.map(f32::to_bits)).or_default().push(row);
            }
        }
        let relief = |rows: &Vec<(f32, f64)>| {
            let end = rows.iter().max_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
            rows.iter().map(|r| r.1).fold(0., f64::max) - end
        };
        let all: f64 = middles.values().map(relief).sum();
        (all / middles.len() as f64, e.indices.len())
    };
    let cups: Vec<_> = (0..=10).map(|k| at(k as f64 * 0.05)).collect();
    for w in cups.windows(2) {
        assert!((0.0..0.0006).contains(&(w[1].0 - w[0].0)), "{cups:?}");
        assert_eq!(w[0].1, w[1].1);
    }
    assert!(cups[10].0 - cups[0].0 > 0.0015, "{cups:?}");
}

/// How many of a picture's squares `triangles` hide with the scales `open`,
/// over eight sides.
fn hides(e: &super::Element, triangles: &[u32], open: f64) -> f64 {
    const N: usize = 160;
    let square = 0.17 / N as f64;
    let mut hidden = 0;
    for k in 0..8 {
        let (sin, cos) = (2.4 * f64::from(k)).sin_cos();
        let up = (f64::from(k) - 3.5) / 4.;
        let level = (1. - up * up).sqrt();
        let eye = Vec3::new(level * cos, up, level * sin);
        let x = eye.cross(Vec3::new(0.3, 0.9, -0.2)).normalized();
        let y = eye.cross(x);
        let mut seen = vec![false; N * N];
        for t in triangles.as_chunks::<3>().0 {
            let p = t.map(|i| {
                let v = e.posed(i as usize, open) - Vec3::Y * 0.022;
                [x, y].map(|a| v.dot(a) / square + 0.5 * N as f64)
            });
            let side = |a: [f64; 2], b: [f64; 2], c: [f64; 2]| {
                (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
            };
            let faces = side(p[0], p[1], p[2]).signum();
            let over = |a: usize| {
                let of = p.map(|p| p[a]);
                let least = of.iter().copied().fold(f64::MAX, f64::min);
                least as usize..of.iter().copied().fold(0., f64::max) as usize + 1
            };
            for (i, j) in over(0).flat_map(|i| over(1).map(move |j| (i, j))) {
                let c = [i as f64 + 0.5, j as f64 + 0.5];
                let within = [[0, 1], [1, 2], [2, 0]].map(|[a, b]| side(p[a], p[b], c) * faces);
                seen[j * N + i] |= within.iter().all(|w| *w >= 0.);
            }
        }
        hidden += seen.iter().filter(|s| **s).count();
    }
    hidden as f64
}

/// A far cone is drawn from eleven of its scales. Shut, half open and open it
/// hides what the whole one does, so it neither shrinks nor swells on the way.
#[test]
fn every_level_of_a_cone_is_as_full() {
    let pine = BloomParams {
        petal_widest: 0.5,
        petal_cup: 0.45,
        open: 88.,
        ..cone()
    };
    let spruce = BloomParams {
        petal_cup: 0.05,
        stamen_length: 0.027,
        stamen_width: 0.027,
        ovary_elongation: 55.,
        open: 62.,
        petal_widest: 0.5,
        ..cone()
    };
    let many = BloomParams {
        petals: 12.,
        ..pine
    };
    for p in [pine, spruce, many] {
        let e = element(&p).unwrap();
        for l in &e.levels[super::stalk::RACHIS_LEVELS..] {
            let own = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
            for open in [0., 0.5, 1.] {
                let share = hides(&e, own, open) / hides(&e, &e.indices, open);
                assert!((share - 1.).abs() < 0.15, "{} {open}: {share}", l.deviation);
            }
        }
    }
}
