//! Every shipped WGSL module parsed and validated on the CPU by naga, as the
//! device builds it: the composed source with its defines, every entry point,
//! under the capabilities the device is granted. A reserved word, a function
//! that can end without returning (fn-209 FRICTION.md: four locked GPU runs)
//! or a local that shadows a builtin (fn-248 FRICTION.md: `floor` in
//! `dress.wgsl`, `length` in `stations.wgsl`, a GPU run each) fails an
//! ordinary test before any GPU is asked for (fn-260 R1).
use std::path::Path;
use telperion_materials::shipped::remark;

mod brackets;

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
    brackets::check(source).map_err(|e| format!("{name}: {e}"))?;
    let flags = naga::valid::ValidationFlags::all();
    naga::valid::Validator::new(flags, capabilities())
        .validate(&module)
        .map_err(|e| format!("{name}: {}", e.emit_to_string(source)))?;
    Ok(())
}

/// Every source the device builds: the drawing passes.
pub(crate) fn shipped() -> Vec<(&'static str, String)> {
    let all = crate::shaders::all().into_iter();
    all.map(|(name, source)| (name, crate::shaders::handed(source)))
        .collect()
}

/// A tree that flowers and bears no cone pays for none: the cones' lines in
/// its shader cost a cherry 0.7 % of its frame.
#[test]
fn only_cones_carry_the_cones_shader() {
    use telperion_core::foliage::Develops;
    let bears = |own| crate::shaders::foliage_variant(own).contains("cone_state(");
    assert_eq!(
        [Develops::Not, Develops::Stage, Develops::Cone].map(bears),
        [false, false, true]
    );
}

#[test]
fn every_shader_parses_and_validates() {
    let failed: Vec<String> = (shipped().iter())
        .filter_map(|(name, source)| check(name, source).err())
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

/// The program holds no shader's comments: every file comes in by `wgsl!`.
#[test]
fn no_shader_ships_its_comments() {
    for (name, source) in crate::shaders::all() {
        let told = source.lines().find(|l| remark(l.as_bytes()));
        assert_eq!(told, None, "{name} is read by `include_str!`");
    }
}

/// No WGSL file under `src` escapes the check: each is part of a source
/// it validates, both as a cut tree reads it and as any other does.
#[test]
fn every_shader_file_is_checked() {
    let all: Vec<String> = crate::shaders::all().into_iter().map(|s| s.1).collect();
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
            let lines = text.split_inclusive('\n');
            let text: String = lines.filter(|l| !remark(l.as_bytes())).collect();
            let forms = ["// CUT", "// WHOLE"].map(|mark| crate::shaders::without(&text, mark));
            // The wood leaves a place for how a limb meets its bearer, which
            // has files of its own: what stands before and after it is found
            // in that order in one source.
            let holds = |source: &str, form: &str| {
                (form.split("    LIMB_AND_BEARER;\n"))
                    .try_fold(source, |rest, part| Some(rest.split_once(part)?.1))
                    .is_some()
            };
            !(forms.iter()).all(|form| all.iter().any(|source| holds(source, form)))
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
        (
            "or beside shift",
            "fn f(a: u32, b: u32) -> u32 { return a | b << 16u; }",
            "fn f(a: u32, b: u32) -> u32 { return a | (b << 16u); }",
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
            assert!(!crate::shaders::curve(sites, false, false).contains("ring_maturity"));
        }
        assert!(crate::shaders::curve(true, true, false).contains("pack_maturity(normal.x"));
    }
}

