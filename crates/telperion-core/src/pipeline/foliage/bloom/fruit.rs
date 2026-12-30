//! The ovary and corolla share a floret's lineage, pedicel and placement.
use super::{cover, presence, smooth, unit, wing, BloomParams, Element, Stay, Vec3};
use crate::{math::Transcendental, support::lineage_keys::FRUIT_SET};
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Default)]
pub(super) struct Ovary {
    pub scale: f64,
    /// The size it grows to, and the share of it that it has reached.
    pub set: f64,
    pub grown: f64,
    pub ripe: f64,
    // Volume relative to a sphere of 2 cm radius.
    pub load: f64,
    /// The most it has weighed: a stalk that bent keeps its bend.
    pub borne: f64,
    /// How much of its scales stays, and how far they stand open.
    pub held: f64,
    pub open: f64,
    /// The size it comes to, as a share of its flower's.
    pub sets: f64,
}

pub(super) fn active(p: &BloomParams) -> bool {
    p.fruits()
}

/// When the fruit of one flower sets, ripens and falls, in shares of the time
/// from its flower's fading to the next year's.
pub(super) struct Course {
    life: f64,
    year: f64,
    ripe: f64,
    falls: f64,
    /// When it starts to go: all of it is gone `half` later.
    goes: f64,
    half: f64,
}

impl Course {
    /// That of a fruit that falls at the age `falls`, or within the year.
    pub(super) fn of(p: &BloomParams, falls: Option<f64>) -> Self {
        let life = p.life();
        let year = 1. - FADES * life;
        // It opens and it goes as fast as one that is gone within the year.
        let half = 0.5 * p.hangs();
        let (ripe, falls, goes) = match falls {
            Some(falls) => {
                let falls = (falls - FADES * life) / year;
                let ripe = p.fruit_ripening * (p.persistence - FADES * life) / year;
                (ripe, falls, falls - half)
            }
            None => {
                let ripe = p.fruit_ripening;
                (ripe, ripe + 2. * half, ripe + half)
            }
        };
        Self {
            life,
            year,
            ripe,
            falls,
            goes,
            half,
        }
    }

    /// The years since its flower opened, at `u` of its course.
    fn age(&self, u: f64) -> f64 {
        FADES * self.life + u * self.year
    }

    /// The age at which it is gone.
    pub(super) fn gone(&self) -> f64 {
        self.age(self.goes + self.half)
    }

    /// The ages at which anything about the flower or its fruit begins to
    /// change or stops, in order, from its opening until its petals and its
    /// fruit are both gone.
    pub(super) fn turns(&self, p: &BloomParams) -> Vec<f64> {
        let (life, gone) = (self.life, self.gone());
        let end = gone.max(life);
        let sheds = p.persistence * self.falls;
        let of_fruit = [
            0.5 * self.ripe,
            0.9 * self.ripe,
            self.ripe,
            self.ripe + self.half,
            self.goes,
            sheds,
            sheds + self.half,
        ];
        let of_flower = [0., super::GROW * life, (1. - super::GROW) * life, life];
        let mut turns: Vec<_> = of_flower
            .into_iter()
            .chain(of_fruit.map(|u| self.age(u)))
            .chain([gone])
            .filter(|t| *t < end - 1e-9)
            .collect();
        turns.push(end);
        turns.sort_by(f64::total_cmp);
        turns.dedup_by(|a, b| *a - *b < 1e-9);
        turns
    }

    /// The ovary `elapsed` years after its flower opened, where it comes to
    /// `set` of the flower's own size.
    pub(super) fn ovary(&self, p: &BloomParams, elapsed: f64, set: f64) -> Ovary {
        let u = (elapsed - FADES * self.life) / self.year;
        let grown = smooth(u / (0.9 * self.ripe));
        let scale = set * (grown * (1. - smooth((u - self.goes) / self.half)));
        let weighs = |scale: f64| load(p.petal_length * p.ovary_expansion * scale, p.solid());
        Ovary {
            scale,
            set,
            grown,
            ripe: smooth((u - 0.5 * self.ripe) / (0.5 * self.ripe)),
            load: weighs(scale),
            borne: weighs(set * grown),
            held: 1. - smooth((u - p.persistence * self.falls) / self.half),
            open: smooth((u - self.ripe) / self.half),
            sets: 0.,
        }
    }
}

/// The share of its flower's size the fruit of the floret keyed `key` comes to.
pub(super) fn sets(p: &BloomParams, key: u64) -> f64 {
    presence(p.fruit_set, unit(key, FRUIT_SET))
}

