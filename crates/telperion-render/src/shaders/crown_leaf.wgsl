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
    info: u32,          // 0..8 sky visibility, 8 anchor, 9.. parent
};

fn cluster_words(c: ClusterNodeGpu) -> vec3u {
    return vec3u(c.w0, c.w1, c.w2);
}

/// Its x, y and z over the scale its words carry, that along its y.
fn crown_stretch(shape: u32) -> vec3f {
    let x = bitcast<i32>(shape << 10u) >> 26u;
    let z = bitcast<i32>(shape << 4u) >> 26u;
    return exp2(vec3f(f32(x), 0.0, f32(z)) / 8.0);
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
    return (base + (info >> 9u)) | ((info & 256u) << 23u);
}
