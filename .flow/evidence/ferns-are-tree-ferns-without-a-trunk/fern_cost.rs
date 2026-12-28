//! What one grown fern costs, what many cost on one floor (each its own
//! seed and its own plant), and how one stands through its spring.
//!
//!   fern_cost <family.json> <out-dir> <count>
use std::{path::Path, time::Instant};
use telperion_core::{
    math::Vec3,
    mesh::{self, TreeMesh},
    params,
    presets::{Family, Preset},
    rng::Rng,
};
use telperion_render::{
    write_png, Camera, ForestRenderer, ForestTier, Gpu, SceneRow, TierPolicy, TreePlacement,
    STILL_FORMAT,
};

const SIZE: (u32, u32) = (1920, 1080);
const MB: f64 = 1024. * 1024.;

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn seeded(family: &Family, seed: u32) -> Family {
    let mut f = family.clone();
    f.skeleton.seed = seed;
    f
}

/// Bytes of the plant's own buffers: placements, element, wood curve or mesh.
fn bytes(t: &TreeMesh) -> [usize; 3] {
    let e = &t.foliage.element;
    let element = e.positions.len() * 12 + e.coords.len() * 4 + e.indices.len() * 4;
    let levels = e.level_indices.len() * 4;
    let wood = t.wood.as_ref().map_or(0, |w| w.vertices() * 24 + wood_triangles(w) * 12);
    [t.foliage.instances.len() * 64, element + levels, wood]
}

fn one(family: &Family) -> Result<(), String> {
    let mut drawn = Vec::new();
    let mut built = Vec::new();
    for seed in 1..=30 {
        let f = seeded(family, seed);
        let t = Instant::now();
        mesh::drawn(&f).map_err(|e| e.to_string())?;
        drawn.push(t.elapsed().as_secs_f64() * 1e3);
        let t = Instant::now();
        mesh::build(&f).map_err(|e| e.to_string())?;
        built.push(t.elapsed().as_secs_f64() * 1e3);
    }
    let t = Instant::now();
    for seed in 1000..1300 {
        mesh::drawn(&seeded(family, seed)).map_err(|e| e.to_string())?;
    }
    println!("300 grown and drawn on one thread: {:.2} s", t.elapsed().as_secs_f64());
    let t = mesh::build(&seeded(family, 1)).map_err(|e| e.to_string())?;
    let leaves = t.foliage.instances.len();
    let e = &t.foliage.element;
    let wood = t.wood.as_ref().map_or(0, |w| wood_triangles(w));
    println!("grow+drawn ms {:.2}  grow+meshed ms {:.2}", median(drawn), median(built));
    println!("pinnae {leaves}  wood triangles (meshed) {wood}");
    for (i, l) in e.levels.iter().enumerate() {
        let n = l.indices.len() / 3;
        println!("  level {i}: {n} a pinna, {} a fern, error {:.4} m", n * leaves, l.deviation);
    }
    println!("bytes: placements, shared pinna, meshed wood {:?}", bytes(&t));
    Ok(())
}

fn spring(family: &Family, out: &Path) -> Result<(), String> {
    let mut f = family.clone();
    f.age = 3.;
    let mut session = mesh::GrowthSession::begin(f.clone()).map_err(|e| e.to_string())?;
    for at in [2.28, 2.36, 2.44, 2.55f64] {
        session.grow_to(at.ceil()).map_err(|e| e.to_string())?;
        let tree = session.drawn(at).map_err(|e| e.to_string())?;
        let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
        let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
        forest
            .add_tree_with_recipe(&tree, f.clone(), TreePlacement::new(Vec3::ZERO, 0.))
            .map_err(|e| e.to_string())?;
        let still = forest
            .render(&view(Vec3::new(0.95, 0.75, 1.7), Vec3::new(0., 0.4, 0.)), 1300, 900)
            .map_err(|e| e.to_string())?;
        write_png(&out.join(format!("spring-{at}.png")), &still).map_err(|e| e.to_string())?;
        println!("spring {at}: {} pinnae", tree.foliage.instances.len());
    }
    Ok(())
}

