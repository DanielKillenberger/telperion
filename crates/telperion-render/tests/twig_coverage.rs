//! A 1.5 mm shoot spans only 0.24 pixels in radius here. Test its
//! connectivity at multiple subpixel phases, including the tapered tip.
use crate::common;
use std::sync::Arc;
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::Preset,
    surface::{Curve, CurvePoint, CurveRun},
    Family,
};
use telperion_render::{
    render, Camera, ForestRenderer, ForestTier, Renderer, SceneRow, Still, TierPolicy,
    TreePlacement, STILL_FORMAT,
};

const SIZE: u32 = 512;
const PPM: f64 = 160.0;

fn scene() -> SceneRow {
    SceneRow {
        wind_strength: 0.0,
        ..Default::default()
    }
}

fn camera(distance: f64) -> Camera {
    Camera {
        position: Vec3::new(0.0, 5.0, distance),
        target: Vec3::new(0.0, 5.0, 0.0),
        field_of_view: 2.0 * (1.6 / distance).atan().to_degrees(),
        near: 0.05,
        far: 100.0,
    }
}

fn shoot(tip_radius: f64) -> (Family, TreeMesh) {
    let mut family = Preset::SilverBirch.parameters();
    family.age = 5.0;
    let mut mesh = mesh::drawn(&family).unwrap();
    mesh.foliage.instances = Default::default();
    mesh.organ = None;
    let angle = 0.12_f64.atan();
    let tip = |t: f64| CurvePoint {
        centre: Vec3::new(0.12 * t, 5.0 + t, 0.0),
        radius: 0.0015 + t * (tip_radius - 0.0015),
        along: 5.0 + t,
        normal: Vec3::new(angle.cos(), -angle.sin(), 0.0),
        binormal: -Vec3::Z,
        sky_visibility: 1.0,
    };
    let mut base = tip(0.0);
    base.radius = 0.04;
    let run = CurveRun {
        first: 0,
        count: 2,
        trunk: true,
        aerial: false,
        cut: false,
        dead: false,
        fibre: false,
        root: false,
        parent: u32::MAX,
        section: None,
        largest_radius: base.radius,
    };
    mesh.curve = Curve::of_runs(
        vec![
            CurvePoint {
                centre: Vec3::ZERO,
                along: 0.0,
                ..base
            },
            base,
            tip(0.0),
            tip(0.5),
            tip(1.0),
        ],
        vec![
            run,
            CurveRun {
                first: 2,
                count: 3,
                trunk: false,
                aerial: false,
                cut: false,
                dead: false,
                fibre: false,
                root: false,
                parent: 0,
                largest_radius: 0.0015,
                section: None,
            },
        ],
    );
    mesh.bounds = mesh.curve.bounds().unwrap();
    (family, mesh)
}

fn check(still: &Still, x_offsets: &[f64]) {
    check_at(still, x_offsets, PPM);
}

fn check_at(still: &Still, x_offsets: &[f64], ppm: f64) {
    let mut gaps = 0;
    let mut width = 0;
    for offset in x_offsets {
        for row in 10..ppm as usize - 5 {
            let x = (256.0 + ppm * offset + (row as f64 + 0.5) * 0.12).floor() as usize;
            let y = 255 - row;
            let value = |x| {
                let i = 4 * (y * SIZE as usize + x);
                still.rgba[i..i + 3].iter().map(|&v| v as i32).sum::<i32>()
            };
            let bg = (value(x - 5) + value(x + 5)) / 2;
            let covered = (x - 2..=x + 2).filter(|&i| bg - value(i) > 20).count();
            gaps += usize::from(covered == 0);
            width = width.max(covered);
        }
    }
    println!(
        "missing rows={gaps}/{} maximum width={width}",
        x_offsets.len() * (ppm as usize - 15)
    );
    assert_eq!(gaps, 0);
    assert!(width <= 2);
}

#[test]
fn standalone_shoot_is_connected() {
    let Some(gpu) = common::gpu() else { return };
    for tip_radius in [0.00075, 0.0003] {
        let (family, mesh) = shoot(tip_radius);
        let mut hero = Renderer::new(gpu.clone(), STILL_FORMAT);
        hero.set_scene(scene());
        hero.set_family(&family);
        hero.submit(&mesh).unwrap();
        for (distance, offset) in [(2.0, 0.0), (0.4, 3.5 * 0.311)] {
            let mut cam = camera(distance);
            cam.position.x -= offset;
            cam.target.x -= offset;
            check(&render(&mut hero, &cam, SIZE, SIZE).unwrap(), &[offset]);
        }
    }
}

