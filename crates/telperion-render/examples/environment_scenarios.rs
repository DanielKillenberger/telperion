//! fn-16's paired scenarios. Each natural preset is grown twice from one
//! starting specimen, once left alone and once given an event (a wall raised
//! beside it, its top cut off), and both are measured 1, 2, 5 and 15 years
//! on, timed, and drawn as pairs through one camera. The tables go to
//! standard output and the panels to the directory named:
//!
//!   cargo run --profile ci -p telperion-render --example environment_scenarios -- <dir>
use std::{path::Path, time::Instant};

use telperion_core::{
    math::Vec3,
    mesh::{GrowthSession, TreeMesh},
    presets::Preset,
    surface::Bounds,
    Occluder, Solid,
};
use telperion_render::{
    render, shot_pose, write_png, Camera, Gpu, Level, Renderer, Shot, Still, GROUND_REACH,
    STILL_FORMAT,
};

const NATURAL: [&str; 6] = [
    "ordinary",
    "oregon-white-oak",
    "norway-spruce",
    "european-beech",
    "silver-birch",
    "date-palm",
];
const SEED: u32 = 1001;
const AFTER: [u32; 4] = [1, 2, 5, 15];
/// The year the wall is raised, and where: its face `WALL_X` metres from the
/// trunk on +X, `WALL` metres tall and long.
const WALL_YEAR: u32 = 10;
const WALL_X: f64 = 3.0;
const WALL: [f64; 2] = [8.0, 20.0];
/// The year the top is cut, at this share of the tree's height.
const CUT_YEAR: u32 = 25;
const CUT_SHARE: f64 = 0.5;
const PANEL: u32 = 512;

type Run<T> = Result<T, String>;

fn text(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// One specimen of `id`, grown to `year` of the `event + 15` it may reach.
fn specimen(id: &str, event: u32, year: u32) -> Run<GrowthSession> {
    let mut family = Preset::from_id(id).ok_or("preset")?.parameters();
    family.skeleton.seed = SEED;
    family.age = f64::from(event + 15);
    let mut tree = GrowthSession::begin(family).map_err(text)?;
    tree.grow_to(f64::from(year)).map_err(text)?;
    Ok(tree)
}

fn pillar(centre: [f64; 3], half: [f64; 3]) -> Occluder {
    Occluder {
        solid: Solid::cuboid([0.; 3], 0., centre, half, 0.),
        attenuation: f64::INFINITY,
    }
}

fn wall() -> Occluder {
    let half = [0.25, WALL[0] / 2., WALL[1] / 2.];
    pillar([WALL_X + 0.25, WALL[0] / 2., 0.], half)
}

/// Eight opaque pillars, two metres square and eight tall, six metres out.
fn ring() -> Vec<Occluder> {
    let at = |k: u32| (f64::from(k) * std::f64::consts::FRAC_PI_4).sin_cos();
    (0..8)
        .map(|k| pillar([6. * at(k).1, 4., 6. * at(k).0], [1., 4., 1.]))
        .collect()
}

fn drawn(tree: &GrowthSession) -> Run<TreeMesh> {
    tree.drawn(f64::from(tree.committed())).map_err(text)
}

/// Height, leaf area, crown radius and the crown centre's offset toward +X.
fn measured(tree: &GrowthSession) -> Run<[f64; 4]> {
    let crown = tree.crown_summary();
    let height = drawn(tree)?.bounds.max.y;
    Ok([height, crown.leaf_area, crown.radius, crown.center[0]])
}

/// Grows `tree` on to `year`, adding the time it took to `spent`.
fn grown(tree: &mut GrowthSession, year: u32, spent: &mut f64) -> Run<()> {
    let start = Instant::now();
    tree.grow_to(f64::from(year)).map_err(text)?;
    *spent += start.elapsed().as_secs_f64();
    Ok(())
}

/// Both trees measured at each year of `AFTER`, one table row a year, and
/// the microseconds a year each took to grow there.
fn followed(
    name: &str,
    event: u32,
    control: &mut GrowthSession,
    treated: &mut GrowthSession,
    mut at: impl FnMut(u32, &GrowthSession) -> Run<()>,
) -> Run<[f64; 2]> {
    let mut spent = [0.; 2];
    for after in AFTER {
        grown(control, event + after, &mut spent[0])?;
        grown(treated, event + after, &mut spent[1])?;
        let (a, b) = (measured(control)?, measured(treated)?);
        println!(
            "| {name} | +{after} | {:.2} / {:.2} | {:.1} / {:.1} | {:.2} / {:.2} | {:+.2} / {:+.2} |",
            a[0], b[0], a[1], b[1], a[2], b[2], a[3], b[3]
        );
        at(after, treated)?;
    }
    Ok(spent.map(|s| s * 1e6 / 15.))
}

/// The closed outline through `corners`, world metres, in red over `still`.
fn outline(still: &mut Still, camera: &Camera, corners: [[f64; 3]; 4]) {
    let (w, h) = (still.width as f32, still.height as f32);
    let m = camera.view_projection(f64::from(w / h));
    let clip = |p: [f64; 3]| -> [f32; 4] {
        let p = p.map(|v| v as f32);
        std::array::from_fn(|i| m[i] * p[0] + m[4 + i] * p[1] + m[8 + i] * p[2] + m[12 + i])
    };
    for k in 0..4 {
        let (a, b) = (clip(corners[k]), clip(corners[(k + 1) % 4]));
        if a[3] <= 0. || b[3] <= 0. {
            continue;
        }
        let pixel = |c: [f32; 4]| [(0.5 + 0.5 * c[0] / c[3]) * w, (0.5 - 0.5 * c[1] / c[3]) * h];
        let (a, b) = (pixel(a), pixel(b));
        let steps = (b[0] - a[0]).abs().max((b[1] - a[1]).abs()).min(4. * w) as usize + 1;
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let (x, y) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
            for (x, y) in [(x, y), (x + 1., y), (x, y + 1.), (x + 1., y + 1.)] {
                if x >= 0. && y >= 0. && x < w && y < h {
                    let at = 4 * (y as usize * still.width as usize + x as usize);
                    still.rgba[at..at + 4].copy_from_slice(&[230, 40, 40, 255]);
                }
            }
        }
    }
}

