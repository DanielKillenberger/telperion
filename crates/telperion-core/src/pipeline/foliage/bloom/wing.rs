//! A fruit's wall grown out into a wing, and an ovary's second part. The wing
//! is the skin's own corners drawn out: the margin of its flat plane, local
//! X and Y, goes farthest and the meridian beside it nearly as far, so the
//! blade between them is flat and thin and costs no corner of its own.
use super::{smooth, BloomParams, Element, Vec3};
use crate::math::Transcendental;
use std::f64::consts::PI;

/// How much of the wing the first meridian off the margin takes, the angle
/// between them, and how thin it is there beside the wall it grew from.
const BLADE: f64 = 0.85;
const STEP: f64 = PI / 12.;
const THIN: f64 = 0.1;

/// Where the corner of a skin `r` wide that would stand at `v` stands, `t` of
/// the way up it and `theta` round it.
pub(super) fn grown(p: &BloomParams, r: f64, (t, theta): (f64, f64), v: Vec3) -> Vec3 {
    // The foot stays on its stalk; a wing there grows to either side of it.
    if p.wing <= 0. || t <= 0. {
        return v;
    }
    let (sin, cos) = theta.sin_cos_fixed();
    let off = sin.abs().atan2_fixed(cos.abs());
    let blade = (1. + BLADE - off * BLADE / STEP).clamp(0., 1.);
    // How far round the margin from the tip, to either side of it.
    let from_tip = PI * (1. - t);
    let side = match from_tip < 1e-9 {
        true => 0.,
        false => cos.signum(),
    };
    let away = (from_tip - p.wing_at.to_radians()).abs() / (PI * p.wing_spread);
    let less = match side < 0. {
        true => p.wing_asymmetry * smooth(4. / PI * from_tip),
        false => 0.,
    };
    let out = p.wing * blade * (1. - away * away).max(0.) * (1. - less);
    // A blade grows one way, a wing that goes round grows out all round.
    let at = p.wing_at.to_radians();
    let (sin, cos) = (side * (at + (from_tip - at) * p.wing_spread)).sin_cos_fixed();
    let thin = 1. - (1. - THIN) * out.min(1.);
    Vec3::new(v.x + r * out * sin, v.y + r * out * cos, v.z * thin)
}

/// Gives the skin from corner `first` on its second part and leans the two
/// apart from the foot they share, their fuller sides toward each other.
/// Returns where each begins.
pub(super) fn part(p: &BloomParams, e: &mut Element, first: usize, r: f64) -> Vec<u32> {
    let second = p.carpels - 1.;
    if second <= 0. {
        return vec![first as u32];
    }
    let next = e.positions.len();
    e.positions.extend_from_within(first..);
    e.coords.extend_from_within(2 * first..);
    let (s, c) = (0.5 * p.carpel_spread * second)
        .to_radians()
        .sin_cos_fixed();
    // Each bends aside above the foot until their inner walls just meet; the
    // farther they lean apart, the less that takes.
    let aside = 0.85 * r * (c - s).max(0.) * second;
    for (part, size, inward) in [(first..next, 1., 1.), (next..2 * next - first, second, -1.)] {
        for v in &mut e.positions[part] {
            let (x, y) = (v.x * size, v.y * size);
            let aside = aside * smooth(3. * y / r);
            *v = Vec3::new(
                inward * (x * c - y * s - aside),
                x * s + y * c,
                inward * v.z * size,
            );
        }
    }
    vec![first as u32, next as u32]
}
