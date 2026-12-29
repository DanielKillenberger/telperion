//! Stills of one tree's trunk at stated distances from its bark, for the
//! views a bark change is judged on: the nose at the trunk, stepping back,
//! the flare, a fork and from below.
//!
//! `bark_close <preset> <seed> <out-dir> <name>=<height>,<azimuth>,<elevation>,<distance>[,<size>] ...`
//!
//! The camera looks at the trunk's bark at `height` metres (`fork` for the
//! lowest large limb's exit), from `azimuth` degrees off the sun's and
//! `elevation` degrees above the level (negative looks up), `distance` metres
//! from the bark. `AGE` overrides the preset's age, `BARE=1` leaves the crown
//! out and `FOREST=<n>` draws the tree as a forest does, with n - 1 more of it
//! standing in rows behind, as seen from 40 degrees off the sun's azimuth.
//! `PLAIN=1` paints furrows and plates one colour, so only light and shade show
//! the relief, `DEPTH` overrides the preset's `depthStrength` and `MOSS` its
//! `barkMoss`. `FAMILY` opens a saved tree, or lays a file's rows over the preset, and `SUN` is how
//! many degrees the sun stands above the level.
//! Prints one line a still, with the error scale the wood's budget let the
//! Studio draw it at (1 the finest), and the camera as `ue-visual-qa.sh --views` takes it. `TIME=1` draws no still: it times each view at
//! 2560x1440, the median of five runs of 40 frames to a fence, the camera
//! moving a tenth of a millimetre a frame so that none is reused.
use std::{path::PathBuf, time::Instant};

use telperion_core::{math::Vec3, mesh, presets::Preset};
use telperion_render::{
    render, write_png, Camera, ForestRenderer, Frame, Gpu, Renderer, SceneRow, TreePlacement, View,
    STILL_FORMAT,
};

#[path = "headless/family.rs"]
mod saved;
#[path = "../tests/common/trunk.rs"]
mod trunk;

const TIMED: (u32, u32) = (2560, 1440);

/// The tree in the Studio's renderer or the forest's.
enum Drawer {
    Studio(Box<Renderer>),
    Forest(Box<ForestRenderer>),
}

impl Drawer {
    fn still(&mut self, camera: &Camera, size: u32, path: &std::path::Path) -> usize {
        match self {
            Self::Studio(r) => {
                let still = render(r, camera, size, size).unwrap();
                write_png(path, &still).unwrap();
                still.stats.triangles as usize
            }
            Self::Forest(f) => {
                let still = f.render(camera, size, size).unwrap();
                write_png(path, &still).unwrap();
                still.stats.triangles as usize
            }
        }
    }

