//! Runtime crown envelope derived from a grown tree (`pipeline::input::grown_envelope`).
use crate::math::Transcendental;
use crate::{math::Vec3, noise, Error, Result};
pub mod queries;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct Envelope {
    /// The tree's height in metres.
    pub height: f64,
    /// Where the crown starts, as a share of the height.
    pub crown_base: f64,
    /// The crown's widest radius as a share of the height.
    pub spread: f64,
    /// Where the crown is widest, as a share of the way from crown base to top.
    pub fullness: f64,
    /// Superellipse shoulder exponent of the crown outline.
    pub shoulder: f64,
    /// Outline radial irregularity amplitude (zero on smooth grown envelopes).
    pub irregularity: f64,
    /// Wavelength of radial irregularity as a share of height.
    pub lobe_scale: f64,
}

impl Default for Envelope {
    fn default() -> Self {
        Self {
            height: 24.0,
            crown_base: 0.3,
            spread: 0.3,
            fullness: 0.45,
            shoulder: 2.2,
            irregularity: 0.0,
            lobe_scale: 0.5,
        }
    }
}

impl Envelope {
    pub fn validate(&self) -> Result<()> {
        if !self.height.is_finite()
            || self.height < 0.0
            || !self.crown_base.is_finite()
            || !(0.0..=1.0).contains(&self.crown_base)
            || !self.spread.is_finite()
            || self.spread < 0.0
            || !self.fullness.is_finite()
            || !(0.0..=1.0).contains(&self.fullness)
            || !self.shoulder.is_finite()
            || self.shoulder <= 0.0
            || !(self.height * self.spread).is_finite()
        {
            return Err(Error::InvalidInput("envelope"));
        }
        if !self.irregularity.is_finite() || !(0.0..=0.5).contains(&self.irregularity) {
            return Err(Error::InvalidInput("envelope irregularity"));
        }
        if !self.lobe_scale.is_finite() || !(0.05..=1.0).contains(&self.lobe_scale) {
            return Err(Error::InvalidInput("envelope lobe scale"));
        }
        Ok(())
    }

    pub fn max_radius(&self) -> f64 {
        self.height * self.spread
    }

    pub fn radius_at(&self, y: f64) -> f64 {
        queries::radius();
        let base = self.height * self.crown_base;
        let span = self.height - base;
        if span <= 0.0 {
            return 0.0;
        }
        let t = (y - base) / span;
        if t <= 0.0 || t >= 1.0 {
            return 0.0;
        }
        let fullness = self.fullness;
        let shoulder = self.shoulder;
        let p = if t < fullness {
            1.0 - t / fullness
        } else {
            (t - fullness) / (1.0 - fullness)
        };
        self.max_radius() * quadrant(p, shoulder)
    }

    pub fn radius_at_bearing(&self, y: f64, azimuth: f64, seed: u32) -> f64 {
        self.lobed(y, azimuth.cos_fixed(), azimuth.sin_fixed(), seed)
    }

    pub fn radius_toward(&self, p: Vec3, seed: u32) -> f64 {
        if self.irregularity == 0.0 {
            return self.radius_at(p.y);
        }
        let radial = p.x.hypot_fixed(p.z);
        if radial <= 0.0 {
            return self.lobed(p.y, 1.0, 0.0, seed);
        }
        self.lobed(p.y, p.x / radial, p.z / radial, seed)
    }

    fn lobed(&self, y: f64, cos: f64, sin: f64, seed: u32) -> f64 {
        let radius = self.radius_at(y);
        if self.irregularity == 0.0 || radius <= 0.0 {
            return radius;
        }
        let wavelength = (self.lobe_scale * self.height).max(1e-6);
        let around = self.max_radius() / wavelength;
        let at = Vec3::new(cos * around, y / wavelength, sin * around);
        radius * (1.0 + self.irregularity * noise::seeded(seed, at).clamp(-1.0, 1.0))
    }

    pub fn contains(&self, p: Vec3, tolerance: f64, seed: u32) -> bool {
        p.is_finite()
            && tolerance.is_finite()
            && tolerance >= 0.0
            && p.y >= -tolerance
            && p.y <= self.height + tolerance
            && p.x.hypot_fixed(p.z) <= self.radius_toward(p, seed) + tolerance
    }

    pub fn profile(&self) -> Vec<[f64; 2]> {
        let base = self.height * self.crown_base;
        (0..=128)
            .map(|i| {
                let y = base + (self.height - base) * i as f64 / 128.0;
                [self.radius_at(y), y]
            })
            .collect()
    }

    pub fn distance_to_profile(&self, r: f64, y: f64) -> f64 {
        distance_to_profile(&self.profile(), r, y)
    }
}

pub(crate) fn quadrant(p: f64, shoulder: f64) -> f64 {
    if shoulder == 1.0 {
        return (1.0 - p).max(0.0);
    }
    let rest = -(shoulder * p.ln_fixed()).exp_m1_fixed();
    if !(rest > 0.0) {
        return 0.0;
    }
    (rest.ln_fixed() / shoulder).exp_fixed()
}

pub fn distance_to_profile(profile: &[[f64; 2]], r: f64, y: f64) -> f64 {
    let mut exceptional = f64::INFINITY;
    let squared = profile
        .windows(2)
        .map(|pair| {
            let [ar, ay] = pair[0];
            let [br, by] = pair[1];
            let dr = br - ar;
            let dy = by - ay;
            let length = dr * dr + dy * dy;
            let t = if length > 0.0 {
                ((r - ar) * dr + (y - ay) * dy) / length
            } else {
                0.0
            };
            let t = t.clamp(0.0, 1.0);
            let x = r - ar - dr * t;
            let y = y - ay - dy * t;
            let squared = x * x + y * y;
            if squared.is_normal() || (x == 0.0 && y == 0.0) {
                squared
            } else {
                exceptional = exceptional.min(x.hypot_fixed(y));
                f64::INFINITY
            }
        })
        .fold(f64::INFINITY, f64::min);
    squared.sqrt().min(exceptional)
}
