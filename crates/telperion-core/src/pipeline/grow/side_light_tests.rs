//! One-sided sky light (`directional-light-phototropism`).
use super::light::{sky_directions, CELL};
use super::propose::{plan_proposals, CandPlan};
use super::rng::V3;
use super::sinks::{light_pull, SinkCandidate, SinkKind};
use super::traits::ModelConstants;
use super::{GrowthSession, Occluder, Solid};
use crate::presets::Preset;

/// An opaque slab eight metres up, over the root and everything to one side
/// (-X for `side` -1). Within 0.75 m of the root and up to 3 m it shuts the
/// same six sky rays (the zenith, both rays at 60 degrees across the slab's
/// edge and the three that lean under it) and leaves the three that lean out.
fn slab(side: f64) -> crate::ExternalCanopy {
    let crown = crate::CrownSummary {
        center: [side * 28., 0., 8.],
        radius: 30.,
        half_height: 1.,
        leaf_area: 1e7,
        extinction_k: 0.5,
    };
    crate::ExternalCanopy::from_world([0.; 3], 0., [0.; 3], 0., crown)
}

fn sapling(preset: Preset, phototropism: Option<f64>) -> GrowthSession {
    let mut traits = crate::controls::family(preset).traits.to_traits();
    if let Some(value) = phototropism {
        traits.phototropism = value;
    }
    GrowthSession::begin(traits, ModelConstants::default(), 1001)
}

/// The tip of the stem: the live first-order shoot furthest along it.
fn leader(tree: &GrowthSession) -> V3 {
    tree.arena()
        .segs
        .iter()
        .filter(|s| s.alive() && s.order == 0)
        .max_by(|a, b| a.path_len.total_cmp(&b.path_len))
        .map_or([0.; 3], |s| s.tip_v3())
}

#[test]
fn side_light_names_the_open_side_where_the_gradient_is_flat() {
    let sky = sky_directions();
    let open: f64 = sky
        .iter()
        .filter(|(ray, _)| ray[0] > 0.4)
        .map(|r| r.1)
        .sum();
    for side in [-1., 1.] {
        let mut tree = sapling(Preset::EuropeanBeech, None);
        tree.set_external_canopies(vec![slab(side)]);
        tree.grow_to(1);
        let light = tree.last_light();
        // Above the seedling's own leaves three of nine rays arrive, the same
        // three a cell to either side: the gradient is interpolation rounding.
        for p in [[0., 0., 1.5], [0.2, -0.2, 2.5], [-0.25, 0.25, 2.]] {
            assert!((light.sample(p) - open).abs() < 1e-6, "{p:?}");
            assert!(light.gradient(p).iter().all(|g| g.abs() < 1e-12), "{p:?}");
            let lean = light.side_light(p);
            assert!((lean[0] + side).abs() < 1e-9 && lean[1].abs() < 1e-9);
        }
    }
}

#[test]
fn side_light_is_exactly_zero_under_an_open_sky() {
    let mut alone = sapling(Preset::EuropeanBeech, None);
    // A low crown ten metres off that none of the sapling's sky rays cross.
    let mut beside = sapling(Preset::EuropeanBeech, None);
    let far = crate::CrownSummary {
        center: [10., 0., 1.],
        radius: 0.5,
        half_height: 0.5,
        leaf_area: 5.,
        extinction_k: 0.5,
    };
    beside.set_external_canopies(vec![crate::ExternalCanopy::from_world(
        [0.; 3], 0., [0.; 3], 0., far,
    )]);
    for tree in [&mut alone, &mut beside] {
        tree.grow_to(5);
        for p in [[0., 0., 0.3], [0.4, -0.3, 1.], [-1., 2., 6.]] {
            assert_eq!(tree.last_light().side_light(p), [0.; 2], "{p:?}");
        }
    }
}

#[test]
fn side_lit_saplings_lean_to_the_open_side_from_the_first_years() {
    // The palm has no boughs for the canopy gap to move, so before this
    // signal its stem stood within 3 mm of the open-sky one through year 5.
    for (preset, lean_m) in [
        (Preset::EuropeanBeech, [0.03, 0.05, 0.08]),
        (Preset::DatePalm, [0.003, 0.01, 0.015]),
    ] {
        let mut open = sapling(preset, None);
        let mut lit = sapling(preset, None);
        let mut mirrored = sapling(preset, None);
        // The same shade on a stem that does not seek light.
        let mut blind = sapling(preset, Some(0.));
        lit.set_external_canopies(vec![slab(-1.)]);
        mirrored.set_external_canopies(vec![slab(1.)]);
        blind.set_external_canopies(vec![slab(-1.)]);
        for (age, least) in (3..=5).zip(lean_m) {
            for tree in [&mut open, &mut lit, &mut mirrored, &mut blind] {
                tree.grow_to(age);
            }
            let x = [&open, &lit, &mirrored, &blind].map(|t| leader(t)[0]);
            eprintln!(
                "{preset:?} {age}: open {:+.4} lit {:+.4} mirrored {:+.4} blind {:+.4} m",
                x[0], x[1], x[2], x[3]
            );
            assert!(
                x[1] - x[0] > least && x[1] - x[3] > least,
                "{preset:?} {age}"
            );
            assert!(x[0] - x[2] > least, "{preset:?} {age}");
        }
    }
}

