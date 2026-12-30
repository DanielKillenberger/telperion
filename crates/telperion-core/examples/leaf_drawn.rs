//! The leaf a tree carries and the leaf drawn of it, species by species.
//!
//!   cargo run --profile ci -p telperion-core --example leaf_drawn -- \
//!     [--ages 12,30,60] [--seeds 4] [--threads 8] [family.json ...]
//!
//! The shipped species where no family is named. A family keeps its own seed
//! unless seeds are asked for. One tab-separated line a tree: name, age, seed,
//! m2 carried, m2 drawn, the share drawn, the share of a whole shoot the
//! species' twigs have room for, the share of its leaf a shoot covers,
//! placements, metres of leafy twig, ms.
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Mutex,
};
use telperion_core::{params, pipeline::executor, presets, Family};

const HEAD: &str =
    "species\tage\tseed\tcarried\tdrawn\tshare_drawn\tshoot_share\tcover\tplaced\ttwig_m\tms";

fn read(path: &str) -> Result<Family, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let rows = serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
    let base = presets::by_identity("ordinary").map_err(|e| e.to_string())?;
    params::overlay(&base, &rows).map_err(|e| format!("{path}: {e:?}"))
}

fn line(name: &str, family: &Family) -> String {
    let start = std::time::Instant::now();
    let head = format!("{name}\t{}\t{}", family.age, family.skeleton.seed);
    let measured = executor::grow(family)
        .and_then(|grown| grown.expansion())
        .and_then(|grown| {
            let nodes = &grown.tree().nodes;
            let edge = |i: usize| {
                let from = nodes[i].parent.map(|p| nodes[p as usize].position);
                from.map_or(0., |from| nodes[i].position.distance(from))
            };
            let twig: f64 = grown.tree().bearing_edges().map(edge).sum();
            Ok(grown.leaf_area()?.map(|area| (area, twig)))
        });
    match measured {
        Ok(Some((a, twig))) => format!(
            "{head}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{:.3}\t{}\t{twig:.0}\t{}",
            a.carried,
            a.drawn,
            a.drawn / a.carried,
            a.share,
            a.cover,
            a.placed,
            start.elapsed().as_millis()
        ),
        Ok(None) => format!("{head}\tno leafy shoots"),
        Err(e) => format!("{head}\trefused: {e}"),
    }
}

fn main() -> Result<(), String> {
    let (mut ages, mut seeds, mut threads) = (vec![12, 30, 60], None, 8);
    let mut files = Vec::new();
    let mut args = std::env::args().skip(1);
    let number = |v: &str| v.parse::<u32>().map_err(|e| format!("{v}: {e}"));
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--ages" => ages = value()?.split(',').map(number).collect::<Result<_, _>>()?,
            "--seeds" => seeds = Some(number(&value()?)?),
            "--threads" => threads = number(&value()?)?,
            _ => files.push(arg),
        }
    }
    let mut trees = Vec::new();
    let mut add = |name: &str, family: Family| {
        let own = family.skeleton.seed;
        for &age in &ages {
            for seed in seeds.map_or(own..=own, |n| 1..=n) {
                let mut tree = family.clone();
                (tree.age, tree.skeleton.seed) = (f64::from(age), seed);
                trees.push((name.to_owned(), tree));
            }
        }
    };
    if files.is_empty() {
        for entry in presets::CATALOGUE {
            add(
                entry.1,
                presets::by_identity(entry.1).map_err(|e| e.to_string())?,
            );
        }
    }
    for file in &files {
        let stem = std::path::Path::new(file).file_stem().unwrap_or_default();
        add(&stem.to_string_lossy(), read(file)?);
    }
    let next = AtomicUsize::new(0);
    let lines = Mutex::new(vec![String::new(); trees.len()]);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let at = next.fetch_add(1, Ordering::Relaxed);
                let Some((name, tree)) = trees.get(at) else {
                    break;
                };
                let got = line(name, tree);
                lines.lock().unwrap()[at] = got;
            });
        }
    });
    println!("{HEAD}\n{}", lines.into_inner().unwrap().join("\n"));
    Ok(())
}
