//! The stand grown with its small boughs counted: every tree by the growth
//! law from its own seed, summed like the full one, with what each step cost.
use super::{
    scene::{self, Spec, NAMES, SPECIES},
    stand::save_summary,
    summary::{summarise_counted, Summary},
};
use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
    time::Instant,
};
use telperion_core::{
    mesh::{self, counted::Counted},
    pipeline::counted::Counting,
};

/// Boughs under `bough` metres counted `every` so many years, in the last
/// `years` before the tree's age; nothing counted at 0 m.
#[derive(Clone, Copy)]
pub struct Way {
    pub bough: f64,
    pub years: u32,
    pub every: u32,
}

impl Way {
    fn counting(&self, age: f64) -> Counting {
        Counting {
            bough: self.bough,
            from: (age as u32).saturating_sub(self.years),
            every: self.every,
            ..Counting::RESOLVED
        }
    }
}

/// One tree's milliseconds and size.
struct Row {
    grow_ms: f64,
    draw_ms: f64,
    sum_ms: f64,
    leaves: usize,
    cells: usize,
    mixed: f64,
    /// Root mean square way a leaf hangs from where it was drawn, metres.
    shift: f64,
}

fn shift(tree: &Counted) -> f64 {
    let hung = tree.leaves.iter().flat_map(|&l| &tree.hung[l as usize]);
    let (square, all) = hung.fold((0.0, 0.0), |(s, n), (by, copies)| {
        (s + copies * by.length().powi(2), n + copies)
    });
    f64::sqrt(square / all)
}

fn plant(spec: &Spec, way: Way) -> Result<(Row, Summary), String> {
    let text = |e: telperion_core::Error| e.to_string();
    let family = scene::family(SPECIES[spec.species], spec.seed, spec.age);
    let mut clock = Instant::now();
    let mut lap = || {
        let ms = clock.elapsed().as_secs_f64() * 1e3;
        clock = Instant::now();
        ms
    };
    let mut session = mesh::GrowthSession::begin(family).map_err(text)?;
    session.count_as(way.counting(spec.age));
    session.grow_to(spec.age).map_err(text)?;
    let grow_ms = lap();
    let tree = session.drawn_counted().map_err(text)?;
    drop(session);
    let draw_ms = lap();
    let summary = summarise_counted(&tree, spec.species, spec.pos, spec.yaw);
    let row = Row {
        grow_ms,
        draw_ms,
        sum_ms: lap(),
        leaves: tree.leaves.len(),
        cells: summary.len(),
        mixed: tree.mixed as f64 / tree.runs.len() as f64,
        shift: shift(&tree),
    };
    Ok((row, summary))
}

/// Grows the stand on `threads` threads into `dir`, a line of costs a tree.
pub fn run(size: (usize, usize), dir: &Path, way: Way, threads: usize) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let specs = scene::specs(size.0, size.1);
    let next = AtomicUsize::new(0);
    let start = Instant::now();
    let work = || {
        let mut rows = Vec::new();
        while let Some((i, spec)) = {
            let i = next.fetch_add(1, Ordering::Relaxed);
            specs.get(i).map(|s| (i, s))
        } {
            let (row, summary) = plant(spec, way)?;
            save_summary(&dir.join(format!("tree-{i}.sum")), &summary)?;
            rows.push((i, row));
        }
        Ok::<_, String>(rows)
    };
    let parts = std::thread::scope(|s| {
        let all: Vec<_> = (0..threads).map(|_| s.spawn(work)).collect();
        (all.into_iter())
            .map(|t| t.join().expect("a growing thread"))
            .collect::<Result<Vec<_>, _>>()
    })?;
    let wall = start.elapsed().as_secs_f64();
    let mut rows: Vec<_> = parts.into_iter().flatten().collect();
    rows.sort_by_key(|r| r.0);
    let mut table =
        String::from("tree,species,age,grow_ms,draw_ms,sum_ms,leaves,cells,mixed,shift\n");
    for (i, r) in &rows {
        let s = &specs[*i];
        table += &format!(
            "{i},{},{},{:.2},{:.2},{:.2},{},{},{:.4},{:.3}\n",
            NAMES[s.species],
            s.age,
            r.grow_ms,
            r.draw_ms,
            r.sum_ms,
            r.leaves,
            r.cells,
            r.mixed,
            r.shift
        );
    }
    let mean = |f: fn(&Row) -> f64| rows.iter().map(|r| f(&r.1)).sum::<f64>() / rows.len() as f64;
    println!(
        "{} trees on {threads} threads in {wall:.2} s; a tree: grow {:.1} ms, draw {:.1} ms, sum {:.1} ms, {:.0} leaves drawn",
        rows.len(),
        mean(|r| r.grow_ms),
        mean(|r| r.draw_ms),
        mean(|r| r.sum_ms),
        mean(|r| r.leaves as f64),
    );
    fs::write(dir.join("costs.csv"), table).map_err(|e| e.to_string())
}
