//! Sparse contact samples in transported child azimuth. Header and meridians
//! travel through both wires. Hero moves local tissue into row padding
//! to make space for its site address at upload.
mod projection;
use super::tessellate::plan::hermite;
use super::{fluting, vascular, CambialSite, Curve, CurvePoint, CurveRun};
use crate::math::{smoothstep, Transcendental, Vec3};
use std::f64::consts::TAU;

#[derive(Clone, Debug, PartialEq)]
pub struct Fillet {
    pub first: u32,
    /// radius, start, end, cap, local storage fraction, cap contraction, parent radius
    pub header: [f32; 7],
    /// s0, support, contact position, normal, inward tangent's opposite, strand signal,
    /// shared meridian slopes of s0, support and signal, packed parent chart
    pub meridians: [[f32; 16]; 32],
}

/// Where `f` rises through zero between the two ends of `at`, whose values
/// `f` has the ends' signs, to within half of `near`. The interpolate, truncate
/// and project search (Oliveira and Takahashi 2020): on a smooth `f` a few
/// evaluations, and never more than one beyond bisection's.
fn rise(at: [f64; 2], values: [f64; 2], near: f64, f: impl Fn(f64) -> f64) -> f64 {
    let ([mut lo, mut hi], [mut below, mut above]) = (at, values);
    let pull = 0.2 / (hi - lo);
    let mut slack = near;
    while slack < hi - lo {
        slack *= 2.;
    }
    while hi - lo > near {
        let half = 0.5 * (lo + hi);
        let straight = (above * lo - below * hi) / (above - below);
        let toward = (half - straight).signum();
        let pulled = pull * (hi - lo) * (hi - lo);
        let guess = match pulled <= (half - straight).abs() {
            true => straight + toward * pulled,
            false => half,
        };
        // How far from the middle a guess may stand and still finish in time.
        let room = (slack - 0.5 * (hi - lo)).max(0.);
        let s = guess.clamp(half - room, half + room);
        let value = f(s);
        if value > 0. {
            (hi, above) = (s, value);
        } else {
            (lo, below) = (s, value);
        }
        slack *= 0.5;
    }
    0.5 * (lo + hi)
}

impl Fillet {
    pub const WORDS: usize = 8 + 32 * 16;
    pub const SECTIONS: usize = Self::WORDS.div_ceil(super::SECTION_FLOATS);

    // Periodic monotone Hermite derivatives in units of one meridian.
    // Shared endpoint slopes make the angular derivative continuous.
    fn slopes(&self, i: usize) -> [f32; 3] {
        let m = &self.meridians;
        [0, 1, 11].map(|j| {
            let left = m[i][j] as f64 - m[(i + 31) % 32][j] as f64;
            let right = m[(i + 1) % 32][j] as f64 - m[i][j] as f64;
            if left * right > 0. {
                (2. * left * right / (left + right)) as f32
            } else {
                0.
            }
        })
    }

    fn prepare_slopes(&mut self) {
        for i in 0..self.meridians.len() {
            let slopes = self.slopes(i);
            self.meridians[i][12..15].copy_from_slice(&slopes);
        }
    }

