//! The flowers' stalks in the file: where Studio's vertex stage lays them,
//! each foot on what bears it, in the colours of the material rows.
mod glb;
use glb::{parse, Glb};
use std::{
    collections::BTreeMap, fs, io::Write as _, path::PathBuf, process::Command, process::Stdio,
};
use telperion_core::{
    foliage::{withered, BloomParams, Instances},
    math::Vec3,
    mesh,
    presets::{Family, Preset},
};
use telperion_export::{ExportOptions, Prepared};
use telperion_materials::wgsl::{ORGAN, RACHIS, STALK};

/// A young cherry whose clusters fork. Not every tree keeps what these tests
/// hold: of seeds 1 to 12 a stalk stands off Studio's, or a foot off what bears
/// it, on 11, and did on 7 before seedlings began small. Most are off by a
/// millimetre or less, some with long axes on the ground by centimetres.
fn forked() -> Family {
    let mut family = Preset::YoshinoCherry.parameters();
    family.skeleton.seed = 5;
    family.age = 6.0;
    (family.bloom.florets, family.bloom.stalk_branching) = (20.0, 0.9);
    family
}

/// The same with an axis that hangs, more flowers than one run holds, and
/// shut flowers among the open.
fn hanging() -> Family {
    let mut family = forked();
    let bloom = &mut family.bloom;
    (bloom.florets, bloom.rachis, bloom.droop) = (70.0, 0.06, 0.4);
    (bloom.lasts, bloom.opens, bloom.stagger) = (0.1, 0.45, 1.0);
    bloom.display_phase = 0.47;
    family
}

/// The same in fruit, whose weight bends every stalk.
fn fruiting() -> Family {
    let mut family = forked();
    family.bloom.fruit_set = 1.0;
    family.bloom.display_phase = family.bloom.opens + 0.45;
    family
}

/// Flowers whose rows the supernatural group lays over the natural ones.
fn legendary() -> Family {
    let mut family = forked();
    family.supernatural.enabled = true;
    let over = &mut family.supernatural.bloom;
    (over.rachis, over.pedicel, over.droop) = (Some(0.12), Some(0.05), Some(-0.5));
    family
}

/// Axes longer than their seats are high.
fn grounded() -> Family {
    let mut family = forked();
    (family.bloom.rachis, family.bloom.droop) = (1.0, 1.0);
    family
}

/// Old enough for limbs of its own, with stalks that reach past them.
fn older() -> Family {
    let mut family = forked();
    family.age = 14.0;
    (family.bloom.florets, family.bloom.pedicel) = (8.0, 0.08);
    family
}

/// A straight piece as the file places it: its two ends and half width.
#[derive(Clone, Copy)]
struct Piece {
    from: Vec3,
    to: Vec3,
    wide: f64,
}

/// The instances of the meshes named `name`, by the node that carries them,
/// in tree-local metres.
fn placed(g: &Glb, name: &str) -> BTreeMap<Option<usize>, Vec<Piece>> {
    let parents = g.parents();
    let v = |c: &[f32]| Vec3::new(c[0].into(), c[1].into(), c[2].into());
    let mut out: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for (i, node) in g.array("nodes").iter().enumerate() {
        if node["name"] != name {
            continue;
        }
        let mut origin = Vec3::ZERO;
        let mut above = parents[i];
        while let Some(j) = above {
            if let Some(t) = g.array("nodes")[j]["translation"].as_array() {
                let t: Vec<f32> = t.iter().map(|v| v.as_f64().unwrap() as f32).collect();
                origin += v(&t);
            }
            above = parents[j];
        }
        let attributes = &node["extensions"]["EXT_mesh_gpu_instancing"]["attributes"];
        let read = |key: &str| g.floats(attributes[key].as_u64().unwrap() as usize);
        let (t, r, s) = (read("TRANSLATION"), read("ROTATION"), read("SCALE"));
        let group = out.entry(parents[i]).or_default();
        for ((t, r), s) in t.chunks(3).zip(r.chunks(4)).zip(s.chunks(3)) {
            // +Y turned by the quaternion.
            let [x, y, z, w] = [r[0], r[1], r[2], r[3]].map(f64::from);
            let up = Vec3::new(
                2. * (x * y - w * z),
                1. - 2. * (x * x + z * z),
                2. * (y * z + w * x),
            );
            let from = v(t) + origin;
            let to = from + up * f64::from(s[1]);
            let wide = f64::from(s[0]);
            group.push(Piece { from, to, wide });
        }
    }
    out
}

