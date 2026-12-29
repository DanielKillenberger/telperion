//! Exercise the production shared lookup against a known depth plane, including
//! the map boundary and a receiver whose normal offset crosses the plane, and
//! against leaves that stand apart in the map.
use super::*;
use crate::pass::{attachment, pass, pipeline, Depth, Surface, Target};

/// What the fragment stage in `stages` gives each pixel of a square of `size`,
/// row by row, with the map at half its depth all over or, given `casters`, at
/// that of their triangles and clear elsewhere. None where there is no card.
fn probed(stages: &str, size: u32, casters: Option<(&str, u32)>) -> Option<Vec<[u8; 4]>> {
    let shared = include_str!("../shaders/common.wgsl").replace(
        "@group(0) @binding(0) var<uniform> u: Uniforms;",
        "var<private> u: Uniforms;",
    );
    let whole = r#"
@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return vec4(p[i], 0.0, 1.0);
}
"#;
    let source = format!(
        "{}\n{shared}\n{whole}\n{stages}",
        telperion_materials::wgsl::MATERIAL_MATH
    );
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
            return None;
        }
        Err(crate::RenderError::FallbackOnly { adapter }) => {
            eprintln!("skipped: {adapter}");
            return None;
        }
        Err(error) => panic!("{error}"),
    };
    let shader = |label, source: String| {
        gpu.device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(label),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
    };
    let atlas = crate::material_atlas::MaterialAtlas::new(&gpu);
    let shadow = Shadow::new(&gpu, &atlas);
    let module = shader("kernel probe", source);
    let surface = Surface {
        format: wgpu::TextureFormat::Rgba8Unorm,
        samples: 1,
    };
    let pipeline = pipeline(
        &gpu,
        &[None, None, Some(shadow.layout())],
        &crate::later::Module::from(move || module.clone()),
        surface,
        &[],
        Depth::Behind,
        "kernel probe",
    );
    let casters = casters.map(|(source, corners)| {
        let module = shader("known casters", source.to_string());
        let descriptor = wgpu::RenderPipelineDescriptor {
            label: Some("known casters"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        };
        (gpu.device.create_render_pipeline(&descriptor), corners)
    });
    let colour = attachment(&gpu, "probe", surface.format, (size, size), 1);
    let depth = attachment(&gpu, "probe depth", DEPTH_FORMAT, (size, size), 1);
    let colour_view = colour.create_view(&Default::default());
    let depth_view = depth.create_view(&Default::default());
    let row = (size * 4).next_multiple_of(256);
    let readback = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("probe readback"),
        size: u64::from(row * size),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.encoder(&Default::default());
    {
        let clear = if casters.is_some() { 1.0 } else { 0.5 };
        let mut known = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("known depth"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &shadow.view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        if let Some((pipeline, corners)) = &casters {
            known.set_pipeline(pipeline);
            known.draw(0..*corners, 0..1);
        }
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
                bytes_per_row: Some(row),
                rows_per_image: Some(size),
            },
        },
        colour.size(),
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
    let bytes = readback.slice(..).get_mapped_range().unwrap();
    let rows = bytes.chunks_exact(row as usize);
    Some(
        rows.flat_map(|r| r[..size as usize * 4].chunks_exact(4))
            .map(|p| p.try_into().unwrap())
            .collect(),
    )
}

#[test]
fn kernel_averages_comparisons_and_offsets_the_receiver() {
    let stages = r#"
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
    let Some(pixels) = probed(stages, 16, None) else {
        return;
    };
    let channel = |x: usize, y: usize, c: usize| f64::from(pixels[y * 16 + x][c]);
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
    let stages = r#"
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
    let size = 32u32;
    let Some(pixels) = probed(stages, size, None) else {
        return;
    };
    let channel = |x: usize, y: usize, c: usize| pixels[y * size as usize + x][c];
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

/// Leaves apart in the map, all at one height far over the ground, so that every
/// place under them has the one half shadow that height gives, whichever leaf
/// the search for what stands before the sun comes upon. One that found none was
/// lit in full beside others in half shadow: bright rectangles as large as a
/// texel of the map (`soft-shadow-edges-hold-no-bright-specks`).
#[test]
fn a_place_in_half_shadow_is_never_lit_in_full() {
    let leaves = r#"
fn chance(i: u32) -> f32 { return fract(sin(f32(i) * 12.9898) * 43758.547); }
@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let leaf = i / 3u;
    let at = 64.0 * vec2(chance(2u * leaf), chance(2u * leaf + 1u)) - 32.0;
    let turn = f32(i % 3u) * 2.0943951 + f32(leaf);
    return vec4((at + 1.6 * vec2(cos(turn), sin(turn))) / 1024.0, 0.5, 1.0);
}
"#;
    let stages = r#"
@fragment fn fragment(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    u.light_view_projection = mat4x4<f32>(
        vec4(0.1, 0.0, 0.0, 0.0),
        vec4(0.0, 0.1, 0.0, 0.0),
        vec4(0.0, 0.0, 0.05, 0.0),
        vec4(0.0, 0.0, 0.0, 1.0),
    );
    let texel = 1.0 / 2048.0;
    u.shadow_filter = vec4(2.0, texel, 0.015, 0.0);
    // Eight pixels a texel, as on the ground before one's feet: seen from 7 m,
    // a metre covers 819 of the 256 the view is high.
    u.shadow_offset = vec4(0.0, 0.0, 1.0 / 256.0, 0.0);
    u.view_projection[1].y = 44.8;
    u.eye = vec4(0.0, 0.0, 10.0, 1.0);
    let uv = vec2(0.5) + (p.xy / 8.0 - 16.0) * texel;
    let xy = vec2(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y) * 10.0;
    let lit = sunlight_at(vec3(xy, 17.0), vec3(0.0, 0.0, -1.0), p.xy);
    // Seven metres under the leaves the half shadow is as wide as it gets.
    let turned = vogel_rot(vec2(cos(0.37), sin(0.37)), VOGEL_STEP_ROT) * 6.5 * texel;
    var open = 0.0;
    for (var i = 0u; i < 12u; i++) {
        let tap = uv + vogel_rot(VOGEL_12[i], turned);
        open += textureSampleCompareLevel(shadow_map, shadow_sampler, tap, 0.85) / 12.0;
    }
    return vec4(lit, open, 0.0, 1.0);
}
"#;
    let Some(pixels) = probed(stages, 256, Some((leaves, 3 * 120))) else {
        return;
    };
    let half = pixels.iter().filter(|p| (64..240).contains(&p[1])).count();
    assert!(half > 10_000, "only {half} places are in half shadow");
    let over: Vec<u8> = pixels
        .iter()
        .filter(|p| p[0] > p[1].saturating_add(2))
        .map(|p| p[0] - p[1])
        .collect();
    assert!(
        over.is_empty(),
        "with {half} places in half shadow, {} are lit more than the leaves over them let \
         through, by up to {} of 255",
        over.len(),
        over.iter().max().unwrap()
    );
}

