//! Is deep shade as dark as it should be? What shows from the edge of the
//! hectare, lit by exact rays: once by the light that comes straight from
//! sun, sky and ground, as the renderers do it, and once with every bounce
//! from leaf to leaf. Beside it, the share of the sky the sums give there.
use super::{
    export,
    scene::{self, Spec, NAMES, SPECIES},
    trace::{Hit, Wood, OFF_M},
};
use serde_json::Value;
use std::{fmt::Write, fs, path::Path, time::Instant};
use telperion_core::math::Vec3;

/// Where the walk into the forest stands with 20 m to go, and where it looks.
const EYE: Vec3 = Vec3::new(-63.1, -3.0, 69.8);
const AHEAD: Vec3 = Vec3::new(-15.9, 6.0, 23.7);
const REACH_M: f64 = 75.0;
const LOOKS: u64 = 9000;
const PATHS: u64 = 384;
const BOUNCES: usize = 8;
/// As tree-light.wgsl takes the ground to be on the whole.
const GROUND: [f64; 3] = [0.27, 0.24, 0.20];
/// Metres the sums' light is known beside their box.
const BESIDE: f64 = 32.0;

type Colour = [f64; 3];

fn times(a: Colour, b: Colour) -> Colour {
    std::array::from_fn(|c| a[c] * b[c])
}

/// A float of 16 bits, not negative.
fn unhalved(v: u16) -> f32 {
    match v >> 10 {
        0 => f32::from(v) / 16_777_216.0,
        _ => f32::from_bits((u32::from(v) << 13) + (112 << 23)),
    }
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(1);
        (scene::splitmix64(self.0) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A way out of a matt surface, as often as light takes it.
    fn way(&mut self, n: Vec3) -> Vec3 {
        let (z, a) = (2.0 * self.roll() - 1.0, std::f64::consts::TAU * self.roll());
        let r = (1.0 - z * z).sqrt();
        (n * (1.0 + 1e-9) + Vec3::new(r * a.cos(), r * a.sin(), z)).normalized()
    }
}

/// The sums' own share of the light at a place, as the card worked it out.
struct Within {
    size: [usize; 3],
    row: usize,
    low: [f64; 3],
    texels: Vec<u16>,
}

impl Within {
    fn read(dir: &Path, about: &Value, low: [f64; 3]) -> Result<Self, String> {
        let bytes = fs::read(dir.join("within.half")).map_err(|e| e.to_string())?;
        let number = |v: &Value| v.as_u64().unwrap_or(0) as usize;
        Ok(Self {
            size: std::array::from_fn(|k| number(&about["size"][k])),
            row: number(&about["row"]) / 2,
            low,
            texels: bytemuck::pod_collect_to_vec(&bytes),
        })
    }

    /// The share of the sun, of the sky and of the light from below.
    fn at(&self, p: Vec3) -> [f64; 3] {
        let at = [
            p.x - self.low[0] + BESIDE,
            p.y - self.low[1],
            p.z - self.low[2] + BESIDE,
        ];
        let mut out = [0.0; 3];
        for i in 0..8 {
            let (mut place, mut weight) = ([0usize; 3], 1.0);
            for k in 0..3 {
                let v = at[k].clamp(0.0, self.size[k] as f64 - 1.001);
                let up = i >> k & 1;
                place[k] = v as usize + up;
                weight *= if up == 1 { v.fract() } else { 1.0 - v.fract() };
            }
            let first = (place[2] * self.size[1] + place[1]) * self.row + place[0] * 4;
            for (c, o) in out.iter_mut().enumerate() {
                *o += weight * f64::from(unhalved(self.texels[first + c]));
            }
        }
        [(-out[0]).exp(), out[1], out[2]]
    }
}

struct Light<'a> {
    wood: &'a Wood,
    through: [Colour; 4],
    sun: Vec3,
    /// The ground's height over the middle, and its slopes along x and z.
    plane: [f64; 3],
}

enum Met {
    Sky,
    Ground(Vec3),
    Tree(Vec3, Hit),
}

