//! The flowers' stalks in the file: where Studio's vertex stage lays them,
//! each foot on what bears it, in the colours of the material rows.
mod glb;
use glb::{parse, Glb};
use std::{
    collections::BTreeMap, fs, io::Write as _, iter::Peekable, path::Path, path::PathBuf,
    process::Command, process::Stdio, vec::IntoIter,
};
use telperion_core::{
    foliage::{withered, BloomParams, Instances},
    math::Vec3,
    mesh,
    presets::{Family, Preset},
};
use telperion_export::{ExportOptions, Prepared};
use telperion_materials::wgsl::{ORGAN, RACHIS, STALK};

/// The young cherries judged: no one tree meets every case, a cluster on the
/// ground or an axis that hangs all but straight down.
const SEEDS: std::ops::RangeInclusive<u32> = 1..=12;

/// A young cherry whose clusters fork.
fn forked(seed: u32) -> Family {
    let mut family = Preset::YoshinoCherry.parameters();
    family.skeleton.seed = seed;
    family.age = 6.0;
    (family.bloom.florets, family.bloom.stalk_branching) = (20.0, 0.9);
    family
}

/// The same with an axis that hangs, more flowers than one run holds, and
/// shut flowers among the open.
fn hanging(seed: u32) -> Family {
    let mut family = forked(seed);
    let bloom = &mut family.bloom;
    (bloom.florets, bloom.rachis, bloom.droop) = (70.0, 0.06, 0.4);
    (bloom.lasts, bloom.opens, bloom.stagger) = (0.1, 0.45, 1.0);
    bloom.display_phase = 0.47;
    family
}

/// The same in fruit, whose weight bends every stalk.
fn fruiting(seed: u32) -> Family {
    let mut family = forked(seed);
    family.bloom.fruit_set = 1.0;
    family.bloom.display_phase = family.bloom.opens + 0.45;
    family
}

/// Flowers whose rows the supernatural group lays over the natural ones.
fn legendary(seed: u32) -> Family {
    let mut family = forked(seed);
    family.supernatural.enabled = true;
    let over = &mut family.supernatural.bloom;
    (over.rachis, over.pedicel, over.droop) = (Some(0.12), Some(0.05), Some(-0.5));
    family
}

/// Axes longer than their seats are high.
fn grounded(seed: u32) -> Family {
    let mut family = forked(seed);
    (family.bloom.rachis, family.bloom.droop) = (1.0, 1.0);
    family
}

