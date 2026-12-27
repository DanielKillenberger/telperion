//! Smooth bark's three layers as pictures: lichen, lenticels and peel each
//! change the close-up alone, none of them moves a vertex, and all three back
//! at zero draw the frame they started from byte for byte. The two tables
//! that state them hold the resolution and redraw contracts every bark does.
mod common;
use common::surface;
#[path = "common/resolution.rs"]
mod resolution;
use telperion_core::{
    material::MaterialParams,
    mesh::{self, TreeMesh},
    presets::Preset,
    surface::SurfaceMesh,
};
use telperion_render::{
    render, shot_pose, Camera, Renderer, Shot, Still, View, GROUND_REACH, STILL_FORMAT,
};

/// fn-34's close-ups of the two barks, as their reference records state them.
const BEECH_BASE: &str =
    r#"{"azimuth":30,"elevation":0,"fill":1,"targetHeight":0.04,"fov":45,"distance":1.2}"#;
const BIRCH_BARK: &str =
    r#"{"azimuth":30,"elevation":0,"fill":1,"targetHeight":0.06,"fov":45,"distance":1.5}"#;

fn hash(mesh: &SurfaceMesh) -> u64 {
    // The chunks laid end to end: the hash the flat wood had.
    let mesh = mesh.flattened();
    mesh.positions
        .iter()
        .chain(&mesh.normals)
        .chain(&mesh.coords)
        .flat_map(|v| v.to_le_bytes())
        .chain(mesh.indices.iter().flat_map(|v| v.to_le_bytes()))
        .fold(14695981039346656037, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(1099511628211)
        })
}

/// The trees a bark's resolution is read over, and the parts of its map on
/// each, one per seed.
const TREES: u32 = 8;
const PLACES: u32 = 2;

/// The age the wood checks build at: a tree, not the staged close-up's.
const YOUNG: f64 = 20.0;

fn changed(a: &Still, b: &Still) -> f64 {
    a.rgba
        .iter()
        .zip(&b.rgba)
        .map(|(x, y)| f64::from(x.abs_diff(*y)))
        .sum::<f64>()
        / a.rgba.len() as f64
}

/// The preset's tree at 80, whose trunk carries a close-up as the
/// mature scaffold tree's did; a preset with no engine species dressed on
/// the engine beech's structure (fn-198).
fn family(preset: Preset, seed: u32) -> telperion_core::Family {
    let mut family = preset.parameters();
    (family.age, family.skeleton.seed) = (80.0, seed);
    family
}

/// A tree of the preset on stage (`family`), and the close-up's pose.
fn staged(
    renderer: &mut Renderer,
    (preset, seed): (Preset, u32),
    shot: &str,
    size: (u32, u32),
) -> (TreeMesh, Camera) {
    let family = family(preset, seed);
    let tree = mesh::drawn(&family).unwrap();
    renderer.submit(&tree).unwrap();
    renderer.set_material(family.material);
    renderer.set_figure(false);
    let bounds = renderer.bounds().unwrap();
    let aspect = f64::from(size.0) / f64::from(size.1);
    let camera = shot_pose(bounds, aspect, GROUND_REACH, &Shot::parse(shot).unwrap());
    (tree, camera)
}

#[test]
fn each_smooth_layer_changes_the_close_up_and_moves_no_wood() {
    let Some(gpu) = common::gpu() else { return };
    let size = (480, 360);
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let (_, camera) = staged(&mut renderer, (Preset::SilverBirch, 1), BIRCH_BARK, size);
    renderer.set_view(View::Bare);
    let shipped = Preset::SilverBirch.parameters().material;
    let plain = MaterialParams {
        lichen_strength: 0.0,
        lenticel_strength: 0.0,
        peel_curl: 0.0,
        ..shipped
    };
    renderer.set_material(plain);
    let before = render(&mut renderer, &camera, size.0, size.1).unwrap();
    // A material row reaches no stage before the shader, so a young tree
    // shows it moves no wood as well as the staged one at 80 does, at a
    // fraction of the build.
    let young = |material| {
        let mut family = family(Preset::SilverBirch, 1);
        (family.age, family.material) = (YOUNG, material);
        hash(surface(&mesh::build(&family).unwrap()))
    };
    let shipped_wood = young(shipped);
    for (name, row) in [
        (
            "lichen",
            MaterialParams {
                lichen_strength: shipped.lichen_strength,
                ..plain
            },
        ),
        (
            "lenticel",
            MaterialParams {
                lenticel_strength: shipped.lenticel_strength,
                ..plain
            },
        ),
        (
            "peel",
            MaterialParams {
                peel_curl: shipped.peel_curl,
                ..plain
            },
        ),
    ] {
        assert_eq!(
            shipped_wood,
            young(row),
            "{name} moved the wood the core hands up"
        );
        renderer.set_material(row);
        let on = render(&mut renderer, &camera, size.0, size.1).unwrap();
        let moved = changed(&before, &on);
        eprintln!("{name}: mean {moved:.4}/255 over the birch's close-up");
        assert!(moved > 0.2, "{name} changed almost nothing: {moved}/255");
    }
    renderer.set_material(plain);
    let again = render(&mut renderer, &camera, size.0, size.1).unwrap();
    assert_eq!(
        before.rgba, again.rgba,
        "the layers at zero did not return the frame"
    );
}

