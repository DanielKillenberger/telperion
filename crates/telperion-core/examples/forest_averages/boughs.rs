//! Boughs counted in cells of 1, 2 and 4 m, the light still in cells of 0.5 m.
use super::{compare::*, NAMES};
use telperion_core::pipeline::counted::{self, Counting};

const SIZES: [f64; 3] = [1.0, 2.0, 4.0];

pub fn boughs(species: usize, seeds: u32, way: Counting) {
    let counted = SIZES.map(|bough| (format!("{bough} m"), Counting { bough, ..way }));
    let kinds: Vec<_> = std::iter::once(("full".to_string(), Counting::default()))
        .chain(counted)
        .collect();
    println!("{way:?}");
    let mut errors: Vec<[Errors; 2]> = kinds.iter().map(|_| Default::default()).collect();
    for seed in 1..=seeds {
        let full = grow(species, seed, Counting::default());
        for (e, (_, way)) in errors.iter_mut().zip(&kinds) {
            let other = grow(species, seed, *way);
            for k in 0..2 {
                e[k].add(&full[k].0, &other[k], way.bough.max(1.0));
            }
        }
    }
    println!(
        "{seeds} seeds of {}; mean / mean size / worst",
        NAMES[species]
    );
    for ((name, _), e) in kinds.iter().zip(&errors) {
        for (age, e) in AGES.iter().zip(e) {
            println!("{age} {name}: {}", e.line());
        }
    }
}

/// Boughs counted once, at 40 years, and the tree grown on from there: what
/// one act of counting changes at once, and what the counted law adds.
pub fn once(species: usize, seeds: u32) {
    const YEARS: [u32; 5] = [40, 41, 42, 45, 50];
    println!(
        "{seeds} seeds of {}; leaf area and wood against full, %",
        NAMES[species]
    );
    for size in SIZES {
        let mut sums = [[0.0f64; 5]; 3];
        for seed in 1..=seeds {
            let family = super::family(species, seed);
            let mut full = counted::session(&family, Counting::default());
            let mut other = counted::session(&family, Counting::default());
            full.grow_to(39);
            other.grow_to(39);
            other.count_as(Counting::boughs(size));
            for (k, year) in YEARS.into_iter().enumerate() {
                full.grow_to(year);
                other.grow_to(year);
                other.count_as(Counting::default());
                let (a, b) = (counted::shape(&full), counted::shape(&other));
                sums[0][k] += b.leaf_area / a.leaf_area - 1.0;
                sums[1][k] += b.wood_volume / a.wood_volume - 1.0;
                sums[2][k] += b.segments as f64 / a.segments as f64;
            }
        }
        let line = |v: [f64; 5]| {
            v.map(|x| format!("{:+.1}", 100.0 * x / f64::from(seeds)))
                .join(" ")
        };
        println!(
            "{size} m, years {YEARS:?}: leaf {} | wood {} | segments {}",
            line(sums[0]),
            line(sums[1]),
            line(sums[2])
        );
    }
}
