use super::*;
use crate::{
    over_seeds::over_seeds,
    pipeline::{build, Request},
    presets::{by_identity, Family},
};

/// A cluster of `florets` on stalks `pedicel` long and thick, that leave an axis `rachis` long.
fn bears(preset: &str, set: fn(&mut BloomParams)) -> Family {
    let mut f = by_identity(preset).unwrap();
    f.bloom.fruit_set = 1.;
    set(&mut f.bloom);
    f
}

fn hawthorn() -> Family {
    let mut f = bears("yoshino-cherry", |b| {
        (b.florets, b.rachis, b.droop) = (30., 0.012, -1.);
        (b.pedicel, b.pedicel_width, b.pedicel_variation) = (0.03, 0.00024, 0.5);
        (b.spread, b.spread_variation) = (65., 1.);
        (b.lasts, b.stagger) = (0.1, 0.5);
        (b.petal_length, b.ovary_expansion) = (0.007, 0.7);
        (b.fruit_ripening, b.fruit_hang) = (0.4, 0.3);
    });
    f.age = 12.;
    f
}

fn forked_cherry() -> Family {
    let mut f = bears("yoshino-cherry", |b| {
        (b.florets, b.rachis, b.droop) = (30., 0., -0.3);
        (b.pedicel, b.pedicel_width, b.pedicel_variation) = (0.046, 0.0008, 0.4);
        (b.spread, b.spread_variation, b.stalk_branching) = (68., 1., 0.85);
        (b.lasts, b.stagger) = (0.06, 0.3);
        (b.petal_length, b.ovary_expansion) = (0.0048, 0.8);
        (b.fruit_ripening, b.fruit_hang) = (0.2, 0.08);
    });
    f.age = 12.;
    f
}

/// Of `.flow/evidence/a-palm-flowers-and-fruits-among-its-fronds/palms.json`.
fn coconut() -> Family {
    let mut f = bears("date-palm", |b| {
        (b.flowering, b.axillary_share, b.axil_delay) = (1., 1., 0.3);
        (b.florets, b.rachis, b.peduncle, b.droop) = (16., 1.2, 0.4, 0.3);
        (b.pedicel, b.pedicel_width, b.pedicel_variation) = (0.16, 0.008, 0.5);
        (b.spread, b.petals, b.season_advance) = (70., 3., 0.15);
        (b.opens, b.lasts, b.stagger) = (0., 1., 1.);
        (b.petal_length, b.ovary_expansion, b.axial_expansion) = (0.014, 7., 1.15);
        (b.fruit_ripening, b.fruit_hang, b.fruit_set) = (0.8, 0.2, 0.6);
    });
    f.age = 40.;
    f
}

/// Of the same file, with 120 of its 420 flowers.
fn fan_palm() -> Family {
    let mut f = bears("date-palm", |b| {
        (b.flowering, b.axillary_share, b.axil_delay) = (1., 1., 0.15);
        (b.florets, b.rachis, b.peduncle, b.droop) = (120., 2.9, 0.3, 0.55);
        (b.pedicel, b.pedicel_width, b.pedicel_variation) = (0.8, 0.0035, 0.6);
        (b.spread, b.stalk_branching, b.petals) = (45., 0.9, 3.);
        (b.opens, b.lasts, b.stagger) = (0.42, 0.12, 0.7);
        (b.petal_length, b.ovary_expansion, b.axial_expansion) = (0.003, 2., 1.25);
        (b.fruit_ripening, b.fruit_hang, b.fruit_set) = (0.35, 0.4, 0.8);
    });
    f.age = 30.;
    f
}

/// Heavy fruit on a limp axis at the end of each shoot, which hangs past the shoot itself as it ripens.
fn terminal() -> Family {
    let mut f = bears("yoshino-cherry", |b| {
        (b.axillary_share, b.florets, b.rachis, b.droop) = (0., 12., 0.06, 0.);
        (b.pedicel, b.pedicel_width, b.pedicel_variation) = (0.03, 0.0008, 0.4);
        (b.spread, b.spread_variation) = (70., 1.);
        (b.lasts, b.stagger) = (0.06, 0.3);
        (b.petal_length, b.ovary_expansion) = (0.012, 0.6);
        (b.fruit_ripening, b.fruit_hang) = (0.3, 0.1);
    });
    f.age = 12.;
    f
}

/// What `clusters` of its clusters bear, those at the shoots' ends or those along the wood, as long after its first
/// flower as asked.
fn borne(f: &Family, clusters: usize, ends: bool) -> impl Fn(f64) -> (Vec<Matrix>, Vec<[u8; 6]>) {
    let p = f.bloom;
    let tree = if ends {
        let mut tree = tests::stem(clusters as u32, 1.);
        tree.nodes.iter_mut().for_each(|n| n.radius = 0.0006);
        tree
    } else {
        let ask = Request {
            season: Some(p.opens),
            ..Request::drawn()
        };
        let mut tree = build(f, ask).unwrap().skeleton.tree;
        tree.wood_blooms.truncate(clusters);
        assert_eq!(tree.wood_blooms.len(), clusters);
        tree.blooms.clear();
        tree
    };
    let clusters = Clusters::of(&tree, &p, None, &[]).unwrap();
    move |t| {
        let now = now(&p, Some((p.opens + t) % 1.));
        let laid = clusters.lay(now, Pose::Flower).unwrap();
        (laid.matrices, laid.data)
    }
}

