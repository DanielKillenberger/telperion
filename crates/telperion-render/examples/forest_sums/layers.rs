//! A stand grown another way against the same trees grown in full: leaf and
//! wood by height, tree by tree, and over cells of ground (R3).
use super::{
    scene::{self, Spec, NAMES},
    stand,
    summary::{Cell, Summary, BASE_M},
};
use std::path::Path;

const LAYER_M: f64 = 4.0;
const LAYERS: usize = 7;
/// Half the stand's planted side, and the side of the plots its spread is
/// read over.
const HALF_M: f64 = 50.0;
const PLOT_M: f64 = 20.0;
const PLOTS: usize = 5;
pub const GROUNDS_M: [f64; 5] = [2.0, 4.0, 8.0, 16.0, 48.0];

fn leaf(c: &Cell) -> f64 {
    c.leaf.iter().map(|&a| f64::from(a)).sum()
}

fn wood(c: &Cell) -> f64 {
    c.wood.iter().map(|&a| f64::from(a)).sum()
}

fn mean_sd(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    let square = v.iter().map(|x| (x - mean).powi(2)).sum::<f64>();
    (mean, (square / (n - 1.0)).sqrt())
}

fn rms(v: impl Iterator<Item = f64>) -> f64 {
    let (mut sum, mut n) = (0.0, 0.0);
    v.for_each(|x| (sum, n) = (sum + x * x, n + 1.0));
    f64::sqrt(sum / n)
}

/// Leaf and wood, m2 on a m2 of ground, by layer and plot.
fn layers(trees: &[Summary]) -> [Vec<Vec<f64>>; 2] {
    let mut out = [(); 2].map(|()| vec![vec![0.0; PLOTS * PLOTS]; LAYERS]);
    for (key, cell) in trees.iter().flatten() {
        let at = key.map(|k| (f64::from(k) + 0.5) * BASE_M);
        let plot = [at[0], at[2]].map(|v| ((v + HALF_M) / PLOT_M).floor());
        if plot.iter().any(|&p| p < 0.0 || p >= PLOTS as f64) {
            continue;
        }
        let layer = ((at[1] / LAYER_M).max(0.0) as usize).min(LAYERS - 1);
        let plot = plot[0] as usize + PLOTS * plot[1] as usize;
        out[0][layer][plot] += leaf(cell) / PLOT_M.powi(2);
        out[1][layer][plot] += wood(cell) / PLOT_M.powi(2);
    }
    out
}

/// Leaf area over square cells of ground inside the planted square.
fn ground(trees: &[Summary], side: f64) -> Vec<f64> {
    let n = (2.0 * HALF_M / side).floor() as usize;
    let mut out = vec![0.0; n * n];
    for (key, cell) in trees.iter().flatten() {
        let at = [key[0], key[2]].map(|k| ((f64::from(k) + 0.5) * BASE_M + HALF_M) / side);
        if at.iter().all(|&v| v >= 0.0 && v < n as f64) {
            out[at[0] as usize + n * at[1] as usize] += leaf(cell);
        }
    }
    out
}

/// A tree's leaf area, wood area, top and mean width of its leafy cells.
fn tree(summary: &Summary) -> [f64; 4] {
    let (mut low, mut high) = ([i32::MAX; 3], [i32::MIN; 3]);
    let mut sums = [0.0; 2];
    for (key, cell) in summary {
        sums[0] += leaf(cell);
        sums[1] += wood(cell);
        for a in 0..3 {
            low[a] = low[a].min(key[a]);
            high[a] = high[a].max(key[a]);
        }
    }
    let span = |a: usize| f64::from(high[a] - low[a] + 1) * BASE_M;
    let top = f64::from(high[1] + 1) * BASE_M;
    [sums[0], sums[1], top, 0.5 * (span(0) + span(2))]
}

fn against(full: &[Summary], other: &[Summary], specs: &[Spec]) {
    let (a, b) = (layers(full), layers(other));
    for (k, what) in ["leaf", "wood"].iter().enumerate() {
        println!("{what} m2/m2 by {LAYER_M} m layer, mean and sd over 20 m plots: full | other");
        for l in 0..LAYERS {
            let (x, y) = (mean_sd(&a[k][l]), mean_sd(&b[k][l]));
            println!(
                "  {:>2.0} m: {:.3} {:.3} | {:.3} {:.3} | {:+.1} % sd {:+.0} %",
                l as f64 * LAYER_M,
                x.0,
                x.1,
                y.0,
                y.1,
                100.0 * (y.0 / x.0 - 1.0),
                100.0 * (y.1 / x.1 - 1.0)
            );
        }
    }
    println!("a tree: leaf m2, wood m2, top m, width m: full mean sd | other mean sd | rms of the same tree's difference");
    for (s, name) in NAMES.iter().enumerate() {
        let of = |t: &[Summary]| -> Vec<[f64; 4]> {
            let mine = t.iter().zip(specs).filter(|(_, p)| p.species == s);
            mine.map(|(t, _)| tree(t)).collect()
        };
        let (x, y) = (of(full), of(other));
        let line = (0..4).map(|k| {
            let pick = |v: &[[f64; 4]]| v.iter().map(|t| t[k]).collect::<Vec<_>>();
            let (p, q) = (mean_sd(&pick(&x)), mean_sd(&pick(&y)));
            let off = rms(x.iter().zip(&y).map(|(a, b)| b[k] - a[k]));
            format!("{:.1} {:.1} | {:.1} {:.1} | {off:.1}", p.0, p.1, q.0, q.1)
        });
        println!("  {name}: {}", line.collect::<Vec<_>>().join(" ; "));
    }
    let off = GROUNDS_M.map(|side| {
        let (x, y) = (ground(full, side), ground(other, side));
        let mean = mean_sd(&x).0;
        let off = rms(x.iter().zip(&y).map(|(a, b)| b - a)) / mean;
        format!(
            "{side} m {:.0} % (sd {:.0} -> {:.0} %)",
            100.0 * off,
            100.0 * mean_sd(&x).1 / mean,
            100.0 * mean_sd(&y).1 / mean_sd(&y).0
        )
    });
    println!(
        "leaf over cells of ground, rms difference: {}",
        off.join(", ")
    );
    let all =
        |t: &[Summary], f: fn(&Cell) -> f64| t.iter().flatten().map(|(_, c)| f(c)).sum::<f64>();
    println!(
        "whole stand: leaf {:+.2} %, wood {:+.2} %",
        100.0 * (all(other, leaf) / all(full, leaf) - 1.0),
        100.0 * (all(other, wood) / all(full, wood) - 1.0)
    );
}

