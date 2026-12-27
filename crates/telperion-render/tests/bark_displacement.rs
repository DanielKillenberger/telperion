//! Close-up hero trunk silhouette displacement contracts:
//! 1. Mature ridged bark displaces trunk vertices outward at close/macro range,
//!    visibly breaking the smooth cylinder silhouette against the sky.
//! 2. Thin limbs/twigs (`radius <= ridge`), distant views, clay rooms, and
//!    zero-ridge materials experience exact `0.0000 mm` displacement.
use crate::common;
use telperion_core::{material::MaterialParams, math::Vec3, mesh, presets::Preset};
use telperion_render::{render, Camera, DiagnosticMode, Renderer, View, STILL_FORMAT};

#[test]
fn close_silhouette_displaces_mature_trunk_and_leaves_clay_and_twigs_untouched() {
    let Some(gpu) = common::gpu() else { return };
    let mut family = Preset::OregonWhiteOak.parameters();
    family.skeleton.seed = 7;
    let tree = mesh::drawn(&family).unwrap();
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_figure(false);

    // Close-up framing the trunk silhouette against open sky.
    let camera = Camera {
        position: Vec3::new(0.85, 0.90, -0.85),
        target: Vec3::new(0.0, 0.85, 0.0),
        field_of_view: 43.0,
        near: 0.01,
        far: 200.0,
    };

    // Clay room must remain bit-identical regardless of bark ridge parameters.
    renderer.set_view(View::Clay);
    renderer.set_material(family.material);
    let clay_ridged = render(&mut renderer, &camera, 480, 360).unwrap();
    let flat_mat = MaterialParams {
        ridge_scale: 0.0,
        ..family.material
    };
    renderer.set_material(flat_mat);
    let clay_flat = render(&mut renderer, &camera, 480, 360).unwrap();
    assert_eq!(
        clay_ridged.rgba, clay_flat.rgba,
        "bark silhouette displacement leaked into clay room"
    );

    // In Bare view, mature ridged bark must displace the trunk silhouette outward
    // relative to the undisplaced smooth cylinder (ridge_scale = 0).
    // Compare each pixel against that row's open-sky left border `(0, y)` so
    // the HDR vertical sky gradient never aliases into the trunk mask.
    let sky_mask = |still: &telperion_render::Still| -> Vec<bool> {
        let w = still.width as usize;
        let h = still.height as usize;
        let mut mask = vec![false; w * h];
        for y in 0..h {
            let l_idx = (y * w) * 4;
            let bg = [
                still.rgba[l_idx],
                still.rgba[l_idx + 1],
                still.rgba[l_idx + 2],
            ];
            if bg[2] <= bg[1] + 6 {
                continue;
            }
            for x in 0..w {
                let idx = (y * w + x) * 4;
                mask[y * w + x] = still.rgba[idx].abs_diff(bg[0]) <= 12
                    && still.rgba[idx + 1].abs_diff(bg[1]) <= 12
                    && still.rgba[idx + 2].abs_diff(bg[2]) <= 12;
            }
        }
        mask
    };

    renderer.set_view(View::Bare);
    renderer.set_material(flat_mat);
    let _ = render(&mut renderer, &camera, 480, 360).unwrap();
    let bare_flat = render(&mut renderer, &camera, 480, 360).unwrap();
    renderer.set_material(family.material);
    let _ = render(&mut renderer, &camera, 480, 360).unwrap();
    let bare_ridged = render(&mut renderer, &camera, 480, 360).unwrap();

    // Inspect the upper sky-backed band (strictly above the hazy horizon).
    let flat_sky = sky_mask(&bare_flat);
    let ridged_sky = sky_mask(&bare_ridged);
    let mut expanded = 0usize;
    let mut receded = 0usize;
    for y in 20..145 {
        for x in 0..480 {
            let idx = y * 480 + x;
            if flat_sky[idx] && !ridged_sky[idx] {
                expanded += 1;
            } else if !flat_sky[idx] && ridged_sky[idx] {
                receded += 1;
            }
        }
    }
    eprintln!("close silhouette delta: expanded={expanded} px, receded={receded} px");
    assert!(
        expanded > 40,
        "mature oak close-up silhouette did not displace outward: expanded={expanded}"
    );
    assert!(
        receded > 0 && receded < expanded * 4,
        "bidirectional braided bark displacement must carve inward V-fissures without collapsing the trunk: expanded={expanded}, receded={receded}"
    );

    // At far whole-tree distance (> 10 m), silhouette displacement fades cleanly to 0.
    // Render a warmup frame first so the wood curve budget settles for the wider view.
    // Drawn black where nothing sways, as `far_cover` reads cover: a pixel then
    // says how much of it is wood and nothing of the bark's own shade.
    renderer.set_diagnostic_mode(DiagnosticMode::WindActivity);
    let far_cam = Camera {
        position: Vec3::new(9.0, 2.0, -9.0),
        target: Vec3::new(0.0, 2.0, 0.0),
        field_of_view: 38.0,
        near: 0.05,
        far: 200.0,
    };
    for seed in [4, 7] {
        family.skeleton.seed = seed;
        renderer.submit(&mesh::drawn(&family).unwrap()).unwrap();
        let [flat, ridged] = [flat_mat, family.material].map(|material| {
            renderer.set_material(material);
            let _ = render(&mut renderer, &far_cam, 320, 240).unwrap();
            render(&mut renderer, &far_cam, 320, 240).unwrap().rgba
        });
        let pixels = || flat.chunks_exact(4).zip(ridged.chunks_exact(4));
        let wood = pixels().filter(|(a, _)| a[1] < 40).count();
        let moved = pixels().filter(|(a, b)| a != b).count();
        eprintln!("oak {seed}: {moved} of {wood} black pixels moved far away");
        assert!(wood > 100, "oak {seed}: too little wood in black: {wood}");
        assert_eq!(
            moved, 0,
            "oak {seed}: silhouette displacement must vanish cleanly at distance"
        );
    }
}
