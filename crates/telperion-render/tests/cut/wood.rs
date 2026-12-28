//! The wood asked on surfaces no saw of the renderer makes: a split along the
//! grain, a slanted cut, a notch. All read the table a cut tree is drawn from.
use super::*;
use crate::{shaders::CUT_TABLE, Still};
use telperion_core::{
    math::Vec3, mesh::GrowthSession, presets::Preset, tree::CutTool, Family, Solid,
};
use telperion_materials::wgsl::{CUT_TOOL, SURFACE_MATH, TIMBER};
use wgpu::util::DeviceExt;

/// A tree sawn level at `height`, as the shaders read its cut.
struct Stem {
    words: Vec<u32>,
    centre: Vec3,
    axis: Vec3,
    radius: f64,
    years: usize,
}

fn stem(family: &Family, height: f64, tool: &CutTool) -> Stem {
    let mut session = GrowthSession::begin(family.clone()).unwrap();
    session.grow_to(family.age).unwrap();
    let saw = Solid::from_world([0.0; 3], 0.0, &[([0.0, height, 0.0], [0.0, -1.0, 0.0])]);
    session.cut_with(&saw, tool).unwrap();
    let mut curve = session.drawn(family.age).unwrap().curve;
    // The stem's own face alone.
    let most = |a: &&telperion_core::tree::CutFace, b: &&telperion_core::tree::CutFace| {
        a.rings.last().partial_cmp(&b.rings.last()).unwrap()
    };
    curve.faces = vec![curve.faces.iter().max_by(most).unwrap().clone()];
    let k = curve
        .saws
        .binary_search_by_key(&curve.faces[0].at, |s| s.run);
    let saw = curve.saws[k.unwrap()];
    let mut words: Vec<u32> = look(&family.material).map(f32::to_bits).to_vec();
    words.extend(table(&curve));
    Stem {
        words,
        centre: saw.centre,
        axis: saw.axis,
        radius: saw.radius,
        years: curve.faces[0].sawn,
    }
}

type Plane = (Vec3, f64);

struct Scene {
    eye: Vec3,
    aim: Vec3,
    wide: f64,
    sun: Vec3,
    size: (u32, u32),
    /// Two for each piece taken: the way into it and where it starts.
    planes: Vec<Plane>,
}

fn drawn(gpu: &Gpu, stem: &Stem, scene: &Scene, entry: &str) -> Vec<[u8; 4]> {
    let row = |v: Vec3, w: f64| [v.x as f32, v.y as f32, v.z as f32, w as f32];
    let (w, h) = scene.size;
    let mut uniform = vec![
        row(scene.eye, scene.wide),
        row(scene.aim, 0.0),
        row(scene.sun.normalized(), 0.0),
        [w as f32, h as f32, (scene.planes.len() / 2) as f32, 0.0],
    ];
    uniform.extend(scene.planes.iter().map(|&(n, offset)| row(n, offset)));
    uniform.resize(12, [0.0; 4]);
    let table = CUT_TABLE.replace("@group(3) @binding(0)", "@group(0) @binding(2)");
    let source = [
        SURFACE_MATH,
        CUT_TOOL,
        TIMBER,
        &table,
        include_str!("notch.wgsl"),
    ]
    .join("\n");
    let module = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("notch"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
    let pipeline = gpu
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("notch"),
            layout: None,
            module: &module,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            cache: None,
        });
    let filled = |contents: &[u8], usage| {
        gpu.device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("notch"),
                contents,
                usage,
            })
    };
    let bytes = u64::from(w * h) * 4;
    let picture = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("notch picture"),
        size: bytes,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("notch readback"),
        size: bytes,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let buffers = [
        filled(bytemuck::cast_slice(&uniform), wgpu::BufferUsages::UNIFORM),
        picture,
        filled(
            bytemuck::cast_slice(&stem.words),
            wgpu::BufferUsages::STORAGE,
        ),
    ];
    let entries: Vec<_> = (0..3)
        .map(|k| wgpu::BindGroupEntry {
            binding: k as u32,
            resource: buffers[k].as_entire_binding(),
        })
        .collect();
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("notch"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&buffers[1], 0, &read, 0, bytes);
    gpu.queue.submit([encoder.finish()]);
    read.slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.unwrap());
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    let mapped = read.slice(..).get_mapped_range().unwrap();
    bytemuck::cast_slice(&mapped).to_vec()
}

