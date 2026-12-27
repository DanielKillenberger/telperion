//! `eval_limb` on the device against `WindSolver::deform` on the CPU
//! (`gpu-twig-brush-flex` R2): every curve point and leaf seat of a brushed
//! oak, at the brush's peak, while its twigs ring and in wind, drawn where
//! the solver says.
use telperion_core::{mesh, presets::Preset, Family};
use wgpu::util::DeviceExt;

use super::*;

const PROBE: &str = r#"
struct Probe {
    count: vec4<u32>,
    twig: array<mat3x4<f32>, 8>,
};
const LIMBS = 0u;
@group(0) @binding(2) var<uniform> probe: Probe;
@group(0) @binding(3) var<storage, read> points: array<vec4<f32>>;
@group(0) @binding(4) var<storage, read_write> drawn: array<vec4<f32>>;
fn twig_slot_count() -> u32 { return probe.count.x; }
fn twig_slot(k: u32) -> mat3x4<f32> { return probe.twig[k]; }
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= arrayLength(&points)) { return; }
    let point = points[id.x];
    let at = eval_limb(point.xyz, limbs[limb_of(u32(point.w))]);
    drawn[2u * id.x] = vec4(at.pos, 0.0);
    drawn[2u * id.x + 1u] = at.rot;
}
"#;

fn storage(gpu: &Gpu, bytes: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
    gpu.device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("twig probe"),
            contents: bytes,
            usage,
        })
}

