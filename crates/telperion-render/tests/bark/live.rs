//! Sample the live bark layers through the Hero's projection, LOD and
//! physical height decode. Only the camera and rasterization are omitted.
use crate::{
    buffer,
    material_atlas::{Anatomy, MaterialAtlas},
    shaders,
};
use telperion_core::{material::MaterialParams, presets::Preset};

fn heights(material: MaterialParams, count: u32, body: &str) -> Option<Vec<[f32; 4]>> {
    // Bark that sheds is drawn by the shader that holds the layers too.
    let wood = if material.bark_shedding > 0.0 {
        shaders::layered_wood(false)
    } else {
        shaders::wood(true)
    };
    let wood = wood
        .replace(
            "@group(0) @binding(0) var<uniform> u: Uniforms;",
            "var<private> u: Uniforms;",
        )
        // The probe binds the bark atlas alone. Move scene resources,
        // including the wind field, out of its group before remapping.
        .replace("@group(0)", "@group(3)")
        .replace("@group(2) @binding(4)", "@group(0) @binding(4)")
        .replace("@group(2) @binding(5)", "@group(0) @binding(5)")
        .replace("@group(2) @binding(6)", "@group(0) @binding(6)")
        .replace("@group(2) @binding(7)", "@group(0) @binding(7)")
        .replace("@group(2) @binding(8)", "@group(0) @binding(8)")
        .replace("@group(2) @binding(9)", "@group(0) @binding(9)");
    let src = format!(
        r#"{wood}
@group(0) @binding(10) var<storage,read_write> result: array<vec4f>;
fn sample(x: f32, y: f32, radius: f32) -> f32 {{
    let angle = x / radius;
    return bark_height(vec2f(cos(angle), sin(angle)), y, radius, u.bark_detail.w, vec2f(0), 0.0);
}}
@compute @workgroup_size(64) fn probe(@builtin(global_invocation_id) id: vec3u) {{
    u.bark_detail = vec4f({:?}, 0, 0, {:?});
    u.plate = vec4f({:?}, {:?}, {:?}, {:?});
    {body}
}}"#,
        material.ridge_scale,
        material.furrow_strength,
        material.plate_cell_scale,
        material.plate_stretch,
        material.plate_dome,
        material.plate_edge_lift
    );
    crate::shader_tests::check("live bark", &src).unwrap();
    let gpu = &super::super::test_gpu()?;
    let mut atlas = MaterialAtlas::new(gpu);
    atlas.hero(gpu, &material, Anatomy::default());
    atlas.bake(gpu);
    let shader = shaders::module(gpu, "live bark", src);
    let pipeline = gpu
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("live bark"),
            layout: None,
            module: &shader,
            entry_point: Some("probe"),
            compilation_options: Default::default(),
            cache: None,
        });
    let mut held = None;
    buffer::reserve(
        gpu,
        &mut held,
        "live bark",
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        u64::from(count) * 16,
    );
    let output = held.unwrap();
    let mut entries = vec![
        wgpu::BindGroupEntry {
            binding: 4,
            resource: wgpu::BindingResource::TextureView(&atlas.bark.pair.views[0]),
        },
        wgpu::BindGroupEntry {
            binding: 8,
            resource: wgpu::BindingResource::Sampler(&atlas.bark.sampler),
        },
        wgpu::BindGroupEntry {
            binding: 10,
            resource: output.buffer().as_entire_binding(),
        },
    ];
    if body.contains("bark_surface") {
        entries.push(wgpu::BindGroupEntry {
            binding: 5,
            resource: wgpu::BindingResource::TextureView(&atlas.bark.pair.views[1]),
        });
    }
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let mut encoder = gpu.encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(count.div_ceil(64), 1, 1);
    }
    gpu.submit([encoder.finish()]);
    Some(bytemuck::cast_slice(&buffer::read(gpu, &output).unwrap()).to_vec())
}

