//! Which tree grows where on mote's planet, from what each species stands.
//! A prototype for `.flow/specs/parked/trees-grow-where-they-belong-on-the-planet.md`.
mod climate;
mod ground;
mod maps;
mod mote;
mod nutrients;
mod openings;
mod places;
mod share;
mod site;
mod sizes;
mod species;
mod stand;
#[cfg(test)]
mod tests;
mod water;

use maps::{along, over, Detail, Window};
use std::{path::Path, process::ExitCode};

const HELP: &str = "belong map OUT WIDE HIGH LEVEL SOIL SOUTH NORTH WEST EAST
belong line OUT COUNT LEVEL SOIL LAT LON LAT LON
belong stand OUT LAT LON WIDE
Every tree of a square WIDE metres a side.
belong sizes OUT
Grows each species at six ages and measures it.
belong ask PLACES OUT
PLACES has a line for each real place: name, latitude, share of sun or nothing,
twelve monthly means in C, twelve sums of rain in mm and, if wanted, the only
species to be sown there and the share of Germany's forests on poorer soil.
SOIL is yes or no: whether slope, rock and hollows count.";

fn run(args: &[String]) -> Option<()> {
    let number = |k: usize| args.get(k)?.parse::<f64>().ok();
    let count = |k: usize| args.get(k)?.parse::<usize>().ok();
    let species = species::all();
    let out = Path::new(args.get(1)?);
    if args[0] == "sizes" {
        std::fs::write(out, sizes::grown(&species)).expect("the output file");
        return Some(());
    }
    if args[0] == "stand" {
        let square = stand::Square {
            up: site::direction(number(2)?, number(3)?),
            wide: number(4)?,
        };
        let begun = std::time::Instant::now();
        let trees = stand::trees(&square, &species, &sizes::Sizes::new(&species));
        eprintln!("{} trees in {:.2?}", trees.len(), begun.elapsed());
        std::fs::write(out, stand::listed(&trees, &species)).expect("the output file");
        return Some(());
    }
    if args[0] == "ask" {
        let asked = std::fs::read_to_string(out).expect("the places");
        std::fs::write(args.get(2)?, places::answer(&species, &asked)).expect("the output file");
        return Some(());
    }
    let detail = |high: usize, k: usize| {
        Some(Detail {
            wide: count(2)?,
            high,
            level: count(k)? as u32,
            soil: args.get(k + 1)? == "yes",
        })
    };
    let (points, detail) = match args[0].as_str() {
        "map" => {
            let window = Window {
                south: number(6)?,
                north: number(7)?,
                west: number(8)?,
                east: number(9)?,
            };
            (over(&window, count(2)?, count(3)?), detail(count(3)?, 4)?)
        }
        "line" => {
            let ends = ([number(5)?, number(6)?], [number(7)?, number(8)?]);
            (along(ends.0, ends.1, count(2)?), detail(1, 3)?)
        }
        _ => return None,
    };
    maps::write(out, &species, &points, &detail).expect("the output file");
    Some(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() && run(&args).is_some() {
        return ExitCode::SUCCESS;
    }
    eprintln!("{HELP}");
    ExitCode::FAILURE
}
