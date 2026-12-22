//! mote's ground on the processor: a pyramid of bricks, each its parent made
//! finer without error plus one octave of detail. Ported from `refine.wgsl`
//! and `field.wgsl` (see `mote.rs` for the licence). Loose stones and the
//! ledges of layered rock, which begin at cells of 4 m, are left out.
use super::mote::{self, corner_hash, mix, noise, relief, rockiness, Spot, RADIUS};
use std::{collections::HashMap, rc::Rc};

const SIDE: usize = 19;
const CELLS: i32 = 16;
const ROOT_CELL: f64 = 262_144.0;
/// A brick of level 0 is 2^30 steps wide.
const ROOT_BITS: u32 = 30;
/// Mountains stand on land that this level lifts.
const LIFTED: u32 = 6;
/// Cells of 8 m: the last level before stones and ledges.
pub const FINEST: u32 = 15;
/// Bricks up to this level are few and stay; finer ones are let go together
/// once this many are kept, 27 KB each.
const COARSE: u32 = 4;
const KEPT: usize = 6000;

pub fn cell_size(level: u32) -> f64 {
    ROOT_CELL / f64::from(1u32 << level)
}

/// The weights of a cubic B-spline at lattice points -1 to 17, in the brick's own cells.
type Brick = Vec<f32>;
type Key = (u32, [i32; 3]);

#[derive(Default)]
pub struct Ground {
    coarse: HashMap<Key, Rc<Brick>>,
    fine: HashMap<Key, Rc<Brick>>,
}

/// Where the ground lies in one direction from the middle of the world.
#[derive(Clone, Copy, Debug)]
pub struct Surface {
    /// Metres above the round world.
    pub height: f64,
    pub normal: [f64; 3],
}

fn index(x: usize, y: usize, z: usize) -> usize {
    x + SIDE * (y + SIDE * z)
}

/// As a cast to a 16-bit float rounds.
fn nearest_half(v: f32) -> f32 {
    let e = (((v.to_bits() >> 23) & 0xff) as i32 - 127).max(-14);
    let step = f32::from_bits(((e - 10 + 127) as u32) << 23);
    (v / step).round_ties_even() * step
}

