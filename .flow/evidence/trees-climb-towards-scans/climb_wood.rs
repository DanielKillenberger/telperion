//! The beech's `beech_wood.rs` with one thing more: a tree's line ends with
//! its metres of leafy twig, the leaves drawn on them and their area in m2, and
//! where that twig stands is written beside the wood, for the climb's limits.
//! Copy to `crates/telperion-core/examples/`.
//!
//!   climb_wood <preset> <rows.json> <seed> <age> --out <prefix>
use std::io::Write;
use telperion_core::{params, pipeline::executor, presets::Preset};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [preset, rows, seed, age, _, prefix] = &args[..] else {
        return Err("usage: climb_wood <preset> <rows.json> <seed> <age> --out <prefix>".into());
    };
    let base = Preset::from_id(preset).ok_or("unknown preset")?;
    let text = std::fs::read_to_string(rows).map_err(|e| e.to_string())?;
    let rows = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut family = params::overlay(&base.parameters(), &rows).map_err(|e| format!("{e:?}"))?;
    family.skeleton.seed = seed.parse().map_err(|_| "seed")?;
    family.age = age.parse().map_err(|_| "age")?;
    let grown = executor::grow(&family)
        .and_then(|grown| grown.expansion())
        .map_err(|e| e.to_string())?;
    let tree = grown.tree();
    let nodes = &tree.nodes;
    let ground = nodes[0].position.y;
    let file = std::fs::File::create(format!("{prefix}-{seed}-{age}.f32"));
    let mut file = std::io::BufWriter::new(file.map_err(|e| e.to_string())?);
    for n in nodes {
        let p = n.position;
        let parent = n.parent.map_or(-1., f64::from);
        for v in [parent, p.x, p.y - ground, p.z, n.start_radius, n.radius] {
            let bytes = (v as f32).to_le_bytes();
            file.write_all(&bytes).map_err(|e| e.to_string())?;
        }
    }
    let length = |i: usize| {
        let from = nodes[i].parent.map(|p| nodes[p as usize].position);
        from.map_or(0., |from| nodes[i].position.distance(from))
    };
    let twig: f64 = tree.bearing_edges().map(length).sum();
    let file = std::fs::File::create(format!("{prefix}-{seed}-{age}.twig"));
    let mut file = std::io::BufWriter::new(file.map_err(|e| e.to_string())?);
    for i in tree.bearing_edges() {
        let p = nodes[i].position;
        for v in [p.x, p.z, p.y - ground, length(i)] {
            let bytes = (v as f32).to_le_bytes();
            file.write_all(&bytes).map_err(|e| e.to_string())?;
        }
    }
    let leaves = grown.leaf_area().map_err(|e| e.to_string())?;
    let (placed, area) = leaves.map_or((0, 0.), |a| (a.placed, a.drawn));
    println!("{seed} {age} {twig:.1} {placed} {area:.2}");
    Ok(())
}
