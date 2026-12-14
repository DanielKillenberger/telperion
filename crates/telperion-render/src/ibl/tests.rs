use super::*;
use crate::{scene::Scene, shadow, Camera, SceneRow, View};
use telperion_core::math::Vec3;

/// A scene with nothing in it but its row, on a device, or nothing where
/// there is no adapter to make one on.
fn scene() -> Option<(Gpu, Scene)> {
    let gpu = pollster::block_on(Gpu::request(None)).ok()?;
    let atlas = crate::material_atlas::MaterialAtlas::new(&gpu);
    let sun = shadow::Shadow::new(&gpu, &atlas);
    let surface = crate::hdr::Hdr::new(&gpu, crate::hdr::output(&gpu, crate::STILL_FORMAT, 1));
    let scene = Scene::new(&gpu, surface.surface(), surface.output(), &sun);
    Some((gpu, scene))
}

fn frame(gpu: &Gpu, scene: &Scene, camera: &Camera) -> shadow::Light {
    let light = shadow::light(scene.row(), &[]);
    scene.set_frame(gpu, camera, (16, 16), &light, View::Whole);
    light
}

fn camera() -> Camera {
    Camera {
        position: Vec3::new(0.0, 2.0, 10.0),
        target: Vec3::ZERO,
        field_of_view: crate::FIELD_OF_VIEW,
        near: 0.1,
        far: 100.0,
    }
}

/// One level of the cube read back: six faces of `edge * edge` RGB texels.
fn level(gpu: &Gpu, ibl: &Ibl, level: u32) -> Vec<Vec<[f32; 3]>> {
    let edge = FACE >> level;
    let row = (edge * 8).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("sky light readback"),
        size: u64::from(row * edge * 6),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            mip_level: level,
            ..ibl.texture.as_image_copy()
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(edge),
            },
        },
        wgpu::Extent3d {
            width: edge,
            height: edge,
            depth_or_array_layers: 6,
        },
    );
    gpu.submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the device answers");
    let bytes = buffer.slice(..).get_mapped_range().expect("mapped above");
    let half = |at: usize| half_to_f32(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
    (0..6)
        .map(|face| {
            let mut texels = Vec::new();
            for y in 0..edge {
                for x in 0..edge {
                    let at = ((face * edge + y) * row + x * 8) as usize;
                    texels.push([half(at), half(at + 2), half(at + 4)]);
                }
            }
            texels
        })
        .collect()
}

fn half_to_f32(bits: u16) -> f32 {
    let sign = if bits >> 15 == 1 { -1.0 } else { 1.0 };
    let (exponent, fraction) = (i32::from((bits >> 10) & 31), f32::from(bits & 1023));
    match exponent {
        0 => sign * fraction * 2f32.powi(-24),
        31 => sign * f32::INFINITY,
        _ => sign * (1.0 + fraction / 1024.0) * 2f32.powi(exponent - 15),
    }
}

fn mean(texels: &[[f32; 3]]) -> [f32; 3] {
    let n = texels.len() as f32;
    [0, 1, 2].map(|c| texels.iter().map(|t| t[c]).sum::<f32>() / n)
}

