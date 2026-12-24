//! fn-246: leaves and flowers under two pixels on screen are thinned by
//! a share that follows their size, and the ones kept are enlarged so the
//! crown covers what it covered. Judged against the same crown drawn at four
//! times the resolution, where none of it is thinned.
mod common;

use telperion_core::mesh;
use telperion_render::{hero_pose, render, Renderer, Still, View, GROUND_REACH, STILL_FORMAT};

/// How far the far florets may cover from the same florets at four times
/// the resolution, as a share of the latter. The floret card below 4 px is
/// the owner's decision (fn-246 FPS.md, 2026-10-09, on the labelled
/// comparison https://claude.ai/artifact/8WwaynDsif2JekPvHDDtDi), accepted
/// past the crown bound on his look. Measured: 25.4% with the card, 14.8%
/// without it, on florets along the shoots. Seated at the shoots' tips
/// (fn-253) the florets cluster and overlap, and the beech at 20 read 31
/// to 47% as only the box its florets are packed against moved: its few
/// florets left the figure to which of them thinning kept. At 40 the same
/// three boxes read 30.1, 27.6 and 28.4%, a spread of 2.5 points; the bound
/// is the first, measured with the shipped box, plus 10 points (host,
/// 2026-10-10). Re-taken at the merge of F4 (fn-254's f32 growth among
/// it): 27.5, 27.8 and 28.8%, so 37.5%. A card per inflorescence was tried and measured 87 to 131%
/// (fn-253 SEATS.md), so the floret's card stays, and the owner's eye
/// against the 4x reference is the gate this number stands behind.
const BLOSSOM_BOUND: f64 = 0.375;

/// A delivered sRGB value as linear light, the space a box average is
/// taken in.
fn linear(v: u8) -> f64 {
    let c = f64::from(v) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// The renderer's rule for the size of the leaves kept is the core's, which
/// the forest reads on the CPU.
#[test]
fn the_shader_enlarges_a_kept_leaf_as_the_core_does() {
    let Some(gpu) = common::gpu() else { return };
    let source = format!(
        "{}
@group(0) @binding(0) var<storage, read> given: array<vec4f>;
@group(0) @binding(1) var<storage, read_write> found: array<vec4f>;
@compute @workgroup_size(1)
fn main(@builtin(global_invocation_id) id: vec3u) {{
    let at = given[id.x];
    found[id.x] = vec4f(leaf_enlarged(at.x, at.y));
}}",
        include_str!("../src/shaders/leaf.wgsl")
    );
    let shares = [1.0, 0.5, 0.25, 0.06, 0.001];
    let at = |share| [0.0, 0.11, 0.33].map(|overlap| [share, overlap, 0.0, 0.0]);
    let given: Vec<[f32; 4]> = shares.into_iter().flat_map(at).collect();
    for ([share, overlap, ..], [drawn, ..]) in
        given.iter().zip(common::compute(&gpu, &source, &given))
    {
        let expected = telperion_core::foliage::enlarged(*share, *overlap);
        assert!(
            (drawn / expected - 1.0).abs() < 1e-3,
            "share {share}, overlap {overlap}: {drawn} for {expected}"
        );
    }
}

#[test]
fn a_crown_of_small_leaves_draws_fewer_and_covers_the_same() {
    let Some(gpu) = common::gpu() else { return };
    let family = common::ordinary();
    let tree = mesh::build(&family).expect("the tree grew");
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);
    let crown = tree.foliage_instances() as u32;
    common::mask_leaves(&mut renderer, &tree, &family);
    let mut covered = |size: u32| {
        let share = common::masked_share(&render(&mut renderer, &camera, size, size).unwrap());
        let drawn = crown - renderer.level_counts().unwrap().last().unwrap();
        (share, drawn)
    };
    let (small, drawn) = covered(80);
    let (large, fine_drawn) = covered(320);
    eprintln!("drawn {drawn} of {crown} at 80 px, {fine_drawn} at 320; covered {small:.4} against {large:.4}");
    assert!(
        f64::from(drawn) < 0.5 * f64::from(fine_drawn),
        "small leaves were not thinned: {drawn} drawn against {fine_drawn}"
    );
    assert!(
        (small - large).abs() <= 0.2 * large,
        // Unthinned, the 96 px crown read 0.0305 against 0.0280 (9% over):
        // the bound holds thinning to that resolution gap and a little more.
        "the thinned crown covers {small:.4} of the frame against {large:.4}"
    );
}

/// A device without multisampling, and the water's mirror, see one sample a
/// pixel. A far cut leaf covers as much there: its lobes are not filled in.
#[test]
fn one_sample_a_pixel_covers_what_four_do() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = telperion_core::presets::Preset::OregonWhiteOak.parameters();
    family.age = 30.0;
    let tree = mesh::build(&family).expect("the tree grew");
    let camera = hero_pose(tree.bounds, 1.0, GROUND_REACH);
    let [one, four] = [1, 4].map(|samples| {
        let mut renderer = Renderer::with_samples(gpu.clone(), STILL_FORMAT, samples);
        common::mask_leaves(&mut renderer, &tree, &family);
        common::masked_share(&render(&mut renderer, &camera, 160, 160).unwrap())
    });
    eprintln!("one sample covers {one:.4}, four {four:.4}");
    assert!(
        (one - four).abs() <= 0.05 * four,
        "{one:.4} against {four:.4}"
    );
}

/// A beech whose outer ages flower with the cherry's blossom (fn-216's
/// overlay, as `organ_coverage.rs` draws it), at 40: enough florets at its
/// shoots' tips that the card's figure no longer turns on which of them
/// thinning keeps (fn-253).
fn blossoming() -> telperion_core::Family {
    use telperion_core::{foliage::BloomParams, presets::Preset};
    let mut f = Preset::EuropeanBeech.parameters();
    (f.age, f.skeleton.seed) = (40.0, 1);
    f.supernatural.enabled = true;
    f.supernatural.flowering.set(12, 1.0);
    f.bloom = BloomParams {
        florets: 4.0,
        droop: 0.6,
        pedicel: 0.03,
        spread: 60.0,
        open: 75.0,
        petal_length: 0.014,
        petal_width: 0.012,
        petal_widest: 0.62,
        petal_cup: 0.35,
        scatter: 0.12,
        ..BloomParams::default()
    };
    f
}

/// The share of the frame the florets cover through the organ mask, in
/// linear light.
fn floret_share(still: &Still) -> f64 {
    let pixels = still.rgba.chunks(4);
    pixels.clone().map(|p| linear(p[1])).sum::<f64>() / pixels.len() as f64
}

#[test]
fn far_florets_drawn_as_cards_cover_what_the_florets_cover() {
    let Some(gpu) = common::gpu() else { return };
    let family = blossoming();
    let tree = mesh::build(&family).expect("the tree grew");
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).expect("the tree fits the device");
    renderer.set_family(&family);
    renderer.set_view(View::Clay);
    renderer.set_organ_mask(true);
    let camera = hero_pose(renderer.bounds().unwrap(), 4.0 / 3.0, GROUND_REACH);
    let (w, h) = (320, 240);
    renderer.pin_curve_viewport(Some((w, h)));
    let near = floret_share(&render(&mut renderer, &camera, w * 4, h * 4).unwrap());
    let far = floret_share(&render(&mut renderer, &camera, w, h).unwrap());
    eprintln!("florets cover {far:.5} at {w} px against {near:.5} at four times it");
    assert!(
        (far - near).abs() <= BLOSSOM_BOUND * near,
        "the far florets cover {far:.5} against {near:.5}"
    );
}
