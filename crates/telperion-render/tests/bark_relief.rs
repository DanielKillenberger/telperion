//! The bark's furrows are cut once, close and far: no dotted lines, black
//! slits or holes at the trunk, the flare or a fork, the same depth however far
//! the eye steps back while the picture resolves it, and no jump on the way.
//!
//! Cut twice, by a mesh that let go of them at a distance in metres (master
//! at e891707f2), the oak showed 72 to 123 lone pixels in 10,000 at five of
//! these views and 299 to 970 black ones at five, both trees' outlines were
//! smooth from two metres on, and the steps back jumped by 1.08 (oak) and
//! 1.06 (pine).
mod common;
#[path = "common/trunk.rs"]
mod trunk;

use telperion_core::{math::Vec3, mesh, presets::Preset, Family};
use telperion_render::{
    render, Camera, ForestRenderer, Renderer, SceneRow, Still, TreePlacement, View, STILL_FORMAT,
};

const SIZE: u32 = 800;
const EDGE: usize = SIZE as usize;
/// Metres the view spans at one metre, by `trunk::look`'s field of view.
const SPAN: f64 = 0.688_655;

/// The furrowed barks the owner's pictures were judged on, bare of leaves.
fn trees() -> [(Preset, f64); 2] {
    [(Preset::OregonWhiteOak, 40.0), (Preset::ScotsPine, 50.0)]
}

struct Tree {
    renderer: Renderer,
    family: Family,
    curve: telperion_core::surface::Curve,
    sun: f64,
}

impl Tree {
    fn grow(preset: Preset, age: f64) -> Option<Self> {
        let gpu = common::gpu()?;
        let mut family = preset.parameters();
        family.skeleton.seed = 7;
        family.age = age;
        let mut tree = mesh::drawn(&family).unwrap();
        tree.foliage.instances = Default::default();
        let mut renderer = Renderer::new(gpu, STILL_FORMAT);
        renderer.submit(&tree).unwrap();
        renderer.set_family(&family);
        renderer.set_figure(false);
        renderer.set_view(View::Bare);
        Some(Self {
            renderer,
            family,
            curve: tree.curve,
            sun: SceneRow::default().sun_azimuth,
        })
    }

    /// The bark at `height`, from `azimuth` degrees off the sun's.
    fn look(&self, height: f64, azimuth: f64, elevation: f64, distance: f64) -> Camera {
        trunk::look(&self.curve, height, self.sun + azimuth, elevation, distance)
    }

    fn still(&mut self, camera: &Camera) -> Still {
        render(&mut self.renderer, camera, SIZE, SIZE).unwrap()
    }

    /// The trunk's left and right edge in each row of sky above the middle.
    fn edges(&mut self, camera: &Camera, rows: usize) -> Vec<[usize; 2]> {
        let still = self.still(camera);
        let at = |x: usize, y: usize| -> [u8; 3] {
            let i = (y * EDGE + x) * 4;
            [still.rgba[i], still.rgba[i + 1], still.rgba[i + 2]]
        };
        let sky = |x, y, from: [u8; 3]| at(x, y).iter().zip(from).all(|(a, b)| a.abs_diff(b) <= 12);
        (EDGE / 2 - rows..EDGE / 2)
            .map(|y| {
                let (left, right) = (at(0, y), at(EDGE - 1, y));
                [
                    (0..EDGE).find(|&x| !sky(x, y, left)).unwrap(),
                    (0..EDGE).rfind(|&x| !sky(x, y, right)).unwrap(),
                ]
            })
            .collect()
    }
}

/// Every pixel's luminance in its encoded value, 0 to 1.
fn luminance(still: &Still) -> Vec<f32> {
    let pixels = still.rgba.as_chunks::<4>().0;
    pixels
        .iter()
        .map(|p| {
            (0.2126 * f32::from(p[0]) + 0.7152 * f32::from(p[1]) + 0.0722 * f32::from(p[2])) / 255.0
        })
        .collect()
}

