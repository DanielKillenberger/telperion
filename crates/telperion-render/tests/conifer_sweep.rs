//! The conifer level sweep, drawn and measured on the GPU: every level of a
//! spruce's and a pine's shoot at one camera, a walk toward each tree across
//! its switches in three lights, and the triangles and frame cost of eight
//! conifers.
//!
//!   CONIFER_SWEEP=<dir> cargo test --profile ci -p telperion-render \
//!     --test all conifer_sweep -- --ignored --nocapture --test-threads 1
use crate::common;
use std::path::PathBuf;
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    presets::Preset,
    Family,
};
use telperion_render::{
    render, write_png, Camera, ForestRenderer, Level, Renderer, SceneRow, Session, Still,
    TreePlacement, FIELD_OF_VIEW, STILL_FORMAT,
};

const CONIFERS: [(&str, Preset); 2] = [
    ("spruce", Preset::NorwaySpruce),
    ("pine", Preset::ScotsPine),
];
const CROP: (u32, u32) = (640, 480);
/// Pixels a metre spans at one metre in a 1080-line frame at the default lens.
fn focal() -> f64 {
    540.0 / (0.5 * FIELD_OF_VIEW).to_radians().tan()
}

fn out() -> PathBuf {
    let dir = PathBuf::from(std::env::var_os("CONIFER_SWEEP").expect("CONIFER_SWEEP=<dir>"));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn conifer(preset: Preset, seed: u32) -> (Family, TreeMesh) {
    let mut family = preset.parameters();
    (family.age, family.skeleton.seed) = (40.0, seed);
    let tree = mesh::drawn(&family).unwrap();
    (family, tree)
}

/// The sun's azimuth and elevation, and how far up the tree the crop aims:
/// across the crown, straight through it with its shadow toward the camera,
/// and from behind the camera.
const LIGHTS: [(&str, f64, f64, f64); 3] = [
    ("side", 132.0, 32.0, 0.55),
    ("back", 180.0, 16.0, 0.2),
    ("front", 20.0, 32.0, 0.55),
];

fn scene((_, sun_azimuth, sun_elevation, _): (&str, f64, f64, f64)) -> SceneRow {
    SceneRow {
        sun_azimuth,
        sun_elevation,
        ..SceneRow::default()
    }
}

/// A native-pixel crop of a 1080-line frame, `distance` from the crown's edge.
fn crop(tree: &TreeMesh, distance: f64, aim: f64) -> Camera {
    let (lo, hi) = (tree.bounds.min, tree.bounds.max);
    let target = Vec3::new(0.0, lo.y + aim * (hi.y - lo.y), 0.0);
    let reach = 0.25 * (hi.x - lo.x);
    Camera {
        position: target + Vec3::new(0.0, 0.0, distance + reach),
        target,
        field_of_view: 2.0 * (0.5 * f64::from(CROP.1) / focal()).atan().to_degrees(),
        near: 0.1,
        far: 400.0,
    }
}

/// Mean sRGB of a still, 0 to 255.
fn mean(still: &Still) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for pixel in still.rgba.chunks(4) {
        for (total, value) in sum.iter_mut().zip(pixel) {
            *total += f64::from(*value);
        }
    }
    sum.map(|s| s * 4.0 / still.rgba.len() as f64)
}

/// Mean absolute difference of two stills a channel, 0 to 255.
fn apart(a: &Still, b: &Still) -> f64 {
    let sum: u64 = a
        .rgba
        .iter()
        .zip(&b.rgba)
        .map(|(x, y)| u64::from(x.abs_diff(*y)))
        .sum();
    sum as f64 / (0.75 * a.rgba.len() as f64)
}

/// Every level alone where the ladder switches, at the finest level's camera.
#[test]
#[ignore = "GPU gallery"]
fn every_level_at_each_switch() {
    let out = out();
    let mut renderer = Renderer::new(common::gpu().unwrap(), STILL_FORMAT);
    renderer.set_figure(false);
    renderer.set_scene(scene(LIGHTS[0]));
    for (name, preset) in CONIFERS {
        let (family, tree) = conifer(preset, 1);
        let levels = &tree.foliage.element.levels;
        for distance in [8.0, 14.0, 20.0, 24.0, 34.0, 58.0] {
            let camera = crop(&tree, distance, LIGHTS[0].3);
            let mut finest: Option<Still> = None;
            for level in (0..levels.len()).rev() {
                renderer
                    .submit_at(&tree, Level::Forced(level as u32))
                    .unwrap();
                renderer.set_family(&family);
                let still = render(&mut renderer, &camera, CROP.0, CROP.1).unwrap();
                let tris = levels[level].indices.len() / 3;
                let file = format!("{name}-{distance:02.0}m-{tris:04}.png");
                write_png(&out.join(file), &still).unwrap();
                let step = finest.as_ref().map_or(0.0, |f| apart(f, &still));
                println!(
                    "{name} {distance:4.0} m, {tris:4} triangles ({:.1} px): mean {:.1?}, {step:.2} from the finest",
                    levels[level].deviation * focal() / distance,
                    mean(&still)
                );
                finest.get_or_insert(still);
            }
        }
    }
}

