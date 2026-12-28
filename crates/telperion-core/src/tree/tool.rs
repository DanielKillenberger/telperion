//! What a cut was made with. A tool shapes the surface; the wood under it
//! gives the colour. Every number is a size or a share, and one at zero adds
//! nothing, so a tool is a point between the others and not a kind.

/// The shape a tool leaves on wood, in metres unless it says otherwise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CutTool {
    /// How deep a saw's strokes stand in the face, how far apart they lie and
    /// how wide a circle they bend along. These lines are drawn on the face
    /// and are not in its mesh. A chainsaw's stand within 0.25 mm on half of
    /// it and 2.4 mm at most, so a face seen flat from the side is that much
    /// too even. Strokes of centimetres would look painted on.
    pub stroke: f64,
    pub stroke_spacing: f64,
    pub stroke_radius: f64,
    /// The step where the cut from the other side met the first one, and the
    /// height of the fibres that tore between the two.
    pub step: f64,
    pub hinge: f64,
    /// The breadth of a chip an axe took, and how far its floor leans, as a
    /// slope.
    pub chip: f64,
    pub chip_lean: f64,
    /// The slope of the two sides an axe works down from the middle.
    pub roof: f64,
    /// How long the splinters of a break stand, in radii of the limb, where most
    /// are a tenth of it and a few half as long again, and how broad the
    /// narrowest are.
    pub splinter: f64,
    pub splinter_width: f64,
    /// How far the bark is torn back from the edge.
    pub torn_bark: f64,
}

impl CutTool {
    /// As many numbers as a tool has.
    pub const NUMBERS: usize = 11;

    /// No mark at all: a knife's cut, or a split along the grain.
    pub const NONE: Self = Self {
        stroke: 0.0,
        stroke_spacing: 0.0,
        stroke_radius: 0.0,
        step: 0.0,
        hinge: 0.0,
        chip: 0.0,
        chip_lean: 0.0,
        roof: 0.0,
        splinter: 0.0,
        splinter_width: 0.0,
        torn_bark: 0.0,
    };

    /// A chain's teeth, round the nose of the bar.
    pub const CHAINSAW: Self = Self {
        stroke: 0.0016,
        stroke_spacing: 0.008,
        stroke_radius: 0.55,
        step: 0.004,
        hinge: 0.012,
        torn_bark: 0.006,
        ..Self::NONE
    };

    /// Fine and nearly straight.
    pub const HANDSAW: Self = Self {
        stroke: 0.0004,
        stroke_spacing: 0.0028,
        stroke_radius: 6.0,
        step: 0.0015,
        hinge: 0.007,
        torn_bark: 0.004,
        ..Self::CHAINSAW
    };

    pub const AXE: Self = Self {
        chip: 0.055,
        chip_lean: 0.42,
        roof: 0.75,
        torn_bark: 0.008,
        ..Self::NONE
    };

    /// Wind, snow or a fall: no blade at all.
    pub const BREAK: Self = Self {
        splinter: 2.2,
        splinter_width: 0.012,
        torn_bark: 0.02,
        ..Self::NONE
    };

    /// The tool `numbers` describe, in the order they are listed.
    pub fn from_numbers(numbers: [f64; Self::NUMBERS]) -> Self {
        let [stroke, stroke_spacing, stroke_radius, step, hinge, chip, chip_lean, roof, splinter, splinter_width, torn_bark] =
            numbers;
        Self {
            stroke,
            stroke_spacing,
            stroke_radius,
            step,
            hinge,
            chip,
            chip_lean,
            roof,
            splinter,
            splinter_width,
            torn_bark,
        }
    }

    pub fn numbers(&self) -> [f64; Self::NUMBERS] {
        [
            self.stroke,
            self.stroke_spacing,
            self.stroke_radius,
            self.step,
            self.hinge,
            self.chip,
            self.chip_lean,
            self.roof,
            self.splinter,
            self.splinter_width,
            self.torn_bark,
        ]
    }

    /// Refuses numbers that shape no surface: one that is not finite or below
    /// zero, or a stroke with nothing between it and the next.
    pub(crate) fn validate(&self) -> crate::Result<()> {
        let sound = |v: &f64| (0.0..=f64::from(f32::MAX)).contains(v);
        let apart = self.stroke == 0.0 || self.stroke_spacing >= f64::from(f32::MIN_POSITIVE);
        if !self.numbers().iter().all(sound) || !apart {
            return Err(crate::Error::InvalidInput("cut tool"));
        }
        Ok(())
    }

    /// How high the fibres that tore stand on a limb of `radius`: what holds
    /// them is as thick as the limb, so a thin one's tear off shorter.
    pub fn fibres(&self, radius: f64) -> f64 {
        /// The radius from which on they stand as high as the tool leaves them.
        const STOUT: f64 = 0.1;
        self.hinge * (radius / STOUT).min(1.0)
    }

    /// The furthest the surface stands off the cut's plane on a limb of
    /// `radius`.
    pub fn relief(&self, radius: f64) -> f64 {
        self.relief_along(radius, 1.0)
    }

    /// The same along a limb that leans, where what a blade left lies `rise`
    /// times as far as it stands off the plane (`Saw::rise`).
    pub(crate) fn relief_along(&self, radius: f64, rise: f64) -> f64 {
        let fibres = self.fibres(radius);
        let blade = self.stroke + self.step + fibres + (self.chip + 0.34 * radius) * self.chip_lean;
        rise * (blade + radius * self.roof) + self.torn_bark + radius * 1.9 * self.splinter
    }
}

/// A tool nobody named is a saw.
impl Default for CutTool {
    fn default() -> Self {
        Self::CHAINSAW
    }
}