#[test]
fn a_stem_that_does_not_seek_light_ignores_its_side() {
    let mc = ModelConstants::default();
    let pull = |phototropism: f64, grad_light: V3| {
        let tree = sapling(Preset::EuropeanBeech, Some(phototropism));
        let cand = SinkCandidate {
            kind: SinkKind::Apex,
            seg_idx: 0,
            weight: 1.,
            c_est: 1.,
            ref_share: 1.,
            l_cap: 1.,
            g_val: 1.,
            room: 0,
            relay: 0.,
            u_draw: 0.,
            grad_light,
            pa_new: 0.,
            share: 1.,
        };
        let mut plan = Vec::new();
        plan_proposals(
            &mut plan,
            &tree.arena().segs,
            &[cand],
            1,
            tree.traits(),
            &mc,
        );
        match plan[0] {
            CandPlan::Apex { pull, .. } => pull,
            _ => unreachable!(),
        }
    };
    let side = [1. / (2. * CELL), 0., 0.];
    assert_eq!(pull(0., side), pull(0., [0.; 3]));
    assert!(pull(0.3, side)[0] > pull(0.3, [0.; 3])[0] + 0.2);
}

#[test]
fn no_shoot_of_a_tree_that_does_not_seek_light_reads_its_side() {
    let mut tree = sapling(Preset::EuropeanBeech, None);
    tree.set_external_canopies(vec![slab(-1.)]);
    tree.grow_to(1);
    let light = tree.last_light();
    let tip = [0.2, -0.2, 2.5];
    assert!(light.side_light(tip)[0] > 0.99);
    let mut blind = tree.traits().clone();
    blind.phototropism = 0.;
    // What master summed: the gradient, the crown's room and the gap.
    let (gl, gc, gap) = (
        light.gradient(tip),
        light.crowding_avoidance(tip),
        light.canopy_gap(tip),
    );
    let reach = 1.2 * blind.branch_activity();
    let before = [
        gl[0] + 0.30 * gc[0] + reach * gap[0],
        gl[1] + 0.30 * gc[1] + reach * gap[1],
        gl[2] + 0.30 * gc[2],
    ];
    for order in [0, 1, 4] {
        assert_eq!(blind.phototropic_share(order), 0.);
        assert_eq!(light_pull(light, &blind, order, tip), before, "{order}");
        let seeking = light_pull(light, tree.traits(), order, tip);
        assert!(seeking[0] > before[0] + 0.5, "order {order}: {seeking:?}");
    }
    // A stem turns on phototropism alone; a branch keeps a turn without it.
    assert_eq!(tree.traits().phototropic_share(0), 1.);
    let branch = tree.traits().phototropic_share(1);
    assert!(branch > 0.5 && branch < 1., "{branch}");
}

/// The owner's alcove: an opaque wall whose face stands 1.5 m behind the
/// tree and an opaque roof 4.5 to 5.5 m up that reaches 1.5 m in front of it.
fn alcove() -> Vec<Occluder> {
    let opaque = |centre, half| Occluder {
        solid: Solid::cuboid([0.; 3], 0., centre, half, 0.),
        attenuation: f64::INFINITY,
    };
    vec![
        opaque([-2., 4., 0.], [0.5, 4., 20.]),
        opaque([0., 5., 0.], [1.5, 0.5, 20.]),
    ]
}

#[test]
fn a_beech_in_a_solid_alcove_leans_out_from_its_first_years() {
    let mut open = sapling(Preset::EuropeanBeech, None);
    let mut lit = sapling(Preset::EuropeanBeech, None);
    let mut blind = sapling(Preset::EuropeanBeech, Some(0.));
    lit.set_occluders(alcove());
    blind.set_occluders(alcove());
    for (age, least) in (3..=5).zip([0.03, 0.05, 0.08]) {
        for tree in [&mut open, &mut lit, &mut blind] {
            tree.grow_to(age);
        }
        let x = [&open, &lit, &blind].map(|t| leader(t)[0]);
        eprintln!(
            "alcove {age}: open {:+.4} lit {:+.4} blind {:+.4} m, crown {:+.4}",
            x[0],
            x[1],
            x[2],
            lit.crown_summary().center[0]
        );
        assert!(x[1] - x[0] > least && x[1] - x[2] > least, "{age}");
    }
    // Solids shut the same six rays the slab does.
    let side = lit.last_light().side_light(leader(&lit));
    assert!((side[0] - 1.).abs() < 1e-9 && side[1].abs() < 1e-9);
}

