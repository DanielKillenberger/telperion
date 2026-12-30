//! The flowers' stalks and the axes of their clusters: one straight piece of
//! stalk and one cup, each a mesh drawn by instances. The cup is as long as
//! the stalk is thick, not as the stalk is long, so it is a mesh of its own.
//! A stalk that bends or tapers is several straight pieces, between the points
//! Studio lays its rings round.
use crate::{doc::reserve_additional, flower::wood};
use telperion_core::{
    foliage::{pedicel_line, rachis_line, withered, BloomParams, Instances, Section},
    math::Vec3,
    Result,
};

const SIDES: u32 = 6;
/// The cup's rings, from its foot to under the flower: how far along, and how
/// wide in the stalk's half widths (`stalk.wgsl`'s `pedicel_ring`).
const CUP: [(f64, f64); 5] = [
    (0.0, 1.0),
    (4.0 / 15.0, 2.3),
    (10.0 / 15.0, 3.0),
    (1.0, 2.8),
    (1.0, 0.0),
];
const STEM: [(f64, f64); 2] = [(0.0, 1.0), (1.0, 1.0)];

/// One straight piece of organ `organ`'s stalk, or its cup.
pub(crate) struct Piece {
    pub(crate) organ: usize,
    pub(crate) from: Vec3,
    pub(crate) to: Vec3,
    pub(crate) wide: f64,
}

#[derive(Default)]
pub(crate) struct Stalks {
    pub(crate) stems: Vec<Piece>,
    pub(crate) cups: Vec<Piece>,
}

impl Stalks {
    pub(crate) fn is_empty(&self) -> bool {
        self.stems.is_empty() && self.cups.is_empty()
    }
}

/// Every stalk the renderers draw for `organs`, the shut flowers' too, since
/// theirs may bear others.
pub(crate) fn stalks(organs: &Instances, p: &BloomParams) -> Result<Stalks> {
    let mut out = Stalks::default();
    let mut rachis = None;
    for i in 0..organs.len() {
        let m = organs.matrix(i);
        let state = organs.development.get(i);
        let share = state.map_or(1.0, |d| f64::from(d[3]) / 255.0);
        let (at, along) = (
            organs.position(i),
            Vec3::new(m[4].into(), m[5].into(), m[6].into()),
        );
        let scale = along.length();
        if scale <= 0.0 {
            continue;
        }
        if withered(organs.leaves[i]) {
            // A large cluster's axis stands behind every run of its flowers.
            if rachis.replace(organs.leaves[i]) != Some(organs.leaves[i]) {
                let line = rachis_line(p, at, along / scale, scale);
                // A low axis lies on the ground, where the renderers flatten it:
                // each point as high as the wider of its two pieces is thick.
                let grown: [Section; 9] = std::array::from_fn(|k| {
                    let (point, wide) = line[k];
                    let beside = line[k.saturating_sub(1)].1.max(line[(k + 1).min(8)].1);
                    let clear = 0.5 * (wide + beside.max(wide));
                    let point = Vec3::new(point.x, point.y.max(clear), point.z);
                    (at.lerp(point, share), wide * share)
                });
                pieces(&mut out.stems, i, &grown)?;
            }
            continue;
        }
        let fruit = state.map_or(0.0, |d| f64::from(d[1]) / 255.0) * scale;
        let line = pedicel_line(p, at, along / scale, share, fruit);
        if let [stem @ .., _] = line.as_slice() {
            pieces(&mut out.stems, i, stem)?;
            let foot = line[line.len() - 2];
            if wood(organs, i) > 0.5 {
                // A cone has no cup: its stalk widens and runs on into its foot.
                let end = at + along / scale * (5.0 * foot.1);
                pieces(&mut out.stems, i, &[foot, (end, 2.6 * foot.1)])?;
            } else {
                pieces(&mut out.cups, i, &[foot, (at, foot.1)])?;
            }
        }
    }
    Ok(out)
}

/// The straight pieces between `line`'s points, each as wide as its middle.
/// One under a micrometre long is none: a short stalk is all cup.
fn pieces(out: &mut Vec<Piece>, organ: usize, line: &[Section]) -> Result<()> {
    reserve_additional(out, line.len(), "glb flower stalks")?;
    for pair in line.windows(2) {
        let [(from, a), (to, b)] = [pair[0], pair[1]];
        let wide = 0.5 * (a + b);
        if wide > 0.0 && (to - from).length() > 1e-6 {
            out.push(Piece {
                organ,
                from,
                to,
                wide,
            });
        }
    }
    Ok(())
}

/// The piece's mesh, one metre along +Y and one in half width.
pub(crate) fn stem() -> (Vec<Vec3>, Vec<u32>) {
    turned(&STEM)
}

pub(crate) fn cup() -> (Vec<Vec3>, Vec<u32>) {
    turned(&CUP)
}

fn turned(rings: &[(f64, f64)]) -> (Vec<Vec3>, Vec<u32>) {
    let mut points = Vec::new();
    for &(along, wide) in rings {
        for side in 0..SIDES {
            let (sin, cos) = (std::f64::consts::TAU * f64::from(side) / f64::from(SIDES)).sin_cos();
            points.push(Vec3::new(cos * wide, along, sin * wide));
        }
    }
    let mut indices = Vec::new();
    for ring in 0..rings.len() as u32 - 1 {
        for side in 0..SIDES {
            let (a, b) = (ring * SIDES + side, ring * SIDES + (side + 1) % SIDES);
            let (c, d) = (a + SIDES, b + SIDES);
            indices.extend([a, d, b]);
            // The last ring of a cup is a point.
            if rings[ring as usize + 1].1 > 0.0 {
                indices.extend([a, c, d]);
            }
        }
    }
    (points, indices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::foliage::Reference;

    /// A thick axis that tapers and slides along the ground.
    #[test]
    fn a_low_axis_lies_on_the_ground() {
        let p = BloomParams {
            rachis: 1.0,
            droop: 0.4,
            pedicel_width: 0.0004,
            ..BloomParams::default()
        };
        let (seat, wide) = ([0.3, 0.12, 0.0], 0.008);
        let mut organs = Instances::new(Reference::spanning(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0)));
        // The shoot leaves along +X.
        organs.push(&[
            0.0, -wide, 0.0, 0.0, wide, 0.0, 0.0, 0.0, 0.0, 0.0, wide, 0.0, seat[0], seat[1],
            seat[2], 1.0,
        ]);
        organs.wither(0);
        assert!((organs.position(0).y - 0.12).abs() < 1e-3);
        let stems = stalks(&organs, &p).unwrap().stems;
        assert_eq!(stems.len(), 8);
        let under = stems.iter().map(|s| {
            let along = (s.to - s.from).normalized().y;
            s.from.y.min(s.to.y) - s.wide * (1.0 - along * along).sqrt()
        });
        let lowest = under.fold(f64::INFINITY, f64::min);
        assert!((-1e-9..1e-3).contains(&lowest), "{lowest} m");
    }
}
