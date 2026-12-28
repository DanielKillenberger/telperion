//! Stills of a sawn face: a preset grown to an age, one limb or the stem sawn
//! through, and the face seen from each distance asked for.
//!
//! `cut_face <preset> <age> <stem|limb> <out-prefix> [--years-after N]
//!  [--height M] [--from M,M,...] [--off DEGREES] [--size WxH] [--seed N]
//!  [--rows <partial family json>] [--bare yes]
//!  [--tool chainsaw|handsaw|axe|break]`
use std::path::Path;

use telperion_core::{
    math::Vec3, mesh::GrowthSession, params, presets::Preset, surface::Curve, tree::CutTool, Solid,
};
use telperion_render::{render, write_png, Camera, Gpu, Renderer, SceneRow, View, STILL_FORMAT};

struct Arguments {
    preset: String,
    age: f64,
    limb: bool,
    out: String,
    after: f64,
    height: f64,
    from: Vec<f64>,
    off: f64,
    size: (u32, u32),
    seed: u32,
    rows: Option<String>,
    bare: bool,
    tool: CutTool,
}

fn number<T: std::str::FromStr>(text: &str) -> Result<T, String> {
    text.parse().map_err(|_| format!("not a number: {text}"))
}

fn parse() -> Result<Arguments, String> {
    let mut plain = Vec::new();
    let mut out = Arguments {
        preset: String::new(),
        age: 0.0,
        limb: false,
        out: String::new(),
        after: 0.0,
        height: 1.0,
        from: vec![0.2, 1.0, 5.0],
        off: 25.0,
        size: (1600, 1200),
        seed: 1,
        rows: None,
        bare: false,
        tool: CutTool::default(),
    };
    let mut words = std::env::args().skip(1);
    while let Some(word) = words.next() {
        if !word.starts_with("--") {
            plain.push(word);
            continue;
        }
        let value = words
            .next()
            .ok_or_else(|| format!("{word} needs a value"))?;
        match word.as_str() {
            "--years-after" => out.after = number(&value)?,
            "--height" => out.height = number(&value)?,
            "--off" => out.off = number(&value)?,
            "--seed" => out.seed = number(&value)?,
            "--rows" => out.rows = Some(value),
            "--tool" => {
                out.tool = match value.as_str() {
                    "chainsaw" => CutTool::CHAINSAW,
                    "handsaw" => CutTool::HANDSAW,
                    "axe" => CutTool::AXE,
                    "break" => CutTool::BREAK,
                    _ => return Err(format!("unknown tool {value}")),
                }
            }
            "--bare" => out.bare = value == "yes",
            "--from" => out.from = value.split(',').map(number).collect::<Result<_, _>>()?,
            "--size" => {
                let (w, h) = value.split_once('x').ok_or("--size is WxH")?;
                out.size = (number(w)?, number(h)?);
            }
            _ => return Err(format!("unknown flag {word}")),
        }
    }
    let [preset, age, part, prefix] = plain.try_into().map_err(|_| "four arguments needed")?;
    out.limb = match part.as_str() {
        "stem" => false,
        "limb" => true,
        _ => return Err("the part is stem or limb".into()),
    };
    (out.preset, out.age, out.out) = (preset, number(&age)?, prefix);
    Ok(out)
}

/// Everything above `height`.
fn stem_saw(height: f64) -> Solid {
    Solid::from_world([0.0; 3], 0.0, &[([0.0, height, 0.0], [0.0, -1.0, 0.0])])
}

/// A box round the thickest limb off the stem, a hand's length clear of it.
fn limb_saw(curve: &Curve) -> Result<Solid, String> {
    let points = |run: &telperion_core::surface::CurveRun| {
        &curve.points[run.first as usize..][..run.count as usize]
    };
    let limb = curve
        .runs
        .iter()
        .filter(|run| !run.trunk && !run.root && !run.aerial)
        .filter(|run| {
            let line = points(run);
            let length = line[line.len() - 1].along - line[0].along;
            (1.2..4.5).contains(&line[0].centre.y) && length > 1.0
        })
        .max_by(|a, b| a.largest_radius.total_cmp(&b.largest_radius))
        .ok_or("no limb within reach of the ground")?;
    let line = points(limb);
    let stem = curve.points.iter().zip(0u32..).filter(|(p, i)| {
        let on_stem = |run: &telperion_core::surface::CurveRun| {
            run.trunk && (run.first..run.first + run.count).contains(i)
        };
        (p.centre.y - line[0].centre.y).abs() < 0.5 && curve.runs.iter().any(on_stem)
    });
    let girth = stem.map(|(p, _)| p.radius).fold(0.0, f64::max);
    let start = line[0].along + girth + 0.25;
    let i = line
        .iter()
        .position(|p| p.along > start)
        .unwrap_or(1)
        .max(1);
    let (at, way) = (line[i].centre, direction(line, i));
    let side = Vec3::new(-way.z, 0.0, way.x).normalized();
    let up = side.cross(way);
    let wide = 1.5 * line[i].radius;
    let point = |v: Vec3| [v.x, v.y, v.z];
    let mut planes = vec![
        (point(at), point(way * -1.0)),
        (point(at + way * 0.3), point(way)),
    ];
    for axis in [side, up] {
        for sign in [-1.0, 1.0] {
            planes.push((point(at + axis * (sign * wide)), point(axis * sign)));
        }
    }
    Ok(Solid::from_world([0.0; 3], 0.0, &planes))
}

