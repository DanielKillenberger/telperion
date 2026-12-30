//! The floor's plants as curves: each kind's blades by their knots, and its
//! plants behind them, in the rows the wood's curves have
//! (`shaders/forest_blade.wgsl`).
use std::{f32::consts::TAU, ops::Range};

use super::{mesh::cross, UndergrowthInstance};
use crate::forest::{
    curve_arena::{CurveJobGpu, CurvePointGpu},
    reflection::WATER_PLANE,
};

/// Bit 30 of a job's first point says that it is of plants.
const BLADE_JOB: u32 = 1 << 30;
const CREEK_JOB: u32 = 1 << 31;
/// The knots along a strand.
const KNOTS: usize = 5;

/// Where a blade is at one of the even steps along it: half as wide as it is
/// there, and which way.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::forest) struct Knot {
    pub at: [f32; 3],
    pub half: f32,
    pub side: [f32; 3],
}

/// What a blade is of its plant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::forest) enum Part {
    /// All there is of it: a strand of grass.
    Whole,
    /// A frond's midrib, `radius` thick where it starts, as wide as its
    /// leaflets reach until these stand apart.
    Midrib { radius: f32 },
    /// A leaflet, which `comes` first or second as the eye nears.
    Leaflet { comes: u8 },
}

/// The pixels a frond's pairs must stand apart for more of them to come.
const PAIR_PIXELS: f32 = 8.0;
/// How much an edge's bend counts beside the middle line's: it may lie a pixel
/// off where that lies a third.
const EDGE: f32 = 0.35;
/// The steps leaflets come in: every second pair, and then those between.
pub(in crate::forest) const STEPS: usize = 2;

/// A curve with a width along it and a fold across it.
#[derive(Debug)]
pub(in crate::forest) struct Blade {
    /// Three or more.
    pub knots: Vec<Knot>,
    /// How deep its fold is, over half its width.
    pub fold: f32,
    /// How far up the plant it stands and its shade, from its foot to its tip.
    pub rise: [f32; 2],
    pub hint: [f32; 2],
    pub part: Part,
}

/// The knot past the end `a` of a line whose next are `b` and `c`: it bends on
/// as it came.
fn past(a: &Knot, b: &Knot, c: &Knot) -> Knot {
    let each =
        |a: [f32; 3], b: [f32; 3], c: [f32; 3]| std::array::from_fn(|k| 3.0 * (a[k] - b[k]) + c[k]);
    Knot {
        at: each(a.at, b.at, c.at),
        half: 3.0 * (a.half - b.half) + c.half,
        side: each(a.side, b.side, c.side),
    }
}

impl Blade {
    /// The curve through the knots at `t`, 0 to 1: `blade_at` of the shader.
    pub(in crate::forest) fn at(&self, t: f32) -> Knot {
        let knots = &self.knots;
        let last = knots.len() - 1;
        let way = t.clamp(0.0, 1.0) * last as f32;
        let i = (way as usize).min(last - 1);
        let u = way - i as f32;
        let (a, b) = (knots[i], knots[i + 1]);
        let before = match i {
            0 => past(&a, &b, &knots[2]),
            _ => knots[i - 1],
        };
        let after = knots.get(i + 2).copied();
        let after = after.unwrap_or_else(|| past(&b, &a, &before));
        let w = [
            0.5 * ((2.0 - u) * u - 1.0) * u,
            0.5 * ((3.0 * u - 5.0) * u * u + 2.0),
            0.5 * ((4.0 - 3.0 * u) * u + 1.0) * u,
            0.5 * (u - 1.0) * u * u,
        ];
        let four = [before, a, b, after];
        let sum = |part: &dyn Fn(&Knot) -> f32| (0..4).map(|k| part(&four[k]) * w[k]).sum::<f32>();
        Knot {
            at: std::array::from_fn(|k| sum(&|knot| knot.at[k])),
            half: sum(&|knot| knot.half).max(0.0),
            side: std::array::from_fn(|k| sum(&|knot| knot.side[k])),
        }
    }

