#[test]
fn exfoliation_filters_age_and_keeps_lift_on_the_older_side() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
fn tissue(azimuth:f32, along:f32, radius:f32, pixel:f32, lift:f32) -> PeelResponse {
    let arc = radius * vec2f(cos(azimuth),sin(azimuth));
    return peel_response(arc, along, radius, 0.0, vec2f(pixel), vec3f(0.0),
        vec4f(1,0,0,1), vec4f(0,1,0,1), vec4f(0,0,1,0), vec4f(0.05,3,lift,0.02));
}
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let z = f32(id.x)*0.021;
    let a = tissue(0.0,z,0.23,0.0001,1.0);
    let b = tissue(6.2831853,z,0.23,0.0001,1.0);
    let flat = tissue(0.0,z,0.23,0.0001,0.0);
    let far = tissue(0.0,z,0.23,0.5,1.0);
    let fine = tissue(0.0,z,0.006,0.0001,1.0);
    result[id.x] = vec4f(a.fresh, length(a.slope), a.shadow, distance(a.pigment,b.pigment));
    result[id.x+512u] = vec4f(far.fresh, length(far.slope)+far.shadow,
        length(flat.slope)+flat.shadow, fine.amount);
}
"#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = super::compute_probe(&gpu, source, 8, 1024);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let (near, far) = rows.split_at(512);
    assert!(far.iter().all(|v| *v == [0.5, 0., 0., 0.]));
    assert!(near.iter().any(|v| v[1] > 0.65));
    assert!(near.iter().any(|v| v[2] > 0.55));
    for &[fresh, slope, shadow, seam] in near {
        assert!((0.0..=1.0).contains(&fresh) && seam < 0.002);
        assert_eq!(slope * shadow, 0.);
    }
    for quarter in 0..4 {
        assert!(near.iter().any(|v| (4. * v[0]).floor() == quarter as f32));
    }
}

/// What a tree saved with `exfoliation` drew: that share of the strips gave
/// way, to a colour the curl alone had aged. Its shedding is now the product.
#[test]
fn paper_takes_the_strips_place_before_it_has_aged_and_few_flakes_stay_rough() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
fn far(curl:f32, shed:f32) -> vec4f {
    let t = peel_response(vec2f(0.25,0), 0.68, 0.25, 0.0, vec2f(0.5), vec3f(0.0),
        vec4f(vec3f(1.0),curl), vec4f(vec3f(1.0),shed), vec4f(vec3f(1.0),0), vec4f(0.05,3,1,0.02));
    return vec4f(t.pigment.r, t.fresh, t.amount, t.replaced);
}
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id:vec3u) {
    let share = f32(id.x % 8u + 1u) / 8.0;
    let curl = f32(id.x / 8u + 1u) / 8.0;
    result[id.x] = far(curl, share * curl);
    result[id.x + 64u] = far(0.0, share);
}
"#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = super::compute_probe(&gpu, source, 1, 128);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let close = |a: &[f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5);
    for (i, row) in rows[..64].iter().enumerate() {
        let (share, curl) = ((i % 8 + 1) as f32 / 8., (i / 8 + 1) as f32 / 8.);
        let shown = share * curl;
        let was = [5. / 6. * curl, 0.5 * shown, shown, share];
        assert!(close(row, was), "{share} at {curl}: {row:?} was {was:?}");
    }
    for (i, row) in rows[64..].iter().enumerate() {
        let share = (i % 8 + 1) as f32 / 8.;
        let want = [share, 14. / 27. * share, 1., 1.];
        assert!(close(row, want), "{share}: {row:?}");
    }
}

#[test]
fn exfoliation_clusters_by_specimen_and_fades_the_outer_skin_on_fresh_tissue() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
fn exposure(z:f32, phase:f32) -> f32 {
    return peel_response(vec2f(0.23,0), z, 0.23, 0.0, vec2f(0.0001), vec3f(0.0),
        vec4f(1,0,0,1), vec4f(0,1,0,1), vec4f(0,0,1,phase), vec4f(0.034,0,1,0.023)).fresh;
}
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id:vec3u) {
    let z = f32(id.x)*0.01;
    let first = exposure(z, 0.61803395);
    result[id.x] = vec4f(first, exposure(z, 0.3262379), peel_outer(first), 0.0);
}
"#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = super::compute_probe(&gpu, source.clone(), 8, 1024);
    assert_eq!(raw, super::compute_probe(&gpu, source, 8, 1024));
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let samples = &rows[..512];
    assert!(samples.iter().filter(|v| (v[0] - v[1]).abs() > 0.2).count() > 80);
    assert!(samples
        .windows(10)
        .any(|w| w.iter().all(|v| v[0] == 0.0 && v[2] == 1.0)));
    assert!(samples.iter().any(|v| v[0] > 0.75 && v[2] < 0.05));
}