/// Where the device's `eval_limb` draws each `(x, y, z, name)` of `points`
/// on the limb `limbs.wgsl` finds by its name: a position and a rotation a
/// point.
fn eval_on_device(
    gpu: &Gpu,
    solver: &WindSolver,
    rides: &[[u32; 2]],
    points: &[[f32; 4]],
) -> Vec<[f32; 4]> {
    let source = format!(
        "{}\n{}\n{PROBE}",
        include_str!("../shaders/wind.wgsl"),
        include_str!("../shaders/limbs.wgsl")
    );
    crate::shader_tests::check("twig probe", &source).unwrap();
    let module = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("twig probe"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
    let pipeline = gpu
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("twig probe"),
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
    let limbs: Vec<Limb> = Limb::pair(solver.poses(), solver.twigs()).collect();
    let slots = TwigSlots::of(solver);
    let mut probe = [0u32; 4 + 12 * TWIG_SLOTS];
    probe[0] = slots.count;
    probe[4..].copy_from_slice(bytemuck::cast_slice(&slots.slots));
    let size = (points.len() * 32) as u64;
    let drawn = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("twig probe drawn"),
        size,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let read = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("twig probe readback"),
        size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let held = [
        storage(
            gpu,
            bytemuck::cast_slice(&limbs),
            wgpu::BufferUsages::STORAGE,
        ),
        storage(
            gpu,
            bytemuck::cast_slice(rides),
            wgpu::BufferUsages::STORAGE,
        ),
        storage(
            gpu,
            bytemuck::cast_slice(&probe),
            wgpu::BufferUsages::UNIFORM,
        ),
        storage(
            gpu,
            bytemuck::cast_slice(points),
            wgpu::BufferUsages::STORAGE,
        ),
    ];
    let entries: Vec<_> = (held.iter().chain([&drawn]).enumerate())
        .map(|(binding, buffer)| wgpu::BindGroupEntry {
            binding: binding as u32,
            resource: buffer.as_entire_binding(),
        })
        .collect();
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("twig probe"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let mut encoder = gpu.encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(points.len().div_ceil(64) as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&drawn, 0, &read, 0, size);
    gpu.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
    let mapped = read.slice(..).get_mapped_range().unwrap();
    bytemuck::cast_slice(&mapped).to_vec()
}

/// The furthest the device draws a point from where the solver does, and
/// how many points their twigs' flex moved two millimetres past their limb.
fn worst(
    gpu: &Gpu,
    solver: &WindSolver,
    rides: &[[u32; 2]],
    points: &[[f32; 4]],
) -> (f32, f32, usize) {
    let device = eval_on_device(gpu, solver, rides, points);
    let (mut gap, mut turned, mut flexed) = (0.0f32, 0.0f32, 0);
    for (point, drawn) in points.iter().zip(device.chunks_exact(2)) {
        let rest = [point[0], point[1], point[2]];
        let name = point[3] as u32;
        let limb = if rides.len() < 2 {
            name
        } else {
            rides[name as usize][0]
        };
        let (at, rot) = solver.deform(limb, rest).unwrap();
        let (posed, _) = solver.poses()[limb as usize].deform(rest);
        let far = |a: &[f32], b: &[f32]| {
            (0..a.len())
                .map(|k| (a[k] - b[k]).abs())
                .fold(0.0, f32::max)
        };
        gap = gap.max(far(&at, &drawn[0][..3]));
        turned = turned.max(far(&rot, &drawn[1]));
        flexed += usize::from(far(&at, &posed) > 0.002);
    }
    (gap, turned, flexed)
}

#[test]
fn the_device_draws_a_brushed_twig_where_the_solver_puts_it() {
    let oak = Preset::OregonWhiteOak.parameters();
    the_device_draws_where_the_solver_puts_it(oak, WindSolver::default(), 0.5);
}

/// The Studio's solver, whose brushed branches the device finds by `rides`,
/// on a tree with more branches than limbs of its own.
#[test]
fn the_device_draws_a_woken_branch_where_the_solver_puts_it() {
    let spruce = Preset::NorwaySpruce.parameters();
    the_device_draws_where_the_solver_puts_it(spruce, WindSolver::waking(), 1.5);
}

/// The points a brushed twig has about it at the least.
const CROWD: usize = 100;

fn the_device_draws_where_the_solver_puts_it(
    mut tree: Family,
    mut solver: WindSolver,
    radius: f32,
) {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        eprintln!("skipped: no device");
        return;
    };
    tree.age = 20.0;
    let built = mesh::drawn(&tree).unwrap();
    let leaves = Some(&built.foliage.instances);
    solver.set_tree(&built.curve, built.motion, built.bounds, leaves, None);
    // What names a run's wood: its limb, or on a waking solver its branch.
    let (own, branches) = (solver.limb_count(), solver.branch_count());
    let mut rides = vec![super::RIDES_ITSELF];
    let mut named = |solver: &mut WindSolver| {
        if let Some(now) = solver.take_rides() {
            rides = now.to_vec();
        }
        rides.clone()
    };
    let names = if branches > 0 {
        solver.run_to_branch().to_vec()
    } else {
        solver.run_to_limb().to_vec()
    };
    let mut points = Vec::new();
    // Every point of the wood, the roots' with it.
    for (run, r) in built.curve.runs.iter().enumerate() {
        let limb = names[run] as f32;
        for pt in built.curve.run_points(r) {
            let c = pt.centre;
            points.push([c.x as f32, c.y as f32, c.z as f32, limb]);
        }
    }
    // And every leaf's seat on the limb the foliage pass reads for it.
    let leaf_limbs = solver.take_lazy_maps().0.expect("the leaves' limbs");
    for (i, &limb) in leaf_limbs.iter().enumerate() {
        let c = built.foliage.instances.position(i);
        points.push([c.x as f32, c.y as f32, c.z as f32, limb as f32]);
    }
    // The point furthest out of the crown with a twig's worth of others about
    // it, for on some oaks the outermost twig is too small to read; and a
    // brush's row down a ray through it, as Studio lays one, pushing across
    // the crown's edge.
    points.sort_by(|a, b| (b[0].hypot(b[2])).total_cmp(&a[0].hypot(a[2])));
    let crowded = |tip: &&[f32; 4]| {
        let near =
            |p: &&[f32; 4]| (0..3).map(|k| (p[k] - tip[k]).powi(2)).sum::<f32>() < radius * radius;
        points.iter().filter(near).nth(CROWD).is_some()
    };
    let tip = *points.iter().find(crowded).expect("a twig to brush");
    let out = tip[0].hypot(tip[2]);
    let across = [-8.0 * tip[2] / out, 0.0, 8.0 * tip[0] / out];
    let row: Vec<Contact> = (0..6)
        .map(|k| {
            let down = 0.75 * radius * (k as f32 - 2.5);
            Contact::new([tip[0], tip[1] + down, tip[2]], radius, across).unwrap()
        })
        .collect();
    let mut t = 0.0f32;
    let mut step = |solver: &mut WindSolver, steps: usize| {
        for _ in 0..steps {
            t += 1.0 / 60.0;
            solver.advance(t, 0.0, 0.0, 0.0);
        }
    };

    solver.set_contacts(&row);
    step(&mut solver, 30);
    let rides = named(&mut solver);
    let (gap, turned, flexed) = worst(&gpu, &solver, &rides, &points);
    let woken = solver.limb_count() - own;
    assert_eq!(woken > 0, branches > 0, "{woken} branches wake");
    assert!(flexed > 20, "the brush flexes twigs: {flexed} points");
    assert!(gap < 2e-4 && turned < 2e-4, "held: {gap} m, {turned}");

    solver.set_contacts(&[]);
    step(&mut solver, 3);
    assert_eq!(solver.twig_contacts().count(), 1, "the impulse rings on");
    let rides = named(&mut solver);
    let (gap, turned, flexed) = worst(&gpu, &solver, &rides, &points);
    assert!(flexed > 8, "the twigs ring: {flexed} points");
    assert!(gap < 2e-4 && turned < 2e-4, "ringing: {gap} m, {turned}");

    // Wind lags every limb's twigs; the device follows that too.
    for _ in 0..90 {
        t += 1.0 / 60.0;
        solver.advance(t, 0.9, 0.6, 0.6);
    }
    let rides = named(&mut solver);
    let (gap, turned, flexed) = worst(&gpu, &solver, &rides, &points);
    assert!(flexed > 20, "wind whips twigs: {flexed} points");
    assert!(gap < 2e-4 && turned < 2e-4, "wind: {gap} m, {turned}");
}

/// The whole renderer on a brush that reaches twigs and no limb, against the
/// same brush pressing nothing: the picture and the sun's map both differ,
/// which only the impulses in the frame's and the sun's blocks can do, and
/// let go, both come back to what they were.
#[test]
fn a_brushed_twig_moves_in_the_picture_and_in_the_suns_map_and_comes_back() {
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        eprintln!("skipped: no device");
        return;
    };
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    let tree = mesh::drawn(&oak).unwrap();
    let mut renderer = crate::Renderer::new(gpu, crate::STILL_FORMAT);
    renderer.submit(&tree).unwrap();
    renderer.set_family(&oak);
    let camera = crate::hero_pose(tree.bounds, 4.0 / 3.0, crate::GROUND_REACH);
    let shoot = |renderer: &mut crate::Renderer| {
        let still = crate::render(renderer, &camera, 320, 240).unwrap();
        (still.rgba, renderer.shadow_depths().expect("the sun's map"))
    };
    let runs = tree.curve.runs.iter().filter(|r| !r.root);
    // Pick the outermost twig the brush can press without touching any
    // limb's chord or waking a branch: a push of nothing there moves nothing.
    let mut tips: Vec<_> = (runs.flat_map(|r| tree.curve.run_points(r)))
        .map(|p| p.centre)
        .collect();
    tips.sort_unstable_by(|a, b| b.x.hypot(b.z).total_cmp(&a.x.hypot(a.z)));
    let mut trial = WindSolver::waking();
    trial.set_tree(&tree.curve, tree.motion, tree.bounds, None, None);
    let own = trial.limb_count();
    let tip = tips
        .into_iter()
        .find(|p| {
            let at = [p.x as f32, p.y as f32, p.z as f32];
            trial.set_contacts(&[Contact::new(at, 0.25, [0.0; 3]).unwrap()]);
            trial.advance(1.0 / 60.0, 0.0, 0.0, 0.0);
            let free = trial.limb_count() == own && !trial.contact_moved();
            trial.set_contacts(&[]);
            trial.reset();
            free
        })
        .expect("a brushable free twig");
    let centre = [tip.x as f32, tip.y as f32, tip.z as f32];
    let mut step = 0;
    // A brush pushing down by `push`, drawn after half a second, then let
    // go until the tree is at rest.
    let mut hold = |renderer: &mut crate::Renderer, push: f32| {
        renderer.set_contacts(&[Contact::new(centre, 0.25, [0.0, -push, 0.0]).unwrap()]);
        for _ in 0..30 {
            step += 1;
            renderer.set_wind_time(step as f32 / 60.0);
        }
        let still = |pose: &LimbPose| pose.bend == [0.0; 4];
        assert!(renderer.wind.poses().iter().all(still), "no limb bends");
        let slots = renderer.wind.twig_contacts().count();
        assert_eq!(slots, usize::from(push > 0.0), "one impulse a push");
        let held = shoot(renderer);
        renderer.set_contacts(&[]);
        for _ in 0..1200 {
            if !renderer.wind_touched() {
                break;
            }
            step += 1;
            renderer.set_wind_time(step as f32 / 60.0);
        }
        assert!(!renderer.wind_touched(), "the twigs come to rest");
        held
    };
    // The sun's first map of a tree is drawn from other wood than its later
    // ones (fn-258, RESULT.md), so a first stroke goes before any is compared.
    hold(&mut renderer, 8.0);
    let idle = [hold(&mut renderer, 0.0), hold(&mut renderer, 0.0)];
    assert!(
        idle[0] == idle[1],
        "a brush pressing nothing draws one frame"
    );
    let pressed = hold(&mut renderer, 8.0);
    assert!(
        pressed.0 != idle[0].0,
        "the brushed twigs move in the picture"
    );
    assert!(pressed.1 != idle[0].1, "and in the sun's map");
    let rest = shoot(&mut renderer);
    hold(&mut renderer, 8.0);
    assert!(
        shoot(&mut renderer) == rest,
        "and come back to the same rest"
    );
}

#[test]
fn mid_weight_preserves_aerial_root_pin() {
    let mut hero = Limb::IDENTITY;
    hero.pose.bend[3] = 2.5;
    let mut joints = [Limb::IDENTITY; 2];
    hero.set_mid(1, -2.);
    Limb::set_mid_weight(&mut joints, 0.75);
    assert_eq!(hero.pose.bend[3], 2.5);
    assert_eq!(hero.twig.reserved, [1., -2.]);
    assert_eq!(joints[0].pose.dir[3], 0.75);
    assert_eq!(joints[1].pose.dir[3], Limb::IDENTITY.pose.dir[3]);
}
