// A prickle among the flowers (`thorn.rs`, which writes what is read here). The
// high half of its last word holds how long it is and how thick its limb is in
// such lengths, from a mark no floret reaches. Read by selection and by the
// flowers' draw.

const THORN_MARK: u32 = 0x4400u;
const THORN_LENGTHS: u32 = 256u;
/// The surface coordinate of its foot; its point is one less.
const THORN_COORD: f32 = -4.0;
/// What a level's deviation is stored over (`thorn.rs`, `APART`).
const THORN_APART: f32 = 1e-20;
/// The colour of its cork, which its foot hides in the bark's own.
const THORN_CORK: vec3f = vec3f(0.29, 0.255, 0.22);

fn is_thorn(words: vec3<u32>) -> bool {
    return (words.z >> 16u) >= THORN_MARK && !leaf_withered(words);
}

/// Its length in metres.
fn thorn_length(words: vec3<u32>) -> f32 {
    let code = ((words.z >> 16u) - THORN_MARK) % THORN_LENGTHS;
    return 1e-4 * exp2(f32(code) / 18.0);
}

/// The radius of the limb under it, in metres.
fn thorn_limb(words: vec3<u32>) -> f32 {
    let code = ((words.z >> 16u) - THORN_MARK) / THORN_LENGTHS;
    return thorn_length(words) * exp2(f32(code) / 5.0) / 3.0;
}

/// How wide it stands across its limb, as a share of its form: `Thorns::across`.
fn thorn_across(words: vec3<u32>) -> f32 {
    let wide = thorn_length(words) / (0.7 * thorn_limb(words));
    return inverseSqrt(1.0 + wide * wide);
}

/// The share of its size it is drawn at where a metre spans `pixels`: it is gone
/// before its foot, the mean of its two widths, is a pixel wide. The small go
/// first, so a trunk's grow fewer and smaller, and none pops or flickers.
fn thorn_shown(words: vec3<u32>, pixels: f32) -> f32 {
    return smoothstep(1.5, 3.0, thorn_length(words) * sqrt(thorn_across(words)) * pixels);
}

/// How far up a prickle a vertex of surface coordinate `kind` is: below nought
/// on what is none.
fn thorn_up(kind: f32) -> f32 {
    if (kind > THORN_COORD + 0.5) { return -1.0; }
    return THORN_COORD - kind;
}
