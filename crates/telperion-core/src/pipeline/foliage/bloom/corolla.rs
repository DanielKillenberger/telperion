//! A corolla grows up a common wall, then opens into the same blades
//! as a free flower. The wall and lips share their rim indices: both
//! area-weighted normals and petal coordinates cross the joint.
use super::*;

/// Local +X is ventral. The cosine separates two dorsal from three ventral
/// petals at five, and the central lower lip gets the most extra growth.
fn posture(p: &BloomParams, ventral: f64) -> (f64, f64, f64) {
    let bias = p.bilateral_symmetry * ventral;
    let angle = p.open
        + bias
            * if bias < 0.0 {
                0.75 * p.open
            } else {
                110.0 - p.open
            };
    let (s, c) = angle.to_radians().sin_cos_fixed();
    (s, c, 1.0 + p.lower_lip_scale * bias.max(0.0) * ventral)
}

const ROWS: usize = 5;
const SIDES: usize = 16;

fn radius(p: &BloomParams) -> f64 {
    p.corolla_fusion
        * (1. + 0.5 * (1. - p.corolla_fusion))
        * (p.petal_width * p.petals / TAU).min(0.65 * p.petal_length)
}

/// The part inside the common tube stands nearly upright. Only the
/// length beyond its rim opens freely. As the tube recedes to zero the
/// free quad recovers both the original opening and the original width.
pub(super) fn filament(
    p: &BloomParams,
    e: &mut Element,
    radial: Vec3,
    size: f64,
    indices: &mut Vec<u32>,
) {
    let r = radius(p);
    let height = p.corolla_fusion * p.petal_length;
    let angle = (0.5 * p.open).to_radians();
    let inside = angle.min((0.12 * r).atan2_fixed(height));
    let (s, c) = inside.sin_cos_fixed();
    let length = p.stamen_length * size;
    let enclosed = length.min(height / c);
    let bend = (Vec3::Y * c + radial * s) * enclosed;
    let half = 0.5 * p.stamen_width * size;
    let across = Vec3::Y.cross(radial);
    let narrow = across * half.min(0.1 * r);
    let mut strip = |a: Vec3, b: Vec3, width: Vec3| {
        let start = e.positions.len() as u32;
        for v in [a - width, a + width, b + width, b - width] {
            store(e, v, 0.0, 0.0);
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|i| start + i));
    };
    strip(Vec3::ZERO, bend, narrow);
    if length - enclosed > 4.0 * f64::from(f32::EPSILON) * enclosed {
        let free = length - enclosed;
        let (s, c) = (inside + (angle - inside) * (1.0 - p.corolla_fusion)).sin_cos_fixed();
        // Exposed filaments lean towards the hood, remaining a mirrored
        // pair on opposite sides of the dorsoventral plane.
        let lift = 0.7 * p.bilateral_symmetry * smooth(2.0 * p.corolla_fusion);
        let outward = radial.rotate(Vec3::Y, -lift * radial.z);
        let tip = bend + (Vec3::Y * c + outward * s) * free;
        let width = across * half.min(0.1 * r + free);
        let arch = p.bilateral_symmetry * p.corolla_fusion;
        if arch > 0. && free > 1e-5 * length {
            let middle = bend.lerp(tip, 0.5) - Vec3::X * (0.08 * arch * free);
            strip(bend, middle, width);
            strip(middle, tip, width);
        } else {
            strip(bend, tip, width);
        }
    }
}

fn store(e: &mut Element, v: Vec3, t: f64, u: f64) -> u32 {
    let i = e.positions.len() as u32;
    e.positions.push(Vec3::new(
        v.x as f32 as f64,
        v.y as f32 as f64,
        v.z as f32 as f64,
    ));
    e.coords.extend([t as f32, u as f32]);
    i
}

/// Radius and axial derivative of the same profile on both sides of the
/// weld. Round out each sector, with a horizontal tangent at its margins.
fn profile(p: &BloomParams, t: f64, u: f64, cos: f64, share: f64) -> (f64, f64) {
    let lobe = 0.07 * (share * (1. + (PI * u).cos_fixed()) - 1.);
    let flare = 0.4 + 0.12 * p.petal_curl + 0.16 * p.bilateral_symmetry * cos + lobe;
    let r = radius(p);
    (
        r * (0.32 + t * (0.28 + t * flare)),
        r * (0.28 + 2. * t * flare),
    )
}

