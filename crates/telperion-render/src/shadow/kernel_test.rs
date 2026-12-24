//! Exercise the production shared lookup against a known depth plane, including
//! the map boundary and a receiver whose normal offset crosses the plane.
use super::*;
use crate::pass::{attachment, pass, pipeline, Depth, Surface, Target};

#[test]
fn kernel_averages_comparisons_and_offsets_the_receiver() {
    let source = format!(
        "{}\n{}",
        telperion_materials::wgsl::MATERIAL_MATH,
        include_str!("../shaders/common.wgsl").replace(
            "@group(0) @binding(0) var<uniform> u: Uniforms;",
            "var<private> u: Uniforms;",
        )
    );
    let stages = r#"
@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return vec4(p[i], 0.0, 1.0);
}
@fragment fn fragment(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    u.light_view_projection = mat4x4<f32>(vec4(1.0,0.0,0.0,0.0),
        vec4(0.0,1.0,0.0,0.0), vec4(0.0,0.0,1.0,0.0), vec4(0.0,0.0,0.0,1.0));
    let uv = (p.xy - vec2(8.0)) / 1024.0;
    let world = vec3(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y, 0.75);
    u.shadow_filter = vec4(0.0, 1.0 / 1024.0, 0.0, 0.0);
    u.shadow_offset = vec4(0.0);
    let raw = sunlight(world, vec3(0.0, 0.0, -1.0));
    u.shadow_filter.x = 1.0;
    let filtered = sunlight(world, vec3(0.0, 0.0, -1.0));
    u.shadow_offset.x = 0.5;
    let offset = sunlight(world, vec3(0.0, 0.0, -1.0));
    return vec4(raw, filtered, offset, 1.0);
}
"#;
    let source = source + stages;
    let parsed = wgpu::naga::front::wgsl::parse_str(&source)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
    wgpu::naga::valid::Validator::new(
        wgpu::naga::valid::ValidationFlags::all(),
        wgpu::naga::valid::Capabilities::all(),
    )
    .validate(&parsed)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
    let gpu = match pollster::block_on(Gpu::request(None)) {
        Ok(gpu) => gpu,
        Err(crate::RenderError::WebGpuUnavailable(reason)) => {
            eprintln!("skipped: {reason}");
            return;
        }
        Err(crate::RenderError::FallbackOnly { adapter }) => {
            eprintln!("skipped: {adapter}");
            return;
        }
        Err(error) => panic!("{error}"),
    };
    let atlas = crate::material_atlas::MaterialAtlas::new(&gpu);
    let shadow = Shadow::new(&gpu, &atlas);
    let module = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("kernel probe"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
    let surface = Surface {
        format: wgpu::TextureFormat::Rgba8Unorm,
        samples: 1,
    };
    let pipeline = pipeline(
        &gpu,
        &[None, None, Some(shadow.layout())],
        &crate::later::Module::from({
            let module = module.clone();
            move || module
        }),
        surface,
        &[],
        Depth::Behind,
        "kernel probe",
    );
    let colour = attachment(&gpu, "probe", surface.format, (16, 16), 1);
    let depth = attachment(&gpu, "probe depth", DEPTH_FORMAT, (16, 16), 1);
    let colour_view = colour.create_view(&Default::default());
    let depth_view = depth.create_view(&Default::default());
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("probe readback"),
        size: 256 * 16,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.encoder(&Default::default());
    {
        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("known depth"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &shadow.view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.5),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
    }
    {
        let mut draw = pass(
            &mut encoder,
            "probe",
            Target {
                colour: &colour_view,
                depth: &depth_view,
                resolve: None,
            },
            Some(wgpu::Color::BLACK),
            None,
        );
        draw.set_pipeline(&pipeline);
        shadow.bind(&mut draw);
        draw.draw(0..3, 0..1);
    }
    encoder.copy_texture_to_buffer(
        colour.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: Some(16),
            },
        },
        wgpu::Extent3d {
            width: 16,
            height: 16,
            depth_or_array_layers: 1,
        },
    );
    gpu.submit([encoder.finish()]);
    let (send, recv) = std::sync::mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |r| send.send(r).unwrap());
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    recv.recv().unwrap().unwrap();
    let pixels = readback.slice(..).get_mapped_range().unwrap();
    let channel = |x: usize, y: usize, c: usize| f64::from(pixels[y * 256 + x * 4 + c]);
    let mut intermediate = false;
    for y in 1..15 {
        for x in 1..15 {
            let mut average = 0.0;
            for dy in y - 1..=y + 1 {
                for dx in x - 1..=x + 1 {
                    average += channel(dx, dy, 0) / 9.0;
                }
            }
            let filtered = channel(x, y, 1);
            assert!(filtered + 1.0 >= average, "filter darkened the block");
            assert!(
                (filtered - average).abs() <= 1.0,
                "filter is not the block mean"
            );
            assert_eq!(
                channel(x, y, 2),
                255.0,
                "normal offset did not clear the plane"
            );
            intermediate |= filtered > 0.0 && filtered < 255.0;
        }
    }
    assert!(intermediate, "the kernel did not soften the map boundary");
    assert_eq!(
        channel(12, 12, 0),
        0.0,
        "the plane did not shadow the receiver"
    );
}

