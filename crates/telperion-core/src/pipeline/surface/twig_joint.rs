//! Where the joints of a tree's shoots stand, and the ring of bark each
//! raises. The packer sets leaves by the same law (`grow/foliage_pack`), and
//! `shoot.wgsl` draws by it. It reads the way along the wood from the root and
//! one spacing a tree, so no joint is stored.
use crate::math::smoothstep;

/// How far joints stray from an even spacing, as a share of it.
const STRAY: f64 = 0.36;
/// How far a ring stands out, as a share of its shoot's radius.
const RISE: f64 = 0.2;
/// The radius at which wood has grown over its joints, in metres.
pub(crate) const WOODY: f64 = 0.009;
/// The places a ring is drawn at, from its middle, in half its length.
pub(crate) const MARKS: [f64; 5] = [-1., -0.5, 0., 0.5, 1.];

/// Where joint `k` stands, in spacings. The draw has sixteen bits, which the
/// shader's floats hold whole.
fn place(k: u32) -> f64 {
    let mut h = k.wrapping_mul(0x9E37_79B1);
    h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA77);
    f64::from(k) + STRAY * (f64::from(h >> 16) / 65536. - 0.5)
}

/// The joints from `from` to `to` metres along the wood.
pub(crate) fn between(from: f64, to: f64, spacing: f64) -> impl Iterator<Item = f64> {
    let first = (from / spacing - 0.5 * STRAY).ceil().max(0.) as u32;
    let on = (first..).map(move |k| place(k) * spacing);
    on.skip_while(move |&at| at < from)
        .take_while(move |&at| at <= to)
}

/// The joint nearest to `along`.
pub(crate) fn nearest(along: f64, spacing: f64) -> f64 {
    let near = between(along - 2. * spacing, along + 2. * spacing, spacing);
    let off = |at: &f64| (at - along).abs();
    near.min_by(|a, b| off(a).total_cmp(&off(b))).unwrap()
}

/// Half the length of a ring on a shoot of `radius`, in metres.
pub(crate) fn half(radius: f64) -> f64 {
    0.0008 + 0.5 * radius.min(0.004)
}

/// How far the ring of a joint `off` metres back stands out of a shoot of
/// `radius`, and how fast that grows along it. Older wood has grown over its
/// joints.
pub(crate) fn ring(radius: f64, off: f64) -> [f64; 2] {
    let half = half(radius);
    let x = off / half;
    let near = 1. - x * x;
    if near <= 0. {
        return [0.; 2];
    }
    let high = RISE * radius * (1. - smoothstep(0.004, WOODY, radius));
    [high * near * near, -4. * high * near * x / half]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joints_stand_apart_and_no_two_gaps_are_alike() {
        let all: Vec<_> = between(0.5, 30., 0.032).collect();
        let gaps: Vec<_> = all.windows(2).map(|w| (w[1] - w[0]) / 0.032).collect();
        let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
        let off = gaps.iter().map(|g| (g - mean).powi(2)).sum::<f64>() / gaps.len() as f64;
        assert!(
            (mean - 1.).abs() < 0.01 && (0.1..0.2).contains(&off.sqrt()),
            "{mean} {off}"
        );
        assert!(gaps.iter().all(|g| (0.64..=1.36).contains(g)));
        for along in [0.6, 3.217, 29.9] {
            let least = all.iter().map(|at| (at - along).abs()).fold(1., f64::min);
            assert_eq!((nearest(along, 0.032) - along).abs(), least);
        }
    }

    #[test]
    fn a_ring_is_a_few_millimetres_long_and_its_slope_is_its_own() {
        for r in [0.0008, 0.002, 0.006] {
            assert!((0.002..0.007).contains(&(2. * half(r))));
            assert_eq!(ring(r, half(r)), [0.; 2]);
            assert!(ring(r, 0.)[0] > 0.05 * r);
            for off in [-0.6, 0.2, 0.9].map(|x| x * half(r)) {
                let rise = |at| ring(r, at)[0];
                let slope = (rise(off + 1e-8) - rise(off - 1e-8)) / 2e-8;
                assert!((slope - ring(r, off)[1]).abs() < 1e-5);
            }
        }
        assert_eq!(ring(0.01, 0.)[0], 0.);
    }
}
