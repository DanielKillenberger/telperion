//! The parameter catalogue: every wire row declared once, beside the domain
//! that reads it. One `rows!` declaration emits the family field and the row's
//! entry: its path, type, unit, bounds, meaning (the field's doc comment), the
//! stages that read it, where validation reaches it and how the removed
//! growth path read it, where it lies dormant, how a walk between two families
//! moves it and how the tuning loop may step it. The wire, scalar validation,
//! ordinary blending, the dial table, `docs/parameters.md` and the browser's
//! parameter metadata are generated from these entries.
//!
//! Dependencies between rows are written as prose on the entry (`applies`,
//! `note`), never executed: derived values stay in the functions that compute
//! them at the lifetime their inputs exist.
mod browser;
mod check;
mod group;
mod mount;
mod reference;
mod scalar;
mod walk;

pub use browser::browser;
pub use check::check;
pub use group::Group;
pub use mount::{entries, entry, locate, Entry};
pub use reference::reference;
pub use scalar::{Kind, Scalar, Typed};
pub use walk::{degrees, linear, walk, weighted};

/// What opens a saved tree: `engine.open` in npm, `telperion_family_open` in C.
macro_rules! opens {
    () => {
        "; a saved tree opens with `open`"
    };
}
/// The end of `saved!`, which `open` leaves out of a refusal of its own.
pub const OPENS: &str = opens!();

/// Why a row that trees saved with 0.6.x still state is refused, and what opens such a
/// tree.
macro_rules! saved {
    ($why:literal) => {
        concat!($why, opens!())
    };
}

