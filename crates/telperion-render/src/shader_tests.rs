//! Every shipped WGSL module parsed and validated on the CPU by naga, as the
//! device builds it: the composed source with its defines, every entry point,
//! under the capabilities the device is granted. A reserved word, a function
//! that can end without returning (fn-209 FRICTION.md: four locked GPU runs)
//! or a local that shadows a builtin (fn-248 FRICTION.md: `floor` in
//! `dress.wgsl`, `length` in `stations.wgsl`, a GPU run each) fails an
//! ordinary test before any GPU is asked for (fn-260 R1).
use std::path::Path;

/// What naga may accept: the capabilities wgpu grants a device asking for
/// the features `device.rs` asks for, on a WebGPU-compliant adapter.
fn capabilities() -> naga::valid::Capabilities {
    wgpu_naga_bridge::features_to_naga_capabilities(
        wgpu::Features::TIMESTAMP_QUERY,
        wgpu::DownlevelFlags::compliant(),
    )
}

pub(crate) fn check(name: &str, source: &str) -> Result<(), String> {
    let module = naga::front::wgsl::parse_str(source)
        .map_err(|e| format!("{name}: {}", e.emit_to_string(source)))?;
    let flags = naga::valid::ValidationFlags::all();
    naga::valid::Validator::new(flags, capabilities())
        .validate(&module)
        .map_err(|e| format!("{name}: {}", e.emit_to_string(source)))?;
    Ok(())
}

/// Every source the device builds: the drawing passes.
pub(crate) fn shipped() -> Vec<(&'static str, String)> {
    crate::shaders::all()
}

