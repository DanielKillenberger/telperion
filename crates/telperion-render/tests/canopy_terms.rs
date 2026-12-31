//! Put the production canopy terms to a synthetic leaf facing the sun and
//! facing away from it, on the GPU, with every direction and value known.
use crate::common;

/// Runs `body` as the only statement block of a one-thread compute stage over
/// the canopy file, and reads back the `vec4` rows it wrote.
fn evaluate(gpu: &telperion_render::Gpu, rows: u64, body: &str) -> Vec<[f32; 4]> {
    let source = format!(
        "{}\n{}\n{}\n@group(0) @binding(0) var<storage, read_write> result: array<vec4<f32>>;\n\
         @compute @workgroup_size(1) fn main() {{\n{body}\n}}\n",
        include_str!("../src/shaders/canopy.wgsl"),
        telperion_materials::wgsl::CROWN_LIGHT,
        telperion_materials::wgsl::MATERIAL_MATH
    );
    let shader = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("canopy contract"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
    let pipeline = gpu
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("canopy contract"),
            layout: None,
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
    let size = rows * 16;
    let buffer = |usage, label| {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size,
            usage,
            mapped_at_creation: false,
        })
    };
    let output = buffer(
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        "canopy values",
    );
    let readback = buffer(
        wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        "canopy readback",
    );
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: output.as_entire_binding(),
        }],
    });
    let mut encoder = gpu.encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, size);
    gpu.submit([encoder.finish()]);
    let (send, recv) = std::sync::mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |r| send.send(r).unwrap());
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    recv.recv().unwrap().unwrap();
    let mapped = readback.slice(..).get_mapped_range().unwrap();
    bytemuck::cast_slice::<u8, [f32; 4]>(&mapped).to_vec()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn the_wrap_lights_past_the_terminator_and_leaves_a_square_face_alone() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        2,
        "result[0] = vec4(wrapped(1.0, 0.0), wrapped(0.0, 0.0), wrapped(-0.3, 0.0), wrapped(0.6, 0.0));\n\
         result[1] = vec4(wrapped(1.0, 0.5), wrapped(0.0, 0.5), wrapped(-0.3, 0.5), wrapped(-0.6, 0.5));",
    );
    // No wrap is the plain cosine, to the bit.
    assert_eq!(rows[0], [1.0, 0.0, 0.0, 0.6]);
    // Facing the sun: all of it. Edge-on: w / (1 + w). Turned away by less
    // than the wrap: some. Turned away by more: none.
    let [square, edge, behind, beyond] = rows[1];
    assert!(close(square, 1.0), "{square}");
    assert!(close(edge, 0.5 / 1.5), "{edge}");
    assert!(close(behind, 0.2 / 1.5), "{behind}");
    assert_eq!(beyond, 0.0);
}

#[test]
fn the_canopy_normal_turns_a_leaf_facing_away_toward_a_sunward_shell() {
    let Some(gpu) = common::gpu() else { return };
    // The face turned away from a sun at +x, on the crown's sunward shell.
    let rows = evaluate(
        &gpu,
        5,
        "let face = normalize(vec3<f32>(-0.8, 0.0, 0.6));\n\
         let outward = crown_outward(vec3<f32>(3.0, 5.0, 0.0), vec3<f32>(0.0, 5.0, 0.0), vec3<f32>(2.0, 4.0, 2.0));\n\
         result[0] = vec4(outward, 0.0);\n\
         result[1] = vec4(canopy_normal(face, outward, 0.0), 0.0);\n\
         result[2] = vec4(canopy_normal(face, outward, 0.5), 0.0);\n\
         result[3] = vec4(canopy_normal(face, outward, 1.0), 0.0);\n\
         result[4] = vec4(canopy_normal(face, vec3<f32>(0.0), 1.0), \
             length(crown_outward(vec3<f32>(0.0, 5.0, 0.0), vec3<f32>(0.0, 5.0, 0.0), vec3<f32>(2.0))));",
    );
    let near = |row: [f32; 4], v: [f32; 3]| (0..3).all(|i| close(row[i], v[i]));
    assert!(
        near(rows[0], [1.0, 0.0, 0.0]),
        "the shell at +x faces +x: {:?}",
        rows[0]
    );
    assert_eq!(rows[1][..3], [-0.8, 0.0, 0.6], "no bend is the face");
    let sun = |row: [f32; 4]| row[0];
    assert!(
        sun(rows[2]) > 0.0,
        "half a bend turns it sunward: {:?}",
        rows[2]
    );
    assert!(close(
        rows[2].iter().take(3).map(|v| v * v).sum::<f32>(),
        1.0
    ));
    assert!(
        near(rows[3], [1.0, 0.0, 0.0]),
        "a full bend is the shell: {:?}",
        rows[3]
    );
    assert_eq!(rows[4][..3], [-0.8, 0.0, 0.6], "no outward leaves the face");
    assert_eq!(rows[4][3], 0.0, "the centre has no outward");
}