/// How many pixels in ten thousand of the picture's middle stand alone:
/// darker, or brighter, than at least seven of their eight neighbours by 6 %
/// of white. A dotted line is a row of them.
fn lone(still: &Still) -> f64 {
    let light = luminance(still);
    let (rows, columns) = (200..600, 250..550);
    let count = rows.len() * columns.len();
    let alone = rows
        .flat_map(|y| columns.clone().map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let here = light[y * EDGE + x];
            let (mut darker, mut brighter) = (0, 0);
            for (i, j) in (0..9).map(|k| (k % 3, k / 3)).filter(|&at| at != (1, 1)) {
                let there = light[(y + j - 1) * EDGE + x + i - 1];
                darker += u32::from(there - here > 0.06);
                brighter += u32::from(here - there > 0.06);
            }
            darker >= 7 || brighter >= 7
        })
        .count();
    1e4 * alone as f64 / count as f64
}

/// How many pixels in ten thousand of the picture's middle are black: under a
/// seventh of its median. A slit between two torn plates is a line of them, a
/// spike throws a patch, and a furrow's floor in the open light has few.
fn black(still: &Still) -> f64 {
    let light = luminance(still);
    let mut middle: Vec<f32> = (200..600)
        .flat_map(|y| light[y * EDGE + 250..y * EDGE + 550].iter().copied())
        .collect();
    middle.sort_by(f32::total_cmp);
    let floor = middle[middle.len() / 2] / 7.0;
    1e4 * middle.partition_point(|&l| l < floor) as f64 / middle.len() as f64
}

#[test]
fn close_bark_shows_no_dotted_lines_or_holes() {
    for (preset, age) in trees() {
        let Some(mut tree) = Tree::grow(preset, age) else {
            return;
        };
        let (fork, _) = trunk::fork(&tree.curve).expect("a large limb");
        // The join and the flare's far side stand in the trunk's own shade,
        // which is black by right.
        for (name, shaded, camera) in [
            ("nose at the bark", false, tree.look(1.4, 35.0, 0.0, 0.3)),
            ("half a metre", false, tree.look(1.4, 35.0, 0.0, 0.5)),
            ("trunk", false, tree.look(1.4, 35.0, 0.0, 1.0)),
            ("flare", false, tree.look(0.25, 20.0, 20.0, 0.8)),
            ("flare, sun behind", true, tree.look(0.2, -60.0, 15.0, 1.0)),
            ("fork", false, tree.look(fork, 40.0, -40.0, 1.0)),
            ("from below", false, tree.look(fork, 150.0, -65.0, 0.8)),
            ("a root's join", true, tree.look(0.12, -30.0, 15.0, 0.6)),
        ] {
            let still = tree.still(&camera);
            let (dots, holes) = (lone(&still), black(&still));
            let found = format!("{preset:?} {name}: {dots:.1} lone, {holes:.1} black in 10,000");
            println!("{found}");
            assert!(dots < 50.0 && (shaded || holes < 200.0), "{found}");
        }
    }
}

/// The forest surfaces its wood by other passes than the Studio.
#[test]
fn a_forest_draws_the_same_close_bark() {
    for (preset, age) in trees() {
        let Some(gpu) = common::gpu() else { return };
        let mut family = preset.parameters();
        family.skeleton.seed = 7;
        family.age = age;
        let mut tree = mesh::drawn(&family).unwrap();
        tree.foliage.instances = Default::default();
        let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
        forest.set_scene(SceneRow::default());
        let stand = TreePlacement::new(Vec3::ZERO, 0.0);
        forest.add_tree_with_recipe(&tree, family, stand).unwrap();
        let sun = SceneRow::default().sun_azimuth;
        for (name, height, azimuth, elevation, distance) in [
            ("trunk", 1.4, 35.0, 0.0, 1.0),
            ("trunk from three metres", 1.4, 35.0, 0.0, 3.0),
            ("flare", 0.25, 20.0, 20.0, 0.8),
        ] {
            let camera = trunk::look(&tree.curve, height, sun + azimuth, elevation, distance);
            let dots = lone(&forest.render(&camera, SIZE, SIZE).unwrap());
            println!("{preset:?} in a forest, {name}: {dots:.1} lone pixels in 10,000");
            assert!(
                dots < 50.0,
                "{preset:?} in a forest, {name}: {dots:.1} lone pixels in 10,000"
            );
        }
    }
}

