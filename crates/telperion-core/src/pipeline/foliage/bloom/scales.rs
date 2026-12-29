//! Inner petals that stay with the fruit: the scales of a cone. They stand
//! along the fruit's axis (`/bloom/axisGrowth`), grow with it for as long as
//! they stay (`/bloom/persistence`) and turn about their feet, from lying
//! against each other to standing open, once it is ripe.
use super::{fruit, smooth, BloomParams, Element, Vec3};
use crate::math::Transcendental;
use std::f64::consts::PI;

/// How far a closed scale leans from the cone's axis, in degrees: its foot is
/// on the axis and its end on the backs of those below it.
const CLOSED: f64 = 32.;
/// How much faster a cone fills out at its foot than it narrows at its end:
/// its largest scales stand a third of the way up.
const WIDEST: f64 = 2.2;
/// How many degrees farther the closed scales at a cone's foot lean out, and
/// the share of the way up over which that goes: none below holds them.
const FOOT: (f64, f64) = (30., 0.12);
/// How unlike its neighbours a scale is, in size and in degrees of lean.
const UNLIKE: (f64, f64) = (0.12, 7.);

/// How one inner petal stands in the flower.
pub(super) struct Stand {
    pub foot: Vec3,
    /// How much longer than the first petals, and wider than that makes it.
    pub long: f64,
    pub wide: f64,
    /// Degrees off the axis, open and closed.
    pub open: f64,
    closed: f64,
}

impl BloomParams {
    /// How far the inner petals are scales of the fruit: the share of its time
    /// they stay, at most all of it.
    fn kept(&self) -> f64 {
        self.persistence.min(1.)
    }

    /// Whether the inner petals have a size and a lean of their own.
    pub(super) fn scaled(&self) -> bool {
        let inner = self.petalody * self.stamens > 0. && fruit::active(self);
        inner && (self.persistence > 0. || self.axis_growth > 0.)
    }
}

/// How the inner petal `at` places in, of `count`, stands: one that would be
/// `long` and `wide` and lean `open` in a flower whose petals all fall.
pub(super) fn stand(p: &BloomParams, (at, count): (f64, f64), petal: [f64; 3]) -> Stand {
    let [long, wide, open] = petal;
    if !p.scaled() {
        return Stand {
            foot: Vec3::ZERO,
            long,
            wide,
            open,
            closed: open,
        };
    }
    let kept = p.kept();
    // They crowd toward the foot, where they are short and hide its axis.
    let t = ((at + 0.5) / count).min(1.);
    let t = t * (0.6 + 0.4 * t);
    let fruit = p.petal_length * p.ovary_expansion;
    let top = fruit * (1.9 * p.axial_expansion + p.ovary_elongation);
    // A cone is widest below its middle: the scales grow from its foot up, and
    // the last to form stay small.
    let up = 0.06 + 0.94 * t;
    let up = WIDEST * up / (1. + (WIDEST - 1.) * up);
    let girth = (1. - (2. * up - 1.).powi(2)).max(0.).sqrt();
    let girth = 1. + p.axis_growth * (girth - 1.);
    let unlike = |k: f64| 2. * (0.5 + k * at).fract() - 1.;
    let size = girth * (1. + UNLIKE.0 * p.axis_growth * unlike(0.754_877_666));
    let mix = |from: f64, to: f64| from + (to - from) * kept;
    let lean = UNLIKE.1 * p.axis_growth * unlike(0.569_840_291);
    let low = p.axis_growth * (1. - smooth(t / FOOT.1));
    let open = mix(open, p.open + lean);
    Stand {
        foot: Vec3::Y * (p.axis_growth * top * t),
        long: mix(long, p.stamen_length / p.petal_length * size),
        wide: mix(wide, p.stamen_width / p.petal_width * size),
        open,
        closed: open.min(CLOSED + 0.4 * lean + FOOT.0 * low),
    }
}

/// Moves the petal laid from corner `first` on, `turn` round the flower, to
/// its foot, and gives its corners the hinge it closes by.
pub(super) fn hang(p: &BloomParams, e: &mut Element, first: u32, turn: f64, stand: &Stand) {
    if !p.scaled() {
        return;
    }
    let first = first as usize;
    for v in &mut e.positions[first..] {
        *v = *v + stand.foot;
    }
    let (sin, cos) = turn.sin_cos_fixed();
    // One that has nowhere to turn is a scale still.
    let angle = ((stand.open - stand.closed) * PI / 180.).max(1e-3);
    let turn = Vec3::new(cos, 0., sin).cross(Vec3::Y) * angle;
    let foot = stand.foot;
    e.hinges.resize(first, Default::default());
    let hinge = [foot, turn].map(|v| [v.x as f32, v.y as f32, v.z as f32]);
    e.hinges.resize(e.positions.len(), hinge);
}

/// The size of the inner petals and how far open they stand, where the petals
/// of the flower have come to `petals`.
pub(super) fn state(p: &BloomParams, petals: f64, fruit: &fruit::Ovary) -> [f64; 2] {
    let mix = |from: f64, to: f64| from + (to - from) * p.kept();
    [mix(petals, fruit.scale * fruit.held), mix(1., fruit.open)]
}
