//! What every device-backed test file needs: a device, or a printed reason and
//! a test that does not run. A machine without a GPU is not a failing build.
use telperion_render::{Gpu, RenderError};

/// A device, or `None` with the reason printed. Every device-backed assertion
/// hangs off this; a refusal that is not about the hardware still fails.
pub fn gpu() -> Option<Gpu> {
    match pollster::block_on(Gpu::request(None)) {
        Ok(gpu) => Some(gpu),
        Err(error @ (RenderError::WebGpuUnavailable(_) | RenderError::FallbackOnly { .. })) => {
            println!("skipped: {error}");
            None
        }
        Err(error) => panic!("the device was there and still refused: {error}"),
    }
}

/// The ordinary tree's dressing on a young engine beech: the tree a test
/// that drew the ordinary preset draws since the engine grows stage 2 and
/// a preset with no engine species is refused (fn-198).
#[allow(dead_code)]
pub fn ordinary() -> telperion_core::Family {
    use telperion_core::presets::Preset;
    let mut family = Preset::Ordinary.parameters();
    family.age = 40.0;
    family
}

/// The sun's map fitted to `casters` under a sun at (azimuth, elevation).
fn sun_map(
    (sun_azimuth, sun_elevation): (f64, f64),
    casters: &[telperion_core::surface::Bounds],
) -> telperion_render::SunLight {
    let row = telperion_render::SceneRow {
        sun_azimuth,
        sun_elevation,
        ..telperion_render::SceneRow::default()
    };
    telperion_render::sun_light(&row, casters)
}

/// The world size of the larger texel axis of the sun's map fitted to
/// `casters`, the size its shaders read (`Light::texel_size`), in metres.
#[allow(dead_code)]
pub fn texel_size(sun: (f64, f64), casters: &[telperion_core::surface::Bounds]) -> f64 {
    sun_map(sun, casters).texel_size
}

/// Metres of ground one texel of the sun's map covers along each of its two
/// axes, fitted to `casters` under a sun at (azimuth, elevation): the axis
/// across the sun as it is, the one up the sun's view stretched over the
/// ground by the sun's elevation.
#[allow(dead_code)]
pub fn ground_texels(sun: (f64, f64), casters: &[telperion_core::surface::Bounds]) -> [f64; 2] {
    let m = sun_map(sun, casters).view_projection.map(f64::from);
    // Each clip axis's row of the matrix is its world axis over half the
    // map's extent along it.
    let texel = |r: usize| {
        2.0 / m[r].hypot(m[4 + r]).hypot(m[8 + r]) / f64::from(telperion_render::SUN_RESOLUTION)
    };
    [texel(0), texel(1) / sun.1.to_radians().sin()]
}

/// How much coarser the sun's map is fitted to `casters` and the person's
/// box than to `casters` alone: the larger of its two axes' ratios of ground
/// per texel.
#[allow(dead_code)]
pub fn coarsened(
    sun: (f64, f64),
    casters: &[telperion_core::surface::Bounds],
    person: telperion_core::surface::Bounds,
) -> f64 {
    let alone = ground_texels(sun, casters);
    let mut all = casters.to_vec();
    all.push(person);
    let with = ground_texels(sun, &all);
    (with[0] / alone[0]).max(with[1] / alone[1])
}

/// The box a person's body points stand in.
#[allow(dead_code)]
pub fn box_of(points: &[telperion_core::math::Vec3]) -> telperion_core::surface::Bounds {
    let (mut min, mut max) = (points[0], points[0]);
    for p in points {
        min = telperion_core::math::Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
        max = telperion_core::math::Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
    }
    telperion_core::surface::Bounds { min, max }
}

/// The CPU wood surface `mesh::build` makes beside the curve; the renderer
/// itself no longer builds one (fn-351), so only a test that reads the
/// core's wood asks for it.
#[allow(dead_code)]
pub fn surface(tree: &telperion_core::mesh::TreeMesh) -> &telperion_core::surface::SurfaceMesh {
    tree.wood
        .as_ref()
        .expect("mesh::build makes the wood surface")
}

/// Runs `main` of `source` once per input: inputs at binding 0, one result
/// each at binding 1.
#[allow(dead_code)]
pub fn compute(gpu: &Gpu, source: &str, inputs: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let size = std::mem::size_of_val(inputs) as u64;
    let buffer = |usage| {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage,
            mapped_at_creation: false,
        })
    };
    let read = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST);
    let written = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let back = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    gpu.queue
        .write_buffer(&read, 0, bytemuck::cast_slice(inputs));
    let module = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
    let pipeline = gpu
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: read.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: written.as_entire_binding(),
            },
        ],
    });
    let mut encoder = gpu.encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(inputs.len() as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&written, 0, &back, 0, size);
    gpu.submit([encoder.finish()]);
    back.slice(..)
        .map_async(wgpu::MapMode::Read, Result::unwrap);
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    let mapped = back.slice(..).get_mapped_range().unwrap();
    bytemuck::cast_slice(&mapped).to_vec()
}

/// A scene of nothing but its sun: no sky, no ground, no haze.
#[allow(dead_code)]
pub fn unlit() -> telperion_render::SceneRow {
    telperion_render::SceneRow {
        sky_zenith_red: 0.0,
        sky_zenith_green: 0.0,
        sky_zenith_blue: 0.0,
        sky_horizon_red: 0.0,
        sky_horizon_green: 0.0,
        sky_horizon_blue: 0.0,
        ground_red: 0.0,
        ground_green: 0.0,
        ground_blue: 0.0,
        ground_variation: 0.0,
        haze_distance: 0.0,
        ..Default::default()
    }
}

/// Leaves `renderer` with the crown of `tree` alone, each leaf flat grey and
/// all else black, so a frame shows what the leaves cover and not their light.
#[allow(dead_code)]
pub fn mask_leaves(
    renderer: &mut telperion_render::Renderer,
    tree: &telperion_core::mesh::TreeMesh,
    family: &telperion_core::Family,
) {
    let mut crown = tree.clone();
    crown.wood = None;
    crown.organ = None;
    crown.curve.clusters.clear();
    renderer.set_scene(telperion_render::SceneRow {
        sun_red: 0.0,
        sun_green: 0.0,
        sun_blue: 0.0,
        ..unlit()
    });
    renderer.submit(&crown).expect("the crown fits the device");
    renderer.set_family(family);
    renderer.set_view(telperion_render::View::Whole);
    renderer.set_figure(false);
    renderer.set_organ_mask(true);
}

/// A byte of a still as linear light. It has 256 values, a still millions of
/// bytes.
#[allow(dead_code)]
pub fn linear(byte: u8) -> f64 {
    static LIGHT: std::sync::LazyLock<[f64; 256]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|byte| match byte as f64 / 255.0 {
            c if c <= 0.04045 => c / 12.92,
            c => ((c + 0.055) / 1.055).powf(2.4),
        })
    });
    LIGHT[usize::from(byte)]
}

/// The share of a masked frame its leaves cover.
#[allow(dead_code)]
pub fn masked_share(still: &telperion_render::Still) -> f64 {
    // The mask's grey is half of white in linear light.
    let pixels = still.rgba.as_chunks::<4>().0;
    pixels.iter().map(|p| linear(p[1]) / 0.5).sum::<f64>() / pixels.len() as f64
}