    /// The greatest second derivative of its middle line, and of its edges as
    /// far as `EDGE` counts them: a chord over `1 / n` of the middle line lies
    /// this over `8 n²` off at most.
    pub(in crate::forest) fn bend(&self) -> f32 {
        const SAMPLES: usize = 64;
        let h = 1.0 / SAMPLES as f32;
        let line = |i: usize, out: f32| -> [f32; 3] {
            let knot = self.at(i as f32 * h);
            std::array::from_fn(|k| knot.at[k] + out * knot.half * knot.side[k])
        };
        let mut most = 0.0f32;
        // A frond's edge stands for its leaflets' tips: its midrib alone counts.
        let lines: &[f32] = match self.part {
            Part::Midrib { .. } => &[0.0],
            _ => &[-1.0, 0.0, 1.0],
        };
        for &out in lines {
            let share = if out == 0.0 { 1.0 } else { EDGE };
            for i in 1..SAMPLES {
                let [a, b, c] = [line(i - 1, out), line(i, out), line(i + 1, out)];
                let off = (0..3).map(|k| (a[k] - 2.0 * b[k] + c[k]).powi(2));
                most = most.max(share * off.sum::<f32>().sqrt() / (h * h));
            }
        }
        most
    }
}

/// One kind of plant, as its blades have it.
pub(in crate::forest) struct Kind {
    /// Its leaflets last, in the order they come.
    pub blades: Vec<Blade>,
    /// How far apart a frond's pairs of leaflets stand and how wide one is, in
    /// metres; nothing where it has none.
    pub leaflets: [f32; 2],
    /// Metres off at which a plant begins to shrink, and at which it is gone.
    pub fade: [f32; 2],
    /// Whether it stands in the creek's mirror, whose eye sees others.
    pub mirrored: bool,
}

impl Kind {
    /// How far a plant of scale one reaches from its foot.
    pub(in crate::forest) fn reach(&self) -> f32 {
        let away = |knot: &Knot| knot.at.iter().map(|c| c * c).sum::<f32>().sqrt() + knot.half;
        let knots = self.blades.iter().flat_map(|blade| &blade.knots);
        knots.map(away).fold(0.0, f32::max)
    }

    /// How many of its blades are drawn while no more than `steps` of its
    /// leaflets' have come.
    fn drawn(&self, steps: usize) -> u32 {
        let shown = |blade: &&Blade| match blade.part {
            Part::Leaflet { comes } => usize::from(comes) < steps,
            _ => true,
        };
        self.blades.iter().filter(shown).count() as u32
    }

    /// The most steps of leaflets any plant has `away` metres off, up to
    /// `most` in scale, where a metre at one spans `pixels`.
    pub(in crate::forest) fn steps(&self, away: f32, most: f32, pixels: f32) -> usize {
        let near = (away - self.reach() * most).max(0.05);
        let apart = self.leaflets[0] * most * pixels / near;
        let come = |step: &usize| apart * (1 << (STEPS - 1 - step)) as f32 > PAIR_PIXELS;
        (0..STEPS).filter(come).count()
    }

    /// The kind's own rows and then `plants`, a row each, and where these
    /// start. A row for each step of the leaflets comes first, which tells how
    /// many blades it draws.
    pub(in crate::forest) fn rows(
        &self,
        plants: &[UndergrowthInstance],
    ) -> (Vec<CurvePointGpu>, u32) {
        let f = f32::to_bits;
        let count = self.blades.len() as u32;
        let [near, far] = self.fade.map(f);
        let [apart, wide] = self.leaflets.map(f);
        let water = f(WATER_PLANE as f32);
        let first = STEPS as u32 + 1;
        let kind = |steps| {
            let (drawn, reach) = (self.drawn(steps), f(self.reach()));
            [first, drawn, near, far, reach, water, apart, wide]
        };
        let mut rows: Vec<CurvePointGpu> = (0..=STEPS).map(kind).collect();
        let mut knots = first + count;
        for blade in &self.blades {
            let (rise, hint) = (blade.rise.map(f), blade.hint.map(f));
            let length = blade.knots.len() as u32;
            let part = match blade.part {
                Part::Whole => 0,
                Part::Midrib { .. } => 1,
                Part::Leaflet { comes } => 2 + u32::from(comes),
            };
            rows.push([
                knots,
                length | part << 8,
                f(blade.bend()),
                f(blade.fold),
                rise[0],
                rise[1],
                hint[0],
                hint[1],
            ]);
            knots += length;
        }
        for blade in &self.blades {
            let radius = match blade.part {
                Part::Midrib { radius } => radius,
                _ => 0.0,
            };
            for Knot { at, half, side } in &blade.knots {
                let [x, y, z] = at.map(f);
                let [sx, sy, sz] = side.map(f);
                rows.push([x, y, z, f(*half), sx, sy, sz, f(radius)]);
            }
        }
        rows.extend(plants.iter().map(|plant| {
            let [x, y, z, scale] = plant.pos_scale.map(f);
            let [yaw, lean, shade, tint] = plant.rot_tint.map(f);
            [x, y, z, scale, yaw, lean, shade, tint]
        }));
        (rows, knots)
    }