#[test]
fn diffuse_transmission_reaches_a_leaf_lit_from_behind_at_any_angle() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        4,
        "let to_sun = vec3<f32>(1.0, 0.0, 0.0);\n\
         let sun = vec3<f32>(3.0);\n\
         let sky = vec3<f32>(0.5);\n\
         let leaf = vec4f(0.1, 0.2, 0.05, 1.0);\n\
         let away = normalize(vec3<f32>(-0.6, 0.0, 0.8));\n\
         result[0] = vec4(leaf_scatter(away, away, to_sun, sun, sky, \
             leaf.rgb, 1.0), 0.0);\n\
         result[1] = vec4(leaf_scatter(-away, away, to_sun, sun, sky, \
             leaf.rgb, 1.0), 0.0);\n\
         result[2] = vec4(leaf_scatter(away, away, to_sun, vec3f(0.0), sky, \
             leaf.rgb, 1.0), 0.0);\n\
         result[3] = vec4(leaf_scatter(away, away, to_sun, sun, vec3f(0.0), \
             leaf.rgb, 1.0), 0.0);",
    );
    for (channel, t) in [0.1_f32, 0.2, 0.05].into_iter().enumerate() {
        // Facing away from the sun: the sun through the far face at its
        // cosine, and the sky behind, whatever the eye's angle.
        assert!(
            close(rows[0][channel], t * (3.0 * 0.6 + 0.5)),
            "away {channel}"
        );
        // Facing the sun: nothing of it passes; the sky behind still does.
        assert!(close(rows[1][channel], t * 0.5), "facing {channel}");
        // The sun's map gates the sun and not the sky.
        assert!(close(rows[2][channel], t * 0.5), "shadowed {channel}");
        assert!(close(rows[3][channel], t * 1.8), "no sky {channel}");
    }
}

#[test]
fn the_sheen_rises_from_its_reflectance_to_all_of_the_sky_at_grazing() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        2,
        "let n = vec3<f32>(0.0, 0.0, 1.0);\n\
         let square = vec3<f32>(0.0, 0.0, 1.0);\n\
         let oblique = normalize(vec3<f32>(0.0, 1.0, 1.0));\n\
         let grazing = vec3<f32>(0.0, 1.0, 0.0);\n\
         result[0] = vec4(sheen(n, square, 0.0), sheen(n, oblique, 0.0), sheen(n, grazing, 0.0), 0.0);\n\
         result[1] = vec4(sheen(n, square, 0.06), sheen(n, oblique, 0.06), sheen(n, grazing, 0.06), sheen(-n, square, 0.06));",
    );
    assert_eq!(rows[0], [0.0; 4], "no reflectance reflects nothing");
    let [square, oblique, grazing, behind] = rows[1];
    assert!(close(square, 0.06), "{square}");
    assert!(square < oblique && oblique < grazing, "{:?}", rows[1]);
    assert!(close(grazing, 1.0), "{grazing}");
    assert!(close(behind, 1.0), "a face turned away is grazing at most");
}