/// The ovary of the floret keyed `key` that opens at `opening` of the spread,
/// at the time `now` of the year or as old as its fruit that is to `stay`.
pub(super) fn develop(
    p: &BloomParams,
    (key, opening): (u64, f64),
    (now, stay): (f64, Option<Stay>),
    vigour: f64,
) -> Ovary {
    let offset = opening * (p.lasts - p.life());
    let stay = stay.map(|stay| stay.of(offset));
    let elapsed = match stay {
        Some(stay) => stay.age - offset,
        None => (now - p.opens - offset).rem_euclid(1.),
    };
    let sets = sets(p, key);
    let ovary = Course::of(p, stay.map(|stay| stay.falls)).ovary(p, elapsed, vigour * sets);
    Ovary { sets, ..ovary }
}

pub(super) fn load(radius: f64, aspect: f64) -> f64 {
    (radius / 0.02).powi(3) * aspect
}

/// The share of its life after which a flower gives way to its fruit.
const FADES: f64 = 0.75;
/// Where in the time it hangs a fruit is shown as ripe: all of it is still there.
const SHOWN: f64 = 1. / 6.;
/// The least share of its time a fruit takes to ripen, the row's own bound.
const SOONEST: f64 = 0.05;
/// The least share of its time a ripe fruit hangs, the row's own bound.
const BRIEFEST: f64 = 0.04;

impl BloomParams {
    /// How long one flower lives, a share of the year.
    pub(super) fn life(&self) -> f64 {
        self.lasts * (1. - 0.5 * self.stagger)
    }

    /// How long a ripe fruit hangs: no longer than to the next year's flower.
    fn hangs(&self) -> f64 {
        self.fruit_hang.min(1. - self.fruit_ripening)
    }

    /// The share of the year from the first open flower to the time the fruit
    /// of the middle one hangs ripe.
    pub fn ripens(&self) -> f64 {
        let life = self.life();
        let shown = self.fruit_ripening + SHOWN * self.hangs();
        FADES * life + shown * (1. - FADES * life) + 0.5 * (self.lasts - life)
    }

    /// The share of the year from the first open flower to the last fruit's fall.
    pub fn falls(&self) -> f64 {
        let life = self.life();
        FADES * life + (self.fruit_ripening + self.hangs()) * (1. - FADES * life) + self.lasts
            - life
    }

    /// Whether the fruit of the middle flower hangs ripe, with none of it going
    /// yet, `after` of a year after that flower stands open.
    pub fn hangs_ripe(&self, after: f64) -> bool {
        let into = self.fruited(after) - self.fruit_ripening;
        (-1e-9..=0.5 * self.hangs() + 1e-9).contains(&into)
    }

    /// How far a fruit is, `after` of a year after the middle of its flower's
    /// life: from there the flower has a quarter left to it.
    fn fruited(&self, after: f64) -> f64 {
        let life = self.life();
        (after - (FADES - 0.5) * life) / (1. - FADES * life)
    }

    /// Has the fruit hang ripe `ripe` of a year after the middle flower stands
    /// open and, where told, the last of all be gone `gone` of a year after it.
    pub fn ripen(&mut self, ripe: f64, gone: Option<f64>) {
        let shown = self.fruited(ripe);
        // The last flower opens half the stagger after the middle one.
        let late = 0.5 * (self.lasts - self.life());
        // A fruit that ripens at once hangs ripe from the first on.
        let least = SOONEST.min(shown);
        if let Some(gone) = gone {
            let last = self.fruited(gone - late).min(1.);
            let ripening = (shown - SHOWN * (last - shown) / (1. - SHOWN)).max(least);
            self.fruit_hang = (last - ripening).max(BRIEFEST);
            // Where both cannot be, the harvest keeps its date.
            self.fruit_ripening = (last - self.fruit_hang).max(shown - 0.5 * self.fruit_hang);
            return;
        }
        self.fruit_ripening = (shown - SHOWN * self.fruit_hang).max(least);
        if self.fruit_ripening + self.fruit_hang > 1. {
            self.fruit_ripening = ((shown - SHOWN) / (1. - SHOWN)).max(least);
        }
    }

    /// Volume of the unit-scale ovary for the renderer. The developed
    /// floret scale supplies the remaining cubic factor at each stalk.
    pub fn fruit_load(&self) -> f32 {
        load(self.petal_length * self.ovary_expansion, self.solid()) as f32
    }