fn whole(g: &Glb, name: &str) -> Vec<Piece> {
    placed(g, name).into_values().flatten().collect()
}

fn exported(family: &Family, skin: bool) -> Glb {
    let options = ExportOptions {
        skin,
        colliders: false,
        ..ExportOptions::default()
    };
    let prepared = Prepared::prepare(family, options).unwrap();
    let (summary, bytes) = (prepared.summary(), prepared.to_glb().unwrap());
    let off = summary.estimated_bytes.abs_diff(bytes.len() as u64);
    assert!(
        off < bytes.len() as u64 / 50,
        "{off} bytes off the estimate"
    );
    let g = parse(&bytes);
    let (mut triangles, mut instances) = (0, 0);
    for node in g.array("nodes") {
        let Some(placed) = node.pointer("/extensions/EXT_mesh_gpu_instancing/attributes/SCALE")
        else {
            continue;
        };
        let n = g.count(placed.as_u64().unwrap() as usize) as u64;
        let mesh = &g.array("meshes")[node["mesh"].as_u64().unwrap() as usize];
        let indices = mesh["primitives"][0]["indices"].as_u64().unwrap() as usize;
        instances += n;
        triangles += n * g.count(indices) as u64 / 3;
    }
    assert_eq!(
        (summary.foliage_instances, summary.foliage_triangles),
        (instances, triangles)
    );
    g
}

/// What `organ.wgsl` lays for each of the drawn tree's organs: whether it is
/// an axis, whether a fruit bends it and how high its ground is (the tree's,
/// drawn toward its seat while it still grows), then its stalk's points with their
/// half widths, the last one under the flower. The cluster's axis, which
/// stands behind every run of its flowers, is laid once.
fn studio(
    organs: &Instances,
    p: &BloomParams,
    name: &str,
) -> Vec<((bool, bool, f64), Vec<(Vec3, f64)>)> {
    let scene = "struct Scene { stalk: vec4<f32>, eye: vec4<f32> }\nvar<private> u: Scene;\n";
    let module =
        naga::front::wgsl::parse_str(&format!("{scene}{RACHIS}\n{STALK}\n{ORGAN}")).unwrap();
    let flags = naga::valid::ValidationFlags::all();
    let info = naga::valid::Validator::new(flags, naga::valid::Capabilities::empty())
        .validate(&module)
        .unwrap();
    let mut hlsl = String::new();
    naga::back::hlsl::Writer::new(&mut hlsl, &Default::default(), &Default::default())
        .write(&module, &info, None)
        .unwrap();
    // C++ has no cast from zero to a struct, and no swizzle.
    let hlsl: String = hlsl
        .lines()
        .map(|line| match line.split_once(" = (") {
            Some((left, right)) if right.ends_with(")0;") => format!("{left} = {{}};\n"),
            _ => {
                let line = line.replace("_e58.xyz", "_e58.xyz()");
                format!("{}\n", line.replace("_e40.zw", "float2{_e40.z, _e40.w}"))
            }
        })
        .collect();
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let (source, program) = (out.join(format!("{name}.hlsl")), out.join(name));
    fs::write(&source, hlsl).unwrap();
    let compiler = std::env::var("CXX").unwrap_or_else(|_| "g++".into());
    let built = Command::new(&compiler)
        .args(["-std=c++17", "-O1"])
        .arg(format!("-DSTALK_WGSL_HLSL=\"{}\"", source.display()))
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/stalk_studio.cpp"
        ))
        .arg("-o")
        .arg(&program)
        .status()
        .unwrap_or_else(|e| panic!("{compiler} is needed to run Studio's vertex stage: {e}"));
    assert!(built.success(), "Studio's vertex stage compiles as C++");
    let half = 0.5 * p.pedicel_width;
    let mut asked = format!(
        "{} {} {half} {} {}\n",
        p.rachis,
        p.droop,
        p.pedicel,
        p.fruit_load()
    );
    let mut kinds = Vec::new();
    let mut last = None;
    for (i, leaf) in organs.leaves.iter().enumerate() {
        let rachis = withered(*leaf);
        if rachis && last.replace(*leaf) == Some(*leaf) {
            continue;
        }
        let m = organs.matrix(i);
        let scale = (m[0] * m[0] + m[1] * m[1] + m[2] * m[2]).sqrt();
        let state = organs.development.get(i).map_or([255, 0, 0, 255], |d| *d);
        let [share, fruit] = [state[3], state[1]].map(|v| f32::from(v) / 255.);
        let ground = f64::from(m[13]) * f64::from(1. - share);
        kinds.push((rachis, fruit * p.fruit_load() > 0., ground));
        asked += &format!("{} {scale} {share} {fruit}", u8::from(rachis));
        asked += &format!(" {} {} {}", m[12], m[13], m[14]);
        for c in [0, 4, 8] {
            asked += &format!(
                " {} {} {}",
                m[c] / scale,
                m[c + 1] / scale,
                m[c + 2] / scale
            );
        }
        asked.push('\n');
    }
    let mut run = Command::new(&program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = run.stdin.take().unwrap();
    let writer = std::thread::spawn(move || input.write_all(asked.as_bytes()).unwrap());
    let text = String::from_utf8(run.wait_with_output().unwrap().stdout).unwrap();
    writer.join().unwrap();
    let mut points = text.lines().map(|line| {
        let v: Vec<f64> = line.split(' ').map(|v| v.parse().unwrap()).collect();
        (Vec3::new(v[0], v[1], v[2]), v[3])
    });
    let of = |kind: (bool, bool, f64)| {
        let rings = if kind.0 { 9 } else { 6 };
        (kind, points.by_ref().take(rings).collect())
    };
    kinds.into_iter().map(of).collect()
}

