//! Rung B (`fn-390`) 8-tree unique mixed-species grove visual & 1080p GPU timing harness.
//!
//!   cargo run --profile ci -p telperion-render --example forest_grove -- <out-dir>
use std::path::Path;
use std::time::Instant;
use telperion_core::{math::Vec3, mesh, presets::Preset};
use telperion_render::{
    quiet::{Quiet, MAX_SECONDS},
    write_png, Camera, ForestRenderer, ForestStats, ForestTier, Gpu, SceneRow, Session, TierPolicy,
    TreePlacement, FIELD_OF_VIEW, STILL_FORMAT,
};

/// The stills' size unless `--size=WxH` states another.
const STILL_SIZE: (u32, u32) = (1280, 720);
const TIMING_SIZE: (u32, u32) = (1920, 1080);

struct Spec {
    preset: Preset,
    seed: u32,
    pos: [f64; 3],
    yaw_deg: f64,
}

fn grove_specs() -> [Spec; 8] {
    // 8 genuinely unique seeded trees arranged from foreground (~22 m) to far (~135 m)
    // so establishing views show Hero + Mid + Far tiers with cross-tree shadows.
    [
        Spec {
            preset: Preset::OregonWhiteOak,
            seed: 11,
            pos: [-9.0, 0.0, 10.0],
            yaw_deg: 25.0,
        },
        Spec {
            preset: Preset::SilverBirch,
            seed: 22,
            pos: [10.0, 0.0, 6.0],
            yaw_deg: 110.0,
        },
        Spec {
            preset: Preset::EuropeanBeech,
            seed: 33,
            pos: [-20.0, 0.0, -18.0],
            yaw_deg: 195.0,
        },
        Spec {
            preset: Preset::NorwaySpruce,
            seed: 44,
            pos: [16.0, 0.0, -24.0],
            yaw_deg: 65.0,
        },
        Spec {
            preset: Preset::OregonWhiteOak,
            seed: 55,
            pos: [1.0, 0.0, -40.0],
            yaw_deg: 290.0,
        },
        Spec {
            preset: Preset::EuropeanBeech,
            seed: 66,
            pos: [-26.0, 0.0, -68.0],
            yaw_deg: 145.0,
        },
        Spec {
            preset: Preset::NorwaySpruce,
            seed: 77,
            pos: [22.0, 0.0, -96.0],
            yaw_deg: 315.0,
        },
        Spec {
            preset: Preset::SilverBirch,
            seed: 88,
            pos: [-4.0, 0.0, -118.0],
            yaw_deg: 40.0,
        },
    ]
}

fn scene(wind_strength: f64) -> SceneRow {
    SceneRow {
        sun_azimuth: 132.0,
        sun_elevation: 32.0,
        wind_strength,
        wind_direction: 35.0,
        wind_gust: 0.7,
        ..SceneRow::default()
    }
}

fn percentile(sorted: &[f64], frac: f64) -> f64 {
    let idx = ((sorted.len() as f64 * frac).ceil().max(1.0) as usize).min(sorted.len()) - 1;
    sorted[idx]
}