    /// Milliseconds a frame, the median of five runs.
    fn time(&mut self, camera: &Camera) -> f64 {
        let frame = match self {
            Self::Studio(r) => Frame::new(r, "bark close", TIMED),
            Self::Forest(f) => f.frame("bark close", TIMED),
        };
        let mut run = |frames: u32| {
            let started = Instant::now();
            for k in 0..frames {
                let mut camera = *camera;
                camera.position.y += 1e-4 * f64::from(k);
                match self {
                    Self::Studio(r) => drop(r.draw(&camera, TIMED, frame.target())),
                    Self::Forest(f) => drop(f.draw(&camera, TIMED, frame.target())),
                }
            }
            let gpu = match self {
                Self::Studio(r) => r.gpu(),
                Self::Forest(f) => f.gpu(),
            };
            let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
            started.elapsed().as_secs_f64() * 1e3 / f64::from(frames)
        };
        run(20);
        let mut runs = [0.0; 5].map(|_: f64| run(40));
        runs.sort_by(f64::total_cmp);
        runs[2]
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut next = || {
        args.next()
            .expect("bark_close <preset> <seed> <out> <pose>...")
    };
    let name = next();
    let preset = Preset::from_id(&name).expect("a shipped preset");
    let seed = next().parse().expect("a seed");
    let out = PathBuf::from(next());
    std::fs::create_dir_all(&out).unwrap();
    let mut family = preset.parameters();
    if let Ok(path) = std::env::var("FAMILY") {
        family = saved::laid(family, Some(path.as_ref()), "FAMILY").unwrap();
    }
    family.skeleton.seed = seed;
    if let Ok(age) = std::env::var("AGE") {
        family.age = age.parse().expect("AGE in years");
    }
    let bark = &mut family.material;
    if std::env::var("PLAIN").is_ok() {
        for tint in [
            &mut bark.fissure_strength,
            &mut bark.crest_strength,
            &mut bark.cavity_strength,
            &mut bark.inner_bark_exposure,
            &mut bark.bark_mottle_strength,
            &mut bark.weathering_strength,
            &mut bark.orientation_strength,
            &mut bark.lichen_strength,
        ] {
            *tint = 0.0;
        }
    }
    if let Ok(depth) = std::env::var("DEPTH") {
        bark.depth_strength = depth.parse().expect("DEPTH from 0 to 1");
    }
    if let Ok(moss) = std::env::var("MOSS") {
        bark.bark_moss = moss.parse().expect("MOSS from 0 to 1");
    }
    let age = family.age;
    let mut scene = SceneRow::default();
    if let Ok(height) = std::env::var("SUN") {
        scene.sun_elevation = height.parse().expect("SUN in degrees");
    }
    let tree = mesh::drawn(&family).unwrap();
    let gpu = pollster::block_on(Gpu::request(None)).expect("a device");
    let stands = std::env::var("FOREST").map(|n| n.parse::<u32>().expect("FOREST, a count"));
    let mut drawer = if let Ok(stands) = stands {
        let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
        forest.set_scene(scene);
        let from = trunk::look(&tree.curve, 1.5, scene.sun_azimuth + 40.0, 0.0, 6.0).position;
        let far = from.x.hypot(from.z);
        let (x, z) = (-from.x / far, -from.z / far);
        for k in 0..stands {
            // Rows of eight, six metres apart, each row half a step aside.
            let (row, place) = (f64::from(k / 8), f64::from(k % 8));
            let back = 6.0 * row;
            let aside = 6.0 * ((place + 0.5 * row + 4.0) % 8.0 - 4.0);
            let at = Vec3::new(x * back - z * aside, 0.0, z * back + x * aside);
            let stand = TreePlacement::new(at, 137.5 * f64::from(k));
            forest
                .add_tree_with_recipe(&tree, family.clone(), stand)
                .unwrap();
        }
        Drawer::Forest(Box::new(forest))
    } else {
        let mut renderer = Renderer::new(gpu, STILL_FORMAT);
        renderer.submit(&tree).unwrap();
        renderer.set_family(&family);
        renderer.set_scene(scene);
        renderer.set_figure(false);
        if std::env::var("BARE").is_ok() {
            renderer.set_view(View::Bare);
        }
        Drawer::Studio(Box::new(renderer))
    };
    let sun = scene.sun_azimuth;
    let fork = trunk::fork(&tree.curve);
    println!(
        "{name} seed {seed} age {age}: trunk radius {:.3} m at 1.3 m",
        trunk::trunk_at(&tree.curve, 1.3).1
    );
    if let Some((height, azimuth)) = fork {
        println!(
            "fork at {height:.2} m, {:.0} deg off the sun",
            azimuth - sun
        );
    }
    for pose in args {
        let (name, rest) = pose.split_once('=').expect("name=pose");
        let field: Vec<&str> = rest.split(',').collect();
        let number = |i: usize| field[i].parse::<f64>().expect("a number");
        let height = if field[0] == "fork" {
            fork.expect("a large limb").0
        } else {
            number(0)
        };
        let radius = trunk::trunk_at(&tree.curve, height).1;
        let camera = trunk::look(&tree.curve, height, sun + number(1), number(2), number(3));
        let size = field.get(4).map_or(800, |s| s.parse().expect("a size"));
        if std::env::var("TIME").is_ok() {
            println!(
                "{name}: {rest} radius {radius:.3} {:.3} ms",
                drawer.time(&camera)
            );
            continue;
        }
        // A camera that jumps draws one frame coarser while the wood's budget
        // learns the view; the picture is the one after it.
        let file = out.join(format!("{name}.png"));
        drawer.still(&camera, size, &file);
        let triangles = drawer.still(&camera, size, &file);
        let wood = match &drawer {
            Drawer::Studio(r) => r.curve_report(),
            Drawer::Forest(_) => None,
        };
        let coarser = wood.map_or(1.0, |w| w.scale);
        println!("{name}: {rest} radius {radius:.3} triangles {triangles} error scale {coarser}");
        let (eye, at) = (camera.position, camera.target);
        let [a, b, c, d, e, f] = [eye.x, eye.y, eye.z, at.x, at.y, at.z];
        println!("view {name}:{a:.5},{b:.5},{c:.5},{d:.5},{e:.5},{f:.5}");
    }
}
