//! Builds one tree once and prints nothing: what `scripts/count_instructions.py`
//! counts. `tree_cost <preset>[:<seed>][+<rows.json>]`; the rows are a partial
//! wire laid over the preset, and keep a seed of their own where none is asked.
use telperion_core::{params, pipeline, presets::Preset};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tree = std::env::args().nth(1).ok_or("a tree is required")?;
    let (named, rows) = tree
        .split_once('+')
        .map_or((&*tree, None), |(n, r)| (n, Some(r)));
    let (preset, seed) = named
        .split_once(':')
        .map_or((named, None), |(p, s)| (p, Some(s)));
    let mut family = Preset::from_id(preset)
        .ok_or("unknown preset")?
        .parameters();
    if let Some(path) = rows {
        let rows = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        family = params::overlay(&family, &rows).map_err(|e| format!("{e:?}"))?;
    }
    if let Some(seed) = seed {
        family.skeleton.seed = seed.parse()?;
    }
    let request = pipeline::Request {
        schedule: pipeline::Schedule::Serial,
        ..pipeline::Request::mesh()
    };
    let built = pipeline::build(&family, request)?;
    if !built.skeleton.tree.diagnostics.complete() {
        return Err("incomplete tree".into());
    }
    std::hint::black_box(&built.outputs);
    Ok(())
}