#[test]
fn the_crown_over_a_leaf_takes_its_share_of_the_sky_per_radius() {
    let Some(gpu) = common::gpu() else { return };
    // A crown of radii 2, 4 and 2 about (0, 5, 0), read straight up.
    let rows = evaluate(
        &gpu,
        2,
        "let c = vec3<f32>(0.0, 5.0, 0.0);\n\
         let r = vec3<f32>(2.0, 4.0, 2.0);\n\
         let up = vec3<f32>(0.0, 1.0, 0.0);\n\
         result[0] = vec4(crown_chord(vec3<f32>(0.0, 1.2, 0.0), up, c, r), \
             crown_chord(vec3<f32>(0.0, 5.0, 0.0), up, c, r), \
             crown_chord(vec3<f32>(0.0, 8.8, 0.0), up, c, r), \
             crown_chord(vec3<f32>(3.0, 5.0, 0.0), up, c, r));\n\
         result[1] = vec4(through_crown(1.9, 0.0), through_crown(1.0, 0.3), \
             through_crown(1.9, 0.3), through_crown(1.9, 1.0));",
    );
    let [under, centre, top, outside] = rows[0];
    // Under the crown the whole height stands over the leaf; at its centre
    // half of it; at its top almost none; beside it none.
    assert!(close(under, 1.95), "under {under}");
    assert!(close(centre, 1.0), "centre {centre}");
    assert!(close(top, 0.05), "top {top}");
    assert_eq!(outside, 0.0);
    let [none, half, most, all] = rows[1];
    assert_eq!(none, 1.0, "no shade takes nothing");
    assert!(close(half, 0.7) && close(most, 1.0 - 0.57), "{:?}", rows[1]);
    assert_eq!(
        all, 0.0,
        "a full shade over most of a diameter takes it all"
    );
}

#[test]
fn the_highlight_returns_at_most_its_fresnel_share_of_the_sun() {
    let Some(gpu) = common::gpu() else { return };
    // The lobe integrated over every direction the eye can take, weighted
    // by the eye's cosine and divided by pi: the share of the sun a surface
    // returns as its highlight, by reciprocity. A face at +z under a sun 27
    // degrees off it, seen square, oblique and at grazing, chalk and smooth.
    let rows = evaluate(
        &gpu,
        3,
        "let n = vec3<f32>(0.0, 0.0, 1.0);\n\
         let to_sun = normalize(vec3<f32>(0.0, 0.5, 1.0));\n\
         var views = array<vec3<f32>, 3>(n, normalize(vec3<f32>(0.0, 1.0, 1.0)), normalize(vec3<f32>(0.0, 5.0, 1.0)));\n\
         for (var r = 0; r < 2; r++) {\n\
             let roughness = select(0.95, 0.4, r == 1);\n\
             var row = vec4<f32>(0.0);\n\
             for (var i = 0; i < 90; i++) {\n\
                 let theta = (f32(i) + 0.5) * 0.017453292;\n\
                 for (var j = 0; j < 180; j++) {\n\
                     let phi = (f32(j) + 0.5) * 0.034906585;\n\
                     let to_eye = vec3<f32>(sin(theta) * cos(phi), sin(theta) * sin(phi), cos(theta));\n\
                     let h = highlight(n, to_sun, to_eye, 0.04, roughness);\n\
                     row.x += h.x * h.y * cos(theta) * sin(theta) * 0.017453292 * 0.034906585 / 3.14159265;\n\
                 }\n\
             }\n\
             for (var v = 0; v < 3; v++) {\n\
                 let h = highlight(n, to_sun, views[v], 0.04, roughness);\n\
                 row[v + 1] = h.x * h.y;\n\
             }\n\
             result[r] = row;\n\
         }\n\
         let mirror = normalize(vec3<f32>(0.0, -0.5, 1.0));\n\
         let none = highlight(n, to_sun, mirror, 0.0, 0.4);\n\
         result[2] = vec4(none.x, none.y, highlight(n, to_sun, mirror, 0.04, 0.4).y, highlight(n, to_sun, mirror, 0.04, 0.95).y);",
    );
    for (name, row) in [("chalk", rows[0]), ("smooth", rows[1])] {
        // The physical bound: over the hemisphere a dielectric returns a few
        // per cent of the sun and never more than its Fresnel share, where
        // the old lobes returned the gloss row's fraction of it outright.
        assert!(
            row[0] > 0.01 && row[0] <= 0.08,
            "{name} returns {} of the sun over the hemisphere",
            row[0]
        );
        // Toward the eye the lobe times its share is never more than the sun.
        assert!(
            row[1..].iter().all(|v| (0.0..=1.0).contains(v)),
            "{name}: {row:?}"
        );
    }
    let [none_x, none_y, smooth, chalk] = rows[2];
    assert_eq!(
        (none_x, none_y),
        (0.0, 0.0),
        "no reflectance mirrors nothing"
    );
    assert!(
        smooth > chalk,
        "a smooth lobe peaks above a chalk one: {smooth} {chalk}"
    );
}