/// Rows the catalogue no longer holds, each refused with what replaced it: a
/// wire or value file that still names one is refused, never read silently.
const RETIRED: &[(&str, &str)] = &[
    (
        "/traits/form/crownClearFrac",
        saved!(
            "/traits/form/crownClearFrac is retired: a trunk is bare where its neighbours \
         took the light (/traits/form/neighbourCloseness)"
        ),
    ),
    (
        "/traits/form/crownClearStrength",
        saved!(
            "/traits/form/crownClearStrength is retired: a trunk is bare where its \
         neighbours took the light (/traits/form/neighbourCloseness)"
        ),
    ),
    (
        "/growth",
        "/growth is retired: the growth path its rows tuned was removed (fn-181), \
         to be rewritten",
    ),
    (
        "/fidelity",
        "/fidelity is retired: the per-species coarse rows it dialled were deleted \
         (fn-367), and every tree grows the full cycle",
    ),
    (
        "/shellDepth",
        "/shellDepth is retired: the leaf cull it tuned was removed (fn-212), \
         so the row was read by no stage",
    ),
    (
        "/skeleton/attractors",
        "/skeleton/attractors is retired: the legacy space-colonization scaffold was replaced \
         by the closed-loop grower (/traits/*)",
    ),
    (
        "/skeleton/samplingAttemptsPerAttractor",
        "/skeleton/samplingAttemptsPerAttractor is retired: the legacy space-colonization \
         scaffold was replaced by the closed-loop grower (/traits/*)",
    ),
    (
        "/skeleton/step",
        "/skeleton/step is retired: the legacy space-colonization scaffold was replaced \
         by the closed-loop grower (/traits/form/shootMaxM)",
    ),
    (
        "/skeleton/habit",
        "/skeleton/habit is retired: the legacy scaffold habit rows were replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/skeleton/envelope",
        "/skeleton/envelope is retired: crown shape now emerges from the closed-loop grower \
         (/traits/form/*)",
    ),
    (
        "/skeleton/growth",
        "/skeleton/growth is retired: legacy space-colonization overrides were replaced \
         by the closed-loop grower (/traits/*)",
    ),
    (
        "/skeleton/bias/gravitropism",
        "/skeleton/bias/gravitropism is retired: use /traits/form/tropism and \
         /traits/form/tropismHi",
    ),
    (
        "/skeleton/bias/lean",
        "/skeleton/bias/lean is retired: the legacy scaffold bias lean was replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/skeleton/twigs/twig/length",
        "/skeleton/twigs/twig/length is retired: shoot length now comes from \
         /traits/form/fineShootLenM and /traits/form/twigReachM",
    ),
    (
        "/skeleton/twigs/twig/bearingDiameter",
        "/skeleton/twigs/twig/bearingDiameter is retired: leaf-bearing shoots are determined \
         by the closed-loop grower and /canopy/shootRadius",
    ),
    (
        "/skeleton/twigs/lengthRatio",
        "/skeleton/twigs/lengthRatio is retired: the legacy twig layer was replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/skeleton/twigs/ratioPower",
        "/skeleton/twigs/ratioPower is retired: the legacy twig layer was replaced \
         by the closed-loop grower (/traits/wood/*)",
    ),
    (
        "/skeleton/twigs/internodeFactor",
        "/skeleton/twigs/internodeFactor is retired: the legacy twig layer was replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/skeleton/twigs/maxInternodes",
        "/skeleton/twigs/maxInternodes is retired: the legacy twig layer was replaced \
         by the closed-loop grower",
    ),
    (
        "/skeleton/twigs/laterals",
        "/skeleton/twigs/laterals is retired: the legacy twig layer was replaced \
         by the closed-loop grower (/traits/form/budStockPerM)",
    ),
    (
        "/skeleton/twigs/generations",
        "/skeleton/twigs/generations is retired: the legacy twig layer was replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/skeleton/twigs/limbRadius",
        "/skeleton/twigs/limbRadius is retired: the legacy twig layer was replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/skeleton/twigs/reach",
        "/skeleton/twigs/reach is retired: the legacy twig layer was replaced \
         by /traits/form/twigReachM",
    ),
    (
        "/skeleton/twigs/angle",
        "/skeleton/twigs/angle is retired: the legacy twig layer was replaced \
         by /traits/form/insertionRad",
    ),
    (
        "/skeleton/twigs/angleVariation",
        "/skeleton/twigs/angleVariation is retired: the legacy twig layer was replaced \
         by /traits/form/wanderRadPerM",
    ),
    (
        "/skeleton/twigs/vigourVariation",
        "/skeleton/twigs/vigourVariation is retired: the legacy twig layer was replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/skeleton/twigs/divergence",
        "/skeleton/twigs/divergence is retired: use /traits/form/phyllotaxisRad",
    ),
    (
        "/traits/form/limbLift",
        saved!(
            "/traits/form/limbLift is retired: a limb is lifted by the wood it adds; use \
         /traits/wood/reactionStrain"
        ),
    ),
    (
        "/canopy/divergence",
        "/canopy/divergence is retired: no grown tree read it; use \
         /traits/form/phyllotaxisRad, in radians",
    ),
    (
        "/skeleton/twigs/hang",
        "/skeleton/twigs/hang is retired: use /traits/form/twigDroopLo and \
         /traits/form/twigDroopHi",
    ),
    (
        "/skeleton/twigs/pendulousLength",
        "/skeleton/twigs/pendulousLength is retired: use /traits/form/twigReachM and \
         /traits/form/twigDroopHi",
    ),
    (
        "/skeleton/twigs/pendulousRadius",
        "/skeleton/twigs/pendulousRadius is retired: the legacy twig curtain was replaced \
         by /traits/form/twigDroopLo and /traits/form/twigDroopHi",
    ),
    (
        "/skeleton/twigs/curtainSeparation",
        "/skeleton/twigs/curtainSeparation is retired: the legacy twig curtain was replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/skeleton/twigs/sag",
        "/skeleton/twigs/sag is retired: wood sag is computed biomechanically from \
         /traits/wood/moeGpa and /traits/wood/rhoGreen",
    ),
    (
        "/skeleton/twigs/pendulousVariation",
        "/skeleton/twigs/pendulousVariation is retired: the legacy twig curtain was replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/skeleton/twigs/curtainDrop",
        "/skeleton/twigs/curtainDrop is retired: the legacy twig curtain was replaced \
         by /traits/form/twigDroopHi",
    ),
    (
        "/skeleton/twigs/curtainClearance",
        "/skeleton/twigs/curtainClearance is retired: the legacy twig curtain was replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/skeleton/twigs/maxDroop",
        "/skeleton/twigs/maxDroop is retired: use /traits/form/twigDroopHi",
    ),
    (
        "/skeleton/twigs/curtainStepClearance",
        "/skeleton/twigs/curtainStepClearance is retired: the legacy twig curtain was replaced \
         by the closed-loop grower (/traits/form/*)",
    ),
    (
        "/radii/forkExponent",
        "/radii/forkExponent is retired: wood thickening is solved by the closed-loop \
         cambial pipe model (/traits/wood/*)",
    ),
    (
        "/radii/lengthTaper",
        "/radii/lengthTaper is retired: wood taper is solved by the closed-loop \
         cambial pipe model (/traits/wood/*)",
    ),
    (
        "/radii/maxTaperExponent",
        "/radii/maxTaperExponent is retired: wood taper is solved by the closed-loop \
         cambial pipe model (/traits/wood/*)",
    ),
    (
        "/radii/lateralShare",
        "/radii/lateralShare is retired: wood allocation is solved by the closed-loop \
         cambial pipe model (/traits/wood/*)",
    ),
    (
        "/radii/forkBalance",
        "/radii/forkBalance is retired: wood allocation is solved by the closed-loop \
         cambial pipe model (/traits/wood/*)",
    ),
    (
        "/radii/girthHold",
        "/radii/girthHold is retired: wood girth is solved by the closed-loop \
         cambial pipe model (/traits/wood/*)",
    ),
    (
        "/radii/girthFall",
        "/radii/girthFall is retired: wood girth is solved by the closed-loop \
         cambial pipe model (/traits/wood/*)",
    ),
    (
        "/canopy/shortShootSpacing",
        "/canopy/shortShootSpacing is retired: a short shoot is an engine axis that bears its \
         leaves at its tip, /space/ages/N/clusterLeaves and clusterSpread (fn-223)",
    ),
    (
        "/canopy/shortShootRadius",
        "/canopy/shortShootRadius is retired: a short shoot is an engine axis that bears its \
         leaves at its tip, /space/ages/N/clusterLeaves and clusterSpread (fn-223)",
    ),
    (
        "/canopy/shortShootLength",
        "/canopy/shortShootLength is retired: a short shoot is an engine axis that bears its \
         leaves at its tip, /space/ages/N/clusterLeaves and clusterSpread (fn-223)",
    ),
    (
        "/canopy/shortShootLeaves",
        "/canopy/shortShootLeaves is retired: a short shoot is an engine axis that bears its \
         leaves at its tip, /space/ages/N/clusterLeaves and clusterSpread (fn-223)",
    ),
    (
        "/canopy/shortShootSpread",
        "/canopy/shortShootSpread is retired: a short shoot is an engine axis that bears its \
         leaves at its tip, /space/ages/N/clusterLeaves and clusterSpread (fn-223)",
    ),
    (
        "/surface/lobes",
        "/surface/lobes is retired: rigid periodic trunk lobes were replaced by continuous \
         organic /surface/cambialFluting (0..=1)",
    ),
    (
        "/surface/lobeDepth",
        "/surface/lobeDepth is retired: periodic trunk lobe depth was replaced by continuous \
         organic /surface/cambialFluting (0..=1)",
    ),
    (
        "/surface/twistRate",
        "/surface/twistRate is retired: use continuous helical /surface/spiralGrain (-1..=1)",
    ),
    (
        "/material/plateElongation",
        saved!(
            "/material/plateElongation is now /material/plateStretch, which shapes every bark: \
         keep its value where /material/exfoliation is above 0, and state 3.44 where it is 0"
        ),
    ),
    (
        "/material/exfoliation",
        saved!(
            "/material/exfoliation is now /material/barkShedding, which sheds bark that does \
         not curl too: state its value times /material/peelCurl, and 0 where that curl is below \
         0.08"
        ),
    ),
];

