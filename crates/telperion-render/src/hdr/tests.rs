use super::*;
use crate::{headless::readback, Frame};

#[test]
fn the_glow_is_gathered_at_a_quarter_and_never_at_nothing() {
    assert_eq!(glow_size((1920, 1080)), (480, 270));
    assert_eq!(glow_size((3, 2)), (1, 1));
    assert_eq!(glow_size((0, 0)), (1, 1));
}

#[test]
fn the_clay_room_is_handed_through_and_only_the_cinema_grade_darkens_the_corners() {
    let clay = Grade {
        exact: true,
        cinema: false,
    };
    assert_eq!(params(clay)[4..], [0.0; 4]);
    assert_eq!(params(Grade::default())[4..], [1.0, 0.0, 0.0, 0.0]);
    let cinema = Grade {
        exact: false,
        cinema: true,
    };
    assert_eq!(params(cinema)[4..], [1.0, CINEMA_VIGNETTE, 1.0, 0.0]);
}

const SIZE: (u32, u32) = (256, 64);

#[test]
fn moving_canvas_filters_display_light_then_returns_to_exact_edges() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let out = output(&gpu, crate::STILL_FORMAT, 4);
    if out.samples != 4 {
        return;
    }
    let mut hdr = Hdr::new(&gpu, out);
    let frame = Frame::from_surface(&gpu, Surface { samples: 1, ..out }, "canvas", SIZE);
    let view = pass::attachment_with_usage(
        &gpu,
        "samples",
        out.format,
        SIZE,
        4,
        wgpu::TextureUsages::TEXTURE_BINDING,
    )
    .create_view(&Default::default());
    hdr.bind_canvas_samples(&gpu, &view);
    hdr.ready(
        &gpu,
        SIZE,
        Grade {
            exact: true,
            cinema: false,
        },
    );
    let fill = fill_pipeline(&gpu, FORMAT, 4, !0);
    let mut camera = crate::landscape::landscape_camera_at(0.);
    let row = |hdr: &mut Hdr| {
        let mut encoder = gpu.encoder(&Default::default());
        {
            let mut pass = open(
                &mut encoder,
                "edge",
                hdr.scene().colour,
                None,
                wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                None,
                wgpu::StoreOp::Store,
                None,
            );
            pass.set_pipeline(&fill);
            pass.set_scissor_rect(128, 0, 128, 64);
            pass.set_blend_constant(wgpu::Color::WHITE);
            pass.draw(0..3, 0..1);
        }
        let target = Output {
            colour: &view,
            resolve: Some(frame.target().colour),
            depth: None,
        };
        hdr.present(&mut encoder, target, false, None);
        gpu.submit([encoder.finish()]);
        let still = readback(&gpu, &frame, SIZE.0, SIZE.1, Default::default()).unwrap();
        [126, 127, 128, 129].map(|x: usize| still.rgba[x * 4])
    };
    hdr.track_view(&gpu, camera, (0., false), 0., false);
    assert_eq!(row(&mut hdr), [0, 0, 255, 255]);
    for tick in 1..=10 {
        camera.target.x += 0.1;
        hdr.track_view(&gpu, camera, (0., false), f64::from(tick) * 40., false);
    }
    hdr.bind_canvas_samples(&gpu, &view);
    let [left, a, b, right] = row(&mut hdr);
    assert_eq!([left, right], [0, 255]);
    assert!(a.abs_diff(137) <= 1 && b.abs_diff(225) <= 1, "{a} {b}");
    // Offset samples between two refreshes leave the live weight alone.
    hdr.track_view(&gpu, camera, (0., false), 408., true);
    assert_eq!(row(&mut hdr), [0, 0, 255, 255]);
    hdr.track_view(&gpu, camera, (0., false), 416., false);
    assert_eq!(row(&mut hdr), [0, a, b, 255]);
    for tick in 1..=10 {
        hdr.track_view(
            &gpu,
            camera,
            (0., false),
            416. + f64::from(tick) * 40.,
            false,
        );
    }
    assert_eq!(row(&mut hdr), [0, 0, 255, 255]);
    for tick in 1..=10 {
        hdr.track_view(
            &gpu,
            camera,
            (tick as f32, true),
            816. + f64::from(tick) * 40.,
            false,
        );
    }
    let [left, a, b, right] = row(&mut hdr);
    assert_eq!([left, right], [0, 255]);
    assert!(a.abs_diff(119) <= 1 && b.abs_diff(233) <= 1, "{a} {b}");
}