#[test]
fn a_sunlit_floor_returns_light_to_the_leaf_underside() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        1,
        "let ground = vec3f(0.25,0.5,0.125);
         let open = leaf_light(vec3f(0),ground,vec3f(0),1.0,1.0,vec3f(2));
         let closed = leaf_light(vec3f(0),ground,vec3f(0),1.0,0.0,vec3f(2));
         result[0] = vec4f(open.below,closed.below.g + open.above.g);",
    );
    assert_eq!(rows[0], [0.5, 1.0, 0.25, 0.0]);
}

#[test]
fn aces_green_lift_tracks_relative_chroma_and_fades_to_black() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        5,
        r#"
        let samples = array<vec3f,5>(vec3f(0),vec3f(0.4),vec3f(0.34,0.4,0.1),
                                     vec3f(0.085,0.1,0.025),vec3f(0.032,0.058,0.016));
        for (var i=0u; i<5u; i++) {
            result[i] = vec4f(leaf_aces_diffuse(samples[i])-samples[i],0);
        }
    "#,
    );
    assert_eq!(rows[0], [0.; 4]);
    assert_eq!(rows[1], [0.; 4]);
    assert!(close(rows[2][1], 0.02));
    assert!(close(rows[3][1], 0.02));
    assert!(close(rows[4][1], 0.04));
}

#[test]
fn diffuse_return_needs_an_incident_field_and_preserves_sky_exposure() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        5,
        r#"
        let z = vec3f(0);
        let sky = vec3f(0.35,0.46,0.7);
        let sun = vec3f(1.5,1.44,1.35);
        let floor = vec3f(0.10,0.12,0.065);
        let scatter = leaf_bounce(vec3f(0.024,0.055,0.014),0.28,LEAF_TISSUE);
        let c = vec3f(0.024,0.055,0.014);
        result[0] = vec4f(leaf_fill(z,1.0,z,floor,scatter,0.3,c,0.04),0);
        result[1] = vec4f(leaf_fill(sky,1.0,z,floor,scatter,1.0,c,0.04),0);
        result[2] = vec4f(leaf_fill(sky,1.0,z,floor,scatter,0.0,c,0.04),0);
        result[3] = vec4f(leaf_fill(z,1.0,sun,floor,scatter,0.0,c,0.04),0);
        result[4] = vec4f(leaf_fill(sky,1.0,sun,floor,scatter,1.0,z,0.0),0);
    "#,
    );
    assert_eq!(rows[0], [0.; 4]);
    assert_eq!(rows[4], [0.; 4]);
    for i in 0..3 {
        assert!(rows[1][i] > rows[2][i]);
        assert!(rows[3][i] > 0.);
    }
    assert!(rows[3][1] > rows[3][0].max(rows[3][2]));
}