#[test]
fn exfoliation_keeps_fibres_inside_equal_colour_sheets_and_filters_them_at_distance() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
fn face(arc:vec2f, along:f32, pixel:f32) -> f32 {
    let grey = vec4f(0.4,0.4,0.4,1.0);
    let t = peel_response(arc, along, 0.23, 0.0, vec2f(pixel), grey.rgb,
        grey, grey, grey, vec4f(0.05,3,0,0.02));
    return t.pigment.r;
}
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id:vec3u) {
    let a = f32(id.x) * 0.009;
    let arc = 0.23 * vec2f(cos(a),sin(a));
    result[id.x] = vec4f(face(arc,0.7,0.0001), face(arc,0.702,0.0001),
        face(arc,0.7,0.5), 0.0);
}
"#;
    let raw = super::compute_probe(
        &gpu,
        [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n"),
        8,
        1024,
    );
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let mut across = 0.;
    let mut along = 0.;
    for pair in rows[..512].windows(2) {
        let [here, above, far, _] = pair[0];
        assert!((far - 0.4).abs() < 1e-6);
        across += (here - pair[1][0]).abs();
        along += (here - above).abs();
    }
    assert!(across > 5.0 && across > 1.5 * along, "{across} vs {along}");
}

#[test]
fn exfoliation_walks_activation_anisotropy_and_pigment_knots() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let x = f32(id.x) / 511.0;
    let red = vec3f(1,0,0);
    let green = vec3f(0,1,0);
    let blue = vec3f(0,0,1);
    let old = vec3f(0.0);
    let age = f32(id.x % 4u) / 3.0;
    let t = peel_response(vec2f(0.25,0), 0.68, 0.25, 0.0, vec2f(0.0001), old,
        vec4f(red,1),vec4f(green,x),vec4f(blue,0),vec4f(0.02 + 0.08*x,16*x,1,0.02));
    result[id.x] = vec4f(peel_pigment(age,red,green,blue,old), t.amount);
    result[id.x + 512u] = vec4f(t.pigment, t.fresh);
}
"#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = super::compute_probe(&gpu, source.clone(), 8, 1024);
    assert_eq!(raw, super::compute_probe(&gpu, source, 8, 1024));
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    for (i, &[r, g, b, amount]) in rows[..512].iter().enumerate() {
        assert_eq!(
            [r, g, b],
            [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.], [0., 0., 0.]][i % 4]
        );
        assert!((amount - i as f32 / 511.).abs() < 1e-6);
        assert!(rows[i + 512].iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(rows[i + 512][3] <= amount);
    }
}

#[test]
fn dormant_wood_omits_exfoliation_access_and_evaluation() {
    use crate::shaders;
    for source in [
        shaders::wood(true),
        shaders::wood(false),
        shaders::wood_variant(true, true),
        shaders::forest_wood(),
    ] {
        assert!(!source.contains("peel = peel_response("));
        assert!(!source.contains("peel_maturity(radius,"));
        // The plates' length spaces every bark's furrows; no other part of the
        // shed rows is read.
        assert!(!source.replace(".shedding[3].y", "").contains(".shedding"));
    }
    assert!(!shaders::forest_wood().contains("fn bark_network("));
    for source in [
        shaders::peeling_wood(true),
        shaders::forest_finish(crate::shaders::Bark::Shed),
    ] {
        assert!(source.contains("peel = peel_response("));
        assert!(source.contains("peel_maturity(radius,"));
        assert!(source.contains(".shedding["));
    }
}

#[test]
fn exfoliation_reaches_medium_branches_independently_of_ridge_width() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
fn branch(r:f32, ridge:f32) -> PeelResponse {
    return peel_response(vec2f(r,0), 0.5, r, 0.0, vec2f(0.0001), vec3f(0.0),
        vec4f(1,0,0,1),vec4f(0,1,0,1),vec4f(0,0,1,0),vec4f(0.012,16,1,ridge));
}
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let r = f32(id.x) / 1000.0;
    let a = branch(r, 0.03);
    let b = branch(r, 0.01);
    result[id.x] = vec4f(a.amount, b.amount, a.fresh, length(a.slope) + a.shadow);
}
"#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = super::compute_probe(&gpu, source, 1, 64);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    for (mm, &[amount, narrow, fresh, relief]) in rows.iter().enumerate() {
        let x = ((mm as f32 - 6.) / 16.).clamp(0., 1.);
        assert!(
            (amount - x * x * (3. - 2. * x)).abs() < 1e-5,
            "{mm} mm: {amount}"
        );
        assert_eq!(amount, narrow);
        assert!((0.0..=amount).contains(&fresh) && relief.is_finite());
        if mm <= 6 {
            assert_eq!(relief, 0.);
        }
    }
}

