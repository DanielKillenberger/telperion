//! fn-392: the 1,024-tree valley landscape, its eight 1920x1080 keyframes,
//! and the 26-second real-time fly-through streamed to H.264. Each tree is
//! grown once and placed from a coarse mesh at a generation-time level of
//! detail; its full Hero mesh is refined off the render thread from the same
//! grown session as the camera nears it (generation-time LOD, R3, R6).
//!
//!   cargo run --profile ci -p telperion-render --example forest_flythrough -- --keyframes [dir]
//!   cargo run --profile ci -p telperion-render --example forest_flythrough -- --wind-proof <dir> [--valley]
//!   cargo run --profile ci -p telperion-render --example forest_flythrough -- \
//!       --video demos/flythrough.mp4 [--fps 60 --duration 26 --width 1920 --height 1080]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{mpsc, Condvar, Mutex};
use std::time::Instant;

use telperion_core::{mesh::GrowthSession, presets::Preset, Family};
use telperion_render::{
    landscape::{
        landscape_camera_at, landscape_scene_row, landscape_specs, landscape_terrain,
        landscape_undergrowth, LandscapeTree, Stand, FLIGHT_SECONDS,
    },
    quiet::{Quiet, MAX_SECONDS},
    write_png, Camera, ForestRenderer, ForestStats, Gpu, Session, TierPolicy, TreePlacement,
    STILL_FORMAT,
};

#[path = "forest_flythrough/refiner.rs"]
mod refiner;
#[path = "forest_flythrough/wind_proof.rs"]
mod wind_proof;
use refiner::Refiner;

const TREES: usize = 1024;
const KEYFRAMES: [f64; 8] = [0.5, 4.0, 8.0, 11.5, 14.5, 17.5, 20.5, 24.5];
const DEFAULT_DIR: &str =
    ".flow/evidence/fn-392-forest-landscape-demo-app-and-real-time/raw/keyframes";
/// How far ahead along the flight the capture asks for Hero meshes, so a
/// fast swoop finds its trees refined before it reaches them.
const LOOK_AHEAD_S: f64 = 0.8;
/// Frames drawn before a keyframe or the opening frame, enough for the
/// one-a-frame Hero uploads and the 13-frame Bayer crossfade to settle.
const SETTLE_FRAMES: usize = 20;

/// The family each stand grows in this valley.
fn family_of(stand: Stand) -> Preset {
    match stand {
        Stand::Knoll => Preset::OregonWhiteOak,
        Stand::Glade => Preset::SilverBirch,
        Stand::Shade => Preset::EuropeanBeech,
        Stand::Ridge => Preset::NorwaySpruce,
    }
}

/// A grown tree, its leaves and its coarse mesh packed for the forest.
type Grown = (LandscapeTree, Family, GrowthSession, usize, Vec<u8>);

/// Grows each tree once and reads its coarse mesh off the grown session,
/// which is kept for the Hero refinement.
fn grow_one(tree: LandscapeTree) -> Result<Grown, String> {
    let mut family = family_of(tree.stand).parameters();
    family.skeleton.seed = tree.seed;
    family.age = tree.age;
    tree.apply_slope_root_retraction(&mut family);
    let mut session = GrowthSession::begin(family.clone()).map_err(|e| e.to_string())?;
    session.grow_to(tree.age).map_err(|e| e.to_string())?;
    let coarse = session.drawn(tree.age).map_err(|e| e.to_string())?;
    let packed = ForestRenderer::pack_tree(&coarse, false).map_err(|e| e.to_string())?;
    let leaves = coarse.foliage.instances.len();
    Ok((tree, family, session, leaves, packed))
}

/// Returns physical core count where detectable (Linux sysfs SMT topology),
/// falling back to logical parallelism on other platforms. Each growing tree
/// carries a multi-MB working set, so 1 worker per physical core avoids SMT
/// L2/L3 cache thrashing (~1.5x faster than 2x SMT oversubscription).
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

/// Unwind-safe cancellation guard that wakes all condvar waiters on drop.
struct CancelOnDrop<'a>(&'a (Mutex<DispatchState>, Condvar));

impl Drop for CancelOnDrop<'_> {
    fn drop(&mut self) {
        let (lock, cvar) = self.0;
        lock.lock().unwrap_or_else(|e| e.into_inner()).failed = true;
        cvar.notify_all();
    }
}