fn sphere() -> impl Fn([f32; 3]) -> f32 {
    |p| (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt() - RADIUS as f32
}

fn root(at: [i32; 3]) -> Brick {
    let (high, c) = (sphere(), ROOT_CELL as f32);
    let mut out = vec![0.0; SIDE * SIDE * SIDE];
    for z in 0..SIDE {
        for y in 0..SIDE {
            for x in 0..SIDE {
                let i = [x, y, z].map(|v| v as i32 - 1);
                let g = [0, 1, 2].map(|k| (at[k] * CELLS + i[k]) as f32 * c);
                let mut around = 0.0;
                for k in 0..3 {
                    for by in [c, -c] {
                        let mut p = g;
                        p[k] += by;
                        around += high(p);
                    }
                }
                out[index(x, y, z)] = nearest_half((2.0 * high(g) - around / 6.0) / c);
            }
        }
    }
    out
}

/// The parent's weights at the child's lattice points, in the parent's cells.
fn finer(parent: &Brick, octant: [usize; 3]) -> Brick {
    const N: usize = 11;
    let step = |get: &dyn Fn(usize) -> f32, u: usize| {
        let k = u >> 1;
        if u & 1 == 0 {
            0.5 * (get(k) + get(k + 1))
        } else {
            0.125 * (get(k) + get(k + 2)) + 0.75 * get(k + 1)
        }
    };
    let mut x_done = vec![0.0; SIDE * N * N];
    for z in 0..N {
        for y in 0..N {
            let row = index(octant[0], octant[1] + y, octant[2] + z);
            let row = &parent[row..row + N];
            for x in 0..SIDE {
                x_done[x + SIDE * (y + N * z)] = step(&|k| row[k], x);
            }
        }
    }
    let mut y_done = vec![0.0; SIDE * SIDE * N];
    for z in 0..N {
        for y in 0..SIDE {
            for x in 0..SIDE {
                y_done[index(x, y, z)] = step(&|k| x_done[x + SIDE * (k + N * z)], y);
            }
        }
    }
    let mut out = vec![0.0; SIDE * SIDE * SIDE];
    for z in 0..SIDE {
        for y in 0..SIDE {
            for x in 0..SIDE {
                out[index(x, y, z)] = step(&|k| y_done[index(x, y, k)], z);
            }
        }
    }
    out
}

/// How steep the waves of a level are, and how much they are ridges.
fn steepness(level: u32, relief: f32, rock: f32, high: f32) -> [f32; 2] {
    if level >= 14 {
        return [mix(0.034, 0.088, rock), 0.75 * rock];
    }
    if level <= 3 {
        return [0.0015, 0.0];
    }
    let e = level as f32;
    let wild = if level < 7 {
        1.0
    } else {
        ((high - 100.0) / 1900.0).clamp(0.25, 1.5)
    };
    let mountain = 0.165 * wild * (-0.62 * (8.0 - e).max(0.0)).exp2();
    let plain = (0.042 * (-0.36 * (14.0 - e)).exp2()).max(0.0030);
    [mix(plain, mountain, relief), 0.75 * relief]
}

fn octave(n: f32, steep: [f32; 2]) -> f32 {
    let ridge = 0.34 - n.abs() * 1.5;
    8.0 * steep[0] * mix(n, ridge, steep[1])
}

fn altitude(s: Spot) -> f32 {
    let p = [0, 1, 2].map(|k| f64::from(s.at[k]) * f64::from(mote::STEP) + f64::from(s.rest[k]));
    (length(p) - RADIUS) as f32
}

pub fn length(p: [f64; 3]) -> f64 {
    (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt()
}

fn child(level: u32, at: [i32; 3], parent: &Brick) -> Brick {
    let mut out = finer(parent, at.map(|v| (v & 1) as usize * 8));
    // The waves of a level are 8 cells long: a brick meets five corners an axis.
    let corners: Vec<u32> = (0..125)
        .map(|i| {
            let c = [i % 5, (i / 5) % 5, i / 25];
            corner_hash([0, 1, 2].map(|k| at[k] * 2 + c[k] - 1), 200 + level)
        })
        .collect();
    let low = at.map(|v| v << (ROOT_BITS - level));
    let cell_steps = 1i32 << (ROOT_BITS - 4 - level);
    let cell = cell_size(level) as f32;
    // From level 10 on mote asks for the relief at the brick's corners only.
    let relief_at = |corner: usize| {
        let on = [corner & 1, (corner >> 1) & 1, corner >> 2];
        let c = [0, 1, 2].map(|k| (at[k] + on[k] as i32) << (ROOT_BITS - level));
        relief(Spot {
            at: c,
            rest: [0.0; 3],
        })
    };
    let reliefs: Vec<f32> = if level >= 10 {
        (0..8).map(relief_at).collect()
    } else {
        Vec::new()
    };
    for z in 0..SIDE {
        for y in 0..SIDE {
            for x in 0..SIDE {
                let i = [x, y, z].map(|v| v as i32 - 1);
                let spot = Spot {
                    at: [0, 1, 2].map(|k| low[k] + i[k] * cell_steps),
                    rest: [0.0; 3],
                };
                let mountains = if level >= 10 {
                    let f = i.map(|v| v as f32 / 16.0);
                    let r = |a: usize| mix(reliefs[a], reliefs[a + 1], f[0]);
                    mix(mix(r(0), r(2), f[1]), mix(r(4), r(6), f[1]), f[2])
                } else {
                    relief(spot)
                };
                let sum = out[index(x, y, z)];
                let mut value = sum * 2.0;
                if sum.abs() < 4.0 || level < 14 {
                    let (rock, high) = if level >= 14 {
                        (rockiness(spot, mountains), 0.0)
                    } else {
                        (0.0, altitude(spot) - sum * 2.0 * cell)
                    };
                    let wave = i.map(|v| (v >> 3) as usize as isize + 1);
                    let corner = |a: usize, b: usize, c: usize| {
                        let at = [a, b, c];
                        let k = [0, 1, 2].map(|k| wave[k] as usize + at[k]);
                        corners[k[0] + 5 * (k[1] + 5 * k[2])]
                    };
                    let n = noise(corner, i.map(|v| (v & 7) as f32 / 8.0));
                    value += octave(n, steepness(level, mountains, rock, high));
                }
                if level == LIFTED {
                    value -= 2300.0 * mountains * mountains / cell;
                }
                out[index(x, y, z)] = nearest_half(value.clamp(-60.0, 60.0));
            }
        }
    }
    out
}

fn spline(t: f64) -> [f64; 4] {
    let u = 1.0 - t;
    [
        u * u * u / 6.0,
        (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0,
        (-3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0) / 6.0,
        t * t * t / 6.0,
    ]
}

fn spline_slope(t: f64) -> [f64; 4] {
    let u = 1.0 - t;
    [
        -u * u * 0.5,
        (3.0 * t * t - 4.0 * t) * 0.5,
        (-3.0 * t * t + 2.0 * t + 1.0) * 0.5,
        t * t * 0.5,
    ]
}

impl Ground {
    pub fn brick(&mut self, level: u32, at: [i32; 3]) -> Rc<Brick> {
        let key = (level, at);
        let kept = if level <= COARSE {
            &self.coarse
        } else {
            &self.fine
        };
        if let Some(brick) = kept.get(&key) {
            return brick.clone();
        }
        let made = Rc::new(if level == 0 {
            root(at)
        } else {
            let parent = self.brick(level - 1, at.map(|v| v >> 1));
            child(level, at, &parent)
        });
        if level <= COARSE {
            self.coarse.insert(key, made.clone());
        } else {
            if self.fine.len() >= KEPT {
                self.fine.clear();
            }
            self.fine.insert(key, made.clone());
        }
        made
    }

    /// The field at a place, metres from the ground and up, and its slope.
    fn field(&mut self, level: u32, p: [f64; 3]) -> (f64, [f64; 3]) {
        let cell = cell_size(level);
        let edge = cell * f64::from(CELLS);
        let at = p.map(|v| (v / edge).floor() as i32);
        let brick = self.brick(level, at);
        let q = [0, 1, 2].map(|k| ((p[k] - f64::from(at[k]) * edge) / cell).clamp(0.0, 16.0));
        let c = q.map(|v| (v as usize).min(15));
        let t = [0, 1, 2].map(|k| q[k] - c[k] as f64);
        let (w, d) = (t.map(spline), t.map(spline_slope));
        let (mut value, mut slope) = (0.0, [0.0; 3]);
        for k in 0..4 {
            for j in 0..4 {
                let row = index(c[0], c[1] + j, c[2] + k);
                let row = &brick[row..row + 4];
                let sum = |w: [f64; 4]| (0..4).map(|i| f64::from(row[i]) * w[i]).sum::<f64>();
                let s = sum(w[0]);
                value += s * w[1][j] * w[2][k];
                slope[0] += sum(d[0]) * w[1][j] * w[2][k];
                slope[1] += s * d[1][j] * w[2][k];
                slope[2] += s * w[1][j] * d[2][k];
            }
        }
        (value * cell, slope)
    }

    /// The ground in the direction `up`, drawn with cells of `level`.
    pub fn surface(&mut self, up: [f64; 3], level: u32) -> Surface {
        let mut height = 0.0;
        let mut normal = up;
        for l in (0..=level).chain([level; 3]) {
            let p = up.map(|v| v * (RADIUS + height));
            let (value, slope) = self.field(l, p);
            let rise = slope[0] * up[0] + slope[1] * up[1] + slope[2] * up[2];
            // One step of Newton, never far on ground so steep that it could leave the hill.
            height -= value / rise.max(0.4);
            let size = length(slope);
            normal = slope.map(|v| v / size);
        }
        Surface { height, normal }
    }
}
