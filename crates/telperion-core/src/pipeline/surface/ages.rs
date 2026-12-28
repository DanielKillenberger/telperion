//! How old the bark of a point of the wood is, from its radius and height.
//!
//! The rule is the material crate's `bark_age_eval` and `bark_youth`, read here for whoever draws the wood
//! without that shader; `shader_tests/ages.rs` holds the two together.
use crate::{material::MaterialParams, math::smoothstep};

/// The family's rows the bark's age is read from, in metres.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct BarkAges {
    pub mature_radius: f64,
    pub mature_span: f64,
    pub upper_height: f64,
    pub upper_span: f64,
    pub shoot_radius: f64,
}

impl BarkAges {
    pub fn of(m: &MaterialParams) -> Self {
        Self {
            mature_radius: m.mature_radius,
            mature_span: m.mature_span,
            upper_height: m.upper_bark_height,
            upper_span: m.upper_bark_span,
            shoot_radius: m.shoot_radius,
        }
    }

    /// The share of mature bark: one on thick, low wood, falling to zero on
    /// thin wood and up the stem; zero where the family has no mature bark.
    pub fn mature(&self, radius: f64, y: f64) -> f64 {
        let past = |from: f64, span: f64, v: f64| smoothstep(from, from + span.max(1e-6), v);
        let thick = past(self.mature_radius, self.mature_span, radius);
        let low = 1.0 - past(self.upper_height, self.upper_span, y.max(0.0));
        match (self.mature_radius > 0.0, self.upper_height > 0.0) {
            (true, true) => thick * low,
            (true, false) => thick,
            (false, true) => low,
            (false, false) => 0.0,
        }
    }

    /// The share of young shoot: one up to the family's shoot radius, zero
    /// from twice it; zero where the family tells no shoot from its bark.
    pub fn shoot(&self, radius: f64) -> f64 {
        if self.shoot_radius > 0.0 {
            1.0 - smoothstep(self.shoot_radius, 2.0 * self.shoot_radius, radius)
        } else {
            0.0
        }
    }

    /// Both shares, the mature first, each a unorm8. Dead wood is no shoot.
    pub fn codes(&self, radius: f64, y: f64, dead: bool) -> [u8; 2] {
        let shoot = if dead { 0.0 } else { self.shoot(radius) };
        [self.mature(radius, y), shoot].map(|v| (v * 255.0).round() as u8)
    }
}