/// Runs `produce(idx)` dynamically across `workers` threads while bounding
/// outstanding work to `window` slots ahead of `committed`, delivering every
/// result to `commit(idx, item)` on the caller thread in deterministic `0..total`
/// order so a slow early item cannot cause unbounded in-flight RAM growth.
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
                // Cancel waiters if `produce` unwinds so no worker or caller deadlocks.
                let cancel_on_panic = CancelOnDrop(gate);
                let msg = produce(idx).map(|item| (idx, item));
                std::mem::forget(cancel_on_panic);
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

        // On normal exit, early error, or `commit` panic, drop `rx` (unblocking
        // `tx.send`) and run `CancelOnDrop` (waking condvar waiters) before join.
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
                first_err = Some("a grower panicked".to_string());
            }
        }
    });

    if let Some(err) = first_err {
        return Err(err);
    }
    debug_assert_eq!(next_commit, total);
    Ok(())
}

/// Grows all `specs` dynamically across worker threads with bounded in-flight
/// windowing, pipelining packed trees into `forest.add_packed_tree` on
/// the main thread in deterministic `0..specs.len()` order.
fn grow_and_add(
    specs: &[LandscapeTree],
    forest: &mut ForestRenderer,
) -> Result<(usize, Vec<(GrowthSession, f64)>), String> {
    let workers = physical_cores().min(specs.len()).max(1);
    let mut leaves = 0usize;
    let mut sessions = Vec::with_capacity(specs.len());
    run_windowed(
        specs.len(),
        workers,
        workers * 2,
        |idx| grow_one(specs[idx]),
        |_idx, (tree, family, session, held, packed)| {
            leaves += held;
            let placement = TreePlacement::new(tree.position, tree.yaw);
            let id = forest
                .add_packed_tree(&packed, &family, placement)
                .map_err(|e| e.to_string())?;
            debug_assert_eq!(id, sessions.len());
            sessions.push((session, tree.age));
            Ok(())
        },
    )?;
    Ok((leaves, sessions))
}

fn build(gpu: Gpu) -> Result<(ForestRenderer, Refiner), String> {
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(landscape_scene_row());
    // Six showcase trees resident at once, fuller crowns further out, and
    // hysteresis bands with a glide so no tier change lands in one frame.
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
    let started = Instant::now();
    let specs = landscape_specs(TREES);
    let terrain = landscape_terrain(&specs);
    forest
        .set_terrain(Some(&terrain))
        .map_err(|e| e.to_string())?;
    let undergrowth = landscape_undergrowth(&specs);
    forest
        .set_undergrowth(Some(&undergrowth))
        .map_err(|e| e.to_string())?;
    forest.set_cinema_grade(true);
    let (leaves, sessions) = grow_and_add(&specs, &mut forest)?;
    println!(
        "valley: {} unique trees ({leaves} coarse leaves), {} terrain vertices, built in {:.1} s",
        forest.len(),
        terrain.positions.len(),
        started.elapsed().as_secs_f64()
    );
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get().clamp(2, 4));
    let refiner = Refiner::spawn(sessions, workers);
    println!(
        "undergrowth: {} tufts, {} fronds, {} reeds, {} stones, {:.1} MB on the GPU; cinema grade on",
        undergrowth.tufts.len(),
        undergrowth.fronds.len(),
        undergrowth.reeds.len(),
        undergrowth.stones.len(),
        forest.gpu_bytes().undergrowth as f64 / 1e6
    );
    Ok((forest, refiner))
}

/// Asks for the Hero meshes `camera` wants, waits for them, and draws
/// `SETTLE_FRAMES` frames so their uploads and glides finish: the frame
/// after this one opens with its Heroes crisp.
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
    Ok(())
}

fn tiers(s: &ForestStats) -> String {
    format!(
        "{}/{}/{}/{}",
        s.hero_trees, s.mid_trees, s.far_trees, s.culled_trees
    )
}