/// A spruce whose years are ruled as hard as the rows allow, with no pith.
fn ruled() -> Family {
    let mut family = Preset::NorwaySpruce.parameters();
    (family.age, family.skeleton.seed) = (24.0, 3);
    let wood = &mut family.material;
    wood.latewood_darkness = 1.0;
    wood.latewood_share = 0.5;
    wood.pith_radius = 0.0;
    family
}

/// The mean step of the green between neighbours, across and down a sheet.
fn steps(sheet: &[[u8; 4]], side: usize) -> [f64; 2] {
    let green = |x: usize, y: usize| f64::from(sheet[y * side + x][1]);
    let mut sum = [0.0; 2];
    let half = side / 4;
    for y in half..3 * half {
        for x in half..3 * half {
            sum[0] += (green(x + 1, y) - green(x, y)).abs();
            sum[1] += (green(x, y + 1) - green(x, y)).abs();
        }
    }
    sum.map(|s| s / (4 * half * half) as f64)
}

/// How often a line turns from dark to pale by more than the wood's own fibre
/// does: once a year, where latewood ends. The fibre dips by up to 17 levels
/// and latewood by 60 and more.
fn years(line: &[f64]) -> usize {
    const TURN: f64 = 24.0;
    let (mut low, mut high, mut dark, mut count) = (f64::MAX, f64::MIN, false, 0);
    for &green in line {
        (low, high) = (low.min(green), high.max(green));
        if dark && green > low + TURN {
            (dark, high) = (false, green);
            count += 1;
        } else if !dark && green < high - TURN {
            (dark, low) = (true, green);
        }
    }
    count
}

/// The years a line through the middle of a sheet crosses, both halves of it,
/// at `turn` round it and averaged over `beside` pixels to either side.
fn crossed(sheet: &[[u8; 4]], side: usize, turn: f64, beside: i32) -> usize {
    let (sin, cos) = turn.sin_cos();
    let half = |way: f64| -> Vec<f64> {
        let at = |r: usize| {
            let across = |k: i32| {
                let (r, k) = (r as f64 * way, f64::from(k));
                let place = |v: f64| (side as f64 / 2.0 + v) as usize;
                let (x, y) = (place(r * cos - k * sin), place(r * sin + k * cos));
                f64::from(sheet[y.min(side - 1) * side + x.min(side - 1)][1])
            };
            (-beside..=beside).map(across).sum::<f64>() / f64::from(2 * beside + 1)
        };
        (0..side / 2).map(at).collect()
    };
    years(&half(1.0)) + years(&half(-1.0))
}

/// One wood, two ways through it. Across the grain it changes alike whichever
/// way one looks; along it, much from side to side and hardly up and down. And
/// the line through the pith crosses every year twice on either.
#[test]
fn a_cut_along_the_grain_shows_lines_and_a_cut_across_it_rings() {
    let Some(gpu) = crate::material_atlas::test_gpu() else {
        return;
    };
    let stem = stem(&ruled(), 0.3, &CutTool::CHAINSAW);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let x = (x - stem.axis * x.dot(stem.axis)).normalized();
    let z = x.cross(stem.axis);
    const SIDE: usize = 1024;
    let through = |across: Vec3, down: Vec3| {
        let scene = Scene {
            eye: x,
            aim: x,
            wide: 1.0,
            sun: x,
            size: (SIDE as u32, SIDE as u32),
            planes: vec![(across, 0.0), (down, 0.0)],
        };
        drawn(&gpu, &stem, &scene, "sheet")
    };
    let across = through(x, z);
    let [a, b] = steps(&across, SIDE);
    assert!((0.7..1.4).contains(&(a / b)), "rings: {a} and {b}");
    // The pith stands beside the middle: the line that crosses most goes
    // through it.
    let (years, turn) = (0..24)
        .map(|k| f64::from(k) * std::f64::consts::PI / 24.0)
        .map(|turn| (crossed(&across, SIDE, turn, 4), turn))
        .max_by_key(|line| line.0)
        .unwrap();
    // The last year ends at the bark and not at a paler one.
    let most = 2 * (stem.years - 1);
    let all = most - 3..=most;
    assert!(all.contains(&years), "across: {years} of {most} years");

    let along = through(x * turn.cos() + z * turn.sin(), stem.axis);
    let [a, b] = steps(&along, SIDE);
    assert!(a > 4.0 * b, "lines: {a} from side to side, {b} along");
    let years = crossed(&along, SIDE, 0.0, 120);
    assert!(all.contains(&years), "along: {years} of {most} years");
}

