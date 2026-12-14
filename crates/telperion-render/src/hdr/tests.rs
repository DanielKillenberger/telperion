use super::*;
use crate::headless::{readback, Frame};

#[test]
fn the_glow_is_gathered_at_a_quarter_and_never_at_nothing() {
    assert_eq!(glow_size((1920, 1080)), (480, 270));
    assert_eq!(glow_size((3, 2)), (1, 1));
    assert_eq!(glow_size((0, 0)), (1, 1));
}

#[test]
fn the_clay_room_is_handed_through_and_a_plain_target_is_encoded_by_hand() {
    let clay = Grade {
        exact: true,
        cinema: false,
    };
    let srgb = wgpu::TextureFormat::Rgba8UnormSrgb;
    assert_eq!(params((8, 8), 3, clay, srgb)[8..10], [0.0, 0.0]);
    let plain = wgpu::TextureFormat::Bgra8Unorm;
    assert_eq!(
        params((8, 8), 3, Grade::default(), plain)[8..10],
        [1.0, 1.0]
    );
    // Without the cinema grade nothing darkens the corners.
    assert_eq!(params((8, 8), 3, Grade::default(), srgb)[10..], [0.0, 0.0]);
}

const SIZE: (u32, u32) = (256, 64);

/// A patch of the float picture and the radiance it is filled with.
type Patch = ([u32; 2], [f64; 3]);

/// Fills the float picture with `patches`, columns `from..to` each, finishes
/// the frame as `grade` and brings back the row through its middle. Nothing
/// where there is no adapter to draw on.
fn finished(patches: &[Patch], grade: Grade) -> Option<Vec<[u8; 3]>> {
    let gpu = pollster::block_on(Gpu::request(None)).ok()?;
    let output = output(&gpu, crate::STILL_FORMAT, 1);
    let mut hdr = Hdr::new(&gpu, output);
    hdr.ready(&gpu, SIZE, grade);
    let frame = Frame::from_surface(&gpu, output, "post test", SIZE);
    let fill = fill_pipeline(&gpu);
    let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("post test fill"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: hdr.scene(frame.target().depth).colour,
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
/// scissor and a constant fill any patch with any radiance.
fn fill_pipeline(gpu: &Gpu) -> wgpu::RenderPipeline {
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
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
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
}