struct Stage {
    renderer: Renderer,
    out: std::path::PathBuf,
}

impl Stage {
    /// One panel: `tree` seen from `azimuth` and `elevation` degrees, framed
    /// on `bounds`, with `mark` outlined over it.
    fn panel(
        &mut self,
        name: &str,
        tree: &TreeMesh,
        bounds: Bounds,
        elevation: f64,
        mark: [[f64; 3]; 4],
    ) -> Run<()> {
        let shot = Shot {
            azimuth: 0.,
            elevation,
            fill: 0.6,
            ..Shot::default()
        };
        let camera = shot_pose(bounds, 1., GROUND_REACH, &shot);
        self.renderer.submit_at(tree, Level::Chosen).map_err(text)?;
        let mut still = render(&mut self.renderer, &camera, PANEL, PANEL).map_err(text)?;
        outline(&mut still, &camera, mark);
        write_png(&self.out.join(format!("{name}.png")), &still).map_err(text)
    }
}

/// The box round both trees, so a pair is framed as one.
fn both(a: &TreeMesh, b: &TreeMesh) -> Bounds {
    let (a, b) = (a.bounds, b.bounds);
    Bounds {
        min: Vec3::new(
            a.min.x.min(b.min.x),
            a.min.y.min(b.min.y),
            a.min.z.min(b.min.z),
        ),
        max: Vec3::new(
            a.max.x.max(b.max.x),
            a.max.y.max(b.max.y),
            a.max.z.max(b.max.z),
        ),
    }
}

