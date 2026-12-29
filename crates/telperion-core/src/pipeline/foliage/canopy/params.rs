//! The canopy's value table: every row declared once, with its catalogue entry.
use crate::catalogue::{bounded, input, tuned, value, Blend, Bounds, Dial, Growth, Site};

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
    pub struct CanopyParams in "/canopy" {
        /// Wood at or below this fraction of the root radius bears foliage of its
        /// own, beside whatever the twig layer marks. Zero leaves the twigs alone
        /// with it; without a twig layer it is what selects the terminal shoots.
        pub shoot_radius: f64 = "shootRadius" "share of root radius"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 22,
            check: input(Site::Canopy, 0, "shoot radius"),
            applies: "every grown tree: only leaves set along bare wood read it",
            growth: Growth::Differs("measured against the root node, and capped by \
                `twig.bearingDiameter`"),
            note: "Above zero the leaf box uses the trunk radius.",
            dial: bounded("canopy_shoot_radius", "the share of the root radius at or below which \
                wood bears foliage of its own; at zero no wood beyond the twig layer bears \
                foliage of its own, and any rise starts clothing it",
                [0.005, 0.01]).span([0.0, 0.0375]),
        },
        /// Metres between leaves along a shoot, as a share of the tree's
        /// height. Raising it spreads the leaves further apart, so the crown
        /// carries fewer of them.
        pub spacing: f64 = "spacing" "share of height" Bounds::closed(0.001, 1e6) => [] {
            wire: 23,
            check: input(Site::Canopy, 1, "foliage spacing"),
            applies: "only a placement with no twig table reads it, which no production caller \
                passes",
            deprecated: true,
        },
        /// How many extra leaves are gathered at the end of a shoot that has
        /// no twig layer. Raising it packs a denser tuft at the tip.
        pub clump: u32 = "clump" "leaves" Bounds::closed(0.0, 64.0) => [] {
            wire: 25,
            check: input(Site::Canopy, 14, "foliage clump"),
            applies: "only a placement with no twig table reads it, which no production caller \
                passes",
            blend: Blend::Count,
            deprecated: true,
        },
        /// How far back from the tip that tuft is scattered, as a share of the
        /// shoot's length. Raising it spreads the tuft further down the shoot.
        pub clump_span: f64 = "clumpSpan" "share of the shoot"
            Bounds::closed(0.0, 1.0) => [] {
            wire: 26,
            check: input(Site::Canopy, 3, "clump span"),
            applies: "only a placement with no twig table reads it, which no production caller \
                passes",
            deprecated: true,
        },
        /// How far a leaf turns away from the trunk. Raising it points the
        /// leaves outward, away from the tree's axis.
        pub outward: f64 = "outward" "-" Bounds::closed(-1.0, 1.0) => [Expand] {
            wire: 27,
            check: input(Site::Canopy, 4, "outward"),
            applies: "`cauline` zero, or every shoot ends in fronds, or needles fully splayed, \
                neither flattened nor pressed to their shoot (`leafSplay` one), or broad leaves \
                combed flat (`sprayFlatten` one and `oppositeLeaves` zero)",
            note: "Rosette fronds ignore it.",
            dial: bounded("leaf_outward", "how far a leaf turns away from the trunk", [0.25, 0.5]),
        },
        /// How far a leaf turns toward the sky, against a radial of length 1. Raising
        /// it tips the leaves up; at -1 a level leaf points half down, at -4 it hangs.
        pub upward: f64 = "upward" "-" Bounds::closed(-4.0, 1.0) => [Expand] {
            wire: 28,
            check: input(Site::Canopy, 5, "upward"),
            applies: "`cauline` zero, or every shoot ends in fronds, or needles fully splayed, \
                neither flattened nor pressed to their shoot (`leafSplay` one), or broad leaves \
                combed flat (`sprayFlatten` one and `oppositeLeaves` zero)",
            note: "Rosette fronds ignore it.",
            dial: bounded("leaf_upward", "how far a leaf turns toward the sky", [0.25, 0.5]),
        },
        /// Lean along the shoot, as a fraction of the radial off the wood.
        pub forward_lean: f64 = "forwardLean" "share of the radial"
            Bounds::closed(-1.0, 1.0) => [Expand] {
            wire: 29,
            check: input(Site::Canopy, 6, "forward lean"),
            applies: "`cauline` zero, or every shoot ends in fronds, or needles fully splayed, \
                neither flattened nor pressed to their shoot (`leafSplay` one), or broad leaves \
                combed flat (`sprayFlatten` one and `oppositeLeaves` zero)",
            dial: bounded("leaf_forward_lean", "how far a leaf leans along its shoot", [0.25, 0.5]),
        },
        /// Further lean along the shoot on radials that face upward.
        pub lean_rise: f64 = "leanRise" "share of the radial"
            Bounds::closed(-2.0, 2.0) => [Expand] {
            wire: 30,
            check: input(Site::Canopy, 7, "lean rise"),
            applies: "`cauline` zero, or every shoot ends in fronds, or needles fully splayed, \
                neither flattened nor pressed to their shoot (`leafSplay` one), or free needles combed flat \
                (`sprayFlatten` one, `oppositeLeaves` and `scaleAppress` zero), or broad leaves combed flat \
                (`sprayFlatten` one and `oppositeLeaves` zero)",
            dial: bounded("leaf_lean_rise", "further lean along the shoot for leaves whose \
                radial faces up", [0.5, 1.0]),
        },
        /// The station sits on the shoot axis at 0 and on the wood's own contact
        /// surface at 1; the surface is built whenever it is positive.
        pub surface_contact: f64 = "surfaceContact" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 31,
            check: input(Site::Canopy, 8, "surface contact"),
            note: "Above zero leaves sit on the wood's rings, swept once for the wood and the \
                leaves or by the leaves alone.",
            dial: bounded("leaf_surface_contact", "how far out a leaf is seated, from the shoot \
                axis at nought to the wood's own skin at one", [0.15, 0.3]),
        },
        /// The degrees a leaf may be turned at random from where it was
        /// placed. Raising it leaves the crown less combed.
        pub scatter: f64 = "scatter" "degrees" Bounds::closed(0.0, 90.0) => [Plan, Expand] {
            wire: 32,
            check: input(Site::Canopy, 9, "scatter"),
            applies: "round needles (`sectionRoundness` one) and no fronds",
            note: "Above zero a leaf draws four numbers instead of one, which moves every later \
                leaf on the stream.",
            blend: Blend::Degrees,
            dial: tuned("leaf_scatter", "the degrees a leaf may be turned at random from where \
                it was placed", [0.0, 90.0], [15.0, 30.0], "validated bound").span([0.0, 90.0]),
        },
        /// The size every leaf is drawn at, as a multiple of the element's own
        /// dimensions. Raising it enlarges every leaf.
        pub size: f64 = "size" "multiple of the element"
            Bounds::closed(0.0, 1000.0) => [Plan, Expand] {
            wire: 33,
            check: input(Site::Canopy, 10, "foliage size"),
            applies: "`rosetteFronds` zero",
            note: "At zero no leaf is placed, on a shoot or a frond. Above zero it sizes fronds \
                alone: a shoot's leaf is as long as `/element/length`.",
            dial: bounded("leaf_size", "the size every leaf is drawn at, as a multiple of the \
                element's own", [0.15, 0.3]).span([0.525, 1.575]),
        },
        /// How far leaf size varies leaf to leaf, as a share of that size.
        /// Raising it mixes larger and smaller leaves more widely.
        pub size_variation: f64 = "sizeVariation" "share"
            Bounds::closed(0.0, 0.9) => [Plan, Expand] {
            wire: 34,
            check: input(Site::Canopy, 11, "size variation"),
            dial: bounded("leaf_size_variation", "how far leaf size varies leaf to leaf",
                [0.15, 0.3]),
        },
        /// How far into each limb system the gap between it and its neighbours
        /// reaches, as a share of the way from their shared boundary to the
        /// system's centre: each limb system then keeps a rounded leaf mass of its
        /// own. Zero, the neutral, thins nothing.
        pub limb_clumping: f64 = "limbClumping" "share" Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 35,
            check: input(Site::Canopy, 12, "limb clumping"),
            applies: "every tree as drawn: read by a field and by leaves set along bare wood",
            note: "Above zero there is no leaf plan, so a field is refused.",
            dial: bounded("limb_clumping", "how far the gap between neighbouring limb systems \
                reaches into each", [0.15, 0.3]),
        },
        /// How deep a lateral may be and still start a limb system of its own.
        /// Raising it parts the crown into more and smaller leaf masses; it
        /// does nothing until `limb_clumping` is above zero.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_clump_system_order"))]
        pub clump_system_order: u32 = "clumpSystemOrder" "order"
            Bounds::at_least(0.0) => [Plan, Expand] {
            wire: 36,
            applies: "every tree as drawn: read by a field and by leaves set along bare wood",
            note: "No upper bound is checked. The planned field assigns limb systems by it even \
                at `limbClumping` zero.",
            blend: Blend::Count,
            dial: tuned("clump_system_order", "how deep a lateral may be and still start a limb \
                system of its own",
                [1.0, 5.0], [1.0, 2.0], "capped").span([1.0, 5.0])
                .cap("capped both ways: the generator validates no closed range here (an \
                    unchecked whole number); the row stays at the preset span until the \
                    generator authors one"),
        },
        /// Nearest neighbours and cell crossings in the clumping approximation.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_clump_neighbours"))]
        pub clump_neighbours: u32 = "clumpNeighbours" "neighbours"
            crate::ranges::POSITIVE_COUNT.bounds() => [Expand] {
            wire: 37,
            check: value(Site::Clumping, 0, "clumpNeighbours"),
            applies: "every grown tree: only leaves set along bare wood read it",
            blend: Blend::Count,
            dial: Dial::Excluded("An approximation budget: neighbours and cell crossings the \
                clumping search may spend (crates/telperion-core/src/foliage/placement.rs:85)."),
        },
        /// Propensity for vigorous living branch tips to retain a rosette,
        /// its dead fronds and leaf bases. At zero only stem apices qualify.
        #[cfg_attr(feature = "json", serde(default))]
        pub branch_rosette: f64 = "branchRosette" "share"
            Bounds::closed(0.0, 1.0) => [Grow, Plan, Expand] {
            wire: 406,
            check: input(Site::Rosette, 30, "branch rosette"),
            applies: "`rosetteFronds` and `leafBases` both zero, or every shoot ends in fronds",
            note: "Scales placement with shoot vigour without changing branching or leaf-area \
                allocation.",
            dial: bounded("branch_rosette", "how readily vigorous branch tips retain rosettes and leaf bases", [0.05, 0.2]),
        },
        /// Fronds the rosette bears at each eligible apex. At zero no rosette
        /// stands. A fraction is split by a keyed draw at each apex, which
        /// bears the whole count either side of it (fn-277).
        #[cfg_attr(feature = "json", serde(default))]
        pub rosette_fronds: f64 = "rosetteFronds" "fronds"
            Bounds::closed(0.0, crate::pipeline::foliage::MAX_FRONDS as f64) => [Grow, Plan, Expand] {
            wire: 38,
            check: input(Site::Rosette, 18, "rosette fronds"),
            note: "Above zero the apical twigs are cleared and fronds are planned and placed \
                beside whatever wood `cauline` clothes.",
            dial: bounded("rosette_fronds", "fronds in the crown at each eligible apex; at zero no \
                rosette stands", [1.0, 4.0]),
        },
        /// The share of leaf-bearing wood that bears its leaves along it, cauline
        /// foliage as against a crown's alone: each run of leaf-bearing wood and
        /// each short shoot keeps its leaves by a keyed draw at this share. One,
        /// every one bears; at zero none does, as a palm bears its leaves only in
        /// its crown (fn-277).
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_cauline"))]
        pub cauline: f64 = "cauline" "share of leaf-bearing wood"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 292,
            check: input(Site::Canopy, 15, "cauline share"),
            applies: "every shoot ends in fronds",
            dial: bounded("cauline", "the share of leaf-bearing wood that bears its leaves \
                along it; at zero only a crown bears leaves", [0.05, 0.2]),
        },
        /// The degrees each successive frond is turned about the apex.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_rosette_divergence"))]
        pub rosette_divergence: f64 = "rosetteDivergence" "degrees"
            Bounds::closed(-360.0, 360.0) => [Grow, Plan, Expand] {
            wire: 39,
            check: input(Site::Rosette, 0, "rosette divergence"),
            applies: "no rosette and no leaf bases (`rosetteFronds` and `leafBases` zero)",
            note: "Also the leaf bases' spiral, rosette or none.",
            blend: Blend::Degrees,
            dial: tuned("rosette_divergence", "the degrees each successive frond is turned",
                [90.0, 180.0], [2.0, 8.0], "authored"),
        },
        /// Degrees from the axis the youngest frond stands: 0 upright, 90 level,
        /// 180 hanging.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_rosette_pitch"))]
        pub rosette_pitch: f64 = "rosettePitch" "degrees"
            Bounds::closed(0.0, 180.0) => [Plan, Expand] {
            wire: 40,
            check: input(Site::Rosette, 1, "rosette pitch"),
            applies: "`rosetteFronds` zero",
            dial: bounded("rosette_pitch", "degrees off the axis the youngest frond stands",
                [5.0, 15.0]),
        },
        /// How many degrees further than the youngest the oldest frond leans, so
        /// the crown opens from a spike to a skirt.
        #[cfg_attr(
            feature = "json",
            serde(default = "crate::ranges::default_rosette_pitch_spread")
        )]
        pub rosette_pitch_spread: f64 = "rosettePitchSpread" "degrees"
            Bounds::closed(0.0, 180.0) => [Plan, Expand] {
            wire: 41,
            check: input(Site::Rosette, 2, "rosette pitch spread"),
            applies: "`rosetteFronds` zero",
            dial: bounded("rosette_pitch_spread", "degrees further than that the oldest frond \
                leans", [5.0, 15.0]),
        },
        /// Metres below the apex the frond insertions are spread down the axis. At
        /// zero every frond leaves one point.
        #[cfg_attr(feature = "json", serde(default))]
        pub rosette_depth: f64 = "rosetteDepth" "m"
            Bounds::closed(0.0, 100.0) => [Grow, Plan, Expand] {
            wire: 42,
            check: input(Site::Rosette, 3, "rosette depth"),
            applies: "no rosette and no leaf bases (`rosetteFronds` and `leafBases` zero)",
            note: "Leaf bases start below it, rosette or none; the deepest frond sets the leaf \
                box's reach.",
            dial: tuned("rosette_depth", "metres the frond insertions spread down the axis",
                [0.0, 4.0], [0.05, 0.2], "authored"),
        },
        /// Leaflets one placement carries along its rachis. One is the single
        /// blade every family drew. A fraction is split by a keyed draw at each
        /// placement (fn-277). A grown shoot's leaf, one element shared by
        /// every spray, takes one of the two whole numbers at the fraction's own
        /// area, and so does a frond whose leaflets stay joined
        /// (`leaflet_join`), one element too.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_leaflet_count"))]
        pub leaflet_count: f64 = "leafletCount" "leaflets"
            Bounds::closed(1.0, crate::pipeline::foliage::MAX_LEAFLETS as f64) => [Plan, Expand] {
            wire: 43,
            check: input(Site::Rosette, 20, "leaflet count"),
            applies: "`rachisLength` zero",
            note: "Leaflets group only above one and with `rachisLength` above zero. A grown \
                shoot's leaf, and a frond whose segments stay joined (`leafletJoin`), take one of \
                the two whole numbers, sized to the count's area.",
            blend: Blend::Log,
            dial: bounded("leaflet_count", "leaflets along one frond's rachis", [2.0, 8.0]),
        },
        /// Metres of rachis the leaflets are strung along. At zero the placement
        /// is one blade whatever the count says. A placement on wood draws no
        /// rachis, so there its leaflets stand at its point as one tuft (fn-309).
        /// A grown shoot's own compound leaf draws it, straight on from its
        /// petiole's end (palmate-compound-and-fan-fronds R13).
        #[cfg_attr(feature = "json", serde(default))]
        pub rachis_length: f64 = "rachisLength" "m" Bounds::closed(0.0, 1e3) => [Plan, Expand] {
            wire: 44,
            check: input(Site::Rosette, 4, "rachis length"),
            applies: "`leafletCount` one",
            dial: tuned("rachis_length", "metres of rachis the leaflets are strung along; at \
                zero one blade", [0.0, 8.0], [0.1, 0.4], "authored"),
        },
        /// The degrees a leaflet leaves its rachis.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_leaflet_pitch"))]
        pub leaflet_pitch: f64 = "leafletPitch" "degrees"
            Bounds::closed(0.0, 90.0) => [Plan, Expand] {
            wire: 45,
            check: input(Site::Rosette, 5, "leaflet pitch"),
            applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)",
            dial: bounded("leaflet_pitch", "the degrees a leaflet leaves its rachis", [3.0, 10.0]),
        },
        /// How far the rachis bends out of the straight line from its station, as
        /// a share of its length. Positive arches up, negative droops.
        #[cfg_attr(feature = "json", serde(default))]
        pub rachis_arch: f64 = "rachisArch" "share of the rachis"
            Bounds::closed(-1.0, 1.0) => [Plan, Expand] {
            wire: 46,
            check: input(Site::Rosette, 6, "rachis arch"),
            applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)",
            dial: bounded("rachis_arch", "how far the rachis bends out of its straight line",
                [0.05, 0.2]),
        },
        /// Whether a single leaflet closes the rachis's end, blended 0 to 1: the
        /// last leaflet turns from standing off the rachis to lying along it.
        #[cfg_attr(feature = "json", serde(default))]
        pub terminal_leaflet: f64 = "terminalLeaflet" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 47,
            check: input(Site::Rosette, 7, "terminal leaflet"),
            applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)",
            dial: bounded("terminal_leaflet", "how far a leaflet closes the rachis's end",
                [0.05, 0.2]),
        },
        /// The share of a frond's stalk below its first leaflet. The stalk
        /// grows this stretch before it lays a leaflet, and the leaflets
        /// share what is left, each at its own angle: where a fan gathers
        /// them (`leafletFanSpread`) it turns them too. At zero they begin
        /// at the stalk's foot.
        #[cfg_attr(feature = "json", serde(default))]
        pub petiole_share: f64 = "petioleShare" "share"
            Bounds::closed(0.0, 0.9) => [Plan, Expand] {
            wire: 494,
            check: input(Site::Rosette, 45, "petiole share"),
            applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)",
            dial: bounded("petiole_share", "how much of a frond's stalk is bare below its first \
                leaflet", [0.05, 0.15]),
        },
        /// How far a placement's leaflets are gathered from along its rachis
        /// to its end, the hastula: at zero the pinnate leaf, each leaflet at
        /// its own station; rising, the leaflet-bearing span shortens toward
        /// the rachis's end and each leaflet turns toward its place in the
        /// fan (`leafletFanArc`), through the costapalmate leaf; at one every
        /// leaflet leaves the one point, the palmate leaf, and what was
        /// rachis is all petiole.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaflet_fan_spread: f64 = "leafletFanSpread" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 393,
            check: input(Site::Rosette, 27, "leaflet fan spread"),
            applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)",
            dial: bounded("leaflet_fan_spread", "how far the leaflets are gathered from along \
                the rachis to its end; at zero the pinnate leaf, at one the palmate fan",
                [0.05, 0.2]),
        },
        /// The degrees the gathered leaflets fan across about the rachis's
        /// end, evenly and centred on the rachis's own direction there: half a
        /// turn is a palmate hand, most of a turn a fan palm's blade.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_leaflet_fan_arc"))]
        pub leaflet_fan_arc: f64 = "leafletFanArc" "degrees"
            Bounds::closed(0.0, 360.0) => [Plan, Expand] {
            wire: 394,
            check: input(Site::Rosette, 28, "leaflet fan arc"),
            applies: "`leafletFanSpread` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero)",
            dial: bounded("leaflet_fan_arc", "the degrees the gathered leaflets fan across \
                about the rachis's end", [5.0, 20.0]),
        },
        /// The share of its size a compound leaf's basal pair of leaflets
        /// gives up: each pair toward the tip gives up evenly less and the
        /// last leaflet of an odd count none, so the leaf's outline narrows to its base as a
        /// horse chestnut's hand and a fan palm's outer segments do. The
        /// basal pair keeps at least a tenth of its size, so every leaflet
        /// stays a drawn blade.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaflet_taper: f64 = "leafletTaper" "share"
            Bounds::closed(0.0, 0.9) => [Plan, Expand] {
            wire: 395,
            check: input(Site::Rosette, 29, "leaflet taper"),
            applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)",
            dial: bounded("leaflet_taper", "how much smaller the basal leaflets are than \
                the last; at zero every leaflet is the one size", [0.05, 0.2]),
        },
        /// How much of its blades an axis's young tip needs to reach full
        /// strength, from the first on. `leaflet_taper` acts over that span
        /// only: at one the leaflets lengthen all the way to the leaf's tip,
        /// at a sixth over the lowest few pairs. The longest pair follows
        /// from this rise and `leaflet_decline`'s loss. Leaflets divided
        /// again (`pinna_continuation`) bear their own small blades by both.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_leaflet_establishment"))]
        pub leaflet_establishment: f64 = "leafletEstablishment" "share"
            Bounds::closed(0.01, 1.0) => [Plan, Expand] {
            wire: 480,
            check: input(Site::Rosette, 33, "leaflet establishment"),
            applies: "`leafletTaper` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero)",
            dial: bounded("leaflet_establishment", "how much of a compound leaf's length its \
                tip needs to reach full strength, over which the lowest leaflets lengthen",
                [0.05, 0.2]),
        },
        /// How much of its strength an axis's tip has lost by its end, by the
        /// square of the way there, so the last leaflets are the smallest. A
        /// fern's frond runs to nearly nothing (0.95); a date palm's top
        /// leaflets keep about half the middle ones' length (0.54 to 0.68
        /// over three cultivars). At zero the tip never tires.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaflet_decline: f64 = "leafletDecline" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 481,
            check: input(Site::Rosette, 34, "leaflet decline"),
            applies: "no leaflet grouping (`leafletCount` one or `rachisLength` zero)",
            dial: bounded("leaflet_decline", "how much strength a compound leaf's tip has lost \
                by its end, so its last leaflets are smaller", [0.05, 0.2]),
        },
        /// How far an axis's own growth weakens with the blades it lays
        /// (`leafletDecline`), so that the stalk between two leaflets
        /// shortens toward the tip as the leaflets do and they stand as close
        /// there as below. A leaflet that divides again lays its small blades
        /// so too. At zero they stand evenly, however small they grow.
        #[cfg_attr(feature = "json", serde(default))]
        pub rachis_decline: f64 = "rachisDecline" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 487,
            check: input(Site::Rosette, 40, "rachis decline"),
            applies: "`leafletDecline` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero)",
            dial: bounded("rachis_decline", "how far a compound leaf's stalk shortens between \
                its leaflets toward the tip as they do, so they stand as close there",
                [0.2, 0.5]),
        },
        /// How strongly a compound leaflet continues to bear smaller blades
        /// along its midrib. At zero the leaflet remains undivided. The small
        /// blades are the element's own outline, blunt or pointed, with its
        /// teeth, and their number follows from its length over its width. A
        /// frond divides by one law again and again: past one the small blades
        /// are cut into lobes in their turn, and at two these all but reach
        /// the blade's own midrib.
        #[cfg_attr(feature = "json", serde(default))]
        pub pinna_continuation: f64 = "pinnaContinuation" "ratio"
            Bounds::closed(0.0, 2.0) => [Plan, Expand] {
            wire: 407,
            check: input(Site::Rosette, 31, "pinna continuation"),
            applies: "a card, or `leafletCount` one, or `rachisLength` zero, or spines \
                (`acanthophylls` above zero), or a whole frond beside `cauline` leaves, or a \
                frond still establishing",
            dial: bounded("pinna_continuation", "how strongly each leaflet continues as a secondary rachis bearing pinnules", [0.05, 0.2]),
        },
        /// How far neighbouring segments of a divided leaf stay joined, as a
        /// share of their length from the base. A palm's blade grows as one
        /// folded sheet and comes apart along its folds from the margin
        /// inward; this is the share that never does, so the published depth
        /// of the split is one less it: a blade "split about half its length"
        /// is 0.5, one divided three quarters of the way 0.25. Fan palms run
        /// from nearly free segments (Trachycarpus fortunei, 0.25) through
        /// 0.5 (Washingtonia) to about 0.67 (the centre of an adult
        /// W. robusta blade; Prigge and Gibson, UCLA). At zero every segment
        /// is its own blade. Above it a rosette's leaf is one placement of
        /// one closed surface, folded at every rib and seam as deep as
        /// the segment's own section; its light is still read segment by
        /// segment, and its whole blade keeps its shape in every view.
        /// Between 0 and 0.1 the margin's teeth and lobes fade out, and a
        /// frond made while the crown establishes is the mature blade drawn
        /// smaller, a simplification. Where the leaflets divide again
        /// (`pinna_continuation`) it joins their small blades instead, one
        /// order down, and the leaflets stay free. Its web closes however
        /// short it is, and at full division a leaflet is one sheet that
        /// keeps its shape.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaflet_join: f64 = "leafletJoin" "share"
            Bounds::closed(0.0, 0.95) => [Plan, Expand] {
            wire: 463,
            check: input(Site::Rosette, 32, "leaflet join"),
            applies: "a card, or `leafletCount` below two, or `rachisLength` zero, or a rosette \
                beside `cauline` leaves",
            dial: bounded("leaflet_join", "how far neighbouring segments of a divided leaf \
                stay joined from the base; at zero each is its own blade", [0.05, 0.2]),
        },
        /// Metres across a frond's rachis where it leaves the stem (fn-283):
        /// each frond whose leaflets string along a rachis hangs it as wood
        /// through its leaflet stations, at this width scaled by the frond's
        /// size and tapering to its tip. At zero no rachis is drawn.
        #[cfg_attr(feature = "json", serde(default))]
        pub rachis_width: f64 = "rachisWidth" "m" Bounds::closed(0.0, 10.0) => [Grow] {
            wire: 293,
            check: input(Site::Rosette, 26, "rachis width"),
            growth: Growth::Ignored,
            applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero)",
            dial: bounded("rachis_width", "metres across a frond's rachis where it leaves the \
                stem; at zero no rachis is drawn", [0.05, 0.2]),
        },
        /// Bases of shed fronds the stem keeps below its crown, clothing the
        /// trunk. At zero the trunk is bare and the bark is what it always was;
        /// any rise carries the crown's own spiral down it.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaf_bases: f64 = "leafBases" "bases"
            Bounds::closed(0.0, crate::pipeline::branching::MAX_LEAF_BASES as f64) => [Grow] {
            wire: 48,
            check: input(Site::Rosette, 21, "leaf bases"),
            growth: Growth::Ignored,
            applies: "`leafBaseLength` zero",
            note: "Does not need a rosette: bases follow the rosette's spiral rows whether fronds \
                stand or not. A fraction is split by a keyed draw at each stem (fn-277).",
            dial: bounded("leaf_bases", "bases of shed fronds the stem keeps below its crown, \
                clothing the trunk; at zero the trunk is bare", [4.0, 16.0]),
        },
        /// Metres a retained base stands out from the bark. At zero no base is
        /// drawn whatever the count says.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaf_base_length: f64 = "leafBaseLength" "m" Bounds::closed(0.0, 10.0) => [Grow] {
            wire: 49,
            check: input(Site::Rosette, 8, "leaf base length"),
            growth: Growth::Ignored,
            applies: "`leafBases` zero",
            dial: bounded("leaf_base_length", "metres a retained base stands out from the bark; \
                at zero no base is drawn", [0.05, 0.2]),
        },
        /// How thick a base is where it leaves the bark, as a share of the stem's
        /// own radius there. Raising it leaves a broader boot.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_leaf_base_radius"))]
        pub leaf_base_radius: f64 = "leafBaseRadius" "share of stem radius"
            Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 50,
            check: input(Site::Rosette, 9, "leaf base radius"),
            growth: Growth::Ignored,
            applies: "no leaf base",
            dial: bounded("leaf_base_radius", "how thick a base is where it leaves the bark, as \
                a share of the stem's radius there", [0.05, 0.15]),
        },
        /// Degrees from the stem's axis a base points: 0 flat against the trunk,
        /// 90 square out of it, 180 turned back down.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_leaf_base_pitch"))]
        pub leaf_base_pitch: f64 = "leafBasePitch" "degrees" Bounds::closed(0.0, 180.0) => [Grow] {
            wire: 51,
            check: input(Site::Rosette, 10, "leaf base pitch"),
            growth: Growth::Ignored,
            applies: "no leaf base",
            note: "Held clear of the axis, by up to 15 degrees, as `leafBaseWidth` packs the bases.",
            blend: Blend::Degrees,
            dial: bounded("leaf_base_pitch", "degrees from the stem's axis a base points: 0 flat \
                against the trunk, 90 square out", [5.0, 15.0]),
        },
        /// How far the lowest and oldest base is worn back against the newest, in
        /// both its length and its girth. At zero every base stands full down the
        /// whole trunk, and any rise wears the foot away.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaf_base_weathering: f64 = "leafBaseWeathering" "share"
            Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 52,
            check: input(Site::Rosette, 11, "leaf base weathering"),
            growth: Growth::Ignored,
            applies: "no leaf base",
            note: "Stops where the base's flat faces would run under the round trunk.",
            dial: bounded("leaf_base_weathering", "how far the lowest and oldest base is worn \
                back against the newest; at zero none is worn", [0.05, 0.2]),
        },
        /// The share of a stem below its crown that is under loose fibre. A
        /// tree fern's stem sends roots down its own outside, and a palm's
        /// dead leaf leaves the woven fibre of its sheath; either stands
        /// loose of the bark and breaks the trunk's outline. At zero the
        /// stem sheds all it makes, as a coconut palm does.
        #[cfg_attr(feature = "json", serde(default))]
        pub stem_fibre: f64 = "stemFibre" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 491,
            check: input(Site::Rosette, 42, "stem fibre"),
            growth: Growth::Ignored,
            applies: "`stemFibreLength` zero, or `rosetteFronds` zero",
            dial: bounded("stem_fibre", "how much of the trunk below the crown is under loose \
                fibre; at zero none is kept", [0.1, 0.3]),
        },
        /// Metres one fibre grows to. A long one hangs straight down by its
        /// own weight, a short one lies at the angle it was woven or grew at.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_stem_fibre_length"))]
        pub stem_fibre_length: f64 = "stemFibreLength" "m" Bounds::closed(0.0, 3.0) => [Grow] {
            wire: 492,
            check: input(Site::Rosette, 43, "stem fibre length"),
            growth: Growth::Ignored,
            applies: "`stemFibre` zero, or `rosetteFronds` zero",
            dial: bounded("stem_fibre_length", "metres the loose fibre on the trunk grows to: \
                short is a woven mat, long hangs straight", [0.05, 0.2]),
        },
        /// The share of its fibre a stem has lost by its foot, where it has
        /// stood longest. Roots live on and none is lost; a dead leaf's
        /// sheath rots and falls.
        #[cfg_attr(feature = "json", serde(default))]
        pub stem_fibre_wear: f64 = "stemFibreWear" "share" Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 493,
            check: input(Site::Rosette, 44, "stem fibre wear"),
            growth: Growth::Ignored,
            applies: "`stemFibre` zero, or `stemFibreLength` zero, or `rosetteFronds` zero",
            dial: bounded("stem_fibre_wear", "how much of the trunk's loose fibre is gone at its \
                foot; at zero none is", [0.1, 0.3]),
        },
        /// How broad a retained base is across the trunk, as a share of the cell
        /// the crown's spiral gives it on the bark: at 1 every base meets its
        /// neighbours edge to edge whatever the count and the trunk's girth, below
        /// it the bark shows between them and above it they crowd into each
        /// other. At zero the base is the round peg the radius row sizes; as the
        /// width rises it turns into its cell by degree, and is all cell once
        /// that is half as broad as the peg, at 1 at the latest.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaf_base_width: f64 = "leafBaseWidth" "share of the lattice cell"
            Bounds::closed(0.0, 2.0) => [Grow] {
            wire: 53,
            check: input(Site::Rosette, 12, "leaf base width"),
            growth: Growth::Ignored,
            applies: "no leaf base",
            note: "Drawn narrower where `leafBaseLength` is too short for flat faces that broad \
                to clear the round trunk.",
            dial: bounded("leaf_base_width", "how broad a retained base is across the trunk as a \
                share of the cell the crown's spiral gives it: 1 meets its neighbours edge to \
                edge; at zero the base is a round peg, which turns into its cell as this \
                rises", [0.05, 0.2]),
        },
        /// How flat-sided a lattice base is drawn: 0 the ellipse through its
        /// cell's corners, 1 the cell itself, a diamond with flat faces that meets
        /// each neighbour along a straight edge and is cut square at its outer
        /// end. At zero the section stays round, and at no width it reads nothing.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaf_base_flatness: f64 = "leafBaseFlatness" "share"
            Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 54,
            check: input(Site::Rosette, 13, "leaf base flatness"),
            growth: Growth::Ignored,
            applies: "no leaf base, or `leafBaseWidth` zero",
            dial: bounded("leaf_base_flatness", "how flat-sided a packed base is drawn: 1 the \
                diamond cell with flat faces, cut square at its end; at zero the section stays \
                round", [0.1, 0.25]),
        },
        /// Leaflets at a frond's base borne as spines rather than blades. At zero
        /// the frond carries blades all the way down; any rise hardens that many
        /// of them.
        #[cfg_attr(feature = "json", serde(default))]
        pub acanthophylls: f64 = "acanthophylls" "leaflets"
            Bounds::closed(0.0, crate::pipeline::foliage::MAX_LEAFLETS as f64) => [Plan, Expand] {
            wire: 55,
            check: input(Site::Rosette, 22, "acanthophylls"),
            applies: "`acanthophyllLength` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero)",
            note: "A fraction is split by a keyed draw at each placement (fn-277).",
            dial: bounded("acanthophylls", "leaflets at a frond's base borne as spines rather \
                than blades; at zero the frond carries blades", [1.0, 4.0]),
        },
        /// The share of a leaflet's own size a spine is drawn at. At zero no spine
        /// is drawn whatever the count says.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_acanthophyll_length"))]
        pub acanthophyll_length: f64 = "acanthophyllLength" "share of a leaflet"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 56,
            check: input(Site::Rosette, 14, "acanthophyll length"),
            applies: "`acanthophylls` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero)",
            dial: bounded("acanthophyll_length", "the share of a leaflet's own size a spine is \
                drawn at; at zero no spine is drawn", [0.05, 0.15]),
        },
        /// The degrees a spine leaves the rachis, in place of the leaflet's own
        /// pitch.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_acanthophyll_pitch"))]
        pub acanthophyll_pitch: f64 = "acanthophyllPitch" "degrees"
            Bounds::closed(0.0, 90.0) => [Plan, Expand] {
            wire: 57,
            check: input(Site::Rosette, 15, "acanthophyll pitch"),
            applies: "no spine",
            blend: Blend::Degrees,
            dial: bounded("acanthophyll_pitch", "the degrees a spine leaves the rachis, in place \
                of the leaflet's own pitch", [3.0, 10.0]),
        },
        /// Dead fronds a rosette keeps below its living crown, continuing the
        /// crown's own spiral down the stem. At zero no frond is kept and the
        /// crown ends at its oldest living frond; any rise hangs that many.
        #[cfg_attr(feature = "json", serde(default))]
        pub skirt_fronds: f64 = "skirtFronds" "fronds"
            Bounds::closed(0.0, crate::pipeline::foliage::MAX_FRONDS as f64) => [Plan, Expand] {
            wire: 58,
            check: input(Site::Rosette, 19, "skirt fronds"),
            applies: "`skirtLength` zero, or `rosetteFronds` zero",
            note: "A fraction is split by a keyed draw at each apex (fn-277).",
            dial: bounded("skirt_fronds", "dead fronds a rosette keeps below its living crown; \
                at zero none is kept", [2.0, 6.0]),
        },
        /// Degrees from the axis a dead frond hangs: 0 upright, 90 level, 180
        /// collapsed straight down against the stem. Where its stalk gives way
        /// (`skirtWilt`) it leaves the stem at this angle and hangs lower.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_skirt_pitch"))]
        pub skirt_pitch: f64 = "skirtPitch" "degrees" Bounds::closed(0.0, 180.0) => [Plan, Expand] {
            wire: 59,
            check: input(Site::Rosette, 16, "skirt pitch"),
            applies: "no dead frond",
            dial: bounded("skirt_pitch", "degrees from the axis a dead frond hangs: 90 level, \
                180 collapsed against the stem", [5.0, 15.0]),
        },
        /// A dead frond's length as a share of a living one's, rachis and
        /// leaflets alike. At zero no dead frond is drawn whatever the count says.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_skirt_length"))]
        pub skirt_length: f64 = "skirtLength" "share of a living frond"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 60,
            check: input(Site::Rosette, 17, "skirt length"),
            applies: "`skirtFronds` zero, or `rosetteFronds` zero",
            dial: bounded("skirt_length", "a dead frond's length as a share of a living one's; \
                at zero no dead frond is drawn", [0.05, 0.15]),
        },
        /// How fast a dead frond's stalk loses its stiffness: the times it
        /// falls to a third or so (1/e) in one life of a living frond. The
        /// stalk then bends under what it carries (`frondSag`) more and more,
        /// from its tip down to its foot, until it hangs beside the stem. So
        /// each dead frond hangs as low as the time since it died has let it.
        /// At zero a dead stalk stays as stiff as it was.
        #[cfg_attr(feature = "json", serde(default))]
        pub skirt_wilt: f64 = "skirtWilt" "per life"
            Bounds::closed(0.0, 100.0) => [Plan, Expand] {
            wire: 502,
            check: input(Site::Rosette, 46, "skirt wilt"),
            applies: "no dead frond, or `frondSag` zero, or a stalk without a course: no leaflet \
                grouping (`leafletCount` one or `rachisLength` zero), or leaflets joined into one \
                blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor \
                `cauline` leaves beside the fronds)",
            dial: bounded("skirt_wilt", "how fast a dead frond's stalk loses its stiffness and \
                sinks against the stem; at zero it never does", [3.0, 10.0]),
        },
        /// The years a living frond lives (fn-270 R5b): a rosette makes its
        /// living crown's count over that many years, its fronds aged by
        /// their place on the spiral, this year's emerging over its stem's
        /// elongation and unfolding by its expansion, the oldest passing
        /// into the skirt and out of it as new ones emerge above. At zero
        /// the crown makes none and stands as it is all year.
        #[cfg_attr(feature = "json", serde(default))]
        pub frond_life: f64 = "frondLife" "years"
            Bounds::closed(0.0, 100.0) => [Plan, Expand] {
            wire: 289,
            check: input(Site::Rosette, 23, "frond life"),
            applies: "`rosetteFronds` zero",
            dial: bounded("frond_life", "the years a living frond lives; at zero the crown stands \
                as it is all year", [3.0, 7.0]),
        },
        /// The years a rosette's crown takes to make a mature frond (fn-275
        /// R2, R2a): a frond is made at a share of its size set by the
        /// crown's age when it was made, along the logistic course from
        /// `frondEarlyShare` to whole over these years, and keeps it for its
        /// life; the stem the rosette crowns widens by the same course and
        /// waits at the ground until the crown is established. At zero every
        /// frond is made whole and the stem rises from its first year.
        #[cfg_attr(feature = "json", serde(default))]
        pub frond_establishment: f64 = "frondEstablishment" "years"
            Bounds::closed(0.0, 100.0) => [Grow, Plan, Expand] {
            wire: 290,
            check: input(Site::Rosette, 24, "frond establishment"),
            applies: "`rosetteFronds` zero",
            dial: bounded("frond_establishment", "the years a crown takes to make a mature \
                frond and its stem to widen before it rises; at zero every frond is made whole \
                and the stem rises from its first year", [1.0, 3.0]),
        },
        /// The share of a mature frond's size a crown's first frond is made
        /// at while it establishes, and of its stem's girth where the stem
        /// was first laid (fn-275 R2, R2a).
        #[cfg_attr(feature = "json", serde(default))]
        pub frond_early_share: f64 = "frondEarlyShare" "share of a mature frond"
            Bounds::closed(0.0, 1.0) => [Grow, Plan, Expand] {
            wire: 291,
            check: input(Site::Rosette, 25, "frond early share"),
            applies: "`frondEstablishment` zero",
            dial: bounded("frond_early_share", "the share of a mature frond's size a crown's \
                first frond is made at, and of its stem's girth where first laid", [0.05, 0.15]),
        },
        /// How far the fronds of a crown differ in vigour, each by one draw
        /// from its own key: a strong one is that share longer in all its
        /// parts and stands that share steeper, a weak one is shorter and
        /// leans further out. At zero every frond is the crown's mean.
        #[cfg_attr(feature = "json", serde(default))]
        pub frond_variation: f64 = "frondVariation" "share"
            Bounds::closed(0.0, 0.9) => [Plan, Expand] {
            wire: 482,
            check: input(Site::Rosette, 35, "frond variation"),
            applies: "`rosetteFronds` zero",
            dial: bounded("frond_variation", "how far a crown's fronds differ in vigour, and so \
                in length and in lean", [0.05, 0.2]),
        },
        /// How far into the soil a rosette's stem has been drawn, as the roots
        /// of a ground fern draw its rhizome: the stem stands that much lower
        /// than it grew. A frond of a crown below the soil starts upright and
        /// has turned to its lean by the time it is out, so each leaves the
        /// ground a little apart from the rest. At zero the stem stands where
        /// it grew.
        #[cfg_attr(feature = "json", serde(default))]
        pub stem_burial: f64 = "stemBurial" "m"
            Bounds::closed(0.0, 2.0) => [Grow, Plan, Expand] {
            wire: 483,
            check: input(Site::Rosette, 36, "stem burial"),
            applies: "`rosetteFronds` zero",
            dial: bounded("stem_burial", "how far into the soil a rosette's stem has been drawn",
                [0.01, 0.05]),
        },
        /// How far the weight of a frond's blade bends its stalk: the
        /// weight times the length squared, over the stalk's stiffness at
        /// its foot. The stalk is stiffest there and thins to its tip, so it
        /// rises, arches over and hangs at the end, and a frond that leans
        /// far bends more than one that stands. It is the same for a large
        /// and a small frond of one build. A frond joined into
        /// one blade (`leafletJoin`) stays stiff. At zero the stalk holds
        /// its arch.
        #[cfg_attr(feature = "json", serde(default))]
        pub frond_sag: f64 = "frondSag" "ratio"
            Bounds::closed(0.0, 50.0) => [Plan, Expand] {
            wire: 484,
            check: input(Site::Rosette, 37, "frond sag"),
            applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero), or leaflets joined into one \
                blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor \
                `cauline` leaves beside the fronds)",
            dial: bounded("frond_sag", "how far a frond's own weight bends its stalk: it \
                arches over and its tip hangs", [0.5, 2.0]),
        },
        /// How unevenly a frond's stalk grows: the most any stretch of it
        /// turns to one side, up or down and about itself, in radians over
        /// a whole length. Each frond draws its own from its own key, so its
        /// stalk winds and its blade shows its top, its edge and its
        /// underside. A frond joined into one blade (`leafletJoin`) grows
        /// straight. At zero every stalk does.
        #[cfg_attr(feature = "json", serde(default))]
        pub frond_wander: f64 = "frondWander" "rad"
            Bounds::closed(0.0, 10.0) => [Plan, Expand] {
            wire: 485,
            check: input(Site::Rosette, 38, "frond wander"),
            applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero), or leaflets joined into one \
                blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor \
                `cauline` leaves beside the fronds)",
            dial: bounded("frond_wander", "how unevenly a frond's stalk grows, so that it winds \
                and its blade turns", [0.3, 1.0]),
        },
        /// How far askew the cells of a frond's stalk grow: the most any
        /// stretch of it twists about its own length, in radians over a whole
        /// length. Cells that run aslant round the stalk twist it as they
        /// lengthen. Each frond draws from its own key which way and how far,
        /// a stretch at a time, so few twist by the whole of it. The twist
        /// bends no stalk by itself; it turns the blade, and with it the side
        /// an arch or uneven growth (`frondWander`) bends toward. A frond
        /// joined into one blade (`leafletJoin`) grows untwisted. At zero the
        /// row adds no twist of its own; uneven growth still turns a stalk.
        #[cfg_attr(feature = "json", serde(default))]
        pub frond_twist: f64 = "frondTwist" "rad"
            Bounds::closed(0.0, 10.0) => [Plan, Expand] {
            wire: 503,
            check: input(Site::Rosette, 47, "frond twist"),
            applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero), or leaflets joined into one \
                blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor \
                `cauline` leaves beside the fronds)",
            dial: bounded("frond_twist", "how far a frond's stalk twists about its own length, \
                so that its blade turns from foot to tip", [0.3, 1.0]),
        },
        /// The share of its life a frond spends unrolling. A fern makes its
        /// frond rolled up, the tip inmost, and opens it from the foot: what
        /// is still rolled is short and its leaflets small, and both grow to
        /// their size as they open. So a crown has as many curled young
        /// fronds in its middle as it makes in that time. A frond joined
        /// into one blade (`leafletJoin`) is made open, and at zero every
        /// frond is.
        #[cfg_attr(feature = "json", serde(default))]
        pub frond_unrolling: f64 = "frondUnrolling" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 488,
            check: input(Site::Rosette, 41, "frond unrolling"),
            applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero), or leaflets joined into one \
                blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor \
                `cauline` leaves beside the fronds)",
            dial: bounded("frond_unrolling", "how much of its life a young frond is still \
                curled up in the crown's middle", [0.05, 0.15]),
        },
        /// The share of its lowest leaflets a frond has lost by the end of
        /// its life. They die singly, the first grown first: a young frond
        /// has them all, an old one is brown and gapped toward its foot. Of
        /// those that died half still hang withered and half have fallen. A
        /// frond joined into one blade (`leafletJoin`) loses none. A dead
        /// frond goes on losing them, all alike and faster, until a bare
        /// stalk hangs (`skirtFronds`). At zero every leaflet lives as long
        /// as its frond and stays on it.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaflet_loss: f64 = "leafletLoss" "share"
            Bounds::closed(0.0, 1.0) => [Expand] {
            wire: 486,
            check: input(Site::Rosette, 39, "leaflet loss"),
            applies: "`rosetteFronds` zero, or no leaflet grouping (`leafletCount` one or \
                `rachisLength` zero), or leaflets joined into one \
                blade (`leafletJoin` above zero, `pinnaContinuation` zero, neither a card nor \
                `cauline` leaves beside the fronds)",
            dial: bounded("leaflet_loss", "the share of its lowest leaflets an old frond has \
                lost, half of them withered and half fallen", [0.05, 0.2]),
        },
        /// Flattens shoot foliage orientation and placement from 3D radial
        /// scatter (0, dormant) into planar, overlapping, forward-imbricated
        /// conifer branchlet sprays hugging the lateral shoot plane (1). A
        /// shoot of scales or awls forks all round at 0 and flat at 1.
        #[cfg_attr(feature = "json", serde(default))]
        pub spray_flatten: f64 = "sprayFlatten" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 392,
            check: input(Site::Canopy, 16, "spray flatten"),
            applies: "`cauline` zero, or every shoot ends in fronds",
            dial: bounded("canopy_spray_flatten", "flattens shoot foliage from 3D radial \
                scatter into planar, overlapping, forward-imbricated conifer branchlet sprays",
                [0.15, 0.3]),
        },
        /// How readily the side buds of a forked shoot open, as the share of
        /// them that do. Those near the tip open first, and those on the
        /// shoot itself before those on its branches, so with fewer open a
        /// shoot is a few long cords with air between them. A bud that opens
        /// grows its branch out by degree. Every bud opens at one, and at zero
        /// the shoot is a single cord.
        #[cfg_attr(feature = "json", serde(default = "crate::ranges::default_share"))]
        pub side_bud_break: f64 = "sideBudBreak" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 527,
            check: input(Site::Canopy, 22, "side bud break"),
            applies: "`cauline` zero, or every shoot ends in fronds, or broad leaves, or no leaf \
                pressed to its shoot (`scaleAppress` zero), or a card",
            note: "Leaves too long for a branch of the shoot keep its buds closed at any value.",
            dial: bounded("canopy_side_bud_break", "how readily the side buds of a shoot of \
                scales or awls open, from a single cord at zero to every branch at one",
                [0.15, 0.3]),
        },
        /// Opposite-decussate leaf pairing share along leaf-bearing shoots (0 alternate/spiral,
        /// 1 opposite 180-degree pairs rotating 90 degrees at each successive station while
        /// conserving modeled optical leaf area); dormant at zero.
        #[cfg_attr(feature = "json", serde(default))]
        pub opposite_leaves: f64 = "oppositeLeaves" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 397,
            check: input(Site::Canopy, 17, "opposite leaves"),
            applies: "`cauline` zero, or every shoot ends in fronds",
            dial: bounded("opposite_leaves", "how far leaves pair opposite at each station with a \
                quarter-turn decussate twist between stations; dormant at zero", [0.15, 0.3]),
        },
        /// Expansion of short leafy shoots in the axils of primary leaves.
        #[cfg_attr(feature = "json", serde(default))]
        pub axillary_flush: f64 = "axillaryFlush" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 435,
            check: input(Site::Canopy, 18, "axillary flush"),
            applies: "`cauline` zero, or a crown of fronds",
            dial: bounded("axillary_flush", "how strongly secondary blades expand in each leaf axil", [0.15, 0.3]),
        },
        /// Share of active shoot growth at free leafy tips. Rising values taper
        /// fine terminal wood and tuck smaller emerging leaves along the axis.
        #[cfg_attr(feature = "json", serde(default))]
        pub apical_tuft: f64 = "apicalTuft" "share"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 436,
            check: input(Site::Canopy, 19, "apical tuft"),
            applies: "`cauline` zero, or every shoot ends in fronds",
            dial: bounded("apical_tuft", "how strongly free leafy shoots taper into emerging foliage", [0.15, 0.3]),
        },
        /// Fraction of grown height over which shoots shed basal foliage.
        /// The lowest fifth is bare. Retention and leaf size rise toward the
        /// top of the zone. Zero preserves every station.
        #[cfg_attr(feature = "json", serde(default))]
        pub basal_shedding: f64 = "basalShedding" "share of height"
            Bounds::closed(0.0, 1.0) => [Plan, Expand] {
            wire: 437,
            check: input(Site::Canopy, 20, "basal shedding"),
            applies: "`cauline` zero, or every shoot ends in fronds",
            dial: bounded("basal_shedding", "how far above the soil shoots shed their lower leaves", [0.05, 0.15]),
        },
        /// Share of foliage retained directly on young stems as lateral twigs recede.
        #[cfg_attr(feature = "json", serde(default))]
        pub cauline_stem_share: f64 = "caulineStemShare" "share"
            Bounds::closed(0.0, 1.0) => [Grow] {
            wire: 440,
            check: input(Site::Canopy, 21, "cauline stem share"),
            applies: "every shoot ends in fronds",
            dial: bounded("cauline_stem_share", "how much foliage grows directly on young stems", [0.3, 0.7]),
        },
        /// Outward opening of mature needles while new needles cup the shoot tip.
        #[cfg_attr(feature = "json", serde(default))]
        pub leaf_splay: f64 = "leafSplay" "share"
            Bounds::closed(0.0, 1.0) => [Plan] {
            wire: 442,
            check: input(Site::Canopy, 2, "leaf splay"),
            applies: "broad leaves, or `cauline` zero, or every shoot ends in fronds",
            dial: bounded("leaf_splay", "how far mature needles spread from the shoot", [0.3, 0.7]),
        },
        /// Hard total budget. Exceeding it returns an error, never partial foliage.
        #[cfg_attr(feature = "json", serde(with = "crate::ranges::portable_index"))]
        pub max_instances: usize = "maxInstances" "leaves"
            Bounds::closed(1.0, usize::MAX as f64) => [Plan, Expand] {
            wire: 61,
            check: input(Site::Canopy, 13, "foliage instance budget"),
            growth: Growth::Differs("`usize::MAX` turns on the sparse validation interval"),
            note: "Exceeding it is an error, never fewer leaves.",
            blend: Blend::Many,
            dial: Dial::Excluded("A hard resource cap; exceeding it is an error, never a \
                different tree (crates/telperion-core/src/foliage/placement.rs:88)."),
        },
    }
}
impl Default for CanopyParams {
    fn default() -> Self {
        Self {
            shoot_radius: 0.,
            spacing: 0.006,
            clump: 5,
            clump_span: 0.3,
            outward: 0.6,
            upward: 0.35,
            forward_lean: 0.,
            lean_rise: 0.,
            surface_contact: 0.,
            scatter: 18.,
            size: 1.,
            size_variation: 0.35,
            // Neutral: every leaf the stations and the clusters place.
            limb_clumping: 0.,
            clump_system_order: crate::ranges::default_clump_system_order(),
            clump_neighbours: crate::ranges::default_clump_neighbours(),
            // Neutral: no rosette stands and no placement groups until a
            // table states a frond count and a rachis to string leaflets on.
            branch_rosette: 0.0,
            rosette_fronds: 0.0,
            cauline: 1.0,
            rosette_divergence: crate::ranges::default_rosette_divergence(),
            rosette_pitch: crate::ranges::default_rosette_pitch(),
            rosette_pitch_spread: crate::ranges::default_rosette_pitch_spread(),
            rosette_depth: 0.,
            leaflet_count: crate::ranges::default_leaflet_count(),
            rachis_length: 0.,
            leaflet_pitch: crate::ranges::default_leaflet_pitch(),
            rachis_arch: 0.,
            terminal_leaflet: 0.,
            rachis_width: 0.,
            // Neutral: the leaflets stand along the rachis, none gathered.
            leaflet_fan_spread: 0.,
            leaflet_fan_arc: crate::ranges::default_leaflet_fan_arc(),
            leaflet_taper: 0.,
            // Neutral: the taper acts over the whole leaf and no tip tires.
            leaflet_establishment: crate::ranges::default_leaflet_establishment(),
            leaflet_decline: 0.,
            rachis_decline: 0.,
            leaflet_join: 0.,
            pinna_continuation: 0.,
            // Neutral: the trunk carries no retained base and no frond bears a
            // spine until a table states a count and the reach to draw it at.
            leaf_bases: 0.0,
            leaf_base_length: 0.,
            leaf_base_radius: crate::ranges::default_leaf_base_radius(),
            leaf_base_pitch: crate::ranges::default_leaf_base_pitch(),
            leaf_base_weathering: 0.,
            leaf_base_width: 0.,
            leaf_base_flatness: 0.,
            acanthophylls: 0.0,
            acanthophyll_length: crate::ranges::default_acanthophyll_length(),
            acanthophyll_pitch: crate::ranges::default_acanthophyll_pitch(),
            // Neutral: no dead frond is kept below the living crown.
            skirt_fronds: 0.0,
            skirt_pitch: crate::ranges::default_skirt_pitch(),
            skirt_length: crate::ranges::default_skirt_length(),
            // Neutral: a dead stalk stays as stiff as it was.
            skirt_wilt: 0.0,
            frond_life: 0.0,
            frond_establishment: 0.0,
            frond_early_share: 0.0,
            // Neutral: every frond has the crown's mean vigour.
            frond_variation: 0.0,
            // Neutral: the stem stands where it grew.
            stem_burial: 0.0,
            // Neutral: a stalk grows straight and holds its own weight.
            frond_sag: 0.0,
            frond_wander: 0.0,
            frond_twist: 0.0,
            frond_unrolling: 0.0,
            stem_fibre: 0.0,
            stem_fibre_length: 0.3,
            stem_fibre_wear: 0.0,
            petiole_share: 0.0,
            leaflet_loss: 0.0,
            spray_flatten: 0.0,
            side_bud_break: 1.0,
            opposite_leaves: 0.0,
            axillary_flush: 0.0,
            apical_tuft: 0.,
            basal_shedding: 0.,
            cauline_stem_share: 0.,
            leaf_splay: 0.,
            max_instances: usize::MAX,
        }
    }
}
