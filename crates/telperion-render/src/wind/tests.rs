//! `eval_limb` on the device against `WindSolver::deform` on the CPU
//! (`gpu-twig-brush-flex` R2): every curve point and leaf seat of a brushed
//! oak, at the brush's peak, while its twigs ring and in wind, drawn where
//! the solver says.
use telperion_core::{mesh, presets::Preset};
use wgpu::util::DeviceExt;

use super::*;

const PROBE: &str = r#"
struct Probe {
    count: vec4<u32>,
    twig: array<mat3x4<f32>, 8>,
};
@group(0) @binding(0) var<storage, read> limbs: array<LimbPose>;
@group(0) @binding(1) var<uniform> probe: Probe;
@group(0) @binding(2) var<storage, read> points: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> drawn: array<vec4<f32>>;
fn twig_slot_count() -> u32 { return probe.count.x; }
fn twig_slot(k: u32) -> mat3x4<f32> { return probe.twig[k]; }
@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x >= arrayLength(&points)) { return; }
    let point = points[id.x];
    let at = eval_limb(point.xyz, limbs[u32(point.w)]);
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

/// Where the device's `eval_limb` draws each `(x, y, z, limb)` of `points`:
/// a position and a rotation a point.
fn eval_on_device(gpu: &Gpu, solver: &WindSolver, points: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let source = format!("{}\n{PROBE}", include_str!("../shaders/wind.wgsl"));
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
fn worst(gpu: &Gpu, solver: &WindSolver, points: &[[f32; 4]]) -> (f32, f32, usize) {
    let device = eval_on_device(gpu, solver, points);
    let (mut gap, mut turned, mut flexed) = (0.0f32, 0.0f32, 0);
    for (point, drawn) in points.iter().zip(device.chunks_exact(2)) {
        let rest = [point[0], point[1], point[2]];
        let limb = point[3] as u32;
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
    let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
        eprintln!("skipped: no device");
        return;
    };
    let mut oak = Preset::OregonWhiteOak.parameters();
    oak.age = 20.0;
    let built = mesh::drawn(&oak).unwrap();
    let mut solver = WindSolver::default();
    let leaves = Some(&built.foliage.instances);
    solver.set_tree(&built.curve, built.motion, built.bounds, leaves, None);
    let mut points = Vec::new();
    for (run, r) in built.curve.runs.iter().enumerate().filter(|(_, r)| !r.root) {
        let limb = solver.run_to_limb()[run] as f32;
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
    // The point furthest out of the crown, and a brush's row down a ray
    // through it, as Studio lays one, pushing across the crown's edge.
    let tip = *(points.iter())
        .max_by(|a, b| (a[0].hypot(a[2])).total_cmp(&b[0].hypot(b[2])))
        .unwrap();
    let out = tip[0].hypot(tip[2]);
    let across = [-8.0 * tip[2] / out, 0.0, 8.0 * tip[0] / out];
    let row: Vec<Contact> = (0..6)
        .map(|k| {
            let down = 0.375 * (k as f32 - 2.5);
            Contact::new([tip[0], tip[1] + down, tip[2]], 0.5, across).unwrap()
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
    let (gap, turned, flexed) = worst(&gpu, &solver, &points);
    assert!(flexed > 20, "the brush flexes twigs: {flexed} points");
    assert!(gap < 2e-4 && turned < 2e-4, "held: {gap} m, {turned}");

    solver.set_contacts(&[]);
    step(&mut solver, 6);
    assert_eq!(solver.twig_contacts().count(), 1, "the impulse rings on");
    let (gap, turned, flexed) = worst(&gpu, &solver, &points);
    assert!(flexed > 20, "the twigs ring: {flexed} points");
    assert!(gap < 2e-4 && turned < 2e-4, "ringing: {gap} m, {turned}");

    // Wind lags every limb's twigs; the device follows that too.
    for _ in 0..90 {
        t += 1.0 / 60.0;
        solver.advance(t, 0.9, 0.6, 0.6);
    }
    let (gap, turned, flexed) = worst(&gpu, &solver, &points);
    assert!(flexed > 20, "wind whips twigs: {flexed} points");
    assert!(gap < 2e-4 && turned < 2e-4, "wind: {gap} m, {turned}");
}
