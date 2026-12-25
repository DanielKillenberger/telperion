// One leaf of a stored crown, or one group in the place of its leaves, and
// the groups above them, as `arena/cluster.rs` packs them. The selection, the
// lit pass and the sun's pass read them through this file. A group is drawn
// as one leaf, stretched along its own axes to lie where the group lies.

const CROWN_WORDS: u32 = 5u;
const NO_PARENT: u32 = 0x7FFFFFFFu;
const ANCHOR_BIT: u32 = 0x80000000u;

struct ClusterNodeGpu {
    w0: u32,
    w1: u32,
    w2: u32,
    shape: u32,         // low 16: limb, high 16: stretch
    parent_anchor: u32, // low 31: its parent or NO_PARENT, bit 31: anchor
    sky_vis: u32,       // 0..8 sky visibility, 8..10 level, 16 chirality
};

struct CrownLeaf {
    words: vec3u,
    shape: u32,         // as a ClusterNodeGpu's
    info: u32,          // 0..8 sky visibility, 8 anchor, 9 chirality, 10.. parent
};

fn cluster_words(c: ClusterNodeGpu) -> vec3u {
    return vec3u(c.w0, c.w1, c.w2);
}

/// Its x, y and z over the scale its words carry, that along its y.
fn crown_stretch(shape: u32) -> vec3f {
    return crown_stretch_between(shape, shape, 1.0);
}

/// That of a group `t` of the way from shape `p` to shape `q`: by ratios, for
/// half way from long to wide would else be both and larger than either, and
/// by the square, as the area its scale gives it goes.
fn crown_stretch_between(p: u32, q: u32, t: f32) -> vec3f {
    let x = mix(crown_code(p, 10u), crown_code(q, 10u), t * t);
    let z = mix(crown_code(p, 4u), crown_code(q, 4u), t * t);
    return exp2(vec3f(x, 0.0, z) / 8.0);
}

fn crown_code(shape: u32, up: u32) -> f32 {
    return f32(bitcast<i32>(shape << up) >> 26u);
}

/// The size of the leaves it stands for over the scale its words carry: what
/// its shape has to be drawn finely enough for.
fn crown_leaf_share(shape: u32) -> f32 {
    return exp2(-0.25 * f32(shape >> 28u));
}

fn crown_sky(info: u32) -> f32 {
    return f32(info & 0xFFu) / 255.0;
}

/// Its parent among the groups that begin at `base`, with ANCHOR_BIT.
fn crown_parent(info: u32, base: u32) -> u32 {
    return (base + (info >> 10u)) | ((info & 256u) << 23u);
}
