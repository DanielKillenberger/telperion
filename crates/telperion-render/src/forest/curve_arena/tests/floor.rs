//! The floor's plants as the card draws them, against their own curves.
use super::*;
use crate::forest::undergrowth::{blades, UndergrowthInstance};

const VIEW: (u32, u32) = (2560, 1440);
const FLOATS: usize = FOREST_WOOD_VERTEX_FLOATS as usize;

fn eye(away: f64) -> Camera {
    Camera {
        position: Vec3::new(0., 0.6, away),
        target: Vec3::new(0., 0.4, 0.),
        field_of_view: FIELD_OF_VIEW,
        near: 0.05,
        far: 500.,
    }
}

/// One blade as drawn: its points' places from the plant's foot, those of its
/// middle line alone, and how far up it each stands.
struct Drawn {
    edges: Vec<[[f32; 3]; 2]>,
    rise: Vec<f32>,
    triangles: u32,
}

struct Bench {
    gpu: Gpu,
    arena: ForestCurveArena,
    kind: blades::Kind,
    first: u32,
}

impl Bench {
    fn new(shape: Vec<blades::Blade>) -> Option<Self> {
        let gpu = pollster::block_on(Gpu::request(None)).ok()?;
        let kind = blades::Kind {
            blades: shape,
            fade: [58., 96.],
            mirrored: false,
        };
        let plant = UndergrowthInstance {
            pos_scale: [0., 0., 0., 1.],
            rot_tint: [0., 0., 0.5, 0.5],
        };
        let (rows, first) = kind.rows(&[plant]);
        let mut arena = ForestCurveArena::new(&gpu);
        arena.set_floor(&gpu, &[rows]).unwrap();
        Some(Self {
            gpu,
            arena,
            kind,
            first,
        })
    }

    /// Every blade of the one plant as an eye `away` metres off has it
    /// in a wind that lays it over by `sway`.
    fn drawn(&mut self, away: f64, sway: f32) -> Vec<Drawn> {
        let (gpu, arena) = (&self.gpu, &mut self.arena);
        loop {
            let jobs = vec![self.kind.jobs(self.first, &[0..1], sway)];
            arena.prepare_floor(gpu, jobs, &eye(away), VIEW).unwrap();
            let mut encoder = gpu.encoder(&Default::default());
            arena.clear_cursor(&mut encoder);
            {
                let mut pass = encoder.begin_compute_pass(&Default::default());
                arena.dispatch(&mut pass);
            }
            arena.finish(&mut encoder);
            gpu.submit([encoder.finish()]);
            arena.submitted();
            if !arena.read_drawn_triangles_blocking(gpu).unwrap().1 {
                break;
            }
        }
        let (vb, ib, indirect, _) = arena.floor_target(0).expect("the plant is in view");
        let args: [u32; 8] = bytemuck::pod_read_unaligned(&read_buffer_head(gpu, indirect, 32));
        let points = u64::from(args[7]) + u64::from(args[5]);
        let raw = read_buffer_head(gpu, vb, points * u64::from(FOREST_WOOD_VERTEX_FLOATS) * 4);
        let floats: Vec<f32> = bytemuck::pod_collect_to_vec(&raw);
        let last = u64::from(args[2]) + u64::from(args[0]);
        let raw = read_buffer_head(gpu, ib, 4 * last);
        let indices: Vec<u32> = bytemuck::pod_collect_to_vec(&raw);
        let indices = &indices[args[2] as usize..];
        let mut used = vec![false; points as usize];
        indices.iter().for_each(|&i| used[i as usize] = true);
        assert!(used[args[7] as usize..].iter().all(|&used| used));

        // A blade is its rows from its foot up to its one tip.
        let mut blades = Vec::new();
        let mut rows: Vec<&[f32]> = Vec::new();
        for point in floats.chunks_exact(FLOATS).skip(args[7] as usize) {
            assert!(point.iter().all(|f| f.is_finite()), "{point:?}");
            rows.push(point);
            if point[8] < 1. {
                continue;
            }
            let across = rows.iter().take_while(|p| p[8] == rows[0][8]).count();
            let place = |p: &[f32]| [p[0], p[1], p[2]];
            blades.push(Drawn {
                edges: rows
                    .chunks(across)
                    .map(|row| [place(row[0]), place(row[row.len() - 1])])
                    .collect(),
                rise: rows.chunks(across).map(|row| row[0][8]).collect(),
                triangles: (2 * (rows.len() / across) as u32 - 1) * (across as u32 - 1),
            });
            rows.clear();
        }
        assert!(rows.is_empty() && blades.len() == self.kind.blades.len());
        let triangles: u32 = blades.iter().map(|blade| blade.triangles).sum();
        assert_eq!(triangles * 3, args[0]);
        blades
    }
}

