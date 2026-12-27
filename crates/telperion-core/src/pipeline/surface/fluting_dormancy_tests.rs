//! Dormancy, retirement, and contract tests for `organic-cambial-fluting`.
use super::{fluting, SurfaceParams};
use crate::{
    mesh,
    presets::{Family, Preset},
};

fn fnv_mesh(f: &Family) -> u64 {
    let m = mesh::drawn(f).unwrap();
    let mut h = 14695981039346656037_u64;
    let mut take = |b: &[u8]| {
        for &x in b {
            h = (h ^ u64::from(x)).wrapping_mul(1099511628211);
        }
    };
    for p in &m.curve.points {
        for v in [
            p.centre.x,
            p.centre.y,
            p.centre.z,
            p.radius,
            p.along,
            p.normal.x,
            p.normal.y,
            p.normal.z,
            p.binormal.x,
            p.binormal.y,
            p.binormal.z,
        ] {
            take(&v.to_le_bytes());
        }
    }
    for c in &m.curve.clusters {
        for v in [c.reach, c.largest_radius, c.smallest_radius] {
            take(&v.to_le_bytes());
        }
        for e in c.errors {
            take(&e.to_le_bytes());
        }
    }
    for leaf in &m.foliage.instances.leaves {
        for w in leaf {
            take(&w.to_le_bytes());
        }
    }
    h
}

/// R1: Retired periodic fluting rows are refused by name with helpful replacement messages.
#[cfg(feature = "json")]
#[test]
fn retired_fluting_rows_are_refused_by_name() {
    use crate::params;
    use serde_json::json;

    let base = Preset::Ordinary.parameters();
    for (key, expect_replacement) in [
        ("lobes", "/surface/cambialFluting"),
        ("lobeDepth", "/surface/cambialFluting"),
        ("twistRate", "/surface/spiralGrain"),
    ] {
        let mut wire = params::metadata(&base);
        wire["surface"][key] = json!(1.0);
        let err = params::parse(&wire)
            .expect_err(&format!("/surface/{key} must be refused by params::parse"))
            .to_string();
        assert!(
            err.contains(&format!("/surface/{key}")) && err.contains(expect_replacement),
            "/surface/{key} parse refusal lacked replacement: {err}"
        );

        let over = json!({ "surface": { key: 1.0 } });
        let err_ov = params::overlay(&base, &over)
            .expect_err(&format!(
                "/surface/{key} must be refused by params::overlay"
            ))
            .to_string();
        assert!(
            err_ov.contains(&format!("/surface/{key}")) && err_ov.contains(expect_replacement),
            "/surface/{key} overlay refusal lacked replacement: {err_ov}"
        );
    }
}

/// Pin the ten non-fluted presets after the root collar turn correction. Check
/// the emitted wood against dormant bark-furrow relief.
#[test]
fn all_ten_non_fluted_presets_match_their_dormant_baselines() {
    // Carried-spray foliage placements updated by
    // `organic-per-blade-leaf-orientation-shape-and-color-variation` (centered
    // roll arc and wired `/canopy/scatter` + `/canopy/sizeVariation`); wood
    // curves and `DatePalm` remain bit-identical across all ten presets.
    // Some moved again when a limb came to be drawn in one piece past a dead tip.
    // The two conifers and the four of two-leaf shoots moved again, placements
    // alone, when their leaves were centred on the length their species sets.
    // All ten moved when a shoot came to follow the exact course of its pull,
    // and all but the palm when leaves came to be renewed by share and again
    // when the trunk lost its hidden rules.
    let expected: [(Preset, u64); 10] = [
        (Preset::Ordinary, 0x40044e6b276924cf),
        (Preset::OregonWhiteOak, 0xb29290753435d59f),
        // The mesh digest includes the fitted shootlet seats.
        (Preset::NorwaySpruce, 0x9d00c723c61143f0),
        // Photorealistic deep-furrow bark calibration: scots-pine matureFurrowStrength = 0.85.
        // Its shoots hold a needle more or less since the needle stays open at two columns,
        // and each needle draws its place whatever the length of its shoot.
        // The pine's and the willow's own bark moves them once more: its furrows are cut
        // into the wood (#437).
        (Preset::ScotsPine, 0x2b43e78b6909c3b3),
        (Preset::JapaneseMaple, 0x86c19a6969a30446),
        (Preset::EuropeanBeech, 0xb27ffd9936148be6),
        (Preset::SilverBirch, 0x7eba78b348adca3d),
        (Preset::WeepingWillow, 0xa162a1547a0e734b),
        // rosette-collar-sweep: the lower stem no longer folds over itself.
        // every-point-of-the-tree-space-builds: the years pressed into the soil
        // keep a tenth of a millimetre each.
        (Preset::DatePalm, 0x7e6cf51c5e5a5395),
        // Spring foliage and blossom placement contribute to the mesh digest.
        (Preset::YoshinoCherry, 0x9adb395ff40cb03c),
    ];
    crate::pins::hold(expected.map(|(preset, was)| {
        let mut f = preset.parameters();
        if preset == Preset::WeepingWillow {
            assert_eq!(f.surface.cambial_fluting, 0.32);
            f.surface.cambial_fluting = 0.;
        }
        assert_eq!(f.surface.cambial_fluting, 0.0, "{preset:?} cambial_fluting");
        assert_eq!(f.surface.spiral_grain, 0.0, "{preset:?} spiral_grain");
        f.age = 20.0;
        (format!("{preset:?}"), was, fnv_mesh(&f))
    }));

    // Verify full CPU wood surface (`mesh::build`) builds cleanly with exact dormant
    // ring sides (`20`) and preserves internal material furrow relief on furrowed bark.
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 15.0;
    let built = mesh::build(&oak).unwrap();
    let wood = built.wood.as_ref().expect("mesh::build emits CPU wood");
    assert!(!wood.chunks.is_empty());
    assert!(wood
        .chunks
        .iter()
        .all(|c| !c.positions.is_empty() && !c.normals.is_empty()));
    assert!(
        built.curve.furrow_depth > 0.04,
        "oak retains material furrow"
    );
    assert_eq!(
        oak.surface.grown_segments(),
        fluting::GROWN_MIN_SIDES as usize
    );

    let active = SurfaceParams {
        cambial_fluting: 0.6,
        ..SurfaceParams::default()
    };
    assert_eq!(active.grown_segments(), fluting::CAMBIAL_MIN_SIDES as usize);
}

