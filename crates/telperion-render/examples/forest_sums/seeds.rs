//! What a seed decides before anything is grown (R2): every tree measured at
//! four ages, timed on one thread.
use super::scene::{self, splitmix64, NAMES, SPECIES};
use super::summary::element_sheet;
use std::{fs, io::Write, path::Path};
use telperion_core::pipeline::{self, Request, Schedule};

pub const AGES: [f64; 4] = [5.0, 10.0, 25.0, 50.0];

/// One tree as measured on what would be drawn of it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tree {
    pub height: f64,
    /// Mean of its two horizontal extents.
    pub width: f64,
    pub leaf_area: f64,
    /// Height below which a fiftieth of the leaf area hangs.
    pub base: f64,
    pub grow_ms: f64,
    pub total_ms: f64,
}

/// The grower's own draws from a seed (`grow/engine.rs`, `grow/rng.rs`, both
/// private; restated here): vigour, apical control, habit, clearing, the root
/// drive and the site's sky bias.
pub fn draws(seed: u32) -> [f64; 6] {
    let mix = |b: u64, c: u64, d: u64| {
        let h = splitmix64(u64::from(seed) ^ splitmix64(b));
        splitmix64(splitmix64(h ^ splitmix64(c)) ^ splitmix64(d))
    };
    let unit = |key: u64| (splitmix64(key) >> 11) as f64 / (1u64 << 53) as f64;
    let genotype = |axis: u64| {
        let part = |i| unit(mix(0, 0x4745_4E4F_5459_5045, axis * 3 + i));
        let x = (part(0) + part(1) + part(2)) * (2.0 / 3.0) - 1.0;
        (2.2 * x).tanh() / 2.2f64.tanh()
    };
    let drive = 2.0 * unit(mix(0, 0x524F_4F54, 0) ^ 0x4452_4956) - 1.0;
    let site = unit(mix(0, 0x5349_5445_534B_5931, 1));
    [
        genotype(0),
        genotype(1),
        genotype(2),
        genotype(3),
        drive,
        site,
    ]
}

fn measure(species: usize, seed: u32, age: f64) -> Result<Tree, String> {
    let family = scene::family(SPECIES[species], seed, age);
    let request = Request {
        schedule: Schedule::Serial,
        ..Request::drawn()
    };
    let out = pipeline::build(&family, request)
        .map_err(|e| e.to_string())?
        .outputs;
    let missing = || format!("{} {seed} at {age} drew nothing", NAMES[species]);
    let leaves = out.leaves.ok_or_else(missing)?;
    let element = out.element.ok_or_else(missing)?;
    let wood = out
        .curve
        .as_ref()
        .and_then(|c| c.bounds())
        .ok_or_else(missing)?;
    let (mut low, mut high) = (wood.min, wood.max);
    if let Some(b) = leaves.bounds {
        low.x = low.x.min(b.min.x);
        low.z = low.z.min(b.min.z);
        high.x = high.x.max(b.max.x);
        high.y = high.y.max(b.max.y);
        high.z = high.z.max(b.max.z);
    }
    let one: f64 = element_sheet(&element).iter().map(|p| p.area).sum();
    let r = leaves.instances.reference;
    let mut hung: Vec<(f64, f64)> = (leaves.instances.leaves.iter())
        .map(|&l| (r.position(l).y, one * r.scale(l).powi(2)))
        .collect();
    hung.sort_by(|a, b| a.0.total_cmp(&b.0));
    let leaf_area: f64 = hung.iter().map(|h| h.1).sum();
    let mut below = 0.0;
    let base = hung.iter().find(|h| {
        below += h.1;
        below >= 0.02 * leaf_area
    });
    Ok(Tree {
        height: high.y,
        width: 0.5 * (high.x - low.x + high.z - low.z),
        leaf_area,
        base: base.map_or(0.0, |h| h.0),
        grow_ms: out.stages.skeleton_ms,
        total_ms: out.stages.total_ms,
    })
}

/// Seeds `from..to` of one species into `dir`, a line a tree, written as
/// they come so that a stopped run keeps what it has.
pub fn grow(species: usize, from: u32, to: u32, dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("seeds-{}.csv", NAMES[species]));
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    for seed in from..to {
        let mut line = seed.to_string();
        for age in AGES {
            let t = measure(species, seed, age)?;
            for v in [
                t.height,
                t.width,
                t.leaf_area,
                t.base,
                t.grow_ms,
                t.total_ms,
            ] {
                line += &format!(",{v:.4}");
            }
        }
        writeln!(file, "{line}").map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Every seed of a species with its trees at `AGES`.
pub fn load(species: usize, dir: &Path) -> Result<Vec<(u32, [Tree; 4])>, String> {
    let path = dir.join(format!("seeds-{}.csv", NAMES[species]));
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let row = |line: &str| {
        let v: Vec<f64> = line.split(',').filter_map(|w| w.parse().ok()).collect();
        let tree = |i: usize| Tree {
            height: v[1 + 6 * i],
            width: v[2 + 6 * i],
            leaf_area: v[3 + 6 * i],
            base: v[4 + 6 * i],
            grow_ms: v[5 + 6 * i],
            total_ms: v[6 + 6 * i],
        };
        (v[0] as u32, [tree(0), tree(1), tree(2), tree(3)])
    };
    Ok(text.lines().map(row).collect())
}
