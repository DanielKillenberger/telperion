//! Can the growth law grow trees at a coarser counting size?
//! (`forest-averages-from-the-growth-law`.) A prototype.
//!
//!   forest_averages census <species 0-3> <seeds> <age>
//!   forest_averages cells <species 0-3> <seeds>
//!   forest_averages boughs <species 0-3> <seeds> <from> <every> <settled> <any|short|alike>
//!   forest_averages once <species 0-3> <seeds>
//!   forest_averages race <species 0-3> <seeds>
//!   forest_averages seeds <species 0-3> <seeds> <threads> <csv>
mod boughs;
mod compare;
mod race;
mod seeds;

use std::time::Instant;
use telperion_core::{
    pipeline::counted::{self, Counting, Fate},
    presets::Preset,
    Family,
};

const SPECIES: [Preset; 4] = [
    Preset::OregonWhiteOak,
    Preset::SilverBirch,
    Preset::EuropeanBeech,
    Preset::NorwaySpruce,
];
pub const NAMES: [&str; 4] = ["oak", "birch", "beech", "spruce"];
const SIZES: [f64; 4] = [0.5, 1.0, 2.0, 4.0];

pub fn family(species: usize, seed: u32) -> Family {
    let mut family = SPECIES[species].parameters();
    family.skeleton.seed = seed;
    family
}

fn census(species: usize, seeds: u32, age: u32) {
    for seed in 1..=seeds {
        let mut session = counted::session(&family(species, seed), Counting::default());
        let start = Instant::now();
        session.grow_to(age);
        let ms = start.elapsed().as_secs_f64() * 1e3;
        println!(
            "  light assim turnover upkeep sinks solver commit creep, ms {:.1?}",
            counted::clock()
        );
        let c = counted::census(session.arena(), &SIZES);
        let share = c.under.iter().map(|u| {
            format!(
                "{:.0}%seg {:.0}%leaf {}boughs",
                100.0 * u.0 as f64 / c.segments as f64,
                100.0 * u.1 / c.leaf_area,
                u.2
            )
        });
        println!(
            "{} {seed} at {age}: {:.1} m, {:.0} m2, {} segments, light {} nodes, {ms:.0} ms | {}",
            NAMES[species],
            c.height,
            c.leaf_area,
            c.segments,
            session.last_light().node_count,
            share.collect::<Vec<_>>().join(" | ")
        );
        println!("  {}", counted::kinds(&session, &SIZES));
        for years in [1, 5, 100] {
            let left = SIZES.map(|h| counted::merged(session.arena(), h, years));
            println!("  merged over {years} years, axes and segments left {left:?}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize| args[i].parse::<u32>().expect("a number");
    match args.first().map(String::as_str) {
        Some("census") => census(number(1) as usize, number(2), number(3)),
        Some("cells") => compare::cells(number(1) as usize, number(2)),
        Some("boughs") => {
            let way = Counting {
                from: number(3),
                every: number(4),
                settled: number(5),
                fate: match args[6].as_str() {
                    "any" => Fate::Any,
                    "short" => Fate::Short,
                    "alike" => Fate::Alike,
                    other => panic!("no fate {other}"),
                },
                ..Counting::RESOLVED
            };
            boughs::boughs(number(1) as usize, number(2), way);
        }
        Some("seeds") => seeds::run(
            number(1) as usize,
            number(2),
            number(3) as usize,
            std::path::Path::new(&args[4]),
        ),
        Some("race") => race::run(number(1) as usize, number(2)),
        Some("once") => boughs::once(number(1) as usize, number(2)),
        _ => eprintln!("census | cells | boughs | once | race | seeds, as the file's head says"),
    }
}
