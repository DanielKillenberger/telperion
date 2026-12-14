//! 12-species valley cinema capture (`01`, `02`, `05`, `06`, `07`, `08`, `09`)
//! and real hardware GPU flythrough timing (`flythrough1024P95Ms`, `meanGpuMs1024`,
//! `peakVramMiB`), reusing G3 `forest_flythrough` windowed growth and `Refiner`.
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{mpsc, Condvar, Mutex};
use std::time::Instant;

use telperion_core::{
    math::Vec3,
    mesh::{self, GrowthSession},
    Detail, Family,
};
use telperion_render::{
    landscape::{
        creek_x, landscape_camera_at, landscape_specs, landscape_terrain, landscape_undergrowth,
        terrain_height, ForestMood, LandscapeTree, FLIGHT_SECONDS, WATER_LEVEL,
    },
    write_png, Camera, ForestMemory, ForestRenderer, Gpu, Session, TierPolicy, TreePlacement,
    FIELD_OF_VIEW, STILL_FORMAT,
};

use super::palette::ValleyPalette;

#[path = "../forest_flythrough/refiner.rs"]
mod refiner;
use refiner::Refiner;

/// Coarse generation-time mesh matching `forest_flythrough`: twigs under 14 mm
/// unrealized and leading 30% of leaves (the `Mid` share).
const COARSE: Detail = Detail {
    min_wood_radius: 0.014,
    foliage_prefix: 0.30,
};
const LOOK_AHEAD_S: f64 = 0.8;
const SETTLE_FRAMES: usize = 20;
const STORM_STEPS: usize = 120;
const STORM_DT: f32 = 1.0 / 60.0;

#[derive(Debug, Clone)]
pub struct ValleyMetrics {
    pub tree_count: usize,
    pub species_counts: BTreeMap<String, usize>,
    pub flythrough_samples: usize,
    pub flythrough_p50_ms: f64,
    pub flythrough_p95_ms: f64,
    pub flythrough_mean_ms: f64,
    pub flythrough_max_ms: f64,
    pub peak_vram_bytes: u64,
    pub peak_memory: ForestMemory,
    pub foliage_resident_bytes: u64,
    pub foliage_selector_bytes: u64,
    pub build_wall_sec: f64,
}

type Grown = (LandscapeTree, Family, GrowthSession, mesh::TreeMesh);

fn physical_cores() -> usize {
    let logical = std::thread::available_parallelism().map_or(4, |n| n.get());
    #[cfg(target_os = "linux")]
    if let Ok(siblings) =
        std::fs::read_to_string("/sys/devices/system/cpu/cpu0/topology/thread_siblings_list")
    {
        let threads_per_core = siblings
            .trim()
            .split(',')
            .map(|part| match part.split_once('-') {
                Some((a, b)) => match (a.parse::<usize>(), b.parse::<usize>()) {
                    (Ok(lo), Ok(hi)) if hi >= lo => hi - lo + 1,
                    _ => 1,
                },
                None => usize::from(!part.is_empty()),
            })
            .sum::<usize>()
            .max(1);
        if threads_per_core > 1 && logical >= threads_per_core {
            return (logical / threads_per_core).max(1);
        }
    }
    logical
}

struct DispatchState {
    next: usize,
    committed: usize,
    failed: bool,
}

struct CancelOnDrop<'a>(&'a (Mutex<DispatchState>, Condvar));

impl Drop for CancelOnDrop<'_> {
    fn drop(&mut self) {
        let (lock, cvar) = self.0;
        lock.lock().unwrap_or_else(|e| e.into_inner()).failed = true;
        cvar.notify_all();
    }
}