fn deviations(rows: &[[f32; 4]]) -> [f64; 4] {
    std::array::from_fn(|c| {
        let mean = rows.iter().map(|r| f64::from(r[c])).sum::<f64>() / rows.len() as f64;
        (rows
            .iter()
            .map(|r| (f64::from(r[c]) - mean).powi(2))
            .sum::<f64>()
            / rows.len() as f64)
            .sqrt()
    })
}

#[test]
fn surface_lengths_young_wood_wrap_and_plate_drift() {
    let m = MaterialParams {
        ridge_scale: 0.04,
        plate_scale: 0.18,
        furrow_strength: 1.0,
        ..Default::default()
    };
    let Some(rows) = heights(
        m,
        4097,
        r#"
    if (id.x >= 4096u) { return; }
    let angle = f32(id.x) * 6.2831853 / 4096.0;
    let circle = vec2(cos(angle), sin(angle));
    result[id.x] = vec4(
        bark_height(circle, 2.0, 0.4, u.bark_detail.w, vec2f(0), 0.0),
        bark_height(circle, 2.0, 0.8, u.bark_detail.w, vec2f(0), 0.0),
        bark_height(circle, 2.0, 0.01, u.bark_detail.w, vec2f(0), 0.0),
        bark_height(circle, 2.19, 0.4, u.bark_detail.w, vec2f(0), 0.0));
    if (id.x == 0u) {
        let wrap = vec2(
            bark_height(vec2(-1.0, 0.000001), 2.0, 0.4, u.bark_detail.w, vec2f(0), 0.0),
            bark_height(vec2(-1.0, -0.000001), 2.0, 0.4, u.bark_detail.w, vec2f(0), 0.0));
        result[4096] = vec4(wrap, 0.0, 0.0);
    }
"#,
    ) else {
        return;
    };
    let field = &rows[..4096];
    assert!(
        field.iter().all(|r| r[2] == 0.0),
        "young wood still has relief"
    );
    eprintln!("wrap samples: {:?}", rows[4096]);
    assert!((rows[4096][0] - rows[4096][1]).abs() < 1e-6, "angular wrap");
    for plate_scale in [0.18, 0.0] {
        let disabled = MaterialParams {
            ridge_scale: 0.0,
            plate_scale,
            ..m
        };
        let flat = heights(
            disabled,
            64,
            "result[id.x] = vec4f(sample(f32(id.x) * 0.01, 2.0, 0.4));",
        )
        .unwrap();
        assert!(flat.iter().all(|row| row[0] == 0.0), "disabled ridge field");
    }
    let peaks = |channel: usize| {
        (0..4096)
            .filter(|&i| {
                field[i][channel] > field[(i + 4095) % 4096][channel]
                    && field[i][channel] > field[(i + 1) % 4096][channel]
            })
            .count()
    };
    let (narrow, wide) = (peaks(0), peaks(1));
    println!("ridge peaks around 0.4/0.8 m radii: {narrow}/{wide}");
    assert!(narrow > 20, "mature wood needs resolved ridges");
    assert!(
        wide as f32 / narrow as f32 > 1.6 && (wide as f32 / narrow as f32) < 2.4,
        "doubling circumference must double the ridge count: {narrow}/{wide}"
    );
    let drift: f32 = field.iter().map(|r| (r[0] - r[3]).abs()).sum();
    assert!(drift > 0.1, "plates must change along the run: {drift}");
}

#[test]
fn mature_girth_strengthens_an_axial_field() {
    let m = MaterialParams {
        ridge_scale: 0.032,
        plate_scale: 0.055,
        furrow_strength: 1.0,
        ..Default::default()
    };
    let Some(rows) = heights(
        m,
        16384,
        r#"
    let x = f32(id.x % 128u) * 0.01;
    let y = 1.0 + f32(id.x / 128u) * 0.01;
    result[id.x] = vec4(sample(x, y, 0.12), sample(x, y, 0.6),
        sample(x + 0.0005, y, 0.6), sample(x, y + 0.0005, 0.6));
"#,
    ) else {
        return;
    };
    let [branch, trunk, ..] = deviations(&rows);
    let across: f64 = rows.iter().map(|r| f64::from((r[2] - r[1]).abs())).sum();
    let along: f64 = rows.iter().map(|r| f64::from((r[3] - r[1]).abs())).sum();
    let girth = trunk / branch;
    eprintln!(
        "mature trunk/branch height deviation {girth}; across/along slope {}",
        across / along
    );
    assert!(
        girth > 1.3,
        "mature trunk relief must exceed mature branch relief: {girth}"
    );
    assert!(
        across > along * 1.3,
        "grain must be longer along the run: {across}/{along}"
    );
    assert!(rows.iter().flatten().all(|h| h.is_finite()));
}

