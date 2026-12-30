//! What a twig is laid by, and how it goes with its limb. A grown twig is wood:
//! when its limb leans another way it turns with the limb, stiff, and does not
//! grow again from where the limb points now. So a tree remembers in few bytes
//! how each shoot stood in summer. In every season a twig is laid by just those
//! numbers and then turned to where its limb is, so both lay the same twig.
use super::light::CELL;
use super::rng::{add, any_perp, cross, dot, scale, sub, unit_or, V3};

/// A way, each part to a thirty-thousandth.
pub(super) type Way = [i16; 3];

pub(super) fn packed(way: V3) -> Way {
    way.map(|x| (x * f64::from(i16::MAX)).round() as i16)
}

fn unpacked(way: Way) -> V3 {
    way.map(|x| f64::from(x) / f64::from(i16::MAX))
}

fn share(x: f64) -> u16 {
    (x * f64::from(u16::MAX)).round() as u16
}

fn unshared(x: u16) -> f64 {
    f64::from(x) / f64::from(u16::MAX)
}

/// The widest wood a shoot's leaf is read to give it, in metres (`Crown::lay`).
pub(super) const WIDEST: f64 = 0.0038;

/// What the twigs of one limb share.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shared {
    /// The limb's radius.
    pub radius: f32,
    /// The light's gradient, its level and the wood its leaf gave each shoot,
    /// as shares of the most each can be.
    pub gradient: Way,
    pub level: u16,
    pub pipe: u16,
}

impl Shared {
    pub(super) fn new(radius: f64, level: f64, gradient: V3, pipe: f64) -> Self {
        Self {
            radius: radius as f32,
            gradient: packed(scale(gradient, 2. * CELL)),
            level: share(level),
            pipe: share(pipe / WIDEST),
        }
    }

    pub(super) fn level(&self) -> f64 {
        unshared(self.level)
    }

    pub(super) fn gradient(&self) -> V3 {
        scale(unpacked(self.gradient), 0.5 / CELL)
    }

    pub(super) fn pipe(&self) -> f64 {
        unshared(self.pipe) * WIDEST
    }
}

/// How the side of a limb stood, and how far its flank had turned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Side {
    pub way: Way,
    pub turned: f32,
}

impl Side {
    pub(super) fn new(side: V3, turned: f64) -> Self {
        Self {
            way: packed(side),
            turned: turned as f32,
        }
    }
}

/// A shoot off a limb.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Shot {
    /// Its length in metres. Nought is one that did not stand.
    pub long: f32,
    /// How high its foot stood, in metres.
    pub height: f32,
    /// How far it came out by its place in the crown, as a share of the most.
    pub out: u16,
    /// The way its limb ran there.
    pub way: Way,
}

impl Shot {
    pub(super) fn new(height: f64, out: f64, way: V3) -> Self {
        Self {
            long: 0.,
            height: height as f32,
            out: share(out),
            way: packed(way),
        }
    }

    pub(super) fn out(&self) -> f64 {
        unshared(self.out)
    }
}

/// The limb's frame where it runs the way `h`, its side near `sd`.
fn frame(h: V3, sd: V3) -> [V3; 3] {
    let up = unit_or(cross(h, sd), any_perp(h));
    [h, up, unit_or(cross(up, h), sd)]
}

/// The turn of a limb's wood since a twig was laid, about the twig's foot.
#[derive(Debug, Clone, Copy)]
pub(super) struct Turn {
    /// The foot, as it was laid and now, and the limb's frame there.
    pub foot: [V3; 2],
    pub frame: [[V3; 3]; 2],
}

impl Turn {
    /// Of the shoot `shot` off a limb whose side stood as `side`, and which now
    /// runs and stands by `now` at the shoot's `foot`.
    pub fn new(shot: &Shot, side: &Side, foot: V3, now: (V3, V3)) -> Self {
        let way = unit_or(unpacked(shot.way), now.0);
        Self {
            foot: [[foot[0], foot[1], shot.height.into()], foot],
            frame: [frame(way, unpacked(side.way)), frame(now.0, now.1)],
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
        let was = Shot::new(2., 0.5, h);
        let foot = [1., 2., 3.];
        let turn = Turn::new(&was, &Side::new(sd, 0.), foot, ([0., 0.8, 0.6], sd));
        assert_eq!(turn.at(turn.foot[0]), foot);
        let near = |a: V3, b: V3| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-4);
        assert!(near(turn.way(h), [0., 0.8, 0.6]) && near(turn.way(sd), sd));
        let (a, b) = ([0.3, -0.2, 0.9], [0.1, 0.7, -0.4]);
        assert!((dot(turn.way(a), turn.way(b)) - dot(a, b)).abs() < 1e-12);
    }
}
