use super::*;

fn cie_lstar(rgb: [f32; 3]) -> f32 {
    let y = (0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]).max(0.0);
    if y > 0.008_856 {
        116.0 * y.cbrt() - 16.0
    } else {
        903.3 * y
    }
}

fn rgb_hue_turns(rgb: [f32; 3]) -> f32 {
    let [r, g, b] = rgb;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    if d < 1e-6 {
        return 0.0;
    }
    let h = if max == r {
        ((g - b) / d) % 6.0
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h / 6.0).rem_euclid(1.0)
}

#[test]
fn pinned_bounded_and_continuous() {
    let rgb = [0.16, 0.45, 0.08];
    for i in 0..=64 {
        let seed = [i as f32 / 64., ((i * 13) % 65) as f32 / 64.];
        let p = [0.02, 0.08];
        let uv = [0.8, 0.3];
        assert_eq!(expansion(p, 0., seed, 1.), [0.; 2]);
        assert_eq!(expansion(p, 1., seed, 0.), [0.; 2]);
        assert_eq!(flex(seed, 0.).to_bits(), 1f32.to_bits());
        assert_eq!(
            pigment(rgb, uv, seed, 0.3, 0.).map(f32::to_bits),
            rgb.map(f32::to_bits)
        );
        let [x, y] = expansion(p, 1., seed, 1.);
        assert!(x.abs() <= 0.0117 && y.abs() <= 0.0161);
        assert_eq!(expansion(p, 1., seed, 0.5), [x * 0.5, y * 0.5]);
        assert!((0.67..=1.54).contains(&flex(seed, 1.)));
        let sun = pigment(rgb, uv, seed, 1., 1.);
        let shade = pigment(rgb, uv, seed, 0., 1.);
        assert!(sun[0] > shade[0] && sun[1] > shade[1] && sun[2] < shade[2]);
        for (c, half) in pigment(rgb, uv, seed, 1., 0.5).iter().enumerate() {
            assert!((half - (sun[c] + rgb[c]) * 0.5).abs() < 1e-6);
            assert!((0.0..=1.).contains(&sun[c]));
        }
    }
}

#[test]
fn seed_wrap_is_continuous() {
    for i in 1..=12 {
        let n = i as f32;
        assert!((fold(n - 1e-5) - fold(n + 1e-5)).abs() < 0.00001);
    }
}