fn luma(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

#[test]
fn diffuse_light_falls_from_the_sky_and_the_suns_side_and_warm_from_the_ground() {
    let Some((gpu, mut scene)) = scene() else {
        return;
    };
    // The sun low in the east (+X is azimuth 90 from +Z), so one face of
    // the cube looks into it and the opposite one away.
    scene.set_row(SceneRow {
        sun_azimuth: 90.0,
        sun_elevation: 20.0,
        ..SceneRow::default()
    });
    let light = frame(&gpu, &scene, &camera());
    let diffuse = level(&gpu, &scene.ibl, LEVELS - 1);
    let faces: Vec<[f32; 3]> = diffuse.iter().map(|f| mean(f)).collect();
    let (up, down) = (faces[2], faces[3]);
    assert!(
        luma(up) > 1.5 * luma(down),
        "the sky gives more than the ground throws back: {up:?} over {down:?}"
    );
    assert!(luma(down) > 0.0, "the ground gives nothing back: {down:?}");
    assert!(
        down[0] / down[2] > 1.5 * up[0] / up[2],
        "the ground's bounce is warm under a blue sky: {down:?} under {up:?}"
    );
    // The four faces round the horizon, by which way each looks.
    let round = [
        ([1.0, 0.0, 0.0], faces[0]),
        ([-1.0, 0.0, 0.0], faces[1]),
        ([0.0, 0.0, 1.0], faces[4]),
        ([0.0, 0.0, -1.0], faces[5]),
    ];
    let toward = |axis: [f32; 3]| (0..3).map(|i| axis[i] * light.direction[i]).sum::<f32>();
    let sunward = round
        .iter()
        .max_by(|a, b| toward(a.0).total_cmp(&toward(b.0)))
        .expect("four faces");
    let away = round
        .iter()
        .min_by(|a, b| toward(a.0).total_cmp(&toward(b.0)))
        .expect("four faces");
    assert!(
        toward(sunward.0) > 0.9,
        "no face looks into the sun at {:?}",
        light.direction
    );
    assert!(
        luma(sunward.1) > 1.05 * luma(away.1),
        "the sun's side of the sky is the brighter: {:?} against {:?}",
        sunward.1,
        away.1
    );
}

/// The row's sun is balanced against a sky that lights level ground with
/// the mean of its zenith and horizon (fn-228), whatever shape the sky is
/// drawn in: the diffuse level hands a surface facing straight up that mean.
#[test]
fn level_ground_takes_the_sky_light_its_row_states() {
    let Some((gpu, mut scene)) = scene() else {
        return;
    };
    for sun_elevation in [12.0, 30.0, 75.0] {
        let row = SceneRow {
            sun_elevation,
            ..SceneRow::default()
        };
        scene.set_row(row);
        frame(&gpu, &scene, &camera());
        let up = &level(&gpu, &scene.ibl, LEVELS - 1)[2];
        let edge = (FACE >> (LEVELS - 1)) as usize;
        let middle =
            [edge / 2 - 1, edge / 2].map(|y| [edge / 2 - 1, edge / 2].map(|x| up[y * edge + x]));
        let overhead = mean(&middle.concat());
        let stated = [
            0.5 * (row.sky_zenith_red + row.sky_horizon_red),
            0.5 * (row.sky_zenith_green + row.sky_horizon_green),
            0.5 * (row.sky_zenith_blue + row.sky_horizon_blue),
        ];
        for channel in 0..3 {
            let share = f64::from(overhead[channel]) / stated[channel];
            assert!(
                (share - 1.0).abs() < 0.02,
                "sun at {sun_elevation}: overhead {overhead:?} against the row's {stated:?}"
            );
        }
    }
}

/// The balance is the sky's alone. Under a black sky the sun still lights
/// the ground, and the ground still throws it up at what faces down.
#[test]
fn the_sunlit_ground_throws_light_back_under_a_black_sky() {
    let Some((gpu, mut scene)) = scene() else {
        return;
    };
    let row = SceneRow {
        sky_zenith_red: 0.0,
        sky_zenith_green: 0.0,
        sky_zenith_blue: 0.0,
        sky_horizon_red: 0.0,
        sky_horizon_green: 0.0,
        sky_horizon_blue: 0.0,
        sky_glow: 0.0,
        sun_elevation: 50.0,
        ..SceneRow::default()
    };
    scene.set_row(row);
    let light = frame(&gpu, &scene, &camera());
    let diffuse = level(&gpu, &scene.ibl, LEVELS - 1);
    // The texel that looks straight up sees no ground; its neighbours lean.
    let edge = (FACE >> (LEVELS - 1)) as usize;
    let (up, down) = (diffuse[2][edge / 2 * edge + edge / 2], mean(&diffuse[3]));
    assert!(luma(up) < 2e-3, "a black sky lights nothing: {up:?}");
    // A matt ground in the sun, less the share in shade; the face's mean
    // gathers a little of the black sky over its rim.
    let thrown = row.ground_green * row.sun_green * f64::from(light.direction[1]) * 0.6;
    let share = f64::from(down[1]) / thrown;
    assert!(
        (0.6..=1.0).contains(&share),
        "the ground's bounce under a black sky: {down:?} of {thrown}"
    );
}

#[test]
fn a_rougher_level_is_a_smoother_sky() {
    let Some((gpu, scene)) = scene() else {
        return;
    };
    frame(&gpu, &scene, &camera());
    // Up the +X face the mirror's level crosses the horizon in one step;
    // each rougher level spreads that step wider.
    let step = |l: u32| {
        let edge = (FACE >> l) as usize;
        let face = &level(&gpu, &scene.ibl, l)[0];
        let column = |y: usize| luma(face[y * edge + edge / 2]);
        (0..edge - 1)
            .map(|y| (column(y) - column(y + 1)).abs())
            .fold(0.0, f32::max)
            * edge as f32
    };
    let steps: Vec<f32> = (0..LEVELS).map(step).collect();
    assert!(
        steps.windows(2).all(|w| w[1] < w[0]),
        "each level is smoother across the horizon than the last: {steps:?}"
    );
}

#[test]
fn the_cube_is_baked_again_only_when_its_row_changes() {
    let Some((gpu, mut scene)) = scene() else {
        return;
    };
    frame(&gpu, &scene, &camera());
    frame(&gpu, &scene, &camera());
    let moved = Camera {
        position: Vec3::new(4.0, 3.0, -9.0),
        ..camera()
    };
    frame(&gpu, &scene, &moved);
    assert_eq!(scene.ibl.bakes(), 1, "a camera is not a sky");
    let before = level(&gpu, &scene.ibl, LEVELS - 1);
    scene.set_row(SceneRow {
        sun_elevation: 70.0,
        ..SceneRow::default()
    });
    frame(&gpu, &scene, &camera());
    assert_eq!(scene.ibl.bakes(), 2, "a moved sun is baked again");
    assert_ne!(before, level(&gpu, &scene.ibl, LEVELS - 1));
    // The haze's distance is the frame's, not the sky's: the bake reads
    // none of it. The glow round the sun is the sky's.
    let hazed = SceneRow {
        sun_elevation: 70.0,
        haze_distance: 90.0,
        ..SceneRow::default()
    };
    scene.set_row(hazed);
    frame(&gpu, &scene, &camera());
    assert_eq!(scene.ibl.bakes(), 2, "haze is not a sky");
    scene.set_row(SceneRow {
        sky_glow: 0.0,
        ..hazed
    });
    frame(&gpu, &scene, &camera());
    assert_eq!(
        scene.ibl.bakes(),
        3,
        "a sky without its glow is another sky"
    );
}

/// The bake's own cost on the device, between its compute pass's two
/// timestamps: the median of thirty-two bakes.
#[test]
#[ignore = "release check: a quiet GPU, for the bake's cost in milliseconds"]
fn the_bake_costs_under_150_microseconds() {
    let Some((gpu, scene)) = scene() else {
        return;
    };
    assert!(gpu.timestamps, "the adapter offers no timestamp queries");
    frame(&gpu, &scene, &camera());
    let queries = gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
        label: Some("sky light bake"),
        ty: wgpu::QueryType::Timestamp,
        count: 2,
    });
    let buffer = |usage| {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sky light bake"),
            size: wgpu::QUERY_RESOLVE_BUFFER_ALIGNMENT,
            usage,
            mapped_at_creation: false,
        })
    };
    let resolved = buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC);
    let mut costs = Vec::new();
    for _ in 0..40 {
        let readback = buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ);
        let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor::default());
        scene.ibl.record(
            &mut encoder,
            Some(wgpu::ComputePassTimestampWrites {
                query_set: &queries,
                beginning_of_pass_write_index: Some(0),
                end_of_pass_write_index: Some(1),
            }),
        );
        encoder.resolve_query_set(&queries, 0..2, &resolved, 0);
        encoder.copy_buffer_to_buffer(&resolved, 0, &readback, 0, 16);
        gpu.submit([encoder.finish()]);
        readback.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the device answers");
        let view = readback.slice(..).get_mapped_range().expect("mapped above");
        let ticks = bytemuck::pod_read_unaligned::<[u64; 2]>(&view[..16]);
        let nanoseconds =
            (ticks[1] - ticks[0]) as f64 * f64::from(gpu.queue.get_timestamp_period());
        costs.push(nanoseconds / 1e6);
    }
    // The first eight warm the pipelines and the clock.
    let mut measured = costs.split_off(8);
    measured.sort_by(f64::total_cmp);
    let (median, worst) = (measured[measured.len() / 2], measured[measured.len() - 1]);
    println!("sky light bake: p50 {median:.4} ms, max {worst:.4} ms over 32 bakes");
    assert!(median < 0.15, "the bake took {median:.4} ms");
}