/// Why the row at `path` is refused if the catalogue retired it (exact path or
/// retired group prefix at a `/` boundary).
pub fn retired(path: &str) -> Option<&'static str> {
    RETIRED
        .iter()
        .find(|(retired, _)| *retired == path)
        .or_else(|| {
            RETIRED.iter().find(|(retired, _)| {
                path.strip_prefix(retired)
                    .is_some_and(|rest| rest.starts_with('/'))
            })
        })
        .map(|(_, why)| *why)
}

/// A stage of the one pipeline that reads a row on the direct build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Grow,
    Plan,
    Expand,
    Cull,
    Draw,
}

/// How the growth path read a row, beside the direct build. The path was
/// removed on 2026-10-02 (fn-181); the column stays as the record its rewrite
/// starts from (`docs/growth-path.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Growth {
    /// Read as the direct build reads it.
    Same,
    /// Only the growth path read it; the direct build validates it at most.
    Only,
    /// The growth path never read it.
    Ignored,
    /// Read differently on the growth path, as stated.
    Differs(&'static str),
}

/// The values a row admits. A count's bounds are whole numbers held as reals.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounds {
    pub low: f64,
    pub high: f64,
    /// The low end itself is refused.
    pub low_open: bool,
    /// Zero is admitted besides the range, as "none of it".
    pub zero: bool,
}
impl Bounds {
    pub const fn closed(low: f64, high: f64) -> Self {
        Self {
            low,
            high,
            low_open: false,
            zero: false,
        }
    }
    /// Every finite value.
    pub const FINITE: Self = Self::closed(f64::NEG_INFINITY, f64::INFINITY);
    pub const fn at_least(low: f64) -> Self {
        Self::closed(low, f64::INFINITY)
    }
    /// Above `low`, which is itself refused.
    pub const fn above(low: f64) -> Self {
        Self::at_least(low).open()
    }
    pub const fn open(self) -> Self {
        Self {
            low_open: true,
            ..self
        }
    }
    pub const fn or_zero(self) -> Self {
        Self { zero: true, ..self }
    }
    pub const fn admits(self, v: f64) -> bool {
        let low = if self.low_open {
            v > self.low
        } else {
            v >= self.low
        };
        v.is_finite() && ((self.zero && v == 0.0) || (low && v <= self.high))
    }
}