#[test]
fn either_unresolved_axis_leaves_little_relief_and_furrows_can_close() {
    let m = MaterialParams {
        ridge_scale: 0.014,
        plate_scale: 0.022,
        furrow_strength: 1.0,
        ..Default::default()
    };
    let Some(rows) = heights(
        m,
        4096,
        r#"
    let angle = f32(id.x % 64u) * 0.013;
    let along = 1.0 + f32(id.x / 64u) * 0.0027;
    let circle = vec2(cos(angle), sin(angle));
    result[id.x] = vec4(
        bark_height(circle, along, 0.4, u.bark_detail.w, vec2(0.0), 0.0),
        bark_height(circle, along, 0.4, u.bark_detail.w, vec2(0.5, 0.0), 0.0),
        bark_height(circle, along, 0.4, u.bark_detail.w, vec2(0.0, 0.5), 0.0),
        0.0);
    u.bark_detail.w = 0.0;
    result[id.x].w = bark_height(circle, along, 0.4, u.bark_detail.w, vec2f(0), 0.0);
"#,
    ) else {
        return;
    };
    let deviations = deviations(&rows);
    eprintln!("height deviations: resolved / unresolved arc / unresolved axial / closed furrows {deviations:?}");
    assert!(rows.iter().flatten().all(|v| v.is_finite()));
    assert!(deviations[0] > 0.0001, "the resolved field lost its relief");
    // The field leaves by its edge integrals alone (fn-71): its caller reads
    // it under a ridge width a cell, and a box of thirty-six widths on either
    // axis, which no caller reads, keeps under a tenth of the resolved relief.
    assert!(
        deviations[1] < deviations[0] * 0.1 && deviations[2] < deviations[0] * 0.1,
        "an unresolved coordinate still modulates height: {deviations:?}"
    );
    assert!(
        deviations[3] > deviations[0] * 0.05 && deviations[3] < deviations[0] * 0.6,
        "closing furrows must retain low scales independently: {deviations:?}"
    );
}

#[test]
fn resolved_scales_survive_until_the_two_pixel_boundary() {
    let m = MaterialParams {
        ridge_scale: 0.032,
        plate_scale: 0.055,
        furrow_strength: 1.0,
        ..Default::default()
    };
    let Some(rows) = heights(
        m,
        4096,
        r#"
    let angle = f32(id.x % 64u) * 0.013;
    let along = 1.0 + f32(id.x / 64u) * 0.0027;
    let circle = vec2(cos(angle), sin(angle));
    result[id.x] = vec4(
        bark_height(circle, along, 0.4, u.bark_detail.w, vec2(0.001414), 0.0),
        bark_height(circle, along, 0.4, u.bark_detail.w, vec2(0.006514), 0.0),
        bark_pass(0.5), bark_pass(1.0));
"#,
    ) else {
        return;
    };
    let deviations = deviations(&rows);
    eprintln!(
        "distance-series height deviation near/far: {}/{}",
        deviations[0], deviations[1]
    );
    assert!(rows.iter().flatten().all(|v| v.is_finite()));
    // At 4x, 32 mm columns still span 4.9 pixels at the facing surface.
    // Preserve at least a quarter of their resolved height variation.
    assert!(
        deviations[1] >= deviations[0] * 0.25,
        "resolved far scales vanished: {deviations:?}"
    );
    assert!(
        rows.iter().all(|r| r[2] == 1.0 && r[3] == 0.0),
        "whole bands must not fade before two pixels, and must vanish at one"
    );
}

