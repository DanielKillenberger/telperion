//! The plate network's own contracts: the mean the far path returns is the
//! mean the near path averages to, and one plate keeps one identity.
use crate::common;
use telperion_core::presets::Preset;

/// The plate rows measured, as `(name, cell scale, elongation, furrow width)`.
/// The two shipped ones are read from the presets rather than copied, so a row
/// the climb moves cannot leave this test asserting last round's field; the
/// third states a wide furrow outright, so the slopes the mean falls by are
/// exercised whatever the shipped rows happen to be.
/// Two widths beyond whatever the presets carry, so the curve the far path
/// rides is held at both ends of the row whether or not a shipped row uses it.
const SWEEP: [f32; 2] = [0.25, 0.6];

fn rows() -> Vec<(String, f32, f32, f32)> {
    let mut out = Vec::new();
    for (name, preset) in [
        ("oak", Preset::OregonWhiteOak),
        ("spruce", Preset::NorwaySpruce),
    ] {
        let m = preset.parameters().material;
        out.push((
            name.to_string(),
            m.plate_cell_scale as f32,
            m.plate_stretch as f32,
            m.plate_furrow_width as f32,
        ));
    }
    let (_, size, long, _) = out[0];
    for width in SWEEP {
        out.push((format!("a furrow of {width}"), size, long, width));
    }
    out
}

/// A wide sweep of the field at zero footprint, three profiles at a time:
/// the bare face, the face with its dome, and the face with its rim lifted.
/// `w` carries the plate's identity so the same pass can be read for it.
///
/// Sixteen slices of the network rather than one: a single slice estimates
/// the field's mean to about three hundredths, which is more than the
/// tolerance below, and it moves whenever a row moves the slice. The slice
/// changes with the axial index only, so neighbouring samples across a row
/// still sit on one plate, which is what the identity test reads.
const PROBE: &str = r#"
@group(0) @binding(0) var<storage, read_write> result: array<vec4<f32>>;
@group(0) @binding(1) var<uniform> settings: vec4<f32>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let across = f32(id.x % 128u) * (SIZE * 0.31);
    let along = f32(id.x / 128u) * (SIZE * (1.0 + LONG) * 0.30);
    let slice = 0.37 + f32((id.x / 128u) % 16u) * (SIZE * 1.7);
    let arc = vec2(across, slice) / 0.032;
    let bare = bark_plate_field(arc, along, 0.032, 1.0, vec2(0.0), vec2(0.5),
        vec4(SIZE, LONG, 0.0, 0.0), vec3(0.0, FURROW, 0.0));
    let domed = bark_plate_field(arc, along, 0.032, 1.0, vec2(0.0), vec2(0.5),
        vec4(SIZE, LONG, 1.0, 0.0), vec3(0.0, FURROW, 0.0));
    let lifted = bark_plate_field(arc, along, 0.032, 1.0, vec2(0.0), vec2(0.5),
        vec4(SIZE, LONG, 0.0, 1.0), vec3(0.0, FURROW, 0.0));
    result[id.x] = vec4(bare.relief, domed.relief, lifted.relief, bare.identity);
}
"#;

fn sample(size: f32, long: f32, furrow: f32) -> Vec<[f32; 4]> {
    sample_variant(size, long, furrow, true)
}

fn sample_variant(size: f32, long: f32, furrow: f32, smooth: bool) -> Vec<[f32; 4]> {
    sample_profile(size, long, furrow, smooth, if smooth { 0.0 } else { 1.0 })
}

fn sample_profile(size: f32, long: f32, furrow: f32, smooth: bool, shape: f32) -> Vec<[f32; 4]> {
    let probe = PROBE
        .replace(
            "    let across",
            "    u.plate_profile.x = settings.x;\n    let across",
        )
        .replace("SIZE", &format!("{size:?}"))
        .replace("LONG", &format!("{long:?}"))
        .replace("FURROW", &format!("{furrow:?}"));
    measure(&probe, smooth, shape)
}