#[test]
fn a_furrow_keeps_its_depth_as_the_eye_steps_back() {
    for (preset, age) in trees() {
        let Some(mut tree) = Tree::grow(preset, age) else {
            return;
        };
        let furrowed = tree.family.material;
        let mut smooth = furrowed;
        smooth.ridge_scale = 0.0;
        // How far the furrows move the trunk's outline, in metres. A pine's
        // move it by less than a pixel, so one side is chance: with 35 degrees
        // alone 14 of 25 seeds passed, both before leaves were renewed by share
        // and after, and with the mean of four sides 21 and 22. None is smooth.
        let mut from = |azimuth: f64, distance: f64| {
            let camera = tree.look(1.4, azimuth, 0.0, distance);
            let pixel = SPAN * distance / f64::from(SIZE);
            let rows = ((0.3 / pixel) as usize).min(360);
            tree.renderer.set_material(smooth);
            let _ = tree.still(&camera);
            let plain = tree.edges(&camera, rows);
            tree.renderer.set_material(furrowed);
            let _ = tree.still(&camera);
            let cut = tree.edges(&camera, rows);
            let moved = plain.iter().zip(&cut);
            let moved: usize = moved
                .map(|(a, b)| a[0].abs_diff(b[0]) + a[1].abs_diff(b[1]))
                .sum();
            moved as f64 / (2 * rows) as f64 * pixel
        };
        let sides = [35.0, 80.0, 125.0, 170.0];
        let mut depth = |distance| {
            let each = sides.map(|side| from(side, distance));
            assert!(
                each.iter().all(|&side| side > 0.0),
                "{preset:?} at {distance} m: a side is smooth, {each:?}"
            );
            each.iter().sum::<f64>() / 4.0
        };
        // By eight metres the furrows move the outline by less than half
        // a pixel, and only the light still shows them.
        let near = depth(1.0);
        for distance in [0.5, 2.0, 3.0, 5.0] {
            let here = depth(distance);
            println!(
                "{preset:?} at {distance} m: {:.2} mm of {:.2}",
                1e3 * here,
                1e3 * near
            );
            assert!(
                here > 0.5 * near,
                "{preset:?} at {distance} m: {here} of {near}"
            );
        }
    }
}

#[test]
fn a_slow_step_back_never_jumps() {
    for (preset, age) in trees() {
        let Some(mut tree) = Tree::grow(preset, age) else {
            return;
        };
        let mut before: Option<Vec<f32>> = None;
        let mut steps: Vec<(f64, f32)> = Vec::new();
        // Past 20 m, so through the pixels where the mesh hands the furrows
        // back to the ray, 8 to 16 m here.
        for k in 0..220 {
            let distance = 1.5 * 1.012_f64.powi(k);
            let light = luminance(&tree.still(&tree.look(1.4, 35.0, 0.0, distance)));
            if let Some(before) = &before {
                let change: f32 = light.iter().zip(before).map(|(a, b)| (a - b).abs()).sum();
                steps.push((distance, change / light.len() as f32));
            }
            before = Some(light);
        }
        // Every step changes the picture as much as the steps beside it.
        let jump = steps
            .windows(3)
            .map(|s| (2.0 * s[1].1 / (s[0].1 + s[2].1), s[1].0))
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap();
        println!(
            "{preset:?}: the largest jump {:.3} at {:.2} m",
            jump.0, jump.1
        );
        assert!(
            jump.0 < 1.04,
            "{preset:?} jumps by {:.3} at {:.2} m",
            jump.0,
            jump.1
        );
    }
}
