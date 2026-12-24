//! The ovary and corolla share a floret's lineage, pedicel and placement.
use super::{cover, presence, smooth, unit, BloomParams, Element, Vec3, OPENING};
use crate::{math::Transcendental, support::lineage_keys::FRUIT_SET};
use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Default)]
pub(super) struct Ovary {
    pub scale: f64,
    pub ripe: f64,
    // Volume relative to a sphere of 2 cm radius.
    pub load: f64,
}

pub(super) fn active(p: &BloomParams) -> bool {
    p.fruit_set > 0. && p.ovary_expansion > 0. && p.lasts > 0.
}

pub(super) fn develop(p: &BloomParams, key: u64, now: f64, vigour: f64) -> Ovary {
    let life = p.lasts * (1. - 0.5 * p.stagger);
    let offset = unit(key, OPENING) * (p.lasts - life);
    let elapsed = (now - p.opens - offset).rem_euclid(1.);
    let u = (elapsed - 0.75 * life) / (1. - 0.75 * life);
    let growth = smooth(u / 0.45) * (1. - smooth((u - 0.65) / 0.15));
    let scale = vigour * presence(p.fruit_set, unit(key, FRUIT_SET)) * growth;
    let radius = p.petal_length * p.ovary_expansion * scale;
    Ovary {
        scale,
        ripe: smooth((u - 0.25) / 0.25),
        load: load(radius, p.axial_expansion),
    }
}

pub(super) fn load(radius: f64, aspect: f64) -> f64 {
    (radius / 0.02).powi(3) * aspect
}

impl BloomParams {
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
    if moment <= 0. {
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
    direction.rotate(axis, angle * flex(moment))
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