/// Pictures for the eye: `TELPERION_NOTCH=<folder>` and `--ignored`.
#[test]
#[ignore = "draws pictures"]
fn notches_and_splits_to_look_at() {
    let Some(gpu) = crate::material_atlas::test_gpu() else {
        return;
    };
    let Ok(folder) = std::env::var("TELPERION_NOTCH") else {
        return;
    };
    for (preset, age) in [
        (Preset::SilverBirch, 40.0),
        (Preset::OregonWhiteOak, 60.0),
        (Preset::ScotsPine, 50.0),
    ] {
        let mut family = preset.parameters();
        (family.age, family.skeleton.seed) = (age, 1);
        for (name, tool) in [
            ("axe", CutTool::AXE),
            ("saw", CutTool::CHAINSAW),
            ("wedge", CutTool::NONE),
        ] {
            let stem = stem(&family, 0.8, &tool);
            let (at, r, up) = (stem.centre, stem.radius, Vec3::new(0.0, 1.0, 0.0));
            let front = Vec3::new(0.35, 0.0, 0.94).normalized();
            let plane = |n: Vec3, on: Vec3| (n.normalized(), n.normalized().dot(on));
            let tip = at - front * (0.1 * r);
            let never = plane(up, at - up * 90.0);
            let cuts = [
                (
                    "notch",
                    vec![plane(up + front * 0.12, tip), plane(front * 0.95 - up, tip)],
                ),
                ("slant", vec![plane(up + front * 0.9, at), never]),
                (
                    "split",
                    vec![
                        plane(front, at + front * (0.12 * r)),
                        never,
                        plane(up, at + up * (1.1 * r)),
                        never,
                    ],
                ),
            ];
            for (cut, planes) in cuts {
                if (cut == "split") != (name == "wedge") {
                    continue;
                }
                let side = front.cross(up);
                let scene = Scene {
                    eye: at + (front * 5.2 + side * 2.4 + up * 2.2) * r,
                    aim: at,
                    wide: 0.72,
                    sun: front * 0.7 - side * 0.75 + up * 0.8,
                    size: (1200, 1200),
                    planes,
                };
                let still = Still {
                    width: 1200,
                    height: 1200,
                    rgba: drawn(&gpu, &stem, &scene, "draw").into_flattened(),
                    stats: Default::default(),
                };
                let id = format!("{preset:?}-{cut}-{name}.png").to_lowercase();
                crate::write_png(&std::path::Path::new(&folder).join(id), &still).unwrap();
            }
        }
    }
}

/// Each cut's years are weighed among the limbs that touch there: an old limb
/// sawn elsewhere on the tree takes nothing from a young fork's.
#[test]
fn every_cut_weighs_its_years_by_itself() {
    let mut family = Preset::NorwaySpruce.parameters();
    (family.age, family.skeleton.seed) = (24.0, 3);
    let mut session = GrowthSession::begin(family).unwrap();
    session.grow_to(24.0).unwrap();
    let side = [([0.1, 0.0, 0.0], [-1.0, 0.0, 0.0])];
    session
        .cut(&Solid::from_world([0.0; 3], 0.0, &side))
        .unwrap();
    let curve = session.drawn(24.0).unwrap().curve;
    let words = table(&curve);
    let row = |saw: &Saw| {
        let first = curve.runs[saw.run as usize].first;
        // The count and its padding come first.
        let rows = words[4..].chunks_exact(ROW);
        let row = rows.take(words[0] as usize).find(|row| row[0] == first);
        let row = row.expect("a row for every face");
        f64::from(row[6]) * f64::from(f32::from_bits(row[7]))
    };
    let ended = || curve.saws.iter().filter(|saw| saw.years > 0);
    let oldest = |lead: u32| {
        ended()
            .filter(move |saw| saw.lead == lead)
            .map(|saw| saw.years)
    };
    let mut ages = Vec::new();
    for saw in ended() {
        let most = oldest(saw.lead).max().unwrap();
        ages.push(most);
        if saw.years == most {
            assert!(
                (row(saw) - 150.0).abs() < 0.01,
                "{most} years count {}",
                row(saw)
            );
        }
    }
    let (young, old) = (ages.iter().min().unwrap(), ages.iter().max().unwrap());
    assert!(2 * young < *old, "cuts of {young} to {old} years");
}