/// A wall raised beside the tree in `WALL_YEAR`: the pair from the side and
/// from above, and a third specimen among eight pillars for the timing.
fn walled(id: &str, stage: &mut Stage) -> Run<String> {
    let mut control = specimen(id, WALL_YEAR, WALL_YEAR)?;
    let mut treated = specimen(id, WALL_YEAR, WALL_YEAR)?;
    assert_eq!(control.crown_summary(), treated.crown_summary());
    treated.set_occluders(vec![wall()]);
    let name = format!("{id}, wall");
    let per_year = followed(&name, WALL_YEAR, &mut control, &mut treated, |_, _| Ok(()))?;
    let mut among = specimen(id, WALL_YEAR, WALL_YEAR)?;
    among.set_occluders(ring());
    let mut eight = 0.;
    grown(&mut among, WALL_YEAR + 15, &mut eight)?;

    let (open, shut) = (drawn(&control)?, drawn(&treated)?);
    let bounds = both(&open, &shut);
    let (x, [tall, long]) = (WALL_X, WALL);
    let face = [
        [x, 0., -long / 2.],
        [x, tall, -long / 2.],
        [x, tall, long / 2.],
        [x, 0., long / 2.],
    ];
    stage.renderer.set_family(control.family());
    for (view, elevation) in [("side", 5.), ("above", 80.)] {
        stage.panel(
            &format!("{id}-wall-{view}-open"),
            &open,
            bounds,
            elevation,
            face,
        )?;
        stage.panel(
            &format!("{id}-wall-{view}-walled"),
            &shut,
            bounds,
            elevation,
            face,
        )?;
    }
    Ok(format!(
        "| {id} | {:.0} | {:.0} | {:.0} |",
        per_year[0],
        per_year[1],
        eight * 1e6 / 15.
    ))
}

/// The top cut off in `CUT_YEAR`: the cut tree as cut, 2 and 15 years on,
/// beside the tree left alone.
fn topped(id: &str, stage: &mut Stage) -> Run<String> {
    let mut control = specimen(id, CUT_YEAR, CUT_YEAR)?;
    let mut treated = specimen(id, CUT_YEAR, CUT_YEAR)?;
    assert_eq!(control.crown_summary(), treated.crown_summary());
    let height = CUT_SHARE * drawn(&treated)?.bounds.max.y;
    let region = Solid::from_world([0.; 3], 0., &[([0., height, 0.], [0., -1., 0.])]);
    let start = Instant::now();
    let out = treated.cut(&region).map_err(text)?;
    let cut_us = start.elapsed().as_secs_f64() * 1e6;

    let mut stills = vec![("0", drawn(&treated)?)];
    let name = format!("{id}, top cut at {height:.2} m");
    followed(
        &name,
        CUT_YEAR,
        &mut control,
        &mut treated,
        |after, tree| {
            if after == 2 || after == 15 {
                stills.push((if after == 2 { "2" } else { "15" }, drawn(tree)?));
            }
            Ok(())
        },
    )?;
    let open = drawn(&control)?;
    let bounds = both(&open, &stills[2].1);
    let square = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]].map(|[x, z]| [x, height, z]);
    stage.renderer.set_family(control.family());
    stage.panel(&format!("{id}-cut-open"), &open, bounds, 5., square)?;
    for (after, tree) in &stills {
        stage.panel(&format!("{id}-cut-{after}"), tree, bounds, 5., square)?;
    }
    Ok(format!(
        "| {id} | {height:.2} | {} | {} | {:.3} | {:.3} | {cut_us:.0} |",
        out.severed, out.removed_segments, out.removed_carbon, out.removed_reserve
    ))
}

fn run() -> Run<()> {
    let out = std::env::args().nth(1).ok_or("usage: <out dir>")?;
    let gpu = pollster::block_on(Gpu::request(None)).map_err(text)?;
    println!("adapter: {}, seed {SEED}\n", gpu.adapter.name);
    let mut stage = Stage {
        renderer: Renderer::new(gpu, STILL_FORMAT),
        out: Path::new(&out).to_path_buf(),
    };
    println!("| scenario | years on | height m | leaf area m² | crown radius m | centre x m |");
    println!("|---|---|---|---|---|---|");
    let mut walls = Vec::new();
    let mut cuts = Vec::new();
    for id in NATURAL {
        walls.push(walled(id, &mut stage)?);
        cuts.push(topped(id, &mut stage)?);
    }
    println!(
        "\n| preset | µs a year, open | beside the wall | among 8 pillars |\n|---|---|---|---|"
    );
    println!("{}", walls.join("\n"));
    println!(
        "\n| preset | cut height m | axes severed | segments removed | carbon kg | reserve kg \
         | µs a cut |\n|---|---|---|---|---|---|---|"
    );
    println!("{}", cuts.join("\n"));
    Ok(())
}

fn main() {
    if let Err(message) = run() {
        eprintln!("{message}");
        std::process::exit(1);
    }
}