/// Old enough for limbs of its own, with stalks that reach past them.
fn older(seed: u32) -> Family {
    let mut family = forked(seed);
    family.age = 18.0;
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

/// Studio's vertex stage as a program (`stalk_studio.cpp`), built once.
fn vertex_stage() -> PathBuf {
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
    let (source, program) = (out.join("studio.hlsl"), out.join("studio"));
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
    program
}

/// What `organ.wgsl` lays for each of the drawn tree's organs: whether it is
/// an axis, whether a fruit bends it and how high its ground is (the tree's,
/// drawn toward its seat while it still grows), then its stalk's points with their
/// half widths, the last one under the flower. The cluster's axis, which
/// stands behind every run of its flowers, is laid once.
fn studio(
    organs: &Instances,
    p: &BloomParams,
    program: &Path,
) -> Vec<((bool, bool, f64), Vec<(Vec3, f64)>)> {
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
    let mut run = Command::new(program)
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

type Pieces = Peekable<IntoIter<Piece>>;

/// How near the file stands to Studio, in metres: what is left of the 32-bit
/// numbers either rounds to.
const NEAR: f64 = 5e-6;

/// Every exported piece against Studio's points, all matched: how many axes,
/// flowers and points on the ground there are, or what is wrong.
fn against_studio(family: &Family, program: &Path) -> Result<(usize, usize, usize), String> {
    let g = exported(family, false);
    let organs = mesh::drawn(family).unwrap().organ.unwrap().instances;
    let mut stems = whole(&g, "flower.stalk").into_iter().peekable();
    let mut cups = whole(&g, "flower.cup").into_iter().peekable();
    let (mut axes, mut flowers, mut low, mut worst) = (0, 0, 0, 0f64);
    for ((rachis, bent, ground), line) in studio(&organs, &family.applied().bloom, program) {
        let widest = line.iter().map(|point| point.1).fold(0., f64::max);
        let far = |piece: &Piece, a: Vec3, b: Vec3| {
            off(piece.from, a, widest, ground).max(off(piece.to, b, widest, ground))
        };
        let mut hold = |pieces: &mut Pieces,
                        a: (Vec3, f64),
                        b: (Vec3, f64),
                        wide: f64|
         -> Result<(), String> {
            let flat = a.0.y.min(b.0.y) - ground <= widest;
            // The file leaves out a piece of no length. Studio flattens
            // one on the ground, which changes its height and no more, so
            // there a piece that only stands may be in the file or not.
            let mut apart = b.0 - a.0;
            if flat {
                apart.y = (apart.y.abs() - widest).max(0.);
            }
            let piece = match apart.length() > 2e-6 {
                true => pieces.next().ok_or("a piece of Studio's is missing")?,
                false => match pieces.next_if(|piece| far(piece, a.0, b.0) < NEAR) {
                    Some(piece) => piece,
                    None => return Ok(()),
                },
            };
            worst = worst.max(far(&piece, a.0, b.0));
            match flat || (piece.wide - wide).abs() < 2e-6 {
                true => Ok(()),
                false => Err(format!("{} m wide, not {wide}", piece.wide)),
            }
        };
        let stalk = if rachis { &line[..] } else { &line[..5] };
        // A stalk no fruit bends is one straight piece.
        let stalk = match rachis || bent {
            true => stalk.to_vec(),
            false => vec![stalk[0], stalk[4]],
        };
        for pair in stalk.windows(2) {
            let wide = 0.5 * (pair[0].1 + pair[1].1);
            hold(&mut stems, pair[0], pair[1], wide)?;
        }
        if rachis {
            axes += usize::from((stalk[8].0 - stalk[0].0).length() > 1e-6);
            low += stalk
                .iter()
                .filter(|(at, wide)| at.y - ground <= *wide)
                .count();
        } else {
            flowers += 1;
            hold(&mut cups, line[4], line[5], line[4].1)?;
        }
    }
    if stems.next().is_some() || cups.next().is_some() {
        return Err("a stalk Studio does not draw".into());
    }
    match worst < NEAR {
        true => Ok((axes, flowers, low)),
        false => Err(format!("{worst} m off")),
    }
}

#[test]
fn stalks_stand_where_studio_lays_them() {
    let program = vertex_stage();
    let (mut axes, mut low, mut missed) = (0, 0, Vec::new());
    let kinds: [(&str, fn(u32) -> Family); 5] = [
        ("forked", forked),
        ("hanging", hanging),
        ("fruiting", fruiting),
        ("legendary", legendary),
        ("grounded", grounded),
    ];
    for seed in SEEDS {
        for (kind, family) in kinds {
            match against_studio(&family(seed), &program) {
                Ok(seen) if seen.1 > 500 => (axes, low) = (axes + seen.0, low + seen.2),
                Ok(seen) => missed.push(format!("{kind} {seed}: {} flowers", seen.1)),
                Err(wrong) => missed.push(format!("{kind} {seed}: {wrong}")),
            }
        }
    }
    assert!(missed.is_empty(), "off Studio's: {missed:?}");
    assert!(axes > 1000, "{axes} axes");
    assert!(low > 100, "{low} points on the ground");
}

/// How far off its axis a foot may stand in a cluster on the ground, metres.
const LYING: f64 = 3e-3;

/// Whether the cluster of the stalk at `foot` lies on the ground: one of its
/// stalks ends no higher over it than a petal is long.
fn lies(stalks: &[Piece], seats: &[Vec3], foot: Vec3, petal: f64) -> bool {
    let seat = |at: Vec3| {
        let far = |s: &&Vec3| (**s - at).length();
        seats.iter().min_by(|a, b| far(a).total_cmp(&far(b)))
    };
    let own = seat(foot);
    let mut low = stalks.iter().filter(|o| o.to.y < petal);
    low.any(|o| seat(o.from) == own)
}

/// Every stalk's foot stands at its cluster's seat or on another stalk or the
/// axis, and a skinned file keeps a cluster under one joint.
#[test]
fn every_foot_stands_on_what_bears_it() {
    // The fourth has a cluster on the ground.
    for seed in [1, 4] {
        for (family, skin) in [
            (forked(seed), false),
            (hanging(seed), false),
            (older(seed), true),
        ] {
            let g = exported(&family, skin);
            let half = 0.5 * family.bloom.pedicel_width;
            let petal = family.bloom.petal_length;
            let organs = mesh::drawn(&family).unwrap().organ.unwrap().instances;
            let axes = (0..organs.len()).filter(|&i| withered(organs.leaves[i]));
            let mut seats: Vec<Vec3> = axes.map(|i| organs.position(i)).collect();
            seats.dedup();
            let mut borne = 0;
            let mut joint_of = vec![None; seats.len()];
            let cups = placed(&g, "flower.cup");
            for (joint, stems) in placed(&g, "flower.stalk") {
                // A stalk shorter than its cup is a cup alone.
                let mut stalks = [stems, cups[&joint].clone()].concat();
                stalks.sort_by(|a, b| a.from.x.total_cmp(&b.from.x));
                let long = stalks.iter().map(|o| (o.to - o.from).length());
                let long = long.fold(0., f64::max) + LYING;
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
                    // What bears it starts no farther off than it is long.
                    let first = stalks.partition_point(|o| o.from.x < foot.x - long);
                    let end = stalks.partition_point(|o| o.from.x <= foot.x + long);
                    let near = (first..end)
                        .map(|k| (k, &stalks[k]))
                        .map(off)
                        .fold(f64::INFINITY, f64::min);
                    // A cluster that would cross the ground is turned onto it,
                    // its axis not (`bloom/ground.rs`), so in Studio too its
                    // feet may stand a little off the axis.
                    let lying = near >= half && lies(&stalks, &seats, foot, petal);
                    let most = if lying { LYING } else { half };
                    assert!(near < most, "a foot {near} m off");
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
}

#[test]
fn stalks_keep_the_colours_of_the_material_rows() {
    let mut family = forked(1);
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
    let mut family = forked(1);
    family.bloom.display_phase = 0.9;
    let g = exported(&family, false);
    assert_eq!(g.array("materials").len(), 4);
    assert!(whole(&g, "flower.stalk").is_empty() && whole(&g, "flower.cup").is_empty());
}

/// A pine whose every flower has become a cone, `at` a share of the year past
/// its flower.
fn coned(at: f64) -> Family {
    let mut family = Preset::ScotsPine.parameters();
    family.age = 12.0;
    let bloom = &mut family.bloom;
    (bloom.flowering, bloom.florets, bloom.rachis) = (1.0, 1.0, 0.0);
    (bloom.pedicel, bloom.pedicel_width) = (0.006, 0.001);
    (bloom.lasts, bloom.stagger, bloom.fruit_set) = (0.05, 0.0, 1.0);
    (bloom.stamens, bloom.petalody, bloom.petals) = (64.0, 1.0, 1.0);
    (bloom.axis_growth, bloom.persistence) = (1.0, 1.0);
    (
        bloom.fruit_ripening,
        bloom.fruit_hang,
        bloom.ovary_expansion,
    ) = (0.6, 0.4, 1.0);
    (bloom.stamen_length, bloom.stamen_width, bloom.open) = (0.018, 0.017, 88.0);
    bloom.display_phase = (bloom.opens + at).rem_euclid(1.0);
    family
}

/// Where the scales fall with the petals the fruit they stood round stays: it
/// is written at its own size.
#[test]
fn a_fruit_whose_scales_have_fallen_is_written() {
    for (persistence, bare) in [(0.0, true), (0.5, false)] {
        let mut family = coned(0.7);
        family.bloom.persistence = persistence;
        let organ = mesh::drawn(&family).unwrap().organ.unwrap();
        let (state, scale) = (organ.instances.development[0], organ.instances.scales[0]);
        assert!(state[1] == 255 && scale[0] < 255, "{state:?} {scale:?}");
        assert_eq!(scale[0] == 0, bare);
        let g = exported(&family, false);
        let fruits = whole(&g, "flower.cone.ripe");
        let each = 1 + usize::from(!bare);
        assert_eq!(fruits.len(), each * organ.instances.len());
    }
}

/// Its scales are written as they stand, in the colour they have come to, and
/// its stalk runs into it without a cup.
#[test]
fn a_cone_is_written_as_open_and_as_ripe_as_it_is() {
    let mut widths = Vec::new();
    for (at, name) in [(0.3, "flower.cone.green"), (0.85, "flower.cone.ripe")] {
        let family = coned(at);
        let organ = mesh::drawn(&family).unwrap().organ.unwrap();
        let g = exported(&family, false);
        let cones = whole(&g, name);
        assert_eq!(cones.len(), organ.instances.len(), "{name}");
        assert!(whole(&g, "flower.cup").is_empty());
        assert!(whole(&g, "flower.stalk").len() >= cones.len());
        let mesh = g.array("meshes").iter().find(|m| m["name"] == name);
        let drawn = &mesh.unwrap()["primitives"][0];
        let points = g.floats(drawn["attributes"]["POSITION"].as_u64().unwrap() as usize);
        let open = f64::from(organ.instances.scales[0][1]) / 255.0;
        let nearest = (2.0 * open).round() / 2.0;
        for (k, p) in points.chunks_exact(3).enumerate() {
            let own = organ.element.posed(k, nearest);
            let off = Vec3::new(p[0].into(), p[1].into(), p[2].into()) - own;
            assert!(off.length() < 1e-6, "corner {k} is {} m off", off.length());
        }
        // The mesh keeps the corners of the petals that fell, which none draws.
        let stands = |k: &usize| organ.element.hinges[*k][1] != [0.0; 3];
        let scales = (0..points.len() / 3).filter(stands);
        let wide = scales.map(|k| points[3 * k].hypot(points[3 * k + 2]));
        widths.push(wide.fold(0.0, f32::max));
    }
    assert!(widths[1] > 1.1 * widths[0], "{widths:?} m wide");
}