const COUNT: usize = 128 * 128;
#[test]
fn revised_profiles_reduce_the_rejected_broad_relief() {
    let oak = Preset::OregonWhiteOak.parameters().material;
    let spruce = Preset::NorwaySpruce.parameters().material;
    let prior_oak = MaterialParams {
        plate_dome: 0.85,
        plate_edge_lift: 0.8,
        plate_furrow_width: 0.15,
        plate_cell_scale: 0.084,
        furrow_strength: 1.0,
        ..oak
    };
    let prior_spruce = MaterialParams {
        plate_dome: 0.75,
        plate_edge_lift: 0.9,
        plate_cell_scale: 0.028,
        plate_furrow_width: 0.0,
        ..spruce
    };
    let mut ranges = [0.0; 4];
    for (range, m) in ranges
        .iter_mut()
        .zip([prior_oak, oak, prior_spruce, spruce])
    {
        let Some(values) = heights(
            m,
            COUNT as u32,
            r#"
    let x = -0.2 + (f32(id.x % 128u) + 0.5) * (0.4 / 128.0);
    let along = 1.8 + (f32(id.x / 128u) + 0.5) * (0.4 / 128.0);
    let circle = vec2(cos(x / 0.4), sin(x / 0.4));
    result[id.x] = vec4f(bark_height(circle, along, 0.4, u.bark_detail.w, vec2f(0.001), 0.0));
    "#,
        ) else {
            return;
        };
        assert_eq!(values.len(), COUNT);
        assert!(values.iter().flatten().all(|v| v.is_finite()));
        let mut sorted: Vec<f32> = values.iter().map(|v| v[0]).collect();
        sorted.sort_by(f32::total_cmp);
        *range = sorted[(COUNT - 1) * 95 / 100] - sorted[(COUNT - 1) * 5 / 100];
    }
    for (species, before, after) in [
        ("oak", ranges[0], ranges[1]),
        ("spruce", ranges[2], ranges[3]),
    ] {
        eprintln!("{species} physical height p95-p5: before {before:.9} m, after {after:.9} m, ratio {:.6}; radius .4m, square .4m, footprint .001m, 128x128 samples", after / before);
        assert!(before > 0.0);
        assert!(
            after > 0.0005 && after < before * 0.9,
            "{species} needs resolved but shallower relief than the rejected rows: {before} -> {after}"
        );
    }
}

#[test]
fn twig_relief_starts_flat_and_grows_continuously() {
    let m = MaterialParams {
        ridge_scale: 0.04,
        ..Default::default()
    };
    let Some(rows) = heights(
        m,
        256,
        r#"
    let r = f32(id.x) * 0.001;
    result[id.x] = vec4f(bark_relief(r, u.bark_detail.x), sample(0.0, 2.0, max(r, 0.001)), 0, 0);
"#,
    ) else {
        return;
    };
    assert_eq!(&rows[10][..2], &[0.0, 0.0]);
    assert!(rows[100][0] > 0.5);
    for pair in rows.windows(2) {
        assert!((0.0..0.03).contains(&(pair[1][0] - pair[0][0])));
    }
}

#[test]
fn overcast_wood_does_not_depend_on_shadow_visibility() {
    let Some(rows) = heights(
        MaterialParams::default(),
        64,
        r#"
    u.sky_horizon = vec4f(0.5);
    u.sky_zenith = vec4f(0.5);
    let n = vec3f(0, 1, 0);
    let a = wood_ambient(n, 0.0, vec3f(0.1), 1.0);
    let b = wood_ambient(n, 0.0, vec3f(0.1), 0.0);
    result[id.x] = vec4f(a - b, sample(0.0, 2.0, 0.4));
"#,
    ) else {
        return;
    };
    assert_eq!(rows[0][..3], [0.0; 3]);
}

