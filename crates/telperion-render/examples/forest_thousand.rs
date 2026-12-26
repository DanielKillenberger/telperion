//! Rung C (`fn-391`) 1,024-tree unique mixed-species forest visual & 1080p GPU timing harness.
//!
//!   cargo run --profile ci -p telperion-render --example forest_thousand
//!   cargo run --profile ci -p telperion-render --example forest_thousand -- --no-stills
use std::path::{Path, PathBuf};
use std::time::Instant;
use telperion_core::{math::Vec3, mesh, presets::Preset, Family};
use telperion_render::{
    quiet::{Quiet, MAX_SECONDS},
    write_png, Camera, ForestMemory, ForestRenderer, ForestStats, Gpu, SceneRow, Session,
    TierPolicy, TreePlacement, FIELD_OF_VIEW, STILL_FORMAT,
};

const GRID: usize = 32;
const TREE_COUNT: usize = GRID * GRID;
const BATCH_SIZE: usize = 32;
const SPACING_M: f64 = 17.0;
const JITTER_M: f64 = 5.5;
const STILL_SIZE: (u32, u32) = (1280, 720);
const TIMING_SIZE: (u32, u32) = (1920, 1080);
const DEFAULT_STILLS_DIR: &str = ".flow/evidence/fn-391-thousand-tree-unique-mixed-forest/raw";
const PRESETS: [Preset; 4] = [
    Preset::OregonWhiteOak,
    Preset::SilverBirch,
    Preset::EuropeanBeech,
    Preset::NorwaySpruce,
];

#[derive(Clone, Copy)]
struct TreeSpec {
    preset: Preset,
    seed: u32,
    age: f64,
    pos: Vec3,
    yaw: f64,
}

#[derive(Clone, Copy)]
struct TreeMeta {
    pos: Vec3,
    height: f64,
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn rand01(seed: u32, salt: u64) -> f64 {
    let bits = splitmix64((u64::from(seed) << 16) ^ salt) >> 11;
    bits as f64 / ((1u64 << 53) as f64)
}

fn build_specs() -> Vec<TreeSpec> {
    let mut specs = Vec::with_capacity(TREE_COUNT);
    for row in 0..GRID {
        for col in 0..GRID {
            let idx = row * GRID + col;
            let seed = 1000 + idx as u32;
            let base_x = (col as f64 - 15.5) * SPACING_M;
            let base_z = (row as f64 - 15.5) * SPACING_M;
            let x = base_x + (rand01(seed, 1) * 2.0 - 1.0) * JITTER_M;
            let z = base_z + (rand01(seed, 2) * 2.0 - 1.0) * JITTER_M;
            let yaw = rand01(seed, 3) * std::f64::consts::TAU;
            let age = 22.0 + (rand01(seed, 4) * 34.0).floor();
            let preset = PRESETS[(row * 3 + col) % PRESETS.len()];
            specs.push(TreeSpec {
                preset,
                seed,
                age,
                pos: Vec3::new(x, 0.0, z),
                yaw,
            });
        }
    }
    specs
}

fn scene(wind_strength: f64, wind_gust: f64) -> SceneRow {
    SceneRow {
        sun_azimuth: 132.0,
        sun_elevation: 32.0,
        haze_distance: 1400.0,
        wind_strength,
        wind_direction: 35.0,
        wind_gust,
        ..SceneRow::default()
    }
}

fn percentile(sorted: &[f64], frac: f64) -> f64 {
    let idx = ((sorted.len() as f64 * frac).ceil().max(1.0) as usize).min(sorted.len()) - 1;
    sorted[idx]
}

fn print_gpu_bytes(label: &str, mem: ForestMemory, count: usize) {
    let mb = |b: u64| b as f64 / (1024.0 * 1024.0);
    let kb_per = |b: u64| b as f64 / (1024.0 * count.max(1) as f64);
    println!(
        "gpu_bytes ({label}): total={:.2} MB ({:.1} KB/tree) | wood_arena={:.2} MB ({:.1} KB/tree) | foliage_arena={:.2} MB ({:.1} KB/tree) | gpu_table={:.2} MB ({:.1} KB/tree) | hero_pool={:.2} MB ({:.1} KB/tree)",
        mb(mem.total),
        kb_per(mem.total),
        mb(mem.wood_arena),
        kb_per(mem.wood_arena),
        mb(mem.foliage_arena),
        kb_per(mem.foliage_arena),
        mb(mem.gpu_table),
        kb_per(mem.gpu_table),
        mb(mem.hero_pool),
        kb_per(mem.hero_pool),
    );
}

fn generate_batch(batch: &[TreeSpec]) -> Result<Vec<(TreeSpec, Family, mesh::TreeMesh)>, String> {
    let workers = std::thread::available_parallelism()
        .map_or(4, |n| n.get())
        .min(batch.len())
        .max(1);
    let chunk_len = batch.len().div_ceil(workers);
    let mut outputs = Vec::with_capacity(batch.len());
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        for chunk in batch.chunks(chunk_len) {
            handles.push(scope.spawn(move || {
                let mut local = Vec::with_capacity(chunk.len());
                for &spec in chunk {
                    let mut family = spec.preset.parameters();
                    family.skeleton.seed = spec.seed;
                    family.age = spec.age;
                    let built = mesh::drawn(&family).map_err(|e| e.to_string())?;
                    local.push((spec, family, built));
                }
                Ok::<_, String>(local)
            }));
        }
        for handle in handles {
            let chunk_res = handle
                .join()
                .map_err(|_| "tree generation worker panicked".to_string())??;
            outputs.extend(chunk_res);
        }
        Ok::<(), String>(())
    })?;
    Ok(outputs)
}

