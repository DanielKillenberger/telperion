// A prickle among the flowers (`thorn.rs`, which writes what is read here): how
// long it is and how thick its limb stand in the high half of its last word,
// from a mark no floret reaches. Read by selection and by the flowers' draw.

const THORN_MARK: u32 = 0x4400u;
const THORN_LENGTHS: u32 = 256u;
/// The surface coordinate of its foot; its point is one less.
const THORN_COORD: f32 = -4.0;
/// What a level's deviation is stored over (`thorn.rs`, `APART`).
const THORN_APART: f32 = 1e-20;
/// The colour of its cork, which its foot hides in the bark's own.
const THORN_CORK: vec3f = vec3f(0.205, 0.178, 0.15);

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
    return 1e-3 * exp2(f32(code) / 4.0);
}

/// The share of its size it is drawn at where a metre spans `pixels`: a foot,
/// as wide as the prickle is long, is gone before it is a pixel wide. Each goes
/// at a width of its own, so a trunk's grow fewer and smaller and none pops.
fn thorn_shown(words: vec3<u32>, pixels: f32) -> f32 {
    let gone = 1.0 + leaf_draw_rank(words);
    return smoothstep(gone, 2.0 * gone, thorn_length(words) * pixels);
}

/// How far up a prickle a vertex of surface coordinate `kind` is: below nought
/// on what is none.
fn thorn_up(kind: f32) -> f32 {
    return select(THORN_COORD - kind, -1.0, kind > THORN_COORD + 0.5);
}