/// The error a row off its bounds is refused with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// `Error::InvalidValue`, naming the row and the value.
    Value(&'static str),
    /// `Error::InvalidInput`, naming the row or the group it shares.
    Input(&'static str),
}

/// The validation sites the generated scalar check serves, one per place a
/// family's rows are judged. `rank` orders a site's rows: the first refusal a
/// site answers with is the one it always answered with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    Age,
    Writhe,
    Bias,
    Radius,
    Twig,
    Surface,
    Material,
    Canopy,
    Clumping,
    Rosette,
    Leaf,
    LeafCounts,
    Bloom,
    Supernatural,
    Traits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Check {
    pub site: Site,
    pub rank: u8,
    pub refusal: Refusal,
}
pub const fn value(site: Site, rank: u8, name: &'static str) -> Option<Check> {
    Some(Check {
        site,
        rank,
        refusal: Refusal::Value(name),
    })
}
pub const fn input(site: Site, rank: u8, name: &'static str) -> Option<Check> {
    Some(Check {
        site,
        rank,
        refusal: Refusal::Input(name),
    })
}

/// How a walk between two families moves a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blend {
    Linear,
    /// Linear, clamped to the two ends.
    Weighted,
    /// Degrees along the shorter arc.
    Degrees,
    /// Linear on the logarithm, for a magnitude whose ends are both
    /// positive (fn-251 R1b); linear where either is not.
    Log,
    /// Rounded to the nearest whole number.
    Count,
    /// Rounded down.
    Down,
    /// Rounded up.
    Up,
    /// A large count, rounded to the nearest.
    Many,
    /// The first family's value, unwalked.
    Kept,
    /// Walked with the rows it is coupled to, by `blend::families`.
    Coupled,
}