#[test]
fn per_blade_independence_pose_silhouette_and_determinism_inside_spray() {
    use telperion_core::{mesh, presets::Preset};
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = 42;
    f.canopy.axillary_flush = 1.; // a leaf and three beside it
    f.age = 16.0;
    let drawn = mesh::drawn(&f).expect("beech mesh");
    let elem = &drawn.foliage.element;
    let crate::frame::Sheets { frames, pivots, .. } = crate::frame::sheets(
        &elem.positions,
        &elem.coords,
        &elem.indices,
        &elem.level_indices,
        elem.basal(),
    );
    let mut blades: Vec<([f32; 4], [f32; 4])> = Vec::new();
    for (&fr, &pv) in frames.iter().zip(&pivots) {
        if fr[3] >= 1024.0 || fr[0] * fr[0] + fr[1] * fr[1] + fr[2] * fr[2] <= 1e-12 {
            continue;
        }
        if !blades.iter().any(|(bf, bp)| {
            (bf[0] - fr[0]).abs() < 1e-4
                && (bf[1] - fr[1]).abs() < 1e-4
                && (bf[2] - fr[2]).abs() < 1e-4
                && (bp[1] - pv[1]).abs() < 1e-4
        }) {
            blades.push((fr, pv));
        }
    }
    assert!(blades.len() >= 2, "beech spray must contain >= 2 blades");
    let (fa, pa) = blades[0];
    let (fb, pb) = blades[1];
    let id = 42u32;
    let inst0 = vary_ch(id, 0);
    let inst1 = vary_ch(id, 1);
    let inst2 = vary_ch(id, 2);
    let inst3 = vary_ch(id, 3);
    let inst4 = vary_ch(id, 4);
    let sa = blade_seed(fa, pa, inst0, 0);
    let sb = blade_seed(fb, pb, inst0, 0);
    assert_ne!(sa, sb, "two blades in one spray must have distinct seeds");
    assert_eq!(sa, blade_seed(fa, pa, inst0, 0), "must be deterministic");

    let base_rgb = [
        f.material.leaf_front_red as f32,
        f.material.leaf_front_green as f32,
        f.material.leaf_front_blue as f32,
    ];
    let hue_r = [
        f.material.hue_range_low as f32,
        f.material.hue_range_high as f32,
    ];
    let br_r = [
        f.material.brightness_range_low as f32,
        f.material.brightness_range_high as f32,
    ];
    let ca = leaf_blade_color(
        base_rgb,
        blade_seed(fa, pa, inst3, 3),
        hue_r,
        br_r,
        pa[3],
        [0.0, 0.0],
        f.material.leaf_chroma_variation as f32,
        0.0,
    );
    let cb = leaf_blade_color(
        base_rgb,
        blade_seed(fb, pb, inst3, 3),
        hue_r,
        br_r,
        pb[3],
        [0.0, 0.0],
        f.material.leaf_chroma_variation as f32,
        0.0,
    );
    assert_ne!(ca, cb, "two blades in one spray must have distinct colors");

    let applied = f.applied();
    let pose = crate::inputs::leaf_pose_params(
        applied.canopy.scatter,
        applied.element.connector_length,
        applied.element.length,
    );
    let qa = leaf_blade_pose(
        fa,
        blade_seed(fa, pa, inst1, 1),
        blade_seed(fa, pa, inst2, 2),
        0.7,
        f.material.thickness as f32,
        f.material.leaf_form_variation as f32,
        pose[0],
        pose[1],
        [0.0, 1.0, 0.0],
        1.0,
    );
    let qb = leaf_blade_pose(
        fb,
        blade_seed(fb, pb, inst1, 1),
        blade_seed(fb, pb, inst2, 2),
        0.7,
        f.material.thickness as f32,
        f.material.leaf_form_variation as f32,
        pose[0],
        pose[1],
        [0.0, 1.0, 0.0],
        1.0,
    );
    let na = leaf_qrot(qa, [0.0, 0.0, 1.0]);
    let nb = leaf_qrot(qb, [0.0, 0.0, 1.0]);
    let angle_deg = dot3(na, nb).clamp(-1.0, 1.0).acos().to_degrees();
    assert!(
        angle_deg > 3.0,
        "blades inside a spray must diverge in pose angle, got {angle_deg:.2} deg"
    );
    assert_eq!(leaf_qrot(qa, [0.0, 0.0, 0.0]), [0.0, 0.0, 0.0]);

    // Mirrored spray with local +X pointing world-up must still droop along -spray_up
    // (negative X after chirality reflection), never upward.
    let horiz_frame = [0.0, 0.09, 0.0, 0.01];
    let q_mir = leaf_blade_pose(
        horiz_frame,
        [0.5, 0.5],
        [0.5, 0.5],
        0.0,
        0.35,
        0.8,
        0.0,
        0.6,
        [1.0, 0.0, 0.0],
        -1.0,
    );
    let tip_pre = leaf_qrot(q_mir, [0.0, 0.09, 0.0]);
    let tip_final = [-tip_pre[0], tip_pre[1], tip_pre[2]];
    assert!(
        tip_final[0] < -0.005,
        "mirrored blade must droop toward -spray_up (-X), got tip_final={tip_final:?}"
    );

    let wa = leaf_sdf_warp_coord([0.5, 0.25], blade_seed(fa, pa, inst4, 4), 0.7);
    let wb = leaf_sdf_warp_coord([0.5, 0.25], blade_seed(fb, pb, inst4, 4), 0.7);
    assert_ne!(wa, wb);
    for w in [wa, wb] {
        assert!((0.0..=1.0).contains(&w[0]) && (-1.0..=1.0).contains(&w[1]));
    }
    for i in 0..500u32 {
        let se = vary_ch(i, 4);
        let cut = leaf_edge_cut([0.5, 0.75], 0.65, se, 0.8, 0.6);
        assert!(
            cut <= 0.65 && cut >= 0.0,
            "edge cut must be strictly subtractive"
        );
    }

    let mut xs = Vec::with_capacity(2000);
    let mut ys = Vec::with_capacity(2000);
    for i in 0..2000u32 {
        xs.push(blade_seed(fa, pa, vary_ch(i, 0), 0)[0] as f64);
        ys.push(blade_seed(fa, pa, vary_ch(i, 3), 3)[0] as f64);
    }
    let mx = xs.iter().sum::<f64>() / xs.len() as f64;
    let my = ys.iter().sum::<f64>() / ys.len() as f64;
    let cov: f64 = xs.iter().zip(&ys).map(|(x, y)| (x - mx) * (y - my)).sum();
    let vx: f64 = xs.iter().map(|x| (x - mx).powi(2)).sum();
    let vy: f64 = ys.iter().map(|y| (y - my).powi(2)).sum();
    let corr = (cov / (vx * vy).sqrt()).abs();
    assert!(
        corr < 0.08,
        "channels must be decorrelated, got |r|={corr:.4}"
    );
}