/// A walk toward each tree in the Forest renderer, frame by frame.
#[test]
#[ignore = "GPU gallery"]
fn walking_up_to_a_conifer() {
    const FRAMES: usize = 240;
    let out = out();
    for (name, preset) in CONIFERS {
        let (family, tree) = conifer(preset, 1);
        let far: f64 = if name == "pine" { 110.0 } else { 55.0 };
        let mut forest = ForestRenderer::new(common::gpu().unwrap(), STILL_FORMAT);
        forest.add_tree(&tree, &family, Default::default()).unwrap();
        for light in LIGHTS {
            forest.set_scene(scene(light));
            let walk = format!("{name}-{}", light.0);
            let mut seen = Vec::new();
            for frame in 0..=FRAMES {
                let distance = far * (6.0 / far).powf(frame as f64 / FRAMES as f64);
                let camera = crop(&tree, distance, light.3);
                let still = forest.render(&camera, CROP.0, CROP.1).unwrap();
                if frame % 24 == 0 {
                    let file = format!("{walk}-walk-{distance:04.1}m.png");
                    write_png(&out.join(file), &still).unwrap();
                }
                seen.push((distance, mean(&still).iter().sum::<f64>() / 3.0));
            }
            let jump = |w: &[(f64, f64)]| (w[1].1 - 0.5 * (w[0].1 + w[2].1)).abs();
            let steps = seen.windows(3).map(|w| (jump(w), w[1].0));
            let (worst, at) = steps.max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
            println!("{walk}: largest light jump {worst:.3} of 255 at {at:.1} m");
        }
    }
}

/// `forest_grove`'s eight places planted with spruces and pines, at 1080p.
#[test]
#[ignore = "GPU timing"]
fn eight_conifers() {
    const SIZE: (u32, u32) = (1920, 1080);
    let out = out();
    let mut forest = ForestRenderer::new(common::gpu().unwrap(), STILL_FORMAT);
    forest.set_scene(scene(LIGHTS[0]));
    let places = [
        (-9.0, 10.0),
        (10.0, 6.0),
        (-20.0, -18.0),
        (16.0, -24.0),
        (1.0, -40.0),
        (-26.0, -68.0),
        (22.0, -96.0),
        (-4.0, -118.0),
    ];
    for (i, (x, z)) in places.into_iter().enumerate() {
        let (family, tree) = conifer(CONIFERS[i % 2].1, 11 * (i as u32 + 1));
        let place = TreePlacement::new(Vec3::new(x, 0.0, z), (45.0 * i as f64).to_radians());
        forest.add_tree(&tree, &family, place).unwrap();
    }
    let view = |position, target| Camera {
        position,
        target,
        field_of_view: FIELD_OF_VIEW,
        near: 0.5,
        far: 800.0,
    };
    let views = [
        (
            "establishing",
            view(Vec3::new(3.0, 5.5, 42.0), Vec3::new(-2.0, 9.0, -35.0)),
        ),
        (
            "wide",
            view(Vec3::new(48.0, 34.0, 68.0), Vec3::new(-4.0, 8.0, -40.0)),
        ),
    ];
    for (name, camera) in views {
        let still = forest.render(&camera, SIZE.0, SIZE.1).unwrap();
        write_png(&out.join(format!("eight-{name}.png")), &still).unwrap();
        let frame = forest.frame("eight conifers", SIZE);
        let session = Session::new(forest.gpu()).unwrap();
        let mut rows = Vec::new();
        for i in 0..136 {
            let stats = forest.draw_timed(&camera, SIZE, frame.target(), session.timed());
            session.resolve(forest.gpu());
            let passes = session.read_ms(forest.gpu()).unwrap();
            if i >= 16 {
                rows.push((passes.iter().sum::<f64>(), passes, stats.triangles));
            }
        }
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (total, passes, triangles) = rows[rows.len() / 2];
        println!(
            "{name}: {triangles} triangles, median {total:.2} ms (vegetation, selection, shadow, surface {passes:.2?}), p95 {:.2} ms",
            rows[rows.len() * 95 / 100].0
        );
    }
}
