//! The floor's plants as the card draws them, against their own curves.
use super::*;
use crate::forest::{
    landscape::placed,
    undergrowth::{blades, fern, UndergrowthInstance},
};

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

/// One blade as drawn: the two edges of each of its rows, from the plant's
/// foot, how far along the blade that is and how far up the plant.
struct Drawn {
    edges: Vec<[[f32; 3]; 2]>,
    along: Vec<f32>,
    rise: Vec<f32>,
}

impl Drawn {
    /// Its edge at `t`, along its straight pieces, in a gust of that `sway`.
    fn edge(&self, t: f32, side: usize, sway: f32) -> [f32; 3] {
        let k = self.along.partition_point(|&along| along < t).max(1);
        let k = k.min(self.along.len() - 1);
        let u = (t - self.along[k - 1]) / (self.along[k] - self.along[k - 1]);
        let [a, b] = [k - 1, k].map(|k| laid(self.edges[k][side], self.rise[k], sway));
        std::array::from_fn(|c| a[c] + (b[c] - a[c]) * u)
    }
}

struct Bench {
    gpu: Gpu,
    arena: ForestCurveArena,
    kind: blades::Kind,
    first: u32,
}

impl Bench {
    fn new(shape: (Vec<blades::Blade>, [f32; 2])) -> Option<Self> {
        Self::at(shape, 0.)
    }

    /// The plant stands `up` metres over the water.
    fn at(shape: (Vec<blades::Blade>, [f32; 2]), up: f32) -> Option<Self> {
        Self::leant(shape, up, [0.; 2])
    }

