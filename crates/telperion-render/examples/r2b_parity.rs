//! Rung 2B production parity capture & single-threaded timing harness (`fn-384`).
//! Builds every shipped preset and 4 continuous family walks directly through
//! `telperion_core::mesh::drawn` (zero bench dependency), renders leafed + bare
//! stills on one WebGPU device, and prints median build timings.
//!
//!   cargo run --release -p telperion-render --example r2b_parity -- <out-dir>
use std::path::Path;
use std::time::Instant;
use telperion_core::{blend, mesh, presets::Preset};
use telperion_render::{
    hero_pose, render, write_png, Gpu, Level, Renderer, SceneRow, View, GROUND_REACH, STILL_FORMAT,
};

const HERO: (u32, u32) = (960, 960);
const WALK: (u32, u32) = (640, 640);

fn scene() -> SceneRow {
    SceneRow {
        sun_azimuth: 135.0,
        sun_elevation: 38.0,
        ..SceneRow::default()
    }
}

fn median_ms(f: &telperion_core::Family) -> (f64, mesh::TreeMesh) {
    let _warm = mesh::drawn(f).expect("warm build");
    let mut times = [0.0_f64; 3];
    let mut last = None;
    for t in &mut times {
        let s = Instant::now();
        let m = mesh::drawn(f).expect("timed build");
        *t = s.elapsed().as_secs_f64() * 1e3;
        last = Some(m);
    }
    times.sort_by(|a, b| a.total_cmp(b));
    (times[1], last.unwrap())
}

fn draw_still(
    renderer: &mut Renderer,
    mesh: &mesh::TreeMesh,
    family: &telperion_core::Family,
    view: View,
    size: (u32, u32),
    out: &Path,
) -> Result<(), String> {
    renderer
        .submit_at(mesh, Level::Chosen)
        .map_err(|e| e.to_string())?;
    renderer.set_family(family);
    renderer.set_view(view);
    renderer.set_scene(scene());
    let bounds = renderer.bounds().ok_or("no bounds")?;
    let camera = hero_pose(bounds, f64::from(size.0) / f64::from(size.1), GROUND_REACH);
    // Two frames so dynamic wood curve budget settles cleanly.
    let _ = render(renderer, &camera, size.0, size.1).map_err(|e| e.to_string())?;
    let still = render(renderer, &camera, size.0, size.1).map_err(|e| e.to_string())?;
    write_png(out, &still).map_err(|e| e.to_string())
}

fn main() -> Result<(), String> {
    let out_arg = std::env::args()
        .nth(1)
        .ok_or("usage: r2b_parity <out-dir>")?;
    let out = Path::new(&out_arg);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;

    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);

    let presets = [
        ("ordinary", Preset::Ordinary),
        ("oregon-white-oak", Preset::OregonWhiteOak),
        ("norway-spruce", Preset::NorwaySpruce),
        ("silver-birch", Preset::SilverBirch),
        ("european-beech", Preset::EuropeanBeech),
        ("date-palm", Preset::DatePalm),
        ("telperion", Preset::Telperion),
        ("laurelin", Preset::Laurelin),
    ];

    println!("preset,age,median_ms,height_m,wood_pts,leaves,organ_florets");
    let mut rows = Vec::new();
    for (id, preset) in presets {
        let family = preset.parameters();
        let (ms, built) = median_ms(&family);
        let h = built.bounds.max.y - built.bounds.min.y;
        let pts = built.curve.points.len();
        let leaves = built.foliage.instances.len();
        let florets = built.organ.as_ref().map_or(0, |o| o.instances.len());
        let line = format!(
            "{id},{:.0},{ms:.2},{h:.2},{pts},{leaves},{florets}",
            family.age
        );
        println!("{line}");
        rows.push(line);

        draw_still(
            &mut renderer,
            &built,
            &family,
            View::Whole,
            HERO,
            &out.join(format!("{id}-whole.png")),
        )?;
        draw_still(
            &mut renderer,
            &built,
            &family,
            View::Bare,
            HERO,
            &out.join(format!("{id}-bare.png")),
        )?;
    }

    let walks = [
        ("oak-palm", Preset::OregonWhiteOak, Preset::DatePalm),
        ("beech-spruce", Preset::EuropeanBeech, Preset::NorwaySpruce),
        ("oak-birch", Preset::OregonWhiteOak, Preset::SilverBirch),
        ("oak-telperion", Preset::OregonWhiteOak, Preset::Telperion),
    ];
    for (name, p_from, p_to) in walks {
        let (a, b) = (p_from.parameters(), p_to.parameters());
        for (i, t) in [0.0, 0.25, 0.5, 0.75, 1.0].into_iter().enumerate() {
            let f = blend::families(&a, &b, t).map_err(|e| e.to_string())?;
            let built = mesh::drawn(&f).map_err(|e| e.to_string())?;
            draw_still(
                &mut renderer,
                &built,
                &f,
                View::Whole,
                WALK,
                &out.join(format!("walk-{name}-{i}.png")),
            )?;
        }
        println!("walk {name}: 5 steps rendered");
    }

    std::fs::write(
        out.join("timings.csv"),
        format!(
            "preset,age,median_ms,height_m,wood_pts,leaves,organ_florets\n{}\n",
            rows.join("\n")
        ),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}