#[test]
fn the_first_hit_moves_with_the_eye_and_its_horizon_with_the_sun() {
    let Some(rows) = heights(
        Preset::OregonWhiteOak.parameters().material,
        4096,
        r#"
    let uv = vec4f((vec2f(f32(id.x % 64u), f32(id.x / 64u)) + 0.5) / 64.0, 0, 0);
    let ray = vec4f(0.065, 0.0, 0.0, 0.0);
    let travel = bark_intersect(uv, ray, 0.0, 0, 0.0, 1.0 / 13.0);
    let hit = uv - travel * ray;
    let floor = 127.0 / 255.0 - bark_ray_height(uv, 0.0, 0, 0.0);
    let straight = bark_intersect(uv, vec4f(0), 0.0, 0, 0.0, 0.2);
    result[id.x] = vec4f(straight - floor, travel - floor,
        bark_horizon(hit, ray, 0.0, 0, 0.0, travel, 0.35),
        bark_horizon(hit, -ray, 0.0, 0, 0.0, travel, 0.35));
"#,
    ) else {
        return;
    };
    assert!(rows.iter().all(|r| r[0].abs() < 1e-5));
    assert!(rows.iter().any(|r| r[1] < -0.1));
    assert!(rows.iter().any(|r| r[1] > 0.1));
    assert!(rows.iter().any(|r| r[2] - r[3] > 0.5));
    assert!(rows.iter().any(|r| r[3] - r[2] > 0.5));
}

#[test]
fn the_mesh_carries_furrows_both_ways_and_none_on_twigs_or_between_far_vertices() {
    let oak = Preset::OregonWhiteOak.parameters().material;
    // Whole furrows, then those of bark that peels a little: it leaves the ray
    // half of the relief. The mesh sinks and rises by at least so many metres.
    for (furrow, peel_curl, share, sinks, rises) in [
        (0.94, 0.0, 1.0, 0.005, 0.003),
        (0.38, 0.215, 0.5, 0.001, 0.0005),
    ] {
        let Some(rows) = heights(
            oak.clone(),
            512,
            &format!(
                r#"
    let angle = f32(id.x) * 6.2831853 / 512.0;
    let circle = vec2f(cos(angle), sin(angle));
    let ridge = u.bark_detail.x;
    let furrow = {furrow:?};
    u.bark_detail.w = furrow;
    u.bark_structure.z = 1.0;
    u.peel.w = {peel_curl:?};
    let trunk = mesh_lift(vec3f(1.0, angle, 0.28), 1.0, 0.004, 0.0);
    let far = mesh_lift(vec3f(1.0, angle, 0.28), 1.0, ridge, 0.0);
    // The mesh's share of the depth the ray is given.
    let share = mesh_share(0.28, furrow);
    let taken = share * relief_metres(0.28, furrow, share)
        * bark_ray_height(bark_coords_collar(circle, 1.0, 0.28, bark_tile_size(ridge, u.plate.y),
            bark_relief(0.28, ridge) * smoothstep(0.012, 0.032, ridge) * papery_gate()),
            bark_blend(circle), 0,
            bark_mesh_lod(0.004, bark_tile_size(ridge, u.plate.y), f32(textureDimensions(bark_atlas_a, 0).x)));
    // A 10 mm ridge is finer than these twigs, so girth alone holds them still.
    u.bark_detail.x = 0.01;
    u.bark_detail.w = 1.0;
    let twig = abs(mesh_lift(vec3f(1.0, angle, 0.008), 1.0, 0.001, 0.0))
        + abs(mesh_lift(vec3f(1.0, angle, 0.024), 1.0, 0.001, 0.0));
    result[id.x] = vec4f(trunk, twig + abs(far), trunk - taken, share);
"#
            ),
        ) else {
            return;
        };
        let max = rows.iter().map(|r| r[0]).fold(0.0f32, f32::max);
        let min = rows.iter().map(|r| r[0]).fold(f32::INFINITY, f32::min);
        assert!(min < -sinks && max > rises, "{min}..{max} m");
        assert!(
            rows.iter().all(|r| (r[3] - share).abs() < 1e-3),
            "{}",
            rows[0][3]
        );
        let apart = rows.iter().map(|r| r[2].abs()).fold(0.0f32, f32::max);
        assert!(apart < 1e-6, "mesh and ray differ in depth by {apart} m");
        assert!(
            rows.iter().all(|r| r[1] == 0.0),
            "a twig's or a coarse mesh moved"
        );
    }
}

