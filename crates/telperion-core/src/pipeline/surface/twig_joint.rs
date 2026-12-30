//! Where the joints of a shoot stand, and the mark each leaves on its bark.
//! The packer sets leaves by this law (`grow/foliage_pack/seat.rs`) and
//! `shoot.wgsl` draws by it. It counts along each shoot from its foot, in
//! whole years, so no joint is stored.
use crate::math::{smoothstep, Transcendental};

/// The joints that stand close at the end of a year.
const CLOSING: u32 = 4;
/// The rings that the bud scales of one winter leave.
const GROUP: u32 = 3;
/// How far apart those stand, in metres.
const SCALES: f64 = 0.0016;
/// What the short internodes at one end of a year fall short of whole ones, in
/// internodes, and the share of it each next one makes good.
const SHORT: f64 = 1.75;
const KEPT: f64 = 0.6;
/// How far a joint strays from its place, in internodes.
const STRAY: f64 = 0.15;
/// How far a mark stands out, as a share of its shoot's radius.
const RISE: f64 = 0.25;
/// The radius at which wood has grown over its leaf scars, and over the rings
/// between its years, in metres. The thickness of the wood tells its age here.
pub(crate) const SMOOTH: [f64; 2] = [0.009, 0.018];
/// The most half a mark is long, in metres.
pub(crate) const LONGEST: f64 = 0.0028;
/// The places a mark is drawn at, from its middle, in half its length.
pub(crate) const MARKS: [f64; 5] = [-1., -0.5, 0., 0.5, 1.];

/// The joints of a tree's shoots; dormant at no height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Joints {
    /// The internode in the middle of a year's growth, in metres.
    pub apart: f64,
    /// The longest a shoot grows in one year, in metres.
    pub year: f64,
    /// Radians from one joint's leaf to the next one's.
    pub turn: f64,
    /// How far leaves stand in opposite pairs, in `[0, 1]`: the scars of a pair
    /// meet around the shoot.
    pub paired: f64,
    /// How far the marks stand out, as a share of a broadleaf's.
    pub high: f64,
}

/// One shoot, in metres along the wood from the root.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shoot {
    pub foot: f64,
    pub end: f64,
    /// Whether it ends where it grew to, not at a cut.
    pub whole: bool,
}

/// One joint, or one ring between two years.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Joint {
    pub at: f64,
    /// The angle its scar stands at.
    pub side: f64,
    pub ring: bool,
}

/// What the internodes up to joint `k` fall short, as a share of the most.
fn short(k: u32) -> f64 {
    1. - (0..k.min(64)).fold(1., |kept, _| kept * KEPT)
}

/// How far joint `k` from one end of a year stands from it, in internodes.
fn place(k: u32) -> f64 {
    f64::from(k) - SHORT * short(k)
}

/// How far joint `k` from one end of a year strays, in internodes: less where
/// they stand close. `end` tells the two ends apart.
fn stray(k: u32, end: u32, foot: f64) -> f64 {
    let mut h = (2 * k + end).wrapping_mul(0x9E37_79B1);
    h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA77);
    let phase = f64::from(h >> 16) / 65536. * std::f64::consts::TAU + 60. * foot;
    STRAY * short(k) * phase.sin_fixed()
}

impl Joints {
    /// The joints a year's `long` metres hold from its foot on, before those
    /// that close it.
    fn opening(&self, long: f64, closes: bool) -> u32 {
        let room = long / self.apart - if closes { place(CLOSING) + 0.5 } else { 0. };
        let mut k = (room + SHORT).max(0.).floor() as u32;
        while k > 0 && place(k) > room {
            k -= 1;
        }
        k
    }

    /// What a whole year counts: its rings, then its joints.
    fn whole_year(&self) -> [u32; 2] {
        let opening = self.opening(self.year, true);
        [opening, GROUP + opening + CLOSING]
    }

