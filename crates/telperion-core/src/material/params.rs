//! The material's value table: every row declared once, with its catalogue entry.
use crate::catalogue::{bounded, input, tuned, Bounds, Site};

crate::catalogue::rows! {
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct MaterialParams in "/material" {
        /// Linear red reflectance of ripe skin.
        pub fruit_red: f64 = "fruitRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 413,
            check: input(Site::Material, 115, "fruit red"),
            applies: "no fruit set",
            dial: crate::catalogue::FLOWERS,
        },
        /// Linear green reflectance of ripe skin.
        pub fruit_green: f64 = "fruitGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 414,
            check: input(Site::Material, 116, "fruit green"),
            applies: "no fruit set",
            dial: crate::catalogue::FLOWERS,
        },
        /// Linear blue reflectance of ripe skin.
        pub fruit_blue: f64 = "fruitBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 415,
            check: input(Site::Material, 117, "fruit blue"),
            applies: "no fruit set",
            dial: crate::catalogue::FLOWERS,
        },
        /// Ripe cuticle roughness from glossy to matte.
        pub fruit_roughness: f64 = "fruitRoughness" "share" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 416,
            check: input(Site::Material, 118, "fruit roughness"),
            applies: "no fruit set",
            dial: crate::catalogue::FLOWERS,
        },
        /// The bark's own colour, a linear reflectance per channel, not a
        /// display (sRGB) value; every colour row is on this one scale (see
        /// the reference's header). Shipped barks run 0.017 (the beech's
        /// blue) to 0.78 (the birch's white). Raising a channel pushes mature
        /// bark toward that colour.
        pub bark_red: f64 = "barkRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 75,
            check: input(Site::Material, 73, "bark red"),
            dial: bounded("material_bark_red", "the red in the bark's own colour", [0.15, 0.3]),
        },
        /// The green channel of `bark_red`.
        pub bark_green: f64 = "barkGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 76,
            check: input(Site::Material, 74, "bark green"),
            dial: bounded("material_bark_green", "the green in the bark's own colour", [0.15, 0.3]),
        },
        /// The blue channel of `bark_red`.
        pub bark_blue: f64 = "barkBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 77,
            check: input(Site::Material, 75, "bark blue"),
            dial: bounded("material_bark_blue", "the blue in the bark's own colour", [0.15, 0.3]),
        },
        /// How diffuse the bark is: 0 is a mirror, 1 is chalk.
        pub bark_roughness: f64 = "barkRoughness" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 78,
            check: input(Site::Material, 76, "bark roughness"),
            dial: bounded("material_bark_roughness", "how diffuse the bark is; nought is a \
                mirror and one is chalk", [0.15, 0.3]),
        },
        /// The young wood's own colour, a linear reflectance per channel on the
        /// bark's scale, before its bark has formed. Wood thinner
        /// than `shoot_radius` takes it, and gives it up to the bark colour on a
        /// smoothstep of its radius by twice that; zero means no wood is young.
        pub shoot_red: f64 = "shootRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 79,
            check: input(Site::Material, 77, "young shoot red"),
            applies: "`shootRadius` zero",
            dial: bounded("material_shoot_red", "the red in young wood's colour, before its bark \
                has formed", [0.15, 0.3]),
        },
        /// The green channel of `shoot_red`.
        pub shoot_green: f64 = "shootGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 80,
            check: input(Site::Material, 78, "young shoot green"),
            applies: "`shootRadius` zero",
            dial: bounded("material_shoot_green", "the green in young wood's colour, before its \
                bark has formed", [0.15, 0.3]),
        },
        /// The blue channel of `shoot_red`.
        pub shoot_blue: f64 = "shootBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 81,
            check: input(Site::Material, 79, "young shoot blue"),
            applies: "`shootRadius` zero",
            dial: bounded("material_shoot_blue", "the blue in young wood's colour, before its \
                bark has formed", [0.15, 0.3]),
        },
        /// Metres. The radius below which wood is young.
        pub shoot_radius: f64 = "shootRadius" "m" Bounds::closed(0.0, 2.0) => [Draw] {
            wire: 82,
            check: input(Site::Material, 80, "young shoot radius"),
            dial: bounded("material_shoot_radius", "the metres of radius below which wood counts \
                as young", [0.015, 0.03]),
        },
        /// The old bark's own colour, the one thick or lower-bole wood takes.
        /// Wood takes it over the bark colour on a smoothstep of its radius
        /// from `mature_radius` to that plus `mature_span`, and yields it back
        /// to the upper bark colour over height from `upper_bark_height` to
        /// that plus `upper_bark_span`.
        pub mature_red: f64 = "matureRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 170,
            check: input(Site::Material, 95, "bark mature red"),
            applies: "`matureRadius` and `upperBarkHeight` both zero",
            dial: bounded("material_mature_red", "the red in the old bark's colour, the one \
                thick wood grows into", [0.15, 0.3]),
        },
        /// The green channel of `mature_red`.
        pub mature_green: f64 = "matureGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 171,
            check: input(Site::Material, 96, "bark mature green"),
            applies: "`matureRadius` and `upperBarkHeight` both zero",
            dial: bounded("material_mature_green", "the green in the old bark's colour, the one \
                thick wood grows into", [0.15, 0.3]),
        },
        /// The blue channel of `mature_red`.
        pub mature_blue: f64 = "matureBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 172,
            check: input(Site::Material, 97, "bark mature blue"),
            applies: "`matureRadius` and `upperBarkHeight` both zero",
            dial: bounded("material_mature_blue", "the blue in the old bark's colour, the one \
                thick wood grows into", [0.15, 0.3]),
        },
        /// The furrow strength old bark takes in place of `furrow_strength`,
        /// over the same radius and height range as its colour: how deep it
        /// fissures.
        pub mature_furrow_strength: f64 = "matureFurrowStrength" "-"
            Bounds::closed(0.0, 1.0) => [Plan, Expand, Draw] {
            wire: 173,
            check: input(Site::Material, 98, "bark mature furrow strength"),
            applies: "`matureRadius` and `upperBarkHeight` both zero, or `ridgeScale` zero",
            dial: bounded("material_mature_furrow_strength", "the width and depth of old \
                bark's furrows, which thick wood grows into", [0.15, 0.3]),
        },
        /// Metres. The radius at which bark starts to turn old; zero leaves
        /// radius-based maturation off.
        pub mature_radius: f64 = "matureRadius" "m" Bounds::closed(0.0, 2.0) => [Plan, Expand, Draw] {
            wire: 174,
            check: input(Site::Material, 99, "bark mature radius"),
            dial: bounded("material_mature_radius", "the metres of radius at which bark starts \
                to turn old; zero disables radius-based maturation", [0.015, 0.03]),
        },
        /// Metres. How much further the radius grows before the bark is wholly
        /// old; zero turns it at once.
        pub mature_span: f64 = "matureSpan" "m" Bounds::closed(0.0, 2.0) => [Plan, Expand, Draw] {
            wire: 175,
            check: input(Site::Material, 100, "bark mature span"),
            applies: "`matureRadius` zero",
            dial: bounded("material_mature_span", "the metres more of radius over which bark \
                turns wholly old", [0.015, 0.03]),
        },
        /// Metres. The height above the tree's foot where lower-bole mature
        /// bark starts giving way to upper bark (`bark` colour and
        /// `furrowStrength`); zero disables height-graded bark maturation.
        pub upper_bark_height: f64 = "upperBarkHeight" "m"
            Bounds::closed(0.0, 100.0) => [Plan, Expand, Draw] {
            wire: 381,
            check: input(Site::Material, 111, "upper bark height"),
            dial: bounded("material_upper_bark_height", "the metres above the foot where \
                lower-bole mature bark starts giving way to upper bark; zero leaves bark \
                maturation radius-only", [0.5, 1.0]),
        },
        /// Metres. How much higher along the trunk mature bark fades out over
        /// before wood takes the upper bark wholly; zero turns it at once.
        pub upper_bark_span: f64 = "upperBarkSpan" "m"
            Bounds::closed(0.0, 100.0) => [Plan, Expand, Draw] {
            wire: 382,
            check: input(Site::Material, 112, "upper bark span"),
            applies: "`upperBarkHeight` zero",
            dial: bounded("material_upper_bark_span", "the metres above upperBarkHeight over \
                which lower-bole mature bark fades out into upper bark", [0.5, 1.0]),
        },
        /// The colour of a leaf's upper face, a linear reflectance per
        /// channel, not a display (sRGB) value. A dark broadleaf face is a few
        /// hundredths (the beech 0.021/0.016/0.007, the oak 0.021/0.048/0.021);
        /// shipped faces run 0.007 to 0.19. Raising a channel pushes the sunlit
        /// face toward it.
        pub leaf_front_red: f64 = "leafFrontRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 83,
            check: input(Site::Material, 81, "leaf front red"),
            dial: bounded("material_leaf_front_red", "the red in the colour of a leaf's upper \
                face", [0.02, 0.04]).span([0.0, 0.141]),
        },
        /// The green channel of `leaf_front_red`.
        pub leaf_front_green: f64 = "leafFrontGreen" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 84,
            check: input(Site::Material, 82, "leaf front green"),
            dial: bounded("material_leaf_front_green", "the green in the colour of a leaf's \
                upper face", [0.15, 0.3]),
        },
        /// The blue channel of `leaf_front_red`.
        pub leaf_front_blue: f64 = "leafFrontBlue" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 85,
            check: input(Site::Material, 83, "leaf front blue"),
            dial: bounded("material_leaf_front_blue", "the blue in the colour of a leaf's upper \
                face", [0.015, 0.03]).span([0.0, 0.082]),
        },
        /// The colour of a leaf's underside, a linear reflectance per channel on
        /// the upper face's scale (shipped: 0.011 to 0.28), shown wherever the
        /// eye sees the back of a blade. Raising a channel pushes that face
        /// toward it.
        pub leaf_back_red: f64 = "leafBackRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 86,
            check: input(Site::Material, 84, "leaf back red"),
            dial: bounded("material_leaf_back_red", "the red in the colour of a leaf's underside",
                [0.15, 0.3]),
        },
        /// The green channel of `leaf_back_red`.
        pub leaf_back_green: f64 = "leafBackGreen" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 87,
            check: input(Site::Material, 85, "leaf back green"),
            dial: bounded("material_leaf_back_green", "the green in the colour of a leaf's \
                underside", [0.025, 0.05]).span([0.1525, 0.3225]),
        },
        /// The blue channel of `leaf_back_red`.
        pub leaf_back_blue: f64 = "leafBackBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 88,
            check: input(Site::Material, 86, "leaf back blue"),
            dial: bounded("material_leaf_back_blue", "the blue in the colour of a leaf's \
                underside", [0.025, 0.05]).span([0.03, 0.19]),
        },
        /// The colour a leaf turns as it dies, a linear reflectance per channel
        /// on the leaf faces' scale, both faces alike: the dead fronds a
        /// rosette keeps below its living crown, and a leaf colouring in
        /// autumn before it falls (fn-270 R5c), which a tree drawn within its
        /// year moves toward. Raising a channel pushes either toward it.
        pub leaf_dead_red: f64 = "leafDeadRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 89,
            check: input(Site::Material, 87, "leaf dead red"),
            applies: "no dead frond (`canopy.skirtFronds` zero) and no leaf that falls",
            dial: bounded("material_leaf_dead_red", "the red in the colour a leaf turns as it \
                dies", [0.05, 0.1]),
        },
        /// The green channel of `leaf_dead_red`.
        pub leaf_dead_green: f64 = "leafDeadGreen" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 90,
            check: input(Site::Material, 88, "leaf dead green"),
            applies: "no dead frond (`canopy.skirtFronds` zero) and no leaf that falls",
            dial: bounded("material_leaf_dead_green", "the green in the colour a leaf turns as \
                it dies", [0.05, 0.1]),
        },
        /// The blue channel of `leaf_dead_red`.
        pub leaf_dead_blue: f64 = "leafDeadBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 91,
            check: input(Site::Material, 89, "leaf dead blue"),
            applies: "no dead frond (`canopy.skirtFronds` zero) and no leaf that falls",
            dial: bounded("material_leaf_dead_blue", "the blue in the colour a leaf turns as it \
                dies", [0.05, 0.1]),
        },
        /// The colour of a petal's upper face, a linear albedo per channel, the
        /// same quantity as the leaf faces' and not a display (sRGB) value
        /// (fn-216, fn-234): the flowers' own, drawn by the leaf shader, and
        /// the colour the petal passes when lit from behind. A white petal is
        /// about 0.8 a channel and a gold one about 0.85/0.65/0.1.
        pub bloom_front_red: f64 = "bloomFrontRed" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 192,
            check: input(Site::Material, 101, "bloom front red"),
            applies: "no flowering",
            dial: crate::catalogue::FLOWERS,
        },
        /// The green channel of `bloom_front_red`.
        pub bloom_front_green: f64 = "bloomFrontGreen" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 193,
            check: input(Site::Material, 102, "bloom front green"),
            applies: "no flowering",
            dial: crate::catalogue::FLOWERS,
        },
        /// The blue channel of `bloom_front_red`.
        pub bloom_front_blue: f64 = "bloomFrontBlue" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 194,
            check: input(Site::Material, 103, "bloom front blue"),
            applies: "no flowering",
            dial: crate::catalogue::FLOWERS,
        },
        /// The colour of a petal's underside, a linear albedo per channel as
        /// `bloom_front_red` is (fn-216): the flowers' own, drawn by the leaf
        /// shader.
        pub bloom_back_red: f64 = "bloomBackRed" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 195,
            check: input(Site::Material, 104, "bloom back red"),
            applies: "no flowering",
            dial: crate::catalogue::FLOWERS,
        },
        /// The green channel of `bloom_back_red`.
        pub bloom_back_green: f64 = "bloomBackGreen" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 196,
            check: input(Site::Material, 105, "bloom back green"),
            applies: "no flowering",
            dial: crate::catalogue::FLOWERS,
        },
        /// The blue channel of `bloom_back_red`.
        pub bloom_back_blue: f64 = "bloomBackBlue" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 197,
            check: input(Site::Material, 106, "bloom back blue"),
            applies: "no flowering",
            dial: crate::catalogue::FLOWERS,
        },
        /// A floret's eye: the colour its petals turn toward at their base,
        /// a linear reflectance on the petals' scale, and the stamens' colour.
        pub bloom_eye_red: f64 = "bloomEyeRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 248,
            check: input(Site::Material, 107, "bloom eye red"),
            applies: "no flowering, or `bloomEyeShare` zero",
            dial: crate::catalogue::FLOWERS,
        },
        /// The green channel of `bloom_eye_red`.
        pub bloom_eye_green: f64 = "bloomEyeGreen" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 249,
            check: input(Site::Material, 108, "bloom eye green"),
            applies: "no flowering, or `bloomEyeShare` zero",
            dial: crate::catalogue::FLOWERS,
        },
        /// The blue channel of `bloom_eye_red`.
        pub bloom_eye_blue: f64 = "bloomEyeBlue" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 250,
            check: input(Site::Material, 109, "bloom eye blue"),
            applies: "no flowering, or `bloomEyeShare` zero",
            dial: crate::catalogue::FLOWERS,
        },
        /// How far up each petal from its base the eye reaches, as a share of
        /// the petal's length. Zero is no eye: the petal and its stamens are
        /// the petal's colour.
        pub bloom_eye_share: f64 = "bloomEyeShare" "share of the petal"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 251,
            check: input(Site::Material, 110, "bloom eye share"),
            applies: "no flowering",
            dial: crate::catalogue::FLOWERS,
        },
        /// The colour of a flower's stalk, and of the stalk several flowers
        /// share, a linear reflectance per channel on the petals' scale. A
        /// fruit hangs from the same stalk, so it keeps the colour.
        pub stalk_red: f64 = "stalkRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 456,
            check: input(Site::Material, 131, "stalk red"),
            applies: "no flowering, or `stalkShare` zero",
            dial: crate::catalogue::FLOWERS,
        },
        /// The green channel of `stalk_red`.
        pub stalk_green: f64 = "stalkGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 457,
            check: input(Site::Material, 132, "stalk green"),
            applies: "no flowering, or `stalkShare` zero",
            dial: crate::catalogue::FLOWERS,
        },
        /// The blue channel of `stalk_red`.
        pub stalk_blue: f64 = "stalkBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 458,
            check: input(Site::Material, 133, "stalk blue"),
            applies: "no flowering, or `stalkShare` zero",
            dial: crate::catalogue::FLOWERS,
        },
        /// The colour of the cup a stalk widens to under its flower, the calyx,
        /// a linear reflectance per channel as `stalk_red` is.
        pub cup_red: f64 = "cupRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 459,
            check: input(Site::Material, 134, "cup red"),
            applies: "no flowering, or `stalkShare` zero",
            dial: crate::catalogue::FLOWERS,
        },
        /// The green channel of `cup_red`.
        pub cup_green: f64 = "cupGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 460,
            check: input(Site::Material, 135, "cup green"),
            applies: "no flowering, or `stalkShare` zero",
            dial: crate::catalogue::FLOWERS,
        },
        /// The blue channel of `cup_red`.
        pub cup_blue: f64 = "cupBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 461,
            check: input(Site::Material, 136, "cup blue"),
            applies: "no flowering, or `stalkShare` zero",
            dial: crate::catalogue::FLOWERS,
        },
        /// How far a flower's stalk and its cup have turned from young wood's
        /// colour (`shoot_red`) to their own. At zero both are the shoot's.
        pub stalk_share: f64 = "stalkShare" "share" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 462,
            check: input(Site::Material, 137, "stalk share"),
            applies: "no flowering",
            dial: crate::catalogue::FLOWERS,
        },
        /// Individual differences in blade expansion and folding during growth.
        pub leaf_form_variation: f64 = "leafFormVariation" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 402,
            check: input(Site::Material, 113, "leaf form variation"),
            dial: bounded("material_leaf_form_variation", "how unevenly neighbouring blades expand, curve and fold as they grow", [0.1, 0.2]),
        },
        /// Pigment variation with leaf maturation and exposure to open sky.
        pub leaf_chroma_variation: f64 = "leafChromaVariation" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 403,
            check: input(Site::Material, 114, "leaf chroma variation"),
            dial: bounded("material_leaf_chroma_variation", "how strongly leaf age and exposure alter chlorophyll density and warmth", [0.1, 0.2]),
        },
        /// The hue offsets one leaf may take, as a fraction of the colour circle.
        pub hue_range_low: f64 = "hueRangeLow" "-" Bounds::closed(-0.5, 0.5) => [Draw] {
            wire: 92,
            check: input(Site::Material, 90, "leaf hue range low"),
            note: "Refused above `hueRangeHigh` (`leaf hue range`).",
            dial: tuned("material_hue_range_low", "the lowest hue offset one leaf may take, as a \
                share of the colour circle",
                [-0.5, 0.0], [0.0025, 0.005], "validated bound").span([-0.035, -0.015]),
        },
        /// The upper end of the hue offsets `hue_range_low` opens.
        pub hue_range_high: f64 = "hueRangeHigh" "-" Bounds::closed(-0.5, 0.5) => [Draw] {
            wire: 93,
            check: input(Site::Material, 91, "leaf hue range high"),
            note: "Refused below `hueRangeLow` (`leaf hue range`).",
            dial: tuned("material_hue_range_high", "the highest hue offset one leaf may take, as \
                a share of the colour circle",
                [0.0, 0.5], [0.0025, 0.005], "validated bound").span([0.015, 0.035]),
        },
        /// The brightness offsets one leaf may take, about no change at all.
        pub brightness_range_low: f64 = "brightnessRangeLow" "-"
            Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 94,
            check: input(Site::Material, 92, "leaf brightness range low"),
            note: "Refused above `brightnessRangeHigh` (`leaf brightness range`).",
            dial: tuned("material_brightness_range_low", "the lowest brightness offset one leaf \
                may take", [-1.0, 0.0], [0.015, 0.03], "validated bound").span([-0.175, -0.075]),
        },
        /// The upper end of the brightness offsets `brightness_range_low` opens.
        pub brightness_range_high: f64 = "brightnessRangeHigh" "-"
            Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 95,
            check: input(Site::Material, 93, "leaf brightness range high"),
            note: "Refused below `brightnessRangeLow` (`leaf brightness range`).",
            dial: tuned("material_brightness_range_high", "the highest brightness offset one \
                leaf may take", [0.0, 1.0], [0.015, 0.03], "validated bound").span([0.075, 0.175]),
        },
        /// How far a leaf deep inside the crown is darkened towards a shaded mass.
        pub interior_darkening: f64 = "interiorDarkening" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 96,
            check: input(Site::Material, 94, "leaf interior darkening"),
            dial: bounded("material_interior_darkening", "how far a leaf deep inside the crown \
                is darkened toward a shaded mass", [0.15, 0.3]),
        },
        /// Circumferential ridge spacing in metres; zero disables relief.
        pub ridge_scale: f64 = "ridgeScale" "m" Bounds::closed(0.0, 1.0) => [Plan, Expand, Draw] {
            wire: 97,
            check: input(Site::Material, 62, "bark ridge scale"),
            dial: bounded("material_ridge_scale", "the metres between the bark's circumferential \
                ridges; zero leaves no relief", [0.02, 0.04]).span([0.0, 0.12]),
        },
        /// Axial scale control in metres; spacing is bounded to 1.5–2 ridge widths.
        /// Larger ratios lengthen and deepen furrows; zero omits breaks.
        pub plate_scale: f64 = "plateScale" "m" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 98,
            check: input(Site::Material, 63, "bark plate scale"),
            applies: "`ridgeScale` zero",
            dial: bounded("material_plate_scale", "the axial scale of the bark's plates, in \
                metres; larger lengthens and deepens the furrows", [0.15, 0.3]),
        },
        /// Furrow width and depth together; zero leaves tightly packed scales.
        pub furrow_strength: f64 = "furrowStrength" "-" Bounds::closed(0.0, 1.0) => [Plan, Expand, Draw] {
            wire: 99,
            check: input(Site::Material, 64, "bark furrow strength"),
            applies: "`ridgeScale` zero",
            dial: bounded("material_furrow_strength", "the width and depth of the bark's furrows \
                together; at zero no furrow is cut at all, and any rise starts them", [0.15, 0.3]),
        },
        /// Roughness variation about the base value, clamped to 0..1.
        pub roughness_detail: f64 = "roughnessDetail" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 100,
            check: input(Site::Material, 65, "bark roughness detail"),
            dial: bounded("material_roughness_detail", "how far roughness varies about the \
                bark's base value", [0.15, 0.3]),
        },
        /// Secondary vein pairs per blade, continuously interpolated.
        pub vein_scale: f64 = "veinScale" "-" Bounds::closed(0.0, 32.0) => [Draw] {
            wire: 101,
            check: input(Site::Material, 66, "leaf vein scale"),
            dial: bounded("material_vein_scale", "secondary vein pairs per blade",
                [0.5, 1.0]).span([5.0, 9.0]),
        },
        /// How far the veins are lightened and the blade between them
        /// darkened. Raising it makes the venation read more sharply.
        pub vein_contrast: f64 = "veinContrast" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 102,
            check: input(Site::Material, 67, "leaf vein contrast"),
            dial: bounded("material_vein_contrast", "how far the veins are lightened against the \
                blade between them", [0.15, 0.3]),
        },
        /// How brightly a backlit leaf glows with the light that came through
        /// it. Raising it lifts that glow.
        pub transmission_strength: f64 = "transmissionStrength" "-"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 103,
            check: input(Site::Material, 68, "leaf transmission strength"),
            dial: bounded("material_transmission_strength", "how brightly a backlit leaf glows \
                with the light that came through it", [0.15, 0.3]),
        },
        /// Linear transmission tint, in 0..1 per channel.
        pub transmission_red: f64 = "transmissionRed" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 104,
            check: input(Site::Material, 69, "leaf transmission red"),
            applies: "`transmissionStrength` zero",
            dial: bounded("material_transmission_red", "the red in the tint of the light that \
                comes through a leaf", [0.15, 0.3]),
        },
        /// The green channel of `transmission_red`.
        pub transmission_green: f64 = "transmissionGreen" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 105,
            check: input(Site::Material, 70, "leaf transmission green"),
            applies: "`transmissionStrength` zero",
            dial: bounded("material_transmission_green", "the green in the tint of the light \
                that comes through a leaf", [0.15, 0.3]),
        },
        /// The blue channel of `transmission_red`.
        pub transmission_blue: f64 = "transmissionBlue" "reflectance"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 106,
            check: input(Site::Material, 71, "leaf transmission blue"),
            applies: "`transmissionStrength` zero",
            dial: bounded("material_transmission_blue", "the blue in the tint of the light that \
                comes through a leaf", [0.01, 0.02]).span([0.055, 0.115]),
        },
        /// Optical thickness: attenuation is exp(-thickness).
        pub thickness: f64 = "thickness" "-" Bounds::closed(0.0, 8.0) => [Draw] {
            wire: 107,
            check: input(Site::Material, 72, "leaf thickness"),
            applies: "`transmissionStrength` zero",
            dial: bounded("material_thickness", "the blade's optical thickness; what comes \
                through falls off with it", [1.0, 2.0]),
        },
        /// The tint carried by the floors of the bark's furrows, as an offset
        /// per channel, and how far it is laid over the bark colour there.
        pub fissure_red: f64 = "fissureRed" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 108,
            check: input(Site::Material, 0, "bark fissure red"),
            applies: "`fissureStrength` zero",
            dial: bounded("material_fissure_red", "the red in the tint carried by the floors of \
                the bark's furrows", [0.25, 0.5]),
        },
        /// The green channel of `fissure_red`.
        pub fissure_green: f64 = "fissureGreen" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 109,
            check: input(Site::Material, 1, "bark fissure green"),
            applies: "`fissureStrength` zero",
            dial: bounded("material_fissure_green", "the green in the tint carried by the floors \
                of the bark's furrows", [0.25, 0.5]),
        },
        /// The blue channel of `fissure_red`.
        pub fissure_blue: f64 = "fissureBlue" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 110,
            check: input(Site::Material, 2, "bark fissure blue"),
            applies: "`fissureStrength` zero",
            dial: bounded("material_fissure_blue", "the blue in the tint carried by the floors \
                of the bark's furrows", [0.25, 0.5]),
        },
        /// How far `fissure_red`'s tint is laid over the bark colour in the furrows.
        pub fissure_strength: f64 = "fissureStrength" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 111,
            check: input(Site::Material, 3, "bark fissure strength"),
            dial: bounded("material_fissure_strength", "how far the furrow tint is laid over the \
                bark colour; at zero the furrow tint is not laid on at all, and any rise starts \
                it", [0.15, 0.3]),
        },
        /// The tint carried by the crests of the bark's ridges, as an offset
        /// per channel, and how far it is laid over the bark colour there.
        pub crest_red: f64 = "crestRed" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 112,
            check: input(Site::Material, 4, "bark crest red"),
            applies: "`crestStrength` zero",
            dial: bounded("material_crest_red", "the red in the tint carried by the crests of \
                the bark's ridges", [0.025, 0.05]).span([-0.05, 0.15]),
        },
        /// The green channel of `crest_red`.
        pub crest_green: f64 = "crestGreen" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 113,
            check: input(Site::Material, 5, "bark crest green"),
            applies: "`crestStrength` zero",
            dial: bounded("material_crest_green", "the green in the tint carried by the crests \
                of the bark's ridges", [0.025, 0.05]).span([-0.05, 0.15]),
        },
        /// The blue channel of `crest_red`.
        pub crest_blue: f64 = "crestBlue" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 114,
            check: input(Site::Material, 6, "bark crest blue"),
            applies: "`crestStrength` zero",
            dial: bounded("material_crest_blue", "the blue in the tint carried by the crests of \
                the bark's ridges", [0.025, 0.05]).span([-0.05, 0.15]),
        },
        /// How far `crest_red`'s tint is laid over the bark colour on the crests.
        pub crest_strength: f64 = "crestStrength" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 115,
            check: input(Site::Material, 7, "bark crest strength"),
            dial: bounded("material_crest_strength", "how far the crest tint is laid over the \
                bark colour; at zero the crest tint is not laid on at all, and any rise starts \
                it", [0.15, 0.3]),
        },
        /// The size of the blotches in the bark's mottling, and how far they
        /// lighten and darken its colour. A scale of zero leaves none.
        pub bark_mottle_scale: f64 = "barkMottleScale" "-" Bounds::closed(0.0, 8.0) => [Draw] {
            wire: 116,
            check: input(Site::Material, 8, "bark mottle scale"),
            applies: "`barkMottleStrength` zero",
            dial: bounded("material_bark_mottle_scale", "the size of the blotches in the bark's \
                mottling; zero leaves none", [1.0, 2.0]),
        },
        /// How far the blotches `bark_mottle_scale` sizes lighten and darken the bark.
        pub bark_mottle_strength: f64 = "barkMottleStrength" "-"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 117,
            check: input(Site::Material, 9, "bark mottle strength"),
            applies: "`barkMottleScale` zero",
            dial: bounded("material_bark_mottle_strength", "how far that mottling lightens and \
                darkens the bark", [0.15, 0.3]),
        },
        /// How far the hollows of the bark - furrow floors and the sockets
        /// where a limb joins - are darkened. Raising it sinks them deeper.
        pub cavity_strength: f64 = "cavityStrength" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 118,
            check: input(Site::Material, 10, "bark cavity strength"),
            dial: bounded("material_cavity_strength", "how far the bark's hollows and the \
                sockets at a fork are darkened", [0.15, 0.3]),
        },
        /// The size of the blotches in a leaf's mottling, and how far they
        /// vary its colour. A scale of zero leaves none.
        pub blade_mottle_scale: f64 = "bladeMottleScale" "-" Bounds::closed(0.0, 32.0) => [Draw] {
            wire: 119,
            check: input(Site::Material, 11, "leaf blade mottle scale"),
            applies: "`bladeMottleStrength` zero",
            dial: bounded("material_blade_mottle_scale", "the size of the blotches in a leaf's \
                mottling; zero leaves none", [2.0, 4.0]).span([0.0, 12.0]),
        },
        /// How far the blotches `blade_mottle_scale` sizes vary a leaf's colour.
        pub blade_mottle_strength: f64 = "bladeMottleStrength" "-"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 120,
            check: input(Site::Material, 12, "leaf blade mottle strength"),
            applies: "`bladeMottleScale` zero",
            dial: bounded("material_blade_mottle_strength", "how far that mottling varies the \
                blade's colour", [0.15, 0.3]),
        },
        /// How wide a band along the leaf's edge takes the margin colour, as
        /// a share of the leaf set in leaf space, and what that colour is as
        /// an offset per channel. Raising the width broadens the rim around
        /// every leaf; a leaf under a pixel takes the band's area share.
        pub margin_width: f64 = "marginWidth" "-" Bounds::closed(0.0, 0.5) => [Draw] {
            wire: 121,
            check: input(Site::Material, 13, "leaf margin width"),
            dial: bounded("material_margin_width", "how wide a band along the leaf's edge takes \
                the margin tint", [0.1, 0.2]),
        },
        /// The margin colour's red channel, as an offset; `margin_width` sets its band.
        pub margin_red: f64 = "marginRed" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 122,
            check: input(Site::Material, 14, "leaf margin red"),
            applies: "`marginWidth` zero",
            dial: bounded("material_margin_red", "the red in the tint along a leaf's edge",
                [0.01, 0.02]).span([-0.015, 0.045]),
        },
        /// The margin colour's green channel, as an offset; `margin_width` sets its band.
        pub margin_green: f64 = "marginGreen" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 123,
            check: input(Site::Material, 15, "leaf margin green"),
            applies: "`marginWidth` zero",
            dial: bounded("material_margin_green", "the green in the tint along a leaf's edge",
                [0.015, 0.03]).span([-0.025, 0.075]),
        },
        /// The margin colour's blue channel, as an offset; `margin_width` sets its band.
        pub margin_blue: f64 = "marginBlue" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 124,
            check: input(Site::Material, 16, "leaf margin blue"),
            applies: "`marginWidth` zero",
            dial: bounded("material_margin_blue", "the blue in the tint along a leaf's edge",
                [0.0025, 0.005]).span([-0.005, 0.015]),
        },
        /// How tight the highlight on a leaf's upper face is. Raising it draws
        /// the glint into a smaller, glossier spot.
        pub cuticle_gloss: f64 = "cuticleGloss" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 125,
            check: input(Site::Material, 17, "leaf cuticle gloss"),
            dial: bounded("material_cuticle_gloss", "how tight the highlight on a leaf's upper \
                face is", [0.15, 0.3]),
        },
        /// Density of the felted hairs on a leaf's lower epidermis.
        pub leaf_back_pubescence: f64 = "leafBackPubescence" "share" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 432,
            check: input(Site::Material, 126, "leaf back pubescence"),
            dial: bounded("material_leaf_back_pubescence", "how strongly fine hairs silver the underside", [0.15, 0.3]),
        },
        /// How much of the sky is withheld from bark and leaves the deeper
        /// they sit in the crown. Raising it darkens the crown's interior.
        pub sky_occlusion_strength: f64 = "skyOcclusionStrength" "-"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 126,
            check: input(Site::Material, 18, "sky occlusion strength"),
            dial: bounded("material_sky_occlusion_strength", "how much of the sky is withheld \
                from bark and leaves deep in the crown", [0.15, 0.3]),
        },
        /// Circumferential size of one bark plate in metres, before girth scales
        /// it. Zero leaves the field the ridges it has always been.
        pub plate_cell_scale: f64 = "plateCellScale" "m" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 127,
            check: input(Site::Material, 19, "bark plate cell scale"),
            applies: "`ridgeScale` zero",
            dial: bounded("material_plate_cell_scale", "the metres across one bark plate, before \
                girth scales it; at zero the bark has no plates at all, and any rise switches \
                plates on", [0.02, 0.04]).span([0.0, 0.126]),
        },
        /// How much longer a plate runs than it is wide: nought is as long as it
        /// is wide, one is twice as long. The furrows between the plates are
        /// spaced by it along the wood, on bark that peels and bark that does not. On
        /// bark without ridges it still spaces the fine texture.
        pub plate_stretch: f64 = "plateStretch" "-" Bounds::closed(0.0, 16.0) => [Draw] {
            wire: 128,
            check: input(Site::Material, 20, "bark plate stretch"),
            applies: "",
            dial: bounded("material_plate_stretch", "how much longer a plate runs than it is \
                wide", [2.5, 5.0]),
        },
        /// How far a plate's face rises from its own edge towards its middle. At
        /// zero a plate's face lies flat, and any rise starts the doming.
        pub plate_dome: f64 = "plateDome" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 129,
            check: input(Site::Material, 21, "bark plate dome"),
            applies: "`plateCellScale` or `ridgeScale` zero",
            dial: bounded("material_plate_dome", "how far a plate's face rises from its edge \
                toward its middle; at zero a plate's face lies flat, and any rise starts the \
                doming", [0.15, 0.3]),
        },
        /// How far a plate's rim stands off the furrow it borders: the scale that
        /// lifts rather than the plate that sits flat. At zero a plate's rim lies
        /// flush with its furrow, and any rise starts the lift.
        pub plate_edge_lift: f64 = "plateEdgeLift" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 130,
            check: input(Site::Material, 22, "bark plate edge lift"),
            applies: "`plateCellScale` or `ridgeScale` zero",
            dial: bounded("material_plate_edge_lift", "how far a plate's rim stands off the \
                furrow it borders; at zero a plate's rim lies flush with its furrow, and any \
                rise starts the lift", [0.15, 0.3]),
        },
        /// How wide the flat floor of a furrow is cut, as a fraction of a plate's
        /// own width, so a bigger plate carries a wider furrow off one row. Zero
        /// leaves the hairline the network has always cut between two faces.
        pub plate_furrow_width: f64 = "plateFurrowWidth" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 131,
            check: input(Site::Material, 23, "bark plate furrow width"),
            applies: "`plateCellScale` or `ridgeScale` zero",
            dial: bounded("material_plate_furrow_width", "how wide the flat floor of a furrow is \
                cut, as a share of a plate's width", [0.15, 0.3]),
        },
        /// Blend from rounded plate edges to narrow chipped scales; independent of lichen/lenticel/peel.
        pub plate_edge_shape: f64 = "plateEdgeShape" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 132,
            check: input(Site::Material, 24, "bark plate edge shape"),
            dial: bounded("material_plate_edge_shape", "the blend from rounded plate edges to \
                narrow chipped scales; at zero every plate edge is rounded, and any rise starts \
                the chipping", [0.15, 0.3]),
        },
        /// How much of its own a plate keeps: how proud it stands, how it leans,
        /// and the value and cast it holds against its neighbours. At zero every
        /// plate stands and reads exactly like its neighbours, and any rise
        /// starts the difference.
        pub plate_identity: f64 = "plateIdentity" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 133,
            check: input(Site::Material, 25, "bark plate identity"),
            applies: "`plateCellScale` or `ridgeScale` zero",
            dial: bounded("material_plate_identity", "how much of its own a plate keeps against \
                its neighbours; at zero every plate stands and reads exactly like its \
                neighbours, and any rise starts the difference", [0.15, 0.3]),
        },
        /// How far a weathered face is greyed and tinted against a fresh furrow.
        /// At zero no face is weathered at all, and any rise starts the greying.
        pub weathering_strength: f64 = "weatheringStrength" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 134,
            check: input(Site::Material, 26, "bark weathering strength"),
            dial: bounded("material_weathering_strength", "how far a weathered face is greyed \
                against a fresh furrow; at zero no face is weathered at all, and any rise starts \
                the greying", [0.15, 0.3]),
        },
        /// The tint a weathered face takes, as an offset per channel; how far
        /// it is laid on is `weathering_strength` above.
        pub weathering_red: f64 = "weatheringRed" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 135,
            check: input(Site::Material, 27, "bark weathering red"),
            applies: "`weatheringStrength` zero",
            dial: bounded("material_weathering_red", "the red in the tint a weathered face takes",
                [0.005, 0.01]).span([-0.01125, 0.03375]),
        },
        /// The green channel of `weathering_red`.
        pub weathering_green: f64 = "weatheringGreen" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 136,
            check: input(Site::Material, 28, "bark weathering green"),
            applies: "`weatheringStrength` zero",
            dial: bounded("material_weathering_green", "the green in the tint a weathered face \
                takes", [0.01, 0.02]).span([-0.0175, 0.0525]),
        },
        /// The blue channel of `weathering_red`.
        pub weathering_blue: f64 = "weatheringBlue" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 137,
            check: input(Site::Material, 29, "bark weathering blue"),
            applies: "`weatheringStrength` zero",
            dial: bounded("material_weathering_blue", "the blue in the tint a weathered face \
                takes", [0.01, 0.02]).span([-0.014875, 0.044625]),
        },
        /// How far the side away from the sun and the foot of the trunk take a
        /// colour of their own - what damp growth would look like, not what it is.
        /// At zero the shaded side and the foot take no colour of their own, and
        /// any rise starts it.
        pub orientation_strength: f64 = "orientationStrength" "-"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 138,
            check: input(Site::Material, 30, "bark orientation strength"),
            dial: bounded("material_orientation_strength", "how far the shaded side and the foot \
                of the trunk take a colour of their own; at zero the shaded side and the foot \
                take no colour of their own, and any rise starts it", [0.15, 0.3]),
        },
        /// The tint that damp side takes, as an offset per channel; how far it
        /// is laid on is `orientation_strength` above.
        pub orientation_red: f64 = "orientationRed" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 139,
            check: input(Site::Material, 31, "bark orientation red"),
            applies: "`orientationStrength` zero",
            dial: bounded("material_orientation_red", "the red in the tint the shaded side and \
                the foot of the trunk take", [0.02, 0.04]).span([-0.093, 0.031]),
        },
        /// The green channel of `orientation_red`.
        pub orientation_green: f64 = "orientationGreen" "offset"
            Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 140,
            check: input(Site::Material, 32, "bark orientation green"),
            applies: "`orientationStrength` zero",
            dial: bounded("material_orientation_green", "the green in the tint the shaded side \
                and the foot of the trunk take", [0.01, 0.02]).span([-0.013, 0.039]),
        },
        /// The blue channel of `orientation_red`.
        pub orientation_blue: f64 = "orientationBlue" "offset" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 141,
            check: input(Site::Material, 33, "bark orientation blue"),
            applies: "`orientationStrength` zero",
            dial: bounded("material_orientation_blue", "the blue in the tint the shaded side and \
                the foot of the trunk take", [0.05, 0.1]).span([-0.23025, 0.07675]),
        },
        /// How far a furrow floor is darkened by its own crest standing between it
        /// and the sun. Zero leaves the sun on both sides of every furrow alike.
        pub directional_occlusion: f64 = "directionalOcclusion" "-"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 142,
            check: input(Site::Material, 34, "bark directional occlusion"),
            dial: bounded("material_directional_occlusion", "how far a furrow floor is darkened \
                by its own crest; at zero the sun falls on both sides of every furrow alike, and \
                any rise starts the shading", [0.15, 0.3]),
        },
        /// How far the relief is given depth beyond the shaded normal. At zero
        /// the relief is given no depth beyond that normal, and any rise starts
        /// it.
        pub depth_strength: f64 = "depthStrength" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 143,
            check: input(Site::Material, 35, "bark depth strength"),
            dial: bounded("material_depth_strength", "how far the bark's relief is given depth \
                beyond the shaded normal; at zero the relief is given no depth beyond the shaded \
                normal, and any rise starts it", [0.15, 0.3]),
        },
        /// How far a leaf is lit as part of its crown rather than as a lone card:
        /// its lighting normal bends from the blade's toward the crown's outward
        /// direction at its placement, so the sunward shell of the mass is lit
        /// whichever way its blades turn. Zero lights the blade alone.
        pub canopy_normal: f64 = "canopyNormal" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 144,
            check: input(Site::Material, 36, "leaf canopy normal"),
            dial: bounded("material_canopy_normal", "how far a leaf is lit as part of its crown \
                rather than as a lone card", [0.15, 0.3]),
        },
        /// How far the leaf's sunlight wraps past the terminator, as a fraction
        /// of a right angle's cosine; a face square to the sun takes what it
        /// always took. Zero is the plain cosine.
        pub light_wrap: f64 = "lightWrap" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 145,
            check: input(Site::Material, 37, "leaf light wrap"),
            dial: bounded("material_light_wrap", "how far a leaf's sunlight wraps past the \
                terminator", [0.15, 0.3]),
        },
        /// The share of the blade's transmission that leaves it diffusely, as a
        /// thin leaf's does, rather than on the forward lobe toward the sun; the
        /// diffuse share also carries the sky through the blade. Zero is the lobe.
        pub diffuse_transmission: f64 = "diffuseTransmission" "-"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 146,
            check: input(Site::Material, 38, "leaf diffuse transmission"),
            dial: bounded("material_diffuse_transmission", "the share of what comes through a \
                blade that leaves it diffusely", [0.15, 0.3]),
        },
        /// The cuticle's reflectance of the sky at normal incidence, rising to
        /// the whole sky at grazing by Schlick's Fresnel; zero reflects no sky.
        pub leaf_sheen: f64 = "leafSheen" "-" Bounds::closed(0.0, 0.5) => [Draw] {
            wire: 147,
            check: input(Site::Material, 39, "leaf sheen"),
            dial: bounded("material_leaf_sheen", "what the leaf's cuticle reflects of the sky \
                head-on", [0.1, 0.2]),
        },
        /// How strongly volumetric canopy sky occlusion darkens sheltered leaves
        /// - the sky over them, behind them and in their sheen - falling back to
        /// crown-radius attenuation on synthetic crowns without volumetric
        /// `sky_visibility`. Zero sees the sky through the mass.
        pub crown_shade: f64 = "crownShade" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 148,
            check: input(Site::Material, 40, "leaf crown shade"),
            dial: bounded("material_crown_shade", "how strongly canopy sky occlusion darkens \
                sheltered leaves", [0.15, 0.3]),
        },
        /// Smooth bark's lichen: the size in metres of the cells its patches are
        /// scattered over. Zero leaves no patch anywhere.
        pub lichen_scale: f64 = "lichenScale" "m" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 149,
            check: input(Site::Material, 41, "bark lichen scale"),
            applies: "`lichenStrength` zero",
            dial: bounded("material_lichen_scale", "the metres across the cells lichen patches \
                are scattered over", [0.01, 0.02]).span([0.0, 0.06]),
        },
        /// The share of those cells that hold a patch.
        pub lichen_coverage: f64 = "lichenCoverage" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 150,
            check: input(Site::Material, 42, "bark lichen coverage"),
            applies: "`lichenStrength` or `lichenScale` zero",
            dial: bounded("material_lichen_coverage", "the share of those cells that hold a \
                patch", [0.15, 0.3]),
        },
        /// A patch's own colour, a linear reflectance like the bark's.
        pub lichen_red: f64 = "lichenRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 151,
            check: input(Site::Material, 43, "bark lichen red"),
            applies: "`lichenStrength` or `lichenScale` zero",
            dial: bounded("material_lichen_red", "the red in a lichen patch's own colour",
                [0.15, 0.3]),
        },
        /// The green channel of `lichen_red`.
        pub lichen_green: f64 = "lichenGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 152,
            check: input(Site::Material, 44, "bark lichen green"),
            applies: "`lichenStrength` or `lichenScale` zero",
            dial: bounded("material_lichen_green", "the green in a lichen patch's own colour",
                [0.15, 0.3]),
        },
        /// The blue channel of `lichen_red`.
        pub lichen_blue: f64 = "lichenBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 153,
            check: input(Site::Material, 45, "bark lichen blue"),
            applies: "`lichenStrength` or `lichenScale` zero",
            dial: bounded("material_lichen_blue", "the blue in a lichen patch's own colour",
                [0.15, 0.3]),
        },
        /// How far a patch covers the bark with that colour.
        pub lichen_strength: f64 = "lichenStrength" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 154,
            check: input(Site::Material, 46, "bark lichen strength"),
            applies: "`lichenScale` zero",
            note: "Above zero, with `lichenScale`, it compiles the smooth-bark wood pipeline \
                (`telperion-render` `wood.rs`).",
            dial: bounded("material_lichen_strength", "how far a patch covers the bark with its \
                colour", [0.15, 0.3]),
        },
        /// How readily moss grows on this bark where the plant lives: 0 is none
        /// (a dry, sunny site, or bark that sheds), 0.5 a light green foot, 1 a
        /// thick cover (a damp, shaded site). A family that does not state it
        /// has 0.5. Moss keeps to the lower trunk and thickens on its shaded
        /// side, on upward faces and in the valleys between roots.
        pub bark_moss: f64 = "barkMoss" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 464,
            check: input(Site::Material, 138, "bark moss"),
            applies: "`barkRoughness` zero",
            dial: bounded("material_bark_moss", "how readily moss grows on this bark where the \
                plant lives", [0.15, 0.3]),
        },
        /// Rows of lenticel dashes per metre along the wood.
        pub lenticel_density: f64 = "lenticelDensity" "-" Bounds::closed(0.0, 400.0) => [Draw] {
            wire: 155,
            check: input(Site::Material, 47, "bark lenticel density"),
            applies: "`lenticelStrength` or `lenticelLength` zero",
            dial: bounded("material_lenticel_density", "rows of lenticel dashes per metre along \
                the wood", [5.0, 10.0]).span([0.0, 27.0]),
        },
        /// The longest dash across the wood, in metres; the shortest is under half.
        pub lenticel_length: f64 = "lenticelLength" "m" Bounds::closed(0.0, 0.5) => [Draw] {
            wire: 156,
            check: input(Site::Material, 48, "bark lenticel length"),
            applies: "`lenticelStrength` zero",
            dial: bounded("material_lenticel_length", "the longest lenticel dash across the \
                wood, in metres", [0.1, 0.2]),
        },
        /// How far a dash shows: its tint, and the shallow groove it cuts.
        pub lenticel_strength: f64 = "lenticelStrength" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 157,
            check: input(Site::Material, 49, "bark lenticel strength"),
            applies: "`lenticelLength` zero",
            note: "Above zero, with `lenticelLength`, it compiles the smooth-bark wood pipeline \
                (`telperion-render` `wood.rs`).",
            dial: bounded("material_lenticel_strength", "how far a lenticel dash shows",
                [0.15, 0.3]),
        },
        /// A dash's value against the bark it marks: -1 is black, 0 no change.
        pub lenticel_tint: f64 = "lenticelTint" "-" Bounds::closed(-1.0, 1.0) => [Draw] {
            wire: 158,
            check: input(Site::Material, 50, "bark lenticel tint"),
            applies: "`lenticelStrength` or `lenticelLength` zero",
            dial: bounded("material_lenticel_tint", "a lenticel dash's value against the bark it \
                marks", [0.25, 0.5]),
        },
        /// How far the plate network's strips curl away: they stretch across the
        /// wood into bands, lift at their lower edge, and this share of them has
        /// peeled off to show the inner bark. What `bark_shedding` sheds takes the
        /// strips' place, as paper that lifts by this much; at zero the skin is
        /// not papery and it comes off in flakes.
        pub peel_curl: f64 = "peelCurl" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 159,
            check: input(Site::Material, 51, "bark peel curl"),
            applies: "`ridgeScale` zero",
            note: "Above zero it compiles the smooth-bark wood pipeline (`telperion-render` \
                `wood.rs`).",
            dial: bounded("material_peel_curl", "the share of the bark's strips that have peeled \
                away; at zero no strip has peeled at all, and any rise switches the peel on",
                [0.15, 0.3]),
        },
        /// The inner bark a peeled strip leaves showing, a linear reflectance
        /// like the bark's.
        pub peel_red: f64 = "peelRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 160,
            check: input(Site::Material, 52, "bark peel red"),
            applies: "`peelCurl` and `barkShedding` zero, or `peelCurl` and `plateCellScale` zero, or `ridgeScale` zero",
            dial: bounded("material_peel_red", "the red in the inner bark a peeled strip shows",
                [0.15, 0.3]),
        },
        /// The green channel of `peel_red`.
        pub peel_green: f64 = "peelGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 161,
            check: input(Site::Material, 53, "bark peel green"),
            applies: "`peelCurl` and `barkShedding` zero, or `peelCurl` and `plateCellScale` zero, or `ridgeScale` zero",
            dial: bounded("material_peel_green", "the green in the inner bark a peeled strip \
                shows", [0.15, 0.3]),
        },
        /// The blue channel of `peel_red`.
        pub peel_blue: f64 = "peelBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 162,
            check: input(Site::Material, 54, "bark peel blue"),
            applies: "`peelCurl` and `barkShedding` zero, or `peelCurl` and `plateCellScale` zero, or `ridgeScale` zero",
            dial: bounded("material_peel_blue", "the blue in the inner bark a peeled strip shows",
                [0.15, 0.3]),
        },
        /// Linear red reflectance of exposed inner periderm/cork tissue along
        /// deep unweathered fissure walls and fresh cross-cracks.
        pub inner_bark_red: f64 = "innerBarkRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 448,
            check: input(Site::Material, 127, "inner bark red"),
            applies: "`innerBarkExposure` zero",
            dial: bounded("material_inner_bark_red", "the red in the inner periderm exposed along deep fissure walls",
                [0.1, 0.2]),
        },
        /// Linear green reflectance of exposed inner periderm/cork tissue.
        pub inner_bark_green: f64 = "innerBarkGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 449,
            check: input(Site::Material, 128, "inner bark green"),
            applies: "`innerBarkExposure` zero",
            dial: bounded("material_inner_bark_green", "the green in the inner periderm exposed along deep fissure walls",
                [0.1, 0.2]),
        },
        /// Linear blue reflectance of exposed inner periderm/cork tissue.
        pub inner_bark_blue: f64 = "innerBarkBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 450,
            check: input(Site::Material, 129, "inner bark blue"),
            applies: "`innerBarkExposure` zero",
            dial: bounded("material_inner_bark_blue", "the blue in the inner periderm exposed along deep fissure walls",
                [0.1, 0.2]),
        },
        /// How strongly deep unweathered fissure walls and fresh cross-cracks
        /// expose inner periderm/cork tissue; zero leaves inner stratification dormant.
        pub inner_bark_exposure: f64 = "innerBarkExposure" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 451,
            check: input(Site::Material, 130, "inner bark exposure"),
            dial: bounded("material_inner_bark_exposure", "how strongly deep fissure walls reveal inner periderm tissue",
                [0.15, 0.3]),
        },
        /// The share of the outer bark that is sheets of long phloem fibre. Such bark
        /// tears along the grain as the stem swells and comes off in long flat strips
        /// that lift at an edge, where bark without it breaks into plates. It tears less
        /// the more the bark is a thin papery skin, with lenticels or peeling curls: that
        /// has no fibrous layer under it.
        pub bark_fibre: f64 = "barkFibre" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 466,
            check: input(Site::Material, 139, "bark fibre"),
            applies: "`ridgeScale` zero, or bark that is all lenticels (`lenticelStrength`) or papery peel (`peelCurl`)",
            dial: bounded("material_bark_fibre", "the share of long fibres in the outer bark, which tears it into strips",
                [0.2, 0.4]),
        },
        /// How readily the outer bark lets go where the stem has stretched it and it
        /// has aged. It comes off in whole flakes, each in a year of its own, and the
        /// older a bare patch is, the darker it is. A skin that curls (`peel_curl`)
        /// is shed as paper. Where furrows cut bark that sheds and does not curl, their
        /// walls show the thin layers the flakes come from.
        pub bark_shedding: f64 = "barkShedding" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 417,
            check: input(Site::Material, 119, "bark shedding"),
            applies: "`ridgeScale` or `plateCellScale` zero, or wood too thin for plates",
            dial: bounded("material_bark_shedding", "how readily the outer bark lets go, in flakes of different years", [0.1, 0.2]),
        },
        /// Red reflectance of exposed bark during early oxidation.
        pub peel_early_red: f64 = "peelEarlyRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 418,
            check: input(Site::Material, 120, "bark peel early red"),
            applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates",
            dial: bounded("material_peel_early_red", "red reflectance of exposed bark during early oxidation", [0.1, 0.2]),
        },
        /// Green reflectance of exposed bark during early oxidation.
        pub peel_early_green: f64 = "peelEarlyGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 419,
            check: input(Site::Material, 121, "bark peel early green"),
            applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates",
            dial: bounded("material_peel_early_green", "green reflectance of exposed bark during early oxidation", [0.1, 0.2]),
        },
        /// Blue reflectance of exposed bark during early oxidation.
        pub peel_early_blue: f64 = "peelEarlyBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 420,
            check: input(Site::Material, 122, "bark peel early blue"),
            applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates",
            dial: bounded("material_peel_early_blue", "blue reflectance of exposed bark during early oxidation", [0.1, 0.2]),
        },
        /// Red reflectance of exposed bark during late oxidation.
        pub peel_late_red: f64 = "peelLateRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 421,
            check: input(Site::Material, 123, "bark peel late red"),
            applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates",
            dial: bounded("material_peel_late_red", "red reflectance of exposed bark during late oxidation", [0.1, 0.2]),
        },
        /// Green reflectance of exposed bark during late oxidation.
        pub peel_late_green: f64 = "peelLateGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 422,
            check: input(Site::Material, 124, "bark peel late green"),
            applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates",
            dial: bounded("material_peel_late_green", "green reflectance of exposed bark during late oxidation", [0.1, 0.2]),
        },
        /// Blue reflectance of exposed bark during late oxidation.
        pub peel_late_blue: f64 = "peelLateBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 423,
            check: input(Site::Material, 125, "bark peel late blue"),
            applies: "`barkShedding` zero, or `ridgeScale` or `plateCellScale` zero, or wood too thin for plates",
            dial: bounded("material_peel_late_blue", "blue reflectance of exposed bark during late oxidation", [0.1, 0.2]),
        },
        /// How much of the sky and of what passes through the blade a leaf loses
        /// to the leaves of its own lobe standing over it, read from the crown's
        /// own placements rather than from one smooth ellipsoid: a lobe's face is
        /// lit and what hangs under it falls into its shade. Zero sees none of it.
        pub lobe_shade: f64 = "lobeShade" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 163,
            check: input(Site::Material, 55, "leaf lobe shade"),
            dial: bounded("material_lobe_shade", "how much a leaf loses to the leaves of its own \
                lobe standing over it", [0.15, 0.3]),
        },
        /// What the bark mirrors of the sun at normal incidence, the foot of its
        /// one highlight by Schlick's Fresnel: 0.04 is a dielectric. What the
        /// highlight mirrors is taken from the diffuse; zero mirrors none.
        pub bark_reflectance: f64 = "barkReflectance" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 164,
            check: input(Site::Material, 56, "bark reflectance"),
            dial: bounded("material_bark_reflectance", "what the bark mirrors of the sun head-on",
                [0.15, 0.3]),
        },
        /// The same for the cuticle on the blade's front face; the highlight's
        /// width follows `cuticle_gloss`.
        pub leaf_reflectance: f64 = "leafReflectance" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 165,
            check: input(Site::Material, 57, "leaf reflectance"),
            dial: bounded("material_leaf_reflectance", "what a leaf's cuticle mirrors of the sun \
                head-on", [0.15, 0.3]),
        },
        /// A grain below the relief: the size in metres of its cells. Zero
        /// leaves the bark smooth between the relief's features.
        pub bark_grain_scale: f64 = "barkGrainScale" "m" Bounds::closed(0.0, 0.05) => [Draw] {
            wire: 166,
            check: input(Site::Material, 58, "bark grain scale"),
            applies: "`barkGrainStrength` zero",
            dial: bounded("material_bark_grain_scale", "the metres across the cells of the grain \
                below the bark's relief", [0.0005, 0.001]).span([0.0, 0.003]),
        },
        /// How far the grain varies the bark's colour and tilts its normal.
        pub bark_grain_strength: f64 = "barkGrainStrength" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 167,
            check: input(Site::Material, 59, "bark grain strength"),
            applies: "`barkGrainScale` zero",
            dial: bounded("material_bark_grain_strength", "how far that grain varies the bark's \
                colour and tilts its normal", [0.15, 0.3]),
        },
        /// The blade's cell grain, in cells per blade length; zero is none.
        pub blade_grain_scale: f64 = "bladeGrainScale" "-" Bounds::closed(0.0, 256.0) => [Draw] {
            wire: 168,
            check: input(Site::Material, 60, "leaf blade grain scale"),
            applies: "`bladeGrainStrength` zero",
            dial: bounded("material_blade_grain_scale", "the blade's cell grain, in cells per \
                blade length", [20.0, 40.0]).span([0.0, 135.0]),
        },
        /// How far that grain varies the blade's colour and tilts its normal.
        pub blade_grain_strength: f64 = "bladeGrainStrength" "-"
            Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 169,
            check: input(Site::Material, 61, "leaf blade grain strength"),
            applies: "`bladeGrainScale` zero",
            dial: bounded("material_blade_grain_strength", "how far that grain varies the \
                blade's colour and tilts its normal", [0.15, 0.3]),
        },
        /// The living outer wood where a saw went through it, freshly cut.
        pub sapwood_red: f64 = "sapwoodRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 467,
            check: input(Site::Material, 140, "sapwood red"),
            applies: "no cut",
            dial: crate::catalogue::CUT,
        },
        /// The green channel of `sapwood_red`.
        pub sapwood_green: f64 = "sapwoodGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 468,
            check: input(Site::Material, 141, "sapwood green"),
            applies: "no cut",
            dial: crate::catalogue::CUT,
        },
        /// The blue channel of `sapwood_red`.
        pub sapwood_blue: f64 = "sapwoodBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 469,
            check: input(Site::Material, 142, "sapwood blue"),
            applies: "no cut",
            dial: crate::catalogue::CUT,
        },
        /// The dead inner wood, inside the sapwood the tree kept alive when it was
        /// cut. A species that forms no coloured
        /// heart has the sapwood's colour here.
        pub heartwood_red: f64 = "heartwoodRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 470,
            check: input(Site::Material, 143, "heartwood red"),
            applies: "no cut, or all of it sapwood",
            dial: crate::catalogue::CUT,
        },
        /// The green channel of `heartwood_red`.
        pub heartwood_green: f64 = "heartwoodGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 471,
            check: input(Site::Material, 144, "heartwood green"),
            applies: "no cut, or all of it sapwood",
            dial: crate::catalogue::CUT,
        },
        /// The blue channel of `heartwood_red`.
        pub heartwood_blue: f64 = "heartwoodBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 472,
            check: input(Site::Material, 145, "heartwood blue"),
            applies: "no cut, or all of it sapwood",
            dial: crate::catalogue::CUT,
        },
        /// How much darker the wood a year ends with is than the rest of its ring.
        /// At zero the rings do not show.
        pub latewood_darkness: f64 = "latewoodDarkness" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 473,
            check: input(Site::Material, 146, "latewood darkness"),
            applies: "no cut",
            dial: crate::catalogue::CUT,
        },
        /// The share of each ring that is latewood.
        pub latewood_share: f64 = "latewoodShare" "share" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 474,
            check: input(Site::Material, 147, "latewood share"),
            applies: "no cut, or `latewoodDarkness` zero",
            dial: crate::catalogue::CUT,
        },
        /// How far the wide vessels stand together where each ring begins: 0 in
        /// diffuse-porous wood and conifers, 1 in ring-porous wood.
        pub ring_pores: f64 = "ringPores" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 475,
            check: input(Site::Material, 148, "ring pores"),
            applies: "no cut",
            dial: crate::catalogue::CUT,
        },
        /// How plainly the rays show as pale lines from pith to bark.
        pub wood_rays: f64 = "woodRays" "-" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 476,
            check: input(Site::Material, 149, "wood rays"),
            applies: "no cut",
            dial: crate::catalogue::CUT,
        },
        /// The pith's radius.
        pub pith_radius: f64 = "pithRadius" "m" Bounds::closed(0.0, 0.05) => [Draw] {
            wire: 477,
            check: input(Site::Material, 150, "pith radius"),
            applies: "no cut",
            dial: crate::catalogue::CUT,
        },
        /// The living inner bark, which rings the wood on a fresh cut.
        pub bast_red: f64 = "bastRed" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 478,
            check: input(Site::Material, 151, "bast red"),
            applies: "no cut, or `cutBarkShare` zero",
            dial: crate::catalogue::CUT,
        },
        /// The green channel of `bast_red`.
        pub bast_green: f64 = "bastGreen" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 479,
            check: input(Site::Material, 152, "bast green"),
            applies: "no cut, or `cutBarkShare` zero",
            dial: crate::catalogue::CUT,
        },
        /// The blue channel of `bast_red`.
        pub bast_blue: f64 = "bastBlue" "reflectance" Bounds::closed(0.0, 1.0) => [Draw] {
            wire: 489,
            check: input(Site::Material, 153, "bast blue"),
            applies: "no cut, or `cutBarkShare` zero",
            dial: crate::catalogue::CUT,
        },
        /// The bark's share of the radius on a cut.
        pub cut_bark_share: f64 = "cutBarkShare" "share" Bounds::closed(0.0, 0.5) => [Draw] {
            wire: 490,
            check: input(Site::Material, 154, "cut bark share"),
            applies: "no cut",
            dial: crate::catalogue::CUT,
        },
    }
}
impl Default for MaterialParams {
    /// A mid-brown bark under a mid-green blade, paler underneath, varying a
    /// little. Neither a species nor a look: the row every family starts from.
    fn default() -> Self {
        Self {
            bark_red: 0.147,
            bark_green: 0.105,
            bark_blue: 0.068,
            bark_roughness: 0.8,
            // Young wood the colour of the bark, and none of it young.
            shoot_red: 0.147,
            shoot_green: 0.105,
            shoot_blue: 0.068,
            shoot_radius: 0.0,
            // Old bark the colour and furrow of the bark, and none of it old.
            mature_red: 0.147,
            mature_green: 0.105,
            mature_blue: 0.068,
            mature_furrow_strength: 1.0,
            mature_radius: 0.0,
            mature_span: 0.0,
            upper_bark_height: 0.0,
            upper_bark_span: 0.0,
            leaf_front_red: 0.068,
            leaf_front_green: 0.195,
            leaf_front_blue: 0.036,
            leaf_back_red: 0.105,
            leaf_back_green: 0.240,
            leaf_back_blue: 0.070,
            // A dry grey-brown, drawn only where a canopy keeps a skirt.
            leaf_dead_red: 0.30,
            leaf_dead_green: 0.25,
            leaf_dead_blue: 0.18,
            bloom_front_red: 0.82,
            bloom_front_green: 0.8,
            bloom_front_blue: 0.74,
            bloom_back_red: 0.72,
            bloom_back_green: 0.72,
            bloom_back_blue: 0.64,
            bloom_eye_red: 0.12,
            bloom_eye_green: 0.1,
            bloom_eye_blue: 0.02,
            fruit_red: 0.55,
            fruit_green: 0.06,
            fruit_blue: 0.02,
            fruit_roughness: 0.45,
            bloom_eye_share: 0.0,
            // A green stalk and a reddish cup, and neither turned from the shoot.
            stalk_red: 0.24,
            stalk_green: 0.27,
            stalk_blue: 0.09,
            cup_red: 0.26,
            cup_green: 0.07,
            cup_blue: 0.05,
            stalk_share: 0.0,
            leaf_form_variation: 0.0,
            leaf_chroma_variation: 0.0,
            hue_range_low: -0.03,
            hue_range_high: 0.03,
            brightness_range_low: -0.12,
            brightness_range_high: 0.12,
            interior_darkening: 0.5,
            ridge_scale: 0.0,
            plate_scale: 0.0,
            furrow_strength: 1.0,
            roughness_detail: 0.0,
            vein_scale: 8.0,
            vein_contrast: 0.0,
            transmission_strength: 0.0,
            transmission_red: 0.3,
            transmission_green: 0.6,
            transmission_blue: 0.1,
            thickness: 1.0,
            fissure_red: 0.0,
            fissure_green: 0.0,
            fissure_blue: 0.0,
            fissure_strength: 0.0,
            crest_red: 0.0,
            crest_green: 0.0,
            crest_blue: 0.0,
            crest_strength: 0.0,
            bark_mottle_scale: 0.0,
            bark_mottle_strength: 0.0,
            cavity_strength: 0.0,
            blade_mottle_scale: 0.0,
            blade_mottle_strength: 0.0,
            margin_width: 0.0,
            margin_red: 0.0,
            margin_green: 0.0,
            margin_blue: 0.0,
            cuticle_gloss: 0.0,
            leaf_back_pubescence: 0.0,
            sky_occlusion_strength: 0.0,
            plate_cell_scale: 0.0,
            plate_stretch: 3.44,
            plate_dome: 0.0,
            plate_edge_lift: 0.0,
            plate_furrow_width: 0.0,
            plate_edge_shape: 0.0,
            plate_identity: 0.0,
            weathering_strength: 0.0,
            weathering_red: 0.0,
            weathering_green: 0.0,
            weathering_blue: 0.0,
            orientation_strength: 0.0,
            orientation_red: 0.0,
            orientation_green: 0.0,
            orientation_blue: 0.0,
            directional_occlusion: 0.0,
            depth_strength: 0.0,
            canopy_normal: 0.0,
            light_wrap: 0.0,
            diffuse_transmission: 0.0,
            leaf_sheen: 0.0,
            crown_shade: 0.0,
            lichen_scale: 0.0,
            lichen_coverage: 0.0,
            lichen_red: 0.0,
            lichen_green: 0.0,
            lichen_blue: 0.0,
            lichen_strength: 0.0,
            // The light green foot every bark had before the row.
            bark_moss: 0.5,
            lenticel_density: 0.0,
            lenticel_length: 0.0,
            lenticel_strength: 0.0,
            lenticel_tint: 0.0,
            peel_curl: 0.0,
            peel_red: 0.0,
            peel_green: 0.0,
            peel_blue: 0.0,
            inner_bark_red: 0.0,
            inner_bark_green: 0.0,
            inner_bark_blue: 0.0,
            inner_bark_exposure: 0.0,
            bark_fibre: 0.0,
            bark_shedding: 0.0,
            peel_early_red: 0.0,
            peel_early_green: 0.0,
            peel_early_blue: 0.0,
            peel_late_red: 0.0,
            peel_late_green: 0.0,
            peel_late_blue: 0.0,
            lobe_shade: 0.0,
            bark_reflectance: 0.04,
            leaf_reflectance: 0.04,
            bark_grain_scale: 0.0,
            bark_grain_strength: 0.0,
            blade_grain_scale: 0.0,
            blade_grain_strength: 0.0,
            // Pale wood with a faint year line, no heart and no pores.
            sapwood_red: 0.64,
            sapwood_green: 0.43,
            sapwood_blue: 0.265,
            heartwood_red: 0.64,
            heartwood_green: 0.43,
            heartwood_blue: 0.265,
            latewood_darkness: 0.3,
            latewood_share: 0.2,
            ring_pores: 0.0,
            wood_rays: 0.0,
            pith_radius: 0.002,
            bast_red: 0.15,
            bast_green: 0.065,
            bast_blue: 0.03,
            cut_bark_share: 0.05,
        }
    }
}