/// The share of fruits that move over a millimetre in a quarter of an hour, and the farthest any does, over 300
/// dates from its first flower on.
fn hops(f: &Family, clusters: usize, ends: bool) -> (f64, f64) {
    let at = borne(f, clusters, ends);
    let place = |m: &Matrix| Vec3::new(m.0[12].into(), m.0[13].into(), m.0[14].into());
    let size = |m: &Matrix| Vec3::new(m.0[4].into(), m.0[5].into(), m.0[6].into()).length();
    let (mut seen, mut over, mut far) = (0, 0, 0.0_f64);
    for date in 0..300 {
        let t = f64::from(date) / 300.;
        let ((now, state), (next, _)) = (at(t), at(t + 0.01 / 365.));
        assert_eq!(now.len(), next.len());
        for ((a, s), b) in now.iter().zip(&state).zip(&next) {
            if a.1 || size(a) * f64::from(s[1]) < 0.4 * 255. {
                continue;
            }
            let step = place(a).distance(place(b));
            seen += 1;
            over += u32::from(step > 1e-3);
            far = far.max(step);
        }
    }
    assert!(seen > 1000, "{seen} fruits");
    (f64::from(over) / f64::from(seen), far)
}

/// A fruit goes to its place by degree: no day finds it somewhere else at once.
#[test]
fn a_fruit_never_hops() {
    let all = [
        ("hawthorn", hawthorn(), 20, false),
        ("forked cherry", forked_cherry(), 20, false),
        ("coconut", coconut(), 12, false),
        ("fan palm", fan_palm(), 4, false),
        ("shoot's end", terminal(), 40, true),
    ];
    let mut hop = Vec::new();
    for (name, f, clusters, ends) in &all {
        let (share, far) = hops(f, *clusters, *ends);
        println!(
            "{name}: {:.3} % over 1 mm in 15 minutes, farthest {:.1} mm",
            100. * share,
            1e3 * far
        );
        if far > 1e-3 {
            hop.push(*name);
        }
    }
    assert!(hop.is_empty(), "fruit hops on {hop:?}");
}

/// How deep the fruits of one cluster reach into each other, as a share of
/// their two radii: the deepest of 300 dates, and the share of pairs over 5 %.
fn overlaps(f: &Family, clusters: usize) -> (f64, f64) {
    let (p, at) = (f.bloom, borne(f, clusters, false));
    let largest = p.petal_length * p.ovary_expansion;
    let (mut deepest, mut over, mut pairs) = (f64::NEG_INFINITY, 0, 0);
    for date in 0..300 {
        let (now, state) = at(f64::from(date) / 300.);
        let drawn: Vec<_> = now.iter().zip(&state).collect();
        for cluster in drawn.split(|(m, _)| m.1) {
            let fruits: Vec<_> = (cluster.iter())
                .map(|(m, s)| {
                    let [along, base] = [4, 12]
                        .map(|k| Vec3::new(m.0[k].into(), m.0[k + 1].into(), m.0[k + 2].into()));
                    let share = largest * f64::from(s[1]) / 255.;
                    (
                        base + along * (share * p.half_length()),
                        along.length() * share,
                    )
                })
                .filter(|(_, radius)| *radius > 0.1 * largest)
                .collect();
            for (i, a) in fruits.iter().enumerate() {
                for b in &fruits[i + 1..] {
                    let deep = 1. - a.0.distance(b.0) / (a.1 + b.1);
                    deepest = deepest.max(deep);
                    over += u32::from(deep > 0.05);
                    pairs += 1;
                }
            }
        }
    }
    assert!(pairs > 1000, "{pairs} pairs");
    (deepest, f64::from(over) / f64::from(pairs))
}

/// Heavy fruits lie beside each other on every day of their growth, not only
/// when they are full grown. How deep the deepest pair of a coconut lies is
/// chance: 11 of 24 trees missed the bar when each crown was turned about its
/// stem by the year (30 Dec 2026), and 8 since. Chance alone turns it red less
/// than one time in a hundred.
#[test]
fn a_fruit_swells_beside_the_others() {
    let deepest = |name: &str, f: &Family, clusters: usize| {
        let (deepest, over) = overlaps(f, clusters);
        assert!(over < 0.009, "{name}: {over} over 5 %");
        deepest
    };
    assert!(deepest("hawthorn", &hawthorn(), 20) < 0.14);
    let coconut = |seed| {
        let mut f = coconut();
        f.skeleton.seed = seed;
        deepest("coconut", &f, 12)
    };
    over_seeds("the deepest coconuts", 24, 0.14, coconut).holds(7, 0.54);
}
