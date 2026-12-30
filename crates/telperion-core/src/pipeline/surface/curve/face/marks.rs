//! The surface a tool leaves on wood: how far it stands off the plane of the
//! cut, along the limb. One function for every tool; a tool is the numbers it
//! is given (`tree::CutTool`), and a number at zero leaves its part out.
//!
//! What is finer than a mesh holds, a saw's strokes and the nicks of a blade,
//! is no part of it: `cut_tool.wgsl` shades those.
use crate::math::{smoothstep, Transcendental};
use crate::tree::CutTool;
use std::f64::consts::TAU;

pub(super) type Place = [f64; 2];

/// A tool on the wood it met.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Marks {
    pub tool: CutTool,
    pub seed: u32,
    /// The radius of the thickest limb it went through.
    pub breadth: f64,
    /// How broad the wood's rays are, and the bark's share of the radius.
    pub rays: f64,
    pub bark: f64,
    /// The shares of the radius at which it parts along a year.
    pub weak: Vec<f64>,
    /// Where the pith stands, in radii from the middle.
    pub pith: Place,
    /// The way the tool lies on the face, as a cosine and a sine.
    pub way: Place,
    /// How much further along this limb than along the thickest one what a
    /// blade left lies, to stand as high (`Saw::rise`).
    pub rise: f64,
}

/// What it left at one place.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Mark {
    pub up: f64,
    /// Zero on the first cut's side of the line where the two met, one past it.
    pub past: f64,
    /// Whether wood tore here, which leaves fibres and not a surface.
    pub torn: bool,
}

fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn saturate(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

fn length(v: Place) -> f64 {
    v[0].hypot_fixed(v[1])
}

fn scaled(v: Place, by: f64) -> Place {
    v.map(|v| v * by)
}

/// Three even numbers for a cell, the same `cut_tool.wgsl` draws.
#[cfg_attr(target_arch = "wasm32", inline(never))]
pub(super) fn dice(cell: Place, seed: u32) -> [f64; 3] {
    let spread = |v: u32| v.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let whole = |v: f64| v as i32 as u32;
    let mut h = [whole(cell[0]), whole(cell[1]), seed].map(spread);
    let stir = |h: &mut [u32; 3]| {
        for k in 0..3 {
            h[k] = h[k].wrapping_add(h[(k + 1) % 3].wrapping_mul(h[(k + 2) % 3]));
        }
    };
    stir(&mut h);
    h = h.map(|v| v ^ (v >> 16));
    stir(&mut h);
    h.map(|v| f64::from(v >> 8) / 16_777_216.0)
}

fn noise(p: Place, seed: u32) -> f64 {
    let c = p.map(f64::floor);
    let w = [p[0] - c[0], p[1] - c[1]].map(|f| f * f * (3.0 - 2.0 * f));
    let at = |x: f64, y: f64| dice([c[0] + x, c[1] + y], seed)[0];
    let near = mix(at(0.0, 0.0), at(1.0, 0.0), w[0]);
    mix(near, mix(at(0.0, 1.0), at(1.0, 1.0), w[0]), w[1]) - 0.5
}

/// The nine cells round a place.
fn around(p: Place) -> impl Iterator<Item = Place> {
    let base = p.map(f64::floor);
    (0..9).map(move |k| {
        [
            base[0] + f64::from(k % 3) - 1.0,
            base[1] + f64::from(k / 3) - 1.0,
        ]
    })
}

/// Splinters: blades of wood with upright sides and a top that slants, most of
/// them short and a few long.
fn splinters(p: Place, seed: u32) -> f64 {
    let top = |id: Place| {
        let [x, y, turn] = dice(id, seed);
        let d = [
            p[0] - id[0] - 0.5 - 0.7 * (x - 0.5),
            p[1] - id[1] - 0.5 - 0.7 * (y - 0.5),
        ];
        // None reaches further than this, however it is turned.
        if d[0] * d[0] + d[1] * d[1] > 1.5625 {
            return 0.0;
        }
        let (sin, cos) = (TAU * turn).sin_cos_fixed();
        let side = [d[0] * cos + d[1] * sin, d[1] * cos - d[0] * sin];
        let away = length([side[0] * 0.8, side[1] * 1.9]);
        let [tall, lean, skew] = dice([id[0] + 37.0, id[1] + 37.0], seed);
        let slant = 0.62 + (0.5 + 0.9 * lean) * side[0] + 0.8 * (skew - 0.5) * side[1];
        tall * tall * tall * saturate(slant) * saturate(3.2 * (1.0 - away))
    };
    around(p).map(top).fold(0.0, f64::max)
}

/// Where the pith of the wood numbered `wood` stands, in radii.
pub(super) fn pith(wood: u32) -> Place {
    let dice = dice([1.0, 7.0], wood);
    let (sin, cos) = (TAU * dice[0]).sin_cos_fixed();
    scaled([cos, sin], 0.16 * mix(0.35, 1.0, dice[1]))
}

/// The share of the radius the year at `at` lies at: no limb grows evenly
/// round its pith.
fn grown(at: Place, aside: Place) -> f64 {
    let off = [at[0] - aside[0], at[1] - aside[1]];
    let lean = off[0] * aside[0] + off[1] * aside[1];
    let left = 1.0 - aside[0] * aside[0] - aside[1] * aside[1];
    (lean + (lean * lean + (off[0] * off[0] + off[1] * off[1]) * left).sqrt()) / left
}

/// What is `size` metres broad where the mesh spans `pixel`.
fn kept(pixel: f64, size: f64) -> f64 {
    1.0 - smoothstep(0.3, 0.7, pixel / size)
}

impl Marks {
    /// The surface at a place on the plane, metres from the middle along its
    /// two axes, where `edge` is one at the outline and zero in the middle.
    /// What is finer than `pixel` is left out.
    pub fn at(&self, place: Place, edge: f64, pixel: f64) -> Mark {
        let [cos, sin] = self.way;
        let q = [
            place[0] * cos + place[1] * sin,
            place[1] * cos - place[0] * sin,
        ];
        let mut out = self.sawn(q, pixel);
        self.hewn(q, &mut out);
        out.up *= self.rise;
        if self.tool.splinter > 0.0 {
            out.up += self.tool.splinter * self.breadth * self.tongues(q, edge, pixel);
            out.torn |= edge < 1.0 - self.bark;
        }
        let bark = smoothstep(0.93, 0.985, edge);
        if bark > 0.0 && self.tool.torn_bark > 0.0 {
            // The bark lets go in pieces, a little below the wood.
            let bearing = q[1].atan2_fixed(q[0]) * self.breadth.max(0.03) * 38.0;
            let away = noise([bearing, 2.0], self.seed.wrapping_add(6))
                + 0.5 * noise([bearing * 3.7, 9.0], self.seed.wrapping_add(6));
            out.up -= self.tool.torn_bark * bark * smoothstep(-0.12, 0.35, away);
        }
        out
    }

    /// The first cut stops short of the far side; the second comes from there,
    /// and what stood between tore.
    fn sawn(&self, q: Place, pixel: f64) -> Mark {
        let (r, seed) = (self.breadth, self.seed);
        let own = dice([3.0, 11.0], seed);
        let sway = 0.05 * r * noise([q[1] / r * 3.0, 1.0], seed);
        let off = q[0] - r * mix(0.25, 0.6, own[0]) - sway;
        let soft = 0.0008 + pixel + 4.0 * (pixel - 0.001).max(0.0);
        let past = smoothstep(-soft, soft, off);
        let mut out = Mark {
            up: self.tool.step * past,
            past,
            torn: false,
        };
        if self.tool.stroke > 0.0 {
            // No arm holds a bar level.
            let broad = noise(scaled(q, 1.7 / r), seed.wrapping_add(1));
            out.up += 3.0 * self.tool.stroke * broad;
        }
        if self.tool.hinge > 0.0 {
            // Fibres pulled out in tufts along the line, not all of the way.
            let sway = noise([q[1] / r * 4.0, 7.0], seed.wrapping_add(8));
            let wide = r * mix(0.05, 0.13, own[2]) * (1.0 + 1.6 * sway);
            let band = 1.0 - smoothstep(0.1, 1.0, off.abs() / wide);
            if band > 0.0 {
                let tuft = noise([q[1] / r * 6.0, q[0] / r * 9.0], seed.wrapping_add(7));
                let tuft = band * smoothstep(-0.16, 0.3, tuft) * kept(pixel, 0.005);
                let fibres = kept(pixel, 0.0025) * splinters([q[0] * 420.0, q[1] * 170.0], seed);
                out.up += self.tool.fibres(r) * tuft * (0.25 + 0.9 * fibres);
                out.torn = tuft > 0.03;
            }
        }
        out
    }

    /// An axe works down from both sides of a ridge that no one ruled, and the
    /// last of it, too thin to stand the blows, broke. Each blow leaves a flat
    /// floor as broad as the blade that leans its own way and ends in a ledge;
    /// the surface is what the deepest of them left.
    fn hewn(&self, q: Place, out: &mut Mark) {
        let (r, seed, tool) = (self.breadth, self.seed, &self.tool);
        if tool.roof > 0.0 {
            let own = dice([3.0, 11.0], seed);
            let sway = 0.25 * (own[0] - 0.5)
                + 0.22 * noise([q[1] / r * 2.6, 3.0], seed)
                + 0.07 * noise([q[1] / r * 11.0, 4.0], seed);
            let bent = q[0] - r * sway;
            let side = if bent > 0.0 { [0.9, 1.35] } else { [0.6, 1.0] };
            let steep = mix(side[0], side[1], own[1]);
            let crest = r * mix(0.05, 0.10, own[2]);
            out.up += tool.roof * steep * (0.42 * r - bent.abs().max(0.6 * crest));
            if bent.abs() < crest {
                let broke = 1.0 - smoothstep(0.4 * crest, crest, bent.abs());
                let place = [q[0] / (0.055 * r), q[1] / (0.1375 * r)];
                let stubs = splinters(place, seed.wrapping_add(12)) - 0.05;
                out.up += 0.22 * tool.roof * r * broke * stubs;
                out.torn = true;
            }
        }
        if tool.chip > 0.0 {
            let blade = tool.chip.max(0.34 * r);
            let p = [q[0] / blade, q[1] / blade * 0.62];
            let floor = |id: Place| {
                let blow = dice(id, seed);
                let lean = dice([id[0] + 61.0, id[1] + 61.0], seed);
                let d = [
                    p[0] - id[0] - 0.5 - 0.6 * (blow[0] - 0.5),
                    p[1] - id[1] - 0.5 - 0.6 * (blow[1] - 0.5),
                ];
                let off = (d[0] + 0.25 * (lean[2] - 0.5) * d[1]).abs();
                let off = off.max(d[1].abs() * 0.9);
                1.1 * (lean[0] - 0.5) * d[0]
                    + 0.7 * (lean[1] - 0.5) * d[1]
                    + 1.8 * (off - 0.62).max(0.0)
                    + 0.26 * blow[2]
            };
            out.up += blade * tool.chip_lean * around(p).map(floor).fold(0.34, f64::min);
        }
    }

    /// How far a ray strays from its even place, so no two tongues are as broad.
    fn ray(&self, ray: f64, rays: f64) -> f64 {
        0.8 * (dice([ray.rem_euclid(rays), 400.0 + rays], self.seed)[0] - 0.5)
    }

    /// The rays a turn of the circle lies between, and the first one's number.
    fn sides(&self, s: f64, rays: f64) -> (f64, [f64; 2]) {
        let at = |ray: f64| ray + self.ray(ray, rays);
        let ray = s.floor();
        let sides = [at(ray), at(ray + 1.0)];
        if s < sides[0] {
            (ray - 1.0, [at(ray - 1.0), sides[0]])
        } else if s > sides[1] {
            (ray + 1.0, [sides[1], at(ray + 2.0)])
        } else {
            (ray, sides)
        }
    }

    /// The weak years a tongue between two rays runs from and to. Broad rays
    /// lead a split across the years; without them it keeps to one.
    fn years(&self, ray: f64, year: f64, inner: bool) -> (usize, [f64; 2]) {
        let parts = |k: usize| dice([ray, k as f64 + 200.0], self.seed)[0] > 0.85 * self.rays;
        let mut low = self.weak.partition_point(|&at| at < year);
        let mut high = low;
        while low > 0 && !parts(low - 1) {
            low -= 1;
        }
        while high < self.weak.len() && !parts(high) {
            high += 1;
        }
        let mut years = if inner { [0.0, 0.28] } else { [0.28, 1.0] };
        if low > 0 {
            years[0] = self.weak[low - 1].max(years[0]);
        }
        if high < self.weak.len() {
            years[1] = self.weak[high].min(years[1]);
        }
        (low, years)
    }

    /// Wood that broke, in shares of its splinters' length. It parts along its
    /// rays and along the years its growth changed in, so what stands is
    /// tongues between two rays and two such years: unequal, most of them
    /// short, a few far longer than the rest, each frayed along a top that
    /// slants. Where it gave way first it is a stair of short ends.
    fn tongues(&self, q: Place, edge: f64, pixel: f64) -> f64 {
        let (r, seed) = (self.breadth, self.seed);
        let numbered = |k: u32| seed.wrapping_add(k);
        let narrowest = self.tool.splinter_width;
        let rim = 1.0 - self.bark;
        let far = length(q).max(1e-6);
        let at = scaled(q, (edge / rim).min(1.0) / far);
        let year = grown(at, self.pith).clamp(0.0, 1.0);
        let off = [at[0] - self.pith[0], at[1] - self.pith[1]];
        // Rays run out from the pith and sway a little on the way. Few of them
        // reach the middle.
        let inner = year < 0.28;
        let few = if inner { 0.3 } else { 1.0 };
        let rays = (TAU * r / narrowest.max(0.13 * r) * few).round().max(5.0);
        let turn = off[1].atan2_fixed(off[0]) / TAU
            + 0.5
            + 0.035 * noise([year * 5.0, 2.0], numbered(20))
            + 0.008 * noise([year * 23.0, 3.0], seed);
        let s = turn * rays;
        let (ray, sides) = self.sides(s, rays);
        let u = (s - sides[0]) / (sides[1] - sides[0]).max(1e-3);
        let ray = ray.rem_euclid(rays) + if inner { 500.0 } else { 0.0 };
        let wide = (sides[1] - sides[0]) / rays * TAU * year.max(0.03) * r;
        let (low, years) = self.years(ray, year, inner);
        let v = (year - years[0]) / (years[1] - years[0]).max(1e-3);
        let thick = (years[1] - years[0]) * r;

        let own = dice([ray, low as f64], seed);
        let more = dice([ray, low as f64 + 97.0], seed);
        // Which side held: by where the tongue stands and its own luck.
        let bearing = TAU * (0.5 * (sides[0] + sides[1]) / rays - 0.5);
        let slant = bearing.cos_fixed() * 0.5 * (years[0] + years[1]) + 0.7 * (more[0] - 0.5);
        // The bark lets go lower down and tears its own way, not along the wood's.
        let bark = smoothstep(rim - 0.09, rim - 0.03, edge);
        let held = smoothstep(-0.35, 0.65, slant) * (1.0 - bark);
        let luck = 0.75 * own[0].powi(5) + 0.7 * own[0].powi(22) + 0.17 * own[1] * own[1];
        let tall = luck
            * (0.10 + 0.90 * held)
            * (1.0 - bark)
            * smoothstep(0.0, 0.35 * narrowest.max(0.06 * r), wide.min(thick));
        // Its top slants to a point at one side, and comes apart in fingers.
        let fingers = (wide / (0.014 * r).max(0.005)).round().max(1.0);
        let finger = |u: f64| {
            let id = [ray * 9.0 + (u * fingers).floor(), low as f64 + 300.0];
            0.45 + 0.55 * dice(id, seed)[0]
        };
        // Too coarse for fingers, it is as tall as the one at its point.
        let fray = mix(finger(own[2]), finger(u), kept(pixel, wide / fingers));
        let top =
            (1.0 - 0.72 * (u - own[2]).abs().powf_fixed(0.8)) * (1.0 - 0.45 * (v - more[1]).abs());
        // However thin it is, its middle stands as tall as it grew.
        let soft = pixel.min(0.3 * wide.min(thick)).max(0.0022);
        let wall = (u.min(1.0 - u) * wide).min(v.min(1.0 - v) * thick) / soft;
        let stair = 0.07 * (slant * 4.0 + more[2]).floor();
        let stubs = |size: f64, by: f64, k: u32| {
            let share = kept(pixel, size);
            if share > 0.0 {
                share * splinters(scaled(q, by), numbered(k))
            } else {
                0.0
            }
        };
        let torn = if bark > 0.0 {
            self.torn_bark(scaled(q, 1.0 / far), edge)
        } else {
            0.0
        };
        // What tore off short is a field of stubs.
        mix(stair, torn, bark)
            + tall * top * fray * saturate(wall)
            + 0.055 * stubs(0.010, 85.0, 21)
            + 0.030 * stubs(0.004, 230.0, 25)
    }

    fn torn_bark(&self, way: Place, edge: f64) -> f64 {
        let numbered = |k: u32| self.seed.wrapping_add(k);
        let sway = 40.0 * noise(scaled(way, 1.7), self.seed);
        let ragged = 0.3 + dice([1.0, 5.0], self.seed)[1];
        0.24 * way[0] * edge
            + 0.10 * noise(scaled(way, 3.1), numbered(22))
            + 0.13 * noise(scaled(way, 9.0), numbered(23)) * ragged
            + 0.05 * noise(way.map(|v| v * 27.0 + sway), numbered(24))
            - 0.05
    }
}