/// The light each row of pixels takes from one shoot under a low sun at its
/// side, against nothing: the darkest and the brightest row over the middle one.
fn light_along(still: &Still) -> [f64; 2] {
    let rows = still.rgba.chunks(4 * still.width as usize);
    let mut rows: Vec<f64> = rows
        .map(|row| row.chunks(4).map(|p| common::linear(p[1])).sum())
        .skip(SIZE as usize / 2 + 5 - PPM as usize)
        .take(PPM as usize - 15)
        .collect();
    rows.sort_by(f64::total_cmp);
    let middle = rows[rows.len() / 2];
    [rows[0] / middle, rows[rows.len() - 1] / middle]
}

/// A shoot under a pixel is lit as the whole of its round, not by the side a
/// sample chances on, which strewed black pixels over a crown of needles.
#[test]
fn a_shoot_under_a_pixel_shows_no_black_pixels() {
    let Some(gpu) = common::gpu() else { return };
    let (family, mesh) = shoot(0.00075);
    let scene = SceneRow {
        sun_azimuth: 90.0,
        sun_elevation: 10.0,
        ..common::unlit()
    };
    let mut studio = Renderer::new(gpu.clone(), STILL_FORMAT);
    studio.set_scene(scene);
    studio.set_figure(false);
    studio.submit(&mesh).unwrap();
    studio.set_family(&family);
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(scene);
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        ..Default::default()
    });
    forest
        .add_tree(&mesh, &family, TreePlacement::new(Vec3::ZERO, 0.0))
        .unwrap();
    // Across the view, then leaning 45 degrees into it.
    for lean in [0.0_f64, 45.0] {
        let mut view = camera(2.0);
        let (up, back) = lean.to_radians().sin_cos();
        view.position = view.target + Vec3::new(0.0, up, back) * 2.0;
        for _ in 0..16 {
            forest.render(&view, 64, 64).unwrap();
        }
        let stills = [
            ("Studio", render(&mut studio, &view, SIZE, SIZE).unwrap()),
            ("forest", forest.render(&view, SIZE, SIZE).unwrap()),
        ];
        for (name, still) in stills {
            let [darkest, brightest] = light_along(&still);
            eprintln!("{name}, {lean}: {darkest:.2} to {brightest:.2} of the middle row");
            // By chance of side they read 0.43 to 1.54, and 0.71 to 1.29 as a whole.
            assert!(
                darkest > 0.65 && brightest < 1.35,
                "{name}, {lean}: {darkest:.2} to {brightest:.2}"
            );
        }
    }
}

#[test]
fn eight_streamed_shoots_are_connected() {
    let Some(gpu) = common::gpu() else { return };
    for tip_radius in [0.00075, 0.0003] {
        let (family, mesh) = shoot(tip_radius);
        let mut forest = ForestRenderer::new(gpu.clone(), STILL_FORMAT);
        forest.set_scene(scene());
        forest.set_tier_policy(TierPolicy {
            max_heroes: 8,
            forced: Some(ForestTier::Hero),
            ..Default::default()
        });
        let offsets = std::array::from_fn::<_, 8, _>(|i| (i as f64 - 3.5) * 0.311);
        let mut coarse = mesh.clone();
        coarse.curve = Curve::of_runs(mesh.curve.points[..2].to_vec(), vec![mesh.curve.runs[0]]);
        for x in offsets {
            let id = forest
                .add_tree_streaming(
                    &coarse,
                    &family,
                    TreePlacement::new(Vec3::new(x, 0.0, 0.0), 0.0),
                )
                .unwrap();
            forest.submit_hero_mesh(id, Arc::new(mesh.clone())).unwrap();
        }
        let frame = forest.frame("twigs", (SIZE, SIZE));
        for _ in 0..16 {
            forest.draw(&camera(2.0), (SIZE, SIZE), frame.target());
        }
        // At 65 px/m a 0.75 mm tip still clears the coverage ramp.
        // A close-mid Hero should show the shoot before reaching 105 px/m.
        if tip_radius == 0.00075 {
            let mut approach = camera(8.0);
            approach.field_of_view = 2.0 * (256.0_f64 / (65.0 * 8.0)).atan().to_degrees();
            check_at(
                &forest.render(&approach, SIZE, SIZE).unwrap(),
                &offsets,
                65.0,
            );
        }
        // Hold projected scale fixed and widen the FOV. The outer
        // shoots approach the frustum edges, far from the optical axis.
        for distance in [2.0, 0.4] {
            check(
                &forest.render(&camera(distance), SIZE, SIZE).unwrap(),
                &offsets,
            );
        }
    }
}