fn measure_mode(
    forest: &mut ForestRenderer,
    label: &str,
    camera: &Camera,
    wind_strength: f64,
    wind_gust: f64,
) -> Result<(), String> {
    forest.set_scene(scene(wind_strength, wind_gust));
    forest.set_wind_time(0.0);
    forest.set_tier_policy(TierPolicy::default());
    let frame = forest.frame("fn-391 timing", TIMING_SIZE);
    let session = Session::new(forest.gpu())?;

    let mut wind_t = 0.0f32;
    for _ in 0..20 {
        if wind_strength > 0.0 {
            wind_t += 1.0 / 60.0;
            forest.set_wind_time(wind_t);
        }
        let _ = forest.draw_timed(camera, TIMING_SIZE, frame.target(), session.timed());
        session.resolve(forest.gpu());
        let _ = session.read_ms(forest.gpu()).map_err(|e| e.to_string())?;
    }

    let n = 40usize;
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

fn render_still(
    forest: &mut ForestRenderer,
    camera: &Camera,
    out: &Path,
    filename: &str,
) -> Result<(), String> {
    let still = forest
        .render(camera, STILL_SIZE.0, STILL_SIZE.1)
        .map_err(|e| e.to_string())?;
    write_png(&out.join(filename), &still).map_err(|e| e.to_string())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let no_stills = args.iter().any(|a| a == "--no-stills");
    let out: Option<PathBuf> = if no_stills {
        None
    } else {
        let dir = args
            .iter()
            .find(|a| !a.starts_with("--"))
            .map_or(DEFAULT_STILLS_DIR, String::as_str);
        let path = PathBuf::from(dir);
        std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
        Some(path)
    };

    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(scene(0.0, 0.0));

    let specs = build_specs();
    let t0 = Instant::now();
    let mut total_leaves = 0usize;
    let mut meta = Vec::with_capacity(TREE_COUNT);

    for batch in specs.chunks(BATCH_SIZE) {
        let built_batch = generate_batch(batch)?;
        for (spec, family, built) in built_batch {
            total_leaves += built.foliage.instances.len();
            let height = (built.bounds.max.y - built.bounds.min.y).max(1.0);
            meta.push(TreeMeta {
                pos: spec.pos,
                height,
            });
            forest
                .add_tree_with_recipe(&built, family, TreePlacement::new(spec.pos, spec.yaw))
                .map_err(|e| e.to_string())?;
        }
    }
    let build_s = t0.elapsed().as_secs_f64();
    println!(
        "built and uploaded {} unique trees ({total_leaves} total uncapped leaves) in {:.2} s",
        forest.len(),
        build_s
    );

    // 1. Forest-edge establishing vista looking diagonally across the 544 m x 544 m canopy.
    let establishing = Camera {
        position: Vec3::new(-28.0, 12.0, 286.0),
        target: Vec3::new(110.0, 10.0, -160.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.5,
        far: 1600.0,
    };
    // 2. Elevated overview looking across all 1,024 trees (~0 Hero, Mid + Far + Horizon).
    let wide = Camera {
        position: Vec3::new(340.0, 115.0, 380.0),
        target: Vec3::new(-20.0, 8.0, -20.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.5,
        far: 2000.0,
    };
    // 3. Foreground Hero close-up (~14 m from front-edge tree) with dense forest backdrop.
    let fg = meta[(GRID - 1) * GRID + (GRID / 2)];
    let hero_closeup = Camera {
        position: Vec3::new(
            fg.pos.x + 3.5,
            (fg.height * 0.42).clamp(4.0, 11.0),
            fg.pos.z + 13.5,
        ),
        target: Vec3::new(fg.pos.x, fg.height * 0.50, fg.pos.z - 8.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.5,
        far: 1600.0,
    };
    // 4. Opposite-side Hero tree (~550 m away) to exercise LRU HeroPool promotion/eviction.
    let far_tree = meta[GRID / 2 - 1];
    let fly_shift_hero = Camera {
        position: Vec3::new(
            far_tree.pos.x - 3.5,
            (far_tree.height * 0.42).clamp(4.0, 11.0),
            far_tree.pos.z - 13.5,
        ),
        target: Vec3::new(far_tree.pos.x, far_tree.height * 0.50, far_tree.pos.z + 8.0),
        field_of_view: FIELD_OF_VIEW,
        near: 0.5,
        far: 1600.0,
    };

    if let Some(out) = out.as_deref() {
        forest.set_tier_policy(TierPolicy::default());
        forest.set_scene(scene(0.0, 0.0));
        forest.set_wind_time(0.0);
        render_still(&mut forest, &establishing, out, "thousand-establishing.png")?;
        render_still(&mut forest, &wide, out, "thousand-wide.png")?;
        render_still(&mut forest, &hero_closeup, out, "thousand-hero-closeup.png")?;

        forest.set_scene(scene(0.55, 0.45));
        forest.set_wind_time(1.8);
        render_still(&mut forest, &establishing, out, "thousand-wind.png")?;
        println!("wrote 4 verification PNG stills to {}", out.display());
    }

    // Warm up GPU clocks before 1920x1080 timestamped modes.
    forest.set_scene(scene(0.0, 0.0));
    forest.set_wind_time(0.0);
    forest.set_tier_policy(TierPolicy::default());
    let warmup = forest.frame("fn-391 clock warmup", TIMING_SIZE);
    for _ in 0..20 {
        let _ = forest.draw(&establishing, TIMING_SIZE, warmup.target());
    }
    let _ = forest
        .gpu()
        .device
        .poll(wgpu::PollType::wait_indefinitely());
    print_gpu_bytes("after-warmup", forest.gpu_bytes(), forest.len());

    println!("\nmode,H/M/F/C,draws,foliage_inst,veg_p50_ms,sel_p50_ms,shd_p50_ms,srf_p50_ms,total_p50_ms,total_p95_ms");
    measure_mode(&mut forest, "establishing-tiered", &establishing, 0.0, 0.0)?;
    measure_mode(&mut forest, "establishing-wind", &establishing, 0.55, 0.45)?;
    measure_mode(&mut forest, "wide-overview", &wide, 0.0, 0.0)?;
    measure_mode(&mut forest, "hero-closeup", &hero_closeup, 0.0, 0.0)?;
    measure_mode(&mut forest, "fly-shift-hero", &fly_shift_hero, 0.0, 0.0)?;
    print_gpu_bytes("post-fly-shift", forest.gpu_bytes(), forest.len());
    Ok(())
}