/// R2 + S3/C4: Moving `cambialFluting` from 0.0 to a tiny positive value on a furrowed
/// preset blends continuously out of material furrow relief with zero sudden jump.
#[test]
fn cambial_fluting_blends_continuously_from_material_furrows_at_zero() {
    let basis = super::fluting_tests::specimen(7);
    let furrow_depth = 0.0684; // Weeping Willow mature bark furrow
    for &r in &[0.04, 0.09, 0.16, 0.35] {
        for k in 0..16 {
            let theta = std::f64::consts::TAU * k as f64 / 16.0;
            let (p0, dth0, ds0) = fluting::eval_profile(
                0.0,
                0.0,
                furrow_depth,
                &basis,
                18.0,
                r,
                3.0,
                -0.02,
                theta,
                false,
            );
            let (p1, dth1, ds1) = fluting::eval_profile(
                1e-4,
                0.0,
                furrow_depth,
                &basis,
                18.0,
                r,
                3.0,
                -0.02,
                theta,
                false,
            );
            assert!(
                (p1 - p0).abs() < 2e-4,
                "profile jump at r={r} theta={theta}: p0={p0} vs p1={p1}"
            );
            assert!(
                (dth1 - dth0).abs() < 2e-3,
                "dth jump at r={r} theta={theta}: dth0={dth0} vs dth1={dth1}"
            );
            // Outside the furrow fade band (`r >= FURROW_R_HI`), `dfw_dr == 0` so
            // `ds` is also continuous right at 0 -> 0+; inside the fade band, active
            // blends include the exact `dfw_dr * slope` term (tested below via FD)
            // while `cambial_fluting == 0` preserves bit-identical legacy normals.
            if r >= fluting::FURROW_R_HI {
                assert!(
                    (ds1 - ds0).abs() < 2e-3,
                    "ds jump at r={r} theta={theta}: ds0={ds0} vs ds1={ds1}"
                );
            }
        }
    }

    // Verify `foliage::plan::seating_with_furrow` reflects material furrow depth.
    let spruce = Preset::NorwaySpruce.parameters();
    let seat_zero =
        crate::pipeline::foliage::plan::seating_with_furrow(&spruce.surface, 0.0, spruce.canopy);
    let seat_furrow = crate::pipeline::foliage::plan::seating_with_furrow(
        &spruce.surface,
        0.01296,
        spruce.canopy,
    );
    if spruce.canopy.surface_contact > 0.0 {
        assert!(
            seat_furrow > seat_zero,
            "surface-contact seating must include derived furrow depth ({seat_furrow} > {seat_zero})"
        );
    }

    // C8: `Expansion::stations()` uses the expansion's real `SurfaceExtra` (grown
    // ring sides, material furrow depth, and specimen seed), matching `Expansion::wood()`.
    let mut sp = Preset::NorwaySpruce.parameters();
    sp.age = 15.0;
    let exp = crate::pipeline::executor::grow(&sp)
        .unwrap()
        .expansion()
        .unwrap();
    if let Some(stations) = exp.stations().unwrap() {
        assert_eq!(
            stations.ring_size as usize,
            sp.surface.grown_segments(),
            "spruce stations ring_size must match grown_segments()"
        );
    }
    let mut fluted_sp = sp.clone();
    fluted_sp.surface.cambial_fluting = 0.6;
    let fexp = crate::pipeline::executor::grow(&fluted_sp)
        .unwrap()
        .expansion()
        .unwrap();
    if let Some(stations) = fexp.stations().unwrap() {
        assert_eq!(
            stations.ring_size as usize,
            fluting::CAMBIAL_MIN_SIDES as usize,
            "fluted stations ring_size must match CAMBIAL_MIN_SIDES"
        );
    }

    // S10/C10/I8: Active blend with nonzero material furrow relief matches finite differences
    // across the furrow fade transition (`0.028..0.115 m`).
    let (eps, height, along) = (1e-6, 18.0, 3.0);
    for &(r, slope, furrow) in &[(0.05, -0.02, 0.0684), (0.0715, -0.02, 0.05184)] {
        for k in 0..8 {
            let theta = std::f64::consts::TAU * k as f64 / 8.0;
            let eval = |rr: f64, s: f64, th: f64| {
                fluting::eval_profile(0.5, 0.0, furrow, &basis, height, rr, s, slope, th, false)
            };
            let (p0, dth, ds) = eval(r, along, theta);
            let fd_th =
                (eval(r, along, theta + eps).0 - eval(r, along, theta - eps).0) / (2.0 * eps);
            let fd_s = (eval(r + slope * eps, along + eps, theta).0
                - eval(r - slope * eps, along - eps, theta).0)
                / (2.0 * eps);
            assert!((dth - fd_th).abs() < 1e-5, "blend dth={dth} vs fd={fd_th}");
            assert!(
                (ds - fd_s).abs() < 1e-5,
                "blend r={r} theta={theta}: ds={ds} vs fd={fd_s} (p0={p0})"
            );
        }
    }
}