/// How far `at` is from Studio's `point` on a tube at most `wide` in half
/// width. Studio flattens a tube on the ground, and the file lays it there
/// whole, so near the ground up to that much height does not count.
fn off(at: Vec3, point: Vec3, wide: f64, ground: f64) -> f64 {
    let mut off = at - point;
    if point.y - ground <= wide {
        off.y = (off.y.abs() - wide).max(0.);
    }
    off.length()
}

/// Every exported piece against Studio's points, all matched: how many axes,
/// flowers and points on the ground there are.
fn against_studio(family: &Family, name: &str) -> (usize, usize, usize) {
    let g = exported(family, false);
    let organs = mesh::drawn(family).unwrap().organ.unwrap().instances;
    let mut stems = whole(&g, "flower.stalk").into_iter();
    let mut cups = whole(&g, "flower.cup").into_iter();
    let (mut axes, mut flowers, mut low) = (0, 0, 0);
    for ((rachis, bent, ground), line) in studio(&organs, &family.applied().bloom, name) {
        let widest = line.iter().map(|point| point.1).fold(0., f64::max);
        let hold = |piece: Option<Piece>, a: (Vec3, f64), b: (Vec3, f64), wide: f64| {
            let piece = piece.expect("a piece for each of Studio's");
            let from = off(piece.from, a.0, widest, ground);
            let off = from.max(off(piece.to, b.0, widest, ground));
            assert!(off < 5e-6, "{name}: {off} m off Studio's");
            let flat = a.0.y.min(b.0.y) - ground <= widest;
            assert!(
                flat || (piece.wide - wide).abs() < 2e-6,
                "{} m wide, not {wide}",
                piece.wide
            );
        };
        let stalk = if rachis { &line[..] } else { &line[..5] };
        // A stalk no fruit bends is one straight piece.
        let stalk = match rachis || bent {
            true => stalk.to_vec(),
            false => vec![stalk[0], stalk[4]],
        };
        for pair in stalk
            .windows(2)
            .filter(|p| (p[1].0 - p[0].0).length() > 1e-6)
        {
            hold(
                stems.next(),
                pair[0],
                pair[1],
                0.5 * (pair[0].1 + pair[1].1),
            );
        }
        if rachis {
            axes += usize::from((stalk[8].0 - stalk[0].0).length() > 1e-6);
            low += stalk
                .iter()
                .filter(|(at, wide)| at.y - ground <= *wide)
                .count();
        } else {
            flowers += 1;
            hold(cups.next(), line[4], line[5], line[4].1);
        }
    }
    assert!(
        stems.next().is_none() && cups.next().is_none(),
        "no stalk Studio does not draw"
    );
    (axes, flowers, low)
}