fn polar(angle: f64, r: f64, y: f64) -> Vec3 {
    let (s, c) = angle.sin_cos_fixed();
    Vec3::new(r * c, y, r * s)
}

fn wall(p: &BloomParams, e: &mut Element, count: usize) {
    let n = count * SIDES;
    let step = TAU / p.petals;
    for row in 0..=ROWS {
        let t = row as f64 / ROWS as f64;
        for i in 0..n {
            let j = (i / SIDES) as f64;
            let v = (i % SIDES) as f64 / SIDES as f64;
            let u = 2. * v - 1.;
            let share = (p.petals - j).min(1.);
            let turn = step * (j - 0.5 + v * share);
            let (r, _) = profile(p, t, u, turn.cos_fixed(), share);
            let a = store(
                e,
                polar(turn, r, p.petal_length * p.corolla_fusion * t),
                p.corolla_fusion * t,
                u.abs(),
            );
            if row < ROWS {
                let b = (row * n + (i + 1) % n) as u32;
                let k = n as u32;
                e.indices.extend([a, b, b + k, a, b + k, a + k]);
            }
        }
    }
    // The pedicel ends at zero. Raise the eye just above that seat so
    // the end of the stalk cannot show through the centre of the throat.
    let eye = store(e, Vec3::Y * (radius(p) * 0.055), 0., 0.);
    for i in 0..n {
        e.indices.extend([eye, ((i + 1) % n) as u32, i as u32]);
    }
}

// The rim and cleft can be smaller than a packed spacing at their anchor.
fn append(e: &mut Element, tri: [u32; 3]) {
    let [a, b, c] = tri.map(|i| e.positions[i as usize]);
    if (b - a).cross(c - a).length_squared() > 0. {
        e.indices.extend(tri);
    }
}

const LENGTHS: usize = 8;

// Sample the original four intervals and two half-widths while the
// flower leaves the dormant corner. The last strip follows the point
// or the sixteen intervals of outline::notch, including both shoulders.
fn blade_sample(petal: &Element, row: usize, k: usize, u: f64) -> Vec3 {
    let v = &petal.positions;
    let sample = |i: usize| match i {
        0 => v[0],
        4 if v.len() == 21 => v[10],
        4 => {
            v[match k {
                0 => 7,
                16 => 9,
                1..=8 => 29 - k,
                _ => 20 + k,
            }]
        }
        _ => {
            let m = 3 * i - 1;
            v[m].lerp(v[if u < 0. { m - 1 } else { m + 1 }], u.abs())
        }
    };
    let i = row / 2;
    if row % 2 == 0 {
        sample(i)
    } else {
        sample(i).lerp(sample(i + 1), 0.5)
    }
}

