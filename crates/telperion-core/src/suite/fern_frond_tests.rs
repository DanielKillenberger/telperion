//! ferns-are-tree-ferns-without-a-trunk: the laws a fern's frond grows by.
//! The longest leaflet follows from a young tip's rise and an old tip's
//! loss, and every frond has its own vigour.
use telperion_core::{
    foliage::{self, CanopyParams},
    math::Vec3,
    pipeline::{self, executor, FieldRequest, Request},
    presets::{Family, Preset},
};

/// The date palm's crown as a male fern's: twelve living fronds of divided
/// leaflets on a stem of a few centimetres, `variation` between them.
pub(super) fn fern(seed: u32, variation: f64) -> Family {
    let mut f = Preset::DatePalm.parameters();
    (f.skeleton.seed, f.age) = (seed, 3.0);
    (f.element.length, f.element.width) = (0.135, 0.033);
    f.element.connector_length = 0.001;
    let c = &mut f.canopy;
    (c.rosette_fronds, c.skirt_fronds, c.acanthophylls) = (12.0, 3.0, 0.0);
    (c.rachis_length, c.leaflet_count, c.rosette_depth) = (0.8, 60.0, 0.015);
    (c.leaflet_taper, c.leaflet_establishment) = (0.42, 0.16);
    (c.leaflet_decline, c.leaflet_join) = (0.95, 0.25);
    (c.pinna_continuation, c.frond_variation) = (1.0, variation);
    (c.frond_establishment, c.rosette_pitch) = (0.0, 20.0);
    f
}

/// Every frond's axis, newest first: how long it is, foot to tip, and the
/// cosine of how far it leans out where it starts.
fn axes(f: &Family) -> Vec<(f64, f64)> {
    let grown = pipeline::build(f, Request::default()).unwrap();
    let blade = foliage::blade(&executor::element(f.element).unwrap());
    let all = foliage::rachises(&grown.skeleton.tree, &f.canopy, blade);
    let shape = |p: &[Vec3]| {
        let run = p.windows(2).map(|w| w[0].distance(w[1])).sum();
        (run, (p[1] - p[0]).normalized().dot(Vec3::Y))
    };
    all.iter().map(|a| shape(&a.points)).collect()
}

/// A frond's leaflets as shares of its longest, base to tip.
fn leaflets(p: CanopyParams) -> Vec<f64> {
    let count = p.leaflet_count as usize;
    let all = foliage::leaflets(Vec3::ZERO, Vec3::X, (p, None), count, None);
    let sizes: Vec<f64> = all.map(|l| l.share.unwrap_or(1.0)).collect();
    let most = sizes.iter().fold(0.0, |a: f64, b| a.max(*b));
    sizes.iter().map(|s| s / most).collect()
}

/// The paper check on the leaflets themselves: a male fern's longest pair is the 5th
/// or 6th and its lowest 8 of 13.25 cm, a Dicksonia's longest stands near
/// the middle over a base of 10 of 35 cm, and a date palm's top leaflets
/// keep 34 of the middle ones' 57 cm.
#[test]
fn one_law_sizes_the_leaflets_of_a_fern_a_tree_fern_and_a_palm() {
    let grown = |taper: f64, rise: f64, loss: f64| {
        let mut c = fern(1, 0.0).canopy;
        (c.leaflet_taper, c.leaflet_establishment, c.leaflet_decline) = (taper, rise, loss);
        let all = leaflets(c);
        let longest = all.iter().position(|s| *s == 1.0).unwrap() / 2 + 1;
        (all[0], longest, all[30], all[58])
    };
    let (base, longest, _, tip) = grown(0.42, 0.16, 0.95);
    assert!((base - 8.0 / 13.25).abs() < 0.03, "male fern base {base}");
    assert!((5..=6).contains(&longest), "male fern pair {longest}");
    assert!(tip < 0.15, "male fern tip {tip}");
    let (base, longest, _, _) = grown(0.78, 0.5, 0.95);
    assert!((base - 10.0 / 35.0).abs() < 0.03, "Dicksonia base {base}");
    assert!((13..=17).contains(&longest), "Dicksonia pair {longest}");
    let (_, _, middle, top) = grown(0.0, 1.0, 0.54);
    assert!(
        (top / middle - 33.93 / 56.84).abs() < 0.05,
        "{top} of {middle}"
    );
}

/// One vigour a frond: at zero all are the crown's mean; above it a longer
/// frond also stands steeper, the crown keeps its count, and a frond that is
/// the same organ on another day keeps its own.
#[test]
fn each_frond_has_its_own_vigour() {
    let _turn = crate::one_tree::turn();
    let (mean, own) = (axes(&fern(1, 0.0)), axes(&fern(1, 0.3)));
    assert_eq!(mean.len(), own.len());
    let vigour: Vec<f64> = mean.iter().zip(&own).map(|(m, o)| o.0 / m.0).collect();
    let (low, high) = vigour
        .iter()
        .fold((f64::MAX, 0.0), |(l, h): (f64, f64), v| {
            (l.min(*v), h.max(*v))
        });
    assert!(low >= 0.699 && high <= 1.301, "{low} to {high}");
    assert!(high - low > 0.25, "{low} to {high}");
    for ((m, o), v) in mean.iter().zip(&own).zip(&vigour).take(10) {
        assert!((o.1 - m.1) * (v - 1.0) >= -1e-9, "{v}: {} to {}", m.1, o.1);
    }
    let other = axes(&fern(2, 0.3));
    assert!(own
        .iter()
        .zip(&other)
        .any(|(a, b)| (a.0 - b.0).abs() > 0.05));
}