    /// The mark numbered `n` on `shoot`: none past its end, and an empty one
    /// where a year is too short to hold it.
    fn numbered(&self, shoot: &Shoot, n: u32) -> Option<Option<Joint>> {
        let [most, count] = self.whole_year();
        let (y, n) = (n / count, n % count);
        let foot = shoot.foot + f64::from(y) * self.year;
        if foot >= shoot.end {
            return None;
        }
        if n < GROUP {
            let at = foot + (f64::from(n) - 1.) * SCALES;
            let ring = Joint {
                at,
                side: 0.,
                ring: true,
            };
            return Some((y > 0).then_some(ring));
        }
        let long = self.year.min(shoot.end - foot);
        let closes = shoot.whole || foot + self.year < shoot.end;
        let opening = self.opening(long, closes);
        let k = n - GROUP + 1;
        let (at, nth) = if k <= opening {
            (place(k) + stray(k, 0, shoot.foot), k)
        } else {
            let back = count - n;
            if back > CLOSING || !closes {
                return Some(None);
            }
            let at = long / self.apart - place(back) - stray(back, 1, shoot.foot);
            if at < 0.2 {
                return Some(None);
            }
            (at, opening + CLOSING + 1 - back)
        };
        debug_assert!(most >= opening);
        Some(Some(Joint {
            at: foot + at * self.apart,
            side: self.turn * f64::from(nth),
            ring: false,
        }))
    }

    /// The marks of `shoot` from `from` to `to` metres along the wood.
    pub fn between(self, shoot: Shoot, from: f64, to: f64) -> impl Iterator<Item = Joint> {
        let [most, count] = self.whole_year();
        let y = ((from - shoot.foot) / self.year).max(0.).floor();
        let on = (from - shoot.foot - y * self.year) / self.apart;
        let k = (on.max(0.) as u32).min(most + 1);
        let first = y as u32 * count + if k > 1 { GROUP + k - 1 } else { 0 };
        (first..)
            .map_while(move |n| self.numbered(&shoot, n))
            .flatten()
            .skip_while(move |j| j.at < from)
            .take_while(move |j| j.at <= to)
    }

    /// The year of `shoot` that holds the place `along` the wood.
    pub fn year(&self, shoot: &Shoot, along: f64) -> u32 {
        ((along.min(shoot.end) - shoot.foot).max(0.) / self.year) as u32
    }

    /// Where leaves of `shoot`'s year `y` stand, foremost last, but for the
    /// joints within `hidden` metres of its foot, inside the bearer; and the
    /// stretch of wood they come from.
    pub fn seats(&self, shoot: &Shoot, y: u32, hidden: f64, out: &mut Vec<f64>) -> [f64; 2] {
        let [_, count] = self.whole_year();
        let foot = shoot.foot + f64::from(y) * self.year;
        let end = shoot.end.min(foot + self.year);
        let from = match y {
            0 => foot + hidden.min(0.8 * (end - foot)),
            _ => foot,
        };
        out.clear();
        let marks = (0..count).map_while(|n| self.numbered(shoot, y * count + n));
        let joints = marks.flatten().filter(|j| !j.ring && j.at >= from);
        out.extend(joints.map(|j| j.at));
        [from, end]
    }

    /// The most marks `long` metres of a shoot hold, `ends` of its own two ends
    /// among them.
    pub fn most(&self, long: f64, ends: u64) -> u64 {
        let closed = 2 * (long / self.year) as u64 + ends;
        (long / self.apart) as u64 + 2 + closed * (SHORT.ceil() as u64 + u64::from(GROUP))
    }
}

impl Joint {
    /// Half its length on a shoot of `radius`, in metres.
    pub fn half(&self, radius: f64) -> f64 {
        0.0008
            + if self.ring {
                0.
            } else {
                0.5 * radius.min(0.004)
            }
    }

    /// Whether wood of `radius` still shows it.
    pub fn shows(&self, radius: f64) -> bool {
        radius < SMOOTH[usize::from(self.ring)]
    }