fn lip(p: &BloomParams, e: &mut Element, j: usize, count: usize, petal: &Element) {
    let f = p.corolla_fusion;
    let share = (p.petals - j as f64).min(1.);
    let free = (1. - f) * share;
    if free <= 8. * f64::from(f32::EPSILON) {
        return;
    }
    let arc = PI * share / p.petals;
    let centre = TAU * (j as f64 - 0.5) / p.petals + arc;
    let cos = centre.cos_fixed();
    let (sin_open, cos_open, growth) = posture(p, cos);
    let length = p.petal_length * free * growth;
    let dorsal = p.bilateral_symmetry * (-cos).max(0.);
    let height = p.petal_length * f;
    let weight = smooth(5. * (f + p.bilateral_symmetry));
    let mut prev = if f > 0. {
        std::array::from_fn::<_, { SIDES + 1 }, _>(|k| {
            (ROWS * count * SIDES + (j * SIDES + k) % (count * SIDES)) as u32
        })
    } else {
        [store(e, Vec3::ZERO, 0., 0.); SIDES + 1]
    };
    for row in 1..=LENGTHS {
        let t = row as f64 / LENGTHS as f64;
        let mut next = [0; SIDES + 1];
        for k in 0..=SIDES {
            let u = 2. * k as f64 / SIDES as f64 - 1.;
            let turn = centre + arc * u;
            let (base, dr) = profile(p, 1., u, turn.cos_fixed(), share);
            // Integrate the tangent through the bend. It starts in the
            // direction of the last wall generator and finishes at the
            // opening angle of this petal. No plane spans a curved arc.
            let slope = dr.atan2_fixed(height);
            let (s, c) = slope.sin_cos_fixed();
            let bend = 0.34 * smooth(f / 0.22);
            let tube = if t < bend {
                t * (1. - 0.5 * t / bend)
            } else {
                0.5 * bend
            };
            let (edge, round) = (u * PI * 0.5).sin_cos_fixed();
            let notch = p.petal_notch * (1. - smooth(u.abs() * 2.4));
            let extent = 1. - (1. - p.petal_widest) * (1. - round) - notch;
            let run = (t - tube) * extent;
            // The dorsal hood bends inward progressively beyond the shared rim.
            let curl = (0.60 * p.petal_curl - 0.32 * dorsal * f) * run * run;
            let w = p.petal_width / (p.petal_width + p.petal_length);
            // The two sides of a dorsal blade roll in opposite directions.
            // Where two margins overlap, one passes behind its neighbour.
            let roll = w * run * (0.45 * p.petal_cup * edge * edge + 0.28 * dorsal * edge);
            let r = base + length * (s * tube + sin_open * run + cos_open * (curl - roll));
            let y = height + length * (c * tube + cos_open * run + sin_open * (roll - curl));
            let shoulder = 0.5 * p.petal_width * free * growth;
            let span = shoulder.atan2_fixed(length * sin_open + base) / arc;
            let width = span.min(0.96 + 0.12 * dorsal);
            // Taper by distance travelled, so the short margins cannot
            // overtake the longer centre. Keep angular spacing at the
            // margins, and let lateral motion vanish faster than length.
            let taper = free * free / (free * free + f * 0.42);
            let reach = smooth(t * extent / p.petal_widest) * taper;
            let across = 0.65 * edge + 0.35 * u;
            let offset = u + (across * width - u) * reach;
            let pos = polar(centre + arc * offset, r, y);
            let pos = if weight < 1. {
                let v = blade_sample(petal, row, k, u) * share;
                let axis = polar(centre, sin_open, cos_open);
                let face = polar(centre, -cos_open, sin_open);
                let original = axis.cross(face) * v.x + axis * v.y + face * v.z;
                original.lerp(pos, weight)
            } else {
                pos
            };
            next[k] = store(e, pos, f + (1. - f) * t * extent, edge.abs());
            if k > 0 {
                append(e, [prev[k - 1], prev[k], next[k]]);
                append(e, [prev[k - 1], next[k], next[k - 1]]);
            }
        }
        prev = next;
    }
}

pub(super) fn fused(p: &BloomParams, petal: &Element) -> Result<Element> {
    let count = (p.petals - 32.0 * f32::EPSILON as f64).ceil() as usize;
    let mut e = Element {
        stalk: stalk_reach(p),
        ..Element::default()
    };
    let n = if p.corolla_fusion > 0. {
        wall(p, &mut e, count);
        count * SIDES
    } else {
        0
    };
    for j in 0..count {
        lip(p, &mut e, j, count, petal);
    }
    // Coarsen only the shared wall. A chord from base to rim misses
    // a quadratic by at most one quarter of its quadratic coefficient.
    // The lip boundary and every free lobe keep the very same vertices.
    let mut petals = Element::default();
    for i in 0..n {
        let a = i as u32;
        let b = ((i + 1) % n) as u32;
        let k = (ROWS * n) as u32;
        petals.level_indices.extend([a, b, b + k, a, b + k, a + k]);
    }
    petals
        .level_indices
        .extend_from_slice(&e.indices[6 * ROWS * n..]);
    let split = petals.level_indices.len() as u32;
    let deviation =
        radius(p) * 0.25 * (0.47 + 0.12 * p.petal_curl.abs() + 0.16 * p.bilateral_symmetry);
    if deviation > 0.0 {
        petals.levels.push(super::super::Level {
            indices: 0..split,
            deviation,
        });
    }
    petals.level_indices.extend_from_slice(&e.indices);
    petals.levels.push(super::super::Level {
        indices: split..petals.level_indices.len() as u32,
        deviation: 0.0,
    });
    finish(p, e, &petals, 1, None)
}

#[cfg(test)]
mod tests;
