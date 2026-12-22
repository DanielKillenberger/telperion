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
//!
//! And whether the same stand can be grown at a coarser counting size
//! (`forest-averages-from-the-growth-law`, R3 and R4):
//!
//!   forest_sums counted <cols> <rows> <dir> <bough_m> <years> <every> <threads>
//!   forest_sums layers <full dir> <dir>...           leaf and wood by height
//!   forest_sums step <full dir> <dir>...             what an eye sees change
//!   forest_sums classes <full dir>                   one tree for a class
//!   forest_sums classed <full dir> <n> <draw> <dir>  such a stand, kept
mod bvh;
mod counted;
mod grid;
mod layers;
mod look;
mod march;
mod picture;
mod predict;
mod scene;
mod seeds;
mod stand;
mod step;
mod summary;
mod trace;
mod truth;
mod views;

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
        ["counted", cols, rows, dir, bough, years, every, threads] => counted::run(
            (number(cols)? as usize, number(rows)? as usize),
            Path::new(dir),
            counted::Way {
                bough: real(bough)?,
                years: number(years)?,
                every: number(every)?,
            },
            number(threads)? as usize,
        ),
        ["layers", full, ref others @ ..] => layers::compare(Path::new(full), others),
        ["step", full, ref others @ ..] => step::run(Path::new(full), others),
        ["classed", full, n, draw, dir] => layers::classed(
            Path::new(full),
            number(n)? as usize,
            u64::from(number(draw)?),
            Path::new(dir),
        ),
        ["classes", dir] => layers::classes(Path::new(dir)),
        ["predict", dir] => predict::run(Path::new(dir)),
        _ => Err("probe | stand | trace | look | seeds | predict".into()),
    }
}

/// Whether a view is among those `FS_VIEWS` names; all of them without it.
fn wanted(view: &str) -> bool {
    std::env::var("FS_VIEWS").map_or(true, |v| v.split(',').any(|w| view == w))
}