fn measure_mode(
    forest: &mut ForestRenderer,
    label: &str,
    camera: &Camera,
    policy: TierPolicy,
    wind_strength: f64,
) -> Result<(), String> {
    forest.set_scene(scene(wind_strength));
    forest.set_wind_time(0.0);
    forest.set_tier_policy(policy);
    let frame = forest.frame("fn-390 timing", TIMING_SIZE);
    let session = Session::new(forest.gpu())?;

    // Conditioning + warmup so curve budgets and caches settle.
    let mut wind_t = 0.0f32;
    for _ in 0..16 {
        if wind_strength > 0.0 {
            wind_t += 1.0 / 60.0;
            forest.set_wind_time(wind_t);
        }
        let _ = forest.draw_timed(camera, TIMING_SIZE, frame.target(), session.timed());
        session.resolve(forest.gpu());
        let _ = session.read_ms(forest.gpu()).map_err(|e| e.to_string())?;
    }

    let n = 60usize;
    let mut veg = Vec::with_capacity(n);
    let mut sel = Vec::with_capacity(n);
    let mut shd = Vec::with_capacity(n);
    let mut srf = Vec::with_capacity(n);
    let mut tot = Vec::with_capacity(n);
    let mut last_stats = ForestStats::default();

    let _ = forest
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely());
    let quiet = Quiet::acquire(MAX_SECONDS).map_err(|e| format!("{label}: {e}"))?;
    for _ in 0..n {
        if wind_strength > 0.0 {
            wind_t += 1.0 / 60.0;
            forest.set_wind_time(wind_t);
        }
        last_stats = forest.draw_timed(camera, TIMING_SIZE, frame.target(), session.timed());
        session.resolve(forest.gpu());
        let [v, s, sh, sf] = session.read_ms(forest.gpu()).map_err(|e| e.to_string())?;
        veg.push(v);
        sel.push(s);
        shd.push(sh);
        srf.push(sf);
        tot.push(v + s + sh + sf);
    }
    quiet.release().map_err(|e| format!("{label}: {e}"))?;
    for arr in [&mut veg, &mut sel, &mut shd, &mut srf, &mut tot] {
        arr.sort_by(f64::total_cmp);
    }
    println!(
        "{label},{}/{}/{}/{},{},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",
        last_stats.hero_trees,
        last_stats.mid_trees,
        last_stats.far_trees,
        last_stats.culled_trees,
        last_stats.draw_calls,
        last_stats.foliage_instances,
        percentile(&veg, 0.5),
        percentile(&sel, 0.5),
        percentile(&shd, 0.5),
        percentile(&srf, 0.5),
        percentile(&tot, 0.5),
        percentile(&tot, 0.95),
    );
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let no_stills = args.iter().any(|a| a == "--no-stills");
    let out_arg = args.iter().find(|a| !a.starts_with("--"));
    let still_size = match args.iter().find_map(|a| a.strip_prefix("--size=")) {
        Some(stated) => stated
            .split_once('x')
            .and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)))
            .ok_or("--size wants WxH")?,
        None => STILL_SIZE,
    };
    let out = if no_stills {
        None
    } else {
        let dir = out_arg.ok_or("usage: forest_grove <out-dir> [--size=WxH] | --no-stills")?;
        let path = Path::new(dir);
        std::fs::create_dir_all(path).map_err(|e| e.to_string())?;
        Some(path.to_path_buf())
    };

    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(scene(0.0));

    let t0 = Instant::now();
    let mut total_leaves = 0usize;
    let mut tree_heights = [0.0f64; 8];
    for (idx, spec) in grove_specs().iter().enumerate() {
        let mut family = spec.preset.parameters();
        family.skeleton.seed = spec.seed;
        let built = mesh::drawn(&family).map_err(|e| e.to_string())?;
        total_leaves += built.foliage.instances.len();
        tree_heights[idx] = built.bounds.max.y - built.bounds.min.y;
        let placement = TreePlacement::new(
            Vec3::new(spec.pos[0], spec.pos[1], spec.pos[2]),
            spec.yaw_deg.to_radians(),
        );
        forest
            .add_tree_with_recipe(&built, family, placement)
            .map_err(|e| e.to_string())?;
        let coarsest_tris = built
            .foliage
            .element
            .levels
            .first()
            .map_or(0, |l| l.indices.len() / 3);
        let finest_tris = built
            .foliage
            .element
            .levels
            .last()
            .map_or(0, |l| l.indices.len() / 3);
        println!(
            "tree {idx}: {:?} seed={} leaves={} h={:.1}m tris={coarsest_tris}..{finest_tris} pos={:?} yaw={}deg",
            spec.preset,
            spec.seed,
            built.foliage.instances.len(),
            tree_heights[idx],
            spec.pos,
            spec.yaw_deg
        );
    }
    println!(
        "built and uploaded 8 unique trees ({total_leaves} total uncapped leaves) in {:.2} s",
        t0.elapsed().as_secs_f64()
    );

    // 1. Establishing view: looking from front-right through Hero oak & birch into Mid & Far trees
    let establishing = Camera {
        position: Vec3::new(3.0, 5.5, 42.0),
        target: Vec3::new(-2.0, 9.0, -35.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.5,
        far: 600.0,
    };
    // 2. Elevated wide view: all 8 unique trees visible across the meadow with shared shadows
    let wide = Camera {
        position: Vec3::new(48.0, 34.0, 68.0),
        target: Vec3::new(-4.0, 8.0, -40.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.5,
        far: 800.0,
    };

    // 3-5. Close-up Hero cameras aimed straight into each foreground species' crown.
    let close_hero_oak = Camera {
        position: Vec3::new(-5.0, tree_heights[0] * 0.48, 20.0),
        target: Vec3::new(-9.0, tree_heights[0] * 0.62, 10.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.5,
        far: 600.0,
    };
    let close_hero_birch = Camera {
        position: Vec3::new(13.0, tree_heights[1] * 0.48, 17.5),
        target: Vec3::new(10.0, tree_heights[1] * 0.62, 6.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.5,
        far: 600.0,
    };
    let close_hero_spruce = Camera {
        position: Vec3::new(26.0, tree_heights[3] * 0.45, -14.5),
        target: Vec3::new(16.0, tree_heights[3] * 0.58, -24.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.5,
        far: 600.0,
    };

    if let Some(out) = out.as_deref() {
        forest.set_tier_policy(TierPolicy::default());
        let still_est = forest
            .render(&establishing, still_size.0, still_size.1)
            .map_err(|e| e.to_string())?;
        write_png(&out.join("grove-establishing-tiered.png"), &still_est)
            .map_err(|e| e.to_string())?;

        let still_wide = forest
            .render(&wide, still_size.0, still_size.1)
            .map_err(|e| e.to_string())?;
        write_png(&out.join("grove-wide-tiered.png"), &still_wide).map_err(|e| e.to_string())?;

        // Side-by-side visual parity check: All-Hero vs Tiered on the wide view
        forest.set_tier_policy(TierPolicy {
            forced: Some(ForestTier::Hero),
            ..TierPolicy::default()
        });
        let still_wide_hero = forest
            .render(&wide, still_size.0, still_size.1)
            .map_err(|e| e.to_string())?;
        write_png(&out.join("grove-wide-all-hero.png"), &still_wide_hero)
            .map_err(|e| e.to_string())?;

        // Live spatial wind gust still on the establishing view
        forest.set_tier_policy(TierPolicy::default());
        forest.set_scene(scene(0.65));
        forest.set_wind_time(1.8);
        let still_wind = forest
            .render(&establishing, still_size.0, still_size.1)
            .map_err(|e| e.to_string())?;
        write_png(&out.join("grove-establishing-wind.png"), &still_wind)
            .map_err(|e| e.to_string())?;
    }

    // Reset to calm and warm up GPU clocks for deterministic 1920x1080 timing.
    forest.set_scene(scene(0.0));
    forest.set_wind_time(0.0);
    forest.set_tier_policy(TierPolicy::default());
    let warmup = forest.frame("fn-390 clock warmup", TIMING_SIZE);
    for _ in 0..24 {
        let _ = forest.draw(&establishing, TIMING_SIZE, warmup.target());
    }
    let _ = forest
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely());
    let mem = forest.gpu_bytes();
    println!(
        "gpu_bytes: total={:.2} MB (wood={:.2} MB, foliage={:.2} MB, table={:.2} MB, hero={:.2} MB)",
        mem.total as f64 / (1024.0 * 1024.0),
        mem.wood_arena as f64 / (1024.0 * 1024.0),
        mem.foliage_arena as f64 / (1024.0 * 1024.0),
        mem.gpu_table as f64 / (1024.0 * 1024.0),
        mem.hero_pool as f64 / (1024.0 * 1024.0),
    );
    println!("\nmode,H/M/F/C,draws,foliage_inst,veg_p50_ms,sel_p50_ms,shd_p50_ms,srf_p50_ms,total_p50_ms,total_p95_ms");
    measure_mode(
        &mut forest,
        "establishing-all-hero",
        &establishing,
        TierPolicy {
            forced: Some(ForestTier::Hero),
            ..TierPolicy::default()
        },
        0.0,
    )?;
    measure_mode(
        &mut forest,
        "establishing-tiered",
        &establishing,
        TierPolicy::default(),
        0.0,
    )?;
    measure_mode(
        &mut forest,
        "establishing-tiered-wind",
        &establishing,
        TierPolicy::default(),
        0.35,
    )?;
    measure_mode(
        &mut forest,
        "wide-all-hero",
        &wide,
        TierPolicy {
            forced: Some(ForestTier::Hero),
            ..TierPolicy::default()
        },
        0.0,
    )?;
    measure_mode(
        &mut forest,
        "wide-tiered",
        &wide,
        TierPolicy::default(),
        0.0,
    )?;
    measure_mode(
        &mut forest,
        "wide-all-mid",
        &wide,
        TierPolicy {
            forced: Some(ForestTier::Mid),
            ..TierPolicy::default()
        },
        0.0,
    )?;
    measure_mode(
        &mut forest,
        "wide-all-far",
        &wide,
        TierPolicy {
            forced: Some(ForestTier::Far),
            ..TierPolicy::default()
        },
        0.0,
    )?;
    measure_mode(
        &mut forest,
        "close-hero-oak",
        &close_hero_oak,
        TierPolicy::default(),
        0.0,
    )?;
    measure_mode(
        &mut forest,
        "close-hero-birch",
        &close_hero_birch,
        TierPolicy::default(),
        0.0,
    )?;
    measure_mode(
        &mut forest,
        "close-hero-spruce",
        &close_hero_spruce,
        TierPolicy::default(),
        0.0,
    )?;

    Ok(())
}