#[test]
fn pcss_penumbra_tightens_for_closer_blockers() {
    let source = format!(
        "{}\n{}",
        telperion_materials::wgsl::MATERIAL_MATH,
        include_str!("../shaders/common.wgsl").replace(
            "@group(0) @binding(0) var<uniform> u: Uniforms;",
            "var<private> u: Uniforms;",
        )
    );
    let stages = r#"
@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return vec4(p[i], 0.0, 1.0);
}
@fragment fn fragment(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    // Orthographic light mapping world z directly into shadow depth over 20 m span.
    u.light_view_projection = mat4x4<f32>(
        vec4(0.1, 0.0, 0.0, 0.0),
        vec4(0.0, 0.1, 0.0, 0.0),
        vec4(0.0, 0.0, 0.05, 0.0),
        vec4(0.0, 0.0, 0.0, 1.0),
    );
    let uv = (p.xy - vec2(16.0)) / 1024.0;
    let xy = vec2(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y) * 10.0;
    u.shadow_filter = vec4(1.0, 1.0 / 1024.0, 0.015, 0.0);
    u.shadow_offset = vec4(0.0);
    // Blocker plane in shadow map sits at depth 0.5 (world z = 10.0).
    // Close receiver sits at depth 0.52 (0.4 m behind blocker); far receiver at 0.85 (7 m behind).
    let close_vis = sunlight_at(vec3(xy, 10.4), vec3(0.0, 0.0, -1.0), p.xy);
    let far_vis = sunlight_at(vec3(xy, 17.0), vec3(0.0, 0.0, -1.0), p.xy);
    // Fractional shadowFilterTexels < 1.0 must truncate to 0 (raw single-tap) even with PCSS active.
    u.shadow_filter = vec4(0.5, 1.0 / 1024.0, 0.015, 0.0);
    let frac_vis = sunlight_at(vec3(xy, 17.0), vec3(0.0, 0.0, -1.0), p.xy);
    u.shadow_filter = vec4(0.0, 1.0 / 1024.0, 0.015, 0.0);
    let zero_vis = sunlight_at(vec3(xy, 17.0), vec3(0.0, 0.0, -1.0), p.xy);
    return vec4(close_vis, far_vis, abs(frac_vis - zero_vis), 1.0);
}
"#;
    let source = source + stages;
    let parsed = wgpu::naga::front::wgsl::parse_str(&source)
        .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
    wgpu::naga::valid::Validator::new(
        wgpu::naga::valid::ValidationFlags::all(),
        wgpu::naga::valid::Capabilities::all(),
    )
    .validate(&parsed)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
    let gpu = match pollster::block_on(Gpu::request(None)) {
        Ok(gpu) => gpu,
        Err(crate::RenderError::WebGpuUnavailable(_))
        | Err(crate::RenderError::FallbackOnly { .. }) => return,
        Err(error) => panic!("{error}"),
    };
    let atlas = crate::material_atlas::MaterialAtlas::new(&gpu);
    let shadow = Shadow::new(&gpu, &atlas);
    let module = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("pcss probe"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
    let surface = Surface {
        format: wgpu::TextureFormat::Rgba8Unorm,
        samples: 1,
    };
    let pipeline = pipeline(
        &gpu,
        &[None, None, Some(shadow.layout())],
        &crate::later::Module::from({
            let module = module.clone();
            move || module
        }),
        surface,
        &[],
        Depth::Behind,
        "pcss probe",
    );
    let size = 32u32;
    let colour = attachment(&gpu, "pcss probe", surface.format, (size, size), 1);
    let depth = attachment(&gpu, "pcss probe depth", DEPTH_FORMAT, (size, size), 1);
    let colour_view = colour.create_view(&Default::default());
    let depth_view = depth.create_view(&Default::default());
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("pcss readback"),
        size: 256 * u64::from(size),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.encoder(&Default::default());
    {
        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("pcss known depth"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &shadow.view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.5),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
    }
    {
        let mut draw = pass(
            &mut encoder,
            "pcss probe",
            Target {
                colour: &colour_view,
                depth: &depth_view,
                resolve: None,
            },
            Some(wgpu::Color::BLACK),
            None,
        );
        draw.set_pipeline(&pipeline);
        shadow.bind(&mut draw);
        draw.draw(0..3, 0..1);
    }
    encoder.copy_texture_to_buffer(
        colour.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: Some(size),
            },
        },
        wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
    );
    gpu.submit([encoder.finish()]);
    let (send, recv) = std::sync::mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |r| send.send(r).unwrap());
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    recv.recv().unwrap().unwrap();
    let pixels = readback.slice(..).get_mapped_range().unwrap();
    let channel = |x: usize, y: usize, c: usize| pixels[y * 256 + x * 4 + c];
    // Count pixels in the penumbra transition band (strictly between 10 and 245) along y=24.
    let close_band = (0..size as usize)
        .filter(|&x| (10..245).contains(&channel(x, 24, 0)))
        .count();
    let far_band = (0..size as usize)
        .filter(|&x| (10..245).contains(&channel(x, 24, 1)))
        .count();
    assert!(
        far_band > close_band,
        "PCSS far blocker penumbra ({far_band} px) must be wider than close contact penumbra ({close_band} px)"
    );
    for y in 0..size as usize {
        for x in 0..size as usize {
            assert_eq!(
                channel(x, y, 2),
                0,
                "fractional shadowFilterTexels=0.5 diverged from 0.0 at ({x}, {y})"
            );
        }
    }
}
