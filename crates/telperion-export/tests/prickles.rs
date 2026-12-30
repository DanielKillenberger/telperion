//! The prickles on the bark in the file: all of them, on the joint of the wood
//! they stand on, from the bark's colour to cork, and none among the flowers.
mod glb;
use glb::{parse, Glb};
use telperion_core::{
    mesh::Thorns,
    presets::{Family, Preset},
};
use telperion_export::{ExportOptions, Prepared};

fn prickly(per_square_metre: f64) -> Family {
    let mut family = Preset::YoshinoCherry.parameters();
    family.age = 8.0;
    family.traits.form.prickle_density = per_square_metre;
    family.traits.form.prickle_life = 40.0;
    family
}

fn exported(family: &Family, skin: bool) -> (Glb, u64) {
    let options = ExportOptions {
        skin,
        colliders: false,
        ..ExportOptions::default()
    };
    let prepared = Prepared::prepare(family, options).unwrap();
    let (summary, bytes) = (prepared.summary(), prepared.to_glb().unwrap());
    let off = summary.estimated_bytes.abs_diff(bytes.len() as u64);
    assert!(off < bytes.len() as u64 / 50, "{off} bytes off");
    (parse(&bytes), summary.foliage_instances)
}

/// How many placements the nodes named `name` draw, and whether every one
/// hangs on a joint of the skin.
fn placed(g: &Glb, name: &str) -> (usize, bool) {
    let parents = g.parents();
    let joints = g
        .array("skins")
        .iter()
        .flat_map(|s| s["joints"].as_array().unwrap());
    let joints: Vec<_> = joints.map(|j| j.as_u64().unwrap() as usize).collect();
    let mut on = Vec::new();
    let mut count = 0;
    for (i, node) in g.array("nodes").iter().enumerate() {
        let scale = node.pointer("/extensions/EXT_mesh_gpu_instancing/attributes/SCALE");
        if let Some(scale) = scale.filter(|_| node["name"] == name) {
            count += g.count(scale.as_u64().unwrap() as usize);
            on.push(parents[i].is_some_and(|p| joints.contains(&p)));
        }
    }
    (count, on.iter().all(|&on| on))
}

#[test]
fn a_file_holds_every_prickle_on_the_wood_that_bears_it() {
    let (bare, smooth) = exported(&prickly(0.0), true);
    assert_eq!(placed(&bare, "prickle.prickle").0, 0);
    for skin in [false, true] {
        let (g, all) = exported(&prickly(200.0), skin);
        let (prickles, on_joints) = placed(&g, "prickle.prickle");
        assert!(prickles > 20, "{prickles} prickles");
        assert_eq!(all, smooth + prickles as u64);
        assert_eq!(on_joints, skin);
        assert_eq!(
            placed(&g, "flower.bloom").0,
            placed(&bare, "flower.bloom").0
        );
    }
}

#[test]
fn a_prickle_runs_from_the_barks_colour_to_cork() {
    let family = prickly(200.0);
    let (g, _) = exported(&family, false);
    let named = |m: &&serde_json::Value| m["name"] == "prickle.prickle";
    let mesh = g.array("meshes").iter().find(named).unwrap();
    let colour = &mesh["primitives"][0]["attributes"]["COLOR_0"];
    let colours = g.floats(colour.as_u64().unwrap() as usize);
    let m = &family.material;
    let bark = [m.bark_red, m.bark_green, m.bark_blue].map(|c| c as f32);
    let has = |wanted: [f32; 3]| colours.chunks_exact(3).any(|c| c == wanted);
    assert!(has(bark) && has(Thorns::CORK));
}

/// Each is narrowed across its limb, as the drawn one is, and nowhere else.
#[test]
fn a_prickle_is_as_narrow_as_its_wood_asks() {
    let mut family = prickly(200.0);
    family.traits.form.prickle_early = 1.0;
    let (g, _) = exported(&family, false);
    let mut shares = Vec::new();
    for node in g.array("nodes") {
        let scale = node.pointer("/extensions/EXT_mesh_gpu_instancing/attributes/SCALE");
        let Some(scale) = scale.filter(|_| node["name"] == "prickle.prickle") else {
            continue;
        };
        for s in g.floats(scale.as_u64().unwrap() as usize).chunks_exact(3) {
            assert!((s[1] - s[2]).abs() < 1e-6 * s[1]);
            shares.push(s[0] / s[1]);
        }
    }
    let mesh = telperion_core::mesh::drawn(&family).unwrap();
    let mut widths: Vec<f32> = mesh.thorns.unwrap().widths().collect();
    assert!(widths.len() > 20 && shares.len() == widths.len());
    widths.sort_by(f32::total_cmp);
    shares.sort_by(f32::total_cmp);
    let near = |(a, b): (&f32, &f32)| (a - b).abs() < 1e-3;
    assert!(widths.iter().zip(&shares).all(near));
    assert!(widths[0] < 0.4, "{}", widths[0]);
}