    /// How far it stands out of a shoot of `radius`, `along` the wood, and how
    /// fast that grows.
    pub fn rise(&self, law: &Joints, radius: f64, along: f64) -> [f64; 2] {
        let half = self.half(radius);
        let x = (along - self.at) / half;
        let near = 1. - x * x;
        if near <= 0. {
            return [0.; 2];
        }
        let smooth = SMOOTH[usize::from(self.ring)];
        let high = law.high * RISE * radius * (1. - smoothstep(0.45 * smooth, smooth, radius));
        [high * near * near, -4. * high * near * x / half]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAW: Joints = Joints {
        apart: 0.02,
        year: 0.6,
        turn: 2.4,
        paired: 0.,
        high: 1.,
    };

    fn joints(long: f64, whole: bool) -> Vec<f64> {
        let shoot = Shoot {
            foot: 3.,
            end: 3. + long,
            whole,
        };
        let all = LAW.between(shoot, 0., 9.).filter(|j| !j.ring);
        all.map(|j| j.at - 3.).collect()
    }

    #[test]
    fn internodes_are_short_at_both_ends_of_a_year_and_no_two_are_alike() {
        let all = joints(0.4, true);
        let gaps: Vec<_> = all.windows(2).map(|w| (w[1] - w[0]) / LAW.apart).collect();
        let n = gaps.len();
        assert!(gaps.iter().all(|&g| g > 0.2), "{gaps:?}");
        let mean = |g: &[f64]| g.iter().sum::<f64>() / g.len() as f64;
        assert!(mean(&gaps[..2]) < 0.8 && mean(&gaps[n - 2..]) < 0.8);
        assert!((mean(&gaps[4..n - 4]) - 1.).abs() < 0.08, "{gaps:?}");
        let mut own = gaps.clone();
        own.sort_by(f64::total_cmp);
        assert!(own.windows(2).all(|w| w[1] - w[0] > 1e-5), "{gaps:?}");
    }

    #[test]
    fn what_a_cut_leaves_of_a_shoot_keeps_its_joints() {
        let whole = joints(0.5, true);
        let cut = joints(0.25, false);
        assert!(cut.len() > 8);
        assert_eq!(cut, whole[..cut.len()]);
    }

    #[test]
    fn a_long_shoot_has_a_group_of_rings_between_its_years() {
        let shoot = Shoot {
            foot: 1.,
            end: 2.5,
            whole: true,
        };
        let all: Vec<_> = LAW.between(shoot, 0., 9.).collect();
        assert!(all.len() as u64 <= LAW.most(1.5, 2));
        assert!(all.windows(2).all(|w| w[1].at > w[0].at));
        let rings: Vec<_> = all.iter().filter(|j| j.ring).map(|j| j.at).collect();
        assert_eq!(rings.len(), 6);
        assert!((rings[1] - 1.6).abs() < 1e-9 && (rings[4] - 2.2).abs() < 1e-9);
        // Asked for a part, it answers as the whole does.
        for (from, to) in [(1.02, 1.1), (1.55, 1.61), (1.599, 1.62), (2.3, 2.6)] {
            let part: Vec<_> = LAW.between(shoot, from, to).map(|j| j.at).collect();
            let same = all.iter().map(|j| j.at).filter(|a| (from..=to).contains(a));
            assert_eq!(part, same.collect::<Vec<_>>());
        }
    }

    #[test]
    fn a_shoot_however_short_has_a_joint_to_bear_leaves() {
        for long in [0.02, 0.05, 0.3, 0.58] {
            let shoot = Shoot {
                foot: 3.,
                end: 3. + long,
                whole: true,
            };
            let mut seats = Vec::new();
            let [from, end] = LAW.seats(&shoot, 0, 0., &mut seats);
            assert_eq!([from, end], [3., 3. + long]);
            let all: Vec<_> = seats.iter().map(|at| at - 3.).collect();
            assert_eq!(all, joints(long, true));
            assert!(!all.is_empty());
        }
    }

    #[test]
    fn a_mark_is_a_few_millimetres_long_and_fades_as_the_wood_thickens() {
        for ring in [false, true] {
            let joint = Joint {
                at: 1.,
                side: 0.,
                ring,
            };
            for r in [0.0008, 0.002, 0.006] {
                let half = joint.half(r);
                assert!((0.0015..0.007).contains(&(2. * half)));
                assert!(joint
                    .rise(&LAW, r, 1. + half)
                    .iter()
                    .all(|v| v.abs() < 1e-9));
                assert!(joint.rise(&LAW, r, 1.)[0] > 0.05 * r);
                for off in [-0.6, 0.2, 0.9].map(|x| 1. + x * half) {
                    let rise = |at| joint.rise(&LAW, r, at)[0];
                    let slope = (rise(off + 1e-8) - rise(off - 1e-8)) / 2e-8;
                    assert!((slope - joint.rise(&LAW, r, off)[1]).abs() < 1e-5);
                }
            }
            assert_eq!(joint.rise(&LAW, 0.02, 1.)[0], 0.);
        }
    }
}
