//! Visual & GPU timing verification harness for `fn-389` (Rung A):
//! uncapped botanical foliage, stratified prefix LOD, and static coarse wood.
//!
//!   cargo run --profile ci -p telperion-render --example prefix_lod_verify -- <out-dir>
use std::path::Path;
use telperion_core::{mesh, presets::Preset};
use telperion_render::{
    hero_pose, measure, render, write_png, Camera, Frame, Gpu, Level, Renderer, SceneRow, Still,
    View, GROUND_REACH, STILL_FORMAT,
};

const PANEL: u32 = 512;
const TIMING_SIZE: (u32, u32) = (1920, 1080);

fn scene() -> SceneRow {
    SceneRow {
        sun_azimuth: 135.0,
        sun_elevation: 38.0,
        ..SceneRow::default()
    }
}

fn concat_horizontal(panels: &[Still]) -> Still {
    let w = panels[0].width;
    let h = panels[0].height;
    let total_w = w * panels.len() as u32;
    let mut rgba = vec![0u8; (total_w * h * 4) as usize];
    for (idx, p) in panels.iter().enumerate() {
        for y in 0..h {
            let src_start = (y * w * 4) as usize;
            let dst_start = ((y * total_w + idx as u32 * w) * 4) as usize;
            rgba[dst_start..dst_start + (w * 4) as usize]
                .copy_from_slice(&p.rgba[src_start..src_start + (w * 4) as usize]);
        }
    }
    Still {
        width: total_w,
        height: h,
        rgba,
        stats: panels[0].stats,
    }
}

fn pull_back(camera: &Camera, factor: f64) -> Camera {
    let offset = camera.position - camera.target;
    Camera {
        position: camera.target + offset * factor,
        far: camera.far * factor.max(1.0),
        ..*camera
    }
}

fn render_settled(
    renderer: &mut Renderer,
    camera: &Camera,
    w: u32,
    h: u32,
) -> Result<Still, String> {
    let _ = render(renderer, camera, w, h).map_err(|e| e.to_string())?;
    render(renderer, camera, w, h).map_err(|e| e.to_string())
}

fn main() -> Result<(), String> {
    let out_arg = std::env::args()
        .nth(1)
        .ok_or("usage: prefix_lod_verify <out-dir>")?;
    let out = Path::new(&out_arg);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;

    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.set_scene(scene());

    let presets = [
        ("oregon-white-oak", Preset::OregonWhiteOak),
        ("european-beech", Preset::EuropeanBeech),
        ("silver-birch", Preset::SilverBirch),
        ("norway-spruce", Preset::NorwaySpruce),
        ("date-palm", Preset::DatePalm),
        ("laurelin", Preset::Laurelin),
    ];

    println!("preset,leaves,wood_3cm_tris,wood_6cm_tris,auto_far_share,auto_far_active");
    for (id, preset) in presets {
        let family = preset.parameters();
        let built = mesh::drawn(&family).map_err(|e| e.to_string())?;
        let leaves = built.foliage.instances.len();
        let wood_3cm = built
            .curve
            .coarse_prefix(0.03, 0.02)
            .map_err(|e| e.to_string())?
            .mesh
            .indices
            .len()
            / 3;
        let wood_6cm = built
            .curve
            .coarse_prefix(0.06, 0.04)
            .map_err(|e| e.to_string())?
            .mesh
            .indices
            .len()
            / 3;

        renderer
            .submit_at(&built, Level::Chosen)
            .map_err(|e| e.to_string())?;
        renderer.set_family(&family);
        renderer.set_view(View::Whole);
        let bounds = renderer.bounds().ok_or("no bounds")?;
        let hero = hero_pose(bounds, 1.0, GROUND_REACH);

        // Hero 4-panel strip: 100%, 25%, 6%, 2%
        let mut hero_panels = Vec::with_capacity(4);
        for share in [1.0_f32, 0.25, 0.06, 0.02] {
            renderer.set_foliage_prefix(Some(share));
            hero_panels.push(render_settled(&mut renderer, &hero, PANEL, PANEL)?);
        }
        write_png(
            &out.join(format!("{id}-hero-strip.png")),
            &concat_horizontal(&hero_panels),
        )
        .map_err(|e| e.to_string())?;

        // Far 5x strip: 100%, 25%, 6%, auto (lossless)
        let far = pull_back(&hero, 5.0);
        let mut far_panels = Vec::with_capacity(4);
        for share in [Some(1.0_f32), Some(0.25), Some(0.06), None] {
            renderer.set_foliage_prefix(share);
            far_panels.push(render_settled(&mut renderer, &far, PANEL, PANEL)?);
        }
        let auto_share = renderer.foliage_prefix_share();
        let auto_active = renderer.foliage_active_instances();
        if matches!(
            preset,
            Preset::OregonWhiteOak | Preset::EuropeanBeech | Preset::NorwaySpruce
        ) {
            write_png(
                &out.join(format!("{id}-far5x-strip.png")),
                &concat_horizontal(&far_panels),
            )
            .map_err(|e| e.to_string())?;
        }
        println!("{id},{leaves},{wood_3cm},{wood_6cm},{auto_share:.4},{auto_active}");
    }

    // 1080p GPU timing sweep on EuropeanBeech (50.8k), OregonWhiteOak (30.6k), NorwaySpruce (38.7k)
    println!("\npreset,prefix,active,verdict,veg_p50_ms,sel_p50_ms,shadow_p50_ms,total_p50_ms");
    let frame = Frame::new(&renderer, "fn-389 timing", TIMING_SIZE);
    for (id, preset) in [
        ("european-beech", Preset::EuropeanBeech),
        ("oregon-white-oak", Preset::OregonWhiteOak),
        ("norway-spruce", Preset::NorwaySpruce),
    ] {
        let family = preset.parameters();
        let built = mesh::drawn(&family).map_err(|e| e.to_string())?;
        renderer
            .submit_at(&built, Level::Chosen)
            .map_err(|e| e.to_string())?;
        renderer.set_family(&family);
        renderer.set_view(View::Whole);
        let bounds = renderer.bounds().ok_or("no bounds")?;
        let aspect = f64::from(TIMING_SIZE.0) / f64::from(TIMING_SIZE.1);
        let hero = hero_pose(bounds, aspect, GROUND_REACH);

        for share in [1.0_f32, 0.25, 0.06, 0.02] {
            renderer.set_foliage_prefix(Some(share));
            let report = measure(&mut renderer, &hero, TIMING_SIZE, frame.target())
                .map_err(|e| e.to_string())?;
            let active = renderer.foliage_active_instances();
            let fmt = |v: Option<f64>| v.map_or_else(|| "n/a".into(), |x| format!("{x:.3}"));
            println!(
                "{id},{share:.2},{active},{},{},{},{},{}",
                report.verdict().name(),
                fmt(report.p50_ms()),
                fmt(report.selection_p50_ms()),
                fmt(report.shadow_p50_ms()),
                fmt(report.total_p50_ms()),
            );
        }
    }

    Ok(())
}