/// A patch of the float picture and the radiance it is filled with.
type Patch = ([u32; 2], [f64; 3]);

/// Fills the float picture with `patches`, columns `from..to` each, finishes
/// the frame as `grade` and brings back the row through its middle. Nothing
/// where there is no adapter to draw on.
fn finished(patches: &[Patch], grade: Grade) -> Option<Vec<[u8; 3]>> {
    finished_in(crate::STILL_FORMAT, patches, grade)
}

/// `finished`, into a target of `format`.
fn finished_in(
    format: wgpu::TextureFormat,
    patches: &[Patch],
    grade: Grade,
) -> Option<Vec<[u8; 3]>> {
    let gpu = pollster::block_on(Gpu::request(None)).ok()?;
    let output = output(&gpu, format, 1);
    let mut hdr = Hdr::new(&gpu, output);
    hdr.ready(&gpu, SIZE, grade);
    let frame = Frame::from_surface(&gpu, output, "post test", SIZE);
    let fill = fill_pipeline(&gpu, FORMAT, 1, !0);
    let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("post test fill"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: hdr.scene().colour,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&fill);
        for ([from, to], [r, g, b]) in patches {
            pass.set_scissor_rect(*from, 0, to - from, SIZE.1);
            pass.set_blend_constant(wgpu::Color {
                r: *r,
                g: *g,
                b: *b,
                a: 1.0,
            });
            pass.draw(0..3, 0..1);
        }
    }
    hdr.present(&mut encoder, frame.target(), false, None);
    gpu.submit([encoder.finish()]);
    let still = readback(&gpu, &frame, SIZE.0, SIZE.1, Default::default()).expect("a still");
    let row = (SIZE.1 / 2 * SIZE.0 * 4) as usize;
    let (pixels, _) = still.rgba[row..row + SIZE.0 as usize * 4].as_chunks::<4>();
    Some(pixels.iter().map(|p| [p[0], p[1], p[2]]).collect())
}