    pub fn words(&self) -> impl Iterator<Item = u32> + '_ {
        std::iter::once(self.first).chain(
            self.header
                .iter()
                .chain(self.meridians.iter().flatten())
                .map(|x| x.to_bits()),
        )
    }
    pub fn decode(words: &[u32; Self::WORDS]) -> Option<Self> {
        let mut f = Self {
            first: words[0],
            header: [0.; 7],
            meridians: [[0.; 16]; 32],
        };
        for (x, word) in f
            .header
            .iter_mut()
            .chain(f.meridians.iter_mut().flatten())
            .zip(&words[1..])
        {
            *x = f32::from_bits(*word);
        }
        f.valid().then_some(f)
    }
    pub fn valid(&self) -> bool {
        let [r, start, end, cap, a, b, c] = self.header;
        self.header.iter().all(|x| x.is_finite())
            && r >= 0.025
            && start >= cap
            && end > start
            && (0. ..=1.).contains(&a)
            && c > 0.
            && (0. ..=1.).contains(&b)
            && self.meridians.iter().any(|m| m[1] > 0.)
            && end
                == self
                    .meridians
                    .iter()
                    .map(|m| m[0] + 2.25 * r)
                    .fold(f32::NEG_INFINITY, f32::max)
            && start
                == if b > 0. {
                    cap
                } else {
                    self.meridians
                        .iter()
                        .map(|m| (m[0] - 0.45 * r).max(cap))
                        .fold(f32::INFINITY, f32::min)
                }
            && self.meridians.iter().enumerate().all(|(i, m)| {
                m.iter().all(|x| x.is_finite())
                    && (0. ..=1.).contains(&m[1])
                    && m[11].abs() <= 1.
                    && (0x0080_0000..0x4080_0000).contains(&m[15].to_bits())
                    && (1..=510).contains(&((m[15].to_bits() - 0x0080_0000) >> 21))
                    && ((m[15].to_bits() >> 11) & 1023) != 0
                    && m[12..15] == self.slopes(i)
                    && ((cap..end).contains(&m[0])
                        && [5, 8].iter().all(|&i| {
                            (0.999..1.001).contains(&m[i..i + 3].iter().map(|x| x * x).sum::<f32>())
                        }))
            })
    }
    pub fn overlaps(&self, a: f64, b: f64) -> bool {
        a <= self.header[2] as f64 && b >= self.header[1] as f64
    }

    pub(super) fn sample(&self, along: f64, theta: f64) -> Option<Contact> {
        if !self.overlaps(along, along) {
            return None;
        }
        let k = theta.rem_euclid(TAU) * 32. / TAU;
        let i = k as usize % 32;
        let (a, b) = (&self.meridians[i], &self.meridians[(i + 1) % 32]);
        let x = |j: usize| a[j] as f64 + (b[j] as f64 - a[j] as f64) * k.fract();
        let t = k.fract();
        let cubic = |j: usize, k: usize| {
            let start = a[j] as f64;
            let delta = b[j] as f64 - start;
            let (l, h) = (a[k] as f64, b[k] as f64);
            let c = 3. * delta - 2. * l - h;
            let d = l + h - 2. * delta;
            (
                start + t * (l + t * (c + t * d)),
                (l + t * (2. * c + t * 3. * d)) * 32. / TAU,
            )
        };
        let (s0, ds0) = cubic(0, 12);
        let (weight, dw) = cubic(1, 13);
        let (signal, da) = cubic(11, 14);
        let v = |j: usize| Vec3::new(x(j), x(j + 1), x(j + 2));
        let [r, _, _, cap, ..] = self.header.map(f64::from);
        let ds = along - s0;
        if weight <= 0. || ds >= 2.25 * r || ds <= -0.45 * r || along <= cap {
            return None;
        }
        let n = v(5).normalized();
        let u = (v(8) - n * n.dot(v(8))).normalized();
        let width = if ds >= 0. {
            0.9 * r
        } else {
            (s0 - cap).min(0.45 * r)
        };
        // A chord floats over a concave wall. Estimate the signed sag
        // from the change of normal across it. Continue the correction
        // into the return using the mean of the adjacent chords at each
        // endpoint, so the two patches agree on every meridian.
        let gap = |j: usize| {
            let lo = self.meridians[j % 32];
            let hi = self.meridians[(j + 1) % 32];
            let delta = |k: usize| (hi[k] - lo[k]) as f64;
            let d = |k: usize| Vec3::new(delta(k), delta(k + 1), delta(k + 2));
            d(5).dot(d(2)).min(0.)
        };
        let sag = gap(i);
        let bend = 0.5 * (sag + (1. - t) * gap(i + 31) + t * gap(i + 1));
        let dive = ds * smoothstep(0., 0.12 * r, -ds);
        let inset = dive + t * (1. - t) * sag * 0.8 + 0.35 * bend * smoothstep(0., 0.10 * r, ds);
        #[cfg(not(target_arch = "wasm32"))]
        let parent_chart = {
            let ref_r = f64::from(self.header[6]);
            let decode_bearer = |word: f32| -> [f64; 3] {
                let bits = word.to_bits().wrapping_sub(0x0080_0000);
                let s_code = ((bits >> 11) & 1023) as f64 - 512.0;
                let w_code = (bits >> 21) as f64;
                let ang = (bits & 2047) as f64 * (TAU / 2048.0);
                [
                    cap + ref_r * s_code / (512.0 - s_code.abs()).max(1.0),
                    ang,
                    ref_r * w_code / (511.0 - w_code).max(1.0),
                ]
            };
            let ca = decode_bearer(a[15]);
            let cb = decode_bearer(b[15]);
            let delta_turn = ((cb[1] - ca[1]) / TAU + 0.5).rem_euclid(1.0) - 0.5;
            let p_radius = ca[2] + (cb[2] - ca[2]) * t;
            let chord_x = cb[0] - ca[0];
            let chord_y = delta_turn * TAU * p_radius;
            let chord_len = (chord_x * chord_x + chord_y * chord_y).sqrt().max(1e-6);
            let step = 0.6 * ds.max(0.0) / chord_len;
            [
                (ca[0] + (cb[0] - ca[0]) * t) + step * chord_y,
                ca[1] + delta_turn * TAU * t - step * chord_x / p_radius.max(1e-6),
                p_radius,
            ]
        };
        Some(Contact {
            q: v(2) - u * (0.60 * ds.max(0.)) + n * inset,
            n,
            blend: weight * (1. - smoothstep(0., width, ds.abs())),
            return_at: ds / r,
            support: weight,
            #[cfg(not(target_arch = "wasm32"))]
            parent_chart,
            signal: vascular::handoff(ds, r, weight, dw, ds0, signal, da),
        })
    }
}

