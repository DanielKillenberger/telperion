//! How last summer's twigs stood, and how they stand now. A grown twig is
//! wood: when its limb leans another way it goes with the limb, stiff, and
//! does not grow again from where the limb points now. So it is laid as it
//! stood then, and turned with its limb.
use super::rng::{add, any_perp, cross, dot, scale, sub, unit_or, V3};

/// A shoot off a limb as it came out last summer.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Shot {
    /// Its length in metres. Nought is one that did not stand.
    pub long: f64,
    /// How high its foot stood, in metres.
    pub height: f64,
    /// How far it came out by its place in the crown, as a share of the most.
    pub out: f64,
    /// The way its limb ran there.
    pub way: V3,
}

/// The limb's frame where it runs the way `h`, its side near `sd`.
fn frame(h: V3, sd: V3) -> [V3; 3] {
    let up = unit_or(cross(h, sd), any_perp(h));
    [h, up, unit_or(cross(up, h), sd)]
}

/// The turn of a limb's wood since last summer, about the foot of a twig.
#[derive(Debug, Clone, Copy)]
pub(super) struct Turn {
    /// The foot, then and now, and the limb's frame there.
    pub foot: [V3; 2],
    pub frame: [[V3; 3]; 2],
}

impl Turn {
    /// Of the limb that ran the way `then.0`, its side `then.1`, and now runs
    /// by `now` where the twig `was` stands at `foot`.
    pub fn new(was: &Shot, side: V3, foot: V3, now: (V3, V3)) -> Self {
        let way = unit_or(was.way, now.0);
        Self {
            foot: [[foot[0], foot[1], was.height], foot],
            frame: [frame(way, side), frame(now.0, now.1)],
        }
    }

    /// Where the way `v` of then points now.
    pub fn way(&self, v: V3) -> V3 {
        let [then, now] = &self.frame;
        let along = |k: usize| scale(now[k], dot(then[k], v));
        add(add(along(0), along(1)), along(2))
    }

    /// Where the point `p` of then stands now.
    pub fn at(&self, p: V3) -> V3 {
        add(self.foot[1], self.way(sub(p, self.foot[0])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_twig_turns_stiffly_with_its_limb() {
        let (h, sd) = ([0., 0.6, 0.8], [1., 0., 0.]);
        let was = Shot {
            long: 1.,
            height: 2.,
            out: 0.5,
            way: h,
        };
        let foot = [1., 2., 3.];
        let turn = Turn::new(&was, sd, foot, ([0., 0.8, 0.6], sd));
        assert_eq!(turn.at(turn.foot[0]), foot);
        let near = |a: V3, b: V3| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-4);
        assert!(near(turn.way(h), [0., 0.8, 0.6]) && near(turn.way(sd), sd));
        let (a, b) = ([0.3, -0.2, 0.9], [0.1, 0.7, -0.4]);
        assert!((dot(turn.way(a), turn.way(b)) - dot(a, b)).abs() < 1e-12);
    }
}