/// How the tuning loop may step a row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Dial {
    /// Excluded for what the entry already says: a switch, an unset option,
    /// a growth-path row or a deprecated one.
    Derived,
    /// Excluded, for the reason given.
    Excluded(&'static str),
    Tuned(Tuning),
}

/// A dial's own profile: the question's id and wording, the window it steps
/// within and its two step sizes. The window is the row's bounds unless the
/// tuning loop was given a narrower one, and `basis` says where it came from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tuning {
    pub id: &'static str,
    pub ask: &'static str,
    pub window: Option<[f64; 2]>,
    pub small: f64,
    pub substantial: f64,
    pub basis: &'static str,
    /// Where the shipped presets sit: a stride hint and a prior, never a wall.
    pub span: Option<[f64; 2]>,
    /// Why a "capped" window keeps a side at the preset span.
    pub cap: &'static str,
    /// The value an unset optional row stands for, which the tuning loop
    /// steps from; none on a row that always carries its value.
    pub unset: Option<f64>,
}
/// Flowering is live on Telperion and Laurelin; no flower row is tuned
/// until a species' spec opens it (fn-216).
pub const FLOWERS: Dial = Dial::Excluded(
    "Live on Telperion and Laurelin; excluded from tuning until a species' spec opens its \
     flowers (fn-216).",
);

/// What a saw lays open is judged on a cut face, which tuning never draws.
pub const CUT: Dial = Dial::Excluded(
    "Shows only where a limb was cut; fitted beside photographs of real cuts, not by a \
     tuning still.",
);

/// A dial that steps across the row's own bounds.
pub const fn bounded(id: &'static str, ask: &'static str, steps: [f64; 2]) -> Dial {
    Dial::Tuned(Tuning {
        id,
        ask,
        window: None,
        small: steps[0],
        substantial: steps[1],
        basis: "validated bound",
        span: None,
        cap: "",
        unset: None,
    })
}
/// A dial that steps within a window of its own.
pub const fn tuned(
    id: &'static str,
    ask: &'static str,
    window: [f64; 2],
    steps: [f64; 2],
    basis: &'static str,
) -> Dial {
    Dial::Tuned(Tuning {
        id,
        ask,
        window: Some(window),
        small: steps[0],
        substantial: steps[1],
        basis,
        span: None,
        cap: "",
        unset: None,
    })
}
impl Dial {
    /// The span the shipped presets occupy on this dial.
    pub const fn span(self, span: [f64; 2]) -> Self {
        match self {
            Self::Tuned(t) => Self::Tuned(Tuning {
                span: Some(span),
                ..t
            }),
            other => other,
        }
    }
    /// Why the window keeps a side at the preset span.
    pub const fn cap(self, cap: &'static str) -> Self {
        match self {
            Self::Tuned(t) => Self::Tuned(Tuning { cap, ..t }),
            other => other,
        }
    }
    /// The value an unset optional row stands for.
    pub const fn unset(self, value: f64) -> Self {
        match self {
            Self::Tuned(t) => Self::Tuned(Tuning {
                unset: Some(value),
                ..t
            }),
            other => other,
        }
    }
}

