//! A flower's stalks as lines, for a writer that lays them without the
//! shaders: the points `organ.wgsl` lays its rings round, and the stalk's
//! half width at each.
use super::{fruit, smooth, Axis, BloomParams, Vec3, SEGMENTS};

/// A point of a stalk and its half width there, in metres.
pub type Section = (Vec3, f64);

/// The rachis seated at `seat` along `heading`, `radius` thick there and the
/// pedicel's half width at its tip (`stalk.wgsl`'s `rachis_vertex`).
pub fn rachis_line(
    p: &BloomParams,
    seat: Vec3,
    heading: Vec3,
    radius: f64,
) -> [Section; SEGMENTS + 1] {
    let axis = Axis::laid(seat, heading, p);
    let end = 0.5 * p.pedicel_width;
    std::array::from_fn(|k| {
        let wide = radius + (end - radius) * k as f64 / SEGMENTS as f64;
        (axis.points[k], wide)
    })
}

/// The pedicel under the flower at `base` that looks along `toward`: from its
/// foot to where the cup begins, then through the cup to `base`. `share` of
/// the longest pedicel has grown, and it hangs a fruit `fruit` in scale, whose
/// weight arches it. None where the species' flowers have no stalk.
pub fn pedicel_line(
    p: &BloomParams,
    base: Vec3,
    toward: Vec3,
    share: f64,
    fruit: f64,
) -> Vec<Section> {
    let long = p.pedicel * share;
    if long <= 0. {
        return Vec::new();
    }
    let half = 0.5 * p.pedicel_width;
    // `pedicel_ring`: the cup begins fifteen half widths under the flower.
    let radius = half * (10. * share).min(1.);
    let cup = 1. - (15. * radius).min(long) / long;
    let flex = fruit::flex(f64::from(p.fruit_load()) * fruit.powi(3) * p.pedicel);
    let straight: &[f64] = if flex > 0. {
        &[0., 0.25, 0.5, 0.75]
    } else {
        &[0.]
    };
    let rings = straight.iter().copied().filter(|t| *t < cup);
    rings
        .chain([cup, 1.])
        .map(|t| {
            let at = base - toward * (long * (1. - t)) + arch(toward, long, flex, t);
            let swollen = 1.6 * smooth((t - 0.72) / 0.28) * half * flex * share;
            (at, radius + swollen)
        })
        .collect()
}

/// How far a stalk `long` metres along `toward`, bent by its fruit as far as
/// `flex`, stands off its straight line at the share `t` of its length
/// (`organ.wgsl`'s `fruit_stalk`).
pub(super) fn arch(toward: Vec3, long: f64, flex: f64, t: f64) -> Vec3 {
    let up = Vec3::Y - toward * toward.y;
    let up = up * (1. / up.length_squared().max(1e-4).sqrt());
    up * (0.58 * t * (1. - t) * long * flex)
}