fn keyframes(forest: &mut ForestRenderer, refiner: &mut Refiner, dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let (w, h) = (1920, 1080);
    let frame = forest.frame("fn-392 keyframe", (w, h));
    let session = Session::new(forest.gpu())?;
    println!("keyframe,t_s,H/M/F/C,draws,gpu_ms(veg+sel+shd+srf)");
    let mut peak_bytes = 0;
    for (i, &t) in KEYFRAMES.iter().enumerate() {
        let camera = landscape_camera_at(t);
        forest.set_wind_time(t as f32);
        // The keyframes jump along the flight, so each waits for its own
        // Heroes and lets them settle before it is timed and written.
        settle(forest, refiner, &[camera], &frame, (w, h))?;
        let _ = forest
            .gpu()
            .device
            .poll(wgpu::PollType::wait_indefinitely());
        let quiet =
            Quiet::acquire(MAX_SECONDS).map_err(|e| format!("keyframe {i} ({t:.1}s): {e}"))?;
        let mut stats = ForestStats::default();
        let mut parts = [0.0f64; 4];
        for _ in 0..3 {
            stats = forest.draw_timed(&camera, (w, h), frame.target(), session.timed());
            session.resolve(forest.gpu());
            parts = session.read_ms(forest.gpu()).map_err(|e| e.to_string())?;
        }
        quiet
            .release()
            .map_err(|e| format!("keyframe {i} ({t:.1}s): {e}"))?;
        let ms: f64 = parts.iter().sum();
        let still = forest.render(&camera, w, h).map_err(|e| e.to_string())?;
        peak_bytes = peak_bytes.max(forest.gpu_bytes().total);
        let path = dir.join(format!("keyframe-{i}-{t:04.1}s.png"));
        write_png(&path, &still).map_err(|e| e.to_string())?;
        println!(
            "{i},{t:.1},{},{},{ms:.3} ({:.2}+{:.2}+{:.2}+{:.2})",
            tiers(&stats),
            stats.draw_calls,
            parts[0],
            parts[1],
            parts[2],
            parts[3]
        );
    }
    if let Some(error) = forest.frame_error() {
        return Err(error);
    }
    let mem = forest.gpu_bytes();
    let mib = |b: u64| b as f64 / (1024.0 * 1024.0);
    println!(
        "gpu_bytes: total={:.2} MiB | wood={:.2} MiB | foliage={:.2} MiB (resident={:.2} MiB, selector={:.2} MiB) | gpu_table={:.2} MiB | hero_pool={:.2} MiB | terrain={:.2} MiB | undergrowth={:.2} MiB | post={:.2} MiB",
        mib(mem.total),
        mib(mem.wood_arena),
        mib(mem.foliage_arena),
        mib(forest.foliage_resident_bytes()),
        mib(forest.foliage_selector_bytes()),
        mib(mem.gpu_table),
        mib(mem.hero_pool),
        mib(mem.terrain),
        mib(mem.undergrowth),
        mib(mem.post),
    );
    let [bark, leaf] = forest.material_atlas_layers();
    println!(
        "material atlas: {} bytes, {bark} live bark layers, {leaf} live leaf layers",
        mem.material_atlas
    );
    println!("peak settled keyframe memory: {:.2} MiB", mib(peak_bytes));
    println!("wrote {} keyframes to {}", KEYFRAMES.len(), dir.display());
    Ok(())
}