#[test]
fn backlit_lamina_uses_tint_as_colour_and_strength_as_peak() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        5,
        r#"
        let tints = array<vec4f,5>(vec4f(0.24,0.52,0.07,0.55),
            vec4f(0.54,0.064,0.023,0.61), vec4f(0.16,0.34,0.06,0.60),
            vec4f(0.08,0.20,0.05,0.04), vec4f(0,0,0,1));
        let depths = array<f32,5>(0.65,0.48,0.45,3.0,0.0);
        for (var i=0u; i<5u; i++) {
            let d = depths[i];
            let colour = leaf_optical_transmittance(tints[i],d/(1.0+d),0.5,false,0.0);
            result[i] = vec4f(colour,0);
        }
    "#,
    );
    for i in 0..3 {
        let peak = rows[i][..3].iter().copied().fold(0.0, f32::max);
        assert!((0.25..0.45).contains(&peak), "lamina {i}: {peak}");
    }
    assert!(rows[0][1] > rows[0][0] && rows[1][0] > rows[1][1]);
    assert!(rows[1][1] < rows[1][2], "red tissue must suppress green");
    assert!(rows[3][1] > 0. && rows[3][1] < 0.003);
    assert_eq!(rows[4], [0.; 4]);
}

#[test]
fn organic_per_blade_pose_warp_and_edge_cut_match_contracts_on_gpu() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        7,
        r#"
        let frame_a = vec4f(0.0, 0.08, 0.0, 0.01);
        let pivot_a = vec4f(-0.02, 0.02, 0.0, 0.2);
        let pivot_b = vec4f( 0.02, 0.06, 0.0, 0.8);
        let up = vec3f(0.0, 1.0, 0.0);
        let qa = leaf_blade_pose(
            frame_a,
            blade_seed(frame_a, pivot_a, vary_ch(42u, 1u), 1u),
            blade_seed(frame_a, pivot_a, vary_ch(42u, 2u), 2u),
            0.7, 0.4, 0.85, 0.6, 0.5, up, 1.0,
        );
        let qb = leaf_blade_pose(
            frame_a,
            blade_seed(frame_a, pivot_b, vary_ch(42u, 1u), 1u),
            blade_seed(frame_a, pivot_b, vary_ch(42u, 2u), 2u),
            0.7, 0.4, 0.85, 0.6, 0.5, up, 1.0,
        );
        let q_dormant = leaf_blade_pose(frame_a, vec2f(0.2, 0.8), vec2f(0.7, 0.3), 0.7, 0.4, 0.0, 0.6, 0.5, up, 1.0);
        let q_mir = leaf_blade_pose(frame_a, vec2f(0.5, 0.5), vec2f(0.5, 0.5), 0.0, 0.35, 0.8, 0.0, 0.6, vec3f(1.0, 0.0, 0.0), -1.0);
        let tip_mir_pre = leaf_qrot(q_mir, vec3f(0.0, 0.08, 0.0));
        let tip_mir = vec3f(-tip_mir_pre.x, tip_mir_pre.y, tip_mir_pre.z);
        let w = leaf_sdf_warp_coord(vec2f(0.5, 0.4), blade_seed(frame_a, pivot_a, vary_ch(42u, 4u), 4u), 0.85);
        let cut = leaf_edge_cut(vec2f(0.5, 0.75), 0.62, vec2f(0.01, 0.02), 0.85, 0.8);
        result[0] = qa;
        result[1] = qb;
        result[2] = q_dormant;
        result[3] = vec4f(w, cut, canopy_normal_weight(0.5, 0.0));
        result[4] = vec4f(canopy_normal_weight(0.5, 1.0), leaf_chirality(0.2, 0.8), leaf_chirality(0.2, 0.0), 0.0);
        result[5] = vec4f(tip_mir, 0.0);
        result[6] = vec4f(vary_ch(0u, 5u).x, vary_ch(1u, 5u).x, vary_ch(42u, 5u).x, vary_ch(12345u, 5u).x);
    "#,
    );
    let len_a = rows[0].iter().map(|v| v * v).sum::<f32>().sqrt();
    let len_b = rows[1].iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((len_a - 1.0).abs() < 1e-4 && (len_b - 1.0).abs() < 1e-4);
    assert!(
        rows[0]
            .iter()
            .zip(rows[1])
            .any(|(a, b)| (a - b).abs() > 1e-3),
        "sibling blades with identical axis but distinct pivots must get distinct poses"
    );
    assert_eq!(
        rows[2],
        [0.0, 0.0, 0.0, 1.0],
        "dormant form_var yields identity pose"
    );
    assert!((0.0..=1.0).contains(&rows[3][0]) && (-1.0..=1.0).contains(&rows[3][1]));
    assert!(
        rows[3][2] <= 0.62 + 1e-6,
        "edge cut must be strictly subtractive"
    );
    assert!(
        (rows[3][3] - 0.05).abs() < 1e-4,
        "close-up canopy_normal_weight fades to 10%"
    );
    assert!(
        (rows[4][0] - 0.5).abs() < 1e-4,
        "distant canopy_normal_weight preserves full bend"
    );
    assert_eq!(rows[4][1], -1.0);
    assert_eq!(rows[4][2], 1.0);
    assert!(
        rows[5][0] < -0.004,
        "mirrored blade with spray_up=+X must droop along -X, got {:?}",
        rows[5]
    );
    for (i, key) in [0u32, 1, 42, 12345].into_iter().enumerate() {
        let cpu_u = telperion_materials::inputs::vary_ch_u32(key, 5)[0];
        let gpu_u = rows[6][i];
        assert!(
            (cpu_u - gpu_u).abs() < 1e-6,
            "CPU/GPU vary_ch({key}, 5).x mismatch: cpu={cpu_u}, gpu={gpu_u}"
        );
        assert_eq!(
            telperion_materials::inputs::leaf_chirality_flip(key),
            gpu_u < 0.5,
            "CPU/GPU chirality flip parity mismatch for key {key}"
        );
    }
}

