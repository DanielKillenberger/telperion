//! Light carried by the flowers, read only at draw time.
use super::*;

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct BloomLight in "/supernatural/light" {
        /// Red emission.
        pub red: f64 = "red" "linear" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 358, check: input(Site::Supernatural, 0, "red"),
            applies: "group off, no flowers or emission zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Green emission.
        pub green: f64 = "green" "linear" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 359, check: input(Site::Supernatural, 1, "green"),
            applies: "group off, no flowers or emission zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Blue emission.
        pub blue: f64 = "blue" "linear" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 360, check: input(Site::Supernatural, 2, "blue"),
            applies: "group off, no flowers or emission zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Peak floret radiance.
        pub strength: f64 = "strength" "radiance" Bounds::closed(0.0, 32.0) => [Draw] {
            wire: 361, check: input(Site::Supernatural, 3, "strength"),
            applies: "group off, no flowers or emission zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Irradiance at the centre of the bloom.
        pub reach: f64 = "reach" "gain" Bounds::closed(0.0, 8.0) => [Draw] {
            wire: 362, check: input(Site::Supernatural, 4, "reach"),
            applies: "group off, no flowers or emission zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Airlight along a full diameter.
        pub haze: f64 = "haze" "gain" Bounds::closed(0.0, 2.0) => [Draw] {
            wire: 363, check: input(Site::Supernatural, 5, "haze"),
            applies: "group off, no flowers or emission zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Seconds per cycle, zero for steady light.
        pub period: f64 = "period" "seconds" Bounds::closed(0.0, 86400.0) => [Draw] {
            wire: 364, check: input(Site::Supernatural, 6, "period"),
            applies: "group off, no flowers or emission zero, period or depth zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Cycle offset.
        pub phase: f64 = "phase" "turns" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 365, check: input(Site::Supernatural, 7, "phase"),
            applies: "group off, no flowers or emission zero, period or depth zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Fraction lost at minimum.
        pub depth: f64 = "depth" "share" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 366, check: input(Site::Supernatural, 8, "depth"),
            applies: "group off, no flowers or emission zero, period or depth zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Sharpness of the raised cosine.
        pub shape: f64 = "shape" "exponent increment" Bounds::closed(0.0, 4.0) => [Draw] {
            wire: 367, check: input(Site::Supernatural, 9, "shape"),
            applies: "group off, no flowers or emission zero, period or depth zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Falling drops per floret.
        pub drops: f64 = "drops" "share" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 368, check: input(Site::Supernatural, 10, "drops"),
            applies: "group off, no flowers or emission zero, drops, speed or size zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Speed toward the ground.
        pub fall_speed: f64 = "fallSpeed" "m/s" Bounds::closed(0.0, 20.0) => [Draw] {
            wire: 369, check: input(Site::Supernatural, 11, "fallSpeed"),
            applies: "group off, no flowers or emission zero, drops, speed or size zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Radius of a drop.
        pub drop_size: f64 = "dropSize" "metres" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 370, check: input(Site::Supernatural, 12, "dropSize"),
            applies: "group off, no flowers or emission zero, drops, speed or size zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Fraction of flower light caught by mirror backs and margins.
        #[cfg_attr(feature = "json", serde(default))]
        pub lustre: f64 = "lustre" "share" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 372, check: input(Site::Supernatural, 13, "lustre"),
            applies: "group off, no emission or no reflective leaf surfaces",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
        /// Concentrate flower emission in the throat, shading the petal tips.
        #[cfg_attr(feature = "json", serde(default))]
        pub throat: f64 = "throat" "share" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 373, check: input(Site::Supernatural, 14, "throat"),
            applies: "group off, no flowers or emission zero",
            blend: Blend::Coupled, dial: LEGENDARY,
        },
    }
}

impl BloomLight {
    pub const NONE: Self = Self {
        red: 0.0,
        green: 0.0,
        blue: 0.0,
        strength: 0.0,
        reach: 0.0,
        haze: 0.0,
        period: 0.0,
        phase: 0.0,
        depth: 0.0,
        shape: 0.0,
        drops: 0.0,
        fall_speed: 0.0,
        drop_size: 0.0,
        lustre: 0.0,
        throat: 0.0,
    };

    pub(super) fn blend(self, other: Self, t: f64) -> Self {
        Self {
            red: linear(self.red, other.red, t),
            green: linear(self.green, other.green, t),
            blue: linear(self.blue, other.blue, t),
            strength: linear(self.strength, other.strength, t),
            reach: linear(self.reach, other.reach, t),
            haze: linear(self.haze, other.haze, t),
            period: linear(self.period, other.period, t),
            phase: linear(self.phase, other.phase, t),
            depth: linear(self.depth, other.depth, t),
            shape: linear(self.shape, other.shape, t),
            drops: linear(self.drops, other.drops, t),
            fall_speed: linear(self.fall_speed, other.fall_speed, t),
            drop_size: linear(self.drop_size, other.drop_size, t),
            lustre: linear(self.lustre, other.lustre, t),
            throat: linear(self.throat, other.throat, t),
        }
    }
}
