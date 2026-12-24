//! Temporary: triangles and largest leaf gap of the wood cut to an error.
use std::collections::HashMap;
use telperion_core::{math::Vec3, pipeline::{self, Request}, presets::Preset};
fn sub(a: Vec3, b: Vec3) -> Vec3 { Vec3::new(a.x - b.x, a.y - b.y, a.z - b.z) }
fn dot(a: Vec3, b: Vec3) -> f64 { a.x * b.x + a.y * b.y + a.z * b.z }
fn at(a: Vec3, d: Vec3, t: f64) -> Vec3 { Vec3::new(a.x + d.x * t, a.y + d.y * t, a.z + d.z * t) }
fn seg(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let d = sub(b, a);
    let q = at(a, d, (dot(sub(p, a), d) / dot(d, d).max(1e-18)).clamp(0., 1.));
    dot(sub(p, q), sub(p, q)).sqrt()
}
const CELL: f64 = 0.05;
fn key(p: Vec3) -> (i32, i32, i32) { ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32, (p.z / CELL).floor() as i32) }
fn main() {
    let ages = [(Preset::OregonWhiteOak, 30.), (Preset::SilverBirch, 25.), (Preset::ScotsPine, 40.), (Preset::NorwaySpruce, 40.), (Preset::YoshinoCherry, 25.), (Preset::JapaneseMaple, 25.), (Preset::EuropeanBeech, 40.), (Preset::WeepingWillow, 25.), (Preset::DatePalm, 25.)];
    for (preset, age) in ages {
        let mut f = preset.parameters();
        f.age = age;
        let o = pipeline::build(&f, Request { curve: true, wood: true, leaves: true, ..Request::default() }).unwrap().outputs;
        let (curve, wood, leaves) = (o.curve.unwrap(), o.wood.unwrap(), o.leaves.unwrap().instances);
        let step = (leaves.len() / 4000).max(1);
        let feet: Vec<Vec3> = (0..leaves.len()).step_by(step).map(|i| leaves.position(i)).collect();
        println!("{preset:?} {age}: {} leaves, fine {} tris, {} runs", leaves.len(), wood.triangles(), curve.runs.len());
        for (min, e) in [(0., 0.002), (0., 0.005), (0., 0.01), (0., 0.02), (0., 0.04), (0., 0.08), (0.001, 0.02), (0.002, 0.02), (0.01, 0.02), (0.026, 0.04)] {
            let w = curve.coarse_prefix(min, e).unwrap().mesh;
            let v = |i: u32| { let i = i as usize * 3; Vec3::new(w.positions[i] as f64, w.positions[i + 1] as f64, w.positions[i + 2] as f64) };
            let mut cells: HashMap<(i32, i32, i32), Vec<(Vec3, Vec3)>> = HashMap::new();
            for t in w.indices.chunks_exact(3) {
                for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    let (a, b) = (v(a), v(b));
                    let d = sub(b, a);
                    let n = (dot(d, d).sqrt() / CELL * 2.).ceil().max(1.) as i32;
                    let mut last = None;
                    for k in 0..=n { let c = key(at(a, d, k as f64 / n as f64)); if last != Some(c) { cells.entry(c).or_default().push((a, b)); last = Some(c); } }
                }
            }
            let mut gaps: Vec<f64> = feet.iter().map(|&p| {
                let c = key(p);
                let mut best = 9.0f64;
                for r in 0..20i32 {
                    for x in -r..=r { for y in -r..=r { for z in -r..=r {
                        if x.abs().max(y.abs()).max(z.abs()) != r { continue; }
                        if let Some(l) = cells.get(&(c.0 + x, c.1 + y, c.2 + z)) { for (a, b) in l { best = best.min(seg(p, *a, *b)); } }
                    }}}
                    if best <= r as f64 * CELL { break; }
                }
                best
            }).collect();
            gaps.sort_by(f64::total_cmp);
            println!("  min {min:<5} e {e:<5}: {:>8} tris {:>8} verts  gap mm med {:.1} p99 {:.1} max {:.1}", w.indices.len() / 3, w.radii.len(), gaps[gaps.len() / 2] * 1e3, gaps[gaps.len() * 99 / 100] * 1e3, gaps[gaps.len() - 1] * 1e3);
        }
    }
}