fn run_windowed<T, P, C>(
    total: usize,
    workers: usize,
    window: usize,
    produce: P,
    mut commit: C,
) -> Result<(), String>
where
    T: Send,
    P: Fn(usize) -> Result<T, String> + Sync,
    C: FnMut(usize, T) -> Result<(), String>,
{
    if total == 0 {
        return Ok(());
    }
    let workers = workers.min(total).max(1);
    let window = window.max(workers);
    let gate = (
        Mutex::new(DispatchState {
            next: 0,
            committed: 0,
            failed: false,
        }),
        Condvar::new(),
    );
    let (tx, rx) = mpsc::sync_channel::<Result<(usize, T), String>>(window);
    let mut pending: Vec<Option<T>> = (0..total).map(|_| None).collect();
    let mut next_commit = 0usize;
    let mut first_err: Option<String> = None;

    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        for _ in 0..workers {
            let tx = tx.clone();
            let gate = &gate;
            let produce = &produce;
            handles.push(scope.spawn(move || loop {
                let idx = {
                    let (lock, cvar) = gate;
                    let mut st = lock.lock().unwrap_or_else(|e| e.into_inner());
                    loop {
                        if st.failed || st.next >= total {
                            return;
                        }
                        if st.next < st.committed.saturating_add(window) {
                            let i = st.next;
                            st.next += 1;
                            break i;
                        }
                        st = cvar.wait(st).unwrap_or_else(|e| e.into_inner());
                    }
                };
                let cancel = CancelOnDrop(gate);
                let msg = produce(idx).map(|item| (idx, item));
                std::mem::forget(cancel);
                let is_err = msg.is_err();
                if is_err {
                    let (lock, cvar) = gate;
                    lock.lock().unwrap_or_else(|e| e.into_inner()).failed = true;
                    cvar.notify_all();
                }
                if tx.send(msg).is_err() || is_err {
                    break;
                }
            }));
        }
        drop(tx);

        {
            let _cancel = CancelOnDrop(&gate);
            for msg in rx {
                match msg {
                    Ok((idx, item)) => {
                        pending[idx] = Some(item);
                        let mut advanced = false;
                        while let Some(ready) = pending.get_mut(next_commit).and_then(Option::take)
                        {
                            match commit(next_commit, ready) {
                                Ok(()) => {
                                    next_commit += 1;
                                    advanced = true;
                                }
                                Err(e) => {
                                    first_err = Some(e);
                                    break;
                                }
                            }
                        }
                        if first_err.is_some() {
                            break;
                        }
                        if advanced {
                            let (lock, cvar) = &gate;
                            lock.lock().unwrap_or_else(|e| e.into_inner()).committed = next_commit;
                            cvar.notify_all();
                        }
                    }
                    Err(e) => {
                        first_err = Some(e);
                        break;
                    }
                }
            }
        }
        for handle in handles {
            if handle.join().is_err() && first_err.is_none() {
                first_err = Some("a valley grower panicked".to_string());
            }
        }
    });

    if let Some(err) = first_err {
        return Err(err);
    }
    Ok(())
}

fn grow_one(
    palette: &ValleyPalette,
    spec: LandscapeTree,
    spec_index: usize,
) -> Result<Grown, String> {
    let family = palette.family_for(&spec, spec_index)?;
    let mut session = GrowthSession::begin(family.clone()).map_err(|e| e.to_string())?;
    session.grow_to(spec.age).map_err(|e| e.to_string())?;
    let coarse = session
        .drawn_with_detail(spec.age, COARSE)
        .map_err(|e| e.to_string())?;
    Ok((spec, family, session, coarse))
}

fn settle(
    forest: &mut ForestRenderer,
    refiner: &mut Refiner,
    cameras: &[Camera],
    frame: &telperion_render::Frame,
    size: (u32, u32),
) -> Result<(), String> {
    for camera in cameras {
        refiner.ask(forest.wanted_heroes(camera, size));
    }
    refiner.settle(forest)?;
    for _ in 0..SETTLE_FRAMES {
        forest.draw(&cameras[0], size, frame.target());
    }
    if let Some(err) = forest.frame_error() {
        return Err(err);
    }
    Ok(())
}

pub fn percentile(sorted: &[f64], share: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() as f64 * share).ceil() as usize).clamp(1, sorted.len()) - 1;
    sorted[idx]
}

fn closeup_camera(hero: &LandscapeTree) -> Camera {
    let base = hero.position;
    // Sunlit side of Hero 0 (sun azimuth 110 deg -> +X, -Z) at 1.7 m eye height.
    let eye_x = base.x + 1.8;
    let eye_z = base.z - 2.4;
    let eye_y = terrain_height(eye_x, eye_z) + 1.7;
    Camera {
        position: Vec3::new(eye_x, eye_y, eye_z),
        target: Vec3::new(base.x, base.y + 0.48, base.z),
        field_of_view: FIELD_OF_VIEW,
        near: 0.05,
        far: 1200.0,
    }
}

