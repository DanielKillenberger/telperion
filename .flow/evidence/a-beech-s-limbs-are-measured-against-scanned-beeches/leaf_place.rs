//! Throwaway: every drawn leaf and the leaf carried: rows.json seed age out preset
use std::io::Write;
use telperion_core::{mesh, params, pipeline::{build, executor, Request}, presets};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let base = presets::by_identity(&a[4]).unwrap();
    let rows = serde_json::from_str(&std::fs::read_to_string(&a[0]).unwrap()).unwrap();
    let mut f = params::overlay(&base, &rows).unwrap();
    f.skeleton.seed = a[1].parse().unwrap();
    f.age = a[2].parse().unwrap();
    let grown = executor::grow(&f).unwrap().expansion().unwrap();
    let area = grown.leaf_area().unwrap().unwrap();
    let m = mesh::drawn(&f).unwrap();
    let i = &m.foliage.instances;
    let mut out = std::io::BufWriter::new(std::fs::File::create(&a[3]).unwrap());
    for k in 0..i.len() {
        let t = i.matrix(k);
        let s = t[0] * t[0] + t[1] * t[1] + t[2] * t[2];
        for v in [t[12], t[13], t[14], s] {
            out.write_all(&v.to_le_bytes()).unwrap();
        }
    }
    if let Some(path) = a.get(5) {
        let built = build(&f, Request::default()).unwrap();
        let mut w = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
        let ground = built.skeleton.tree.nodes[0].position.y;
        for n in &built.skeleton.tree.nodes {
            let p = n.position;
            for v in [n.parent.map_or(-1., f64::from), p.x, p.y - ground, p.z, n.start_radius, n.radius] {
                w.write_all(&(v as f32).to_le_bytes()).unwrap();
            }
        }
    }
    println!("drawn {} carried {} placed {}", area.drawn, area.carried, i.len());
}