    /// An ovary's volume beside that of a ball as wide: both its parts and
    /// not its wing, which weighs next to nothing.
    pub(super) fn solid(&self) -> f64 {
        let parts = 1. + (self.carpels - 1.).powi(3);
        self.half_length() * (1. - self.ovary_flattening) * parts
    }

    /// Half a fruit's length in its own half widths.
    pub(super) fn half_length(&self) -> f64 {
        self.axial_expansion + 0.5 * self.ovary_elongation
    }
}

/// Fraction of the available deflection taken up by this load.
pub(super) fn flex(moment: f64) -> f64 {
    moment / (moment + 0.025)
}

/// A compliant stalk tends to the full angle of gravity as its load
/// increases. An upright shoot buckles in its bud's own plane.
pub(super) fn sag(direction: Vec3, moment: f64, key: u64) -> Vec3 {
    turn(direction, flex(moment), key)
}

/// What one unit of load weighs, in newtons: a ball of water 2 cm in radius.
const WEIGHT: f64 = 0.329;
/// How stiff a green stalk is, in pascals.
const GREEN: f64 = 1e9;

/// A cluster's axis `long` metres and `radius` thick, bent as a beam of that
/// section is by its fruit: a thread hangs, a palm's thick stalk arches.
pub(super) fn bow(direction: Vec3, moment: f64, (long, radius): (f64, f64), key: u64) -> Vec3 {
    let section = 0.25 * PI * radius.powi(4);
    let angle = moment * WEIGHT * long / (GREEN * section).max(1e-12);
    turn(direction, angle / (angle + 1.), key)
}

/// `direction` turned a `share` of the way to straight down.
fn turn(direction: Vec3, share: f64, key: u64) -> Vec3 {
    if share <= 0. {
        return direction;
    }
    let cross = direction.cross(-Vec3::Y);
    let angle = cross.length().atan2_fixed(-direction.y);
    let axis = if cross.length_squared() > 1e-24 {
        cross.normalized()
    } else {
        let (s, c) = (TAU * unit(key, super::ROLL)).sin_cos_fixed();
        Vec3::new(c, 0., s)
    };
    direction.rotate(axis, angle * share)
}

/// Closed skin, +Y from the pedicel into the ovary. The two ends grow
/// more slowly than the surrounding tissue. Extra rings resolve their
/// basins without a seam or degenerate fans.
pub(super) struct Skin {
    /// The first corner of each part.
    parts: Vec<u32>,
}

const RINGS: u32 = 12;
const SIDES: u32 = 24;

impl Skin {
    pub fn append(e: &mut Element, p: &BloomParams) -> Self {
        let r = p.petal_length * p.ovary_expansion;
        let a = r * p.axial_expansion;
        let first = e.positions.len();
        // Radial growth fills the shoulders. Axial growth stretches a
        // narrow neck until lateral expansion fills out the carpel ribs.
        let lateral = smooth((p.ovary_expansion - 1.) / 1.6);
        let shoulders = lateral * smooth((1.12 - p.axial_expansion) / 0.28);
        let stretch = smooth((p.axial_expansion - 1.1) / 0.65);
        let neck = stretch * (1. - 0.34 * lateral);
        let ribs = stretch * lateral;
        let order = p.petals.floor();
        // The whorls leave no mark on a wall that grows out flat or long.
        let marked = 1. - (p.ovary_flattening + p.wing + p.ovary_elongation).min(1.);
        // A short pod tapers all along; a long one keeps its width.
        let even = p.ovary_elongation / (p.ovary_elongation + 8.);
        // Meridian samples in radial and axial growth units, followed
        // by their additional displacement under shoulder expansion.
        const SECTION: [[f64; 4]; 13] = [
            [0., 0., 0., 0.],
            [0.115, -0.046, 0.02, -0.045],
            [0.31, -0.012, 0.045, -0.25],
            [0.57, 0.10, 0.07, -0.35],
            [0.81, 0.325, 0.09, -0.39],
            [0.958, 0.61, 0.057, -0.33],
            [1., 0.93, -0.014, -0.15],
            [0.93, 1.30, -0.055, -0.01],
            [0.76, 1.59, -0.05, 0.02],
            [0.54, 1.79, -0.045, -0.04],
            [0.29, 1.89, -0.025, -0.20],
            [0.094, 1.91, 0., -0.37],
            [0., 1.87, 0., -0.33],
        ];
        for (j, [width, height, dw, dh]) in SECTION.into_iter().enumerate() {
            let t = j as f64 / RINGS as f64;
            let pole = j == 0 || j == RINGS as usize;
            let latitude = -(PI * t).cos_fixed();
            let narrow = 1. - smooth((t - 0.20) / 0.49);
            let width = (width + shoulders * dw) * (1. - 0.73 * neck * narrow);
            let height = height + shoulders * dh + 0.34 * neck * narrow * smooth((t - 0.09) / 0.24);
            let along = smooth(t) + even * (smooth(2.5 * t - 0.75) - smooth(t));
            let along = r * p.ovary_elongation * along;
            for k in 0..if pole { 1 } else { SIDES } {
                let theta = TAU * k as f64 / SIDES as f64;
                let (z, x) = theta.sin_cos_fixed();
                // Interpolate whole whorls so fractional floral orders
                // remain periodic. The floret's seeded frame turns the
                // unequal sides and the persistent calyx with the fruit.
                let phase = theta * order + 0.42 * t;
                let lobe = (1. - p.petals.fract()) * phase.cos_fixed()
                    + p.petals.fract() * (phase + theta).cos_fixed();
                let lobe = lobe * marked;
                let remnant = if j == 11 { 1. } else { 0. };
                let ridge = 0.009 + 0.15 * ribs + 0.026 * shoulders * latitude * latitude;
                let bias = 0.026 * (x + z * latitude) + 0.015 * x * z;
                let w = r * width * (1. + bias + lobe * (ridge + 0.46 * remnant));
                let rim = 0.16 * shoulders * latitude.powi(3) * width;
                let y = height + rim * lobe + 0.034 * width * z + 0.061 * remnant * lobe;
                let thin = w * z * (1. - p.ovary_flattening);
                let at = wing::grown(p, r, (t, theta), Vec3::new(w * x, a * y + along, thin));
                e.positions.push(at);
                // A flat wall has no withered calyx at its tip to colour.
                e.coords.extend([2., (latitude * marked) as f32]);
            }
        }
        let parts = wing::part(p, e, first, r);
        Self { parts }
    }