impl Light<'_> {
    fn meet(&self, from: Vec3, d: Vec3) -> Met {
        let [h, a, b] = self.plane;
        let fall = d.y - a * d.x - b * d.z;
        let ground = (h + a * from.x + b * from.z - from.y) / fall;
        let ground = if fall < 0.0 && ground > 0.0 {
            ground
        } else {
            1e9
        };
        match self.wood.meet(from, d, false) {
            Some(hit) if hit.at < ground => Met::Tree(from + d * hit.at, hit),
            _ if ground < 1e8 => Met::Ground(from + d * ground),
            _ => Met::Sky,
        }
    }

    fn free(&self, from: Vec3) -> bool {
        self.wood.meet(from, self.sun, true).is_none()
    }

    /// The face a ray came to: its normal there, its colour, what passes.
    fn sheet(&self, hit: &Hit, d: Vec3) -> (Vec3, Colour, Colour) {
        let front = hit.normal.dot(d) < 0.0;
        let n = if front { hit.normal } else { hit.normal * -1.0 };
        let paint = &self.wood.paint;
        let s = hit.species;
        match (hit.leaf, front || hit.closed) {
            (false, _) => (n, paint.bark[s], [0.0; 3]),
            (true, true) => (n, paint.front[s], self.through[s]),
            (true, false) => (n, paint.back[s], self.through[s]),
        }
    }

    /// Follows one path back from a surface. Adds the sun's and the sky's
    /// light, as a share of what lies open to them, by how many times it met
    /// a tree on its way.
    fn follow(
        &self,
        mut at: Vec3,
        first: Hit,
        mut d: Vec3,
        dice: &mut Dice,
        out: &mut [[Colour; 2]],
    ) {
        let mut hit = Some(first);
        let mut met = 0;
        let mut left = [1.0; 3];
        loop {
            let (n, face, through) = match &hit {
                Some(hit) => {
                    met += 1;
                    self.sheet(hit, d)
                }
                None => (Vec3::new(0.0, 1.0, 0.0), GROUND, [0.0; 3]),
            };
            let (beyond, facing) = (through != [0.0; 3], n.dot(self.sun));
            let side = if facing > 0.0 { 1.0 } else { -1.0 };
            if (side > 0.0 || beyond) && self.free(at + n * (OFF_M * side)) {
                let own = if side > 0.0 { face } else { through };
                (0..3).for_each(|c| out[met - 1][0][c] += left[c] * own[c] * facing.abs());
            }
            let passes = beyond && dice.roll() < 0.5;
            let twice = if beyond { 2.0 } else { 1.0 };
            let own = if passes { through } else { face };
            left = times(left, own.map(|v| v * twice));
            let n = if passes { n * -1.0 } else { n };
            d = dice.way(n);
            match self.meet(at + n * OFF_M, d) {
                Met::Sky => {
                    if d.y > 0.0 {
                        (0..3).for_each(|c| out[met - 1][1][c] += left[c]);
                    }
                    return;
                }
                Met::Ground(p) => (at, hit) = (p, None),
                Met::Tree(p, h) => (at, hit) = (p, Some(h)),
            }
            if hit.is_some() && met == BOUNCES {
                return;
            }
        }
    }
}

/// The mean height of the ground and its slopes: the trees stand evenly.
fn plane(specs: &[Spec]) -> [f64; 3] {
    let n = specs.len() as f64;
    let sum = |f: &dyn Fn(&Spec) -> f64| specs.iter().map(f).sum::<f64>();
    let slope = |f: &dyn Fn(&Spec) -> f64| sum(&|s| f(s) * s.pos.y) / sum(&|s| f(s) * f(s));
    [
        sum(&|s| s.pos.y) / n,
        slope(&|s| s.pos.x),
        slope(&|s| s.pos.z),
    ]
}

pub fn run(ground: &str, dir: &Path, out: &Path) -> Result<(), String> {
    let start = Instant::now();
    let mut specs = scene::specs(20, 20);
    let heights = export::roots(ground, specs.len())?;
    (specs.iter_mut().zip(&heights)).for_each(|(s, &h)| s.pos.y = h);
    let plane = plane(&specs);
    specs.retain(|s| (s.pos - EYE).length() < REACH_M);
    let wood = Wood::of(&specs)?;
    println!(
        "{} trees in {:.0} s",
        specs.len(),
        start.elapsed().as_secs_f64()
    );

    let text = fs::read_to_string(dir.join("within.json")).map_err(|e| e.to_string())?;
    let about: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
    let three = |v: &Value| std::array::from_fn(|k| v[k].as_f64().unwrap_or(0.0));
    let within = Within::read(dir, &about, three(&about["low"]))?;
    let [x, y, z] = three(&about["sun"]);
    let light = Light {
        wood: &wood,
        through: std::array::from_fn(|s| {
            export::through(&SPECIES[s].parameters().drawn_material())
        }),
        sun: Vec3::new(x, y, z).normalized(),
        plane,
    };
    let row = |i: u64| {
        let mut dice = Dice(i << 32);
        let ahead = (AHEAD - EYE).normalized();
        let right = ahead.cross(Vec3::new(0.0, 1.0, 0.0)).normalized();
        let up = right.cross(ahead);
        let d = (ahead + right * (1.2 * dice.roll() - 0.6) + up * (0.8 * dice.roll() - 0.3))
            .normalized();
        let Met::Tree(at, hit) = light.meet(EYE, d) else {
            return String::new();
        };
        let mut sums = [[[0.0; 3]; 2]; BOUNCES];
        for _ in 0..PATHS {
            light.follow(at, hit, d, &mut dice, &mut sums);
        }
        let (n, face, through) = light.sheet(&hit, d);
        let rise = 0.5 + 0.5 * n.y;
        let share = within.at(at);
        let mut line = format!("{},{},{:.2}", NAMES[hit.species], hit.leaf, hit.at);
        // The sums' word for the sky and the ground's light on this sheet.
        for v in [share[0], share[1], share[2], rise, face[1], through[1]] {
            let _ = write!(line, ",{v:.5}");
        }
        for source in 0..2 {
            for c in 0..3 {
                let of = |b: usize| sums[b][source][c] / PATHS as f64;
                let more: f64 = (1..BOUNCES).map(of).sum();
                let _ = write!(line, ",{:.6},{:.6}", of(0), more);
            }
        }
        line + "\n"
    };
    let threads = 4;
    let row = &row;
    let lines: Vec<String> = std::thread::scope(|s| {
        let of = |t| s.spawn(move || (t..LOOKS).step_by(threads).map(row).collect::<String>());
        let all: Vec<_> = (0..threads as u64).map(of).collect();
        all.into_iter()
            .map(|t| t.join().expect("a tracing thread"))
            .collect()
    });
    fs::write(out, lines.concat()).map_err(|e| e.to_string())?;
    println!("{:.0} s in all", start.elapsed().as_secs_f64());
    Ok(())
}
