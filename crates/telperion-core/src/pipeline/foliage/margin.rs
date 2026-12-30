//! Where a leaf's own margin lies on the mesh that carries it, matching
//! `boundary` in the materials' `leaf_bake.wgsl`: the one CPU description of
//! it. What a leaf covers is this outline, not the mesh under it.
use super::Element;
use crate::math::Transcendental;

/// How round a leaf's section is, then its outline (`AnatomyGeometry`).
pub type Outline = [f32; 13];

/// The outline of a leaf whose section is `round`.
pub(in crate::pipeline) fn outline(round: f64, cut: [f32; 12]) -> Outline {
    let mut leaf = [round as f32; 13];
    leaf[1..].copy_from_slice(&cut);
    leaf
}

#[inline]
pub fn clamp01(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

#[inline]
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[cfg_attr(target_arch = "wasm32", inline(never))]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp01((x - edge0) / (edge1 - edge0));
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// The main veins furthest from the middle one stand this many radians from it.
const LAST: f32 = 1.41;

/// A place on the blade seen from its nearest main vein.
#[derive(Clone, Copy)]
pub struct Ray {
    /// How far along the vein, one at its end, and how far across it.
    pub along: f32,
    pub across: f32,
    /// The vein's direction.
    pub axis: [f32; 2],
    /// How much of the vein is grown: the last pair is by degree. Until it is,
    /// the vein inside it, along and across, holds the blade there.
    pub grown: f32,
    inner: [f32; 2],
    /// How far from where the veins meet, and turned how far from the middle.
    out: f32,
    turn: f32,
    /// Its turn counted in veins, and between two veins' turns the radians.
    place: f32,
    apart: f32,
    vein: f32,
}

/// How far a blade stands whole between its main veins.
#[inline]
fn whole(v: &Outline) -> f32 {
    1.0 - v[5]
}

/// Where the main veins meet, along the blade. A blade whole between them has
/// a base below that. Lobes behind the stalk bring them to its end.
#[inline]
fn stalk(v: &Outline) -> f32 {
    0.085 + below(v)
}

#[inline]
fn below(v: &Outline) -> f32 {
    mix(0.15 * whole(v), v[11] - 0.085, (10.0 * v[11]).min(1.0))
}

/// How far a palmate base has turned from the knob at the stalk into lobes
/// behind it: from three hundredths on it is all lobes.
#[inline]
fn turned(v: &Outline) -> f32 {
    (v[11] / 0.03).min(1.0)
}

/// How far a main vein reaches that stands `i` times 0.47 radians out.
#[inline]
fn reach(i: f32, v: &Outline) -> f32 {
    (0.91 - 0.038 * i.abs() - 0.033 * i * i + 0.008 * i) * ((0.915 - below(v)) / 0.915)
}

#[inline]
pub fn ray_frame(s: f32, side: f32, v: &Outline) -> Ray {
    let x = s - stalk(v);
    // The veins reach further from a lower stalk's end: as much narrower, the
    // blade keeps its width.
    let held = (0.915 - below(v)) / (0.915 - 0.15 * whole(v));
    // Its veins sway, but the notch behind their meeting point lies straight
    // on the stalk.
    let sway = mix(x, x.max(0.0), turned(v));
    let y = side * 0.61 * held
        + 0.011 * (7.5 * sway).sin_fixed()
        + 0.004 * (17.0 * sway + side).sin_fixed();
    // Pairs beside the middle vein, the last perhaps part grown.
    let pairs = 0.5 * (v[9] - 1.0);
    let last = pairs.ceil();
    let spread = (3.0 / pairs.max(0.01)).min(1.67);
    let apart = 0.47 * spread;
    let turn = y.atan2_fixed(x);
    let index = (turn / apart).round().clamp(-last, last);
    let grown = match index.abs() == last && last > 0.0 {
        true => pairs - (last - 1.0),
        false => 1.0,
    };
    let from = |index: f32| {
        let angle = index * apart;
        let (ax, ay) = (angle.cos_fixed(), angle.sin_fixed());
        let along = (x * ax + y * ay) / reach(index * spread, v);
        ([along, x * (-ay) + y * ax], [ax, ay])
    };
    let ([along, across], axis) = from(index);
    Ray {
        along,
        across,
        axis,
        grown,
        inner: from(index - 1.0_f32.copysign(index)).0,
        out: (x * x + y * y).sqrt(),
        turn,
        place: turn.abs() / apart,
        apart,
        vein: index.abs(),
    }
}

/// How far inside its edge a place lies on the blade that stands whole between
/// the main veins, seen from where they meet: out to every vein's end, and
/// between two of them as far as it is whole.
#[inline]
fn web(side: f32, ray: &Ray, teeth: f32, v: &Outline) -> f32 {
    let turn = ray.turn.abs();
    // Behind the last vein the edge runs on to the stalk.
    let end = reach((turn / 0.47).min(3.0) * ray.turn.signum(), v);
    let foot = stalk(v);
    let lobes = turned(v);
    let rest = mix(foot, foot.max(0.31), lobes);
    let fall = (-0.42 * (turn - LAST).max(0.0) / (end - rest).max(0.05)).exp_fixed();
    let rim = mix(rest, end, fall);
    let behind = lobes * smoothstep(LAST, LAST + 0.2, turn);
    // From a vein's end, nought, to the middle between it and the next. About a
    // vein not yet grown the edge is all such a middle.
    let open = whole(v);
    let x = clamp01(2.0 * (ray.place - ray.vein).abs() / (4.0 * open).clamp(0.001, 1.0));
    let x = mix(1.0, x, ray.grown);
    let point = (1.0 - x).powf_fixed(0.8);
    let round = (1.0 - x.powf_fixed(2.6)).max(0.0).sqrt();
    let lobe = mix(point, round, v[10]).max(0.6 * behind);
    // Teeth cut towards the stalk, so the edge never folds back on itself, and
    // are counted from the middle between two veins, the bottom of one, so none
    // is cut off there.
    let q = fract((0.57 * ray.apart * v[8] + 0.15 * side) * (x - 1.0) + 0.7);
    let saw = (q / 0.7).min((1.0 - q) / 0.3) * smoothstep(0.1, 0.6, x);
    let edge = rim * mix(open, 1.0, lobe) * (1.0 - 0.13 * teeth * saw);
    // Behind the stalk the lobes end where the blade does, and run in to the
    // stalk's end.
    let floor = 1.15 * foot / (-turn.cos_fixed()).max(0.05);
    let low = edge * floor / (edge * edge + floor * floor).sqrt();
    let notch = smoothstep(0.0, 0.75, std::f32::consts::PI - turn).sqrt();
    mix(edge, mix(foot - v[11], low, notch), behind) - ray.out
}

#[inline]
fn tooth(along: f32, across: f32, count: f32) -> f32 {
    let phase = fract(
        along * count - 1.9 * across
            + 0.21 * (19.0 * along + across).sin_fixed()
            + 0.09 * (45.0 * along).sin_fixed(),
    );
    (phase / 0.86).min((1.0 - phase) / 0.14) * smoothstep(0.0, 1.0, count)
}

/// Lobe, ray and tooth depth, each dormant without its count, and how far
/// they cut the blade together: zero leaves it whole.
#[inline]
pub fn cuts(v: &Outline) -> [f32; 4] {
    let lobes = v[5] * v[4].min(1.0);
    let fan = v[6];
    let teeth = v[7] * v[8].min(1.0);
    let carrier = (10.0 * fan.max(lobes.max(teeth)).max(10.0 * v[11].max(v[12]))).min(1.0)
        * (1.0 - 2.0 * v[0]).max(0.0);
    [lobes, fan, teeth, carrier]
}

/// The blade's width at `s` before lobes and teeth, one at its widest.
#[inline]
pub fn blade_envelope(s: f32, v: &Outline) -> f32 {
    let width = profile(s, v);
    match basal(s, v) {
        // The flank runs on into the lobe: as wide and as steep as the blade
        // where they meet, and no narrower than the lobe hangs below.
        Some([apart, round, top]) => {
            let left = (1.0 - width / top).max(0.0);
            mix(apart, width + apart * left * left, round)
        }
        None => width,
    }
}

/// Behind the stalk's end a blade is two lobes: how far from the midrib they
/// hang lowest, how far up their round at `s` is, and the blade's width at the
/// stalk's end.
#[inline]
fn basal(s: f32, v: &Outline) -> Option<[f32; 3]> {
    (s < v[11]).then(|| {
        let down = 1.0 - s / v[11];
        let top = profile(v[11], v);
        let apart = (0.5 * top).min(0.35);
        [apart, (1.0 - down * down).max(0.0).sqrt(), top]
    })
}

/// How far out the notch between the lobes behind the stalk reaches at `s`.
#[inline]
fn notch(s: f32, v: &Outline) -> Option<f32> {
    basal(s, v).map(|[apart, round, _]| apart * mix(1.0 - s / v[11], 1.0 - round, 0.5))
}

/// The blade's width at `s` without the lobes behind its stalk. A base that
/// grows back past the stalk grows broad with it, however pointed it was.
#[inline]
fn profile(s: f32, v: &Outline) -> f32 {
    let widest = v[1].clamp(0.05, 0.95);
    let t = (s / widest).min((1.0 - s) / (1.0 - widest));
    let rise = (1.5707963 * t).sin_fixed().max(0.0);
    if s >= widest {
        if v[12] > LEAST_TIP {
            return drawn_out(s, widest, v);
        }
        return rise.powf_fixed(v[3]);
    }
    let width = rise.powf_fixed(v[2]);
    if v[11] == 0.0 {
        return width;
    }
    let broad = rise.powf_fixed(v[2].min(0.5));
    mix(width, broad, broadened(widest, v))
}

/// A shorter drip tip than this is none: single precision could not tell the
/// place where it begins from the blade's end.
const LEAST_TIP: f32 = 1e-6;

/// The upper blade's width where its tip runs out: the blade closes where the
/// drip tip begins, and runs into it in a hollow curve.
#[inline]
fn drawn_out(s: f32, widest: f32, v: &Outline) -> f32 {
    let closes = drip(v);
    let long = 1.0 - closes;
    let left = (1.0 - (s - widest) / (closes - widest)).max(0.0);
    let hollow = (1.5 * long).min(0.2);
    let blade =
        (1.5707963 * left).sin_fixed().powf_fixed(v[3]) * left * (1.0 + hollow) / (left + hollow);
    let slope = (30.0 * long).min(1.5).min(0.12 / long);
    // It adds to the square what the blade leaves of it, so it falls with both.
    let point = (slope * (1.0 - s)).min(0.2);
    (blade * blade + point * point * (1.0 - blade * blade)).sqrt()
}

/// Where along the blade a drip tip begins. It leaves the blade above its
/// widest place a quarter of its length.
#[inline]
fn drip(v: &Outline) -> f32 {
    let widest = v[1].clamp(0.05, 0.95);
    (1.0 - v[12]).max(widest + 0.25 * (1.0 - widest))
}

/// How far a base has grown broad: all the way at 0.06, and later the more its
/// leaf gains by it, so that a leaf of little area does not leap.
#[inline]
fn broadened(widest: f32, v: &Outline) -> f32 {
    // The mean of a quarter wave to the power of `full`, within a fiftieth.
    let mean = |full: f32| 1.0 / (1.0 + 1.5707963 * full).sqrt();
    let base = widest * mean(v[2]);
    let gain = widest * mean(v[2].min(0.5)) - base;
    let all = base + (1.0 - widest) * mean(v[3]);
    (v[11] / (0.14 * gain / all).max(0.06)).min(1.0)
}

/// How far out the mesh under a cut blade reaches: `half_width` in
/// `outline.rs`. A whole blade's coordinate is one at its own edge.
#[inline]
pub fn mesh_reach(s: f32, v: &Outline) -> f32 {
    let [_, fan, _, carrier] = cuts(v);
    let axial = (1.07 * blade_envelope(s, v) + 0.025).min(1.0);
    let end = 4.6 + 5.4 * v[10];
    mix(1.0, mix(axial, (end * (1.0 - s)).min(1.0), fan), carrier)
}

/// How far inside a ray's own edge a place `along` and `across` it lies.
#[inline]
fn ray_edge([along, across]: [f32; 2], teeth: f32, v: &Outline) -> f32 {
    let a = clamp01(along);
    let breadth =
        (0.047 + 0.106 * (3.14159265 * a.powf_fixed(0.85)).sin_fixed()) * (1.0 - 0.57 * a);
    let bend = ((along - 0.75) / 0.25).max(0.0);
    let round = (1.0 - bend * bend).max(0.0).sqrt();
    let taper = mix((3.3 * (1.0 - along)).min(1.0), round, v[10]);
    let saw = tooth(a, across.abs() * 3.0, v[8]);
    let edge = breadth * taper * (1.0 - 0.35 * teeth * saw) - across.abs();
    edge.min(along * 0.25)
}

/// How far inside the neck a place lies on which the main veins stand above
/// the stalk's end: no wider than one of them, whatever is cut between them.
#[inline]
fn neck(s: f32, r: f32, v: &Outline) -> f32 {
    let rise = (s - v[11]).min(0.047) - 0.61 * r;
    rise.min(stalk(v) + 0.047 - s)
}

/// Kept as one copy: the module for the web has a ceiling, and this is most of
/// the law.
#[inline(never)]
fn boundary(s: f32, side: f32, ray: &Ray, v: &Outline) -> f32 {
    let n = v[4];
    let [lobes, fan, teeth, carrier] = cuts(v);
    let r = side.abs();
    if carrier == 0.0 {
        return 1.0 - s.max(r);
    }
    let envelope = blade_envelope(s, v);
    let phase = n * (s - 0.04 * r + 0.015 * (10.0 * s + side).sin_fixed() + 0.014 * side) - 0.5;
    let wave = 0.5 + 0.5 * (6.2831853 * phase).cos_fixed();
    let rounded = (1.0 - (1.0 - wave).powf_fixed(1.42) + 0.006).sqrt() - 0.077;
    // A pointed lobe leans to the tip and runs straight to its point.
    let q = fract(n * (s - 0.2 * r + 0.01 * side));
    let pointed = (q / 0.68).min((1.0 - q) / 0.32).powf_fixed(1.25);
    let crest = mix(rounded, pointed, 1.0 - v[10]);
    let tip = 1.0 - smoothstep(0.80, 0.98, s);
    let bulb = (1.0 - (2.0 * s - 1.0).abs().powi(2)).max(0.0).sqrt();
    let contour = mix(envelope, bulb, 0.72 * lobes * v[10]);
    let width = contour * (1.0 - lobes * mix(0.15, 0.84 - 0.88 * crest, tip));
    // A drip tip has no teeth.
    let toothed = match v[12] > LEAST_TIP {
        true => {
            let begins = drip(v);
            teeth * (1.0 - smoothstep(1.5 * begins - 0.5, begins, s))
        }
        false => teeth,
    };
    let axial = width * (1.0 - 0.115 * toothed * tooth(s, r, v[8])) - r;
    let axial = notch(s, v).map_or(axial, |notch| axial.min(r - notch));
    // Where the blade stands whole its own edge has the teeth, and a vein's
    // stays just inside it.
    let own = teeth * (1.0 - 5.0 * whole(v)).max(0.0);
    let mut finger = ray_edge([ray.along, ray.across], own, v);
    if ray.grown < 1.0 {
        finger = mix(ray_edge(ray.inner, own, v), finger, ray.grown);
    }
    finger -= 0.02 * whole(v);
    let bx = s - 0.102;
    let by = 0.55 * side;
    let base = 0.102 * (1.0 - turned(v)) - (bx * bx + by * by).sqrt();
    let mut palm = base.max(finger.min(s - 0.055 + 0.012 * (side * 6.0).sin_fixed()));
    if v[11] > 0.0 {
        palm = palm.max(neck(s, r, v));
    }
    let between = (web(side, ray, teeth, v) - palm).max(0.0);
    let palm = palm + between * (50.0 * whole(v)).min(1.0);
    mix(1.0 - s.max(r), mix(axial, 3.0 * palm, fan), carrier)
}

/// How near the margin a point of the blade lies, one at the margin, and its
/// signed distance inside the drawn outline: the leaf is cut where that is
/// negative.
#[inline]
pub fn margin(s: f32, side: f32, ray: &Ray, v: &Outline) -> [f32; 2] {
    let edge = 1.0 - boundary(s, side, ray, v);
    [edge, 1.0 - edge + 0.1 * smoothstep(0.0, 0.5, v[0])]
}

/// A leaf's outline, which its mesh is cut to, and its vertices' coordinates.
pub(in crate::pipeline) type Cutout<'a> = (&'a Cut, &'a [[f32; 2]]);

/// The place on the leaf as `near` to each corner of a triangle as given, one
/// in all.
pub(in crate::pipeline) fn between(on: &[[f32; 2]; 3], near: [f64; 3]) -> [f64; 2] {
    [0, 1].map(|k| (0..3).map(|i| near[i] * f64::from(on[i][k])).sum())
}

/// Cells along each side of a `Cut`.
const CELLS: usize = 128;

/// The cells of a leaf's coordinates that lie inside its outline: a bit along
/// the blade, a row across it.
pub(in crate::pipeline) struct Cut([u128; CELLS]);

impl Cut {
    /// None where nothing cuts the margin: the mesh is then the outline.
    pub(in crate::pipeline) fn of(element: &Element) -> Option<Self> {
        let anatomy = element.anatomy.as_ref();
        let anatomy = anatomy.filter(|_| element.coords.len() == 2 * element.positions.len())?;
        let leaf = outline(element.section_roundness, anatomy.outline);
        if cuts(&leaf)[3] == 0.0 {
            return None;
        }
        let at = |k: usize| (k as f32 + 0.5) / CELLS as f32;
        let inside = |x: usize, y: usize| {
            let (s, side) = (at(x), 2.0 * at(y) - 1.0);
            margin(s, side, &ray_frame(s, side, &leaf), &leaf)[1] >= 0.0
        };
        let row = |y| (0..CELLS).fold(0, |row, x| row | u128::from(inside(x, y)) << x);
        Some(Self(std::array::from_fn(row)))
    }

    /// How much of a mesh lies past the outline, as a share of what is within.
    pub(in crate::pipeline) fn spill(&self, e: &Element, drawn: &[u32]) -> f64 {
        /// Places asked along each side of a triangle.
        const PLACES: u32 = 12;
        let at = |i: u32| (f64::from(i) + 1.0 / 3.0) / f64::from(PLACES);
        let places = (0..PLACES).flat_map(|i| (0..PLACES - i).map(move |j| (at(i), at(j))));
        let on = e.coords.as_chunks::<2>().0;
        let (mut within, mut past) = (0.0, 0.0);
        for t in drawn.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| e.positions[i as usize]);
            let on = t.map(|i| on[i as usize]);
            let area = (b - a).cross(c - a).length();
            for (u, v) in places.clone() {
                match self.holds(between(&on, [1.0 - u - v, u, v])) {
                    true => within += area,
                    false => past += area,
                }
            }
        }
        past / within
    }

    /// Whether the leaf is drawn at a place `along` and `across` it. A petiole
    /// has the base's coordinates, and is never cut.
    pub(in crate::pipeline) fn holds(&self, [along, across]: [f64; 2]) -> bool {
        let cell = |v: f64| ((v * CELLS as f64) as usize).min(CELLS - 1);
        along <= 0.0 || self.0[cell(0.5 + 0.5 * across)] >> cell(along) & 1 == 1
    }
}

#[cfg(test)]
#[path = "margin_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "margin_base_tests.rs"]
mod base_tests;

#[cfg(test)]
#[path = "margin_tip_tests.rs"]
mod tip_tests;
