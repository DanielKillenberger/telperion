//! How wide a crown's body is: what most of its leaf stands within, so one bough
//! that juts out is not taken for crown. The full span stands beside it.
use telperion_core::{
    foliage::{transform_point, Element, Instances},
    math::Vec3,
};

/// The height bands a crown is read in.
pub const BANDS: usize = 10;
/// The directions it is read along, evenly over half a turn.
const WAYS: usize = 24;
/// The share of the leaf its width along one of them holds.
const HELD: f64 = 0.99;
/// How far up its widths in order it is taken. A bough shows along most ways,
/// and along more the further it reaches, so the middle one would be the bough's.
/// One with a twentieth of the leaf was seen to add up to a twentieth where it
/// reached three and a half times as far as the crown, and 18 % at nearly five.
const TAKEN: f64 = 0.25;
/// The points a crown is read by at the least.
const POINTS: usize = 6_000;

/// What stands at `share` of `v` in order.
fn at_share(v: &mut [f64], share: f64) -> f64 {
    let nth = ((v.len() - 1) as f64 * share).round() as usize;
    *v.select_nth_unstable_by(nth, f64::total_cmp).1
}

/// How wide the points `at` lie; zero where there are none.
fn width(at: &[Vec3]) -> f64 {
    if at.is_empty() {
        return 0.;
    }
    let mut wide: [f64; WAYS] = std::array::from_fn(|way| {
        let (s, c) = (way as f64 / WAYS as f64 * std::f64::consts::PI).sin_cos();
        let mut along: Vec<f64> = at.iter().map(|p| p.x * c + p.z * s).collect();
        let [from, to] = [-1., 1.].map(|end| at_share(&mut along, 0.5 + end * HELD / 2.));
        to - from
    });
    wide.sort_by(f64::total_cmp);
    let place = (WAYS - 1) as f64 * TAKEN;
    let below = place as usize;
    wide[below] + (wide[below + 1] - wide[below]) * place.fract()
}

/// The body's width in each of `BANDS` equal bands of `height` over `ground`, in
/// metres. It asks for no middle of the crown, so two crowns on one trunk are
/// read as well as one. A leaf counts at its foot and its tip, and at more of
/// its blade the fewer there are: a palm's forty stand metres wide.
pub fn widths(leaves: &Instances, element: &Element, ground: f64, height: f64) -> [f64; BANDS] {
    let far = |a: &&Vec3, b: &&Vec3| a.length_squared().total_cmp(&b.length_squared());
    let tip = element.positions.iter().max_by(far);
    let each = POINTS / leaves.len().max(1);
    let every = element.positions.len().div_ceil(each.max(1)).max(1);
    let blade = element.positions.iter().step_by(every).take(each);
    let read: Vec<Vec3> = [Vec3::ZERO]
        .iter()
        .chain(tip)
        .chain(blade)
        .copied()
        .collect();
    let mut held: [Vec<Vec3>; BANDS] = Default::default();
    for i in 0..leaves.len() {
        if leaves.reference.scale(leaves.leaves[i]) == 0. {
            continue;
        }
        let placed = leaves.matrix(i);
        for p in &read {
            let p = transform_point(&placed, *p);
            let band = ((p.y - ground) / height * BANDS as f64).max(0.) as usize;
            held[band.min(BANDS - 1)].push(p);
        }
    }
    held.map(|band| width(&band))
}