struct VideoArgs {
    out: PathBuf,
    fps: u32,
    duration: f64,
    size: (u32, u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VideoLayout {
    frames: usize,
    tight: u32,
    padded: u32,
    staging_bytes: u64,
    frame_bytes: usize,
}

fn validate_video_args(args: &VideoArgs) -> Result<VideoLayout, String> {
    let (w, h) = args.size;
    if w == 0 || h == 0 {
        return Err(format!(
            "video size {w}x{h} must have width > 0 and height > 0"
        ));
    }
    if args.fps == 0 {
        return Err("video --fps must be > 0".into());
    }
    if !args.duration.is_finite() || args.duration <= 0.0 {
        return Err(format!(
            "video --duration {} must be finite and > 0",
            args.duration
        ));
    }
    let raw_frames = (args.duration * f64::from(args.fps)).round();
    if !raw_frames.is_finite() || raw_frames < 1.0 || raw_frames > f64::from(u32::MAX) {
        return Err(format!(
            "video frame count ({} s * {} fps) must be finite and in 1..={}",
            args.duration,
            args.fps,
            u32::MAX
        ));
    }
    let frames = usize::try_from(raw_frames as u32)
        .map_err(|_| "video frame count exceeds host usize".to_string())?;

    let tight_u64 = u64::from(w)
        .checked_mul(4)
        .ok_or_else(|| format!("video width {w} overflows RGBA row stride"))?;
    let align = u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let padded_u64 = tight_u64
        .checked_add(align - 1)
        .map(|n| (n / align) * align)
        .ok_or_else(|| format!("video width {w} overflows aligned row stride"))?;
    let tight = u32::try_from(tight_u64)
        .map_err(|_| format!("video width {w} RGBA row stride exceeds u32::MAX"))?;
    let padded = u32::try_from(padded_u64)
        .map_err(|_| format!("video width {w} aligned row stride exceeds u32::MAX"))?;
    let staging_bytes = padded_u64
        .checked_mul(u64::from(h))
        .ok_or_else(|| format!("video size {w}x{h} overflows readback buffer bytes"))?;
    let frame_bytes = tight_u64
        .checked_mul(u64::from(h))
        .and_then(|b| usize::try_from(b).ok())
        .ok_or_else(|| format!("video size {w}x{h} overflows host frame buffer bytes"))?;

    Ok(VideoLayout {
        frames,
        tight,
        padded,
        staging_bytes,
        frame_bytes,
    })
}

fn validate_video_gpu_limits(
    size: (u32, u32),
    layout: &VideoLayout,
    limits: &wgpu::Limits,
) -> Result<(), String> {
    let (w, h) = size;
    let max_dim = limits.max_texture_dimension_2d;
    if w > max_dim || h > max_dim {
        return Err(format!(
            "video size {w}x{h} exceeds GPU max_texture_dimension_2d ({max_dim})"
        ));
    }
    if layout.staging_bytes > limits.max_buffer_size {
        return Err(format!(
            "video readback buffer ({} bytes for {w}x{h}) exceeds GPU max_buffer_size ({} bytes)",
            layout.staging_bytes, limits.max_buffer_size
        ));
    }
    Ok(())
}

fn percentile(sorted: &[f64], share: f64) -> f64 {
    let index = ((sorted.len() as f64 * share).ceil() as usize).clamp(1, sorted.len()) - 1;
    sorted[index]
}

fn video(
    forest: &mut ForestRenderer,
    refiner: &mut Refiner,
    args: &VideoArgs,
    layout: &VideoLayout,
) -> Result<(), String> {
    let (w, h) = args.size;
    validate_video_gpu_limits(args.size, layout, &forest.gpu().device.limits())?;
    if let Some(parent) = args.out.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut ffmpeg = Command::new("ffmpeg")
        .args([
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-pix_fmt",
            "rgba",
            "-s",
        ])
        .arg(format!("{w}x{h}"))
        .args(["-r", &args.fps.to_string(), "-i", "-", "-c:v", "libx264"])
        .args(["-preset", "medium", "-crf", "17", "-pix_fmt", "yuv420p"])
        .args(["-movflags", "+faststart", "-y"])
        .arg(&args.out)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("ffmpeg did not start: {e}"))?;
    let mut sink = ffmpeg.stdin.take().ok_or("ffmpeg has no input")?;

    let frame = forest.frame("fn-392 video", (w, h));
    let session = Session::new(forest.gpu())?;
    let tight = layout.tight;
    let padded = layout.padded;
    let staging = forest.gpu().device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("fn-392 video readback"),
        size: layout.staging_bytes,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut rows = vec![0u8; layout.frame_bytes];
    let count = layout.frames;
    let mut gpu_ms = Vec::with_capacity(count);
    // The opening frame and the half second after it start refined; from
    // then on the capture only asks and collects, and never waits.
    forest.set_wind_time(0.0);
    let opening = [landscape_camera_at(0.0), landscape_camera_at(0.5)];
    settle(forest, refiner, &opening, &frame, (w, h))?;
    let mut handed = 0usize;
    let started = Instant::now();
    let shared_card = telperion_render::quiet::in_shared_scope();
    for index in 0..count {
        let t = index as f64 / f64::from(args.fps);
        forest.set_wind_time(t as f32);
        let camera = landscape_camera_at(t);
        let ahead = landscape_camera_at((t + LOOK_AHEAD_S).min(args.duration));
        refiner.ask(forest.wanted_heroes(&camera, (w, h)));
        refiner.ask(forest.wanted_heroes(&ahead, (w, h)));
        handed += refiner.collect(forest)?;
        forest.draw_timed(&camera, (w, h), frame.target(), session.timed());
        session.resolve(forest.gpu());
        let pass_ms = session.read_ms(forest.gpu()).map_err(|e| e.to_string())?;
        let total_ms = pass_ms.iter().sum::<f64>();
        gpu_ms.push(total_ms);
        let gpu = forest.gpu();
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            frame.picture().as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        gpu.queue.submit([encoder.finish()]);
        let (sender, receiver) = std::sync::mpsc::channel();
        staging.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = sender.send(r);
        });
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| e.to_string())?;
        receiver
            .recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        {
            let mapped = staging
                .slice(..)
                .get_mapped_range()
                .map_err(|e| e.to_string())?;
            for (row, out) in rows.chunks_exact_mut(tight as usize).enumerate() {
                let start = row * padded as usize;
                out.copy_from_slice(&mapped[start..start + tight as usize]);
            }
        }
        staging.unmap();
        sink.write_all(&rows)
            .map_err(|e| format!("ffmpeg refused a frame: {e}"))?;
        if let Some(error) = forest.frame_error() {
            return Err(error);
        }
        if index % args.fps as usize == 0 {
            if shared_card {
                println!("frame {index}/{count} at {t:.1} s: {handed} Hero meshes streamed");
            } else {
                println!(
                    "frame {index}/{count} at {t:.1} s: {total_ms:.2} ms GPU \
                     (veg {:.2} sel {:.2} shd {:.2} srf {:.2}), {handed} Hero meshes streamed",
                    pass_ms[0], pass_ms[1], pass_ms[2], pass_ms[3],
                );
            }
        }
    }
    drop(sink);
    let status = ffmpeg.wait().map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!("ffmpeg ended with {status}"));
    }
    let wall = started.elapsed().as_secs_f64();
    if shared_card {
        println!(
            "video: {count} frames {w}x{h}@{} -> {} | GPU timing suppressed on shared card \
             (>20 s capture; use --keyframes for quiet-window timings) | capture wall {wall:.1} s",
            args.fps,
            args.out.display(),
        );
    } else {
        let mut sorted = gpu_ms.clone();
        sorted.sort_by(f64::total_cmp);
        let mean = sorted.iter().sum::<f64>() / sorted.len().max(1) as f64;
        println!(
            "video: {count} frames {w}x{h}@{} -> {} | GPU p50 {:.2} ms, p95 {:.2} ms, max {:.2} ms, \
             mean {:.2} ms ({:.0} FPS) | capture wall {wall:.1} s",
            args.fps,
            args.out.display(),
            percentile(&sorted, 0.5),
            percentile(&sorted, 0.95),
            sorted.last().copied().unwrap_or(0.0),
            mean,
            1000.0 / mean.max(1e-6),
        );
    }
    Ok(())
}