#[test]
fn multi_scale_color_spread_and_surface_variation() {
    use telperion_core::{mesh, presets::Preset};
    let mut f = Preset::EuropeanBeech.parameters();
    f.skeleton.seed = 42;
    f.canopy.axillary_flush = 1.; // a leaf and three beside it
    f.age = 24.0;
    let (drawn, hierarchy) = mesh::rigged(&f).expect("mature beech crown");
    let elem = &drawn.foliage.element;
    let crate::frame::Sheets { frames, pivots, .. } = crate::frame::sheets(
        &elem.positions,
        &elem.coords,
        &elem.indices,
        &elem.level_indices,
        elem.basal(),
    );
    let mut blades: Vec<([f32; 4], [f32; 4])> = Vec::new();
    for (&fr, &pv) in frames.iter().zip(&pivots) {
        if fr[3] >= 1024.0 || fr[0] * fr[0] + fr[1] * fr[1] + fr[2] * fr[2] <= 1e-12 {
            continue;
        }
        if !blades.iter().any(|(bf, bp)| {
            (bf[0] - fr[0]).abs() < 1e-4
                && (bf[1] - fr[1]).abs() < 1e-4
                && (bf[2] - fr[2]).abs() < 1e-4
                && (bp[1] - pv[1]).abs() < 1e-4
        }) {
            blades.push((fr, pv));
        }
    }
    blades.sort_by(|a, b| a.1[3].total_cmp(&b.1[3]));
    assert!(blades.len() >= 2, "beech spray must contain >= 2 blades");
    let inst = &drawn.foliage.instances;
    assert!(inst.len() > 200, "mature crown must have > 200 sprays");

    let base_rgb = [
        f.material.leaf_front_red as f32,
        f.material.leaf_front_green as f32,
        f.material.leaf_front_blue as f32,
    ];
    let hue_r = [
        f.material.hue_range_low as f32,
        f.material.hue_range_high as f32,
    ];
    let br_r = [
        f.material.brightness_range_low as f32,
        f.material.brightness_range_high as f32,
    ];
    let var_span = (hue_r[1] - hue_r[0]).abs() + (br_r[1] - br_r[0]).abs();
    let chroma = f.material.leaf_chroma_variation as f32;
    let step = (inst.len() / 600).max(1);
    let mut lstars = Vec::with_capacity(2400);
    let mut hues = Vec::with_capacity(2400);
    let mut basal_l = 0.0f64;
    let mut distal_l = 0.0f64;
    let mut n_end = 0usize;
    let has_sky = inst.sky_visibility.len() == inst.len();
    let has_limbs = hierarchy.foliage_limbs.len() == inst.len();
    assert!(
        has_sky && has_limbs,
        "mature rigged crown must provide sky_visibility and foliage_limbs"
    );
    for id in (0..inst.len()).step_by(step) {
        let m = inst.matrix(id);
        let pos = [m[12], m[13], m[14]];
        let limb = hierarchy.foliage_limbs[id];
        let sky = f32::from(inst.sky_visibility[id]) / 255.0;
        let cohort = leaf_cohort_shift(limb, has_limbs, pos, var_span, chroma);
        let ch3 = vary_ch(id as u32, 3);
        let ch4 = vary_ch(id as u32, 4);
        for (bi, &(frame, pivot)) in blades.iter().enumerate() {
            let s_col = blade_seed(frame, pivot, ch3, 3);
            let s_edge = blade_seed(frame, pivot, ch4, 4);
            let s_flush = leaf_flush_seed(s_col, s_edge);
            let flushed = pigment(base_rgb, [0.5, 0.0], s_flush, sky, chroma);
            let col = leaf_blade_color(flushed, s_col, hue_r, br_r, pivot[3], cohort, chroma, 0.0);
            let l = cie_lstar(col);
            lstars.push(l as f64);
            hues.push(rgb_hue_turns(col) as f64);
            if bi == 0 {
                basal_l += l as f64;
                n_end += 1;
            } else if bi + 1 == blades.len() {
                distal_l += l as f64;
            }
        }
    }
    let n = lstars.len() as f64;
    let mean_l = lstars.iter().sum::<f64>() / n;
    let std_l = (lstars.iter().map(|v| (v - mean_l).powi(2)).sum::<f64>() / n).sqrt();
    let mean_h = hues.iter().sum::<f64>() / n;
    let std_h = (hues.iter().map(|v| (v - mean_h).powi(2)).sum::<f64>() / n).sqrt();
    assert!(
        std_l > 3.5 && std_l < 16.0,
        "L* std dev {std_l:.2} must exceed ~2 L* flat baseline without harsh blow-out"
    );
    assert!(
        std_h > 0.004 && std_h < 0.06,
        "hue std dev {std_h:.4} turns must give organic spread without rainbow noise"
    );
    assert!(
        distal_l / n_end as f64 > basal_l / n_end as f64 + 0.5,
        "younger distal spray blades must average brighter/fresher than older basal blades"
    );

    let sun_s = leaf_surface_variation(0.55, 1.0, [0.5, 0.5], 0.65);
    let shade_s = leaf_surface_variation(0.55, 0.0, [0.5, 0.5], 0.65);
    assert!(
        sun_s[0] < shade_s[0],
        "sun leaves must be glossier than shade leaves"
    );
    assert!(
        sun_s[1] < shade_s[1],
        "shade leaves must be more translucent than sun leaves"
    );
    assert!(canopy_normal_weight(0.82, 0.0) < 0.15);
    assert!((canopy_normal_weight(0.82, 1.0) - 0.82).abs() < 1e-6);
}
