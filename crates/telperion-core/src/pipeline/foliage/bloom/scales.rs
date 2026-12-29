//! Inner petals that stay with the fruit: the scales of a cone. They stand
//! along the fruit's axis (`/bloom/axisGrowth`), grow with it for as long as
//! they stay (`/bloom/persistence`) and turn about their feet, from lying
//! against each other to standing open, once it is ripe. Closed, a scale rises
//! from the axis and its outer half lies along the cone's outline, on the
//! feet of the scales above.
use super::{fruit, smooth, BloomParams, Element, Vec3};
use crate::math::Transcendental;

/// How wide a closed cone is, as a share of its scales' length: a scale rises
/// steeply from the axis and then lies along the others' backs.
const GIRTH: f64 = 0.62;
/// How far up a closed scale reaches for its length, and the share of that
/// length past its bend.
const RISE: f64 = 0.62;
const FACE: f64 = 0.5;
/// How much faster a cone fills out at its foot than it narrows at its end:
/// its largest scales stand a third of the way up.
const WIDEST: f64 = 2.2;
/// How far under the cone's outline a closed scale bends, for its length: its
/// end lies on the feet of the scales above.
const UNDER: f64 = 0.12;
/// The face a closed scale shows swells with its cup: how far its middle
/// stands out and its end falls in, for half its width, and how far along the
/// face it is thickest.
const SWELL: (f64, f64) = (0.6, 0.5);
const THICKEST: f64 = 0.75;
/// How much less than the others a cone's last scales open, and from how far
/// up: they are small and hold each other.
const TIED: (f64, f64) = (0.75, 0.6);
/// How far round the cone one side of a scale lies at most, in radians.
const AROUND: f64 = 1.6;
/// How unlike its neighbours a scale is, in size and in degrees it opens.
const UNLIKE: (f64, f64) = (0.08, 7.);

/// How one inner petal stands in the flower.
pub(super) struct Stand {
    pub foot: Vec3,
    /// How much longer than the first petals, and wider than that makes it.
    pub long: f64,
    pub wide: f64,
    /// Degrees off the axis, open.
    pub open: f64,
    /// How far it is bent to lie against a closed cone, and there where its
    /// bend and its end are, out from the axis and up from its foot.
    bent: f64,
    bend: [f64; 2],
    end: [f64; 2],
    /// How far out of the straight between those the cone's outline stands.
    bulge: f64,
    /// How far its face swells, and half its width.
    swell: f64,
    half: f64,
    /// The share of the way open it goes.
    tied: f64,
}

/// How far the inner petals are scales of the fruit: the share of its time
/// they stay, at most all of it.
pub(super) fn kept(p: &BloomParams) -> f64 {
    match p.scaled() {
        true => p.persistence.min(1.),
        false => 0.,
    }
}

impl BloomParams {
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
            bent: 0.,
            bend: [0.; 2],
            bulge: 0.,
            swell: 0.,
            half: 1.,
            end: [0.; 2],
            tied: 1.,
        };
    }
    let kept = kept(p);
    let t = ((at + 0.5) / count).min(1.);
    // The first turn up its side, so none ends under its round foot.
    let t = 0.13 + 0.87 * t;
    let fruit = p.petal_length * p.ovary_expansion;
    let top = fruit * (1.9 * p.axial_expansion + p.ovary_elongation);
    // A cone is widest below its middle and round at both ends.
    let girth = |t: f64| {
        let up = WIDEST * t / (1. + (WIDEST - 1.) * t);
        (1. - (2. * up - 1.).powi(2)).max(0.).sqrt()
    };
    // Evenly apart along the axis, scales as large as the root of the girth
    // leave it as covered everywhere.
    let unlike = |k: f64| 2. * (0.5 + k * at).fract() - 1.;
    let size = (0.2 + 0.8 * girth(t)).sqrt() * (1. + UNLIKE.0 * unlike(0.754_877_666));
    let size = 1. + p.axis_growth * (size - 1.);
    let mix = |from: f64, to: f64| from + (to - from) * kept;
    let scale = p.stamen_length * size;
    let out = GIRTH * p.stamen_length * girth(t);
    let high = top * t;
    let rise = (RISE * scale).min(0.8 * high);
    // From its bend to its end it lies along the outline.
    let low = (t - FACE * scale / top).max(0.3 * t);
    let around =
        |t: f64, under: f64| (GIRTH * p.stamen_length * girth(t) - under * UNDER * scale).max(0.);
    let bend = around(low, 1.);
    let bulge = around(0.5 * (low + t), 0.5) - 0.5 * (bend + out);
    let bend = [bend, rise - top * (t - low)];
    let tied = 1. - p.axis_growth * TIED.0 * smooth((t - TIED.1) / (1. - TIED.1));
    Stand {
        foot: Vec3::Y * (p.axis_growth * (high - rise)),
        long: mix(long, scale / p.petal_length),
        wide: mix(wide, p.stamen_width / p.petal_width * size),
        open: mix(
            open,
            p.open + UNLIKE.1 * p.axis_growth * unlike(0.569_840_291),
        ),
        bent: kept * p.axis_growth,
        bend,
        bulge,
        swell: p.petal_cup * 0.5 * p.stamen_width * size,
        half: 0.5 * p.stamen_width * size,
        end: [out, rise],
        tied,
    }
}

