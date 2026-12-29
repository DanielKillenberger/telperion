//! How wide a crown's body is: what it reaches to on most of its sides, so one
//! bough that juts out is not taken for crown. The full span stands beside it.
use telperion_core::{
    foliage::{transform_point, Element, Instances},
    math::Vec3,
};

/// The height bands a crown is read in.
pub const BANDS: usize = 10;
/// The sides it is read towards.
const SIDES: usize = 12;
/// The share of a side's leaves its edge holds: one stray leaf is no crown.
const HELD: f64 = 0.98;

/// `v` in order, and what stands at `share` of it; zero where it is empty.
fn at_share(v: &mut [f64], share: f64) -> f64 {
    if v.is_empty() {
        return 0.;
    }
    let nth = ((v.len() - 1) as f64 * share) as usize;
    *v.select_nth_unstable_by(nth, f64::total_cmp).1
}

/// The middle of `v`, the mean of the two middle ones.
fn middle(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    (v[(v.len() - 1) / 2] + v[v.len() / 2]) / 2.
}

/// The points a crown is read by at the least, some fifty to a side of a band.
const POINTS: usize = 6_000;

/// The body's width in each of `BANDS` equal bands of `height` over `ground`, in
/// metres: twice the middle one of its reaches to `SIDES` sides. They are read
/// from the middle of the crown, for a leaning trunk stands beside it. A leaf
/// counts at its foot and its tip, and at more of its blade the fewer there are:
/// a palm's forty stand metres wide.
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
    let drawn = |i: &usize| leaves.reference.scale(leaves.leaves[*i]) > 0.;
    let leaf = |i: usize| {
        let placed = leaves.matrix(i);
        read.iter().map(move |p| transform_point(&placed, *p))
    };
    let at: Vec<Vec3> = (0..leaves.len()).filter(drawn).flat_map(leaf).collect();
    let centre = |of: fn(&Vec3) -> f64| at_share(&mut at.iter().map(of).collect::<Vec<_>>(), 0.5);
    let (x, z) = (centre(|p| p.x), centre(|p| p.z));
    let mut held = vec![vec![Vec::new(); SIDES]; BANDS];
    for p in &at {
        let turn = (p.z - z).atan2(p.x - x) / std::f64::consts::TAU + 0.5;
        let band = ((p.y - ground) / height * BANDS as f64).max(0.) as usize;
        let side = (turn * SIDES as f64) as usize % SIDES;
        held[band.min(BANDS - 1)][side].push((p.x - x).hypot(p.z - z));
    }
    std::array::from_fn(|band| {
        let edges = held[band].iter_mut().map(|side| at_share(side, HELD));
        2. * middle(&mut edges.collect::<Vec<_>>())
    })
}