    fn vertex(base: u32, j: u32, k: u32) -> u32 {
        base + match j {
            0 => 0,
            RINGS => 1 + (RINGS - 1) * SIDES,
            _ => 1 + (j - 1) * SIDES + k % SIDES,
        }
    }

    /// Every `up`th ring and `round`th meridian of the part from `base` on.
    fn triangles(base: u32, indices: &mut Vec<u32>, (up, round): (u32, u32)) {
        for j in (0..RINGS).step_by(up as usize) {
            for k in (0..SIDES).step_by(round as usize) {
                let a = Self::vertex(base, j, k);
                let b = Self::vertex(base, j + up, k);
                let c = Self::vertex(base, j + up, k + round);
                let d = Self::vertex(base, j, k + round);
                if j + up < RINGS {
                    indices.extend([a, b, c]);
                }
                if j > 0 {
                    indices.extend([a, c, d]);
                }
            }
        }
    }

    /// The skin with only every so many of its rings and meridians, coarser
    /// the more it is `halved`, down to eight faces, and how far that stands
    /// off the whole one. Two parts share those faces, four to each.
    pub fn level(&self, e: &mut Element, indices: &mut Vec<u32>, halved: usize) -> f64 {
        let steps = match self.parts.len() {
            1 => [(1, 1), (2, 2), (4, 4), (6, 6)],
            _ => [(1, 1), (2, 4), (4, 12), (6, 12)],
        };
        let mut farthest = 0.0_f64;
        for &base in &self.parts {
            let mut own = Vec::new();
            Self::triangles(base, &mut own, steps[halved]);
            if halved > 0 {
                let mut whole = Vec::new();
                Self::triangles(base, &mut whole, (1, 1));
                let ends = [0, RINGS].map(|j| e.positions[Self::vertex(base, j, 0) as usize]);
                cover::over(e, &mut own, &whole, (ends[0] + ends[1]) * 0.5);
                farthest = farthest.max(cover::off(e, &own, &whole));
            }
            if steps[halved].1 == SIDES / 2 {
                two_sided(e, &mut own);
            }
            indices.append(&mut own);
        }
        farthest
    }
}

/// Gives the back of a flat sheet corners of its own, so each side is lit by
/// the way it faces.
fn two_sided(e: &mut Element, sheet: &mut [u32]) {
    for t in sheet.as_chunks_mut::<3>().0 {
        let [a, b, c] = t.map(|i| e.positions[i as usize]);
        if (b - a).cross(c - a).z >= 0. {
            continue;
        }
        for i in t {
            let k = *i as usize;
            *i = e.positions.len() as u32;
            e.positions.push(e.positions[k]);
            e.coords.extend_from_within(2 * k..2 * k + 2);
        }
    }
}