#[test]
fn cambial_maturity_survives_axis_normals_and_material_filtering() {
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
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
    let raw = compute_probe(&gpu, source, 8, 1024);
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

/// The flags of a ring's record share a word with the number of its saw, so
/// each has a bit of its own below it, and every saw a buffer of section rows
/// holds has its number above them.
#[test]
fn a_rings_flags_have_a_bit_each_below_its_saw() {
    let walk = include_str!("shaders/curve_walk.wgsl");
    let flags = &walk[walk.find("// Record flags").unwrap()..walk.find("const SAW_SHIFT").unwrap()];
    let value = |line: &str| line.split_once("u32 = ")?.1.split_once('u')?.0.parse().ok();
    let flags: Vec<u32> = flags.lines().filter_map(value).collect();
    let shift = walk.split_once("const SAW_SHIFT: u32 = ").unwrap().1;
    let shift: u32 = shift.split_once('u').unwrap().0.parse().unwrap();
    assert!(flags.len() > 8 && flags.iter().all(|f| f.is_power_of_two()));
    // An aerial root's, 256, is written where it is set.
    let all = flags.iter().sum::<u32>() + 256;
    assert_eq!(all, (1 << shift) - 1, "{flags:?}");
    // The rows of the 128 MiB every adapter binds, two to a saw.
    let rows = (128 << 20) / (4 * telperion_core::surface::SECTION_FLOATS as u32);
    assert!((rows / 2).leading_zeros() >= shift, "{rows} rows");
}

/// Dead wood is never read as a young shoot, whatever its girth and its
/// family's, and keeps its own radius for its shadow. Living wood is read as
/// it was.
#[test]
fn dead_wood_is_never_young() {
    let gpu = match pollster::block_on(crate::Gpu::request(None)) {
        Ok(gpu) => gpu,
        Err(error) => return println!("skipped: {error}"),
    };
    let collar = include_str!("shaders/collar.wgsl");
    let dead = &collar[collar.find("fn dead_wood(").unwrap()..];
    let probe = r#"
        @group(0) @binding(0) var<storage, read_write> out: array<vec4f>;
        @compute @workgroup_size(64) fn probe(@builtin(global_invocation_id) id: vec3u) {
            let radius = 0.0002 * exp2(f32(id.x % 32u) * 0.5);
            let shoot = array(0.0, 0.005, 0.03, 0.06, 0.2, 0.7, 1.3, 2.0)[(id.x / 32u) % 8u];
            let word = dead_wood(radius);
            let alive = bark_charts(vec2f(0.0), radius, shoot).child.z;
            out[id.x] = vec4f(
                bark_youth(bark_charts(vec2f(0.0), word, shoot).child.z, shoot),
                wood_radius(word) - radius,
                alive - radius,
                bark_youth(alive, shoot));
        }
    "#;
    let source = [
        telperion_materials::wgsl::MATERIAL_MATH,
        include_str!("shaders/chart.wgsl"),
        dead,
        probe,
    ]
    .join("\n");
    let raw = compute_probe(&gpu, source, 4, 256);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    assert!(rows.iter().all(|r| r[..3] == [0.0; 3]), "{rows:?}");
    assert!(rows.iter().any(|r| r[3] == 1.0));
}

/// Value noise reads each lattice corner from the cells on both sides of it. A
/// device's compiler may round the neighbour's place otherwise than the cell's
/// own, and the hash turns the last bit into another value: a level line across
/// the bark. Both sides of 8,192 cell edges, up to 300 cells along.
#[test]
fn bark_noise_does_not_step_from_one_cell_to_the_next() {
    let gpu = match pollster::block_on(crate::Gpu::request(None)) {
        Ok(gpu) => gpu,
        Err(error) => return println!("skipped: {error}"),
    };
    let probe = r#"
        @group(0) @binding(0) var<storage, read_write> out: array<vec4f>;
        @compute @workgroup_size(64) fn probe(@builtin(global_invocation_id) id: vec3u) {
            let x = f32(id.x % 28u) - 13.5;
            let edge = f32(1u + id.x / 28u);
            let below = vec2f(x, edge - 0.00005);
            let above = vec2f(x, edge + 0.00005);
            out[id.x] = vec4f(
                abs(bark_noise2(below) - bark_noise2(above)),
                abs(bark_noise(below.y) - bark_noise(above.y)),
                abs(cork_filtered(below, vec2f(0.0)).x - cork_filtered(above, vec2f(0.0)).x),
                bark_noise2(below));
        }
    "#;
    let source = [telperion_materials::wgsl::MATERIAL_MATH, probe].join("\n");
    let raw = compute_probe(&gpu, source, 128, 8192);
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&raw);
    let worst = |i: usize| rows.iter().map(|r| r[i]).fold(0.0, f32::max);
    assert!(rows.iter().any(|r| r[3] > 0.7), "the noise was not drawn");
    let steps = [worst(0), worst(1), worst(2)];
    assert!(steps.iter().all(|&s| s < 1e-3), "steps of {steps:?}");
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

#[cfg(not(target_arch = "wasm32"))]
mod ages;
#[cfg(not(target_arch = "wasm32"))]
mod exfoliation;
mod fruit;
#[cfg(not(target_arch = "wasm32"))]
mod leaf_light;