fn measure(probe: &str, smooth: bool, shape: f32) -> Vec<[f32; 4]> {
    let source = format!(
        "{}\n{}\n{}",
        telperion_materials::wgsl::MATERIAL_MATH,
        telperion_materials::wgsl::CROWN_LIGHT,
        include_str!("../src/shaders/common.wgsl").replace(
            "@group(0) @binding(0) var<uniform> u: Uniforms;",
            "var<private> u: Uniforms;",
        )
    ) + include_str!("../src/shaders/chart.wgsl")
        + telperion_materials::wgsl::LENTICEL
        + telperion_materials::wgsl::BARK
        + telperion_materials::wgsl::PLATES
        + probe;
    // The layers of a pine's bark are a shader's own choice, and no plate of this.
    let source: String = source
        .split_inclusive('\n')
        .filter(|line| !line.trim_end().ends_with("// LAYER"))
        .collect();
    let source = source.replace(
        "const SMOOTH_BARK: bool = true;",
        &format!("const SMOOTH_BARK: bool = {smooth};"),
    );
    let module = wgpu::naga::front::wgsl::parse_str(&source)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
    wgpu::naga::valid::Validator::new(
        wgpu::naga::valid::ValidationFlags::all(),
        wgpu::naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
    let Some(gpu) = common::gpu() else {
        return Vec::new();
    };
    let shader = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("bark plate network"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
    let pipeline = gpu
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &shader,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
    // Cover more independent axial sites as authored cell sizes change;
    // retain the original mean-error bound rather than fit sampling noise.
    let count = 128 * 512u64;
    let bytes = count * 16;
    let output = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let settings = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("authored edge profile"),
        size: 16,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    gpu.queue
        .write_buffer(&settings, 0, bytemuck::cast_slice(&[shape, 0.0, 0.0, 0.0]));
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: output.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: settings.as_entire_binding(),
            },
        ],
    });
    let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor { label: None });
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
            label: None,
            timestamp_writes: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(count as u32 / 64, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &read, 0, bytes);
    gpu.submit([encoder.finish()]);
    let (send, recv) = std::sync::mpsc::channel();
    read.slice(..)
        .map_async(wgpu::MapMode::Read, move |r| send.send(r).unwrap());
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    recv.recv().unwrap().unwrap();
    let mapped = read.slice(..).get_mapped_range().unwrap();
    let rows: &[[f32; 4]] = bytemuck::cast_slice(&mapped);
    rows.to_vec()
}

#[test]
fn the_pinned_plate_mean_is_the_mean_the_field_averages_to() {
    check_mean(true);
}

#[test]
fn rough_plate_mean_matches_its_narrow_ragged_profile() {
    check_mean(false);
}

fn check_mean(smooth: bool) {
    // The far path returns bark_plate_mean() outright and the near path
    // averages to it. A drift between them is a step in brightness as a trunk
    // recedes, which no tolerance in the distance tests would explain.
    let source = telperion_materials::wgsl::PLATES;
    let pinned = |name: &str| {
        source
            .split_once(&format!("const {name} = "))
            .and_then(|(_, rest)| rest.split_once(';'))
            .map(|(value, _)| value.trim().parse::<f64>().unwrap())
            .unwrap_or_else(|| panic!("{name} is not pinned in plates.wgsl"))
    };
    // What the far path returns, from the six pinned numbers: a level and a
    // rate for each of face, dome and rim, the rate being how fast that level
    // falls away as the furrow floor widens.
    let profile = |name: &str| {
        pinned(&name.replace(
            "BARK_PLATE",
            if smooth { "BARK_PLATE" } else { "BARK_ROUGH" },
        ))
    };
    let model = |dome: f64, lift: f64, width: f64| {
        profile("BARK_PLATE_FACE") * (-profile("BARK_PLATE_FURROW_FACE") * width).exp()
            + dome * profile("BARK_PLATE_DOME") * (-profile("BARK_PLATE_FURROW_DOME") * width).exp()
            + lift * profile("BARK_PLATE_RIM") * (-profile("BARK_PLATE_FURROW_RIM") * width).exp()
    };
    // Preserve fn32's reference configurations for the unchanged smooth
    // profile. Shipped oak/spruce rows now select the rough profile in the
    // renderer and are checked by the companion test, not a synthetic
    // smooth-material combination that no shipped preset uses.
    let measured_rows = if smooth {
        vec![
            ("historical oak profile".into(), 0.084, 1.8, 0.0),
            ("historical spruce profile".into(), 0.028, 0.2, 0.0),
            ("a furrow of 0.25".into(), 0.084, 1.8, 0.25),
            ("a furrow of 0.6".into(), 0.084, 1.8, 0.6),
        ]
    } else {
        rows()
    };
    for (row, size, long, furrow) in measured_rows {
        let values = sample_variant(size, long, furrow, smooth);
        if values.is_empty() {
            return;
        }
        let mean = |channel: usize| {
            values.iter().map(|v| f64::from(v[channel])).sum::<f64>() / values.len() as f64
        };
        let (face, domed, lifted) = (mean(0), mean(1), mean(2));
        let width = f64::from(furrow);
        eprintln!(
            "{row} (furrow {furrow}): face {face:.4} model {:.4}, dome {:.4} model {:.4}, rim {:.4} model {:.4}",
            model(0.0, 0.0, width),
            domed - face,
            model(1.0, 0.0, width) - model(0.0, 0.0, width),
            lifted - face,
            model(0.0, 1.0, width) - model(0.0, 0.0, width)
        );
        let mut worst = Vec::new();
        for (name, measured, pin) in [
            ("a bare face", face, model(0.0, 0.0, width)),
            ("a domed face", domed, model(1.0, 0.0, width)),
            ("a lifted rim", lifted, model(0.0, 1.0, width)),
        ] {
            if (pin - measured).abs() > 0.02 {
                worst.push(format!("{name}: far {pin:.4} against {measured:.4}"));
            }
        }
        assert!(worst.is_empty(), "{row}: {}", worst.join("; "));
    }
}

