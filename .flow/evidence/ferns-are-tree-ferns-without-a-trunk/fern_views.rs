//! A grown fern as `yardstick.py` reads it: every frond's stalk and every
//! leaflet as lines, and four pictures at the target scan's own cameras and
//! sun. `FERN_FOV` takes another field of view than the target's 35 degrees,
//! and `FERN_LIFT` metres stands every camera higher and looks higher by as
//! much, `FERN_FAR` times as far away: a tree fern's crown.
//! Copy to `crates/telperion-render/examples/`.
//!
//!   fern_views <family.json> <seed> <out-prefix>
use telperion_core::{
    math::Vec3,
    mesh, params,
    pipeline::{build, Request},
    presets::Preset,
};
use telperion_render::{render, write_png, Camera, Gpu, Renderer, SceneRow, STILL_FORMAT};

const VIEWS: [(&str, [f64; 3], [f64; 3]); 4] = [
    ("side", [0., 0.45, 1.9], [0., 0.15, 0.]),
    ("three", [0.9, 0.9, 1.2], [0., 0.12, 0.]),
    ("top", [0., 2., 0.01], [0., 0., 0.]),
    ("near", [0.3, 0.5, 0.55], [0., 0.15, 0.05]),
];
/// The scan page's sun and floor.
const SCENE: &str = r#"{"sunAzimuth":53.1,"sunElevation":50.2,"sunRed":2.6,"sunGreen":2.3,"sunBlue":1.9,
"skyZenithRed":0.42,"skyZenithGreen":0.47,"skyZenithBlue":0.55,"skyHorizonRed":0.40,"skyHorizonGreen":0.45,"skyHorizonBlue":0.50,"skyGlow":0,
"groundRed":0.147,"groundGreen":0.168,"groundBlue":0.091,"groundDryRed":0.147,"groundDryGreen":0.168,"groundDryBlue":0.091,"groundVariation":0}"#;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, seed, out] = &args[..] else {
        return Err("usage: fern_views <family.json> <seed> <out-prefix>".into());
    };
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let rows = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let mut family = params::overlay(&Preset::DatePalm.parameters(), &rows)
        .map_err(|e| format!("{e:?}"))?;
    family.skeleton.seed = seed.parse().map_err(|_| "seed")?;
    let mesh = mesh::drawn(&family).map_err(|e| e.to_string())?;
    let request = Request { structure: true, ..Request::mesh() };
    let tree = build(&family, request).map_err(|e| e.to_string())?.skeleton.tree;
    // A run a branch: a frond's axis is one, and so is each stem.
    let mut runs: Vec<(u32, bool, Vec<String>)> = Vec::new();
    for n in &tree.nodes {
        let (p, r) = (n.position, n.radius);
        let point = format!("[{},{},{},{}]", p.x, p.y, p.z, r);
        match runs.last_mut().filter(|(of, ..)| *of == n.branch) {
            Some((.., run)) => run.push(point),
            None => runs.push((n.branch, n.stem, vec![point])),
        }
    }
    let kept = |stem: bool| -> String {
        let of = runs.iter().filter(|r| r.1 == stem);
        of.map(|r| format!("[{}]", r.2.join(","))).collect::<Vec<_>>().join(",")
    };
    let leaves: Vec<_> = (0..mesh.foliage.instances.len())
        .map(|i| mesh.foliage.instances.matrix(i))
        .map(|m| format!("{:?}", [m[12], m[13], m[14], m[4], m[5], m[6], m[8], m[9], m[10]]))
        .collect();
    let text = format!(
        "{{\"leaflets\":{},\"stems\":[{}],\"fronds\":[{}],\"leaves\":[{}]}}",
        family.canopy.leaflet_count, kept(true), kept(false), leaves.join(",")
    );
    std::fs::write(format!("{out}.json"), text).map_err(|e| e.to_string())?;
    if std::env::var("FERN_ONLY").is_ok() {
        return Ok(());
    }
    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&mesh).map_err(|e| e.to_string())?;
    renderer.set_family(&family);
    renderer.set_scene(SceneRow::parse(SCENE).map_err(|e| e.to_string())?);
    renderer.set_figure(false);
    let given = |name: &str, or: f64| -> f64 {
        std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or)
    };
    let (lift, far) = (given("FERN_LIFT", 0.), given("FERN_FAR", 1.));
    let at = |p: [f64; 3]| Vec3::new(p[0] * far, p[1] * far + lift, p[2] * far);
    for (name, position, target) in VIEWS {
        let camera = Camera {
            position: at(position),
            target: at(target),
            field_of_view: given("FERN_FOV", 35.),
            near: 0.01,
            far: 100.,
        };
        let still = render(&mut renderer, &camera, 1200, 850).map_err(|e| e.to_string())?;
        write_png(std::path::Path::new(&format!("{out}-{name}.png")), &still)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}
