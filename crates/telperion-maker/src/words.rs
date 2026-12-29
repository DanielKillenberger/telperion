//! The words a fault is told in, and what a maker means by them.

/// Words that tell nothing about a tree.
const EMPTY: &str =
    "a an and are as at be but by for from has have in is it its less more much not \
    of on or so than that the there they this to too very we with where while should real ours \
    tree trees row value";
/// General words of a plant's form that mean one thing to a maker, not names
/// of rows.
pub const SAME: [&[&str]; 20] = [
    &["lobed", "clump", "tufted", "secondary", "axil"],
    &["scar", "ring", "bases", "boot", "retained", "stub"],
    &[
        "splay",
        "radiate",
        "radial",
        "comb",
        "feather",
        "bristle",
        "bottlebrush",
        "spray",
    ],
    &[
        "panicle",
        "raceme",
        "spike",
        "catkin",
        "candle",
        "cone",
        "cluster",
        "umbel",
        "head",
        "inflorescence",
        "axis",
        "florets",
        "spread",
    ],
    &[
        "round", "narrow", "broad", "width", "slender", "widest", "tip", "oval", "heart", "base",
    ],
    &["leader", "apical", "trunk", "stem"],
    &["few", "many", "number", "buds", "readiness"],
    &["limb", "bough", "branch", "lateral", "side"],
    &["fork", "divide", "codominant", "sympodial"],
    &["hang", "droop", "pendulous", "weep", "sag"],
    &[
        "crooked", "wander", "winding", "straight", "wriggle", "bend",
    ],
    &[
        "even",
        "regular",
        "uniform",
        "variation",
        "irregular",
        "alike",
        "wander",
        "copy",
    ],
    &[
        "dense",
        "density",
        "sparse",
        "thin",
        "full",
        "open",
        "internode",
        "station",
    ],
    &[
        "bark", "furrow", "ridge", "plate", "fissure", "strip", "crack", "groove", "relief",
        "rough", "smooth",
    ],
    &[
        "foot", "flare", "buttress", "root", "lateral", "collar", "surface",
    ],
    &[
        "steep",
        "upright",
        "erect",
        "angle",
        "level",
        "pitch",
        "insertion",
    ],
    &["shrub", "stool", "basal", "basitony", "multistem"],
    &["bare", "clear", "shed", "shade"],
    &["tier", "whorl", "layer", "storey"],
    &["dark", "pale", "bright", "colour", "color", "reflectance"],
];

pub fn stem(word: &str) -> String {
    let word = word.to_lowercase();
    for end in ["ing", "ness", "ies", "es", "ed", "ly", "s"] {
        if let Some(root) = word.strip_suffix(end).filter(|r| r.len() > 3) {
            return root.to_string();
        }
    }
    word
}

/// The telling words of a text, `camelCase` taken apart.
pub fn words(text: &str) -> Vec<String> {
    let mut apart = String::new();
    for c in text.chars() {
        if c.is_uppercase() {
            apart.push(' ');
        }
        apart.push(if c.is_alphanumeric() { c } else { ' ' });
    }
    let empty = |w: &str| EMPTY.split_whitespace().any(|e| e == w.to_lowercase());
    (apart.split_whitespace())
        .filter(|w| w.len() > 2 && !empty(w))
        .map(stem)
        .collect()
}

const LIMBS: &[&str] = &["limb", "bough", "branch"];
const TRUNK: &[&str] = &["trunk", "bole", "stem"];
const LEAF: &[&str] = &["leaf", "leaves", "needle", "blade", "frond"];

/// Words that ask for a measure rather than a row: what the sweep saw answers
/// them better than any name. A cause names what it speaks of, where that is
/// not left open, and what is wrong with it.
pub const MEASURED: [(&str, &[&str], &[&str]); 13] = [
    (
        "shoots",
        &[],
        &["whip", "ragged", "stray", "spike", "straggl", "lone"],
    ),
    (
        "sky",
        &[],
        &["open", "gap", "dense", "see", "solid", "airy"],
    ),
    (
        "leaf_cover",
        &[],
        &[
            "dense", "sparse", "leafy", "foliage", "thin", "full", "bare",
        ],
    ),
    (
        "twig_hang_deg",
        &[],
        &["weep", "streamer", "pendulous", "curtain", "droop", "hang"],
    ),
    (
        "leaf_hang_deg",
        LEAF,
        &["droop", "hang", "pendulous", "limp"],
    ),
    (
        "leaf_length_m",
        LEAF,
        &["small", "large", "big", "long", "short"],
    ),
    ("limb_low_deg", LIMBS, &["droop", "hang", "sag"]),
    (
        "limb_middle_deg",
        &[],
        &["steep", "level", "ascend", "horizontal", "upright"],
    ),
    ("limb_middle_deg", LIMBS, &["droop", "hang", "sag"]),
    ("limb_high_deg", &[], &["steep", "ascend", "upright"]),
    ("fork_at", &[], &["fork", "divide", "leader", "excurrent"]),
    (
        "trunk_m",
        TRUNK,
        &["thick", "thin", "stout", "slender", "fat", "heavy"],
    ),
    ("clear_share", TRUNK, &["bare", "clear"]),
];

/// The measures the words `said` ask for.
pub fn measured(said: &[String]) -> Vec<&'static str> {
    (MEASURED.iter())
        .filter(|(_, of, cues)| holds(said, cues) && (of.is_empty() || holds(said, of)))
        .map(|(name, ..)| *name)
        .collect()
}

/// Words of wood's build, and of how a surface looks.
pub const WOOD: [&str; 6] = ["limb", "bough", "branch", "trunk", "bole", "fork"];
pub const LOOKS: [&str; 24] = [
    "furrow", "ridge", "plate", "fissure", "strip", "crack", "groove", "relief", "rough", "smooth",
    "peel", "flake", "lenticel", "moss", "lichen", "colour", "color", "dark", "pale", "bright",
    "grey", "gray", "white", "brown",
];

/// Words that ask for a flower or a fruit. The first few are in every such
/// row, so they find none.
pub const FLOWER: [&str; 13] = [
    "flower", "bloom", "blossom", "petal", "panicle", "catkin", "floret", "raceme", "umbel",
    "fruit", "nut", "berry", "pod",
];
pub const EVERY: usize = 3;

pub fn holds(said: &[String], cues: &[&str]) -> bool {
    cues.iter().any(|c| said.contains(&stem(c)))
}
