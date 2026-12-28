//! Where a broad shoot's leaves sit on their twig, and how large each is.
use super::*;

/// The most leaves one broad shoot groups.
const MOST: usize = 5;

/// One leaf of a shoot, in the shoot's own frame: y along the twig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Seat {
    /// Its petiole's place along the shoot's axis, from 0 to 1.
    pub along: f64,
    /// The side of the twig it stands on, square to the axis. The leaf that
    /// ends a shoot goes on along it.
    pub side: Vec3,
    pub size: f64,
}

/// How a shoot stands on its twig. One with no seats is a single mesh.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Shoot {
    /// Wood between the first attachment and the last, in metres.
    pub length: f64,
    seats: [Option<Seat>; MOST],
}

impl Shoot {
    /// A shoot drawn as one mesh along `length` of wood.
    pub(crate) fn mesh(length: f64) -> Self {
        Self {
            length,
            ..Self::default()
        }
    }

    pub(crate) fn seats(&self) -> impl Iterator<Item = Seat> + '_ {
        self.seats.iter().copied().flatten()
    }
}

/// How many leaves one broad shoot groups, from its area over a leaf's.
pub(super) fn grouped_leaves(ratio: f64) -> usize {
    ratio.round().clamp(1.0, MOST as f64) as usize
}

/// The shoot of a leaf `ratio` times smaller than the area a shoot groups.
/// One leaf is no shoot: it sits where its own station puts it.
pub(super) fn shoot(
    traits: &Traits,
    element: &ElementParams,
    ratio: f64,
    canopy: &CanopyParams,
) -> Shoot {
    let mut shoot = Shoot::default();
    let k = grouped_leaves(ratio);
    if k <= 1 {
        return shoot;
    }
    let whole = whole_shoot(k, traits, canopy);
    let axis = whole_axis(traits, element, ratio);
    let share = cut(shoot_share(traits, element, ratio)) * by_shoot(canopy);
    let gap = 1. / (k - 1) as f64;
    // The end leaves of a shoot are smaller than its middle ones, by degree
    // from the third leaf on: a shoot of two has no middle.
    let arched = ((k - 1) as f64 * share - 1.).clamp(0., 1.);
    let opp = canopy.opposite_leaves.clamp(0., 1.);
    let ends = |i: usize| {
        let ends = 0.88 + 0.22 * (1. - (i as f64 * gap - 0.5).abs() * 2.);
        ends + (1. - arched) * (1. - ends)
    };
    let size = |i: usize| {
        let (own, mate) = (ends(i), i ^ 1);
        if mate >= k {
            return own;
        }
        let pair = 0.5 * (own * own + ends(mate) * ends(mate));
        (own * own + opp * (pair - own * own)).sqrt()
    };
    if share >= 1. {
        shoot.length = axis;
        for (i, &(along, side)) in whole[..k].iter().enumerate() {
            let size = size(i);
            shoot.seats[i] = Some(Seat { along, side, size });
        }
        return shoot;
    }
    let seat = |i| seat_on_cut(share, gap, i, |j| whole[j].0);
    // Growth by size starts above float resolution, as a needle's does.
    let leaves = (0..k)
        .take_while(|&i| seat(i).1 > f64::from(f32::EPSILON))
        .count();
    // One leaf still sits on a shoot, a millimetre of it.
    let last = seat(leaves - 1).0 + whole[0].0 * share;
    shoot.length = (axis * last).max(0.001);
    for (i, &(_, side)) in whole[..leaves].iter().enumerate() {
        let (along, grown) = seat(i);
        shoot.seats[i] = Some(Seat {
            along: axis * along / shoot.length,
            side,
            size: size(i) * grown,
        });
    }
    shoot
}

/// The place and side of each of the `k` leaves of a shoot nothing shortens.
fn whole_shoot(k: usize, traits: &Traits, canopy: &CanopyParams) -> [(f64, Vec3); MOST] {
    let own = traits.fine_planarity(1.).clamp(0., 1.);
    let planar = own + canopy.spray_flatten * (1. - own);
    let opp = canopy.opposite_leaves.clamp(0., 1.);
    let pairs = k.div_ceil(2);
    std::array::from_fn(|i| {
        let along = i as f64 / (k - 1) as f64;
        let ends = i + 1 == k;
        let alone = if ends {
            Vec3::Y
        } else {
            let (sin, cos) = (i as f64 * traits.phyllotaxis_rad).sin_cos_fixed();
            let rank = Vec3::X * if i % 2 == 0 { 1. } else { -1. };
            Vec3::new(cos, 0., sin).lerp(rank, planar)
        };
        // Pairs stand opposite, each a quarter turn from the last.
        let pair = i / 2;
        let paired = if ends && k % 2 == 1 {
            Vec3::Y
        } else {
            let turn = (pair + 2 * (i % 2)) as f64 * std::f64::consts::FRAC_PI_2;
            let (sin, cos) = turn.sin_cos_fixed();
            Vec3::new(cos, 0., sin)
        };
        let at = if pairs == 1 {
            0.5
        } else {
            pair as f64 / (pairs - 1) as f64
        };
        let side = alone.lerp(paired, opp);
        let side = if side.length_squared() > 1e-12 {
            side.normalized()
        } else {
            paired
        };
        (along + opp * (at - along), side)
    })
}