pub fn compare(full: &Path, others: &[&str]) -> Result<(), String> {
    let base = stand::load(full)?.trees;
    let specs = scene::specs(20, 20);
    for dir in others {
        println!("== {dir}");
        against(&base, &stand::load(Path::new(dir))?.trees, &specs);
    }
    Ok(())
}

/// One tree of every `n` of like age and species stands in for all of them,
/// at each one's own place. Not the growth of those trees: measured because
/// it is the only way to a large factor, for its owner to judge.
pub fn stood_in(trees: &[Summary], specs: &[Spec], n: usize, salt: u64) -> Vec<Summary> {
    let mut out = vec![Summary::new(); trees.len()];
    for s in 0..NAMES.len() {
        let mut of: Vec<usize> = (0..trees.len())
            .filter(|&i| specs[i].species == s)
            .collect();
        of.sort_by(|&a, &b| specs[a].age.total_cmp(&specs[b].age));
        for (c, class) in of.chunks(n).enumerate() {
            let key = salt << 32 | (s as u64) << 16 | c as u64;
            let one = class[(scene::splitmix64(key) % class.len() as u64) as usize];
            for &i in class {
                let step = (specs[i].pos - specs[one].pos) / BASE_M;
                let step = [step.x, step.y, step.z].map(|v| v.round() as i32);
                let moved = |(key, cell): &([i32; 3], Cell)| {
                    (std::array::from_fn(|a| key[a] + step[a]), *cell)
                };
                out[i] = trees[one].iter().map(moved).collect();
            }
        }
    }
    out
}

/// Such a stand left on disk, for the means over all of it alone.
pub fn classed(full: &Path, n: usize, draw: u64, dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let trees = stand::load(full)?.trees;
    for (i, tree) in stood_in(&trees, &scene::specs(20, 20), n, draw)
        .iter()
        .enumerate()
    {
        stand::save_summary(&dir.join(format!("tree-{i}.sum")), tree)?;
    }
    for file in ["bounds.txt", "frame.txt"] {
        std::fs::copy(full.join(file), dir.join(file)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// The error of `stood_in` in cells wider than a crown, over many draws.
pub fn classes(dir: &Path) -> Result<(), String> {
    const DRAWS: u64 = 20;
    let trees = stand::load(dir)?.trees;
    let specs = scene::specs(20, 20);
    let wide = [8.0, 16.0, 48.0];
    let full = wide.map(|side| ground(&trees, side));
    let (heights, total) = (
        layers(&trees),
        trees.iter().flatten().map(|c| leaf(&c.1)).sum::<f64>(),
    );
    println!("trees a class, trees grown | stand's leaf: mean, rms, worst % | leaf in 8, 16, 48 m cells: rms % (sd against full's) | leaf by height layer: mean size of error %");
    for n in [1, 2, 5, 10, 25, 50, 100] {
        let (mut off, mut cells, mut sds, mut shape) = (Vec::new(), [0.0; 3], [0.0; 3], 0.0);
        for salt in 0..DRAWS {
            let other = stood_in(&trees, &specs, n, salt);
            let sum = other.iter().flatten().map(|c| leaf(&c.1)).sum::<f64>();
            off.push(100.0 * (sum / total - 1.0));
            for (k, side) in wide.into_iter().enumerate() {
                let (x, y) = (&full[k], ground(&other, side));
                cells[k] += (rms(x.iter().zip(&y).map(|(a, b)| b - a)) / mean_sd(x).0).powi(2);
                sds[k] += mean_sd(&y).1 / mean_sd(x).1;
            }
            let l = layers(&other);
            let (mut wrong, mut all) = (0.0, 0.0);
            for (a, b) in heights[0].iter().zip(&l[0]) {
                wrong += (mean_sd(b).0 - mean_sd(a).0).abs();
                all += mean_sd(a).0;
            }
            shape += wrong / all;
        }
        let d = DRAWS as f64;
        let part = |k: usize| format!("{:.0} ({:.2})", 100.0 * (cells[k] / d).sqrt(), sds[k] / d);
        println!(
            "{n} {} | {:+.2} {:.2} {:.2} | {} | {:.1}",
            4 * 100usize.div_ceil(n),
            mean_sd(&off).0,
            rms(off.iter().copied()),
            off.iter().fold(0.0f64, |m, v| m.max(v.abs())),
            [0, 1, 2].map(part).join(", "),
            100.0 * shape / d
        );
    }
    Ok(())
}
