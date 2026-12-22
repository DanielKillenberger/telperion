//! Grows the stand once, sums every tree, draws the truth, and leaves both on
//! disk, so that the look can be worked on without a card or a grower.
use super::{
    march::Paint,
    scene::{self, Spec, NAMES},
    summary::{summarise, Cell, Summary},
    truth::{self, Picture},
    views::Shot,
};
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};
use telperion_core::{math::Vec3, surface::Bounds};
use telperion_render::{ForestRenderer, TreePlacement};

/// What `stand` leaves for `look`.
pub struct Stand {
    pub trees: Vec<Summary>,
    pub bounds: Bounds,
}

type Key = [i32; 3];

pub fn save_summary(path: &Path, summary: &Summary) -> Result<(), String> {
    let keys: Vec<Key> = summary.iter().map(|(k, _)| *k).collect();
    let cells: Vec<Cell> = summary.iter().map(|(_, c)| *c).collect();
    let mut bytes = (keys.len() as u64).to_le_bytes().to_vec();
    bytes.extend_from_slice(bytemuck::cast_slice(&keys));
    bytes.extend_from_slice(bytemuck::cast_slice(&cells));
    fs::write(path, bytes).map_err(|e| e.to_string())
}

fn load_summary(path: &Path) -> Result<Summary, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let count = u64::from_le_bytes(bytes[..8].try_into().expect("eight bytes")) as usize;
    let split = 8 + count * size_of::<Key>();
    let keys = bytemuck::pod_collect_to_vec::<u8, Key>(&bytes[8..split]);
    let cells = bytemuck::pod_collect_to_vec::<u8, Cell>(&bytes[split..]);
    Ok(keys.into_iter().zip(cells).collect())
}

pub fn save_picture(path: &Path, p: &Picture) -> Result<(), String> {
    let mut bytes = [p.size.0, p.size.1].map(u32::to_le_bytes).concat();
    bytes.extend_from_slice(bytemuck::cast_slice(&p.cover));
    bytes.extend_from_slice(bytemuck::cast_slice(&p.light));
    fs::write(path, bytes).map_err(|e| e.to_string())
}

pub fn load_picture(path: &Path) -> Result<Picture, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let word = |i: usize| u32::from_le_bytes(bytes[i..i + 4].try_into().expect("four bytes"));
    let size = (word(0), word(4));
    let split = 8 + (size.0 * size.1) as usize * 4;
    Ok(Picture {
        size,
        cover: bytemuck::pod_collect_to_vec(&bytes[8..split]),
        light: bytemuck::pod_collect_to_vec(&bytes[split..]),
    })
}

pub fn load(dir: &Path) -> Result<Stand, String> {
    let text = fs::read_to_string(dir.join("bounds.txt")).map_err(|e| e.to_string())?;
    let v: Vec<f64> = text
        .split_whitespace()
        .filter_map(|w| w.parse().ok())
        .collect();
    let mut trees = Vec::new();
    while dir.join(format!("tree-{}.sum", trees.len())).exists() {
        trees.push(load_summary(
            &dir.join(format!("tree-{}.sum", trees.len())),
        )?);
    }
    let bounds = Bounds {
        min: Vec3::new(v[0], v[1], v[2]),
        max: Vec3::new(v[3], v[4], v[5]),
    };
    Ok(Stand { trees, bounds })
}

pub fn paint() -> Paint {
    let mut paint = Paint {
        front: [[0.0; 3]; 4],
        back: [[0.0; 3]; 4],
        bark: [[0.0; 3]; 4],
    };
    for (s, preset) in scene::SPECIES.iter().enumerate() {
        let m = scene::plain(&preset.parameters().drawn_material());
        paint.front[s] = [m.leaf_front_red, m.leaf_front_green, m.leaf_front_blue];
        paint.back[s] = [m.leaf_back_red, m.leaf_back_green, m.leaf_back_blue];
        paint.bark[s] = [m.bark_red, m.bark_green, m.bark_blue];
    }
    paint
}

#[derive(Default)]
struct Cost {
    grow: Duration,
    sum: Duration,
    cells: usize,
    trees: usize,
}