fn pixel(camera: &Camera, p: [f32; 3]) -> [f64; 2] {
    let p = Vec3::new(p[0].into(), p[1].into(), p[2].into());
    let ahead = (camera.target - camera.position).normalized();
    let right = ahead.cross(Vec3::new(0., 1., 0.)).normalized();
    let way = p - camera.position;
    let scale =
        f64::from(VIEW.1) * 0.5 / (0.5 * camera.field_of_view.to_radians()).tan() / way.dot(ahead);
    [way.dot(right) * scale, way.dot(right.cross(ahead)) * scale]
}

fn apart(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Where the strongest gust holds a point `t` up its blade (`growth_push`).
fn laid(p: [f32; 3], t: f32, sway: f32) -> [f32; 3] {
    let bend = 1.2 * sway * t * t;
    let height = p[1].max(0.);
    [
        p[0] + bend * height,
        p[1] - 0.4 * bend * bend * height,
        p[2],
    ]
}

/// The point of a drawn edge at `t`, along its straight pieces, in that gust.
fn on_line(blade: &Drawn, t: f32, side: usize, sway: f32) -> [f32; 3] {
    let k = blade.rise.partition_point(|&rise| rise < t).max(1);
    let k = k.min(blade.rise.len() - 1);
    let u = (t - blade.rise[k - 1]) / (blade.rise[k] - blade.rise[k - 1]);
    let [a, b] = [k - 1, k].map(|k| laid(blade.edges[k][side], blade.rise[k], sway));
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * u)
}

#[test]
fn a_drawn_blade_lies_within_half_a_pixel_of_its_curve() {
    for shape in [blades::tuft, blades::reed] {
        let Some(mut bench) = Bench::new(shape()) else {
            return;
        };
        let aways = [0.8, 1.5, 3., 10., 40.];
        for (away, sway) in aways.into_iter().flat_map(|away| [(away, 0.), (away, 0.3)]) {
            let camera = eye(away);
            for (blade, drawn) in shape().iter().zip(bench.drawn(away, sway)) {
                let mut most = 0f64;
                for i in 0..=256 {
                    let t = i as f32 / 256.;
                    let knot = blade.at(t);
                    for (side, out) in [-1., 1.].into_iter().enumerate() {
                        let wide = knot.side.iter().map(|c| c * c).sum::<f32>().sqrt();
                        let own: [f32; 3] = std::array::from_fn(|c| {
                            knot.at[c] + out * knot.half * knot.side[c] / wide
                        });
                        let line = on_line(&drawn, t, side, sway);
                        let own = pixel(&camera, laid(own, t, sway));
                        // What the picture holds; past its edge a pixel spans less.
                        if own[0].abs() < 1280. && own[1].abs() < 720. {
                            most = most.max(apart(own, pixel(&camera, line)));
                        }
                    }
                }
                assert!(most < 0.5, "{most} pixels off at {away} m, sway {sway}");
            }
        }
    }
}

#[test]
fn no_blade_jumps_as_the_eye_nears() {
    let Some(mut bench) = Bench::new(blades::tuft()) else {
        return;
    };
    let mut away = 12.;
    let mut before = bench.drawn(away, 0.);
    while away > 0.8 {
        away *= 0.99875;
        let camera = eye(away);
        let now = bench.drawn(away, 0.);
        for (old, new) in before.iter().zip(&now) {
            for (i, side) in (0..=64).flat_map(|i| [(i, 0), (i, 1)]) {
                let t = i as f32 / 64.;
                let [a, b] = [old, new].map(|blade| pixel(&camera, on_line(blade, t, side, 0.)));
                let moved = apart(a, b);
                assert!(moved < 0.05, "{moved} pixels at {t}, {away} m off");
            }
        }
        before = now;
    }
}