    /// And is turned and leant.
    fn leant(
        (shape, leaflets): (Vec<blades::Blade>, [f32; 2]),
        up: f32,
        [turn, lean]: [f32; 2],
    ) -> Option<Self> {
        let gpu = pollster::block_on(Gpu::request(None)).ok()?;
        let kind = blades::Kind {
            blades: shape,
            leaflets,
            fade: [58., 96.],
            mirrored: false,
        };
        let plant = UndergrowthInstance {
            pos_scale: [0., up, 0., 1.],
            rot_tint: [turn, lean, 0.5, 0.5],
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

    /// Draws the one plant for this eye, in a wind that lays it over by `sway`
    /// and by a creek or none; how many triangles it takes.
    fn draw(&mut self, eye: &Camera, sway: f32, creek: bool) -> u32 {
        let (gpu, arena) = (&self.gpu, &mut self.arena);
        loop {
            let runs = [(0..1, blades::STEPS)];
            let jobs = vec![self.kind.jobs(self.first, &runs, sway, creek)];
            arena.prepare_floor(gpu, jobs, eye, VIEW).unwrap();
            let mut encoder = gpu.encoder(&Default::default());
            arena.clear_cursor(&mut encoder);
            {
                let mut pass = encoder.begin_compute_pass(&Default::default());
                arena.dispatch(&mut pass);
            }
            arena.finish(&mut encoder);
            gpu.submit([encoder.finish()]);
            arena.submitted();
            let (triangles, again) = arena.read_drawn_triangles_blocking(gpu).unwrap();
            if !again {
                return triangles;
            }
        }
    }

    /// Its blades as drawn, those that have come.
    fn drawn(&mut self, eye: &Camera, sway: f32) -> Vec<Drawn> {
        self.draw(eye, sway, false);
        let (gpu, arena) = (&self.gpu, &self.arena);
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

        // A blade's triangles name its own points alone, those one after another.
        let mut ends: Vec<(u32, u32)> = Vec::new();
        for tri in indices.chunks_exact(3) {
            let (low, high) = (tri.iter().min().unwrap(), tri.iter().max().unwrap());
            match ends.last_mut() {
                Some((_, end)) if low <= end => *end = (*end).max(*high),
                _ => ends.push((*low, *high)),
            }
        }
        let point = |i: usize| &floats[i * FLOATS..(i + 1) * FLOATS];
        let place = |p: &[f32]| [p[0], p[1], p[2]];
        let blade = |&(low, high): &(u32, u32)| {
            let rows: Vec<&[f32]> = (low..=high).map(|i| point(i as usize)).collect();
            assert!(rows.iter().flat_map(|p| p.iter()).all(|f| f.is_finite()));
            let across = rows.iter().take_while(|p| p[8] == rows[0][8]).count();
            let (from, to) = (rows[0][8], rows[rows.len() - 1][8]);
            Drawn {
                edges: (rows.chunks(across))
                    .map(|row| [place(row[0]), place(row[row.len() - 1])])
                    .collect(),
                along: (rows.chunks(across))
                    .map(|row| (row[0][8] - from) / (to - from))
                    .collect(),
                rise: rows.chunks(across).map(|row| row[0][8]).collect(),
            }
        };
        assert!(ends.len() <= self.kind.blades.len());
        ends.iter().map(blade).collect()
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

/// Where the strongest gust holds a point `t` up its plant (`growth_push`).
fn laid(p: [f32; 3], t: f32, sway: f32) -> [f32; 3] {
    let bend = 1.2 * sway * t * t;
    let height = p[1];
    [
        p[0] + bend * height,
        p[1] - 0.4 * bend * bend * height,
        p[2],
    ]
}

fn plants() -> [(Vec<blades::Blade>, [f32; 2]); 2] {
    [blades::tuft(), blades::reed()].map(|shape| (shape, [0.; 2]))
}

/// What the picture holds; past its edge a pixel spans less.
fn seen(p: [f64; 2]) -> bool {
    p[0].abs() < 1280. && p[1].abs() < 720.
}

#[test]
fn a_drawn_blade_lies_within_half_a_pixel_of_its_curve() {
    for shape in plants() {
        let Some(mut bench) = Bench::new(shape) else {
            return;
        };
        let aways = [0.8, 1.5, 3., 10., 40.];
        for (away, sway) in aways.into_iter().flat_map(|away| [(away, 0.), (away, 0.3)]) {
            let camera = eye(away);
            let drawn = bench.drawn(&camera, sway);
            assert_eq!(drawn.len(), bench.kind.blades.len());
            for (blade, drawn) in bench.kind.blades.iter().zip(&drawn) {
                for (i, side) in (0..=256).flat_map(|i| [(i, 0), (i, 1)]) {
                    let t = i as f32 / 256.;
                    let knot = blade.at(t);
                    let wide = knot.side.iter().map(|c| c * c).sum::<f32>().sqrt();
                    let out = [-1., 1.][side] * knot.half / wide;
                    let own = std::array::from_fn(|c| knot.at[c] + out * knot.side[c]);
                    let own = pixel(&camera, laid(own, t, sway));
                    let off = apart(own, pixel(&camera, drawn.edge(t, side, sway)));
                    assert!(
                        !seen(own) || off < 0.5,
                        "{off} pixels off at {away} m, {sway}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_ferns_midribs_and_leaflets_lie_within_half_a_pixel_of_theirs() {
    let Some(mut bench) = Bench::new(fern::fern()) else {
        return;
    };
    let mut before = 0;
    for away in [40., 20., 10., 5., 3., 1.5] {
        let camera = eye(away);
        let drawn = bench.drawn(&camera, 0.);
        assert!(drawn.len() >= before, "{} at {away} m", drawn.len());
        before = drawn.len();
        // They come until the eye is some 2 m off; then all are whole.
        let whole = away < 2.;
        assert!(!whole || drawn.len() == bench.kind.blades.len());
        for (blade, drawn) in bench.kind.blades.iter().zip(&drawn) {
            let midrib = matches!(blade.part, blades::Part::Midrib { .. });
            for t in (0..=64).map(|i| i as f32 / 64.).filter(|_| whole || midrib) {
                let [a, b] = [0, 1].map(|side| drawn.edge(t, side, 0.));
                let line = std::array::from_fn(|c| 0.5 * (a[c] + b[c]));
                let own = pixel(&camera, blade.at(t).at);
                let off = apart(own, pixel(&camera, line));
                assert!(!seen(own) || off < 0.5, "{off} pixels off at {away} m");
            }
        }
    }
}

/// As the eye nears step by step no point of a drawn edge moves by more than
/// `most` pixels in one, in still air and while the strongest gust holds it.
fn nears(shape: (Vec<blades::Blade>, [f32; 2]), [far, near]: [f64; 2], most: f64) {
    let Some(mut bench) = Bench::new(shape) else {
        return;
    };
    for sway in [0., 0.3] {
        let mut away = far;
        let mut before = bench.drawn(&eye(away), sway);
        while away > near {
            away *= 0.99875;
            let camera = eye(away);
            let now = bench.drawn(&camera, sway);
            assert!(now.len() >= before.len());
            for (i, new) in now.iter().enumerate() {
                // One that just came did so out of its foot.
                let foot = &bench.kind.blades[i];
                let foot = laid(foot.at(0.).at, foot.rise[0], sway);
                // And just below the tip, where a new point leaves it.
                let ways = (0..=32).map(|k| k as f32 / 32.).chain([0.998]);
                for (t, side) in ways.flat_map(|t| [(t, 0), (t, 1)]) {
                    let old = before.get(i).map_or(foot, |old| old.edge(t, side, sway));
                    let moved = apart(pixel(&camera, old), pixel(&camera, new.edge(t, side, sway)));
                    assert!(
                        moved < most,
                        "blade {i} {moved} pixels at {t}, {away} m off, {sway}"
                    );
                }
            }
            before = now;
        }
    }
}

#[test]
fn no_blade_jumps_as_the_eye_nears() {
    nears((blades::tuft(), [0.; 2]), [12., 0.8], 0.05);
}

/// Its leaflets grow by some 0.1 pixel a step, out of the frond or the midrib.
#[test]
fn no_frond_or_leaflet_jumps_as_the_eye_nears() {
    nears(fern::fern(), [24., 1.5], 0.3);
}

/// How strongly the page's wind can bend a tuft, a reed and a fern: its slider
/// ends at one, and each kind takes this share of it (`root` in gpu.rs).
const STRONGEST: [f32; 3] = [0.55, 0.75, 0.22];

/// The most pixels a blade's drawn middle lies off its curve in that wind.
fn most_off(bench: &mut Bench, camera: &Camera, sway: f32) -> f64 {
    let drawn = bench.drawn(camera, sway);
    let blade = &bench.kind.blades[0];
    let off = |t: f32| {
        let own = held(blade, t, sway);
        let [a, b] = [0, 1].map(|side| drawn[0].edge(t, side, sway));
        let line = std::array::from_fn(|c| 0.5 * (a[c] + b[c]));
        // What stands before the near plane is not drawn.
        let shown = camera.position.z - f64::from(own[2]) > camera.near;
        let own = pixel(camera, own);
        (shown && seen(own)).then(|| apart(own, pixel(camera, line)))
    };
    let ways = (0..=2048).map(|i| i as f32 / 2048.);
    ways.filter_map(off).fold(0., f64::max)
}

/// Where the strongest gust holds a blade at `t`.
fn held(blade: &blades::Blade, t: f32, sway: f32) -> [f32; 3] {
    let rise = blade.rise[0] + (blade.rise[1] - blade.rise[0]) * t;
    laid(blade.at(t).at, rise, sway)
}

/// A hand from a blade, whose own bend brings it nearer than its ends are,
/// and in wind, which lays it before the eye.
#[test]
fn a_blade_before_the_eye_lies_within_half_a_pixel_of_its_curve() {
    let shapes = || plants().into_iter().chain([fern::fern()]).zip(STRONGEST);
    for i in [0, 1] {
        for ((blades, leaflets), strongest) in shapes() {
            let one = blades.into_iter().skip(i).take(1).collect();
            let Some(mut bench) = Bench::new((one, leaflets)) else {
                return;
            };
            let nears = [(0.5, 0.06), (0.75, 0.11), (0.9, 0.3), (0.94, 0.06)];
            for ((t, away), sway) in
                (nears.into_iter()).flat_map(|near| [0., 0.5, 1.].map(|w| (near, w * strongest)))
            {
                let [x, y, z] = held(&bench.kind.blades[0], t, sway).map(f64::from);
                let camera = Camera {
                    position: Vec3::new(x, y, z + away),
                    target: Vec3::new(x, y, z),
                    ..eye(1.)
                };
                let off = most_off(&mut bench, &camera, sway);
                assert!(off < 0.5, "{off} pixels off by {t}, {sway}");
            }
        }
    }
}

/// The wind had stopped at the height of the plant's foot, which put a corner
/// into a frond that hangs below it.
#[test]
fn a_frond_that_hangs_below_its_foot_has_no_corner_in_wind() {
    let (blades, leaflets) = fern::fern();
    let one = blades.into_iter().take(1).collect();
    let Some(mut bench) = Bench::new((one, leaflets)) else {
        return;
    };
    let camera = Camera {
        position: Vec3::new(-0.159124, 0., 0.730532),
        target: Vec3::new(-0.159124, 0., 0.),
        ..eye(1.)
    };
    let off = most_off(&mut bench, &camera, STRONGEST[2]);
    assert!(off < 0.5, "{off} pixels off");
}

/// A frond's midrib against a long lens asks for more pieces than a
/// count holds: it gets as many as that does, and no others' triangles.
#[test]
fn a_blade_never_takes_more_triangles_than_its_count_holds() {
    let (blades, leaflets) = fern::fern();
    let one = blades.into_iter().take(1).collect();
    let Some(mut bench) = Bench::new((one, leaflets)) else {
        return;
    };
    let [x, y, z] = bench.kind.blades[0].at(0.5).at.map(f64::from);
    let camera = Camera {
        position: Vec3::new(x, y, z + 0.006),
        target: Vec3::new(x, y, z),
        field_of_view: 4.,
        near: 1e-4,
        far: 500.,
    };
    assert_eq!(bench.draw(&camera, 0., false), 65_534);
    assert_eq!(bench.drawn(&camera, 0.).len(), 1);
}

/// The card leans and turns a plant as its placing does.
#[test]
fn a_leant_plant_stands_as_it_was_placed() {
    let turned = [0.7f32, 0.4];
    let Some(mut bench) = Bench::leant((blades::reed(), [0.; 2]), 0., turned) else {
        return;
    };
    let drawn = bench.drawn(&eye(3.), 0.);
    for (blade, drawn) in bench.kind.blades.iter().zip(&drawn) {
        let line = |t: f32| [0, 1].map(|side| drawn.edge(t, side, 0.));
        for t in [0., 1.] {
            let own = blade.at(t).at.map(f64::from);
            let own = placed(own, [0.; 3], 1., turned.map(f64::from));
            let [a, b] = line(t);
            let off = (0..3).map(|c| (f64::from(0.5 * (a[c] + b[c])) - own[c]).powi(2));
            assert!(off.sum::<f64>().sqrt() < 1e-4, "at {t}");
        }
    }
}

/// By a creek too, for its image there stands behind the eye as well.
#[test]
fn a_plant_behind_the_eye_takes_no_triangle() {
    let Some(mut bench) = Bench::new((blades::reed(), [0.; 2])) else {
        return;
    };
    let behind = Camera {
        target: Vec3::new(0., 0.4, 8.),
        ..eye(4.)
    };
    for creek in [false, true] {
        assert!(bench.draw(&eye(4.), 0., creek) > 0);
        assert_eq!(bench.draw(&behind, 0., creek), 0);
    }
}

/// Looking down at the water from its bank: the plant stands above the picture,
/// its image in it.
#[test]
fn a_plant_seen_in_the_creek_alone_is_drawn_for_it() {
    let Some(mut bench) = Bench::at((blades::reed(), [0.; 2]), 3.) else {
        return;
    };
    let camera = Camera {
        position: Vec3::new(0., 4., 12.),
        target: Vec3::new(0., -5., 0.),
        ..eye(1.)
    };
    assert_eq!(bench.draw(&camera, 0., false), 0);
    assert!(bench.draw(&camera, 0., true) > 0);
}
