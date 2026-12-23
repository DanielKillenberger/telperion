//! TRIAL ONLY: writes each model's leaves, coarser groups, element steps and
//! wood steps as `<name>.json` and `<name>.bin` for the three.js trial page.
use std::io::Write;
use telperion_core::{foliage::{Element, Instances}, mesh, presets::Preset};
type R<T> = Result<T, Box<dyn std::error::Error>>;
#[derive(Default)]
struct Bin(Vec<u8>);
impl Bin {
    fn put<T: bytemuck::Pod>(&mut self, v: &[T]) -> serde_json::Value {
        while self.0.len() % 4 != 0 { self.0.push(0) }
        let at = self.0.len();
        self.0.extend_from_slice(bytemuck::cast_slice(v));
        serde_json::json!([at, v.len()])
    }
}
fn foliage(b: &mut Bin, i: &Instances, e: &Element) -> serde_json::Value {
    let p: Vec<f32> = e.positions.iter().flat_map(|p| [p.x as f32, p.y as f32, p.z as f32]).collect();
    let steps: Vec<_> = e.levels.iter().map(|l| {
        let ix = &e.level_indices[l.indices.start as usize..l.indices.end as usize];
        println!("    step {:>6} tris deviation {:.5}", ix.len() / 3, l.deviation);
        serde_json::json!({"deviation": l.deviation, "indices": b.put(ix)})
    }).collect();
    let groups: Vec<_> = telperion_render::trial_levels(i, e, 6).iter().map(|(w, r)| {
        println!("    group {:>7} mean radius {r:.3}", w.len());
        let flat: Vec<u32> = w.iter().flat_map(|x| x.iter().copied()).collect();
        serde_json::json!({"radius": r, "words": b.put(&flat)})
    }).collect();
    let r = i.reference;
    serde_json::json!({"positions": b.put(&p), "steps": steps, "groups": groups,
        "min": [r.min.x, r.min.y, r.min.z], "extent": [r.extent.x, r.extent.y, r.extent.z]})
}
fn main() -> R<()> {
    let out = std::env::args().nth(1).ok_or("out dir")?;
    use Preset::*;
    let models = [("spruce", NorwaySpruce, None, 0), ("spruce-b", NorwaySpruce, Some(28.), 1), ("spruce-sapling", NorwaySpruce, Some(9.), 2),
        ("pine", ScotsPine, None, 0), ("pine-b", ScotsPine, Some(25.), 1), ("pine-sapling", ScotsPine, Some(9.), 2),
        ("seedling", NorwaySpruce, Some(4.), 3), ("birch", SilverBirch, None, 0), ("oak", OregonWhiteOak, None, 0), ("cherry", YoshinoCherry, None, 0)];
    let only = std::env::args().nth(2);
    for (name, preset, age, more) in models {
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == name)) { continue }
        let mut f = preset.parameters();
        if let Some(a) = age { f.age = a }
        f.skeleton.seed += more;
        let m = mesh::build(&f)?;
        println!("{name}");
        let mut b = Bin::default();
        let leaves = foliage(&mut b, &m.foliage.instances, &m.foliage.element);
        let organ = m.organ.as_ref().filter(|o| !o.instances.leaves.is_empty()).map(|o| { println!("  flowers"); foliage(&mut b, &o.instances, &o.element) });
        let wood: Vec<_> = [(0., 0.0015), (0.004, 0.004), (0.01, 0.01), (0.02, 0.025), (0.04, 0.05), (0.085, 0.11), (0., 0.004), (0., 0.01), (0., 0.03), (0.002, 0.03), (0.004, 0.05)].iter().filter_map(|&(r, e)| {
            let w = m.curve.coarse_prefix(r, e).ok()?.mesh;
            println!("    wood r>={r} e={e}: {} tris {} verts", w.indices.len() / 3, w.radii.len());
            Some(serde_json::json!({"minRadius": r, "error": e, "positions": b.put(&w.positions), "normals": b.put(&w.normals), "indices": b.put(&w.indices)}))
        }).collect();
        println!("    wood full: {:?} tris", m.wood_triangles());
        let c = &f.material;
        let meta = serde_json::json!({"name": name, "leaves": leaves, "organ": organ, "wood": wood,
            "bark": [c.bark_red, c.bark_green, c.bark_blue], "leaf": [c.leaf_front_red, c.leaf_front_green, c.leaf_front_blue]});
        std::fs::write(format!("{out}/{name}.json"), meta.to_string())?;
        std::fs::File::create(format!("{out}/{name}.bin"))?.write_all(&b.0)?;
    }
    Ok(())
}