/// A stem starts to shed as it thickens past 6 mm. It does so by degree: no
/// quarter of a millimetre, less than a year's growth, changes its look at once.
#[test]
fn a_growing_stem_starts_to_shed_without_a_jump() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let r = 0.005 + 0.00025 * f32(id.x / 64u);
    let place = f32(id.x % 64u);
    let turn = 2.3999632 * place;
    let old = vec3f(0.24, 0.19, 0.135);
    let peel = peel_response(r * vec2f(cos(turn), sin(turn)), 0.017 * place, r, 0.0,
        vec2f(0.0001), old, vec4f(0.74, 0.69, 0.5, CURL), vec4f(0.49, 0.475, 0.385, 0.75),
        vec4f(0.33, 0.295, 0.215, 0.6), vec4f(0.05, 1.0, 1.0, 0.02));
    result[id.x] = vec4f(mix(old, peel.pigment, peel.amount), peel.amount);
}
"#;
    // Flakes first, then paper.
    for curl in ["0.0", "0.5"] {
        let probe = probe.replace("CURL", curl);
        let source = [telperion_materials::wgsl::MATERIAL_MATH, &probe].join("\n");
        let raw = super::compute_probe(&gpu, source, 80, 5120);
        let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
        let looks: Vec<[f32; 4]> = rows
            .chunks(64)
            .map(|at| std::array::from_fn(|c| at.iter().map(|v| v[c]).sum::<f32>() / 64.0))
            .collect();
        assert_eq!(looks[0][3], 0.0, "a thin shoot sheds nothing");
        assert!(looks[79][3] > 0.7, "a stem of 25 mm sheds");
        for (step, pair) in looks.windows(2).enumerate() {
            let moved = (0..3)
                .map(|c| (pair[1][c] - pair[0][c]).abs())
                .fold(0.0, f32::max);
            assert!(moved < 0.02, "curl {curl}, step {step}: {moved}");
        }
    }
}

#[test]
fn exfoliation_taper_keeps_axial_ribbons_and_filters_narrow_sheets() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
fn branch(r:f32, z:f32, pixel:f32) -> PeelResponse {
    return peel_response(vec2f(r,0), z, r, 0.0, vec2f(pixel), vec3f(0.0),
        vec4f(1,0,0,1),vec4f(0,1,0,1),vec4f(0,0,1,0.61803395),vec4f(0.012,16,1,0.023));
}
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let t = f32(id.x) / 511.0;
    let r = mix(0.022, 0.015, t);
    let z = 5.0 + 0.35 * t;
    let a = branch(r, z, 0.0001);
    let far = branch(r, z, 0.0055);
    result[id.x] = vec4f(a.fresh / a.amount, far.fresh - 0.5 * far.amount,
        length(far.slope), far.shadow);
}
"#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = super::compute_probe(&gpu, source, 8, 512);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    for &[_, fresh, slope, shadow] in rows {
        assert_eq!([fresh, slope, shadow], [0.0; 3]);
    }
    let variation: f32 = rows.windows(2).map(|w| (w[0][0] - w[1][0]).abs()).sum();
    assert!((1.0..20.0).contains(&variation), "{variation}");
}

#[test]
fn thin_stem_peeling_respects_maturity_and_the_shoot_floor() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
fn stem(r:f32, mature:f32) -> f32 {
    return peel_response(vec2f(r,0), 0.5, r, mature, vec2f(0.0001), vec3f(0.0),
        vec4f(1,0,0,1),vec4f(0,1,0,1),vec4f(0,0,1,0),vec4f(0.005,16,1,0.004)).amount;
}
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let r = f32(id.x) / 2000.0;
    let rows = array(vec4f(1), vec4f(1), vec4f(0), vec4f(0.005,16,1,0.004));
    result[id.x] = vec4f(stem(r,0.004),stem(r,0.012),stem(r,0.022),stem(r,0.0));
    result[id.x + 64u] = vec4f(stem(r,0.0001), peel_maturity(r,0.004,rows),
        peel_maturity(r,0.0,rows),peel_maturity(r,0.022,rows));
}
"#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = super::compute_probe(&gpu, source, 1, 128);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let (rows, maturity) = rows.split_at(64);
    assert_eq!(rows[8][0], 1., "peeling on a 4 mm mature cane");
    for (i, &[thin, thick, boundary, tree]) in rows.iter().enumerate() {
        assert_eq!(boundary, tree);
        let [tiny, grown, disabled, full] = maturity[i];
        assert_eq!([grown, disabled, full], [thin, 0., 0.]);
        for (actual, lo, hi) in [
            (tiny, 1.5, 3.),
            (thin, 1.5, 4.),
            (thick, 72. / 22., 12.),
            (tree, 6., 22.),
        ] {
            let t = ((i as f32 * 0.5 - lo) / (hi - lo)).clamp(0., 1.);
            assert!((actual - t * t * (3. - 2. * t)).abs() < 1e-5);
        }
    }
}