fn view(position: Vec3, target: Vec3) -> Camera {
    Camera { position, target, field_of_view: 45., near: 0.03, far: 200. }
}

fn many(family: &Family, out: &Path, count: u32) -> Result<(), String> {
    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.set_scene(SceneRow { sun_elevation: 42., ..SceneRow::default() });
    let empty = forest.gpu_bytes().total;
    let (mut grown, mut sent, mut host) = (0., 0., 0);
    let mut rng = Rng::new(7);
    // One fern a square metre and a half, shaken off its grid.
    let side = f64::from(count).sqrt().ceil() as u32;
    for k in 0..count {
        let f = seeded(family, 1000 + k);
        let t = Instant::now();
        let tree = mesh::drawn(&f).map_err(|e| e.to_string())?;
        grown += t.elapsed().as_secs_f64();
        host += bytes(&tree).iter().sum::<usize>();
        let cell = |i: u32| (f64::from(i) - f64::from(side) / 2. + 0.5) * 1.25;
        let shake = Vec3::new(rng.range(-0.5, 0.5), 0., rng.range(-0.5, 0.5));
        let at = Vec3::new(cell(k % side), 0., cell(k / side)) + shake;
        let place = TreePlacement::new(at, rng.range(0., std::f64::consts::TAU));
        let t = Instant::now();
        forest.add_tree_with_recipe(&tree, f, place).map_err(|e| e.to_string())?;
        sent += t.elapsed().as_secs_f64();
        if (k + 1) % 50 == 0 {
            println!("  {} uploaded after {sent:.2} s", k + 1);
        }
    }
    println!("{count} ferns: grown {grown:.2} s on one thread, uploaded {sent:.2} s, host {:.1} MB", host as f64 / MB);
    let edge = f64::from(side) * 0.625;
    let low = view(Vec3::new(0.3, 0.75, edge - 1.), Vec3::new(0., 0.35, 0.));
    let high = view(Vec3::new(edge * 0.4, edge * 0.95, edge * 1.6), Vec3::new(0., 0.2, edge * 0.1));
    let usual = TierPolicy::default();
    let full = TierPolicy { forced: Some(ForestTier::Hero), max_heroes: count as usize, ..usual };
    for (name, policy) in [("full", full), ("default", usual)] {
        forest.set_tier_policy(policy);
        for (place, camera) in [("low", &low), ("high", &high)] {
            let frame = forest.frame("ferns", SIZE);
            let wait = |f: &ForestRenderer| {
                f.gpu().device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())
            };
            let mut ms = Vec::new();
            for i in 0..90 {
                let t = Instant::now();
                forest.draw(camera, SIZE, frame.target());
                wait(&forest)?;
                if i >= 30 {
                    ms.push(t.elapsed().as_secs_f64() * 1e3);
                }
            }
            println!("{name} {place}: ms a frame, submitted to finished {:.2}", median(ms));
            println!("   {:?}", forest.last_stats());
            let still = forest.render(camera, SIZE.0, SIZE.1).map_err(|e| e.to_string())?;
            write_png(&out.join(format!("floor-{name}-{place}.png")), &still)
                .map_err(|e| e.to_string())?;
        }
        println!("{name}: {:?} empty {:.1} MB", forest.gpu_bytes(), empty as f64 / MB);
    }
    println!("frame error {:?}", forest.frame_error());
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [json, out, count] = &args[..] else {
        return Err("usage: fern_cost <family.json> <out-dir> <count>".into());
    };
    let text = std::fs::read_to_string(json).map_err(|e| e.to_string())?;
    let rows = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let family = params::overlay(&Preset::DatePalm.parameters(), &rows)
        .map_err(|e| format!("{e:?}"))?;
    let out = Path::new(out);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    one(&family)?;
    spring(&family, out)?;
    many(&family, out, count.parse().map_err(|_| "count")?)
}

fn wood_triangles(w: &telperion_core::surface::SurfaceMesh) -> usize {
    w.chunks.iter().map(|c| c.indices.len() / 3).sum()
}