/// What a shoot under a pixel is lit by is the mean over the breadth the eye
/// sees of it, taken here one narrow strip at a time.
#[test]
fn a_thin_shoot_is_lit_as_the_mean_of_its_round() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        16,
        "for (var i = 0u; i < 16u; i++) {
            let turn = f32(i) * 0.41;
            let axis = normalize(vec3f(0.3, 1.0, 0.2));
            let eye = normalize(vec3f(1.0, 0.4, 0.3));
            let sun = normalize(vec3f(cos(turn), 0.5, sin(turn)));
            let mean = round_mean(0.003 * axis, eye, sun);
            let side = cross(axis, mean.xyz);
            var sum = 0.0;
            for (var k = 0u; k < 2000u; k++) {
                let u = (f32(k) + 0.5) / 1000.0 - 1.0;
                sum += max(dot(mean.xyz * sqrt(1.0 - u * u) + side * u, sun), 0.0);
            }
            result[i] = vec4f(mean.w, sum / 2000.0, dot(mean.xyz, axis), dot(mean.xyz, eye));
        }",
    );
    for (i, [mean, strips, along, toward]) in rows.into_iter().enumerate() {
        assert!((mean - strips).abs() < 2e-3, "{i}: {mean} for {strips}");
        assert!(along.abs() < 1e-5 && toward > 0.0, "{i}: {along}, {toward}");
    }
}

