//! Exercise the draw-time terms on the same uploaded mesh. Changing the
//! clock must neither rebuild the tree nor leave particle history behind.
use crate::common;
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

    // A float target that cannot blend carries the tree with its dew as well
    // as without: the dew is added in the renderer's own float picture, and
    // the target takes only the finished frame.
    let mut float = Renderer::with_samples(gpu, wgpu::TextureFormat::Rgba32Float, 1);
    float.submit(&tree).unwrap();
    let frame = telperion_render::Frame::new(&float, "float", (32, 32));
    float.draw(&camera, (32, 32), frame.target());
    assert_eq!(float.frame_error(), None);
    float.set_family(&family);
    float.draw(&camera, (32, 32), frame.target());
    assert_eq!(float.frame_error(), None);
}

#[test]
fn the_pair_is_half_a_period_apart() {
    let a = Preset::Telperion.parameters().supernatural.light;
    let b = Preset::Laurelin.parameters().supernatural.light;
    assert!(a.period > 0.0 && a.depth > 0.0);
    assert_eq!((a.period, a.shape), (b.period, b.shape));
    assert_eq!((a.depth, b.depth), (0.98, 0.88));
    assert_eq!((b.phase - a.phase).abs(), 0.5);
}

/// The share of bytes that differ inside a crop of two stills, the crop
/// stated as fractions of the frame: columns `x`, rows `y`.
fn changed(a: &[u8], b: &[u8], (w, h): (u32, u32), x: (f64, f64), y: (f64, f64)) -> f64 {
    let span = |(lo, hi): (f64, f64), n: u32| (lo * n as f64) as usize..(hi * n as f64) as usize;
    let (mut differ, mut total) = (0usize, 0usize);
    for row in span(y, h) {
        let at = |col: usize| (row * w as usize + col) * 4;
        let cols = span(x, w);
        let (from, to) = (at(cols.start), at(cols.end));
        differ += a[from..to]
            .iter()
            .zip(&b[from..to])
            .filter(|(p, q)| p != q)
            .count();
        total += to - from;
    }
    differ as f64 / total as f64
}

/// Two families side by side through the paired draw, in either order, with
/// or without light: each crown's diffuse light reaches the other tree, both
/// trees' dew seeks with one clock, and a tree with no light adds none.
#[test]
fn a_pair_shares_light_both_ways_and_one_seekable_clock() {
    use telperion_render::{pair_offset, pair_pose};
    let Some(gpu) = common::gpu() else { return };
    let mut neutral = Preset::EuropeanBeech.parameters();
    neutral.age = 40.0;
    neutral.skeleton.seed = 1;
    neutral.supernatural.enabled = true;
    neutral.supernatural.flowering.set(12, 1.0);
    let tree = mesh::drawn(&neutral).unwrap();
    // The diffuse emitter alone: no haze in the air and no dew, so a pixel of
    // the other tree can only change by the light that reaches its surfaces.
    let mut glowing = neutral.clone();
    glowing.supernatural.light = Preset::Telperion.parameters().supernatural.light;
    glowing.supernatural.light.haze = 0.0;
    glowing.supernatural.light.drops = 0.0;
    glowing.supernatural.light.depth = 0.0;
    let mut unreaching = glowing.clone();
    unreaching.supernatural.light.reach = 0.0;

    let renderer = || {
        let mut renderer = Renderer::new(gpu.clone(), STILL_FORMAT);
        renderer.set_figure(false);
        renderer
    };
    let (mut first, mut second) = (renderer(), renderer());
    let bounds = first.submit(&tree).unwrap().bounds;
    second.submit(&tree).unwrap();
    let size = (384, 192);
    let offset = pair_offset(bounds, bounds);
    let camera = pair_pose(bounds, bounds, offset, 2.0);
    let mut draw = |a: &telperion_core::Family, b: &telperion_core::Family, seconds: f64| {
        first.set_family(a);
        second.set_family(b);
        first.set_time(seconds);
        second.set_time(seconds);
        let still = render_pair(&mut first, &mut second, [offset.x, offset.z], &camera, size);
        let still = still.unwrap();
        assert!(still.has_subject());
        still.rgba
    };
    // The far side of each tree's crown, clear of where the two crowns meet.
    let (left, right, crown) = ((0.05, 0.38), (0.62, 0.95), (0.15, 0.6));

    // The first tree's emitter lights the second, which has no light at all.
    let lit = draw(&glowing, &neutral, 0.0);
    let unlit = draw(&unreaching, &neutral, 0.0);
    assert!(changed(&lit, &unlit, size, right, crown) > 0.01);
    // And the second's lights the first: the same pair the other way round.
    let lit = draw(&neutral, &glowing, 0.0);
    let unlit = draw(&neutral, &unreaching, 0.0);
    assert!(changed(&lit, &unlit, size, left, crown) > 0.01);

    // Two trees without light are one picture at any time: no flower light,
    // no dew, nothing for the clock to move.
    let plain = draw(&neutral, &neutral, 0.0);
    assert_eq!(plain, draw(&neutral, &neutral, 7.0));
    assert_ne!(plain, draw(&glowing, &neutral, 0.0));

    // Both trees' own dew falls with the one clock and seeks back exactly.
    let mut dewy = glowing.clone();
    dewy.supernatural.light.drops = 0.5;
    let start = draw(&dewy, &dewy, 0.0);
    let later = draw(&dewy, &dewy, 0.5);
    assert!(changed(&start, &later, size, left, (0.0, 1.0)) > 0.0);
    assert!(changed(&start, &later, size, right, (0.0, 1.0)) > 0.0);
    assert_eq!(start, draw(&dewy, &dewy, 0.0));
    // One tree's dew alone leaves the other side's air as it was.
    let one = draw(&dewy, &glowing, 0.0);
    let other = draw(&dewy, &glowing, 0.5);
    assert!(changed(&one, &other, size, left, (0.0, 1.0)) > 0.0);

    // A pair under two skies, or one tree not drawn whole, is refused by name.
    let mut row = *first.scene();
    row.sun_elevation += 5.0;
    second.set_scene(row);
    let refused = render_pair(&mut first, &mut second, [offset.x, offset.z], &camera, size);
    assert!(refused.unwrap_err().to_string().contains("one scene"));
    second.set_scene(*first.scene());
    second.set_view(telperion_render::View::Bare);
    let refused = render_pair(&mut first, &mut second, [offset.x, offset.z], &camera, size);
    assert!(refused.unwrap_err().to_string().contains("whole views"));
}
