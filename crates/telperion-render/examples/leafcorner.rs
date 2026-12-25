//! Scratch: the prototype page's wood, natively, counted part by part.
use std::sync::{mpsc, Condvar, Mutex};
use telperion_core::{mesh::{self, GrowthSession}, presets::Preset, Detail, Family};
use telperion_render::{landscape, probe, write_png, Camera, ForestRenderer, Gpu, Session, TierPolicy, TreePlacement, STILL_FORMAT};
#[path = "forest_flythrough/refiner.rs"]
mod refiner;
use refiner::Refiner;
type V3 = telperion_core::math::Vec3;

const COARSE: Detail = Detail { min_wood_radius: 0.014, foliage_prefix: 0.30 };
const SETTLE_FRAMES: usize = 40;

fn chance(seed: i32, question: i32) -> f64 {
    let mut h = (seed ^ 0x9e3779b9u32 as i32).wrapping_mul(0x85ebca6bu32 as i32) ^ (question + 1).wrapping_mul(0xc2b2ae35u32 as i32);
    let shr = |h: i32, n: u32| ((h as u32) >> n) as i32;
    h = (h ^ shr(h, 15)).wrapping_mul(0x2c1b3c6d);
    h = (h ^ shr(h, 12)).wrapping_mul(0x297a2d39);
    f64::from((h ^ shr(h, 15)) as u32) / 4294967296.0
}

#[derive(Clone, Copy)]
struct Seedling { preset: Preset, seed: u32, age: f64, x: f64, z: f64, yaw: f64 }

fn wood(count: usize) -> Vec<Seedling> {
    let half = ((count as f64).sqrt() / 2.0).ceil() as i32 + 3;
    let mut places = Vec::new();
    for i in -half..=half { for k in -half..=half { places.push((f64::from(i) * 7.0, f64::from(k) * 7.0)); } }
    places.retain(|(x, z)| x.hypot(*z) > 16.0);
    places.sort_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
    const SPECIES: [Preset; 4] = [Preset::SilverBirch, Preset::EuropeanBeech, Preset::NorwaySpruce, Preset::OregonWhiteOak];
    places.into_iter().take(count).enumerate().map(|(i, (x, z))| {
        let (n, s) = (i as i32, i as i32 + 1);
        Seedling {
            preset: SPECIES[(chance(s, 3) * 4.0) as usize], seed: s as u32,
            age: 12.0 + (chance(s, 4) * 44.0).floor(), yaw: chance(s, 5) * std::f64::consts::TAU,
            x: x + 4.0 * (chance(n, 1) - 0.5), z: z + 4.0 * (chance(n, 2) - 0.5),
        }
    }).collect()
}

