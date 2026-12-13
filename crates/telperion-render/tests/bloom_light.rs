//! Exercise the draw-time terms on the same uploaded mesh. Changing the
//! clock must neither rebuild the tree nor leave particle history behind.
mod common;
use telperion_core::{mesh, presets::Preset};
use telperion_render::{hero_pose, render, render_pair, Renderer, GROUND_REACH, STILL_FORMAT};

#[test]
fn light_is_seekable_and_each_term_changes_the_picture() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = Preset::EuropeanBeech.parameters();
    family.age = 40.0;
    family.skeleton.seed = 1;
    family.supernatural.enabled = true;
    family.supernatural.flowering.set(12, 1.0);
    family.supernatural.back_reflectance = 0.8;
    let tree = mesh::drawn(&family).unwrap();
    assert!(tree.organ.as_ref().is_some_and(|o| !o.instances.is_empty()));
    let mut renderer = Renderer::new(gpu.clone(), STILL_FORMAT);
    let bounds = renderer.submit(&tree).unwrap().bounds;
    let camera = hero_pose(bounds, 1.0, GROUND_REACH);
    let mut draw = |rows, seconds| {
        family.supernatural.light = rows;
        renderer.set_family(&family);
        renderer.set_time(seconds);
        render(&mut renderer, &camera, 256, 256).unwrap().rgba
    };
    let mut rows = Preset::Telperion.parameters().supernatural.light;
    let neutral = draw(Default::default(), 0.0);
    rows.strength = 0.0;
    assert_eq!(neutral, draw(rows, 7.0));
    rows.strength = 3.0;
    rows.drops = 0.0;
    rows.haze = 0.0;
    rows.reach = 0.0;
    let petals = draw(rows, 0.0);
    assert_ne!(petals, neutral);
    let lit = rows;
    rows.throat = 0.0;
    assert_ne!(draw(rows, 0.0), petals);
    rows = lit;
    rows.lustre = 0.0;
    assert_ne!(draw(rows, 0.0), petals);
    rows = lit;
    rows.reach = 1.0;
    let reflected = draw(rows, 0.0);
    assert_ne!(reflected, petals);
    rows.haze = 0.2;
    let glow = draw(rows, 0.0);
    assert_ne!(glow, reflected);
    assert_ne!(glow, draw(rows, 14.0));
    rows.depth = 0.0;
    rows.drops = 0.5;
    let falling = draw(rows, 0.0);
    assert_ne!(falling, glow);
    assert_ne!(falling, draw(rows, 0.5));
    assert_eq!(falling, draw(rows, 0.0));

    let mut peer = Renderer::new(gpu.clone(), STILL_FORMAT);
    peer.submit(&tree).unwrap();
    peer.set_family(&family);
    let offset = [(bounds.max.x - bounds.min.x) * 0.5, 0.0];
    let pair = render_pair(&mut renderer, &mut peer, offset, &camera, (256, 256)).unwrap();
    assert_ne!(pair.rgba, falling);
    assert_eq!(
        falling,
        render(&mut renderer, &camera, 256, 256).unwrap().rgba
    );

    // Two matching surfaces can still disagree with the RGBA readback.
    let bgra = wgpu::TextureFormat::Bgra8UnormSrgb;
    let mut a = Renderer::new(gpu.clone(), bgra);
    let mut b = Renderer::new(gpu.clone(), bgra);
    assert!(matches!(
        render_pair(&mut a, &mut b, offset, &camera, (32, 32)),
        Err(telperion_render::RenderError::Scene(_))
    ));

    // A float target can carry the unlit tree without supporting additive blending.
    let mut float = Renderer::with_samples(gpu, wgpu::TextureFormat::Rgba32Float, 1);
    float.submit(&tree).unwrap();
    let frame = telperion_render::Frame::new(&float, "float", (32, 32));
    float.draw(&camera, (32, 32), frame.target());
    assert_eq!(float.frame_error(), None);
    float.set_family(&family);
    float.draw(&camera, (32, 32), frame.target());
    assert!(float.frame_error().unwrap().contains("dew"));
}

#[test]
fn the_pair_is_half_a_period_apart() {
    let a = Preset::Telperion.parameters().supernatural.light;
    let b = Preset::Laurelin.parameters().supernatural.light;
    assert!(a.period > 0.0 && a.depth > 0.0);
    assert_eq!((a.period, a.depth, a.shape), (b.period, b.depth, b.shape));
    assert_eq!((b.phase - a.phase).abs(), 0.5);
}