#[test]
fn every_plate_carries_an_identity_of_its_own() {
    let (_, size, long, furrow) = rows()[0].clone();
    let values = sample(size, long, furrow);
    if values.is_empty() {
        return;
    }
    // One plate is one value. Neighbouring samples a millimetre apart are
    // almost always the same plate; samples a whole plate apart are not.
    let identity = |i: usize| f64::from(values[i][3]);
    let width = 128;
    let near = (0..values.len() - 1)
        .filter(|i| (i + 1) % width != 0)
        .filter(|&i| (identity(i) - identity(i + 1)).abs() < 1e-6)
        .count();
    let apart = (0..values.len() - 4)
        .filter(|i| (i + 4) % width > 3)
        .filter(|&i| (identity(i) - identity(i + 4)).abs() < 1e-6)
        .count();
    let spread = {
        let mean = values.iter().map(|v| f64::from(v[3])).sum::<f64>() / values.len() as f64;
        values
            .iter()
            .map(|v| (f64::from(v[3]) - mean).powi(2))
            .sum::<f64>()
            / values.len() as f64
    };
    eprintln!("identity: {near} adjacent pairs share a plate, {apart} at a plate's width, variance {spread:.4}");
    // The sweep steps a third of a plate at a time, so a neighbouring pair
    // usually sits on one plate and a pair four steps apart almost never
    // does. A hash of the position would share nothing at either distance.
    assert!(
        near > values.len() / 2,
        "a plate does not hold one identity across its own face: {near} of {}",
        values.len()
    );
    assert!(
        (apart as f64) < 0.5 * near as f64,
        "neighbouring plates carry the same identity: {apart} against {near}"
    );
    // A field of one value would pass both counts above and say nothing.
    assert!(
        spread > 0.05,
        "the identity does not vary: variance {spread}"
    );
}

#[test]
#[ignore = "explicit diagnostic for rough-profile integral calibration"]
fn inspect_rough_plate_means() {
    for (row, size, long, furrow) in rows() {
        let values = sample_variant(size, long, furrow, false);
        assert!(!values.is_empty(), "GPU needed for mean measurement");
        let mean =
            |c: usize| values.iter().map(|v| f64::from(v[c])).sum::<f64>() / values.len() as f64;
        eprintln!(
            "rough {row} width {furrow}: face {:.8} dome {:.8} rim {:.8}",
            mean(0),
            mean(1) - mean(0),
            mean(2) - mean(0)
        );
    }
}