#[test]
fn crown_fill_keeps_lit_edges_and_separates_shaded_boughs() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        11,
        r#"
        let dark = crown_fill(1., 1., 0., 1.);
        let mid = crown_fill(.6, 1., 0., 1.);
        let lit = crown_fill(1., 1., 1., 1.);
        let outer = crown_fill(0., 1., 0., 1.);
        let bare = crown_fill(1., 0., 0., 1.);
        result[0] = vec4f(dark.open, mid.open, lit.open, outer.open);
        result[1] = vec4f(dark.neighbours, dark.through, bare.open, lit.through);
        result[2] = vec4f(dark.pigment, bare.neighbours);
        result[3] = vec4f(lit.pigment, outer.through);
        let neutral = vec4f(0., 0., .8, 1.2);
        result[4] = vec4f(tree_vitality(.1, neutral, dark.shade), 0.);
        result[5] = vec4f(tree_vitality(.1, neutral, lit.shade), 0.);
        result[6] = vec4f(tree_vitality(.1, vec4f(-.02,.02,.8,1.2), dark.shade), 0.);
        result[7] = vec4f(tree_vitality(.1, vec4f(-.02,.02,0.,0.), dark.shade), 0.);
        let partial = crown_fill(1., 1., .29, 1.);
        let z = vec3f(0.);
        let n = vec3f(0.,1.,0.);
        let mirrors = LeafMirrors(vec4f(0.), 0., 0., 0., 0.);
        let sun = vec3f(.29);
        let pigment = vec3f(.3,.5,.1);
        let sheltered = pigment * partial.pigment;
        result[10] = vec4f(leaf_reflected(n,n,n,z,z,pigment,sheltered,z,sun,z,z,z,
            mirrors,true,0.,1.,0.), 0.);
        result[8] = vec4f(leaf_reflected(n,n,n,sun,sun,pigment,sheltered,z,z,z,z,z,
            mirrors,true,0.,1.,0.), 0.);
        result[9] = vec4f(leaf_reflected(n,n,n,z,z,pigment,sheltered,sun,z,z,z,z,
            mirrors,true,0.,1.,0.), 0.);
        "#,
    );
    let [deep, middle, lit, outer] = rows[0];
    assert!(deep > 0. && deep < middle && middle < lit);
    assert!(close(lit, 1.) && close(outer, 1.));
    let [nearby, through, bare, lit_through] = rows[1];
    assert!(deep < through && through < nearby && nearby < 1.);
    assert!(close(bare, 1.) && close(lit_through, 1.));
    let [red, green, blue, bare_nearby] = rows[2];
    assert!(red < green && green < blue && blue < 1.);
    assert!(close(bare_nearby, 1.) && rows[3] == [1.; 4]);
    let [neutral, brightness, cool, _] = rows[4];
    assert!(brightness > 1. && close(neutral, brightness) && close(cool, brightness));
    assert!(rows[6][0] > brightness && rows[6][0] < rows[5][0]);
    assert!(rows[6][2] < brightness && rows[6][2] > rows[5][2]);
    assert!(rows[7][0] > 1. && close(rows[7][1], 1.) && rows[7][2] < 1.);
    for (i, pigment) in [0.3, 0.5, 0.1].into_iter().enumerate() {
        assert!(close(rows[8][i], 0.29 * pigment));
        assert!(rows[9][i] < rows[8][i]);
        assert!(close(rows[10][i], rows[8][i]));
    }
}

#[test]
fn a_thin_crown_only_screens_the_extra_sky_in_shade() {
    let Some(gpu) = common::gpu() else { return };
    let rows = evaluate(
        &gpu,
        2,
        r#"
        let overhead = crown_sky_occlusion(.15, .32);
        let thin = crown_fill(.85, .32, 0., 1.);
        result[0] = vec4f(crown_opening(.15, overhead, thin.shade, -1.),
                           crown_opening(.15, overhead, thin.shade, 1.),
                           crown_opening(.15, overhead, 0., -1.),
                           crown_opening(.15, crown_sky_occlusion(.15, .65), 1., -1.));
        result[1] = vec4f(crown_opening(0., crown_sky_occlusion(0., 1.), 1., -1.));
        "#,
    );
    let [away, toward, lit, dense] = rows[0];
    assert!(0. < away && away < toward && toward < 1.);
    assert!(close(lit, 1.) && close(dense, 1.) && close(rows[1][0], 1.));
}