/// One triangle over the target that writes the pass's blend constant, so a
/// scissor and a constant fill any patch with any radiance, at the samples
/// of each pixel that `mask` names.
fn fill_pipeline(
    gpu: &Gpu,
    format: wgpu::TextureFormat,
    samples: u32,
    mask: u64,
) -> wgpu::RenderPipeline {
    let source =
        "@vertex fn vertex(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
            return vec4<f32>(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0);
        }
        @fragment fn fragment() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }";
    let module = shaders::module(gpu, "post test fill", source.into());
    let constant = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Constant,
        dst_factor: wgpu::BlendFactor::Zero,
        operation: wgpu::BlendOperation::Add,
    };
    gpu.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("post test fill"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: samples,
                mask,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState {
                        color: constant,
                        alpha: constant,
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
}

fn grey(value: f64) -> [f64; 3] {
    [value; 3]
}

/// The widest gap between two of a pixel's channels, in levels.
fn spread(pixel: [u8; 3]) -> u8 {
    pixel.iter().max().unwrap() - pixel.iter().min().unwrap()
}

#[test]
fn light_at_the_threshold_glows_nothing_and_light_above_it_spills_past_its_edge() {
    let lit = Grade::default();
    let frame = |bright: f64| finished(&[([0, 128], grey(0.2)), ([128, 256], grey(bright))], lit);
    let Some(at) = frame(f64::from(THRESHOLD)) else {
        return;
    };
    // A lit white surface at the threshold itself throws nothing: the dark
    // half is one value right up to the edge.
    assert_eq!(at[122], at[16], "nothing glows at the threshold");
    let over = frame(12.0).expect("the same adapter");
    assert!(
        over[122][1] > at[122][1] + 4,
        "light above the threshold spills over its edge: {:?} against {:?}",
        over[122],
        at[122]
    );
    // Forty pixels is beyond the former quarter-resolution Gaussian's reach.
    assert!(
        over[88][1] > at[88][1],
        "the coarse levels spread the highlight"
    );
    // The halo is a halo: far from the edge the dark half is as it was.
    assert_eq!(over[16], at[16], "the glow stays near what throws it");
}

#[test]
fn the_curve_holds_grey_neutral_and_rolls_bright_colour_toward_white_on_its_own_hue() {
    let patches = [
        ([0, 48], grey(0.02)),
        ([48, 96], grey(0.18)),
        ([96, 144], grey(1.0)),
        ([144, 192], [1.2, 0.06, 0.06]),
        ([192, 256], [40.0, 2.0, 2.0]),
    ];
    let Some(row) = finished(&patches, Grade::default()) else {
        return;
    };
    let [shade, middle, white, red, burning] = [24, 72, 120, 168, 224].map(|x| row[x]);
    // Grey in is grey out, darker below lighter, middle grey near the
    // middle of the display's range.
    for pixel in [shade, middle, white] {
        assert!(spread(pixel) <= 1, "grey holds neutral: {pixel:?}");
    }
    assert!(shade[1] < middle[1] && middle[1] < white[1]);
    assert!((96..=160).contains(&middle[1]), "middle grey: {middle:?}");
    assert!(white[1] < 255, "a lit white surface is not clipped");
    // A sunlit crimson stays crimson: red well over the other two, which
    // stay level with each other, so the hue has not turned.
    assert!(red[0] > 2 * red[1], "crimson stays crimson: {red:?}");
    assert!(red[1].abs_diff(red[2]) <= 6, "its hue holds: {red:?}");
    // Far brighter, the same colour goes toward white along that hue
    // instead of clipping to the display's own red.
    assert!(
        burning[1] > red[1] + 60,
        "bright colour rolls toward white: {burning:?}"
    );
    assert!(burning[1].abs_diff(burning[2]) <= 10, "on its own hue");
    assert!(burning[0] >= burning[1]);
}

/// A bright saturated orange whose outset carries red past the display's
/// brightest is drawn back toward its own grey rather than cut off per
/// channel, keeping both its brightness and its warm orange hue.
#[test]
fn a_colour_past_the_displays_brightest_is_drawn_toward_its_grey_not_cut_off() {
    let Some(row) = finished(&[([0, 256], [14.0, 7.0, 0.2])], Grade::default()) else {
        return;
    };
    let orange = row[128];
    assert!(
        orange[0] >= 252,
        "its red reaches near the display's brightest: {orange:?}"
    );
    assert!(
        orange[2] >= 175 && orange[2] < orange[1],
        "its brightness is held in blue while preserving hue: {orange:?}"
    );
    assert!(
        orange[1] > orange[2] + 20 && orange[0] > orange[1],
        "and it is still orange: {orange:?}"
    );
}

#[test]
fn the_clay_room_leaves_the_picture_exactly_as_it_was_drawn() {
    let clay = Grade {
        exact: true,
        cinema: false,
    };
    let patches = [([0, 128], [0.2, 0.4, 0.6]), ([128, 256], grey(12.0))];
    let Some(row) = finished(&patches, clay) else {
        return;
    };
    // The target's own sRGB encoding and nothing else: no curve, and no
    // glow from the white beside it, right up to the edge.
    let encoded = |v: f64| (255.0 * (1.055 * v.powf(1.0 / 2.4) - 0.055)).round() as u8;
    let expected = [0.2, 0.4, 0.6].map(encoded);
    for x in [16, 126] {
        for channel in 0..3 {
            assert!(
                row[x][channel].abs_diff(expected[channel]) <= 1,
                "clay at {x}: {:?} against {expected:?}",
                row[x]
            );
        }
    }
    assert_eq!(
        row[200], [255; 3],
        "what is over one is the display's white"
    );
    // A target that does not encode takes the numbers as they were drawn.
    let plain = wgpu::TextureFormat::Rgba8Unorm;
    let drawn = finished_in(plain, &patches, clay).expect("the same adapter");
    for (channel, level) in [51, 102, 153].into_iter().enumerate() {
        assert!(
            drawn[16][channel].abs_diff(level) <= 1,
            "clay on a plain target: {:?}",
            drawn[16]
        );
    }
}

/// One constant over the whole of `view`, through `fill`, or a pass that
/// draws nothing and only resolves.
fn filled(
    encoder: &mut wgpu::CommandEncoder,
    fill: &wgpu::RenderPipeline,
    view: &wgpu::TextureView,
    resolve_target: Option<&wgpu::TextureView>,
    load: wgpu::LoadOp<wgpu::Color>,
    value: Option<f64>,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("post test fill"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target,
            ops: wgpu::Operations {
                load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    let Some(value) = value else {
        return;
    };
    pass.set_pipeline(fill);
    pass.set_blend_constant(wgpu::Color {
        r: value,
        g: value,
        b: value,
        a: 1.0,
    });
    pass.draw(0..3, 0..1);
}

/// How a frame of white at two samples of every pixel over black leaves.
enum Leaving {
    /// Two samples of black widened wood, each a quarter covered.
    FineWood,
    /// The same coverage when the caller also needs a depth copy.
    FineWoodWithDepth,
    /// Resolved by the composite into the caller's picture.
    Resolved,
    /// Under an overlay of this value over those same two samples, or of
    /// nothing, which then resolves.
    Overlaid(Option<f64>),
    /// Into a target the caller resolves itself.
    Unresolved,
}

/// That frame at four samples, finished as `grade`: its still's red bytes.
/// Nothing where there is no adapter that multisamples.
fn half_white(grade: Grade, leaving: Leaving) -> Option<Vec<u8>> {
    let gpu = pollster::block_on(Gpu::request(None)).ok()?;
    let output = output(&gpu, crate::STILL_FORMAT, pass::MULTISAMPLE);
    if output.samples == 1 {
        return None;
    }
    let two = 0b0011;
    let mut hdr = Hdr::new(&gpu, output);
    hdr.ready(&gpu, SIZE, grade);
    let frame = Frame::from_surface(&gpu, output, "post test", SIZE);
    let whole = frame.target();
    let scene = fill_pipeline(&gpu, FORMAT, output.samples, two);
    let over = fill_pipeline(&gpu, output.format, output.samples, two);
    let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor::default());
    let mut background = wgpu::Color::BLACK;
    if matches!(leaving, Leaving::FineWood | Leaving::FineWoodWithDepth) {
        background.a = -0.875; // The stroke covers one eighth of the pixel.
    }
    let black = wgpu::LoadOp::Clear(background);
    let picture = hdr.scene().colour;
    filled(&mut encoder, &scene, picture, None, black, Some(1.0));
    let (target, overlay, last) = match leaving {
        Leaving::Resolved | Leaving::FineWood | Leaving::FineWoodWithDepth => (whole, false, None),
        Leaving::Overlaid(value) => (whole, true, Some(value)),
        Leaving::Unresolved => (whole.kept(), false, Some(None)),
    };
    let out = Output {
        depth: (overlay || matches!(leaving, Leaving::FineWoodWithDepth)).then_some(target.depth),
        ..target.into()
    };
    hdr.present(&mut encoder, out, overlay, None);
    if let Some(value) = last {
        let load = wgpu::LoadOp::Load;
        filled(
            &mut encoder,
            &over,
            whole.colour,
            whole.resolve,
            load,
            value,
        );
    }
    gpu.submit([encoder.finish()]);
    let still = readback(&gpu, &frame, SIZE.0, SIZE.1, Default::default()).expect("a still");
    Some(still.rgba.chunks(4).map(|p| p[0]).collect())
}

#[test]
fn widened_wood_covers_only_its_share_of_the_four_samples() {
    let grade = Grade {
        exact: true,
        cinema: false,
    };
    let Some(frame) = half_white(grade, Leaving::FineWood) else {
        return;
    };
    // Half of the pixel is white and the other half still lets 3/4
    // of that white through. The readback is sRGB.
    assert!(frame.iter().all(|v| v.abs_diff(240) <= 2), "{}", frame[0]);
    assert_eq!(
        half_white(grade, Leaving::FineWoodWithDepth).unwrap(),
        frame
    );
}

/// A frame of several samples is toned a sample at a time and resolved
/// after, whichever way it leaves. An edge is then the mean of the two
/// things it shows as the display shows them; an overlay that draws nothing
/// changes nothing; a caller may resolve the frame itself; and an overlay
/// meets at each sample what the scene drew there: black over the two
/// white samples leaves black, where a pixel handed on as its mean would
/// keep half the white at the two the overlay missed.
#[test]
fn a_frame_of_samples_is_toned_a_sample_at_a_time_however_it_leaves() {
    let clay = Grade {
        exact: true,
        cinema: false,
    };
    for grade in [clay, Grade::default()] {
        let Some(plain) = half_white(grade, Leaving::Resolved) else {
            return;
        };
        // What white alone leaves as, and so half of it in linear light.
        let white = finished(&[([0, 256], grey(1.0))], grade).expect("the same adapter")[128][0];
        let linear = (f64::from(white) / 255.0).powf(2.4);
        let half = (255.0 * (linear / 2.0).powf(1.0 / 2.4)).round() as u8;
        assert!(
            plain.iter().all(|p| p.abs_diff(half) <= 4),
            "exact {}: an edge is the mean of its toned samples, {half}: {}",
            grade.exact,
            plain[0]
        );
        let get = |leaving| half_white(grade, leaving).expect("the same adapter");
        assert_eq!(get(Leaving::Overlaid(None)), plain, "an empty overlay");
        assert_eq!(get(Leaving::Unresolved), plain, "the caller's own resolve");
        let covered = get(Leaving::Overlaid(Some(0.0)));
        assert_eq!(covered.iter().max(), Some(&0), "exact {}", grade.exact);
    }
}

#[test]
fn volumetric_sunlight_is_repeatable_and_dormant_at_zero() {
    use crate::{render, Camera, Renderer, SceneRow, STILL_FORMAT};
    use telperion_core::math::Vec3;
    let camera = Camera {
        position: Vec3::new(0.0, 2.0, 6.0),
        target: Vec3::new(0.0, 1.5, 0.0),
        field_of_view: crate::FIELD_OF_VIEW,
        near: 0.1,
        far: 200.0,
    };
    for samples in [1, 4] {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let mut renderer = Renderer::with_samples(gpu, STILL_FORMAT, samples);
        let mut draw = |fog| {
            renderer.set_scene(SceneRow {
                volumetric_fog: fog,
                ..Default::default()
            });
            render(&mut renderer, &camera, 103, 57).unwrap().rgba
        };
        let clear = draw(0.0);
        let lit = draw(0.5);
        assert_ne!(clear, lit);
        assert_eq!(lit, draw(0.5));
        assert_eq!(clear, draw(0.0));
        // Native callers can hand set_scene a row without parsing JSON.
        assert_eq!(clear, draw(-0.5));
        assert_eq!(clear, draw(f64::NAN));
    }
}

mod fog_edges;

#[test]
fn landscape_resolution_filters_a_graded_edge_in_linear_light() {
    let Some(gpu) = pollster::block_on(Gpu::request(None)).ok() else {
        return;
    };
    let (display, backing) = ((255, 63), (320, 80));
    let grade = Grade {
        exact: true,
        cinema: false,
    };
    for samples in [1, pass::MULTISAMPLE] {
        let surface = output(&gpu, crate::STILL_FORMAT, samples);
        let mut hdr = Hdr::new(&gpu, surface);
        assert_eq!(hdr.backing_size(display), display);
        hdr.set_backing(&gpu, backing);
        assert_eq!(hdr.backing_size(display), backing);
        hdr.ready(&gpu, backing, grade);
        let canvas = Frame::from_surface(
            &gpu,
            Surface {
                samples: 1,
                ..surface
            },
            "display",
            display,
        );
        let raster = Frame::from_surface(&gpu, surface, "raster", backing);
        let mut target = raster.target();
        *target.resolve.as_mut().unwrap_or(&mut target.colour) = canvas.target().colour;
        let fill = fill_pipeline(&gpu, FORMAT, surface.samples, !0);
        let mut encoder = gpu.encoder(&Default::default());
        {
            let mut pass = open(
                &mut encoder,
                "edge",
                hdr.scene().colour,
                None,
                wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                None,
                wgpu::StoreOp::Store,
                None,
            );
            pass.set_pipeline(&fill);
            pass.set_scissor_rect(160, 0, 160, 80);
            pass.set_blend_constant(wgpu::Color::WHITE);
            pass.draw(0..3, 0..1);
        }
        hdr.present(&mut encoder, target, false, None);
        gpu.submit([encoder.finish()]);
        let still = readback(&gpu, &canvas, display.0, display.1, Default::default()).unwrap();
        for row in still.rgba.chunks_exact(255 * 4) {
            assert_eq!(row[0], 0);
            // Equal energy from black and white at the central pixel.
            assert!(row[127 * 4].abs_diff(188) <= 1, "{}", row[127 * 4]);
            assert_eq!(row[254 * 4], 255);
        }
    }
}

#[test]
fn single_sample_history_is_bounded_and_independent_of_still_offsets() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        return;
    };
    let out = output(&gpu, crate::STILL_FORMAT, 1);
    let mut hdr = Hdr::new(&gpu, out);
    let frame = Frame::from_surface(&gpu, out, "canvas", SIZE);
    let camera = crate::landscape::landscape_camera_at(0.);
    hdr.ready(
        &gpu,
        SIZE,
        Grade {
            exact: true,
            cinema: false,
        },
    );
    let bytes = hdr.bytes();
    hdr.bind_history(&gpu);
    assert_eq!(hdr.bytes() - bytes, 16 * u64::from(SIZE.0 * SIZE.1) + 128);
    let fill = fill_pipeline(&gpu, FORMAT, 1, !0);
    let mut draw = |start: u32, shifted: bool| {
        let phase = hdr.sample_view(&gpu, camera, 0., shifted);
        assert_eq!(phase.is_none(), shifted);
        let mut encoder = gpu.encoder(&Default::default());
        {
            let mut pass = open(
                &mut encoder,
                "step",
                hdr.scene().colour,
                None,
                wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                None,
                wgpu::StoreOp::Store,
                None,
            );
            pass.set_pipeline(&fill);
            pass.set_scissor_rect(start, 0, SIZE.0 - start, SIZE.1);
            pass.set_blend_constant(wgpu::Color::WHITE);
            pass.draw(0..3, 0..1);
        }
        hdr.present(
            &mut encoder,
            Output {
                colour: frame.target().colour,
                resolve: None,
                depth: None,
            },
            false,
            None,
        );
        gpu.submit([encoder.finish()]);
        let picture = readback(&gpu, &frame, SIZE.0, SIZE.1, Default::default()).unwrap();
        [126, 127, 128, 129].map(|x: usize| picture.rgba[x * 4])
    };
    let fresh = draw(128, false);
    assert_eq!((fresh[0], fresh[3]), (0, 255));
    assert!(fresh[1] > 0 && fresh[2] < 255);
    assert_eq!(draw(130, false)[..3], [0; 3]);
    assert!(draw(128, false)[2] < fresh[2]);
    assert_eq!(draw(128, true), [0, 0, 255, 255]);
    assert_eq!(draw(128, false), fresh);
    hdr.reset_history();
    assert_eq!(hdr.sample_view(&gpu, camera, 0., false), Some(0));
    assert_eq!(hdr.sample_view(&gpu, camera, 0., false), Some(1));
    let generation = hdr.depth_source().1;
    hdr.forget();
    hdr.ready(
        &gpu,
        SIZE,
        Grade {
            exact: true,
            cinema: false,
        },
    );
    assert_ne!(hdr.depth_source().1, generation);
    assert_eq!(hdr.sample_view(&gpu, camera, 0., false), Some(0));
}
