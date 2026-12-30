use super::*;
use crate::{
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

/// The share of fruits that move over a millimetre in a quarter of an hour, and the farthest any does, over 300
/// dates from its first flower on.
fn hops(f: &Family, clusters: usize) -> (f64, f64) {
    let p = f.bloom;
    let ask = Request {
        season: Some(p.opens),
        ..Request::drawn()
    };
    let mut tree = build(f, ask).unwrap().skeleton.tree;
    tree.wood_blooms.truncate(clusters);
    assert_eq!(tree.wood_blooms.len(), clusters);
    tree.blooms.clear();
    let at = |t: f64| matrices_opts(&tree, &p, Some((p.opens + t) % 1.), None, &[], true).unwrap();
    let place = |m: &Matrix| Vec3::new(m.0[12].into(), m.0[13].into(), m.0[14].into());
    let size = |m: &Matrix| Vec3::new(m.0[4].into(), m.0[5].into(), m.0[6].into()).length();
    let (mut seen, mut over, mut far) = (0, 0, 0.0_f64);
    for date in 0..300 {
        let t = f64::from(date) / 300.;
        let ((now, state, _), (next, _, _)) = (at(t), at(t + 0.01 / 365.));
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
        ("hawthorn", hawthorn(), 20),
        ("forked cherry", forked_cherry(), 20),
        ("coconut", coconut(), 12),
        ("fan palm", fan_palm(), 4),
    ];
    let mut hop = Vec::new();
    for (name, f, clusters) in &all {
        let (share, far) = hops(f, *clusters);
        println!("{name}: {:.3} % over 1 mm in 15 minutes, farthest {:.1} mm", 100. * share, 1e3 * far);
        if far > 1e-3 {
            hop.push(*name);
        }
    }
    assert!(hop.is_empty(), "fruit hops on {hop:?}");
}