pub(super) struct Contact {
    q: Vec3,
    n: Vec3,
    blend: f64,
    return_at: f64,
    support: f64,
    #[cfg(not(target_arch = "wasm32"))]
    parent_chart: [f64; 3],
    pub signal: (Vec3, Vec3),
}
impl Contact {
    pub fn weld(&self, p: Vec3, n: Vec3) -> (Vec3, Vec3) {
        // At an acute crotch the outward tangent has already turned back
        // toward the limb before a broad underside has finished turning.
        let acute = smoothstep(0.3, 0.85, -n.dot(self.n));
        let normal_blend = if self.return_at > 0. {
            self.support * (1. - smoothstep(0., 0.9 - 0.3 * acute, self.return_at))
        } else {
            self.blend
        };
        (
            p.lerp(self.q, self.blend),
            n.lerp(self.n, normal_blend).normalized(),
        )
    }

    /// Dual-chart parent bark coordinates `[parent_along, parent_angle, parent_radius]`
    /// and blend weight `share ∈ (0, 1]`, matching `fillet.wgsl::contact_charts`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn parent_contact(&self) -> Option<([f32; 3], f32)> {
        if self.blend <= 0.0 {
            return None;
        }
        let share =
            (self.support * (1.0 - smoothstep(0.04, 0.78, self.return_at))).clamp(0.0, 1.0) as f32;
        if share <= 1e-4 {
            return None;
        }
        Some((
            [
                self.parent_chart[0] as f32,
                self.parent_chart[1] as f32,
                self.parent_chart[2] as f32,
            ],
            share,
        ))
    }
}

impl Curve {
    pub(super) fn cluster_fillet(&self, c: &super::CurveCluster) -> Option<(usize, &Fillet)> {
        let run = &self.runs[c.run as usize];
        if run.largest_radius <= 0.025 {
            return None;
        }
        let k = self
            .fillets
            .binary_search_by_key(&run.first, |f| f.first)
            .ok()?;
        let f = &self.fillets[k];
        f.overlaps(
            self.points[c.first as usize].along,
            self.points[(c.first + c.count - 1) as usize].along,
        )
        .then_some((k, f))
    }
    pub(super) fn cluster_reach(&self, c: &super::CurveCluster) -> f64 {
        // The private adaptive sweep can extend a reversed shoot’s dome
        // beyond its seat. Keep the fixed export and source bounds intact.
        let run = &self.runs[c.run as usize];
        let reach = if !run.root
            && run.section.is_none()
            && c.smallest_radius <= 0.025
            && (run.trunk || run.first != 0)
        {
            c.reach + 0.65 * c.largest_radius.min(0.025)
        } else {
            c.reach
        };
        let Some((_, f)) = self.cluster_fillet(c) else {
            return reach;
        };
        f.meridians.iter().fold(reach, |reach, m| {
            let q = Vec3::new(m[2].into(), m[3].into(), m[4].into());
            reach.max(c.centre.distance(q) + 0.54 * f.header[0] as f64)
        })
    }
    pub fn fillet(&self, first: u32) -> Option<&Fillet> {
        self.fillets
            .binary_search_by_key(&first, |f| f.first)
            .ok()
            .map(|i| &self.fillets[i])
    }