/// Grows, sums and uploads every tree.
fn plant(forest: &mut ForestRenderer, specs: &[Spec], dir: &Path) -> Result<(), String> {
    let mut costs: [Cost; 4] = Default::default();
    for (i, spec) in specs.iter().enumerate() {
        let start = Instant::now();
        let (mut family, mesh) = scene::grow(spec)?;
        let grown = start.elapsed();
        let start = Instant::now();
        let summary = summarise(&mesh, spec.species, spec.pos, spec.yaw);
        let cost = &mut costs[spec.species];
        cost.sum += start.elapsed();
        cost.grow += grown;
        cost.cells += summary.len();
        cost.trees += 1;
        save_summary(&dir.join(format!("tree-{i}.sum")), &summary)?;
        family.material = scene::plain(&family.material);
        forest
            .add_tree_with_recipe(&mesh, family, TreePlacement::new(spec.pos, spec.yaw))
            .map_err(|e| e.to_string())?;
    }
    println!("species trees grow+mesh_ms sum_ms cells KB");
    for (name, c) in NAMES.iter().zip(&costs) {
        let n = c.trees.max(1) as f64;
        println!(
            "{name} {} {:.0} {:.0} {:.0} {:.0}",
            c.trees,
            c.grow.as_secs_f64() * 1e3 / n,
            c.sum.as_secs_f64() * 1e3 / n,
            c.cells as f64 / n,
            c.cells as f64 / n * (size_of::<Cell>() + 12) as f64 / 1024.0,
        );
    }
    Ok(())
}

pub fn run(cols: usize, rows: usize, dir: &Path, sample_m: f64) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let specs = scene::specs(cols, rows);
    let mut forest = truth::renderer(specs.len())?;
    // The windows need the stand's size before it is grown: a box no tree of
    // these ages leaves, checked below.
    let reach = |n: usize| n as f64 * 0.5 * scene::SPACING_M + 8.0;
    let frame = Bounds {
        min: Vec3::new(-reach(cols), 0.0, -reach(rows)),
        max: Vec3::new(reach(cols), 26.0, reach(rows)),
    };
    let shots = Shot::all(frame);
    let start = Instant::now();
    plant(&mut forest, &specs, dir)?;
    println!(
        "planted {} trees in {:.1} s",
        specs.len(),
        start.elapsed().as_secs_f64()
    );
    let b = forest.bounds().ok_or("an empty stand")?;
    println!("stand {:?} to {:?}", b.min, b.max);
    let text = [b.min.x, 0.0, b.min.z, b.max.x, b.max.y, b.max.z].map(|v| v.to_string());
    fs::write(dir.join("bounds.txt"), text.join(" ")).map_err(|e| e.to_string())?;
    for shot in &shots {
        if !super::wanted(&shot.name()) {
            continue;
        }
        let start = Instant::now();
        let picture = truth::picture(&mut forest, shot, sample_m)?;
        let mean = picture.cover.iter().sum::<f32>() / picture.cover.len() as f32;
        let light = picture.light.iter().map(|l| l[1]).sum::<f32>() / picture.light.len() as f32;
        println!(
            "{} {:?} px: cover {mean:.4} green {light:.5}, {:.1} s",
            shot.name(),
            picture.size,
            start.elapsed().as_secs_f64(),
        );
        save_picture(&dir.join(format!("{}.truth", shot.name())), &picture)?;
    }
    println!(
        "card memory {:.0} MB",
        forest.gpu_bytes().total as f64 / 1048576.0
    );
    fs::write(dir.join("frame.txt"), format!("{cols} {rows}")).map_err(|e| e.to_string())
}

/// The windows `run` drew through.
pub fn shots(dir: &Path) -> Result<Vec<Shot>, String> {
    let text = fs::read_to_string(dir.join("frame.txt")).map_err(|e| e.to_string())?;
    let n: Vec<f64> = text
        .split_whitespace()
        .filter_map(|w| w.parse().ok())
        .collect();
    let reach = |n: f64| n * 0.5 * scene::SPACING_M + 8.0;
    Ok(Shot::all(Bounds {
        min: Vec3::new(-reach(n[0]), 0.0, -reach(n[1])),
        max: Vec3::new(reach(n[0]), 26.0, reach(n[1])),
    }))
}