fn spring_new_species_camera() -> Camera {
    // Looks across the reflective creek from the open east bank so Hero 2
    // (Yoshino cherry, z=-7.5), Hero 1 (Weeping willow, z=-2.0 over water), and
    // Hero 3 (Japanese maple, z=+3.5) stand side-by-side unobstructed at Hero tier,
    // with Scots pine ridges rising behind them.
    let eye_z = -2.0;
    let eye_x = creek_x(eye_z) + 12.5;
    let eye_y = terrain_height(eye_x, eye_z).max(WATER_LEVEL) + 3.4;
    let target_z = -2.5;
    let target_x = creek_x(target_z) - 11.0;
    Camera {
        position: Vec3::new(eye_x, eye_y, eye_z),
        target: Vec3::new(target_x, 4.6, target_z),
        field_of_view: FIELD_OF_VIEW,
        near: 0.2,
        far: 2400.0,
    }
}

/// Builds the 12-species valley, runs the real-time streaming flythrough benchmark
/// (`flythrough1024P95Ms`, `meanGpuMs1024`, `peakVramMiB`), and renders valley stills
/// `01`, `02`, `05`, `06`, `07`, `08`, `09`.
pub fn run_valley(
    gpu: Gpu,
    palette: &ValleyPalette,
    tree_count: usize,
    stills_dir: &Path,
    size: (u32, u32),
    flythrough_samples: usize,
) -> Result<ValleyMetrics, String> {
    let started = Instant::now();
    let specs = landscape_specs(tree_count);
    let species_counts = palette.species_counts(&specs);

    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    let summer = ForestMood::preset("summer").map_err(|e| e.to_string())?;
    forest.set_mood(summer).map_err(|e| e.to_string())?;
    forest.set_tier_policy(TierPolicy {
        max_heroes: 16,
        hero_px: 380.0,
        mid_px: 150.0,
        mid_prefix: 0.30,
        far_prefix: 0.08,
        horizon_prefix: 0.015,
        hero_hold: 0.80,
        mid_hold: 0.85,
        hero_ramp: 0.25,
        hero_ramp_rate: 0.08,
        prewarm: 0.62,
        ..Default::default()
    });
    let terrain = landscape_terrain(&specs);
    forest
        .set_terrain(Some(&terrain))
        .map_err(|e| e.to_string())?;
    let undergrowth = landscape_undergrowth(&specs);
    forest
        .set_undergrowth(Some(&undergrowth))
        .map_err(|e| e.to_string())?;
    forest.set_cinema_grade(true);

    let workers = physical_cores().min(specs.len()).max(1);
    let mut sessions = Vec::with_capacity(specs.len());
    run_windowed(
        specs.len(),
        workers,
        workers * 2,
        |idx| grow_one(palette, specs[idx], idx),
        |_idx, (spec, family, session, coarse)| {
            let placement = TreePlacement::new(spec.position, spec.yaw);
            forest
                .add_tree_streaming(&coarse, &family, placement)
                .map_err(|e| e.to_string())?;
            sessions.push((session, spec.age));
            Ok(())
        },
    )?;
    let build_wall_sec = started.elapsed().as_secs_f64();
    let refiner_workers = std::thread::available_parallelism().map_or(4, |n| n.get().clamp(2, 4));
    let mut refiner = Refiner::spawn(sessions, refiner_workers);

    let frame = forest.frame("world_cinema valley", size);
    let session = Session::new(forest.gpu()).map_err(|e| e.to_string())?;

    let mut peak_memory = forest.gpu_bytes();
    let mut peak_vram_bytes = peak_memory.total;
    let mut foliage_resident_bytes = forest.foliage_resident_bytes();
    let mut foliage_selector_bytes = forest.foliage_selector_bytes();
    let mut track_mem = |f: &ForestRenderer| {
        let mem = f.gpu_bytes();
        if mem.total >= peak_vram_bytes {
            peak_vram_bytes = mem.total;
            peak_memory = mem;
            foliage_resident_bytes = f.foliage_resident_bytes();
            foliage_selector_bytes = f.foliage_selector_bytes();
        }
    };

    // 1. Timed streaming flythrough across the 26-second valley flight.
    forest.set_wind_time(0.0);
    let opening = [landscape_camera_at(0.0), landscape_camera_at(0.5)];
    settle(&mut forest, &mut refiner, &opening, &frame, size)?;
    track_mem(&forest);

    let samples = flythrough_samples.max(2);
    let mut gpu_ms = Vec::with_capacity(samples);
    for i in 0..samples {
        let t = FLIGHT_SECONDS * (i as f64 / (samples - 1) as f64);
        forest.set_wind_time(t as f32);
        let cam = landscape_camera_at(t);
        let ahead = landscape_camera_at((t + LOOK_AHEAD_S).min(FLIGHT_SECONDS));
        refiner.ask(forest.wanted_heroes(&cam, size));
        refiner.ask(forest.wanted_heroes(&ahead, size));
        refiner.collect(&mut forest)?;
        forest.draw_timed(&cam, size, frame.target(), session.timed());
        session.resolve(forest.gpu());
        let pass_ms = session.read_ms(forest.gpu()).map_err(|e| e.to_string())?;
        gpu_ms.push(pass_ms.iter().sum::<f64>());
        track_mem(&forest);
    }
    if let Some(err) = forest.frame_error() {
        return Err(err);
    }

    let mut sorted = gpu_ms.clone();
    sorted.sort_by(f64::total_cmp);
    let flythrough_mean_ms = sorted.iter().sum::<f64>() / sorted.len().max(1) as f64;
    let flythrough_p50_ms = percentile(&sorted, 0.50);
    let flythrough_p95_ms = percentile(&sorted, 0.95);
    let flythrough_max_ms = sorted.last().copied().unwrap_or(0.0);

    // 2. Capture the 7 valley cinema stills (01, 02, 05, 06, 07, 08, 09).
    let mut save_still = |forest: &mut ForestRenderer,
                          refiner: &mut Refiner,
                          mood_name: &str,
                          camera: Camera,
                          wind_time: f32,
                          storm_steps: usize,
                          filename: &str|
     -> Result<(), String> {
        let mood = ForestMood::preset(mood_name).map_err(|e| e.to_string())?;
        forest.set_mood(mood).map_err(|e| e.to_string())?;
        forest.set_wind_time(wind_time);
        settle(forest, refiner, &[camera], &frame, size)?;
        if storm_steps > 0 {
            let mut wt = wind_time;
            for _ in 0..storm_steps {
                wt += STORM_DT;
                forest.set_wind_time(wt);
                forest.draw(&camera, size, frame.target());
            }
        }
        let still = forest
            .render(&camera, size.0, size.1)
            .map_err(|e| e.to_string())?;
        if let Some(err) = forest.frame_error() {
            return Err(err);
        }
        track_mem(forest);
        write_png(&stills_dir.join(filename), &still).map_err(|e| e.to_string())?;
        Ok(())
    };

    save_still(
        &mut forest,
        &mut refiner,
        "summer",
        landscape_camera_at(14.5),
        14.5,
        0,
        "01-hero-opening.png",
    )?;
    if let Some(hero0) = specs.first() {
        save_still(
            &mut forest,
            &mut refiner,
            "summer",
            closeup_camera(hero0),
            1.0,
            0,
            "02-closeup-10cm-roots-bark.png",
        )?;
    }
    save_still(
        &mut forest,
        &mut refiner,
        "spring",
        spring_new_species_camera(),
        2.0,
        0,
        "05-spring-new-species.png",
    )?;
    save_still(
        &mut forest,
        &mut refiner,
        "autumn",
        landscape_camera_at(14.5),
        14.5,
        0,
        "06-autumn-golden.png",
    )?;
    save_still(
        &mut forest,
        &mut refiner,
        "winter",
        spring_new_species_camera(),
        14.5,
        0,
        "07-winter-skeleton.png",
    )?;
    save_still(
        &mut forest,
        &mut refiner,
        "storm",
        landscape_camera_at(14.5),
        10.0,
        STORM_STEPS,
        "08-storm-wind.png",
    )?;
    save_still(
        &mut forest,
        &mut refiner,
        "summer",
        landscape_camera_at(0.5),
        0.5,
        0,
        "09-1024-panorama.png",
    )?;

    Ok(ValleyMetrics {
        tree_count: specs.len(),
        species_counts,
        flythrough_samples: samples,
        flythrough_p50_ms,
        flythrough_p95_ms,
        flythrough_mean_ms,
        flythrough_max_ms,
        peak_vram_bytes,
        peak_memory,
        foliage_resident_bytes,
        foliage_selector_bytes,
        build_wall_sec,
    })
}
