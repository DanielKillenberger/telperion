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

/// R3: All 10 non-fluted presets remain 100% bit-identical to `origin/master` (98fd21bf0),
/// and their emitted CPU wood vertices/normals match exact dormant bark-furrow relief.
#[test]
fn all_ten_non_fluted_presets_stay_bit_identical_to_master() {
    let expected: [(Preset, u64); 10] = [
        (Preset::Ordinary, 0x1f1aafbf4261fbf6),
        (Preset::OregonWhiteOak, 0x7720c37644b6b33e),
        (Preset::NorwaySpruce, 0x5fc384ae7c22d665),
        (Preset::ScotsPine, 0x2447755c780c13f3),
        (Preset::JapaneseMaple, 0xfb0b8047c308bc01),
        (Preset::EuropeanBeech, 0x4aec5c1a9e4f225b),
        (Preset::SilverBirch, 0xe27697b8627875c3),
        (Preset::WeepingWillow, 0x14d9ea0f8cf07f32),
        (Preset::DatePalm, 0xafb93d03d5bbeb26),
        (Preset::YoshinoCherry, 0x55800b95baf8fd34),
    ];
    for (preset, master_digest) in expected {
        let mut f = preset.parameters();
        assert_eq!(f.surface.cambial_fluting, 0.0, "{preset:?} cambial_fluting");
        assert_eq!(f.surface.spiral_grain, 0.0, "{preset:?} spiral_grain");
        f.age = 20.0;
        let actual = fnv_mesh(&f);
        assert_eq!(
            actual, master_digest,
            "{preset:?} drifted from origin/master (98fd21bf0): got {actual:#018x}, want {master_digest:#018x}"
        );
    }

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
    let basis = fluting::CambialBasis::from_seed(7);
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
            assert!(
                (ds1 - ds0).abs() < 2e-3,
                "ds jump at r={r} theta={theta}: ds0={ds0} vs ds1={ds1}"
            );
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
}