impl Stand {
    /// Lets it open `share` as far.
    pub(super) fn stiffen(&mut self, share: f64) {
        self.tied *= 1. + (share - 1.) * self.bent;
    }

    /// How far out the face of a closed scale swells `along` it and `side` off
    /// its middle: to a blunt point near its end, which turns in as thick.
    fn swollen(&self, along: f64, side: f64) -> f64 {
        let off = side.abs() / self.half;
        let middle = SWELL.0 * (1. - off).max(0.);
        let out = middle * (along / THICKEST).min(1.);
        let end = ((along - THICKEST) / (1. - THICKEST)).max(0.);
        let falls = SWELL.1 * (1. - off * off).max(0.);
        self.swell * (out - (falls + middle) * end)
    }

    /// Where the point `long` up a closed scale and `side` off its middle
    /// lies, `in_by` in from its back: out from the axis, up from its foot and
    /// to the side.
    fn closed(&self, whole: f64, [side, long, in_by]: [f64; 3]) -> [f64; 3] {
        let past = long / whole / (1. - FACE) - 1.;
        let (from, to, share) = match past > 0. {
            true => (self.bend, self.end, past * (1. - FACE) / FACE),
            false => ([0.; 2], self.bend, past + 1.),
        };
        let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
        let bulge = match past > 0. {
            true => self.bulge * 4. * share * (1. - share) + self.swollen(share, side),
            false => 0.,
        };
        let [x, y] = [from[0] + dx * share + bulge, from[1] + dy * share];
        let far = dx.hypot(dy).max(1e-9);
        let [along_x, along_y] = [dx / far, dy / far];
        // It lies round the cone from side to side, and near the axis no
        // farther round than its foot has room for.
        let round = x.max(1e-9);
        let (sin, cos) = (side / round.max(side.abs() / AROUND)).sin_cos_fixed();
        let deep = in_by + round * (1. - cos);
        [x - along_y * deep, y + along_x * deep, round * sin]
    }
}

/// Moves the petal laid from corner `first` on, `turn` round the flower, to
/// its foot, bends it as `sheet` lies in a closed cone, and gives its corners
/// the hinge it closes by.
pub(super) fn hang(
    p: &BloomParams,
    e: &mut Element,
    first: u32,
    (turn, size): (f64, f64),
    (stand, sheet): (&Stand, &[Vec3]),
) {
    if !p.scaled() {
        return;
    }
    let first = first as usize;
    let (sin, cos) = turn.sin_cos_fixed();
    let radial = Vec3::new(cos, 0., sin);
    let whole = stand.long * p.petal_length;
    let [out, up] = stand.end;
    let shut = out.atan2_fixed(up);
    let closed = shut + (stand.open.to_radians() - shut) * (1. - stand.bent);
    // One that has nowhere to turn is a scale still.
    let angle = ((stand.open.to_radians() - closed) * stand.tied).max(1e-3);
    let axis = radial.cross(Vec3::Y);
    for (v, at) in e.positions[first..].iter_mut().zip(sheet) {
        if stand.bent > 0. {
            let k = stand.long;
            let own = [at.x * stand.wide, at.y * k, at.z * k];
            let [x, y, side] = stand.closed(whole, own);
            let to = (radial * x + Vec3::Y * y).rotate(axis, -angle) + axis * side;
            *v = v.lerp(to * size, stand.bent);
        }
        *v = *v + stand.foot;
        *v = Vec3::new(v.x as f32 as f64, v.y as f32 as f64, v.z as f32 as f64);
    }
    let (foot, turn) = (stand.foot, axis * angle);
    e.hinges.resize(first, Default::default());
    let hinge = [foot, turn].map(|v| [v.x as f32, v.y as f32, v.z as f32]);
    e.hinges.resize(e.positions.len(), hinge);
}

/// The size of the inner petals and how far open they stand, where the petals
/// of the flower have come to `petals`.
pub(super) fn state(p: &BloomParams, petals: f64, fruit: &fruit::Ovary) -> [f64; 2] {
    let mix = |from: f64, to: f64| from + (to - from) * kept(p);
    [mix(petals, fruit.scale * fruit.held), mix(1., fruit.open)]
}