/// A weak frond of a crown that already hangs leans down at most: it never
/// turns past straight down and up again.
#[test]
fn a_weak_hanging_frond_does_not_turn_upward() {
    let _turn = crate::one_tree::turn();
    let hanging = |variation: f64| {
        let mut f = fern(1, variation);
        (f.canopy.rosette_pitch, f.canopy.rosette_pitch_spread) = (150.0, 0.0);
        axes(&f)
    };
    let mut weak = 0;
    for (m, o) in hanging(0.0).iter().zip(&hanging(0.9)).take(10) {
        if o.0 < m.0 {
            assert!(o.1 <= m.1 + 1e-9, "{} to {}", m.1, o.1);
            weak += 1;
        }
    }
    assert!(weak > 2);
}

/// The leaf plan bounds every leaflet the placement draws, however far the
/// fronds differ.
#[test]
fn the_plan_holds_every_leaflet_of_the_strongest_frond() {
    let _turn = crate::one_tree::turn();
    let request = Request {
        leaves: true,
        field: Some(FieldRequest {
            n: 12,
            limb_order: None,
        }),
        ..Request::default()
    };
    let wound = super::fern_habit_tests::habit(3, 1.5, 4.0);
    let mut rolled = wound.clone();
    rolled.canopy.frond_unrolling = 0.5;
    for f in [fern(3, 0.0), fern(3, 0.9), wound, rolled] {
        let variation = f.canopy.frond_variation;
        let o = pipeline::build(&f, request).unwrap().outputs;
        let (plan, leaves) = (o.plan.unwrap(), o.leaves.unwrap().instances);
        assert_eq!(plan.total as usize, leaves.leaves.len());
        let (mut lo, mut hi) = (Vec3::new(1e9, 1e9, 1e9), Vec3::new(-1e9, -1e9, -1e9));
        for d in &plan.descriptors {
            let out = plan.reach(d) + d.side.length();
            for e in d.endpoints {
                lo = Vec3::new(
                    lo.x.min(e.x - out),
                    lo.y.min(e.y - out),
                    lo.z.min(e.z - out),
                );
                hi = Vec3::new(
                    hi.x.max(e.x + out),
                    hi.y.max(e.y + out),
                    hi.z.max(e.z + out),
                );
            }
        }
        for m in leaves.matrices() {
            let at = [m[12], m[13], m[14]].map(f64::from);
            let inside = (lo.x..=hi.x).contains(&at[0])
                && (lo.y..=hi.y).contains(&at[1])
                && (lo.z..=hi.z).contains(&at[2]);
            assert!(inside, "{variation}: {at:?} outside {lo:?} to {hi:?}");
        }
    }
}

/// An axis that tires lays its last leaflets as close as they are small:
/// the space to the next one over a leaflet's size hardly moves from the
/// middle to the tip, the stalk keeps its length, and an axis that does not
/// tire stands them evenly to the bit.
#[test]
fn a_tired_stalk_lays_its_small_leaflets_close() {
    let stood = |decline: f64, rachis: f64| -> Vec<(f64, f64)> {
        let mut c = fern(1, 0.0).canopy;
        (c.leaflet_taper, c.leaflet_fan_spread, c.rachis_arch) = (0.0, 0.0, 0.0);
        (c.leaflet_decline, c.rachis_decline) = (decline, rachis);
        let high = Vec3::new(0.0, 9.0, 0.0);
        let on = foliage::leaflets(high, Vec3::X, (c, Some(0.001.into())), 60, None);
        on.map(|l| (l.at.x / c.rachis_length, l.share.unwrap_or(1.0)))
            .collect()
    };
    let even = stood(0.9, 0.0);
    assert!((0..60).all(|k| (even[k].0 - (k + 1) as f64 / 60.0).abs() < 1e-12));
    let same = stood(0.0, 1.0);
    assert!((0..60).all(|k| same[k].0 == even[k].0));
    let tired = stood(0.9, 1.0);
    assert!((tired[59].0 - 1.0).abs() < 1e-12);
    let close = |all: &[(f64, f64)], k: usize| (all[k + 2].0 - all[k].0) / all[k + 1].1;
    let (first, last) = (close(&tired, 4), close(&tired, 54));
    assert!(
        (last / first - 1.0).abs() < 0.25,
        "{first} at the base, {last}"
    );
    assert!(close(&even, 54) > 3.0 * close(&even, 4));
}

/// The unrolling acts by degree from nothing. The newest whole frond emerged
/// a place ago, so a crown that unrolls faster than it makes a frond shows
/// none rolled, and one a little slower only begins to.
#[test]
fn unrolling_approaches_zero_continuously_on_a_full_crown() {
    let _turn = crate::one_tree::turn();
    let with = |unrolling: f64| {
        let mut f = fern(1, 0.0);
        f.canopy.frond_unrolling = unrolling;
        axes(&f)
    };
    let open = with(0.0);
    assert_eq!(open, with(1e-9));
    assert_eq!(open, with(1.0 / 12.0));
    let began = with(1.0 / 12.0 + 1e-6);
    for (a, b) in open.iter().zip(&began) {
        assert!((a.0 - b.0).abs() < 1e-3, "{} to {}", a.0, b.0);
    }
    assert!(with(0.4)[0].0 < 0.7 * open[0].0);
}