/// How deep the cracks round an old trunk of 22 cm are, in metres: from the
/// deepest to the highest of each of twelve rings, for one ring's own extremes
/// are chance.
fn crack_depth(m: MaterialParams) -> f32 {
    let rows = heights(
        m,
        12 * 512,
        &format!(
            r#"
    let angle = f32(id.x % 512u) * 6.2831853 / 512.0;
    let along = 0.5 + 0.173 * f32(id.x / 512u);
    let circle = vec2f(cos(angle), sin(angle));
    u.mature.w = {:?};
    u.mature_radius = vec4f({:?}, {:?}, {:?}, {:?});
    let furrow = bark_furrow(bark_age(0.22, along));
    let h = bark_ray_height(bark_coords(circle, along, 0.22, bark_tile_size(u.bark_detail.x, u.plate.y)), bark_blend(circle), 0, 0.0);
    result[id.x] = vec4f(h * bark_relief_metres(0.22, u.bark_detail.x, furrow, {:?}), 0.0, 0.0, 0.0);
"#,
            m.mature_furrow_strength,
            m.mature_radius,
            m.mature_span,
            m.upper_bark_height,
            m.upper_bark_span,
            m.depth_strength
        ),
    )
    .unwrap();
    let span = |ring: &[[f32; 4]]| {
        let of = |pick: fn(f32, f32) -> f32| ring.iter().map(|r| r[0]).reduce(pick).unwrap();
        of(f32::max) - of(f32::min)
    };
    rows.chunks(512).map(span).sum::<f32>() / 12.0
}

