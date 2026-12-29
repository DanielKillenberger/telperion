//! How strong a shoot comes out. The shoots of one branch are not one size:
//! most are weak and a few strong, and a strong one is long and thick at once
//! (Suzuki 2003, Annals of Botany 92:339; Miyata et al. 2011, 108:1279). A
//! strength is drawn from the shoot's own key, and its causes move the odds:
//! the light it grows into and its place on its bearer. It averages one, so
//! a branch's wood is shared out unevenly and not made more.

/// The weakest a shoot that lies over comes out, and one that stands plumb.
/// An upright shoot leads and grows its species' length with little stray;
/// what lies over is held back or let go. So no strong shoot overtops the
/// crown.
const WEAKEST: [f64; 2] = [0.45, 0.8];
/// The mean length of the two, as a share of the species' reach.
const REACH: [f64; 2] = [0.82, 0.875];
/// The mean length of a fork, as a share of its bearer's from there on.
const FORK: f64 = 0.58;
/// How far the odds follow a shoot's place on its bearer, and its light.
const PLACE: f64 = 0.25;
const LIGHT: f64 = 0.6;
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

/// By how much a shoot launched along a heading that rises by `rise` leads.
fn lead(rise: f64) -> f64 {
    rise.clamp(0., 1.).sqrt()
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
/// its end, 1; `there` the light it grows into and `level` the limb's own.
pub(super) fn of_primary(u: f64, place: f64, (there, level): (f64, f64), rise: f64) -> Strength {
    let lead = lead(rise);
    let lit = 1. + LIGHT * ((STORED + there) / (STORED + level) - 1.);
    let s = drawn(u, lit * (1. + PLACE * (2. * place - 1.)), lead);
    Strength {
        long: (REACH[0] + (REACH[1] - REACH[0]) * lead) * s,
        broad: s.sqrt(),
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
    REACH[0] * reach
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
        assert!((flat - REACH[0]).abs() < 1e-3 && (plumb - REACH[1]).abs() < 1e-3);
        assert!(wide > 0.45 && narrow < 0.2, "{wide} {narrow}");
        // The strongest leader is hardly longer than the 1.2 it may reach.
        assert!(of_primary(1., 1., (1., 0.), 1.).long < 1.25);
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
