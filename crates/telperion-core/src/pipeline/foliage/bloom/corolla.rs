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

/// Keep each filament within the inscribed cone of the narrowest part
/// of the wall, leaving room for its width even in a one-petal cup.
pub(super) fn filament(p: &BloomParams) -> (f64, f64, f64) {
    let angle = (0.5 * p.open).to_radians();
    if p.corolla_fusion == 0.0 {
        let (s, c) = angle.sin_cos_fixed();
        return (s, c, p.stamen_width);
    }
    let r = radius(p);
    let slope = 0.12 * r / (p.corolla_fusion * p.petal_length);
    let (s, c) = angle.min(slope.atan2_fixed(1.0)).sin_cos_fixed();
    (s, c, p.stamen_width.min(0.2 * r))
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

pub(super) fn fused(p: &BloomParams, blade: &Element) -> Result<Element> {
    let count = p.petals.ceil() as usize;
    let mut e = Element {
        stalk: stalk_reach(p),
        ..Element::default()
    };
    wall(p, &mut e, count);
    let n = count * SIDES;
    let free = 1.0 - p.corolla_fusion;
    for j in 0..count {
        let fraction = (p.petals - j as f64).min(1.0);
        let rim = |k: usize| (ROWS * n + (j * SIDES + k) % n) as u32;
        let root = rim(2);
        let origin = e.positions[root as usize];
        let turn = TAU * (j as f64 + 0.5 * (fraction - 1.0)) / p.petals;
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
        for (i, v) in blade.positions.iter().enumerate().skip(1) {
            if (11..21).contains(&i) {
                continue;
            }
            let t = f64::from(blade.coords[2 * i]);
            let u = f64::from(blade.coords[2 * i + 1]).abs();
            let pos =
                origin + (side * v.x + along * (v.y - blade.positions[0].y) + face * v.z) * scale;
            indices[i] = store(&mut e, pos, p.corolla_fusion + free * t, u);
        }
        // Fan the first blade row out to the whole shared arc.
        for k in 0..SIDES {
            let margin = if k < 2 { indices[1] } else { indices[3] };
            e.indices.extend([rim(k), rim(k + 1), margin]);
        }
        for tri in blade.indices.as_chunks::<3>().0 {
            if !tri.iter().any(|i| (11..21).contains(i)) {
                e.indices.extend(tri.map(|i| indices[i as usize]));
            }
        }
    }
    let mut petals = Element::default();
    petals.level_indices.clone_from(&e.indices);
    petals.levels.push(super::super::Level {
        indices: 0..e.indices.len() as u32,
        deviation: 0.0,
    });
    finish(p, e, &petals, 1, 0)
}
