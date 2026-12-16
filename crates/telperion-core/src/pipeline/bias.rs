//! Supernatural writhe and spiral displacement field applied in `grow::convert`.
use crate::catalogue::{bounded, input, tuned, value, Blend, Bounds, Dial, Site};
use crate::{Error, Result};
use std::f64::consts::TAU;

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct SupernaturalParams in "/skeleton/bias/supernatural" {
        /// Whether the supernatural field bends the wood. Off, the bias reads
        /// the amplitude, wavelength and spiral as zero.
        pub enabled: bool = "enabled" "switch" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 3,
            note: "Does not gate `maxWritheMagnitude`. A walk interpolates what each side \
                applies.",
            blend: Blend::Coupled,
            dial: Dial::Excluded("Boolean, not a numeric scalar."),
        },
        /// How far a branch may wander from a straight course, as a share of
        /// the tree's height. Raising it makes the wood wind and stray more. At
        /// zero the wood holds a straight course and the spiral rate does
        /// nothing, and any rise starts the wander.
        pub writhe_amplitude: f64 = "writheAmplitude" "share of height"
            Bounds::at_least(0.0) => [Grow] {
            wire: 4,
            check: input(Site::Bias, 0, "growth bias"),
            applies: "`enabled` off",
            note: "`TAU·spiralRate·amplitude` and `TAU·amplitude/wavelength` must be finite \
                (`supernatural numeric range`).",
            blend: Blend::Coupled,
            dial: tuned("writhe_amplitude", "how far a branch wanders from a straight course, as \
                a share of the height; at zero the wood holds a straight course and the spiral \
                rate does nothing, and any rise starts the wander",
                [0.0, 0.165], [0.025, 0.05], "capped").span([0.0, 0.165])
                .cap("ceiling capped: the generator validates only a floor here (0), so there is \
                    no validated ceiling to widen to; the ceiling stays at the preset span until \
                    the generator authors one"),
        },
        /// How long each of those wanders runs, as a share of the height.
        /// Raising it gives fewer, lazier bends; lowering it gives tighter kinks.
        pub writhe_wavelength: f64 = "writheWavelength" "share of height"
            Bounds::above(0.0) => [Grow] {
            wire: 5,
            check: input(Site::Writhe, 1, "writheWavelength"),
            applies: "`enabled` off, or `writheAmplitude` zero",
            note: "Checked while dormant too.",
            blend: Blend::Coupled,
            dial: tuned("writhe_wavelength", "how long one of those wanders runs, as a share of \
                the height",
                [0.225, 0.675], [0.05, 0.1], "capped").span([0.225, 0.675])
                .cap("capped both ways: the generator validates no closed range here (only \
                    positive and finite); the row stays at the preset span until the generator \
                    authors one"),
        },
        /// How many full turns the wander winds around the trunk over the
        /// tree's height. Raising it tightens the spiral. At zero the wander
        /// winds around nothing, and any rise starts the spiral.
        pub spiral_rate: f64 = "spiralRate" "turns over the height"
            Bounds::at_least(0.0) => [Grow] {
            wire: 7,
            check: input(Site::Bias, 1, "growth bias"),
            applies: "`enabled` off, or `writheAmplitude` zero",
            blend: Blend::Coupled,
            dial: tuned("spiral_rate", "how many turns the wander winds around the trunk over \
                the height; at zero the wander winds around nothing, and any rise starts the \
                spiral",
                [0.0, 3.9], [0.5, 1.0], "capped").span([0.0, 3.9])
                .cap("ceiling capped: the generator validates only a floor here (0), so there is \
                    no validated ceiling to widen to; the ceiling stays at the preset span until \
                    the generator authors one"),
        },
        /// The ceiling on how hard the wander may pull in any one step, so
        /// the other writhe rows cannot bend the wood arbitrarily.
        #[cfg_attr(
            feature = "json",
            serde(default = "crate::ranges::default_max_writhe_magnitude")
        )]
        pub max_writhe_magnitude: f64 = "maxWritheMagnitude" "-"
            Bounds::closed(0.0, 8.0) => [Grow] {
            wire: 6,
            check: value(Site::Writhe, 0, "maxWritheMagnitude"),
            note: "Applies with `enabled` off, and caps the writhe amplitude in conversion.",
            blend: Blend::Coupled,
            dial: bounded("max_writhe_magnitude", "the ceiling on how hard the wander may pull \
                in one step", [1.0, 2.0]),
        },
    }
}

impl Default for SupernaturalParams {
    fn default() -> Self {
        Self::NONE
    }
}

impl SupernaturalParams {
    pub const NONE: Self = Self {
        enabled: false,
        writhe_amplitude: 0.0,
        writhe_wavelength: 0.45,
        spiral_rate: 0.0,
        max_writhe_magnitude: crate::ranges::default_max_writhe_magnitude(),
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct BiasParams {
    pub supernatural: SupernaturalParams,
}

impl BiasParams {
    pub const NONE: Self = Self {
        supernatural: SupernaturalParams::NONE,
    };

    pub fn validate(&self) -> Result<()> {
        let s = &self.supernatural;
        crate::catalogue::check(SupernaturalParams::CHECKS, s, Site::Writhe)?;
        if !(TAU * s.spiral_rate * s.writhe_amplitude).is_finite()
            || !(TAU * s.writhe_amplitude / s.writhe_wavelength).is_finite()
        {
            return Err(Error::InvalidInput("supernatural numeric range"));
        }
        crate::catalogue::check(SupernaturalParams::CHECKS, s, Site::Bias)
    }
}
