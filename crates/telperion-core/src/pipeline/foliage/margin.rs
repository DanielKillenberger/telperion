//! Where a leaf's own margin lies on the mesh that carries it, matching
//! `boundary` in the materials' `leaf_bake.wgsl`: the one CPU description of
//! it. What a leaf covers is this outline, not the mesh under it.
use super::Element;
use crate::math::Transcendental;

/// How round a leaf's section is, then its outline (`AnatomyGeometry`).
pub type Outline = [f32; 9];

/// The outline of a leaf whose section is `round`.
pub(in crate::pipeline) fn outline(round: f64, cut: [f32; 8]) -> Outline {
    let mut leaf = [round as f32; 9];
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

#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = clamp01((x - edge0) / (edge1 - edge0));
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn fract(x: f32) -> f32 {
    x - x.floor()
}

#[inline]
pub fn ray_frame(s: f32, side: f32) -> [f32; 4] {
    let x = s - 0.085;
    let qx = x;
    let qy = side * 0.61 + 0.011 * (7.5 * x).sin_fixed() + 0.004 * (17.0 * x + side).sin_fixed();
    let index = (qy.atan2_fixed(qx.max(0.00001)) / 0.47)
        .round()
        .clamp(-3.0, 3.0);
    let angle = index * 0.47;
    let ax = angle.cos_fixed();
    let ay = angle.sin_fixed();
    let reach = 0.91 - 0.038 * index.abs() - 0.033 * index * index + 0.008 * index;
    [(qx * ax + qy * ay) / reach, qx * (-ay) + qy * ax, ax, ay]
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
    let carrier = (10.0 * fan.max(lobes.max(teeth))).min(1.0) * (1.0 - 2.0 * v[0]).max(0.0);
    [lobes, fan, teeth, carrier]
}

/// The blade's width at `s` before lobes and teeth, one at its widest.
#[inline]
fn blade_envelope(s: f32, v: &Outline) -> f32 {
    let widest = v[1].clamp(0.05, 0.95);
    let t = (s / widest).min((1.0 - s) / (1.0 - widest));
    let exp_p = if s < widest { v[2] } else { v[3] };
    (1.5707963 * t).sin_fixed().max(0.0).powf_fixed(exp_p)
}

/// How far out the mesh under a cut blade reaches: `half_width` in
/// `outline.rs`. A whole blade's coordinate is one at its own edge.
#[inline]
pub fn mesh_reach(s: f32, v: &Outline) -> f32 {
    let [_, fan, _, carrier] = cuts(v);
    let axial = (1.07 * blade_envelope(s, v) + 0.025).min(1.0);
    mix(1.0, mix(axial, (4.6 * (1.0 - s)).min(1.0), fan), carrier)
}

#[inline]
fn boundary(s: f32, side: f32, ray: [f32; 4], v: &Outline) -> f32 {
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
    let tip = 1.0 - smoothstep(0.80, 0.98, s);
    let bulb = (1.0 - (2.0 * s - 1.0).abs().powi(2)).max(0.0).sqrt();
    let contour = mix(envelope, bulb, 0.72 * lobes);
    let width = contour * (1.0 - lobes * mix(0.15, 0.84 - 0.88 * rounded, tip));
    let axial = width * (1.0 - 0.115 * teeth * tooth(s, r, v[8])) - r;
    let a = clamp01(ray[0]);
    let breadth =
        (0.047 + 0.106 * (3.14159265 * a.powf_fixed(0.85)).sin_fixed()) * (1.0 - 0.57 * a);
    let taper = (3.3 * (1.0 - ray[0])).min(1.0);
    let saw = tooth(a, ray[1].abs() * 3.0, v[8]);
    let finger = breadth * taper * (1.0 - 0.35 * teeth * saw) - ray[1].abs();
    let bx = s - 0.102;
    let by = 0.55 * side;
    let base = 0.102 - (bx * bx + by * by).sqrt();
    let palm =
        base.max(finger.min((ray[0] * 0.25).min(s - 0.055 + 0.012 * (side * 6.0).sin_fixed())));
    mix(1.0 - s.max(r), mix(axial, 3.0 * palm, fan), carrier)
}

/// How near the margin a point of the blade lies, one at the margin, and its
/// signed distance inside the drawn outline: the leaf is cut where that is
/// negative.
#[inline]
pub fn margin(s: f32, side: f32, ray: [f32; 4], v: &Outline) -> [f32; 2] {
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
            margin(s, side, ray_frame(s, side), &leaf)[1] >= 0.0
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
