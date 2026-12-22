//! Can a distant forest be drawn from sums of its unique trees, and can a
//! tree's size be known before it is grown? (`forested-planet-prototype-on-mote`,
//! R1 and R2.) A throwaway prototype.
//!
//!   forest_sums probe
//!   forest_sums stand <cols> <rows> <dir> <sample_cm>  grow, sum, draw the truth
//!   forest_sums trace <cols> <rows> <dir>              the same stand, ray traced
//!   forest_sums look <dir>                            the sums against it
//!   forest_sums seeds <species 0-3> <from> <to> <dir>
//!   forest_sums predict <dir>
//!   forest_sums places <file.json>            where the hectare's trees stand
//!   forest_sums export <dir> <ground.json or -> <from> <to>
//!                              trees of the hectare for another renderer (R3)
//!   forest_sums sizes <list.json> <every> <threads> <out.csv>
//!   forest_sums listed <list.json> <dir> <threads>
//!                              trees of the climate's list, first measured,
//!                              then written: those marked `real` with leaves
//!                              and wood, the others only as sums
//!   forest_sums shade <ground.json> <dir> <out.csv>
//!            the light in deep shade by exact rays, and with every bounce
mod bvh;
mod export;
mod flat;
mod grid;
mod levels;
mod listed;
mod look;
mod march;
mod pack;
mod picture;
mod predict;
mod scene;
mod seeds;
mod shade;
mod stand;
mod summary;
mod trace;
mod truth;
mod views;
mod wood;

use std::path::Path;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let number = |v: &str| v.parse::<u32>().map_err(|e| format!("{v}: {e}"));
    let real = |v: &str| v.parse::<f64>().map_err(|e| format!("{v}: {e}"));
    match args[..] {
        ["probe"] => scene::probe(),
        ["stand", cols, rows, dir, sample_cm] => {
            let size = (number(cols)? as usize, number(rows)? as usize);
            stand::run(size.0, size.1, Path::new(dir), real(sample_cm)? / 100.0)
        }
        ["trace", cols, rows, dir] => trace::run(
            number(cols)? as usize,
            number(rows)? as usize,
            Path::new(dir),
        ),
        ["look", dir] => look::run(Path::new(dir)),
        ["seeds", species, from, to, dir] => seeds::grow(
            number(species)? as usize,
            number(from)?,
            number(to)?,
            Path::new(dir),
        ),
        ["places", file] => export::places(Path::new(file)),
        ["export", dir, ground, from, to] => export::run(
            Path::new(dir),
            ground,
            number(from)? as usize,
            number(to)? as usize,
        ),
        ["sizes", list, every, threads, out] => listed::sizes(
            list,
            number(every)? as usize,
            number(threads)? as usize,
            Path::new(out),
        ),
        ["listed", list, dir, threads] => {
            listed::run(list, Path::new(dir), number(threads)? as usize)
        }
        ["shade", ground, within, out] => shade::run(ground, Path::new(within), Path::new(out)),
        ["predict", dir] => predict::run(Path::new(dir)),
        _ => Err("probe | stand | trace | look | seeds | predict | export".into()),
    }
}

/// Whether a view is among those `FS_VIEWS` names; all of them without it.
fn wanted(view: &str) -> bool {
    std::env::var("FS_VIEWS").map_or(true, |v| v.split(',').any(|w| view == w))
}
