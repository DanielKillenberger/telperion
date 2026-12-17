//! A corolla grows up a common wall, then opens into the same blades
//! as a free flower. The wall and lips share their rim indices: both
//! area-weighted normals and petal coordinates cross the joint.
use super::*;

/// Local +X is ventral. The cosine separates two dorsal from three ventral
/// petals at five, and the central lower lip gets the most extra growth.
pub(super) fn posture(p: &BloomParams, ventral: f64) -> (f64, f64, f64) {
    let bias = p.bilateral_symmetry * ventral;
    let angle = p.open + bias * if bias < 0.0 { p.open } else { 110.0 - p.open };
    let (s, c) = angle.to_radians().sin_cos_fixed();
    (s, c, 1.0 + p.lower_lip_scale * bias.max(0.0) * ventral)
}

const ROWS: usize = 5;
const SIDES: usize = 4;

fn radius(p: &BloomParams) -> f64 {
    p.corolla_fusion * (p.petal_width * p.petals / TAU).min(0.65 * p.petal_length)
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
        strip(bend, tip, across * half.min(0.1 * r + free));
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

/// The fractional last sector takes only its share of a turn, so its
/// two neighbours approach the very same seam as that sector vanishes.
fn wall(p: &BloomParams, e: &mut Element, count: usize) {
    let n = count * SIDES;
    let r = radius(p);
    let step = TAU / p.petals;
    for row in 0..=ROWS {
        let t = row as f64 / ROWS as f64;
        for i in 0..n {
            let j = (i / SIDES) as f64;
            let u = (i % SIDES) as f64 / SIDES as f64;
            let turn = step * (j - 0.5 + u * (p.petals - j).min(1.0));
            let (sin, cos) = turn.sin_cos_fixed();
            let flare = 0.32
                + 0.28 * t
                + t * t * (0.4 + 0.2 * p.petal_curl + 0.22 * p.bilateral_symmetry * cos);
            let v = Vec3::new(
                cos * r * flare,
                p.petal_length * p.corolla_fusion * t,
                sin * r * flare,
            );
            let a = store(e, v, t * p.corolla_fusion, (2.0 * u - 1.0).abs());
            if row < ROWS {
                let b = (row * n + (i + 1) % n) as u32;
                let k = n as u32;
                e.indices.extend([a, b, b + k, a, b + k, a + k]);
            }
        }
    }
}

// The blade connector, arc and notch can shrink below a single packed
// spacing at the translated rim. Only emit triangles with stored area.
fn append(e: &mut Element, tri: [u32; 3]) {
    let [a, b, c] = tri.map(|i| e.positions[i as usize]);
    if (b - a).cross(c - a).length_squared() > 0.0 {
        e.indices.extend(tri);
    }
}

pub(super) fn fused(p: &BloomParams, blade: &Element) -> Result<Element> {
    // Sub-float angular gaps can collapse the last wall edge after packing.
    let count = (p.petals - 8.0 * f32::EPSILON as f64).ceil() as usize;
    let mut e = Element {
        stalk: stalk_reach(p),
        ..Element::default()
    };
    wall(p, &mut e, count);
    let n = count * SIDES;
    // The receptacle closes the basal ring. A shallow cone keeps
    // the eye visible from above without a flat disk across the wall.
    let centre = store(&mut e, -Vec3::Y * (radius(p) * 0.12), 0.0, 0.0);
    for i in 0..n {
        e.indices.extend([centre, ((i + 1) % n) as u32, i as u32]);
    }
    let free = 1.0 - p.corolla_fusion;
    for j in 0..count {
        let fraction = (p.petals - j as f64).min(1.0);
        let rim = |k: usize| (ROWS * n + (j * SIDES + k) % n) as u32;
        let root = rim(2);
        let origin = e.positions[root as usize];
        let join = smooth(p.corolla_fusion / 0.05);
        let turn = TAU * (j as f64 + 0.5 * (fraction - 1.0) * join) / p.petals;
        let (sin, cos) = turn.sin_cos_fixed();
        let radial = Vec3::new(cos, 0.0, sin);
        let (s, c, growth) = posture(p, cos);
        let along = Vec3::Y * c + radial * s;
        let face = Vec3::Y * s - radial * c;
        let side = along.cross(face);
        let scale = free * fraction * growth;
        if scale <= 8.0 * f32::EPSILON as f64 {
            continue;
        }
        // The blade has three transverse rows and a tip. Its connector
        // follows those eleven vertices, then any optional notch fan.
        let mut indices = vec![root; blade.positions.len()];
        // Before the common tube consumes the short petal connector,
        // carry its remaining length out from the shared rim.
        let peg = (1.0 - join) * scale;
        let offset = along * (blade.positions[0].y * peg);
        let mut arc = std::array::from_fn::<_, 5, _>(rim);
        if peg > f32::EPSILON as f64 {
            for k in 0..=SIDES {
                let at = e.positions[arc[k] as usize] + offset;
                arc[k] = store(&mut e, at, p.corolla_fusion, (k as f64 * 0.5 - 1.0).abs());
                if k > 0 {
                    append(&mut e, [rim(k - 1), rim(k), arc[k]]);
                    append(&mut e, [rim(k - 1), arc[k], arc[k - 1]]);
                }
            }
            indices[0] = arc[2];
        }
        for (i, v) in blade.positions.iter().enumerate().skip(1) {
            if (11..21).contains(&i) {
                // The arc already connects the blade to the wall.
                continue;
            }
            let t = f64::from(blade.coords[2 * i]);
            let u = f64::from(blade.coords[2 * i + 1]).abs();
            // Each half-blade retracts onto a single rim edge. Its
            // margin ends on the vertex shared by both fan triangles,
            // so even a strongly curved rim leaves no chord at full fusion.
            let margin = if v.x < 0.0 { rim(1) } else { rim(3) };
            let arc_width = e.positions[margin as usize] - origin;
            let breadth = arc_width * (u * (1.0 - free * t * t));
            let pos = origin
                + offset
                + breadth
                + (side * v.x + along * (v.y - blade.positions[0].y) + face * v.z) * scale;
            indices[i] = store(&mut e, pos, p.corolla_fusion + free * t, u);
        }
        // Fan the first blade row out to the whole shared arc.
        for k in 0..SIDES {
            let margin = if k < 2 { indices[1] } else { indices[3] };
            append(&mut e, [arc[k], arc[k + 1], margin]);
        }
        for tri in blade.indices.as_chunks::<3>().0 {
            if !tri.iter().any(|i| (11..21).contains(i)) {
                append(&mut e, tri.map(|i| indices[i as usize]));
            }
        }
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
    let deviation = radius(p) * 0.25 * (0.4 + 0.2 * p.petal_curl + 0.22 * p.bilateral_symmetry);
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
    finish(p, e, &petals, 1, 0)
}

#[cfg(test)]
mod tests;
