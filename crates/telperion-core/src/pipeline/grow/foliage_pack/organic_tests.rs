use super::*;
use crate::{mesh, presets::Preset};

/// Signed roll azimuth (radians) of a spray's face normal (`z_ax`) around its
/// bearing axis (`y_ax`) relative to world-up projected perpendicular to `y_ax`.
fn spray_roll_rad(m: [f32; 16]) -> Option<f64> {
    let x = Vec3::new(m[0].into(), m[1].into(), m[2].into());
    let y = Vec3::new(m[4].into(), m[5].into(), m[6].into());
    let z = Vec3::new(m[8].into(), m[9].into(), m[10].into());
    let yl = y.length();
    let zl = z.length();
    if yl < 1e-6 || zl < 1e-6 {
        return None;
    }
    let y_n = y / yl;
    let z_n = z / zl;
    // World up in Telperion Y-up is (0, 1, 0). Skip nearly vertical twigs where
    // azimuth around up is ill-conditioned.
    if y_n.y.abs() > 0.92 {
        return None;
    }
    // Match foliage_pack's flank/up_perp basis in Y-up:
    // flank = normalize(up x y_n), up_perp = normalize(y_n x flank).
    // Note in foliage_pack Z-up: flank = Z x d_tw, up_perp = d_tw x flank,
    // x_ref = d_tw x up -> when up = up_perp, x_ref = -flank, z_base = x_base x y_ax = +up_perp.
    let flank = Vec3::Y.cross(y_n).normalized();
    let up_perp = y_n.cross(flank).normalized();
    let _ = x;
    Some(z_n.dot(flank).atan2(z_n.dot(up_perp)))
}

fn spray_scale(m: [f32; 16]) -> f64 {
    Vec3::new(m[4].into(), m[5].into(), m[6].into()).length()
}

fn circular_mean_deg(angles: &[f64]) -> f64 {
    let (mut s, mut c) = (0.0, 0.0);
    for &a in angles {
        s += a.sin();
        c += a.cos();
    }
    s.atan2(c).to_degrees()
}

fn circular_std_deg(angles: &[f64]) -> f64 {
    let n = angles.len() as f64;
    if n < 2.0 {
        return 0.0;
    }
    let s = angles.iter().map(|a| a.sin()).sum::<f64>() / n;
    let c = angles.iter().map(|a| a.cos()).sum::<f64>() / n;
    let r = s.hypot(c).clamp(1e-9, 1.0);
    (-2.0 * r.ln()).sqrt().to_degrees()
}

fn std_dev(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    if n < 2.0 {
        return 0.0;
    }
    let mean = values.iter().sum::<f64>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
    var.sqrt()
}

#[test]
fn carried_sprays_roll_arc_is_centered_and_single_leaf_has_roll_spread() {
    for (name, preset) in [
        ("european-beech", Preset::EuropeanBeech),
        ("oregon-white-oak", Preset::OregonWhiteOak),
    ] {
        let mut f = preset.parameters();
        f.skeleton.seed = 42;
        f.age = 20.0;
        let drawn = mesh::drawn(&f).expect("drawn");
        let n = drawn.foliage.instances.len();
        assert!(n > 100, "{name}: expected > 100 sprays, got {n}");
        let rolls: Vec<f64> = (0..n)
            .filter_map(|i| spray_roll_rad(drawn.foliage.instances.matrix(i)))
            .collect();
        assert!(rolls.len() > 50, "{name}: too few non-vertical sprays");
        let mean_deg = circular_mean_deg(&rolls);
        assert!(
            mean_deg.abs() < 15.0,
            "{name}: mean roll azimuth {mean_deg:.1} deg is skewed off-center (expected within +-15 deg)"
        );
    }

    // Force a k = 1 single-leaf carried crown by making the blade large enough
    // that target_area / base_area <= 1.4.
    let mut single = Preset::EuropeanBeech.parameters();
    single.skeleton.seed = 42;
    single.age = 16.0;
    single.element.length = 0.14;
    single.element.width = 0.10;
    let drawn = mesh::drawn(&single).expect("single-leaf drawn");
    let rolls: Vec<f64> = (0..drawn.foliage.instances.len())
        .filter_map(|i| spray_roll_rad(drawn.foliage.instances.matrix(i)))
        .collect();
    assert!(rolls.len() > 50);
    let spread_deg = circular_std_deg(&rolls);
    assert!(
        spread_deg > 10.0,
        "k=1 single-leaf crown roll spread {spread_deg:.2} deg is locked flat (expected > 10 deg)"
    );
}

#[test]
fn carried_sprays_respond_to_scatter_and_size_variation() {
    let build = |scatter: f64, size_var: f64| {
        let mut f = Preset::EuropeanBeech.parameters();
        f.skeleton.seed = 42;
        f.age = 18.0;
        f.canopy.scatter = scatter;
        f.canopy.size_variation = size_var;
        mesh::drawn(&f).expect("drawn")
    };

    let calm = build(0.0, 0.0);
    let scattered = build(85.0, 0.0);
    let rolls_calm: Vec<f64> = (0..calm.foliage.instances.len())
        .filter_map(|i| spray_roll_rad(calm.foliage.instances.matrix(i)))
        .collect();
    let rolls_scat: Vec<f64> = (0..scattered.foliage.instances.len())
        .filter_map(|i| spray_roll_rad(scattered.foliage.instances.matrix(i)))
        .collect();
    let disp_calm = circular_std_deg(&rolls_calm);
    let disp_scat = circular_std_deg(&rolls_scat);
    assert!(
        disp_scat > disp_calm + 8.0,
        "/canopy/scatter had no measurable effect: calm={disp_calm:.2} deg, scattered={disp_scat:.2} deg"
    );

    let uniform = build(40.0, 0.0);
    let varied = build(40.0, 0.45);
    let high_85 = build(40.0, 0.85);
    let high_90 = build(40.0, 0.90);
    let cv = |inst: &Instances| {
        let scales: Vec<f64> = (0..inst.len())
            .map(|i| spray_scale(inst.matrix(i)))
            .collect();
        let mean = scales.iter().sum::<f64>() / scales.len() as f64;
        std_dev(&scales) / mean
    };
    let cv_u = cv(&uniform.foliage.instances);
    let cv_v = cv(&varied.foliage.instances);
    let cv_85 = cv(&high_85.foliage.instances);
    let cv_90 = cv(&high_90.foliage.instances);
    assert!(
        cv_v > cv_u + 0.08,
        "/canopy/sizeVariation had no measurable effect: cv(0)={cv_u:.4}, cv(0.45)={cv_v:.4}"
    );
    assert!(
        cv_90 > cv_85 + 0.01,
        "/canopy/sizeVariation upper validated bound 0.90 must exceed 0.85: cv(0.85)={cv_85:.4}, cv(0.90)={cv_90:.4}"
    );
}