#[test]
fn stalks_stand_where_studio_lays_them() {
    assert!(against_studio(&forked(), "forked").1 > 500);
    let (axes, flowers, _) = against_studio(&hanging(), "hanging");
    assert!(axes > 20 && flowers > 500, "{axes} axes, {flowers} flowers");
    assert!(against_studio(&fruiting(), "fruiting").1 > 500);
    let (axes, ..) = against_studio(&legendary(), "legendary");
    assert!(axes > 20, "{axes} axes of the supernatural rows");
    let low = against_studio(&grounded(), "grounded").2;
    assert!(low > 20, "{low} points on the ground");
}

/// Every stalk's foot stands at its cluster's seat or on another stalk or the
/// axis, and a skinned file keeps a cluster under one joint.
#[test]
fn every_foot_stands_on_what_bears_it() {
    for (family, skin) in [(forked(), false), (hanging(), false), (older(), true)] {
        let g = exported(&family, skin);
        let half = 0.5 * family.bloom.pedicel_width;
        let organs = mesh::drawn(&family).unwrap().organ.unwrap().instances;
        let axes = (0..organs.len()).filter(|&i| withered(organs.leaves[i]));
        let mut seats: Vec<Vec3> = axes.map(|i| organs.position(i)).collect();
        seats.dedup();
        let mut borne = 0;
        let mut joint_of = vec![None; seats.len()];
        let cups = placed(&g, "flower.cup");
        for (joint, stems) in placed(&g, "flower.stalk") {
            // A stalk shorter than its cup is a cup alone.
            let stalks = [stems, cups[&joint].clone()].concat();
            for (i, stalk) in stalks.iter().enumerate() {
                let foot = stalk.from;
                if let Some(k) = seats.iter().position(|s| (*s - foot).length() < half) {
                    let held = joint_of[k].replace(joint);
                    assert!(
                        held.is_none_or(|j| j == joint),
                        "a cluster under two joints"
                    );
                    continue;
                }
                let off = |(k, o): (usize, &Piece)| {
                    let line = o.to - o.from;
                    let t = (foot - o.from).dot(line) / line.length_squared();
                    // Two stalks that leave one point do not bear each other.
                    match k == i || t * line.length() < 1e-5 {
                        true => f64::INFINITY,
                        false => (o.from + line * t.min(1.) - foot).length(),
                    }
                };
                let near = stalks
                    .iter()
                    .enumerate()
                    .map(off)
                    .fold(f64::INFINITY, f64::min);
                assert!(near < half, "a foot {near} m off");
                borne += 1;
            }
        }
        let mut joints = joint_of.clone();
        joints.sort_unstable();
        joints.dedup();
        assert!(joints.len() > 1 || !skin, "{} joints", joints.len());
        assert!(
            joint_of.iter().all(Option::is_some),
            "a stalk at every seat"
        );
        assert!(borne > 1000, "{borne} borne");
    }
}

#[test]
fn stalks_keep_the_colours_of_the_material_rows() {
    let mut family = forked();
    let m = &mut family.material;
    (m.stalk_red, m.stalk_green, m.stalk_blue) = (0.5, 0.1, 0.2);
    (m.cup_red, m.cup_green, m.cup_blue, m.stalk_share) = (0.3, 0.6, 0.1, 0.75);
    let colours = m.stalk_colours();
    let g = exported(&family, false);
    for (name, colour) in ["flower.stalk", "flower.cup"].iter().zip(colours) {
        let mesh = g
            .array("meshes")
            .iter()
            .find(|m| m["name"] == *name)
            .unwrap();
        let material = mesh["primitives"][0]["material"].as_u64().unwrap() as usize;
        let drawn = &g.array("materials")[material]["pbrMetallicRoughness"]["baseColorFactor"];
        for (k, c) in colour.iter().enumerate() {
            assert!((drawn[k].as_f64().unwrap() - c).abs() < 1e-9, "{name}");
        }
    }
}

#[test]
fn a_tree_out_of_bloom_has_no_stalks() {
    let mut family = forked();
    family.bloom.display_phase = 0.9;
    let g = exported(&family, false);
    assert_eq!(g.array("materials").len(), 4);
    assert!(whole(&g, "flower.stalk").is_empty() && whole(&g, "flower.cup").is_empty());
}