#[test]
fn the_smooth_barks_hold_the_resolution_and_redraw_contracts() {
    let Some(gpu) = common::gpu() else { return };
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    let mut measured = Vec::new();
    for (preset, shot) in [
        (Preset::EuropeanBeech, BEECH_BASE),
        (Preset::SilverBirch, BIRCH_BARK),
    ] {
        // One trunk stands nearer or thicker than the next: of eight birches
        // one passed the bounds since the trunk lost its hidden rules and none
        // before, at 4.67 and 4.61 on average (27 Dec 2026).
        let (mut errors, mut pixels) = (Vec::new(), 0);
        for seed in 1..=TREES {
            let (_, camera) = staged(&mut renderer, (preset, seed), shot, (1600, 1000));
            renderer.set_view(View::Clay);
            let clay = resolution::settled(&mut renderer, &camera, 800, 500);
            let mask = resolution::wood_mask(&clay);
            assert!(
                mask.len() > 20_000,
                "{preset:?} {seed}: too little wood in the close-up: {}",
                mask.len()
            );
            pixels += mask.len();
            renderer.set_view(View::Bare);
            for place in 0..PLACES {
                renderer.set_family(&family(preset, seed + place * TREES));
                let high = resolution::settled(&mut renderer, &camera, 1600, 1000);
                let low = resolution::settled(&mut renderer, &camera, 800, 500);
                if (seed, place) == (1, 0) {
                    let again = resolution::settled(&mut renderer, &camera, 800, 500);
                    assert_eq!(
                        low.rgba, again.rgba,
                        "{preset:?}: the identical close-up changed"
                    );
                }
                errors.extend(resolution::masked_errors(&high, &low, &mask));
            }
        }
        let (mean, p95) = resolution::agreement(errors);
        eprintln!("{preset:?} close-up: {pixels} pixels, mean {mean:.4}/255, p95 {p95:.2}/255");
        // fn-383/fn-384: calibrated birch lenticel/white-bark contrast measures
        // mean 3.53 / p95 15.0 (+0.5 / +2.0 rule); beech holds 3.0 / 12.0.
        // Read on settled stills since 23 Dec 2026: the bound before stood on
        // a first frame drawn coarser than the view settles at. Settled, the
        // birch reads 4.65 / 17.0, with the bark relief's one shape as before
        // it, so the same rule gives 5.15 / 19.0.
        // Since 27 Dec 2026 a tree's seed picks its part of the map, and the
        // parts of the birch's read 4.78 to 5.32. The bounds are unchanged and
        // hold the pixels of all trees and parts taken together.
        let (mean_bound, p95_bound) = match preset {
            Preset::SilverBirch => (5.15, 19.0),
            _ => (3.0, 12.0),
        };
        measured.push((
            format!("{preset:?} close-up"),
            mean,
            p95,
            mean_bound,
            p95_bound,
        ));
    }
    let summary: Vec<_> = measured
        .iter()
        .map(|(n, m, p, b, _)| (n.clone(), *m, *p, *b))
        .collect();
    resolution::record("smooth_bark", &summary);
    assert!(
        measured
            .iter()
            .all(|(_, mean, p95, bound, tail)| mean <= bound && p95 <= tail),
        "smooth bark aliases across resolution: {measured:?}"
    );
}