/// Everything a row's declaration states.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Info {
    /// The field's doc comment.
    pub meaning: &'static str,
    pub unit: &'static str,
    pub bounds: Bounds,
    /// Stages that read the row on the direct build; none for a row no
    /// stage reads: the scaffold's rows the engine replaced (fn-198), the
    /// removed growth path's own and the deprecated ones. The browser
    /// table derives a control's reach from it (fn-284).
    pub reads: &'static [Stage],
    /// The row's rank on the wire before the catalogue (`fields!` order).
    pub wire: u16,
    pub growth: Growth,
    /// Where the generated scalar check refuses it; `None` where the row is
    /// judged by a named relational check or not at all (see `note`).
    pub check: Option<Check>,
    /// Where the row lies dormant, empty where it always acts.
    pub applies: &'static str,
    /// Couplings, relational checks and conflicting bounds.
    pub note: &'static str,
    pub blend: Blend,
    pub dial: Dial,
    /// Read by no production stage; parsed, overlaid and written as before.
    pub deprecated: bool,
    /// The control's label where the key, spaced, would mislead; empty
    /// where it reads plainly.
    pub label: &'static str,
}
impl Info {
    /// The optional fields' defaults; `rows!` always states the rest.
    pub const OPTIONAL: Self = Self {
        meaning: "",
        unit: "",
        bounds: Bounds::FINITE,
        reads: &[],
        wire: u16::MAX,
        growth: Growth::Same,
        check: None,
        applies: "",
        note: "",
        blend: Blend::Linear,
        dial: Dial::Derived,
        deprecated: false,
        label: "",
    };
}

/// One row of a group `S` as the wire and a walk read it: its path and its
/// value inside `S`. What the scalar check reads is `S::CHECKS`, and what the
/// row documents `S::INFO`, both at the same index and kept apart, so a build
/// that only validates carries no path and one that never renders a row
/// carries none of its prose.
pub struct Row<S: 'static> {
    pub path: &'static str,
    pub kind: Kind,
    /// The row's rank on the wire before the catalogue: decoding refuses the
    /// first malformed value in this order.
    pub wire: u16,
    pub get: fn(&S) -> &dyn Scalar,
    pub set: fn(&mut S) -> &mut dyn Scalar,
    pub blend: Blend,
}

/// One row of a group `S` as the scalar check reads it.
pub struct Checked<S: 'static> {
    pub get: fn(&S) -> &dyn Scalar,
    pub bounds: Bounds,
    pub check: Option<Check>,
}

/// Where `rows!` keeps each field's doc comment as a string, one inherent
/// const per field, apart from the group's own methods.
#[doc(hidden)]
pub struct Meanings<S>(std::marker::PhantomData<S>);

/// Where `rows!` keeps each row's getter, shared by `ROWS` and `CHECKS`.
#[doc(hidden)]
pub struct Getters<S>(std::marker::PhantomData<S>);

/// Where `rows!` keeps each row's setter, shared by `ROWS` and `SETTERS`.
#[doc(hidden)]
pub struct Setters<S>(std::marker::PhantomData<S>);