#[test]
fn edge_shape_blends_continuously_and_is_independent_of_smooth_terms() {
    let (_, size, long, furrow) = rows()[0].clone();
    let rounded = sample_profile(size, long, furrow, false, 0.0);
    let chipped = sample_profile(size, long, furrow, false, 1.0);
    let half = sample_profile(size, long, furrow, false, 0.5);
    let smooth_enabled = sample_profile(size, long, furrow, true, 1.0);
    if rounded.is_empty() {
        return;
    }
    assert_eq!(rounded.len(), chipped.len());
    assert_eq!(half.len(), chipped.len());
    assert_eq!(smooth_enabled.len(), chipped.len());
    // Feed shape as runtime uniform data, as production does. Separate
    // constant-folded probes would measure compiler noise in the site hashes.
    for i in 0..rounded.len() {
        for c in 0..3 {
            assert!(
                (half[i][c] - 0.5 * (rounded[i][c] + chipped[i][c])).abs() < 1e-6,
                "profile row failed to interpolate at {i}/{c}: rounded {}, chipped {}, half {}",
                rounded[i][c],
                chipped[i][c],
                half[i][c]
            );
            assert!(
                (smooth_enabled[i][c] - chipped[i][c]).abs() < 1e-6,
                "smooth optimization changed the authored profile at {i}/{c}: {} vs {}",
                smooth_enabled[i][c],
                chipped[i][c]
            );
        }
    }
}

/// Birch and cherry curl but shed nothing. Their strips are drawn as they were
/// before `plateStretch` shaped every bark, when the row stood at 0 for them;
/// any other bark's patches are as long as its plates.
#[test]
fn a_strip_that_curls_on_unshed_bark_keeps_its_length() {
    let birch = Preset::SilverBirch.parameters().material;
    let cherry = Preset::YoshinoCherry.parameters().material;
    let oak = Preset::OregonWhiteOak.parameters().material;
    let mut sheds = birch.clone();
    sheds.bark_shedding = 0.5;
    for (m, before) in [
        (birch, 0.0),
        (cherry, 0.0),
        (oak.clone(), oak.plate_stretch),
        (sheds.clone(), sheds.plate_stretch),
    ] {
        let ridge = m.ridge_scale.max(0.002);
        let probe = format!(
            r#"
@group(0) @binding(0) var<storage, read_write> result: array<vec4<f32>>;
@group(0) @binding(1) var<uniform> settings: vec4<f32>;
fn patches(stretch: f32, id: u32) -> vec3f {{
    let turn = f32(id % 128u) * 0.0491;
    let along = f32(id / 128u) * 0.0173;
    return bark_plate_identity(vec2f(cos(turn), sin(turn)), along, 0.2, {ridge:?},
        vec2f(0.0005), vec4f({:?}, stretch, {:?}, {:?}), vec3f({:?}, {:?}, {:?}));
}}
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {{
    u.plate_profile.x = settings.x;
    let now = patches(bark_patch_stretch({:?}, {:?}, {:?}), id.x);
    let before = patches({before:?}, id.x);
    result[id.x] = vec4f(f32(all(bitcast<vec3u>(now) == bitcast<vec3u>(before))), now);
}}
"#,
            m.plate_cell_scale,
            m.plate_dome,
            m.plate_edge_lift,
            m.plate_identity,
            m.plate_furrow_width,
            m.peel_curl,
            m.plate_stretch,
            m.peel_curl,
            m.bark_shedding,
        );
        let rows = measure(&probe, true, m.plate_edge_shape as f32);
        assert!(rows.iter().all(|r| r[0] == 1.0), "a patch moved");
        let varied = rows.iter().any(|r| r[1..] != rows[0][1..]);
        assert!(rows.is_empty() || varied, "the probe read no patches");
    }
}

/// Furrows stand no steeper on thinner wood, from a shoot to a limb, whatever
/// the ridge: the slope `bark_surface` gives them before the light's own terms.
#[test]
fn furrows_open_as_the_wood_thickens() {
    for ridge in [0.004, 0.02, 0.04, 0.06] {
        let probe = format!(
            r#"
@group(0) @binding(0) var<storage, read_write> result: array<vec4<f32>>;
@group(0) @binding(1) var<uniform> settings: vec4<f32>;
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {{
    let radius = 0.002 + settings.x + f32(id.x) * 0.000004;
    let mature = wood_maturity(radius);
    let relief = mature * bark_relief(radius, {ridge:?});
    let shallow = bark_shallow(radius, {ridge:?}, mix(0.45, 1.0, mature));
    result[id.x] = vec4f(max(relief, shallow), radius, relief, shallow);
}}
"#
        );
        let rows = measure(&probe, true, 0.0);
        for pair in rows.windows(2) {
            assert!(
                pair[1][0] >= pair[0][0] - 1e-6,
                "ridge {ridge}: steeper at {} m than at {} m",
                pair[0][1],
                pair[1][1]
            );
        }
    }
}