    pub(super) fn prepare_fillets(&mut self, ordered: impl Iterator<Item = usize>) {
        let mut indices = std::collections::BTreeMap::new();
        for id in ordered {
            let run = &self.runs[id];
            if run.trunk || run.section.is_some() || run.count < 2 || run.largest_radius <= 0.025 {
                continue;
            }
            let Some(parent) = self.runs.get(run.parent as usize) else {
                continue;
            };
            if parent.section.is_some() || parent.root || parent.count < 2 {
                continue;
            }
            let child = self.run_points(run);
            let cap = child[0].along;
            let r = child[1].radius;
            if r <= 0.025 {
                continue;
            }
            let bearer = self.run_points(parent);
            let is_surface_root = run.root && !run.aerial;
            let (i, bearer_s) = if is_surface_root {
                let idx = indices
                    .entry(run.parent)
                    .or_insert_with(|| projection::Index::new(bearer));
                let search = projection::Search {
                    index: Some(idx),
                    socket: 0,
                };
                search.nearest(bearer, child[0].centre)
            } else {
                let i = bearer
                    .partition_point(|p| p.along < cap)
                    .clamp(1, bearer.len() - 1);
                (i, cap)
            };
            let a = station(&bearer[i - 1], &bearer[i], bearer_s);
            let w = smoothstep(0.025, 0.075, r) * smoothstep(0.045, 0.16, r / a.radius.max(1e-9));
            if w == 0.
                || (!is_surface_root
                    && (cap < bearer[0].along || cap > bearer.last().unwrap().along))
            {
                continue;
            }
            let local = Surface {
                curve: self,
                run: parent,
                points: bearer,
                search: projection::Search {
                    index: Some(
                        indices
                            .entry(run.parent)
                            .or_insert_with(|| projection::Index::new(bearer)),
                    ),
                    socket: i - 1,
                },
            };
            let exit = Surface {
                curve: self,
                run,
                points: child,
                search: Default::default(),
            };
            let mut table = Fillet {
                first: run.first,
                header: [
                    r as f32,
                    f32::INFINITY,
                    f32::NEG_INFINITY,
                    cap as f32,
                    0.,
                    0.,
                    a.radius as f32,
                ],
                meridians: [[0.; 16]; 32],
            };
            table.header[5] = exit.contraction(&local);
            if table.header[5] > 0. {
                table.header[1] = cap as f32;
            }
            for (j, row) in table.meridians.iter_mut().enumerate() {
                let angle = TAU * j as f64 / 32.;
                if let Some(hit) =
                    exit.crossing(&local, angle, w, r, a.radius, table.header[5] as f64)
                {
                    *row = hit;
                    table.header[1] =
                        table.header[1].min((hit[0] - 0.45 * r as f32).max(cap as f32));
                    table.header[2] = table.header[2].max(hit[0] + 2.25 * r as f32);
                }
            }
            if table.header[2].is_finite() {
                // Extend missing samples with the nearest supported coordinates.
                // Their zero weight fades the skirt before the meridian goes blind.
                let original = table.meridians;
                for (j, row) in table.meridians.iter_mut().enumerate() {
                    if row[1] == 0. {
                        let index = (0..32usize)
                            .filter(|&k| original[k][1] > 0.)
                            .min_by_key(|&k| k.abs_diff(j).min(32 - k.abs_diff(j)))
                            .unwrap();
                        *row = original[index];
                        row[1] = 0.;
                    }
                }
                // A fold in the parent can put adjacent contacts on different
                // walls. Contract support across both sides of such an edge.
                let jumps: [f64; 32] = std::array::from_fn(|j| {
                    let a = table.meridians[j];
                    let b = table.meridians[(j + 1) % 32];
                    let delta = Vec3::new(
                        (a[2] - b[2]) as f64,
                        (a[3] - b[3]) as f64,
                        (a[4] - b[4]) as f64,
                    );
                    let crossing = (a[0] - b[0]).abs() as f64;
                    // A long, smooth oblique exit can travel far in both
                    // directions. Only excess travel over the other is suspect.
                    let jump = delta.length().max(crossing) - 0.45 * delta.length().min(crossing);
                    smoothstep(0.385, 0.56, jump / r)
                });
                for (j, m) in table.meridians.iter_mut().enumerate() {
                    let near = jumps[j].max(jumps[(j + 31) % 32]);
                    let side = jumps[(j + 1) % 32].max(jumps[(j + 30) % 32]);
                    let far = jumps[(j + 2) % 32].max(jumps[(j + 29) % 32]);
                    let rim = jumps[(j + 3) % 32].max(jumps[(j + 28) % 32]);
                    m[1] *= (1. - near.max(0.95 * side).max(0.65 * far).max(0.25 * rim)) as f32;
                }
                if table.meridians.iter().all(|m| m[1] == 0.) {
                    continue;
                }
                table.prepare_slopes();
                let index = self.fillets.partition_point(|f| f.first < run.first);
                self.fillets.insert(index, table);
            }
        }
    }
}

