//! Fixed cameras, one three-second blast per view. Read each sheet left to
//! right: colour above, amplified absolute RGB change below. A matched calm
//! pass at the same timestamps subtracts even the creek's free-running waves.
use std::path::Path;

use serde_json::{json, Value};
use telperion_core::math::Vec3;
use telperion_render::{
    landscape::{landscape_camera_at, LandscapeTree, Stand},
    write_png, Camera, ForestRenderer, Gpu, SceneRow, Still, FIELD_OF_VIEW, STILL_FORMAT,
};

use super::{build, grow_and_add, settle, Refiner};

const TIMES: [f32; 4] = [0.25, 1.0, 2.0, 3.25];
const SIZE: (u32, u32) = (576, 324);

fn grove(gpu: Gpu) -> Result<(ForestRenderer, Refiner), String> {
    // Two staggered ranks across +X. The low front edge of the picture
    // catches cast shadows on bare ground, away from the crowns.
    let trees: [LandscapeTree; 8] = std::array::from_fn(|i| LandscapeTree {
        stand: Stand::ALL[(i + 3) % 4],
        seed: 101 + i as u32,
        age: 24.0,
        position: Vec3::new(
            8.0 * (i % 4) as f64 - 12.0 + (i / 4) as f64 * 2.0,
            0.0,
            if i < 4 { 0.0 } else { -10.0 },
        ),
        yaw: 0.7 * i as f64,
        hero: false,
    });
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(SceneRow {
        sun_azimuth: 155.0,
        sun_elevation: 42.0,
        ..Default::default()
    });
    let (_, sessions) = grow_and_add(&trees, &mut forest)?;
    Ok((forest, Refiner::spawn(sessions, 2)))
}

pub(super) fn run(dir: &Path, valley: bool) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let (mut forest, mut refiner) = if valley { build(gpu)? } else { grove(gpu)? };
    forest.set_scene(SceneRow {
        wind_strength: 0.0,
        wind_direction: 0.0,
        ..*forest.scene()
    });

    let wide = Camera {
        position: Vec3::new(0.0, 21.0, 25.0),
        target: Vec3::new(0.0, 3.0, -4.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.3,
        far: 600.0,
    };
    let collar = Camera {
        position: Vec3::new(-4.0, 3.0, 7.0),
        target: Vec3::new(-4.0, 5.0, 0.0),
        ..wide
    };
    let (name, views, blast) = if valley {
        (
            "valley",
            vec![landscape_camera_at(9.5)],
            [-14.0, 35.0, 60.0],
        )
    } else {
        ("grove", vec![wide, collar], [-15.0, -2.0, 12.0])
    };
    let mut results = Vec::new();
    let mut failures = Vec::new();
    for (index, camera) in views.iter().enumerate() {
        let frame = forest.frame("wind proof", SIZE);
        settle(&mut forest, &mut refiner, &[*camera], &frame, SIZE)?;
        // One upload per frame, then a 13-frame glide even for the last Hero.
        for _ in super::SETTLE_FRAMES..forest.tier_policy().max_heroes + 13 {
            forest.draw(camera, SIZE, frame.target());
        }
        let file = format!("{name}-{index}.png");
        let (samples, pulse_visible) = capture(&mut forest, camera, blast, &dir.join(&file))?;
        if !pulse_visible {
            failures.push(file.clone());
        }
        let stats = forest.last_stats();
        results.push(json!({
            "file": file, "samples": samples,
            "hero": stats.hero_trees, "mid": stats.mid_trees, "far": stats.far_trees,
        }));
    }
    let summary = json!({
        "trees": forest.len(), "emitter_x_z_radius_m": blast, "strength": 1.0,
        "rows": ["pulse", "absolute RGB delta vs same-time calm x6"],
        "bands": "Sum of peak RGB channel changes per pixel in four equal strips from left to right",
        "views": results,
    });
    let text = serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?;
    println!("{text}");
    std::fs::write(dir.join(format!("{name}.json")), text).map_err(|e| e.to_string())?;
    if !failures.is_empty() {
        return Err(format!(
            "pulse did not exceed post-pulse change in {failures:?}"
        ));
    }
    Ok(())
}

fn capture(
    forest: &mut ForestRenderer,
    camera: &Camera,
    [x, z, radius]: [f32; 3],
    path: &Path,
) -> Result<(Vec<Value>, bool), String> {
    let (w, h) = SIZE;
    forest.set_wind_field(false);
    let mut calm = Vec::new();
    for t in TIMES {
        forest.set_wind_time(t);
        calm.push(forest.render(camera, w, h).map_err(|e| e.to_string())?);
    }
    let width = w * TIMES.len() as u32;
    let mut sheet = Still {
        width,
        height: 2 * h,
        rgba: vec![255; (width * h * 8) as usize],
        stats: Default::default(),
    };
    forest.set_wind_time(0.0);
    forest.add_wind_emitter(x, z, radius, 1.0);
    let mut samples = Vec::new();
    let mut active_peak = 0;
    let mut expired = 0;
    for (col, (t, reference)) in TIMES.into_iter().zip(calm).enumerate() {
        forest.set_wind_time(t);
        let image = forest.render(camera, w, h).map_err(|e| e.to_string())?;
        if !image.has_subject() || image.stats.instances == 0 {
            return Err(format!("empty forest at {t}s"));
        }
        let mut bands = [0_u64; 4];
        let mut bottom_quarter = 0_u64;
        let pixels = image
            .rgba
            .chunks_exact(4)
            .zip(reference.rgba.chunks_exact(4));
        for (i, (a, b)) in pixels.enumerate() {
            let (x, y) = (i % w as usize, i / w as usize);
            let dst = 4 * (y * width as usize + col * w as usize + x);
            sheet.rgba[dst..dst + 4].copy_from_slice(a);
            let diff = dst + (4 * width * h) as usize;
            let mut peak = 0;
            for c in 0..3 {
                let d = a[c].abs_diff(b[c]);
                sheet.rgba[diff + c] = d.saturating_mul(6);
                peak = peak.max(d);
            }
            bands[4 * x / w as usize] += u64::from(peak);
            if y >= 3 * h as usize / 4 {
                bottom_quarter += u64::from(peak);
            }
        }
        let total = bands.iter().sum::<u64>();
        if t < 3.0 {
            active_peak = active_peak.max(total);
        } else {
            expired = total;
        }
        samples.push(json!({"seconds": t, "bands": bands, "bottom_quarter": bottom_quarter}));
    }
    write_png(path, &sheet).map_err(|e| e.to_string())?;
    Ok((samples, active_peak > expired))
}