#[test]
fn papery_peeling_barks_suppress_oak_furrows_and_displacement_and_smooth_bark_keeps_close_micro_grain(
) {
    // Birch and cherry peel: whatever their furrow, their mesh stays smooth.
    for preset in [Preset::SilverBirch, Preset::YoshinoCherry] {
        let m = preset.parameters().material;
        let Some(rows) = heights(
            m,
            512,
            &format!(
                r#"
    let angle = f32(id.x) * 6.2831853 / 512.0;
    u.bark_structure.z = 1.0;
    u.lenticel = vec4f({:?}, {:?}, {:?}, 0.0);
    u.peel.w = {:?};
    u.bark_detail.w = 0.12;
    let low = mesh_lift(vec3f(1.5, angle, 0.22), 1.5, 0.004, 0.0);
    u.bark_detail.w = 0.90;
    let high = mesh_lift(vec3f(1.5, angle, 0.22), 1.5, 0.004, 0.0);
    let h = abs(bark_ray_height(bark_coords(vec2f(cos(angle), sin(angle)), 1.5, 0.22, bark_tile_size(u.bark_detail.x, u.plate.y)), 0.5, 0, 0.0));
    result[id.x] = vec4f(low, high, h, 0.0);
"#,
                m.lenticel_density, m.lenticel_length, m.lenticel_strength, m.peel_curl
            ),
        ) else {
            return;
        };
        assert!(
            rows.iter().all(|r| r[0] == 0.0 && r[1] == 0.0),
            "{preset:?}'s mesh moved"
        );
        let max_h = rows.iter().map(|r| r[2]).fold(0.0f32, f32::max);
        assert!(
            max_h < 0.05,
            "{preset:?} baked relief height must stay smooth/papery, got max |h|={max_h}"
        );
    }

    // Scots Pine, at the furrows its preset states: fissures two centimetres
    // deep through the layers of the low trunk, and an upper bole about half as
    // deep.
    // A bole hardly furrowed at all (0.16) stays nearly flat.
    let pine = Preset::ScotsPine.parameters().material;
    let pine_rows = heights(
        pine,
        512,
        &format!(
            r#"
    let angle = f32(id.x) * 6.2831853 / 512.0;
    let ridge = u.bark_detail.x;
    var lift = vec3f(0.0);
    let furrows = vec3f(0.16, {:?}, {:?});
    for (var i = 0; i < 3; i += 1) {{
        bark_shuts = bark_layer_share(furrows[i], {:?}, {:?});
        let taken = bark_mesh_share(0.22, ridge, furrows[i]) * bark_relief_metres(0.22, ridge, furrows[i], {:?});
        lift[i] = abs(bark_mesh_lift(vec3f(1.5, angle, 0.22), ridge, u.plate.y, taken, 0.0, 0, 0.004, 0.0));
    }}
    result[id.x] = vec4f(lift, 0.0);
"#,
            pine.furrow_strength,
            pine.mature_furrow_strength,
            pine.bark_shedding,
            pine.peel_curl,
            pine.depth_strength
        ),
    );
    if let Some(pine_rows) = pine_rows {
        let [max_flat, max_upper, max_butt] =
            [0, 1, 2].map(|i| pine_rows.iter().map(|r| r[i]).fold(0.0f32, f32::max));
        let shallow = MaterialParams {
            mature_furrow_strength: 0.16,
            ..pine
        };
        let oak = Preset::OregonWhiteOak.parameters().material;
        let [pine, shallow, oak] = [pine, shallow, oak].map(crack_depth);
        assert!(
            pine > 0.018 && pine < oak && shallow < oak * 0.5,
            "an old pine's low trunk is fissured two centimetres deep: {pine:.4}, {shallow:.4}, {oak:.4} m"
        );
        assert!(
            max_flat < 0.0005,
            "a hardly furrowed bole must have near-zero displacement: {max_flat:.5}"
        );
        assert!(
            max_upper < 0.55 * max_butt,
            "ScotsPine's upper bole stands out no more than half as far as its butt: {max_upper:.5}, {max_butt:.5}"
        );
        assert!(
            max_butt > 0.0008,
            "ScotsPine lower butt must stand out in the trunk's outline: {max_butt:.5}"
        );
    }

    // European Beech (ridgeScale = 0.002, barkGrainStrength = 0) still gets subtle close-range
    // procedural micro-grain at 0.4 m that fades out by 3.0 m.
    let beech = Preset::EuropeanBeech.parameters().material;
    let Some(rows) = heights(
        beech,
        256,
        r#"
    let angle = f32(id.x) * 6.2831853 / 256.0;
    let circle = vec2f(cos(angle), sin(angle));
    let surface = vec3f(1.2, circle.x, circle.y);
    let n = vec3f(circle.x, 0.0, circle.y);
    let world = vec3f(0.18 * circle.x, 1.2, 0.18 * circle.y);
    let dx = vec3f(-circle.y, 0.0, circle.x) * 0.0003;
    let dy = vec3f(0.0, 0.0003, 0.0);
    let uv = bark_coords(circle, 1.2, 0.18, bark_tile_size(u.bark_detail.x, u.plate.y));
    let ux = vec4f(0.0003 / 0.36, 0.0, 0.0003 / 0.36, 0.0);
    let uy = vec4f(0.0, 0.0003 / 0.48, 0.0, 0.0003 / 0.48);
    let frame = BarkFrame(dx, dy, vec3f(0.0, 0.0, 0.0), vec3f(0.0003, 0.0, 0.0), vec2f(-circle.y, circle.x) * 0.0016, vec2f(0.0), uv, ux, uy, u.plate.y);
    let hit = BarkHit(surface, uv, 1.0);
    u.eye = vec4f(world.x, world.y, world.z - 0.45, 0.0);
    let near_s = bark_surface(surface, hit, 0.18, frame, n, u.bark_detail.x, 0.32, 0, vec2f(0.0), world, 0.0, 0.0, 0.0, u.bark_detail.x, 0.0);
    u.eye = vec4f(world.x, world.y, world.z - 4.0, 0.0);
    let far_s = bark_surface(surface, hit, 0.18, frame, n, u.bark_detail.x, 0.32, 0, vec2f(0.0), world, 0.0, 0.0, 0.0, u.bark_detail.x, 0.0);
    result[id.x] = vec4f(near_s.detail.z - far_s.detail.z, length(near_s.normal - far_s.normal), 0.0, 0.0);
"#,
    ) else {
        return;
    };
    let max_dz = rows.iter().map(|r| r[0].abs()).fold(0.0f32, f32::max);
    let max_dn = rows.iter().map(|r| r[1]).fold(0.0f32, f32::max);
    assert!(
        max_dz > 0.002 && max_dn > 0.005,
        "EuropeanBeech must receive nonzero close-range procedural micro-grain: max_dz={max_dz}, max_dn={max_dn}"
    );
}