#[test]
fn every_shader_parses_and_validates() {
    let failed: Vec<String> = (shipped().iter())
        .filter_map(|(name, source)| check(name, source).err())
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

/// No WGSL file under `src` escapes the check: each is part of a source
/// it validates.
#[test]
fn every_shader_file_is_checked() {
    let all: Vec<String> = shipped().into_iter().map(|s| s.1).collect();
    let mut files = Vec::new();
    let mut open = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(dir) = open.pop() {
        for entry in std::fs::read_dir(dir).expect("readable").flatten() {
            let path = entry.path();
            if path.is_dir() {
                open.push(path);
            } else if path.extension().is_some_and(|e| e == "wgsl") {
                files.push(path);
            }
        }
    }
    let unchecked: Vec<String> = (files.iter())
        .filter(|f| {
            let text = std::fs::read_to_string(f).expect("readable");
            !all.iter().any(|s| s.contains(&text))
        })
        .map(|f| f.display().to_string())
        .collect();
    assert!(
        unchecked.is_empty(),
        "not in any checked source: {unchecked:?}"
    );
}

/// Each fixture fails the check, and the same function without its fault
/// passes it, so the fault is what fails.
#[test]
fn a_faulty_fixture_fails_the_check() {
    for (fault, faulty, sound) in [
        (
            "a reserved word",
            "fn f() { let target = 1u; }",
            "fn f() { let aim = 1u; }",
        ),
        (
            "a missing return",
            "fn f(x: u32) -> u32 { if x > 0u { return 1u; } }",
            "fn f(x: u32) -> u32 { if x > 0u { return 1u; } return 0u; }",
        ),
        (
            "a local shadowing `floor`",
            "fn f(x: f32) -> f32 { let floor = x; return floor(x) + floor; }",
            "fn f(x: f32) -> f32 { let low = x; return floor(x) + low; }",
        ),
        (
            "a local shadowing `length`",
            "fn f(v: vec3f) -> f32 { var length = 1.0; return length(v) * length; }",
            "fn f(v: vec3f) -> f32 { var scale = 1.0; return length(v) * scale; }",
        ),
    ] {
        let refused = check(fault, faulty).expect_err(fault);
        println!("{refused}");
        assert!(
            check(fault, sound).is_ok(),
            "{fault}: the sound twin failed"
        );
    }
}

/// The storage buffers a stage binds past the device's per-stage limit,
/// the one `Gpu::request` asks for (WebGPU's default 8, within Chrome's
/// 16; fn-237 R14, fn-266 FRICTION.md). A drawing pipeline's layout holds
/// what its entry uses.
fn storage_over_limit(name: &str, source: &str) -> Option<String> {
    let module = naga::front::wgsl::parse_str(source).ok()?;
    let flags = naga::valid::ValidationFlags::all();
    let info = naga::valid::Validator::new(flags, capabilities())
        .validate(&module)
        .ok()?;
    let storage: Vec<_> = (module.global_variables.iter())
        .filter(|(_, g)| matches!(g.space, naga::AddressSpace::Storage { .. }))
        .map(|(h, _)| h)
        .collect();
    let limit = wgpu::Limits::default().max_storage_buffers_per_shader_stage as usize;
    let counts = (module.entry_points.iter().enumerate()).map(|(i, e)| {
        let used = info.get_entry_point(i);
        (
            e.name.clone(),
            storage.iter().filter(|&&h| !used[h].is_empty()).count(),
        )
    });
    let over: Vec<String> = counts
        .filter(|(_, n)| *n > limit)
        .map(|(at, n)| format!("{name} {at}: {n} storage buffers, the limit is {limit}"))
        .collect();
    (!over.is_empty()).then(|| over.join("\n"))
}

#[test]
fn every_shader_holds_the_storage_buffer_limit() {
    let over: Vec<String> = (crate::shaders::all().into_iter())
        .filter_map(|(name, source)| storage_over_limit(name, &source))
        .collect();
    assert!(over.is_empty(), "{}", over.join("\n"));
    let limit = wgpu::Limits::default().max_storage_buffers_per_shader_stage as usize;
    let module = |n: usize| {
        let globals: String = (0..n)
            .map(|i| {
                format!("@group(0) @binding({i}) var<storage, read_write> b{i}: array<u32>;\n")
            })
            .collect();
        let uses: String = (0..n).map(|i| format!("b{i}[0] = 1u;")).collect();
        format!("{globals}@compute @workgroup_size(1) fn main() {{ {uses} }}")
    };
    assert!(storage_over_limit("at the limit", &module(limit)).is_none());
    assert!(storage_over_limit("past it", &module(limit + 1)).is_some());
}

/// Every shipped source written to `SHADERS=<dir>`, one file a source,
/// for a browser's compiler to check (fn-212 task 10: Tint refuses some
/// WGSL naga accepts). `cargo test --profile ci -p telperion-render
/// dump_shaders -- --ignored`.
#[test]
#[ignore]
fn dump_shaders() {
    let dir = std::path::PathBuf::from(std::env::var("SHADERS").expect("SHADERS: a directory"));
    std::fs::create_dir_all(&dir).unwrap();
    for (k, (name, source)) in shipped().iter().enumerate() {
        let file = format!("{k:02}-{}.wgsl", name.replace(' ', "-"));
        std::fs::write(dir.join(file), source).unwrap();
    }
}

/// Every shipped module through Tint itself, the WGSL compiler in Chrome
/// (Dawn's `tint`, `--format spirv` an entry, as Dawn makes a pipeline on
/// Vulkan), for what naga accepts and Chrome refuses (fn-237 R14): a NaN
/// constant, a barrier under non-uniform control, `|` beside `<<` without
/// parentheses. A release check, since the binary is fetched, not built
/// (docs/gpu-tests.md): `TINT=<dawn>/bin/tint cargo test --profile ci -p
/// telperion-render every_shader_passes_tint -- --ignored`.
#[test]
#[ignore = "release check: Tint itself, TINT=<Dawn's tint>"]
fn every_shader_passes_tint() {
    let tint = std::env::var("TINT").expect("TINT: Dawn's tint binary (docs/gpu-tests.md)");
    let dir = std::env::temp_dir().join(format!("telperion-tint-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let refused = |name: &str, source: &str| -> Vec<String> {
        let file = dir.join(format!("{}.wgsl", name.replace(' ', "-")));
        std::fs::write(&file, source).unwrap();
        let module = naga::front::wgsl::parse_str(source).expect("naga parses it");
        (module.entry_points.iter())
            .filter_map(|e| {
                let out = std::process::Command::new(&tint)
                    .args(["--format", "spirv", "-o", "/dev/null", "--ep", &e.name])
                    .arg(&file)
                    .output()
                    .expect("TINT runs");
                let said = String::from_utf8_lossy(&out.stderr);
                (!out.status.success()).then(|| format!("{name} {}: {said}", e.name))
            })
            .collect()
    };
    let head = "@group(0) @binding(0) var<storage, read_write> grid: array<u32>;\n";
    for (fault, faulty, sound) in [
        (
            "a NaN constant",
            "fn main() { grid[0] = bitcast<u32>(bitcast<f32>(0x7fc00000u)); }",
            "fn main() { grid[0] = bitcast<u32>(bitcast<f32>(0x3f800000u)); }",
        ),
        (
            "a barrier under a storage bound",
            "fn main() { for (var i = 0u; i < grid[1]; i++) { workgroupBarrier(); } }",
            "fn main() { for (var i = 0u; i < 4u; i++) { workgroupBarrier(); } }",
        ),
        (
            "or beside shift",
            "fn main() { grid[0] = grid[1] | grid[2] << 2u; }",
            "fn main() { grid[0] = grid[1] | (grid[2] << 2u); }",
        ),
    ] {
        let entry = "@compute @workgroup_size(64) ";
        let faulty = refused(fault, &format!("{head}{entry}{faulty}"));
        assert_eq!(faulty.len(), 1, "{fault}: Tint did not refuse it");
        assert!(
            refused(fault, &format!("{head}{entry}{sound}")).is_empty(),
            "{fault}: the sound twin"
        );
    }
    let failed: Vec<String> = (shipped().iter())
        .flat_map(|(name, source)| refused(name, source))
        .collect();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(failed.is_empty(), "Tint refuses:\n{}", failed.join("\n"));
}

/// The stroke's four numbers are the CPU reference's: `ribbon_width` and
/// `Curve::tessellate` draw one footprint.
#[test]
fn the_ribbon_stroke_is_the_cpu_references() {
    let [thin, wide, from, at] = telperion_core::surface::STROKE;
    let line = format!("const STROKE: vec4f = vec4f({thin:?}, {wide:?}, {from:?}, {at:?});");
    let source = include_str!("shaders/ribbon.wgsl");
    assert!(source.contains(&line), "{line}");
    // No width is written beside them.
    let body = source.split("fn ribbon_width").nth(1).unwrap();
    assert!(!body.contains("0.46") && !body.contains("0.54"));
}

#[test]
fn dormant_hero_has_no_maturity_transport_or_bark_calls() {
    for smooth in [true, false] {
        let dormant = crate::shaders::wood(smooth);
        let active = crate::shaders::wood_variant(smooth, true);
        assert!(!dormant.contains("in.maturity"));
        assert!(!dormant.contains("@location(7) maturity"));
        assert!(active.contains("in.maturity"));
        for sites in [false, true] {
            assert!(!crate::shaders::curve(sites, false).contains("ring_maturity"));
        }
        assert!(crate::shaders::curve(true, true).contains("pack_maturity(normal.x"));
    }
}

#[test]
fn cambial_maturity_survives_axis_normals_and_material_filtering() {
    use crate::Gpu;
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let emit = include_str!("shaders/curve_emit.wgsl");
    let pack = &emit[emit.find("fn pack_maturity(").unwrap()..];
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let code = id.x % 128u;
    let axis = array(vec3f(0,1,0),vec3f(0,0,1),vec3f(-1,0,0),vec3f(1,0,0))[id.x/128u];
    let x = pack_maturity(axis.x, f32(code)/127.0);
    let p = vec3f(0.5);
    let w = f32(code)/127.0;
    let phase = compression_phase(p,w);
    let groove = bark_compression(phase,w,0.01,0.04,-1.0).z;
    let filtered = bark_compression(phase, 0.5, 0.5, 0.04, -1.0).z + bark_boss(p,0.30,true);
    result[id.x] = vec4f(x, distance(axis, vec3f(x,axis.yz)), groove, filtered);

    // Probe both sides of the old noise lattice boundary in the second
    // projection, at a range of radii, heights and fillet positions.
    let z = 0.13*f32(10u+id.x/16u)/0.41;
    let q = vec3f(0.1+0.025*f32(id.x%16u),0.0,z);
    let epsilon = vec3f(0.0,0.00001,0.0);
    let a = bark_compression(compression_phase(q-epsilon,w),w,0.01,0.04,-1.0);
    let b = bark_compression(compression_phase(q+epsilon,w),w,0.01,0.04,-1.0);
    let top = bark_compression(phase,w,0.01,0.04,1.0);
    result[id.x+512u] = vec4f(abs(a-b),top.z);
}
"#;
    let source = [
        telperion_materials::wgsl::MATERIAL_MATH,
        telperion_materials::wgsl::CAMBIAL_SKIN,
        pack,
        probe,
    ]
    .join("\n");
    let raw = probe_rows(&gpu, source);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let (rows, checks) = rows.split_at(512);
    for (i, &[x, error, valley, filtered]) in rows.iter().enumerate() {
        let [dx, dy, depth, top] = checks[i];
        assert!(dx < 0.05 && dy < 0.05 && depth < 0.005, "{:?}", checks[i]);
        assert!(top <= 0.2 * valley + 1e-6);
        assert!(x.is_normal() && error < 0.001);
        assert_eq!(x.to_bits() & 127, i as u32 % 128);
        assert_eq!(filtered, 0.);
        if matches!(i % 128, 0 | 127) {
            assert_eq!(valley, 0.);
        }
    }
    assert!(rows.iter().any(|v| v[2] > 0.7));
}

#[cfg(not(target_arch = "wasm32"))]
fn probe_rows(gpu: &crate::Gpu, source: String) -> Vec<u8> {
    use crate::{buffer, shaders};
    let shader = shaders::module(gpu, "material probe", source);
    let pipeline = gpu
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("material probe"),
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
        "material probe",
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        1024 * 16,
    );
    let output = held.unwrap();
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: output.buffer().as_entire_binding(),
        }],
    });
    let mut encoder = gpu.encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(8, 1, 1);
    }
    gpu.submit([encoder.finish()]);
    buffer::read(gpu, &output).unwrap()
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn exfoliation_filters_age_and_keeps_lift_on_the_older_side() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
fn tissue(azimuth:f32, along:f32, radius:f32, pixel:f32, lift:f32) -> PeelResponse {
    let arc = radius * vec2f(cos(azimuth),sin(azimuth));
    return peel_response(arc, along, radius, vec2f(pixel), vec3f(0.0),
        vec4f(1,0,0,1), vec4f(0,1,0,1), vec4f(0,0,1,0), vec4f(0.05,3,lift,0.02));
}
@compute @workgroup_size(64)
fn probe(@builtin(global_invocation_id) id: vec3u) {
    let z = f32(id.x)*0.021;
    let a = tissue(0.0,z,0.23,0.0001,1.0);
    let b = tissue(6.2831853,z,0.23,0.0001,1.0);
    let flat = tissue(0.0,z,0.23,0.0001,0.0);
    let far = tissue(0.0,z,0.23,0.5,1.0);
    let fine = tissue(0.0,z,0.01,0.0001,1.0);
    result[id.x] = vec4f(a.fresh, length(a.slope), a.shadow, distance(a.pigment,b.pigment));
    result[id.x+512u] = vec4f(far.fresh, length(far.slope)+far.shadow,
        length(flat.slope)+flat.shadow, fine.amount);
}
"#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = probe_rows(&gpu, source);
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

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn exfoliation_clusters_by_specimen_and_fades_the_outer_skin_on_fresh_tissue() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
fn exposure(z:f32, phase:f32) -> f32 {
    return peel_response(vec2f(0.23,0), z, 0.23, vec2f(0.0001), vec3f(0.0),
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
    let raw = probe_rows(&gpu, source.clone());
    assert_eq!(raw, probe_rows(&gpu, source));
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let samples = &rows[..512];
    assert!(samples.iter().filter(|v| (v[0] - v[1]).abs() > 0.2).count() > 80);
    assert!(samples
        .windows(10)
        .any(|w| w.iter().all(|v| v[0] == 0.0 && v[2] == 1.0)));
    assert!(samples.iter().any(|v| v[0] > 0.75 && v[2] < 0.05));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn exfoliation_keeps_fibres_inside_equal_colour_sheets_and_filters_them_at_distance() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let probe = r#"
@group(0) @binding(0) var<storage,read_write> result: array<vec4f>;
fn face(arc:vec2f, along:f32, pixel:f32) -> f32 {
    let grey = vec4f(0.4,0.4,0.4,1.0);
    let t = peel_response(arc, along, 0.23, vec2f(pixel), grey.rgb,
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
    let raw = probe_rows(
        &gpu,
        [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n"),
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

#[cfg(not(target_arch = "wasm32"))]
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
    let t = peel_response(vec2f(0.25,0), 0.68, 0.25, vec2f(0.0001), old,
        vec4f(red,1),vec4f(green,x),vec4f(blue,0),vec4f(0.02 + 0.08*x,16*x,1,0.02));
    result[id.x] = vec4f(peel_pigment(age,red,green,blue,old), t.amount);
    result[id.x + 512u] = vec4f(t.pigment, t.fresh);
}
"#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = probe_rows(&gpu, source.clone());
    assert_eq!(raw, probe_rows(&gpu, source));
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

fn compute_probe(gpu: &crate::Gpu, source: String, groups: u32, rows: u64) -> Vec<u8> {
    use crate::{buffer, shaders};
    let shader = shaders::module(gpu, "probe", source);
    let pipeline = gpu
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("probe"),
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
        "probe",
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        rows * 16,
    );
    let output = held.unwrap();
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: output.buffer().as_entire_binding(),
        }],
    });
    let mut encoder = gpu.encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(groups, 1, 1);
    }
    gpu.submit([encoder.finish()]);
    buffer::read(gpu, &output).unwrap()
}

mod fruit;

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
        assert!(!source.contains(".shedding["));
    }
    assert!(!shaders::forest_wood().contains("fn bark_network("));
    for source in [shaders::peeling_wood(true), shaders::forest_finish(true)] {
        assert!(source.contains("peel = peel_response("));
        assert!(source.contains(".shedding["));
    }
}