type Grown = (Seedling, Family, GrowthSession, mesh::TreeMesh);
fn grow_one(tree: Seedling) -> Result<Grown, String> {
    let mut family = tree.preset.parameters();
    family.skeleton.seed = tree.seed.into();
    family.age = tree.age;
    let mut session = GrowthSession::begin(family.clone()).map_err(|e| e.to_string())?;
    session.grow_to(tree.age).map_err(|e| e.to_string())?;
    let coarse = session.drawn_with_detail(tree.age, COARSE).map_err(|e| e.to_string())?;
    Ok((tree, family, session, coarse))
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


fn policy(heroes: usize, mid: f32, far: f32) -> TierPolicy {
    TierPolicy { max_heroes: heroes, hero_px: 220.0, mid_px: 150.0, mid_prefix: mid, far_prefix: far, horizon_prefix: 0.015,
        hero_hold: 0.80, mid_hold: 0.85, hero_ramp: 0.25, hero_ramp_rate: 0.06, prewarm: 0.50, ..Default::default() }
}


fn eye(p: [f64; 3], t: [f64; 3]) -> Camera { Camera { position: V3::new(p[0], p[1], p[2]), target: V3::new(t[0], t[1], t[2]), field_of_view: 50.0, near: 0.1, far: 2000.0 } }
fn median(mut v: Vec<f64>) -> f64 { v.sort_by(f64::total_cmp); v[v.len() / 2] }

fn stills(out: &str, names: &[String]) -> Result<(), String> {
    let kinds = [("spruce", Some(Preset::NorwaySpruce)), ("pine", Some(Preset::ScotsPine)), ("birch", Some(Preset::SilverBirch)), ("oak", Some(Preset::OregonWhiteOak)), ("cherry", None)];
    let only = std::env::var("ONLY").unwrap_or_default();
    for (kind, preset) in kinds {
        if !only.is_empty() && !only.contains(kind) { continue; }
        let mut family = match preset {
            Some(p) => p.parameters(),
            None => telperion_core::params::parse(&serde_json::from_str(&std::fs::read_to_string(std::env::var("CHERRY").unwrap()).unwrap()).unwrap()).map_err(|e| e.to_string())?,
        };
        if preset.is_some() { family.age = 30.0; }
        let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
        let mut forest = ForestRenderer::with_samples(gpu, STILL_FORMAT, 4);
        let built = mesh::drawn(&family).map_err(|e| e.to_string())?;
        let h = built.bounds.max.y;
        let r = built.bounds.max.z.max(-built.bounds.min.z);
        forest.add_tree_with_recipe(&built, family, TreePlacement::new(V3::new(0.0, 0.0, 0.0), 0.0)).map_err(|e| e.to_string())?;
        for d in [5.0, 25.0, 50.0, 100.0] {
            let camera = if d < 10.0 { eye([0.0, h * 0.45, r + d], [0.0, h * 0.5, 0.0]) } else { eye([0.0, 1.7, d], [0.0, h * 0.5, 0.0]) };
            for (sun, azimuth) in [("a", 20.0), ("b", 200.0)] {
                let mut row = telperion_render::SceneRow { sun_azimuth: azimuth, sun_elevation: 35.0, wind_strength: 0.0, ..Default::default() };
                if std::env::var("WIND").is_ok() { row.wind_strength = 0.6; }
                forest.set_scene(row);
                forest.set_wind_time(2.0);
                let mut take = |forest: &mut ForestRenderer, name: &str| -> Result<(), String> {
                    let mut still = None;
                    for _ in 0..3 { still = Some(forest.render(&camera, 1920, 1080).map_err(|e| e.to_string())?); }
                    write_png(std::path::Path::new(&format!("{out}/{kind}-{d}-{sun}-{name}.png")), &still.unwrap()).map_err(|e| e.to_string())
                };
                for (i, name) in names.iter().enumerate() {
                    forest.swap_variant(i);
                    take(&mut forest, name)?;
                    if i == 0 { forest.swap_variant(i); forest.swap_variant(i); take(&mut forest, "again")?; }
                    forest.swap_variant(i);
                }
            }
        }
        println!("{kind} h {h:.1}");
    }
    Ok(())
}

/// Whole frames only, for a card that counts nothing inside a pass: each shader
/// with its leaves' depth laid first and without, in turns. Writes `out`.
type Full<'a> = &'a dyn Fn(usize) -> Result<mesh::TreeMesh, String>;
type View = (&'static str, Camera, [(u32, u32); 2]);
fn whole(forest: &mut ForestRenderer, full: Full, views: &[View], names: &[String], out: &str, rounds: usize) -> Result<(), String> {
    let session = Session::new(forest.gpu()).map_err(|e| println!("no times from the card: {e}")).ok();
    let mut table = format!("# {} {:?}, {} trees, {rounds} rounds of 12 frames, medians in ms; lowest and highest median of a round\n\
        view,size,shader,leaf depth,frame until the card is done,lowest,highest,card in all,card trees pass\n",
        forest.gpu().adapter.name, forest.gpu().adapter.backend, forest.len());
    for &(view, camera, sizes) in views {
        forest.set_wind_time(3.0);
        for size in sizes {
            let frame = forest.frame("whole", size);
            for id in forest.wanted_heroes(&camera, size) {
                forest.submit_hero_mesh(id, std::sync::Arc::new(full(id)?)).map_err(|e| e.to_string())?;
            }
            let mut draw = |forest: &mut ForestRenderer| -> Result<[f64; 3], String> {
                let begun = std::time::Instant::now();
                match &session {
                    Some(s) => { forest.draw_timed(&camera, size, frame.target(), s.timed()); }
                    None => { forest.draw(&camera, size, frame.target()); }
                }
                forest.gpu().device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
                let took = begun.elapsed().as_secs_f64() * 1e3;
                let Some(s) = &session else { return Ok([took, f64::NAN, f64::NAN]) };
                s.resolve(forest.gpu());
                let parts = s.read_ms(forest.gpu()).map_err(|e| e.to_string())?;
                Ok([took, parts.iter().sum(), parts[0]])
            };
            for _ in 0..SETTLE_FRAMES { draw(forest)?; }
            let cases: Vec<(usize, bool)> = (0..names.len()).flat_map(|i| [(i, true), (i, false)]).collect();
            let mut got: Vec<Vec<Vec<[f64; 3]>>> = vec![Vec::new(); cases.len()];
            for _ in 0..rounds {
                for (c, &(i, laid)) in cases.iter().enumerate() {
                    forest.swap_variant(i);
                    probe::leave_out(if laid { &[] } else { &["leaf depth"] });
                    for _ in 0..3 { draw(forest)?; }
                    let mut round = Vec::new();
                    for _ in 0..12 { round.push(draw(forest)?); }
                    got[c].push(round);
                    forest.swap_variant(i);
                    if let Some(e) = forest.frame_error() { return Err(e); }
                }
            }
            probe::leave_out(&[]);
            for (c, &(i, laid)) in cases.iter().enumerate() {
                let all = |k: usize| median(got[c].iter().flatten().map(|g| g[k]).collect());
                let by_round: Vec<f64> = got[c].iter().map(|r| median(r.iter().map(|g| g[0]).collect())).collect();
                let line = format!("{view},{}x{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2}\n", size.0, size.1, names[i], if laid { "first" } else { "off" },
                    all(0), by_round.iter().copied().fold(f64::MAX, f64::min), by_round.iter().copied().fold(0.0, f64::max), all(1), all(2));
                print!("{line}");
                table += &line;
            }
        }
    }
    std::fs::write(out, table).map_err(|e| e.to_string())
}

fn forest_policy() -> TierPolicy { TierPolicy::default() }
fn grow_valley(tree: landscape::LandscapeTree) -> Result<(Family, GrowthSession, mesh::TreeMesh), String> {
    let mut family = match tree.stand {
        landscape::Stand::Knoll => Preset::OregonWhiteOak,
        landscape::Stand::Glade => Preset::SilverBirch,
        landscape::Stand::Shade => Preset::EuropeanBeech,
        landscape::Stand::Ridge => Preset::NorwaySpruce,
    }.parameters();
    family.skeleton.seed = tree.seed;
    family.age = tree.age;
    tree.apply_slope_root_retraction(&mut family);
    let mut session = GrowthSession::begin(family.clone()).map_err(|e| e.to_string())?;
    session.grow_to(tree.age).map_err(|e| e.to_string())?;
    let coarse = session.drawn_with_detail(tree.age, COARSE).map_err(|e| e.to_string())?;
    Ok((family, session, coarse))
}

fn main() -> Result<(), String> {
    let mode = std::env::args().nth(1).unwrap();
    let out = std::env::args().nth(2).unwrap();
    let names: Vec<String> = std::env::var("LEAF_VARIANTS").unwrap().split(',').map(|p| p.rsplit('/').next().unwrap().to_string()).collect();
    if mode == "stills" { return stills(&out, &names); }
    let count: usize = std::env::args().nth(3).and_then(|v| v.parse().ok()).unwrap_or(1000);
    let rounds: usize = std::env::args().nth(4).and_then(|v| v.parse().ok()).unwrap_or(4);
    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let mut forest = ForestRenderer::with_samples(gpu, STILL_FORMAT, 4);
    let views: Vec<View>;
    let creek = mode == "creek" || mode == "creek-count";
    let valley = if creek { landscape::landscape_specs(count) } else { Vec::new() };
    let specs = if creek { Vec::new() } else { wood(count) };
    if creek {
        // The landscape page at its chapter "Creekside", in the browser test's window.
        forest.set_scene(landscape::landscape_scene_row());
        forest.set_tier_policy(TierPolicy { max_heroes: 16, hero_px: 220.0, mid_px: 150.0, mid_prefix: 0.3, far_prefix: 0.08, ..forest_policy() });
        forest.set_terrain(Some(&landscape::landscape_terrain(&valley))).map_err(|e| e.to_string())?;
        forest.set_undergrowth(Some(&landscape::landscape_undergrowth(&valley))).map_err(|e| e.to_string())?;
        views = vec![("creekside", landscape::landscape_camera_at(16.0), [(1280, 720), (2560, 1440)])];
        run_windowed(valley.len(), physical_cores().min(6), 12, |i| grow_valley(valley[i]), |i, (family, _, coarse)| {
            forest.add_tree_streaming(&coarse, &family, TreePlacement::new(valley[i].position, valley[i].yaw)).map_err(|e| e.to_string())?;
            Ok(())
        })?;
    } else {
        forest.set_scene(telperion_render::SceneRow { sun_azimuth: 53.13, sun_elevation: 45.0, wind_strength: 0.5, wind_direction: 45.0, wind_gust: 0.35,
            haze_distance: 0.0, sky_glow: 0.0, ground_variation: 0.0, ..Default::default() });
        forest.set_tier_policy(policy(16, 0.3, 0.08));
        let sizes = [(2560, 1440), (1920, 1080)];
        views = vec![("high", eye([0.0, 95.0, 150.0], [0.0; 3]), sizes), ("ground", eye([1.0, 1.7, 13.0], [-4.0, 4.0, -40.0]), sizes)];
        run_windowed(specs.len(), 6, 12, |i| grow_one(specs[i]), |_, (tree, family, _, coarse)| {
            forest.add_tree_streaming(&coarse, &family, TreePlacement::new(V3::new(tree.x, 0.0, tree.z), tree.yaw)).map_err(|e| e.to_string())?;
            Ok(())
        })?;
    }
    let full = |id: usize| -> Result<mesh::TreeMesh, String> {
        let (age, grown) = if creek { (valley[id].age, grow_valley(valley[id])?.1) } else { (specs[id].age, grow_one(specs[id])?.2) };
        grown.drawn_with_detail(age, Detail::FULL).map_err(|e| e.to_string())
    };
    if mode == "whole" || mode == "creek" { return whole(&mut forest, &full, &views, &names, &out, rounds); }
    let session = Session::new(forest.gpu())?;
    probe::start(forest.gpu());
    println!("view,size,depth,shader,leaf depth ms,leaf lit ms,sum,veg,frags lit M,verts lit M,tris lit M");
    for &(view, camera, sizes) in &views {
        forest.set_wind_time(3.0);
        for size in sizes {
            let frame = forest.frame("count", size);
            let heroes = forest.wanted_heroes(&camera, size);
            eprintln!("{view} {size:?}: {} trees asked in full, {heroes:?}", heroes.len());
            for id in heroes {
                forest.submit_hero_mesh(id, std::sync::Arc::new(full(id)?)).map_err(|e| e.to_string())?;
            }
            for _ in 0..SETTLE_FRAMES { forest.draw(&camera, size, frame.target()); probe::read(forest.gpu()); }
            let cases: Vec<(usize, bool)> = (0..names.len()).flat_map(|i| [(i, true), (i, false)]).collect();
            let mut got: Vec<Vec<[f64; 7]>> = vec![Vec::new(); cases.len()];
            for _ in 0..rounds {
                for (c, &(i, laid)) in cases.iter().enumerate() {
                    forest.swap_variant(i);
                    probe::leave_out(if laid { &[] } else { &["leaf depth"] });
                    for k in 0..16 {
                        forest.draw_timed(&camera, size, frame.target(), session.timed());
                        session.resolve(forest.gpu());
                        let parts = session.read_ms(forest.gpu()).map_err(|e| e.to_string())?;
                        let rows = probe::read(forest.gpu());
                        if k < 4 { continue; }
                        let of = |l: &str| rows.iter().filter(|r| r.label == l).fold([0.0; 4], |a, r| [a[0] + r.ms, a[1] + r.counts[3] as f64 / 1e6, a[2] + r.counts[0] as f64 / 1e6, a[3] + r.counts[1] as f64 / 1e6]);
                        let (d, l) = (of("leaf depth"), of("leaf lit"));
                        got[c].push([d[0], l[0], parts.iter().sum(), parts[0], l[1], l[2], l[3]]);
                    }
                    forest.swap_variant(i);
                    if let Some(e) = forest.frame_error() { return Err(e); }
                }
            }
            for (c, &(i, laid)) in cases.iter().enumerate() {
                let m: Vec<String> = (0..7).map(|k| format!("{:.2}", median(got[c].iter().map(|g| g[k]).collect()))).collect();
                println!("{view},{}x{},{},{},{}", size.0, size.1, if laid { "laid" } else { "none" }, names[i], m.join(","));
            }
            probe::leave_out(&[]);
        }
    }
    Ok(())
}
