//! The ovary and corolla share a floret's lineage, pedicel and placement.
use super::{cover, presence, smooth, unit, BloomParams, Element, Vec3};
use crate::{math::Transcendental, support::lineage_keys::FRUIT_SET};
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Default)]
pub(super) struct Ovary {
    pub scale: f64,
    pub ripe: f64,
    // Volume relative to a sphere of 2 cm radius.
    pub load: f64,
    /// The most it has weighed: a stalk that bent keeps its bend.
    pub borne: f64,
}

pub(super) fn active(p: &BloomParams) -> bool {
    p.fruit_set > 0. && p.ovary_expansion > 0. && p.lasts > 0.
}

/// The ovary of the floret keyed `key` that opens at `opening` of the spread.
pub(super) fn develop(p: &BloomParams, (key, opening): (u64, f64), now: f64, vigour: f64) -> Ovary {
    let life = p.life();
    let offset = opening * (p.lasts - life);
    let elapsed = (now - p.opens - offset).rem_euclid(1.);
    let u = (elapsed - FADES * life) / (1. - FADES * life);
    let (ripe, half) = (p.fruit_ripening, 0.5 * p.hangs());
    let set = vigour * presence(p.fruit_set, unit(key, FRUIT_SET));
    let grown = smooth(u / (0.9 * ripe));
    let scale = set * (grown * (1. - smooth((u - (ripe + half)) / half)));
    let weighs = |scale: f64| {
        load(
            p.petal_length * p.ovary_expansion * scale,
            p.axial_expansion,
        )
    };
    Ovary {
        scale,
        ripe: smooth((u - 0.5 * ripe) / (0.5 * ripe)),
        load: weighs(scale),
        borne: weighs(set * grown),
    }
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
    fn life(&self) -> f64 {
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
        load(
            self.petal_length * self.ovary_expansion,
            self.axial_expansion,
        ) as f32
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
    base: u32,
}

const RINGS: u32 = 12;
const SIDES: u32 = 24;

impl Skin {
    pub fn append(e: &mut Element, p: &BloomParams) -> Self {
        let r = p.petal_length * p.ovary_expansion;
        let a = r * p.axial_expansion;
        let skin = Self {
            base: e.positions.len() as u32,
        };
        // Radial growth fills the shoulders. Axial growth stretches a
        // narrow neck until lateral expansion fills out the carpel ribs.
        let lateral = smooth((p.ovary_expansion - 1.) / 1.6);
        let shoulders = lateral * smooth((1.12 - p.axial_expansion) / 0.28);
        let stretch = smooth((p.axial_expansion - 1.1) / 0.65);
        let neck = stretch * (1. - 0.34 * lateral);
        let ribs = stretch * lateral;
        let order = p.petals.floor();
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
            for k in 0..if pole { 1 } else { SIDES } {
                let theta = TAU * k as f64 / SIDES as f64;
                let (z, x) = theta.sin_cos_fixed();
                // Interpolate whole whorls so fractional floral orders
                // remain periodic. The floret's seeded frame turns the
                // unequal sides and the persistent calyx with the fruit.
                let phase = theta * order + 0.42 * t;
                let lobe = (1. - p.petals.fract()) * phase.cos_fixed()
                    + p.petals.fract() * (phase + theta).cos_fixed();
                let remnant = if j == 11 { 1. } else { 0. };
                let ridge = 0.009 + 0.15 * ribs + 0.026 * shoulders * latitude * latitude;
                let bias = 0.026 * (x + z * latitude) + 0.015 * x * z;
                let w = r * width * (1. + bias + lobe * (ridge + 0.46 * remnant));
                let rim = 0.16 * shoulders * latitude.powi(3) * width;
                let y = height + rim * lobe + 0.034 * width * z + 0.061 * remnant * lobe;
                e.positions.push(Vec3::new(w * x, a * y, w * z));
                e.coords.extend([2., latitude as f32]);
            }
        }
        skin
    }

    fn vertex(&self, j: u32, k: u32) -> u32 {
        self.base
            + match j {
                0 => 0,
                RINGS => 1 + (RINGS - 1) * SIDES,
                _ => 1 + (j - 1) * SIDES + k % SIDES,
            }
    }

    fn triangles(&self, indices: &mut Vec<u32>, step: u32) {
        for j in (0..RINGS).step_by(step as usize) {
            for k in (0..SIDES).step_by(step as usize) {
                let a = self.vertex(j, k);
                let b = self.vertex(j + step, k);
                let c = self.vertex(j + step, k + step);
                let d = self.vertex(j, k + step);
                if j + step < RINGS {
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
    /// off the whole one.
    pub fn level(&self, e: &mut Element, indices: &mut Vec<u32>, halved: usize) -> f64 {
        self.triangles(indices, [1, 2, 4, 6][halved]);
        if halved == 0 {
            return 0.;
        }
        let mut whole = Vec::new();
        self.triangles(&mut whole, 1);
        let [low, high] = [0, RINGS].map(|j| e.positions[self.vertex(j, 0) as usize]);
        cover::over(e, indices, &whole, (low + high) * 0.5);
        cover::off(e, indices, &whole)
    }
}
