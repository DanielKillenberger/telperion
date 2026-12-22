//! One tree at a coarser counting size against its own full growth (R2).
use super::{family, NAMES};
use std::{collections::HashMap, time::Instant};
use telperion_core::pipeline::counted::{self, Counting, Redraw, Shape};

pub const AGES: [u32; 2] = [25, 50];
const SIZES: [f64; 4] = [0.25, 1.0, 2.0, 4.0];

/// A tree at both ages and the milliseconds it took to reach each.
pub type Pair = [(Shape, f64); 2];

pub fn grow(species: usize, seed: u32, counting: Counting) -> Pair {
    let mut session = counted::session(&family(species, seed), counting);
    let start = Instant::now();
    let mut read = 0.0;
    AGES.map(|age| {
        session.grow_to(age);
        let ms = start.elapsed().as_secs_f64() * 1e3 - read;
        let pause = Instant::now();
        let shape = counted::shape(&session);
        read += pause.elapsed().as_secs_f64() * 1e3;
        (shape, ms)
    })
}

/// Share of the leaf area that hangs in another cell of this size.
pub fn misplaced(a: &Shape, b: &Shape, size: f64) -> f64 {
    let mut cells: HashMap<[i32; 3], f64> = HashMap::new();
    let mut add = |shape: &Shape, sign: f64| {
        for (p, area) in &shape.leaves {
            let key = p.map(|v| (v / size).floor() as i32);
            *cells.entry(key).or_default() += sign * area / shape.leaf_area;
        }
    };
    add(a, 1.0);
    add(b, -1.0);
    0.5 * cells.values().map(|v| v.abs()).sum::<f64>()
}

/// Errors of many trees against their full growth: mean, mean size, worst.
#[derive(Default)]
struct Errors {
    height: Vec<f64>,
    width: Vec<f64>,
    leaf: Vec<f64>,
    cells: Vec<f64>,
    ms: Vec<f64>,
    segments: Vec<f64>,
}

impl Errors {
    fn add(&mut self, full: &Shape, other: &(Shape, f64), size: f64) {
        let o = &other.0;
        self.height.push(o.height - full.height);
        self.width.push(o.width - full.width);
        self.leaf.push(o.leaf_area / full.leaf_area - 1.0);
        self.cells.push(misplaced(full, o, size));
        self.ms.push(other.1);
        self.segments.push(o.segments as f64);
    }

    fn line(&self) -> String {
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let size = |v: &[f64]| v.iter().map(|x| x.abs()).sum::<f64>() / v.len() as f64;
        let worst = |v: &[f64]| v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        let of = |v: &[f64], k: f64| {
            format!("{:+.2}/{:.2}/{:.2}", k * mean(v), k * size(v), k * worst(v))
        };
        format!(
            "height {} m | width {} m | leaf {} % | cells {:.0} % | {:.0} segments {:.1} ms",
            of(&self.height, 1.0),
            of(&self.width, 1.0),
            of(&self.leaf, 100.0),
            100.0 * mean(&self.cells),
            mean(&self.segments),
            mean(&self.ms)
        )
    }
}

/// The light cell alone, then the floor: small boughs drawn afresh.
pub fn cells(species: usize, seeds: u32) {
    let kinds = 1 + SIZES.len() * 2 + 1;
    let mut errors: Vec<[Errors; 2]> = (0..kinds).map(|_| Default::default()).collect();
    for seed in 1..=seeds {
        let full = grow(species, seed, Counting::default());
        let mut others = vec![(grow(species, seed, Counting::default()), 1.0)];
        for size in SIZES {
            others.push((grow(species, seed, Counting::cells(size)), size));
        }
        for size in SIZES {
            // Each age has its own small boughs, so each is grown for itself.
            let fresh = [0, 1].map(|k| {
                let mut session = counted::session(&family(species, seed), Counting::default());
                session.grow_to(AGES[k]);
                let boughs = counted::small_boughs(&session, size);
                let redraw = Box::leak(Box::new(Redraw { boughs, salt: 7 }));
                let counting = Counting {
                    redraw: Some(redraw),
                    ..Counting::default()
                };
                grow(species, seed, counting)[k].clone()
            });
            others.push((fresh, size));
        }
        others.push((grow(species, seed + 10_000, Counting::default()), 1.0));
        for (e, (other, size)) in errors.iter_mut().zip(&others) {
            for k in 0..2 {
                e[k].add(&full[k].0, &other[k], *size);
            }
        }
    }
    let names = SIZES.map(|s| format!("light cell {s} m"));
    let floor = SIZES.map(|s| format!("boughs under {s} m redrawn"));
    let names = ["again".to_string()].into_iter().chain(names).chain(floor);
    let names = names.chain(["another seed".to_string()]);
    println!(
        "{} seeds of {}; mean / mean size / worst",
        seeds, NAMES[species]
    );
    for (name, e) in names.zip(&errors) {
        for (age, e) in AGES.iter().zip(e) {
            println!("{age} {name}: {}", e.line());
        }
    }
}