/// Declares a parameter group: the struct, with each field's doc comment and
/// serde attribute as written, and one catalogue row per field that names its
/// wire key. A row states its key, unit, bounds and the stages that read it;
/// the rest of `Info` follows in braces where it differs from the default. A
/// row with no doc comment, and a growth-path-only or deprecated row that
/// names a stage, does not compile.
/// `ROWS` carries what the wire reads, `CHECKS` what the scalar check reads
/// and `INFO` everything declared.
macro_rules! rows {
    (
        $(#[$meta:meta])*
        pub struct $name:ident in $prefix:literal {
            $(
                $(#[doc = $doc:literal])*
                $(#[cfg_attr(feature = "json", serde($($serde:tt)*))])?
                pub $field:ident: $ty:ty
                $(= $key:literal $unit:literal $bounds:expr => [$($stage:ident),*]
                    $({ $($k:ident: $v:expr),* $(,)? })?)?
            ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        pub struct $name {
            $(
                $(#[doc = $doc])*
                $(#[cfg_attr(feature = "json", serde($($serde)*))])?
                pub $field: $ty,
            )*
        }
        #[allow(non_upper_case_globals)]
        impl $crate::catalogue::Meanings<$name> {
            $(pub const $field: &'static str = concat!($($doc, "\n",)* "");)*
        }
        #[allow(non_upper_case_globals)]
        impl $crate::catalogue::Getters<$name> {
            $($(
                #[doc = $key]
                pub const $field: fn(&$name) -> &dyn $crate::catalogue::Scalar = {
                    fn get(s: &$name) -> &dyn $crate::catalogue::Scalar {
                        &s.$field
                    }
                    get
                };
            )?)*
        }
        #[allow(non_upper_case_globals)]
        impl $crate::catalogue::Setters<$name> {
            $($(
                #[doc = $key]
                pub const $field: fn(&mut $name) -> &mut dyn $crate::catalogue::Scalar = {
                    fn set(s: &mut $name) -> &mut dyn $crate::catalogue::Scalar {
                        &mut s.$field
                    }
                    set
                };
            )?)*
        }
        impl $name {
            /// This group's catalogue rows, in declaration order.
            pub const ROWS: &'static [$crate::catalogue::Row<Self>] = &[$($(
                {
                    const DECLARED: $crate::catalogue::Info = $crate::catalogue::Info {
                        bounds: $bounds,
                        $($($k: $v,)*)?
                        ..$crate::catalogue::Info::OPTIONAL
                    };
                    $crate::catalogue::Row {
                        path: concat!($prefix, "/", $key),
                        kind: <$ty as $crate::catalogue::Typed>::KIND,
                        wire: DECLARED.wire,
                        get: $crate::catalogue::Getters::<$name>::$field,
                        set: $crate::catalogue::Setters::<$name>::$field,
                        blend: DECLARED.blend,
                    }
                },
            )?)*];
            /// Each row's setter alone, at its index in `ROWS`: a preset sets
            /// its rows through these, so a build that never reads a path
            /// carries none.
            pub const SETTERS: &'static [fn(&mut Self) -> &mut dyn $crate::catalogue::Scalar] =
                &[$($(
                    {
                        #[doc = $key]
                        const SET: fn(&mut $name) -> &mut dyn $crate::catalogue::Scalar =
                            $crate::catalogue::Setters::<$name>::$field;
                        SET
                    },
                )?)*];
            /// What the scalar check reads of each row, at its index in `ROWS`.
            pub const CHECKS: &'static [$crate::catalogue::Checked<Self>] = &[$($(
                {
                    const DECLARED: $crate::catalogue::Info = $crate::catalogue::Info {
                        bounds: $bounds,
                        $($($k: $v,)*)?
                        ..$crate::catalogue::Info::OPTIONAL
                    };
                    $crate::catalogue::Checked {
                        get: $crate::catalogue::Getters::<$name>::$field,
                        bounds: DECLARED.bounds,
                        check: DECLARED.check,
                    }
                },
            )?)*];
            /// Everything each row declares, at its index in `ROWS`.
            pub const INFO: &'static [$crate::catalogue::Info] = &[$($(
                {
                    const DECLARED: $crate::catalogue::Info = $crate::catalogue::Info {
                        meaning: $crate::catalogue::Meanings::<$name>::$field,
                        unit: $unit,
                        bounds: $bounds,
                        reads: &[$($crate::catalogue::Stage::$stage),*],
                        $($($k: $v,)*)?
                        ..$crate::catalogue::Info::OPTIONAL
                    };
                    assert!(!DECLARED.meaning.is_empty(), concat!($key, " has no meaning"));
                    assert!(
                        DECLARED.reads.is_empty()
                            || !(DECLARED.deprecated
                                || matches!(DECLARED.growth, $crate::catalogue::Growth::Only)),
                        concat!($key, " is read by no stage, yet names one")
                    );
                    DECLARED
                },
            )?)*];
        }
    };
}
pub(crate) use rows;

#[cfg(test)]
mod tests;
