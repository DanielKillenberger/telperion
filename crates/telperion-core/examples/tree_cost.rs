//! Builds one tree once and prints nothing: what `scripts/count_instructions.py`
//! counts. `tree_cost <preset> <seed> [rows.json]`; the rows are a partial wire
//! laid over the preset.
use telperion_core::{params, pipeline, presets::Preset};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().collect();
    let [_, preset, seed, rows @ ..] = &args[..] else {
        return Err("a preset and a seed are required".into());
    };
    let mut family = Preset::from_id(preset)
        .ok_or("unknown preset")?
        .parameters();
    if let Some(path) = rows.first() {
        let rows = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        family = params::overlay(&family, &rows).map_err(|e| format!("{e:?}"))?;
    }
    family.skeleton.seed = seed.parse()?;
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
