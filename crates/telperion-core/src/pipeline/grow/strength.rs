//! How strong a shoot comes out. The shoots of one branch are not one size:
//! most are weak and a few strong, and a strong one is long and thick at once
//! (Suzuki 2003, Annals of Botany 92:339; Miyata et al. 2011, 108:1279). A
//! strength is drawn from the shoot's own key, and its causes move the odds:
//! the light it grows into and its place on its bearer. It averages one, so
//! a branch's wood is shared out unevenly and not made more.

/// The weakest a shoot that follows comes out, and one that leads. A leading
/// shoot grows its species' length with little stray; what follows is held
/// back or let go. So no strong shoot overtops the tree, nor stands far out of
/// a sapling's crown.
const WEAKEST: [f64; 2] = [0.45, 0.8];
/// The mean length of a shoot, as a share of its species' reach.
const REACH: f64 = 0.875;
/// The mean length of a fork, as a share of its bearer's from there on.
const FORK: f64 = 0.6;
/// The share of a bearer's length its last fork no longer finds.
pub(super) const SPENT: f64 = 0.55;
/// How far the odds follow a shoot's place on its bearer, and its light.
const PLACE: f64 = 0.25;
const LIGHT: f64 = 0.2;
/// The light a shoot lives on beside what reaches it this year.
const STORED: f64 = 0.3;

/// What a shoot's strength makes of it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Strength {
    /// Its length, as a share of the reach it is drawn for.
    pub long: f64,
    /// Its width, as a share of the mean shoot's: wood that thickens as the
    /// root of its length weighs as its square, as measured birch shoots do.
    pub broad: f64,
}

/// By how much a shoot leads of whose way the part `of` goes up, or out beyond
/// the crown.
fn lead(of: f64) -> f64 {
    of.clamp(0., 1.).sqrt()
}

/// A strength from the draw `u` in `[0, 1)`, one on average at a `favour` of
/// one, which moves the odds.
fn drawn(u: f64, favour: f64, lead: f64) -> f64 {
    let favour = favour + (1. - favour) * lead;
    let u = u * favour / (1. + u * (favour - 1.));
    let weakest = WEAKEST[0] + (WEAKEST[1] - WEAKEST[0]) * lead;
    weakest + (1. - weakest) * 3. * u * u
}

/// The strength of a shoot off a limb: `place` from the limb's foot, 0, to
/// its end, 1; `there` the light it grows into and `level` the limb's own;
/// `leads` how much of its way goes up or out.
pub(super) fn of_primary(u: f64, place: f64, (there, level): (f64, f64), leads: f64) -> Strength {
    let lit = 1. + LIGHT * ((STORED + there) / (STORED + level) - 1.);
    let s = drawn(u, lit * (1. + PLACE * (2. * place - 1.)), lead(leads));
    of_length(REACH * s)
}

/// The strength of a shoot off a limb that came out `long`.
pub(super) fn of_length(long: f64) -> Strength {
    Strength {
        long,
        broad: (long / REACH).sqrt(),
    }
}

/// The strength of a fork off a shoot that rises by `rise` where it leaves.
/// Its length is a share of the mean bearer's, not of its own bearer's: a
/// long shoot would else bear long forks, and those longer ones again.
pub(super) fn of_fork(u: f64, rise: f64) -> Strength {
    let s = drawn(u, 1., lead(rise));
    Strength {
        long: FORK * s,
        broad: s.sqrt(),
    }
}

/// The mean length of a shoot of a fork's place off one of mean length
/// `bearer`.
pub(super) fn mean_fork(bearer: f64) -> f64 {
    FORK * bearer
}

/// The mean length of a shoot off a limb of the reach `reach`.
pub(super) fn mean_primary(reach: f64) -> f64 {
    REACH * reach
}

/// The longest shoot of a limb, as a share of its reach.
pub(super) fn longest() -> f64 {
    REACH * (3. - 2. * WEAKEST[0])
}

/// The farthest a limb's twigs get from it, as a share of its reach: the
/// strongest shoot, the strongest fork off its end and spur off that one's.
pub(super) fn farthest() -> f64 {
    let fork = FORK * (1. - SPENT);
    longest() * (1. + fork + fork * fork)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVEN: (f64, f64) = (0.5, 0.5);

    /// The mean and the spread, over the mean, of the lengths of many draws.
    fn lengths(rise: f64) -> (f64, f64) {
        let n = 4000;
        let all = (0..n).map(|i| {
            let u = (f64::from(i) + 0.5) / f64::from(n);
            of_primary(u, 0.5, EVEN, rise).long
        });
        let all: Vec<f64> = all.collect();
        let mean = all.iter().sum::<f64>() / f64::from(n);
        let var = all.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / f64::from(n);
        (mean, var.sqrt() / mean)
    }

    #[test]
    fn an_upright_shoot_keeps_its_length_and_one_that_lies_over_strays() {
        let ((flat, wide), (plumb, narrow)) = (lengths(0.), lengths(1.));
        assert!((flat - REACH).abs() < 1e-3 && (plumb - REACH).abs() < 1e-3);
        assert!(wide > 0.45 && narrow < 0.2, "{wide} {narrow}");
        // The strongest leader is hardly longer than the 1.2 it may reach.
        assert!(of_primary(1., 1., (1., 0.), 1.).long < 1.25);
    }

    /// Wherever on its bearer each stands, and whatever its draw.
    #[test]
    fn no_spur_ends_beyond_the_farthest() {
        let longest = of_primary(1., 1., (1., 0.), 0.).long;
        let fork = |mean: f64, left: f64| (mean * of_fork(1., 0.).long).min(left);
        let tenths = || (0..=10).map(|i| f64::from(i) / 10.);
        let ends = tenths().flat_map(|a| tenths().map(move |b| (a, b)));
        let end = |(a, b): (f64, f64)| {
            let mean = mean_primary(1.) * (1. - SPENT * a);
            let second = fork(mean, longest * (1. - SPENT * a));
            let third = fork(
                mean_fork(mean) * (1. - SPENT * b),
                second * (1. - SPENT * b),
            );
            a * longest + b * second + third
        };
        let most = ends.map(end).fold(0., f64::max);
        assert!((most - farthest()).abs() < 1e-9, "{most} {}", farthest());
    }

    #[test]
    fn a_shoot_is_longer_and_thicker_together_with_light_and_place() {
        let at = |place, light| of_primary(0.5, place, light, 0.);
        let mean = at(0.5, EVEN);
        for better in [at(1., EVEN), at(0.5, (0.9, 0.5))] {
            assert!(better.long > mean.long && better.broad > mean.broad);
        }
        for worse in [at(0., EVEN), at(0.5, (0.1, 0.5))] {
            assert!(worse.long < mean.long && worse.broad < mean.broad);
        }
    }
}
