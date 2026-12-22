//! The 800 trees of `forest-sums` at 25 and 50 years, each grown at every
//! counting size against its own full growth (R2).
use super::{compare::*, NAMES};
use std::{
    fmt::Write,
    path::Path,
    sync::{
        atomic::{AtomicU32, Ordering},
        Mutex,
    },
};
use telperion_core::pipeline::counted::{Counting, Shape};

const SIZES: [f64; 3] = [1.0, 2.0, 4.0];
/// Years before the asked age in which boughs are counted, and how often.
const LAST: (u32, u32) = (20, 5);

/// A tree read at one age, and how much of its leaf hangs in another cell.
struct Tree {
    shape: Shape,
    cells: f64,
    ms: f64,
}

/// Names of the ways a tree is grown: in full, with coarser light, with its
/// boughs counted every year, and with them counted in its last years only.
fn names() -> Vec<String> {
    let of = |what: &str| SIZES.map(|s| format!("{what} {s} m"));
    [vec!["full".to_string()]]
        .into_iter()
        .chain(["light cell", "boughs", "boughs last 20 years"].map(|w| of(w).to_vec()))
        .flatten()
        .collect()
}

fn ways(species: usize, seed: u32) -> Vec<[Tree; 2]> {
    let full = grow(species, seed, Counting::default());
    let mut all = vec![(full.clone(), 1.0)];
    for size in SIZES {
        all.push((grow(species, seed, Counting::cells(size)), size));
    }
    for size in SIZES {
        all.push((grow(species, seed, Counting::boughs(size)), size));
    }
    for size in SIZES {
        let last = |k: usize| {
            let way = Counting {
                from: AGES[k] - LAST.0,
                every: LAST.1,
                ..Counting::boughs(size)
            };
            grow_to(species, seed, way, &AGES[..=k])
                .pop()
                .expect("an age")
        };
        all.push(([last(0), last(1)], size));
    }
    let read = |(pair, size): (Pair, f64)| {
        let mut k = 0;
        pair.map(|(mut shape, ms)| {
            let cells = misplaced(&full[k].0, &shape, size);
            k += 1;
            shape.leaves = Vec::new();
            Tree { shape, cells, ms }
        })
    };
    all.into_iter().map(read).collect()
}

fn mean_sd(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    let square = v.iter().map(|x| (x - mean).powi(2)).sum::<f64>();
    (mean, (square / (n - 1.0)).sqrt())
}

/// Mean, mean size and largest size of an error.
fn error(v: &[f64], digits: usize) -> String {
    let size = v.iter().map(|x| x.abs()).sum::<f64>() / v.len() as f64;
    let worst = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    format!(
        "{:+.digits$} {size:.digits$} {worst:.digits$}",
        mean_sd(v).0
    )
}

pub fn run(species: usize, seeds: u32, threads: usize, csv: &Path) {
    let next = AtomicU32::new(1);
    let grown = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let seed = next.fetch_add(1, Ordering::Relaxed);
                if seed > seeds {
                    break;
                }
                let tree = ways(species, seed);
                grown.lock().expect("no thread failed").push((seed, tree));
            });
        }
    });
    let mut grown = grown.into_inner().expect("no thread failed");
    grown.sort_by_key(|g| g.0);
    let mut table = String::from("species,seed,way,age,height,width,leaf,wood,cells,segments,ms\n");
    println!(
        "{seeds} {}; errors as mean, mean size, worst; sd is over the seeds, as a share of full's",
        NAMES[species]
    );
    println!("age | way | height m | width m | leaf % | wood % | leaf in another cell % | sd height, leaf | segments | ms");
    for (w, name) in names().iter().enumerate() {
        for (k, age) in AGES.iter().enumerate() {
            let of = |f: &dyn Fn(&Tree, &Tree) -> f64| -> Vec<f64> {
                grown.iter().map(|g| f(&g.1[w][k], &g.1[0][k])).collect()
            };
            let share = |f: fn(&Shape) -> f64| {
                let (a, b) = (of(&|t, _| f(&t.shape)), of(&|_, full| f(&full.shape)));
                mean_sd(&a).1 / mean_sd(&b).1
            };
            println!(
                "{age} | {name} | {} | {} | {} | {} | {:.0} | {:.2} {:.2} | {:.0} | {:.1}",
                error(&of(&|t, f| t.shape.height - f.shape.height), 2),
                error(&of(&|t, f| t.shape.width - f.shape.width), 2),
                error(
                    &of(&|t, f| 100.0 * (t.shape.leaf_area / f.shape.leaf_area - 1.0)),
                    1
                ),
                error(
                    &of(&|t, f| 100.0 * (t.shape.wood_volume / f.shape.wood_volume - 1.0)),
                    1
                ),
                100.0 * mean_sd(&of(&|t, _| t.cells)).0,
                share(|s| s.height),
                share(|s| s.leaf_area),
                mean_sd(&of(&|t, _| t.shape.segments as f64)).0,
                mean_sd(&of(&|t, _| t.ms)).0,
            );
            for (seed, tree) in &grown {
                let (t, s) = (&tree[w][k], &tree[w][k].shape);
                writeln!(
                    table,
                    "{},{seed},{name},{age},{:.3},{:.3},{:.3},{:.5},{:.4},{},{:.2}",
                    NAMES[species],
                    s.height,
                    s.width,
                    s.leaf_area,
                    s.wood_volume,
                    t.cells,
                    s.segments,
                    t.ms
                )
                .expect("a string takes every line");
            }
        }
    }
    std::fs::write(csv, table).expect("the table is written");
}