struct Surface<'a> {
    curve: &'a Curve,
    run: &'a CurveRun,
    points: &'a [CurvePoint],
    search: projection::Search<'a>,
}

fn station(a: &CurvePoint, b: &CurvePoint, s: f64) -> CurvePoint {
    if s <= a.along {
        return *a;
    }
    if s >= b.along {
        return *b;
    }
    hermite(a, b, (s - a.along) / (b.along - a.along))
}

struct Wall {
    pos: Vec3,
    n: Vec3,
    residual: f64,
    p: CurvePoint,
    angle: f64,
}

impl Surface<'_> {
    fn vertex(&self, p: &CurvePoint, angle: f64, i: usize) -> (Vec3, Vec3) {
        let a = self.points[i - 1];
        let b = self.points[i];
        let t = (p.along - a.along) / (b.along - a.along).max(1e-9);
        let g = self.run.first as usize + i;
        let slope_at = |k| self.curve.slope(k, self.run.first, self.run.count);
        let slope = slope_at(g - 1) * (1. - t) + slope_at(g) * t;
        self.curve.vertex_with_sites(
            p,
            angle,
            slope,
            self.run.trunk,
            self.run.root,
            self.run.aerial,
            self.curve.carries_relief(self.run),
            CambialSite::on(&self.curve.sites, self.run.first),
            self.curve.fillet(self.run.first),
        )
    }

    fn wall(&self, x: Vec3) -> Wall {
        let (i, mut s) = self.search.nearest(self.points, x);
        let a = &self.points[i - 1];
        let b = &self.points[i];
        let mut p = station(a, b, s);
        for _ in 0..3 {
            s += (x - p.centre).dot(p.normal.cross(p.binormal)) * (b.along - a.along)
                / a.centre.distance(b.centre).max(1e-9);
            p = station(a, b, s);
        }
        let v = x - p.centre;
        let angle = v.dot(p.binormal).atan2_fixed(v.dot(p.normal));
        let (pos, n) = self.vertex(&p, angle, i);
        let residual = (x - pos).dot((pos - p.centre).normalized());
        Wall {
            pos,
            n,
            residual,
            p,
            angle,
        }
    }

    // Recheck the profiled cap after shoulder expansion. Find the largest
    // concentric disk fitting the actual bearer including its valleys.
    fn contraction(&self, parent: &Self) -> f32 {
        let p = &self.points[0];
        let mut scale = 1.;
        for j in 0..64 {
            let radial = self.vertex(p, TAU * j as f64 / 64., 1).0 - p.centre;
            let outside = |t| parent.wall(p.centre + radial * t).residual > 0.;
            if outside(scale) {
                let mut lo = 0.;
                for _ in 0..12 {
                    let mid = (lo + scale) * 0.5;
                    if outside(mid) {
                        scale = mid
                    } else {
                        lo = mid
                    }
                }
                scale = lo * 0.99;
            }
        }
        (1. - scale) as f32
    }

    fn crossing(
        &self,
        parent: &Self,
        angle: f64,
        w: f64,
        r: f64,
        reference: f64,
        contraction: f64,
    ) -> Option<[f32; 16]> {
        let cap = self.points[0].along;
        let end = self.points.last()?.along;
        for (j, pair) in self.points.windows(2).enumerate() {
            let eval = |s| {
                let p = station(&pair[0], &pair[1], s);
                let (x, _) = self.vertex(&p, angle, j + 1);
                let x = x.lerp(
                    p.centre,
                    contraction * (1. - smoothstep(0., 0.45 * r, s - cap)),
                );
                (parent.wall(x), p, (x - p.centre).normalized())
            };
            let span = [pair[0].along, pair[1].along];
            if span[1] <= span[0] {
                continue;
            }
            let outside = eval(span[1]).0.residual;
            if outside <= 0. {
                continue;
            }
            let inside = eval(span[0]).0.residual;
            if inside >= 0. {
                return None;
            }
            let s = rise(span, [inside, outside], 0.00005 * r, |s| eval(s).0.residual);
            let (hit, p, rad) = eval(s);
            let tangent = rad - hit.n * rad.dot(hit.n);
            let weight = w
                * smoothstep(0., 0.45 * r, s - cap)
                * smoothstep(0., 0.9 * r, end - s)
                * smoothstep(0., 0.15, hit.n.dot(p.normal.cross(p.binormal)))
                * smoothstep(0., 0.2, tangent.length());
            if weight as f32 <= 0. {
                return None;
            }
            // A meridian facing into the crotch has little free parent wall.
            let opening = smoothstep(-0.65, 0.25, rad.dot(hit.n));
            let q = parent.wall(hit.pos + tangent.normalized() * ((0.23 + 0.07 * opening) * r));
            let n = q.n;
            let u = (tangent - n * tangent.dot(n)).normalized();
            if u.length_squared() < 0.99 {
                return None;
            }
            let x = q.pos;
            let a = parent.signal(&q);
            let (drawn, parent_r) = self
                .curve
                .bark_chart(&q.p, q.angle, parent.run.trunk, false);
            // The flare's fan, as far as the bark has relief to line up:
            // smooth bark keeps the grain it had.
            let plain = fluting::grain_angle(
                self.curve.spiral_grain,
                q.p.along,
                self.curve.height,
                q.angle,
                false,
            );
            let relief = self.curve.relief_gate_at(q.p.radius, q.p.centre.y);
            let turn = plain + (drawn - plain) * relief;
            let chart = parent_chart(q.p.along - cap, turn, parent_r, reference);
            return Some(
                [
                    s,
                    weight,
                    x.x,
                    x.y,
                    x.z,
                    n.x,
                    n.y,
                    n.z,
                    u.x,
                    u.y,
                    u.z,
                    a,
                    0.,
                    0.,
                    0.,
                    chart as f64,
                ]
                .map(|v| v as f32),
            );
        }
        None
    }

    fn signal(&self, q: &Wall) -> f64 {
        let c = self.curve;
        if c.cambial_fluting == 0. {
            return 0.;
        }
        let s = q.p.along;
        let rate = fluting::spiral_phase(c.spiral_grain, s, c.height).1;
        let sites = CambialSite::on(&c.sites, self.run.first);
        let g = vascular::profile(sites, s, q.angle, rate);
        let contact = c.fillet(self.run.first).and_then(|f| f.sample(s, q.angle));
        vascular::transfer(g, contact.as_ref().map(|z| z.signal)).x
            * fluting::cambial_weight(q.p.radius, false)
    }
}

#[cfg(test)]
mod tests;

// Relative to the attachment, signed distance and positive radius map
// rationally into bounded fields without clipping a tall or tapered parent.
// 11:10:9 bits plus an exponent bias keep the wire word normal and finite.
fn parent_chart(ds: f64, angle: f64, radius: f64, reference: f64) -> f32 {
    let turn = ((angle.rem_euclid(TAU) * (2048. / TAU)).round() as u32) & 2047;
    let s = (512. + 512. * ds / (reference + ds.abs()))
        .round()
        .clamp(1., 1023.) as u32;
    let r = (511. * radius / (reference + radius))
        .round()
        .clamp(1., 510.) as u32;
    f32::from_bits(0x0080_0000 + (turn | (s << 11) | (r << 21)))
}
