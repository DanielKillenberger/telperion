//! mote's fields on the processor: where mountains lie, where it is dry, where
//! snow lies and how rocky it is.
//!
//! Ported from mote at 30d4bf3f0 (`src/shaders/field.wgsl`, `common.wgsl`),
//! MIT License, Copyright (c) 2026 3merillon; the licence is `MOTE-LICENSE`
//! beside this file. Sums stay in 32 bits and in the shader's order, so that
//! both give the same planet (`tests.rs`).

/// Of the world, metres.
pub const RADIUS: f64 = 6_371_000.0;
/// Places are whole numbers of these, metres, and a small rest.
pub const STEP: f32 = 0.00390625;

/// A place as mote keeps it: steps from the middle of the world, and metres beyond.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub at: [i32; 3],
    pub rest: [f32; 3],
}

impl Spot {
    /// From metres, measured from the middle of the world.
    pub fn new(p: [f64; 3]) -> Self {
        let step = f64::from(STEP);
        let at = p.map(|v| (v / step).floor());
        Self {
            at: at.map(|v| v as i32),
            rest: [0, 1, 2].map(|k| (p[k] - at[k] * step) as f32),
        }
    }

    fn metres(self) -> [f32; 3] {
        [0, 1, 2].map(|k| self.at[k] as f32 * STEP + self.rest[k])
    }

    /// The sine of the latitude; the world's axis is y.
    pub fn sine_latitude(self) -> f32 {
        let p = self.metres();
        p[1] / (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt()
    }
}

pub fn smoothstep(low: f32, high: f32, x: f32) -> f32 {
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a * (1.0 - t) + b * t
}

pub fn hash(x: u32) -> u32 {
    let v = x.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let w = ((v >> ((v >> 28) + 4)) ^ v).wrapping_mul(277_803_737);
    (w >> 22) ^ w
}

/// 0 to 1, from a hash.
pub fn unit(h: u32) -> f32 {
    (h >> 8) as f32 / 16_777_216.0
}

pub fn corner_hash(c: [i32; 3], seed: u32) -> u32 {
    hash(
        (c[0] as u32).wrapping_mul(73_856_093)
            ^ (c[1] as u32).wrapping_mul(19_349_663)
            ^ (c[2] as u32).wrapping_mul(83_492_791)
            ^ seed.wrapping_mul(2_654_435_761),
    )
}

/// The slope a corner's hash stands for, along `f`.
fn slope(h: u32, f: [f32; 3]) -> f32 {
    let k = h % 12;
    let u = if k < 8 { f[0] } else { f[1] };
    let v = if k < 4 { f[1] } else { f[2] };
    let sign = |bit: u32, x: f32| if h & bit != 0 { -x } else { x };
    sign(16, u) + sign(32, v)
}

/// Gradient noise at fraction `f` of a cell whose eight corners hash to
/// `corner(x, y, z)`, about -0.9 to 0.9.
pub fn noise(corner: impl Fn(usize, usize, usize) -> u32, f: [f32; 3]) -> f32 {
    let w = f.map(|f| f * f * f * (f * (f * 6.0 - 15.0) + 10.0));
    let along = |y: usize, z: usize| {
        let (fy, fz) = (f[1] - y as f32, f[2] - z as f32);
        let a = slope(corner(0, y, z), [f[0], fy, fz]);
        let b = slope(corner(1, y, z), [f[0] - 1.0, fy, fz]);
        mix(a, b, w[0])
    };
    let near = mix(along(0, 0), along(1, 0), w[1]);
    let far = mix(along(0, 1), along(1, 1), w[1]);
    mix(near, far, w[2])
}

/// Noise whose waves are 2^`bits` steps long.
pub fn noise_in(s: Spot, bits: u32, seed: u32) -> f32 {
    let wave = (1u32 << bits) as f32 * STEP;
    let shift = [0.618_f32, 0.414, 0.732].map(|k| (seed as f32 * k).fract());
    let f = [0, 1, 2].map(|k| {
        let inside = (s.at[k] & ((1 << bits) - 1)) as f32 * STEP + s.rest[k];
        inside / wave + shift[k]
    });
    let whole = f.map(f32::floor);
    let cell = [0, 1, 2].map(|k| (s.at[k] >> bits) + whole[k] as i32);
    let corner = |x: usize, y: usize, z: usize| {
        corner_hash(
            [cell[0] + x as i32, cell[1] + y as i32, cell[2] + z as i32],
            seed,
        )
    };
    noise(corner, [0, 1, 2].map(|k| f[k] - whole[k]))
}

/// 0 on the plains, 1 in the mountains, in waves of 33 km and more.
pub fn relief(s: Spot) -> f32 {
    let sum = noise_in(s, 27, 11) + 0.5 * noise_in(s, 25, 12) + 0.35 * noise_in(s, 23, 15);
    smoothstep(0.02, 0.40, sum + 0.04)
}

/// The part of mote's dryness that does not hang on the latitude.
pub fn dry_noise(s: Spot) -> f32 {
    noise_in(s, 28, 13) + 0.5 * noise_in(s, 24, 14)
}

/// mote's dry belt at a latitude, given as its sine.
pub fn dry_belt(sine: f32) -> f32 {
    let belt = (sine.abs() - 0.40) / 0.22;
    0.35 * (-belt * belt).exp()
}

/// How dry a place is before it is cut to 0 to 1: at 0 mote's sand begins, at 0.3 all is sand.
pub fn dryness(noise: f32, belt: f32) -> f32 {
    noise + belt - 0.12
}

/// 0 to 1: how far sand covers level ground outside the mountains.
#[cfg(test)]
pub fn arid(s: Spot) -> f32 {
    smoothstep(0.0, 0.3, dryness(dry_noise(s), dry_belt(s.sine_latitude())))
}

/// How rocky a place is, 0 to 1, in waves of 16 and 8 m.
pub fn rockiness(s: Spot, relief: f32) -> f32 {
    let sum = noise_in(s, 12, 91) + 0.4 * noise_in(s, 11, 92) + 0.4 * (relief - 0.4);
    smoothstep(-0.05, 0.30, sum)
}

/// mote's snow: white begins at 0.8 and is whole at 1.05.
pub fn snow(sine: f32, high: f32) -> f32 {
    high / 3200.0 + polar_snow(sine)
}

pub fn polar_snow(sine: f32) -> f32 {
    1.5 * smoothstep(0.60, 1.0, sine.abs())
}