/// A trunk too far off for its scales to be told apart has their mean colour
/// and shade, so it neither pales nor reddens as one walks away; and about a
/// tenth of a pine's faces are fresh, whatever its seed.
#[test]
fn far_scales_leave_the_mean_of_near_ones_and_few_are_fresh() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
// In the pine's own colours, or with the two freshest red and the rest black.
fn flakes(id:u32, foot:f32, own:bool) -> Flakes {
    let seed = f32(id / 1024u) * 0.618034;
    let turn = f32(id % 32u) * 0.19635;
    let up = 0.4 + f32((id / 32u) % 32u) * 0.061;
    let tangent = vec2f(-sin(turn), cos(turn));
    let rest = vec3f(0.2 * cos(turn), 0.2 * sin(turn), up) + fract(seed * vec3f(1.0, 7.0, 13.0));
    var rows = array(vec4f(1,0,0,0), vec4f(1,0,0,SHARE), vec4f(0,0,0,seed), vec4f(0.04,1.5,0,0.085));
    var old = vec3f(0.0);
    if (own) {
        rows[0] = vec4f(0.33, 0.205, 0.12, 0.0);
        rows[1] = vec4f(0.265, 0.175, 0.115, SHARE);
        rows[2] = vec4f(0.205, 0.152, 0.115, seed);
        old = vec3f(0.165, 0.125, 0.1);
    }
    return shed_flakes(rest, tangent, vec2f(foot), old, rows);
}
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id:vec3u) {
    let near = flakes(id.x, 0.0004, true);
    let far = flakes(id.x, 0.1, true);
    result[id.x] = vec4f(near.pigment.r, far.pigment.r, near.pigment.b, flakes(id.x, 0.0004, false).pigment.r);
    result[id.x + 16384u] = vec4f(far.pigment.b, flakes(id.x, 0.00999, true).pigment.r,
        flakes(id.x, 0.01001, true).pigment.r, 0.0);
    result[id.x + 8192u] = vec4f(near.line, far.line, length(near.slope), length(far.slope));
}
"#;
    for share in ["0.27", "0.6", "1.0"] {
        let source = [
            telperion_materials::wgsl::MATERIAL_MATH,
            telperion_materials::wgsl::LAYERS,
            &probe.replace("SHARE", share),
        ]
        .join("\n");
        let raw = super::compute_probe(&gpu, crate::shaders::handed(source), 128, 24576);
        let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
        let (colour, rest) = rows.split_at(8192);
        let (shade, blue) = rest.split_at(8192);
        let mean = |r: &[[f32; 4]], k: usize| r.iter().map(|v| v[k]).sum::<f32>() / r.len() as f32;
        let fresh =
            |r: &[[f32; 4]]| r.iter().filter(|v| v[3] > 0.5).count() as f32 / r.len() as f32;
        let seeds: Vec<f32> = colour.chunks(1024).map(fresh).collect();
        eprintln!("{share}: fresh by seed {seeds:?}");
        for (near, far) in [
            (mean(colour, 0), mean(colour, 1)),
            (mean(colour, 2), mean(blue, 0)),
        ] {
            eprintln!("colour: near {near} far {far}");
            assert!((near / far - 1.0).abs() < 0.03, "{near} near, {far} far");
        }
        let (near, far) = (mean(shade, 0), mean(shade, 1));
        assert!((near - far).abs() < 0.02, "line: {near} near, {far} far");
        assert!(mean(shade, 2) > 0.05 && mean(shade, 3) == 0.0);
        // Where the scales are lost no colour steps.
        let step = blue.iter().map(|v| (v[1] - v[2]).abs()).fold(0.0, f32::max);
        assert!(step < 0.003, "{share}: a step of {step}");
        if share != "0.27" {
            continue;
        }
        let all = seeds.iter().sum::<f32>() / seeds.len() as f32;
        assert!((0.05..0.16).contains(&all), "{all} of the faces are fresh");
        assert!(seeds.iter().all(|&s| s < 0.25), "{seeds:?}");
    }
}
