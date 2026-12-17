//! The ovary and corolla share a floret's lineage, pedicel and placement.
use super::{presence, smooth, unit, BloomParams, Element, Vec3, OPENING};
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
        load: (radius / 0.02).powi(3) * p.axial_expansion,
    }
}

/// The torque vanishes along gravity, including the antipodal upright case.
pub(super) fn sag(direction: Vec3, moment: f64) -> Vec3 {
    let axis = direction.cross(-Vec3::Y);
    let lever = axis.length();
    if moment <= 0. || lever < 1e-12 {
        return direction;
    }
    direction.rotate(axis / lever, lever * moment / (moment + 0.03))
}

/// Closed ellipsoid with a single vertex at each pole. Coarser levels
/// reuse a subset of the same rings. The +Y axis starts at the pedicel.
pub(super) struct Skin {
    base: u32,
    radius: f64,
}

const RINGS: u32 = 12;
const SIDES: u32 = 24;

impl Skin {
    pub fn append(e: &mut Element, p: &BloomParams) -> Self {
        let r = p.petal_length * p.ovary_expansion;
        let a = r * p.axial_expansion;
        let skin = Self {
            base: e.positions.len() as u32,
            radius: r.max(a),
        };
        for j in 0..=RINGS {
            let pole = j == 0 || j == RINGS;
            let (s, c) = (PI * j as f64 / RINGS as f64).sin_cos_fixed();
            let width = if pole { 0. } else { r * s };
            for k in 0..if pole { 1 } else { SIDES } {
                let (z, x) = (TAU * k as f64 / SIDES as f64).sin_cos_fixed();
                e.positions
                    .push(Vec3::new(x * width, (1. - c) * a, z * width));
                // Local latitude survives anisotropic growth and motion.
                e.coords.extend([2., -c as f32]);
            }
        }
        skin.triangles(&mut e.indices, 1);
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

    pub fn level(&self, indices: &mut Vec<u32>, remaining: usize) -> f64 {
        let (step, error) = match remaining {
            0 => (1, 0.),
            1 => (2, 0.08),
            // Extra petal levels (e.g. a notch) may reuse this skin, but
            // their combined error ladder must remain strictly ordered.
            n => (4, 0.30 + 0.01 * (n - 2) as f64),
        };
        self.triangles(indices, step);
        self.radius * error
    }
}