    /// A job for each of the `runs` of plants, which start at row `first`, with
    /// as many steps of leaflets as each names, and how many blades they are
    /// of. The wind lays a tip over by `sway` of its height; `creek` is whether
    /// there is one that mirrors them.
    pub(in crate::forest) fn jobs(
        &self,
        first: u32,
        runs: &[(Range<u32>, usize)],
        sway: f32,
        creek: bool,
    ) -> (Vec<CurveJobGpu>, u32) {
        let mark = if creek {
            BLADE_JOB | CREEK_JOB
        } else {
            BLADE_JOB
        };
        let mut blades = 0;
        let jobs = runs.iter().map(|(run, steps)| {
            let job = CurveJobGpu {
                first_seg: sway.to_bits(),
                seg_count: run.len() as u32 * self.drawn(*steps),
                out_offset: blades,
                tree_id: *steps as u32,
                first_point: mark | (first + run.start),
            };
            blades += job.seg_count;
            job
        });
        (jobs.collect(), blades)
    }
}

/// A value in 0..1 from an index and a salt, the same on every machine.
pub(in crate::forest) fn jitter(i: u32, salt: u32) -> f32 {
    let mut h = i.wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    (h >> 8) as f32 / 16_777_216.0
}

fn length(v: [f32; 3]) -> f32 {
    v.iter().map(|c| c * c).sum::<f32>().sqrt()
}

/// One arched, tapering strand: where it leaves the root, which way it
/// leans, how tall it stands and how far it reaches out.
struct Strand {
    yaw: f32,
    offset: f32,
    reach: f32,
    height: f32,
    width: f32,
    embed: f32,
    hint: f32,
}

impl Strand {
    fn blade(&self) -> Blade {
        let (dz, dx) = self.yaw.sin_cos();
        let knot = |k: usize| {
            let t = k as f32 / (KNOTS - 1) as f32;
            let r = self.offset + self.reach * t.powf(1.6);
            let dr = self.reach * 1.6 * t.max(1e-3).powf(0.6);
            let dy = self.height * (1.6 - 1.2 * t);
            // It twists away from the plane it leaves the root in.
            let along = [dx * dr, dy, dz * dr];
            let across = cross([-dz, 0.0, dx], along).map(|c| c / length(along).max(1e-9));
            let twist = (self.hint - 0.85) * 5.0 * t;
            let side = [
                -dz + across[0] * twist,
                across[1] * twist,
                dx + across[2] * twist,
            ];
            let wide = length(side);
            Knot {
                at: [
                    dx * r,
                    self.embed + self.height * (1.6 * t - 0.6 * t * t),
                    dz * r,
                ],
                half: 0.5 * self.width * (1.0 - t).powf(0.8) * wide,
                side: side.map(|c| c / wide),
            }
        };
        Blade {
            knots: (0..KNOTS).map(knot).collect(),
            fold: 0.35,
            rise: [0.0, 1.0],
            hint: [0.8 * self.hint, 1.1 * self.hint],
            part: Part::Whole,
        }
    }
}

/// A meadow tuft: five slender arched strands fanned round the root, 0.30 to
/// 0.50 m tall and reaching about 0.36 m out.
pub(in crate::forest) fn tuft() -> Vec<Blade> {
    let strand = |i| Strand {
        yaw: TAU * (i as f32 + 0.65 * jitter(i, 1)) / 5.0,
        offset: 0.03 + 0.06 * jitter(i, 2),
        reach: 0.08 + 0.28 * jitter(i, 3),
        height: 0.24 + 0.31 * jitter(i, 4),
        width: 0.026 + 0.012 * jitter(i, 5),
        embed: -0.05,
        hint: 0.7 + 0.3 * jitter(i, 6),
    };
    (0..5).map(|i| strand(i).blade()).collect()
}

/// A reed clump: three upright culms surrounded by two splayed basal leaves,
/// clustered within about 0.22 m.
pub(in crate::forest) fn reed() -> Vec<Blade> {
    let strand = |i| Strand {
        yaw: TAU * (i as f32 + 0.8 * jitter(i, 11)) / 5.0,
        offset: 0.03 + 0.11 * jitter(i, 12),
        reach: if i < 3 { 0.08 } else { 0.32 } + 0.08 * jitter(i, 13),
        height: if i < 3 { 1.04 } else { 0.4 } + 0.33 * jitter(i, 14),
        width: 0.024 + 0.008 * jitter(i, 15),
        embed: -0.08,
        hint: 0.7 + 0.3 * jitter(i, 16),
    };
    (0..5).map(|i| strand(i).blade()).collect()
}