/// Twigs hardly wider than a texel, a hand's breadth over the bark, whose shadow
/// is as sharp as it gets. The search for what stands before the sun missed
/// them from one texel to the next, and their shadow broke into squares. The
/// last channel is the greatest step the light takes while the eye draws off
/// from where a texel covers more than two pixels to where it covers less, a
/// hundredth of a pixel at a time.
#[test]
fn a_twigs_shadow_close_by_is_whole() {
    let twigs = r#"
fn chance(i: u32) -> f32 { return fract(sin(f32(i) * 12.9898) * 43758.547); }
@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let twig = i / 6u;
    let at = 64.0 * vec2(chance(2u * twig), chance(2u * twig + 1u)) - 32.0;
    let along = vec2(cos(f32(twig)), sin(f32(twig)));
    let corner = array(vec2(-1.0, -1.0), vec2(1.0, -1.0), vec2(1.0, 1.0),
        vec2(-1.0, -1.0), vec2(1.0, 1.0), vec2(-1.0, 1.0))[i % 6u];
    let p = at + along * corner.x * 12.0 + vec2(-along.y, along.x) * corner.y * 0.6;
    return vec4(p / 1024.0, 0.5, 1.0);
}
"#;
    let stages = r#"
@fragment fn fragment(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    u.light_view_projection = mat4x4<f32>(
        vec4(0.1, 0.0, 0.0, 0.0),
        vec4(0.0, 0.1, 0.0, 0.0),
        vec4(0.0, 0.0, 0.05, 0.0),
        vec4(0.0, 0.0, 0.0, 1.0),
    );
    let texel = 1.0 / 2048.0;
    // Eight pixels a texel, seen from 7 m.
    u.shadow_offset = vec4(0.0, 0.0, 1.0 / 256.0, 0.0);
    u.view_projection[1].y = 44.8;
    let uv = vec2(0.5) + (p.xy / 8.0 - 16.0) * texel;
    let xy = vec2(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y) * 10.0;
    let place = vec3(xy, 10.2);
    u.eye = vec4(0.0, 0.0, 3.2, 1.0);
    u.shadow_filter = vec4(3.0, texel, 0.015, 0.0);
    let wide = sunlight_at(place, vec3(0.0, 0.0, -1.0), p.xy);
    u.shadow_filter.x = 2.0;
    let lit = sunlight_at(place, vec3(0.0, 0.0, -1.0), p.xy);
    var step = 0.0;
    var before = lit;
    for (var i = 0; i < 40; i++) {
        u.eye.z = place.z - 56.0 / (2.3 - 0.01 * f32(i));
        let now = sunlight_at(place, vec3(0.0, 0.0, -1.0), p.xy);
        step = max(step, abs(now - before));
        before = now;
    }
    let turned = vogel_rot(vec2(cos(0.37), sin(0.37)), VOGEL_STEP_ROT) * 0.55 * texel;
    var open = 0.0;
    for (var i = 0u; i < 12u; i++) {
        let tap = uv + vogel_rot(VOGEL_12[i], turned);
        open += textureSampleCompareLevel(shadow_map, shadow_sampler, tap, 0.51) / 12.0;
    }
    return vec4(lit, wide, open, step);
}
"#;
    let Some(pixels) = probed(stages, 256, Some((twigs, 6 * 12))) else {
        return;
    };
    let shaded = pixels.iter().filter(|p| p[2] < 240).count();
    assert!(
        shaded > 5_000,
        "only {shaded} places are in a twig's shadow"
    );
    for (texels, c) in [(2, 0), (3, 1)] {
        let off = pixels.iter().filter(|p| p[c].abs_diff(p[2]) > 2).count();
        assert!(
            off * 500 < shaded,
            "of {shaded} places in a twig's shadow, {off} are lit otherwise than the twig lets \
             through with a filter of {texels}"
        );
    }
    let step = pixels.iter().map(|p| p[3]).max().unwrap();
    assert!(step < 26, "a shadow changes by {step} of 255 at once");
}