fn direction(line: &[telperion_core::surface::CurvePoint], i: usize) -> Vec3 {
    (line[i].centre - line[i - 1].centre).normalized()
}

fn run() -> Result<(), String> {
    let arguments = parse()?;
    let preset = Preset::from_id(&arguments.preset).ok_or("unknown tree")?;
    let mut family = preset.parameters();
    if let Some(path) = &arguments.rows {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let rows = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        family = params::overlay(&family, &rows).map_err(|e| format!("{e:?}"))?;
    }
    family.skeleton.seed = arguments.seed;
    family.age = arguments.age + arguments.after;
    let mut session = GrowthSession::begin(family.clone()).map_err(|e| e.to_string())?;
    session.grow_to(arguments.age).map_err(|e| e.to_string())?;
    let saw = if arguments.limb {
        let whole = session.drawn(arguments.age).map_err(|e| e.to_string())?;
        limb_saw(&whole.curve)?
    } else {
        stem_saw(arguments.height)
    };
    session
        .cut_with(&saw, &arguments.tool)
        .map_err(|e| e.to_string())?;
    session.grow_to(family.age).map_err(|e| e.to_string())?;
    let tree = session.drawn(family.age).map_err(|e| e.to_string())?;

    let curve = &tree.curve;
    let face = curve
        .faces
        .iter()
        .max_by(|a, b| {
            let (a, b) = (a.rings.last(), b.rings.last());
            a.partial_cmp(&b).expect("ring edges are finite")
        })
        .ok_or("the saw met no limb")?;
    let run = &curve.runs[face.at as usize];
    let line = &curve.points[run.first as usize..][..run.count as usize];
    let end = line.len() - 1;
    let (at, way) = (line[end].centre, direction(line, end));
    println!(
        "{} {} at {}: {} rings sawn, {} now, radius {:.4} m, heart {:.4} m, at {at:?}",
        arguments.preset,
        if arguments.limb { "limb" } else { "stem" },
        arguments.age,
        face.sawn,
        face.rings.len(),
        line[end].radius,
        face.heartwood,
    );

    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let mut renderer = Renderer::new(gpu, STILL_FORMAT);
    renderer.submit(&tree).map_err(|e| e.to_string())?;
    renderer.set_family(&family);
    // The sun stands to one side of the way a limb's face looks.
    let mut scene = SceneRow::default();
    if arguments.limb {
        let turned = way.x.atan2(way.z).to_degrees() + 40.0;
        scene.sun_azimuth = turned.rem_euclid(360.0);
    }
    renderer.set_scene(scene);
    renderer.set_figure(false);
    if arguments.bare {
        renderer.set_view(View::Bare);
    }
    let level = Vec3::new(0.62, 0.0, 0.78);
    let side = (level - way * level.dot(way)).normalized();
    let (sin, cos) = arguments.off.to_radians().sin_cos();
    for from in &arguments.from {
        let camera = Camera {
            position: at + (way * cos + side * sin) * *from,
            target: at,
            field_of_view: 38.0,
            near: (0.05 * *from).min(0.1), // the viewer's own from two metres on
            far: 400.0,
        };
        let (w, h) = arguments.size;
        let still = render(&mut renderer, &camera, w, h).map_err(|e| e.to_string())?;
        let path = format!("{}-{from}m.png", arguments.out);
        write_png(Path::new(&path), &still).map_err(|e| e.to_string())?;
        println!("{path}: {} triangles", still.stats.triangles);
    }
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("cut_face: {error}");
        std::process::exit(1);
    }
}