fn flag<T: std::str::FromStr>(args: &[String], name: &str, default: T) -> Result<T, String> {
    match args.iter().position(|a| a == name) {
        Some(i) => args
            .get(i + 1)
            .and_then(|v| v.parse().ok())
            .ok_or_else(|| format!("{name} wants a value")),
        None => Ok(default),
    }
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value_after = |name: &str| {
        let i = args.iter().position(|a| a == name)?;
        args.get(i + 1).filter(|v| !v.starts_with("--")).cloned()
    };
    if args.iter().any(|a| a == "--wind-proof") {
        let dir = value_after("--wind-proof").ok_or("--wind-proof wants an output directory")?;
        wind_proof::run(Path::new(&dir), args.iter().any(|a| a == "--valley"))
    } else if args.iter().any(|a| a == "--video") {
        let out = value_after("--video").ok_or("--video wants an output .mp4 path")?;
        let video_args = VideoArgs {
            out: PathBuf::from(out),
            fps: flag(&args, "--fps", 60)?,
            duration: flag(&args, "--duration", FLIGHT_SECONDS)?,
            size: (
                flag(&args, "--width", 1920)?,
                flag(&args, "--height", 1080)?,
            ),
        };
        let layout = validate_video_args(&video_args)?;
        let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
        validate_video_gpu_limits(video_args.size, &layout, &gpu.device.limits())?;
        let (mut forest, mut refiner) = build(gpu)?;
        video(&mut forest, &mut refiner, &video_args, &layout)
    } else if args.iter().any(|a| a == "--keyframes") {
        let dir = value_after("--keyframes").unwrap_or_else(|| DEFAULT_DIR.to_string());
        let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
        let (mut forest, mut refiner) = build(gpu)?;
        keyframes(&mut forest, &mut refiner, Path::new(&dir))
    } else {
        Err("one of --keyframes [dir], --video <out.mp4> or --wind-proof <dir> [--valley]".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_args() -> VideoArgs {
        VideoArgs {
            out: PathBuf::from("out.mp4"),
            fps: 60,
            duration: 26.0,
            size: (1920, 1080),
        }
    }

    #[test]
    fn video_arg_validation_rejects_bad_dimensions_timing_and_overflow() {
        let layout = validate_video_args(&sample_args()).unwrap();
        assert_eq!(layout.frames, 1560);
        assert_eq!(layout.tight, 7680);
        assert_eq!(layout.padded, 7680);
        assert_eq!(layout.staging_bytes, 7680 * 1080);

        let mut bad = sample_args();
        bad.size = (0, 1080);
        assert!(validate_video_args(&bad).is_err());

        bad = sample_args();
        bad.size = (1920, 0);
        assert!(validate_video_args(&bad).is_err());

        bad = sample_args();
        bad.fps = 0;
        assert!(validate_video_args(&bad).is_err());

        for duration in [0.0, -1.0, f64::NAN, f64::INFINITY, 1e12] {
            bad = sample_args();
            bad.duration = duration;
            assert!(validate_video_args(&bad).is_err(), "duration={duration}");
        }

        bad = sample_args();
        bad.size = (u32::MAX, 1080);
        assert!(validate_video_args(&bad).is_err());
    }

    #[test]
    fn video_gpu_limit_check_rejects_oversize_texture_and_buffer() {
        let args = sample_args();
        let layout = validate_video_args(&args).unwrap();
        let limits = wgpu::Limits::default();
        assert!(validate_video_gpu_limits(args.size, &layout, &limits).is_ok());

        let small_tex = wgpu::Limits {
            max_texture_dimension_2d: 1024,
            ..limits.clone()
        };
        assert!(validate_video_gpu_limits(args.size, &layout, &small_tex)
            .unwrap_err()
            .contains("max_texture_dimension_2d"));

        let small_buf = wgpu::Limits {
            max_buffer_size: 1_000_000,
            ..limits
        };
        assert!(validate_video_gpu_limits(args.size, &layout, &small_buf)
            .unwrap_err()
            .contains("max_buffer_size"));
    }

    #[test]
    fn windowed_dispatch_bounds_in_flight_items_when_first_job_stalls() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::time::Duration;

        let total = 64usize;
        let workers = 4usize;
        let window = 8usize;
        let live = AtomicUsize::new(0);
        let peak_live = AtomicUsize::new(0);
        let mut committed = Vec::with_capacity(total);

        run_windowed(
            total,
            workers,
            window,
            |idx| {
                let cur = live.fetch_add(1, Ordering::SeqCst) + 1;
                peak_live.fetch_max(cur, Ordering::SeqCst);
                if idx == 0 {
                    std::thread::sleep(Duration::from_millis(60));
                }
                Ok(idx * 3)
            },
            |idx, val| {
                assert_eq!(val, idx * 3);
                committed.push(idx);
                live.fetch_sub(1, Ordering::SeqCst);
                Ok(())
            },
        )
        .expect("windowed dispatch succeeds");

        assert_eq!(committed, (0..total).collect::<Vec<_>>());
        assert_eq!(live.load(Ordering::SeqCst), 0);
        assert!(
            peak_live.load(Ordering::SeqCst) <= window,
            "peak in-flight {} exceeded window {window}",
            peak_live.load(Ordering::SeqCst)
        );

        let err = run_windowed(
            32,
            4,
            8,
            |idx| {
                if idx == 3 {
                    Err("boom".to_string())
                } else {
                    Ok(idx)
                }
            },
            |_idx, _v| Ok(()),
        )
        .unwrap_err();
        assert_eq!(err, "boom");
    }

    #[test]
    fn windowed_dispatch_unwinds_cleanly_on_producer_and_commit_panics() {
        use std::time::Duration;

        // Producer panic on job 0 with window < total must wake waiting workers and return Err.
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = run_windowed(
                64,
                4,
                8,
                |idx| {
                    if idx == 0 {
                        panic!("producer boom");
                    }
                    Ok(idx)
                },
                |_idx, _v| Ok(()),
            );
            let _ = tx.send(res);
        });
        let producer_res = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("producer panic must not deadlock");
        assert_eq!(producer_res.unwrap_err(), "a grower panicked");

        // Commit panic must cancel waiting workers and unwind cleanly without hanging teardown.
        let (tx2, rx2) = mpsc::channel();
        std::thread::spawn(move || {
            let res = std::panic::catch_unwind(|| {
                let _ = run_windowed(64, 4, 8, Ok, |idx, _v| {
                    if idx == 2 {
                        panic!("commit boom");
                    }
                    Ok(())
                });
            });
            let _ = tx2.send(res.is_err());
        });
        let panicked = rx2
            .recv_timeout(Duration::from_secs(5))
            .expect("commit panic must not deadlock");
        assert!(panicked);
    }
}
