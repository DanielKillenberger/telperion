//! Can a tree's size be known before it is grown? The spread between seeds,
//! and three predictors judged on seeds they were not fitted to (R2).
use super::{
    scene::NAMES,
    seeds::{self, Tree, AGES},
};
use std::path::Path;

/// A 1080p pixel at a 50 degree view, as a share of the distance.
const PIXEL: f64 = 0.000_863_5;
const DISTANCES_M: [f64; 3] = [400.0, 800.0, 1600.0];
/// Held against the size of the weights, on standardised inputs.
const RIDGE: f64 = 0.05;

type Get = fn(&Tree) -> f64;
const TRAITS: [(&str, Get); 4] = [
    ("height_m", |t| t.height),
    ("width_m", |t| t.width),
    ("leaf_m2", |t| t.leaf_area),
    ("base_m", |t| t.base),
];

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

fn deviation(v: &[f64]) -> f64 {
    let m = mean(v);
    mean(&v.iter().map(|x| (x - m).powi(2)).collect::<Vec<_>>()).sqrt()
}

/// Least squares with a small ridge over standardised columns, solved by
/// elimination: the weights, with the means and deviations they expect.
struct Fit {
    centre: Vec<f64>,
    scale: Vec<f64>,
    weights: Vec<f64>,
    level: f64,
}

impl Fit {
    fn of(x: &[Vec<f64>], y: &[f64]) -> Self {
        let n = x.first().map_or(0, Vec::len);
        let column = |i: usize| x.iter().map(|r| r[i]).collect::<Vec<_>>();
        let centre: Vec<f64> = (0..n).map(|i| mean(&column(i))).collect();
        let scale: Vec<f64> = (0..n).map(|i| deviation(&column(i)).max(1e-9)).collect();
        let level = mean(y);
        let z = |r: &Vec<f64>, i: usize| (r[i] - centre[i]) / scale[i];
        let mut a = vec![vec![0.0; n + 1]; n];
        for (row, &want) in x.iter().zip(y) {
            for i in 0..n {
                (0..n).for_each(|j| a[i][j] += z(row, i) * z(row, j));
                a[i][n] += z(row, i) * (want - level);
            }
        }
        for i in 0..n {
            a[i][i] += RIDGE * x.len() as f64;
        }
        for i in 0..n {
            let pivot = a[i].clone();
            for (k, row) in a.iter_mut().enumerate() {
                if k != i {
                    let f = row[i] / pivot[i];
                    (i..=n).for_each(|j| row[j] -= f * pivot[j]);
                }
            }
        }
        let weights = (0..n).map(|i| a[i][n] / a[i][i]).collect();
        Self {
            centre,
            scale,
            weights,
            level,
        }
    }

    fn at(&self, x: &[f64]) -> f64 {
        let part = |i: usize| self.weights[i] * (x[i] - self.centre[i]) / self.scale[i];
        self.level + (0..x.len()).map(part).sum::<f64>()
    }
}

/// The inputs of each predictor for one seed; none for species and age alone.
fn inputs(seed: u32, trees: &[Tree; 4]) -> [Vec<f64>; 4] {
    let drawn = seeds::draws(seed);
    let mut known = drawn.to_vec();
    known.extend(drawn.iter().take(5).map(|v| v * v));
    let young = |t: &Tree| {
        let mut v = drawn.to_vec();
        v.extend([t.height, t.width, t.leaf_area, t.base]);
        v
    };
    [Vec::new(), known, young(&trees[0]), young(&trees[1])]
}

const PREDICTORS: [&str; 4] = ["age only", "seed draws", "draws + age 5", "draws + age 10"];

pub fn run(dir: &Path) -> Result<(), String> {
    for (species, name) in NAMES.iter().enumerate() {
        let all = seeds::load(species, dir)?;
        println!("\n# {name}, {} seeds", all.len());
        println!("age grow_ms median/max total_ms median/max");
        for (a, age) in AGES.iter().enumerate() {
            let mut grow: Vec<f64> = all.iter().map(|(_, t)| t[a].grow_ms).collect();
            let mut total: Vec<f64> = all.iter().map(|(_, t)| t[a].total_ms).collect();
            grow.sort_by(f64::total_cmp);
            total.sort_by(f64::total_cmp);
            let (mid, last) = (all.len() / 2, all.len() - 1);
            println!(
                "{age} {:.1}/{:.1} {:.1}/{:.1}",
                grow[mid], grow[last], total[mid], total[last]
            );
        }
        println!("age trait mean sd min max sd_px@400/800/1600");
        for (a, age) in AGES.iter().enumerate().skip(1) {
            for (what, get) in TRAITS {
                let v: Vec<f64> = all.iter().map(|(_, t)| get(&t[a])).collect();
                let low = v.iter().copied().fold(f64::INFINITY, f64::min);
                let high = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let sd = deviation(&v);
                println!(
                    "{age} {what} {:.2} {sd:.2} {low:.2} {high:.2} {}",
                    mean(&v),
                    pixels(what, sd)
                );
            }
        }
        println!(
            "age trait predictor mean_abs worst r2 mean_px@400/800/1600 worst_px@400/800/1600"
        );
        for (a, age) in AGES.iter().enumerate().skip(1) {
            for (what, get) in TRAITS {
                for (p, label) in PREDICTORS.iter().enumerate() {
                    if p == 3 && *age <= 10.0 {
                        continue;
                    }
                    let (average, worst, r2) = held_out(&all, a, get, p);
                    println!(
                        "{age} {what} | {label} | {average:.2} {worst:.2} {r2:.2} {} {}",
                        pixels(what, average),
                        pixels(what, worst)
                    );
                }
            }
        }
    }
    Ok(())
}

fn pixels(what: &str, metres: f64) -> String {
    if what == "leaf_m2" {
        return "-".into();
    }
    DISTANCES_M
        .map(|d| format!("{:.1}", metres / (PIXEL * d)))
        .join("/")
}

/// Five folds: every seed is judged by a fit that never saw it. The mean and
/// largest error, and the share of the spread explained.
fn held_out(all: &[(u32, [Tree; 4])], age: usize, get: Get, predictor: usize) -> (f64, f64, f64) {
    const FOLDS: usize = 5;
    let mut errors = Vec::with_capacity(all.len());
    for fold in 0..FOLDS {
        let row =
            |(seed, t): &(u32, [Tree; 4])| (inputs(*seed, t)[predictor].clone(), get(&t[age]));
        let (mut x, mut y) = (Vec::new(), Vec::new());
        for (_, tree) in all.iter().enumerate().filter(|(i, _)| i % FOLDS != fold) {
            let (input, want) = row(tree);
            x.push(input);
            y.push(want);
        }
        let fit = Fit::of(&x, &y);
        for (_, tree) in all.iter().enumerate().filter(|(i, _)| i % FOLDS == fold) {
            let (input, want) = row(tree);
            errors.push(fit.at(&input) - want);
        }
    }
    let truth: Vec<f64> = all.iter().map(|(_, t)| get(&t[age])).collect();
    let size: Vec<f64> = errors.iter().map(|e| e.abs()).collect();
    let square = mean(&errors.iter().map(|e| e * e).collect::<Vec<_>>());
    let worst = size.iter().copied().fold(0.0, f64::max);
    (
        mean(&size),
        worst,
        1.0 - square / deviation(&truth).powi(2).max(1e-12),
    )
}
