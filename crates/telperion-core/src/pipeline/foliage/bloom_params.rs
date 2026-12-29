//! The flowers' value table (fn-216, option B): what an inflorescence is
//! where a bud flowers. A blossom, a corymb, a raceme and a
//! catkin differ only in these numbers; their colours are the material's.
use crate::catalogue::{input, Bounds, Site, FLOWERS};

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct BloomParams in "/bloom" {
        /// Propensity for a leafy shoot to flower. Enabled age overrides take precedence.
        #[cfg_attr(feature = "json", serde(default))]
        pub flowering: f64 = "flowering" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 438,
            check: input(Site::Bloom, 29, "bloom flowering"),
            applies: "enabled flowering ages, or neither shoots nor fronds",
            dial: FLOWERS,
        },
        /// How strongly flower buds develop in distal leaf axils instead of at
        /// shoot tips. A crown of fronds has no other place for them.
        #[cfg_attr(feature = "json", serde(default))]
        pub axillary_share: f64 = "axillaryShare" "share" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 439,
            check: input(Site::Bloom, 30, "bloom axillary share"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// Surviving buds on aging wood that can initiate flowers.
        #[cfg_attr(feature = "json", serde(default))]
        pub old_wood_flowering: f64 = "oldWoodFlowering" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 408,
            check: input(Site::Bloom, 21, "old wood flowering"),
            applies: "no surviving buds",
            dial: crate::catalogue::FLOWERS,
        },
        /// Propensity for an unspent side bud on young wood to open as a flower
        /// cluster, as a cherry flowers along last summer's shoots.
        #[cfg_attr(feature = "json", serde(default))]
        pub lateral_flowering: f64 = "lateralFlowering" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 452,
            check: input(Site::Bloom, 36, "lateral flowering"),
            applies: "no surviving buds",
            dial: FLOWERS,
        },
        /// Propensity for a floret to retain its ovary after flowering.
        #[cfg_attr(feature = "json", serde(default))]
        pub fruit_set: f64 = "fruitSet" "share" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 409,
            check: input(Site::Bloom, 22, "fruit set"),
            applies: "no flowering",
            dial: crate::catalogue::FLOWERS,
        },
        /// Radial ovary expansion in petal lengths.
        #[cfg_attr(feature = "json", serde(default = "unit_expansion"))]
        pub ovary_expansion: f64 = "ovaryExpansion" "petal lengths" Bounds::closed(0.0, 12.0) => [Plan] {
            wire: 410,
            check: input(Site::Bloom, 23, "ovary expansion"),
            applies: "no fruit set",
            dial: crate::catalogue::FLOWERS,
        },
        /// Axial growth relative to radial ovary expansion.
        #[cfg_attr(feature = "json", serde(default = "unit_expansion"))]
        pub axial_expansion: f64 = "axialExpansion" "ratio" Bounds::closed(0.25, 4.0) => [Plan] {
            wire: 411,
            check: input(Site::Bloom, 24, "axial expansion"),
            applies: "no fruit set",
            dial: crate::catalogue::FLOWERS,
        },
        /// How much longer a fruit grows between its two ends once it is as wide
        /// as it gets, in its own half widths: a pod's length. The ends keep
        /// their shape and the sides between them run on.
        #[cfg_attr(feature = "json", serde(default))]
        pub ovary_elongation: f64 = "ovaryElongation" "half widths" Bounds::closed(0.0, 80.0) => [Plan] {
            wire: 513,
            check: input(Site::Bloom, 52, "ovary elongation"),
            applies: "no fruit set",
            dial: FLOWERS,
        },
        /// How much less a fruit grows through its thickness than across, as a
        /// share: at zero it is round, at 0.9 a flat pod or an elm's seed.
        #[cfg_attr(feature = "json", serde(default))]
        pub ovary_flattening: f64 = "ovaryFlattening" "share" Bounds::closed(0.0, 0.98) => [Plan] {
            wire: 506,
            check: input(Site::Bloom, 45, "ovary flattening"),
            applies: "no fruit set",
            dial: FLOWERS,
        },
        /// How far the margin of a fruit's wall grows out into a thin wing, in the
        /// fruit's own half widths. Zero grows none.
        #[cfg_attr(feature = "json", serde(default))]
        pub wing: f64 = "wing" "half widths" Bounds::closed(0.0, 20.0) => [Plan] {
            wire: 507,
            check: input(Site::Bloom, 46, "wing"),
            applies: "no fruit set",
            dial: FLOWERS,
        },
        /// Where round the fruit its wing grows most: 0 at the tip as an ash's,
        /// 90 at both sides, 180 at the stalk.
        #[cfg_attr(feature = "json", serde(default))]
        pub wing_at: f64 = "wingAt" "degrees" Bounds::closed(0.0, 180.0) => [Plan] {
            wire: 508,
            check: input(Site::Bloom, 47, "wing at"),
            applies: "no fruit set, or `wing` zero",
            dial: FLOWERS,
        },
        /// How far round the fruit its wing reaches from there: a small share is
        /// a blade, one goes all the way round as an elm's.
        #[cfg_attr(feature = "json", serde(default = "default_wing_spread"))]
        pub wing_spread: f64 = "wingSpread" "share" Bounds::closed(0.1, 1.0) => [Plan] {
            wire: 509,
            check: input(Site::Bloom, 48, "wing spread"),
            applies: "no fruit set, or `wing` zero",
            dial: FLOWERS,
        },
        /// How much less the wing grows on one side of the fruit than on the
        /// other: at one, on one side alone.
        #[cfg_attr(feature = "json", serde(default))]
        pub wing_asymmetry: f64 = "wingAsymmetry" "share" Bounds::closed(0.0, 1.0) => [Plan] {
            wire: 510,
            check: input(Site::Bloom, 49, "wing asymmetry"),
            applies: "no fruit set, or `wing` zero",
            dial: FLOWERS,
        },
        /// Parts an ovary grows in: at two each makes a fruit of its own, joined
        /// at the stalk as a maple's keys. The fraction is the second one's size.
        #[cfg_attr(feature = "json", serde(default = "unit_expansion"))]
        pub carpels: f64 = "carpels" "parts" Bounds::closed(1.0, 2.0) => [Plan] {
            wire: 511,
            check: input(Site::Bloom, 50, "carpels"),
            applies: "no fruit set",
            dial: FLOWERS,
        },
        /// The degrees between an ovary's two parts: at zero they stand side by
        /// side, at 180 they point away from each other.
        #[cfg_attr(feature = "json", serde(default = "default_carpel_spread"))]
        pub carpel_spread: f64 = "carpelSpread" "degrees" Bounds::closed(0.0, 180.0) => [Plan] {
            wire: 512,
            check: input(Site::Bloom, 51, "carpel spread"),
            applies: "no fruit set, or `carpels` one",
            dial: FLOWERS,
        },
        /// How long a fruit takes to ripen once its flower fades, as a share of
        /// the time to the next year's flower: a cherry's 0.15, an apple's 0.4.
        #[cfg_attr(feature = "json", serde(default = "default_fruit_ripening"))]
        pub fruit_ripening: f64 = "fruitRipening" "share of the year" Bounds::closed(0.05, 0.95) => [Expand] {
            wire: 495,
            check: input(Site::Bloom, 41, "fruit ripening"),
            applies: "no fruit set",
            dial: crate::catalogue::FLOWERS,
        },
        /// How long a ripe fruit hangs, as a share of the same time. It begins
        /// to go halfway, and is gone when the next year's flower opens.
        #[cfg_attr(feature = "json", serde(default = "default_fruit_hang"))]
        pub fruit_hang: f64 = "fruitHang" "share of the year" Bounds::closed(0.04, 0.95) => [Expand] {
            wire: 496,
            check: input(Site::Bloom, 42, "fruit hang"),
            applies: "no fruit set",
            dial: crate::catalogue::FLOWERS,
        },
        /// Annual phase at whole ages, from midwinter through summer at 0.5.
        #[cfg_attr(feature = "json", serde(default = "default_display_phase"))]
        pub display_phase: f64 = "displayPhase" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 443,
            check: input(Site::Bloom, 31, "displayPhase"),
            dial: FLOWERS,
        },
        /// Annual phase when expanding leaves emerge from their buds.
        #[cfg_attr(feature = "json", serde(default = "default_budburst"))]
        pub budburst: f64 = "budburst" "share" Bounds::closed(0.12, 0.38) => [Grow] {
            wire: 444,
            check: input(Site::Bloom, 32, "budburst"),
            dial: FLOWERS,
        },
        /// Annual onset of chlorophyll breakdown.
        #[cfg_attr(feature = "json", serde(default = "default_senescence"))]
        pub senescence: f64 = "senescence" "share" Bounds::closed(0.5, 0.8) => [Grow] {
            wire: 445,
            check: input(Site::Bloom, 33, "senescence"),
            dial: FLOWERS,
        },
        /// Years from first autumn colour to complete leaf fall.
        #[cfg_attr(feature = "json", serde(default = "default_senescence_duration"))]
        pub senescence_duration: f64 = "senescenceDuration" "share" Bounds::closed(0.04, 0.2) => [Grow] {
            wire: 446,
            check: input(Site::Bloom, 34, "senescenceDuration"),
            dial: FLOWERS,
        },
        /// Propensity for exposed leaves to accumulate red autumn pigment.
        #[cfg_attr(feature = "json", serde(default = "default_anthocyanin"))]
        pub anthocyanin: f64 = "anthocyanin" "share" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 447,
            check: input(Site::Bloom, 35, "anthocyanin"),
            dial: FLOWERS,
        },
        /// Advance from the display phase around the annual cycle.
        #[cfg_attr(feature = "json", serde(default))]
        pub season_advance: f64 = "seasonAdvance" "years" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 412,
            check: input(Site::Bloom, 25, "season advance"),
            dial: crate::catalogue::FLOWERS,
        },
        /// Florets on one inflorescence. The fractional part is the last
        /// floret's size, so a walk across counts grows one in by degree.
        pub florets: f64 = "florets" "florets" Bounds::at_least(1.0) => [Expand] {
            wire: 176,
            check: input(Site::Bloom, 0, "bloom florets"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// Metres of the inflorescence's axis the florets stand along: zero
        /// is a cluster at the node, a few centimetres a raceme or catkin.
        /// A Mexican fan palm's grows to 3.6 m and a California fan palm's to 5 m.
        pub rachis: f64 = "rachis" "m" Bounds::closed(0.0, 5.0) => [Expand] {
            wire: 177,
            check: input(Site::Bloom, 1, "bloom rachis"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// How much of the axis is bare before its first stalk, as a share: a
        /// date palm's fruit hangs clear of the crown at the end of it.
        #[cfg_attr(feature = "json", serde(default))]
        pub peduncle: f64 = "peduncle" "share of the axis" Bounds::closed(0.0, 0.95) => [Expand] {
            wire: 504,
            check: input(Site::Bloom, 43, "bloom peduncle"),
            applies: "no flowering, or `rachis` zero",
            dial: FLOWERS,
        },
        /// How old a frond is when the cluster in its axil may flower, as a
        /// share of a frond's life; it opens in the next flowering window. The
        /// share may pass 1: below it the clusters stand among the living
        /// fronds, above it below them, as a royal palm's do.
        #[cfg_attr(feature = "json", serde(default = "default_axil_delay"))]
        pub axil_delay: f64 = "axilDelay" "share of a frond's life" Bounds::closed(0.0, 3.0) => [Expand] {
            wire: 505,
            check: input(Site::Bloom, 44, "bloom axil delay"),
            applies: "no flowering, or `axillaryShare` or `rosetteFronds` zero",
            dial: FLOWERS,
        },
        /// How the axis turns from the bud's side as it grows: 1 hangs
        /// straight down, -1 stands up as a candle, 0 holds the side.
        pub droop: f64 = "droop" "share" Bounds::closed(-1.0, 1.0) => [Expand] {
            wire: 178,
            check: input(Site::Bloom, 2, "bloom droop"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// Metres of stalk between the axis and each floret: a Mexican fan
        /// palm's longest side stalk is 1.8 m.
        pub pedicel: f64 = "pedicel" "m" Bounds::closed(0.0, 2.0) => [Expand] {
            wire: 179,
            check: input(Site::Bloom, 3, "bloom pedicel"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// A stalk's thickness in metres. Under the flower it widens to three
        /// times this, the cup its petals stand on.
        #[cfg_attr(feature = "json", serde(default = "default_pedicel_width"))]
        pub pedicel_width: f64 = "pedicelWidth" "m" Bounds::closed(1e-5, 0.02) => [Expand] {
            wire: 453,
            check: input(Site::Bloom, 37, "bloom pedicel width"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// How much shorter than `pedicel` the shortest stalk of a cluster
        /// may grow, as a share: each takes its own length between the two.
        #[cfg_attr(feature = "json", serde(default))]
        pub pedicel_variation: f64 = "pedicelVariation" "share" Bounds::closed(0.0, 0.9) => [Expand] {
            wire: 454,
            check: input(Site::Bloom, 38, "bloom pedicel variation"),
            applies: "no flowering, or `pedicel` zero",
            dial: FLOWERS,
        },
        /// The degrees a floret's stalk leaves the axis: small packs a
        /// spike, ninety spreads a raceme, more fans a cluster back.
        pub spread: f64 = "spread" "degrees" Bounds::closed(0.0, 180.0) => [Expand] {
            wire: 180,
            check: input(Site::Bloom, 4, "bloom spread"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// How far each stalk of a cluster takes an angle of its own. At zero
        /// all leave at `spread`, as the spokes of a wheel. At one they fill
        /// the cone inside it, the first to open outermost, and lean apart
        /// until their petals stand clear of one another.
        #[cfg_attr(feature = "json", serde(default))]
        pub spread_variation: f64 = "spreadVariation" "share" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 455,
            check: input(Site::Bloom, 39, "bloom spread variation"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// How readily a side stalk of a flower cluster forks into smaller
        /// stalks before it flowers: a bud of little vigour grows from its
        /// stronger neighbour's stalk instead of from the axis, as in rowan,
        /// elder and mango. The cluster keeps its number of flowers; those
        /// on one stalk draw together.
        #[cfg_attr(feature = "json", serde(default))]
        pub stalk_branching: f64 = "stalkBranching" "share" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 465,
            check: input(Site::Bloom, 40, "bloom stalk branching"),
            applies: "no flowering, or `pedicel` or `spread` zero",
            dial: FLOWERS,
        },
        /// How much smaller the floret at the axis's tip is than the one at
        /// its base, as a share.
        pub taper: f64 = "taper" "share" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 181,
            check: input(Site::Bloom, 5, "bloom taper"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// Petals on a floret, turned evenly about it by the count. The
        /// fractional part is the last petal's size (host decision 4), so a
        /// walk across counts changes a flower by degree.
        pub petals: f64 = "petals" "petals" Bounds::closed(1.0, 12.0) => [Plan] {
            wire: 182,
            check: input(Site::Bloom, 6, "bloom petals"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// The degrees a petal opens from the floret's axis: a bud near
        /// zero, an open blossom near ninety.
        pub open: f64 = "open" "degrees" Bounds::closed(0.0, 180.0) => [Plan] {
            wire: 183,
            check: input(Site::Bloom, 7, "bloom open"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// A petal's length in metres.
        pub petal_length: f64 = "petalLength" "m" Bounds::closed(1e-4, 1.0) => [Plan] {
            wire: 184,
            check: input(Site::Bloom, 8, "bloom petal length"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// A petal's greatest width in metres.
        pub petal_width: f64 = "petalWidth" "m" Bounds::closed(1e-4, 1.0) => [Plan] {
            wire: 185,
            check: input(Site::Bloom, 9, "bloom petal width"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// Where a petal is widest, as a share from its base to its tip.
        pub petal_widest: f64 = "petalWidest" "share of the petal"
            Bounds::closed(0.05, 0.95) => [Plan] {
            wire: 186,
            check: input(Site::Bloom, 10, "bloom petal widest point"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// How far a petal's margins lift out of its plane, as a share of
        /// its half-width: a cupped blossom.
        pub petal_cup: f64 = "petalCup" "share of the half-width"
            Bounds::closed(-2.0, 2.0) => [Plan] {
            wire: 187,
            check: input(Site::Bloom, 11, "bloom petal cup"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// How far a petal bends along its length, as a share of its length
        /// at the tip: positive turns the tip out, away from the floret's
        /// axis, so a narrow-opened floret flares into a horn's mouth.
        pub petal_curl: f64 = "petalCurl" "share of the length"
            Bounds::closed(-2.0, 2.0) => [Plan] {
            wire: 246,
            check: input(Site::Bloom, 16, "bloom petal curl"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// Depth of the central cleft between two rounded petal shoulders.
        /// At zero the petal ends in its original point.
        #[cfg_attr(feature = "json", serde(default))]
        pub petal_notch: f64 = "petalNotch" "share of the petal length"
            Bounds::closed(0.0, 0.5) => [Plan] {
            wire: 383,
            check: input(Site::Bloom, 20, "bloom petal notch"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// Share of petal length whose margins grow together into a tube.
        #[cfg_attr(feature = "json", serde(default))]
        pub corolla_fusion: f64 = "corollaFusion" "share" Bounds::closed(0.0, 1.0) => [Plan] {
            wire: 424,
            check: input(Site::Bloom, 26, "bloom corolla fusion"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// How strongly upper lobes stand upright and lower lobes spread.
        #[cfg_attr(feature = "json", serde(default))]
        pub bilateral_symmetry: f64 = "bilateralSymmetry" "share" Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 425,
            check: input(Site::Bloom, 27, "bloom bilateral symmetry"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// Relative growth of the lower lip, weighted by bilateral symmetry.
        #[cfg_attr(feature = "json", serde(default))]
        pub lower_lip_scale: f64 = "lowerLipScale" "share" Bounds::closed(-0.5, 1.5) => [Plan] {
            wire: 426,
            check: input(Site::Bloom, 28, "bloom lower lip scale"),
            applies: "no flowering, or bilateral symmetry zero",
            dial: FLOWERS,
        },
        /// Stamens in a floret, a ring of filaments standing up inside its
        /// petals. The fractional part is the last stamen's size, so a walk
        /// across counts grows one in by degree; zero is none.
        pub stamens: f64 = "stamens" "stamens" Bounds::closed(0.0, 64.0) => [Plan] {
            wire: 252,
            check: input(Site::Bloom, 17, "bloom stamens"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// A stamen's length in metres, from the floret's centre.
        pub stamen_length: f64 = "stamenLength" "m" Bounds::closed(1e-4, 0.1) => [Plan] {
            wire: 253,
            check: input(Site::Bloom, 18, "bloom stamen length"),
            applies: "no flowering, or `stamens` zero",
            dial: FLOWERS,
        },
        /// A stamen's width in metres.
        pub stamen_width: f64 = "stamenWidth" "m" Bounds::closed(1e-5, 0.05) => [Plan] {
            wire: 254,
            check: input(Site::Bloom, 19, "bloom stamen width"),
            applies: "no flowering, or `stamens` zero",
            dial: FLOWERS,
        },
        /// The share of a flower's stamens that have grown into petals, as in the
        /// double flowers of gardens. They leave the stamens' ring and stand in
        /// rings of their own inside the first petals, each smaller and more
        /// upright than the one round it.
        #[cfg_attr(feature = "json", serde(default))]
        pub petalody: f64 = "petalody" "share of the stamens" Bounds::closed(0.0, 1.0) => [Plan] {
            wire: 514,
            check: input(Site::Bloom, 53, "bloom petalody"),
            applies: "no flowering, or `stamens` zero",
            dial: FLOWERS,
        },
        /// Share of its fruit's length a flower's inner petals stand along, in one
        /// spiral up its axis. At nought they all stand in one place. A cone's
        /// fruit is its thin core. Its radius is `petalLength` times
        /// `ovaryExpansion`: more than about half of `stamenLength`, and the
        /// core hides the scales.
        #[cfg_attr(feature = "json", serde(default))]
        pub axis_growth: f64 = "axisGrowth" "share of the fruit's length"
            Bounds::closed(0.0, 1.0) => [Plan] {
            wire: 522,
            check: input(Site::Bloom, 54, "bloom axis growth"),
            applies: "no fruit set, or `stamens` or `petalody` zero",
            dial: FLOWERS,
        },
        /// How long a flower's inner petals stay: up to one, for that share of the
        /// fruit's time, growing with it as a cone's scales do. They are then as
        /// large as `stamenLength` and `stamenWidth` say. Past one, the fruit
        /// itself stays that many years: it stands on the limbs' ends, for twigs
        /// are shed, on all of them from two years on.
        #[cfg_attr(feature = "json", serde(default))]
        pub persistence: f64 = "persistence" "years" Bounds::closed(0.0, 30.0) => [Plan, Grow, Expand] {
            wire: 523,
            check: input(Site::Bloom, 55, "bloom persistence"),
            applies: "no fruit set",
            dial: FLOWERS,
        },
        /// How far a floret's size varies from one to the next, as a share.
        pub scatter: f64 = "scatter" "share" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 188,
            check: input(Site::Bloom, 12, "bloom scatter"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// Where in the year the flowering window opens, as a share of the
        /// year from its start.
        pub opens: f64 = "opens" "share of the year" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 189,
            check: input(Site::Bloom, 13, "bloom opens"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// How long the window lasts, as a share of the year. A floret
        /// grows in and shrinks out inside it; zero flowers never.
        pub lasts: f64 = "lasts" "share of the year" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 190,
            check: input(Site::Bloom, 14, "bloom lasts"),
            applies: "no flowering",
            dial: FLOWERS,
        },
        /// The share of the window the florets' openings are spread over:
        /// zero opens every floret at once.
        pub stagger: f64 = "stagger" "share of the window" Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 191,
            check: input(Site::Bloom, 15, "bloom stagger"),
            applies: "no flowering",
            dial: FLOWERS,
        },
    }
}

#[cfg(feature = "json")]
fn unit_expansion() -> f64 {
    1.0
}

fn default_pedicel_width() -> f64 {
    0.0004
}
fn default_wing_spread() -> f64 {
    0.4
}
fn default_carpel_spread() -> f64 {
    90.0
}
fn default_axil_delay() -> f64 {
    0.4
}
fn default_fruit_ripening() -> f64 {
    0.5
}
fn default_fruit_hang() -> f64 {
    0.3
}
fn default_display_phase() -> f64 {
    0.5
}
fn default_budburst() -> f64 {
    0.26
}
fn default_senescence() -> f64 {
    0.63
}
fn default_senescence_duration() -> f64 {
    0.2
}
fn default_anthocyanin() -> f64 {
    0.0
}

impl BloomParams {
    pub fn phase(&self, at: f64) -> f64 {
        (at.fract() + self.display_phase + self.season_advance).rem_euclid(1.)
    }

    /// For how many years a fruit stays: none where the tree sets none.
    pub(crate) fn stay(&self) -> f64 {
        self.persistence * f64::from(u8::from(self.fruits()))
    }

    /// Whether its flowers set fruit that is drawn.
    pub(crate) fn fruits(&self) -> bool {
        self.fruit_set > 0. && self.ovary_expansion > 0. && self.lasts > 0.
    }

    /// Whether any stalk of a cluster may bear another.
    pub fn forks(&self) -> bool {
        self.stalk_branching > 0. && self.pedicel > 0. && self.spread > 0.
    }

    /// The axis's length as a renderer reads it. A cluster whose stalks fork
    /// is thinned and swayed as one about its seat, as one on an axis is, so
    /// without an axis it has one of a thousandth of a millimetre.
    pub fn axis(&self) -> f64 {
        match self.forks() {
            true => self.rachis.max(1e-6),
            false => self.rachis,
        }
    }
}

impl Default for BloomParams {
    /// A small five-petalled blossom on a short stalk in spring: dormant
    /// until a bud flowers.
    fn default() -> Self {
        Self {
            flowering: 0.,
            axillary_share: 0.,
            old_wood_flowering: 0.0,
            lateral_flowering: 0.0,
            fruit_set: 0.0,
            ovary_expansion: 1.0,
            axial_expansion: 1.0,
            ovary_elongation: 0.0,
            ovary_flattening: 0.0,
            wing: 0.0,
            wing_at: 0.0,
            wing_spread: default_wing_spread(),
            wing_asymmetry: 0.0,
            carpels: 1.0,
            carpel_spread: default_carpel_spread(),
            fruit_ripening: default_fruit_ripening(),
            fruit_hang: default_fruit_hang(),
            display_phase: default_display_phase(),
            budburst: default_budburst(),
            senescence: default_senescence(),
            senescence_duration: default_senescence_duration(),
            anthocyanin: default_anthocyanin(),
            season_advance: 0.0,
            florets: 1.0,
            rachis: 0.0,
            peduncle: 0.0,
            axil_delay: default_axil_delay(),
            droop: 0.0,
            pedicel: 0.01,
            pedicel_width: default_pedicel_width(),
            pedicel_variation: 0.0,
            spread: 60.0,
            spread_variation: 0.0,
            stalk_branching: 0.0,
            taper: 0.0,
            petals: 5.0,
            open: 70.0,
            petal_length: 0.012,
            petal_width: 0.009,
            petal_widest: 0.6,
            petal_cup: 0.2,
            petal_curl: 0.0,
            petal_notch: 0.0,
            corolla_fusion: 0.0,
            bilateral_symmetry: 0.0,
            lower_lip_scale: 0.0,
            stamens: 0.0,
            stamen_length: 0.008,
            stamen_width: 0.0004,
            petalody: 0.0,
            axis_growth: 0.0,
            persistence: 0.0,
            scatter: 0.1,
            opens: 0.45,
            lasts: 0.1,
            stagger: 0.5,
        }
    }
}

#[cfg(test)]
#[test]
fn petal_notch_refuses_out_of_range_depths_by_name() {
    for petal_notch in [-0.001, 0.501, f64::NAN] {
        let p = BloomParams {
            petal_notch,
            ..BloomParams::default()
        };
        assert!(matches!(
            crate::catalogue::check(BloomParams::CHECKS, &p, Site::Bloom),
            Err(crate::Error::InvalidInput("bloom petal notch"))
        ));
    }
}

/// The share of flowering over which a bloom grows in past its draw. The
/// draws stand on [0, 1 - WINDOW), so every bloom is whole at a share of 1
/// and none grows in faster than any other.
const WINDOW: f64 = 0.1;
/// How grown a bloom of `share` is for its draw `u`: none until the share
/// passes the draw, whole a window past it.
pub(super) fn presence(share: f64, u: f64) -> f64 {
    within(WINDOW, share, u)
}

/// How grown the cluster of a side bud is. Most side buds stay shut, so the
/// window narrows with the share: a bud that opens does so at full size.
pub(super) fn bud_presence(share: f64, u: f64) -> f64 {
    if share <= 0. {
        return 0.;
    }
    within(WINDOW * share, share, u)
}

fn within(window: f64, share: f64, u: f64) -> f64 {
    ((share - u * (1.0 - window)) / window).clamp(0.0, 1.0)
}

/// How grown the cluster keyed `key` is on a limb's end, where fruit stays for
/// `stay` years: none do up to a year, and all from two on.
pub(crate) fn limb_share(stay: f64, key: u64) -> f64 {
    bud_presence((stay - 1.).clamp(0., 1.), stays(key))
}

/// The same for one on a twig, which is shed before its second year.
#[cfg(feature = "geometry")]
pub(super) fn twig_share(stay: f64, key: u64) -> f64 {
    bud_presence((2. - stay).clamp(0., 1.), stays(key))
}

fn stays(key: u64) -> f64 {
    use crate::support::{contract, lineage_keys::STAYS};
    contract::draw(contract::child(key, STAYS)) as f64 / (1u64 << 53) as f64
}

/// Reject unrecruited side buds before reserving their floret stores.
pub(crate) fn recruited(key: u64, share: f64) -> bool {
    use crate::support::{
        contract::{child, draw},
        lineage_keys::BLOOM,
    };
    let sample = draw(child(key, BLOOM)) as f64 / (1u64 << 53) as f64;
    bud_presence(share, sample) > 0.
}

#[cfg(test)]
#[test]
fn a_side_bud_opens_whole_or_not_at_all() {
    let grown = |share: f64| (0..1000).map(move |u| bud_presence(share, f64::from(u) / 1000.));
    for share in [0.05, 0.15, 0.6] {
        let open = grown(share).filter(|g| *g > 0.).count() as f64;
        let partly = grown(share).filter(|g| *g > 0. && *g < 1.).count() as f64;
        assert!(
            (open / 1000. - share).abs() < 0.07 * share,
            "{open} at {share}"
        );
        assert!(partly < 0.12 * open, "{partly} of {open} at {share}");
    }
    assert!(grown(0.).all(|g| g == 0.) && grown(1.).all(|g| g > 0.));
}
