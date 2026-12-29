//! A grown tree's wood as `yardstick.py` reads it: one line a node, its
//! parent, its place in metres with y up, and its radius at both ends.
//! Copy to `crates/telperion-core/examples/`.
//!
//!   beech_wood <preset> <rows.json> <seed> <age>... --out <prefix>
//!   beech_wood ... --heights     prints height and trunk only
use std::io::Write;
use telperion_core::{
    params,
    pipeline::{build, Request},
    presets::Preset,
};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [preset, rows, seed, rest @ ..] = &args[..] else {
        return Err("usage: beech_wood <preset> <rows.json> <seed> <age>... --out <prefix>".into());
    };
    let out = rest.iter().position(|a| a == "--out");
    let ages = rest.iter().take_while(|a| !a.starts_with("--"));
    let base = Preset::from_id(preset).ok_or("unknown preset")?;
    let text = std::fs::read_to_string(rows).map_err(|e| e.to_string())?;
    let rows = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut family = params::overlay(&base.parameters(), &rows).map_err(|e| format!("{e:?}"))?;
    family.skeleton.seed = seed.parse().map_err(|_| "seed")?;
    for age in ages {
        family.age = age.parse().map_err(|_| "age")?;
        let built = build(&family, Request::default()).map_err(|e| e.to_string())?;
        let nodes = &built.skeleton.tree.nodes;
        let ground = nodes[0].position.y;
        let top = nodes.iter().map(|n| n.position.y - ground).fold(0., f64::max);
        let breast = nodes.iter().skip(1).filter(|n| {
            let foot = nodes[n.parent.unwrap_or(0) as usize].position.y - ground;
            foot <= 1.3 && n.position.y - ground > 1.3
        });
        let girth = breast.map(|n| 2. * n.start_radius).fold(0., f64::max);
        println!("{seed} {age} {top:.2} {girth:.3} {}", nodes.len());
        let Some(prefix) = out.and_then(|i| rest.get(i + 1)) else {
            continue;
        };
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
    }
    Ok(())
}