#[test]
fn side_lit_growth_repeats_bit_for_bit() {
    let grown = || {
        let mut tree = sapling(Preset::EuropeanBeech, None);
        tree.set_external_canopies(vec![slab(-1.)]);
        tree.grow_to(6);
        let bits: Vec<_> = tree
            .arena()
            .segs
            .iter()
            .flat_map(|s| [s.base, s.tip, s.heading, s.side])
            .flat_map(|v| v.map(f32::to_bits))
            .collect();
        (bits, tree.crown_summary())
    };
    let (a, b) = (grown(), grown());
    assert!(a.0.len() > 100);
    assert_eq!(a, b);
}

/// The eight shipped presets' open-sky trees at their own ages, and the
/// sapling under the slab year by year.
#[test]
#[ignore = "probe: prints the open-sky presets and the side-lit saplings"]
fn side_light_probe() {
    eprintln!(
        "preset age: height m, crown radius m, leaf area m2, light nodes, \
         phototropism, a branch's phototropic share"
    );
    for preset in [
        Preset::Ordinary,
        Preset::OregonWhiteOak,
        Preset::NorwaySpruce,
        Preset::EuropeanBeech,
        Preset::SilverBirch,
        Preset::DatePalm,
        Preset::Telperion,
        Preset::Laurelin,
    ] {
        let age = preset.parameters().age as u32;
        let mut tree = sapling(preset, None);
        tree.grow_to(age);
        let crown = tree.crown_summary();
        let height = tree.arena().segs.iter().filter(|s| s.alive());
        let height = height.map(|s| s.tip[2]).fold(0f32, f32::max);
        eprintln!(
            "{preset:?} {age}: {height:.3} {:.3} {:.2} {} {:.2} {:.2}",
            crown.radius,
            crown.leaf_area,
            tree.last_light().node_count,
            tree.traits().phototropism,
            tree.traits().phototropic_share(1)
        );
    }
    for preset in [
        Preset::EuropeanBeech,
        Preset::OregonWhiteOak,
        Preset::SilverBirch,
        Preset::NorwaySpruce,
        Preset::DatePalm,
        Preset::Ordinary,
    ] {
        let mut open = sapling(preset, None);
        let mut lit = sapling(preset, None);
        lit.set_external_canopies(vec![slab(-1.)]);
        eprintln!("{preset:?}: age | open h x cx | side-lit h x cx");
        for age in 1..=8 {
            open.grow_to(age);
            lit.grow_to(age);
            let (a, b) = (leader(&open), leader(&lit));
            eprintln!(
                "{age} | {:.3} {:+.4} {:+.4} | {:.3} {:+.4} {:+.4}",
                a[2],
                a[0],
                open.crown_summary().center[0],
                b[2],
                b[0],
                lit.crown_summary().center[0],
            );
        }
    }
}

/// Twenty-five years beside eight neighbours, three metres off, against
/// the same years alone.
#[test]
#[ignore = "probe: times growth beside eight neighbours"]
fn side_light_speed() {
    let mut peer = sapling(Preset::Ordinary, None);
    peer.grow_to(25);
    let crown = peer.crown_summary();
    let ring: Vec<_> = (0..8)
        .map(|i| {
            let a = f64::from(i) * std::f64::consts::FRAC_PI_4;
            let at = [3. * a.cos(), 0., 3. * a.sin()];
            crate::ExternalCanopy::from_world([0.; 3], 0., at, a, crown)
        })
        .collect();
    let mut ms = [Vec::new(), Vec::new()];
    for round in 0..10 {
        for mode in [round % 2, 1 - round % 2] {
            let mut tree = sapling(Preset::Ordinary, None);
            if mode == 1 {
                tree.set_external_canopies(ring.clone());
            }
            let start = std::time::Instant::now();
            tree.grow_to(25);
            ms[mode].push(start.elapsed().as_secs_f64() * 1e3);
            std::hint::black_box(tree.crown_summary());
        }
    }
    for (name, mut samples) in ["alone", "eight neighbours"].into_iter().zip(ms) {
        samples.sort_by(f64::total_cmp);
        eprintln!(
            "{name}: median {:.1} ms, {:.1} to {:.1} ms over 25 years",
            samples[5], samples[0], samples[9]
        );
    }
}

/// A shoot below the lowest leaf stands in the crown's shade, not in the open:
/// the light under a crown goes on down to the ground.
#[test]
fn the_crowns_shade_reaches_the_ground() {
    let crown: Vec<_> = (-6..=6)
        .flat_map(|x| (-6..=6).map(move |y| ([f64::from(x) * 0.5, f64::from(y) * 0.5, 4.], 1.)))
        .collect();
    let light = super::light::LightField::build(&crown, 0.5);
    for z in [0.1, 1., 2., 3.] {
        let low = light.sample([0., 0., z]);
        assert!(low < 0.5, "{z} m: {low}");
    }
}