/// An engine that takes its wood from the library gets a mesh that already
/// stands out: how much of the relief it carries, and where two charts of
/// layered bark meet, are the shader's own (`cpu/bark.rs`).
#[test]
fn an_engines_mesh_takes_the_relief_the_shader_leaves_to_it() {
    use telperion_materials::cpu::bark::{
        bark_layer_share_cpu, bark_mesh_share_cpu, bark_met_cpu, bark_relief_metres_cpu,
        plate_proud_cpu,
    };
    let mut pine = Preset::ScotsPine.parameters().material;
    (pine.plate_dome, pine.plate_edge_lift) = (0.5, 0.5);
    let (shedding, curl) = (pine.bark_shedding, pine.peel_curl);
    let asked = |i: usize| {
        let of = |n: usize, k: usize| ((n * k) % 61) as f32 / 60.0;
        let (furrow, blend) = (0.5 * of(i, 7), of(i, 11));
        let (a, b) = (of(i, 13) - 0.5, of(i, 17) - 0.5);
        let (along, radius) = (3.0 * of(i, 19), 0.02 + 0.2 * of(i, 23));
        [furrow, blend, a, b, along, radius]
    };
    let body = format!(
        r#"
    let n = vec3f(id.x * vec3u(7, 11, 13) % vec3u(61)) / 60.0;
    let k = vec3f(id.x * vec3u(17, 19, 23) % vec3u(61)) / 60.0;
    let furrow = 0.5 * n.x;
    bark_shuts = bark_layer_share(furrow, {shedding:?}, {curl:?});
    let share = bark_mesh_share(0.02 + 0.2 * k.z, u.bark_detail.x, furrow);
    let middle = 128.0 / 255.0;
    let met = bark_met(n.z - 0.5 + middle, k.x - 0.5 + middle, n.y, 3.0 * k.y).x - middle;
    u.bark_structure.z = 1.0;
    let deep = relief_metres(0.02 + 0.2 * k.z, furrow, share);
    // The maps this probe is always given must be read.
    result[id.x] = vec4f(bark_shuts, share, met, deep + min(sample(0.0, 0.0, 0.1) + 1.0, 0.0));
"#
    );
    let Some(rows) = heights(pine, 256, &body) else {
        return;
    };
    let mut layered = 0;
    for (i, row) in rows.iter().enumerate() {
        let [furrow, blend, a, b, along, radius] = asked(i);
        let shuts = bark_layer_share_cpu(furrow, shedding as f32, curl as f32);
        let share = bark_mesh_share_cpu(radius, pine.ridge_scale as f32, furrow, shuts);
        let met = bark_met_cpu([a, b], blend, along, shuts);
        let raised = plate_proud_cpu(pine.plate_cell_scale as f32, 0.5, 0.5);
        let strength = 1.0 + raised * (1.0 - share);
        let deep = bark_relief_metres_cpu(radius, pine.ridge_scale as f32, furrow, strength);
        layered += usize::from(shuts > 0.0 && shuts < 1.0);
        for (name, cpu, gpu) in [
            ("layers", shuts, row[0]),
            ("share", share, row[1]),
            ("met", met, row[2]),
            ("centimetres deep", 100.0 * deep, 100.0 * row[3]),
        ] {
            assert!(
                (cpu - gpu).abs() < 2e-3,
                "{i} {name}: {cpu} here, {gpu} drawn"
            );
        }
    }
    assert!(layered > 10, "the fade itself was asked: {layered}");
}
