//! The grown radius of the main trunk by height, before the surface widens the foot.
//!   trunk_taper FAMILY.json SEED [ROW=VALUE ...]    e.g. /traits/wood/workingStressMpa=6
//! One JSON line: the first limb's height, and height and radius at every tenth of the bole below it.
use serde_json::{json, Value};
use telperion_core::{params, pipeline, pipeline::Request, presets::Preset};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut rows: Value = serde_json::from_str(&std::fs::read_to_string(&args[0])?)?;
    for set in &args[2..] {
        let (path, value) = set.split_once('=').ok_or("ROW=VALUE")?;
        *rows.pointer_mut(path).ok_or("no such row")? = json!(value.parse::<f64>()?);
    }
    let base = Preset::from_id("oregon-white-oak").ok_or("preset")?.parameters();
    let mut family = params::overlay(&base, &rows).map_err(|e| format!("{e:?}"))?;
    family.skeleton.seed = args[1].parse()?;
    let built = pipeline::build(&family, Request::mesh()).map_err(|e| format!("{e:?}"))?;
    let tree = built.skeleton.tree;
    let skin = built.outputs.wood.ok_or("no wood")?.flattened().positions;
    let nodes = &tree.nodes[..tree.crossover];
    let height = nodes.iter().map(|n| n.position.y).fold(0.0, f64::max);

    // The trunk: from the root always on through the thickest child.
    let mut children = vec![Vec::new(); nodes.len()];
    for (i, n) in nodes.iter().enumerate() {
        if let Some(p) = n.parent {
            children[p as usize].push(i);
        }
    }
    let (mut at, mut trunk, mut limb) = (0, Vec::new(), None);
    loop {
        let mut next = children[at].clone();
        next.sort_by(|a, b| nodes[*b].radius.total_cmp(&nodes[*a].radius));
        let Some(&first) = next.first() else { break };
        // A limb: at least a fifth as thick as the trunk it leaves.
        if at != 0 && limb.is_none() {
            if let Some(&side) = next.get(1) {
                if nodes[side].start_radius.max(nodes[side].radius) >= 0.2 * nodes[at].radius {
                    limb = Some(nodes[at].position.y);
                }
            }
        }
        trunk.push((nodes[first].position.y, nodes[first].radius, first));
        at = first;
    }
    let bole = limb.unwrap_or(height);
    let radius = |y: f64| {
        let k = trunk.partition_point(|t| t.0 < y).min(trunk.len() - 1);
        trunk[k].1
    };
    let profile: Vec<_> = (0..=10)
        .map(|k| 0.05 + (bole - 0.1).max(0.0) * f64::from(k) / 10.0)
        .map(|y| [(y * 100.0).round() / 100.0, (radius(y) * 1000.0).round() / 1000.0])
        .collect();
    // What is drawn there: the median distance of the skin from the trunk's own axis.
    let drawn: Vec<_> = profile
        .iter()
        .map(|[y, r]| {
            let k = trunk.partition_point(|t| t.0 < *y).min(trunk.len() - 1);
            let axis = nodes[trunk[k].2].position;
            let mut d: Vec<f64> = skin
                .chunks_exact(3)
                .filter(|p| (f64::from(p[1]) - y).abs() < 0.12)
                .map(|p| (f64::from(p[0]) - axis.x).hypot(f64::from(p[2]) - axis.z))
                .filter(|d| *d < 4.0 * r && *d > 0.5 * r)
                .collect();
            d.sort_by(f64::total_cmp);
            d.get(d.len() / 2).map(|d| (d * 1000.0).round() / 1000.0)
        })
        .collect();
    println!("{}", json!({"family": args[0], "seed": args[1], "set": args[2..], "height_m": height, "first_limb_m": limb,
        "foot_over_limb": radius(0.05) / radius(bole - 0.05), "profile": profile, "drawn": drawn}));
    Ok(())
}
