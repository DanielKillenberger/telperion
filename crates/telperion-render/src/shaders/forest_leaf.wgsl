// One leaf of the batched forest, or the group that stands for several, as its
// packed draw record names it, and what is the same all over it: where the wind
// has it and how it looks. A compute pass works that out once a picture
// (`forest_leaf_record.wgsl`); its corners and its pixels read it.

struct ForestTreeGpu {
    pos_yaw: vec4<f32>,
    sin_cos_mat_h: vec4<f32>,
    box_min_overlap: vec4<f32>,
    box_ext_prefix: vec4<f32>,
    crown_min_valid: vec4<f32>,
    crown_max_phase: vec4<f32>,
    wind_sway: vec4<f32>,
    curve_shape: vec4<f32>,
    wind_meta: vec4<f32>,
    shadow_meta: vec4<f32>,
    fell: vec4<f32>,
    base_min_scale: vec4f,
    base_ext_scale: vec4f,
    bark_relief_a: vec4<f32>,
    bark_relief_b: vec4<f32>,
};

struct ForestMaterialGpu {
    bark: vec4<f32>,
    bark_extra: vec4<f32>,
    bark_shoot: vec4<f32>,
    bark_mature: vec4<f32>,
    bark_detail: vec4<f32>,
    leaf_front: vec4<f32>,
    leaf_back: vec4<f32>,
    transmission: vec4<f32>,
    leaf_variation: vec4<f32>,
    leaf_detail: vec4<f32>,
    leaf_colour_detail: vec4<f32>,
    margin: vec4<f32>,
    canopy: vec4<f32>,
    crown_shade: vec4<f32>,
    leaf_dead: vec4<f32>,
    leaf_reflection: vec4<f32>,
    bark_profile: vec4<f32>,
    bark_grain: vec4<f32>,
    lichen: vec4<f32>,
    leaf_pose: vec4<f32>,
    bark_tint: vec4<f32>,
    bark_height: vec4<f32>, // height, span, blade expansion and chroma variation
    phenology: vec4f,
    atlas_layers: vec4<u32>, // bark, leaf, lenticel dimensions, strength/tint
    shedding: array<vec4f, 4>,
    inner_bark: vec4<f32>,
    bark_tissue: vec4f,
};

@group(1) @binding(0) var<storage, read> trees: array<ForestTreeGpu>;
@group(1) @binding(1) var<storage, read> materials: array<ForestMaterialGpu>;
@group(1) @binding(2) var<storage, read> limbs: array<LimbPose>;

struct NearCascade {
    matrix: mat4x4<f32>,
    params: vec4<f32>,
};

@group(2) @binding(2) var near_shadow_map: texture_depth_2d;
@group(2) @binding(3) var<uniform> near_cascade: NearCascade;

struct PackedLeaf {
    node_id: u32,
    tree_id: u32,
    comp_scale: f32,
    split_morph: u32,
    parent_id: u32,
};

fn group_split(item: PackedLeaf) -> f32 {
    return f32(item.split_morph & 0x3FFu) * (1.0 / 1023.0);
}

/// One level of one page's draw, as `finalize` leaves it.
struct DrawSlot {
    start: u32,    // the first of its leaves in `packed`
    level: u32,
    vertices: u32, // the element's
    apart: u32,    // one where the level's shape is none of the next one's
    ready: u32,    // the first leaf in `packed` that has no record
    base: u32,     // the first leaf of the whole page, and how many have a record
    count: u32,
    pad: u32,
    section: vec4f, // shoot radii, length, freedom to turn
};

struct MorphTarget {
    pos: vec4<f32>,
    nrm: vec4<f32>,
};

@group(3) @binding(0) var<storage, read> placements: array<u32>;
@group(3) @binding(1) var<storage, read> packed: array<PackedLeaf>;
@group(3) @binding(2) var<uniform> draw_slot: DrawSlot;
@group(3) @binding(3) var<storage, read> morph_targets: array<MorphTarget>;
@group(3) @binding(4) var<storage, read> clusters: array<ClusterNodeGpu>;

/// The element's vertices as `foliage.rs`'s `coordinates` lays them: the
/// surface coordinate, the sheet, the pivot and the face, thirteen floats a
/// vertex. The vertex stage is fed the same buffer.
@group(3) @binding(5) var<storage, read> sheets: array<f32>;

fn forest_rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

fn forest_material(id: u32) -> ForestMaterialGpu {
    return materials[min(id, arrayLength(&materials) - 1u)];
}

/// A packed leaf decoded in its tree's own frame, on the way from its parent
/// group while the group splits: exactly the parent at `split` 0, exactly
/// itself at 1.
struct ForestLeaf {
    seat: vec3f,
    turn: vec4f,
    scale: f32,
    // Along its own x and z, on top of its scale, as `crown_reach` has it.
    stretch: vec2f,
    sky: f32,
    // The share the sun behind it reaches (`crown_lit`).
    lit: f32,
    // RECORD_WITHERED and RECORD_PARENT_WITHERED.
    withered_bits: u32,
    seed: u32,
    parent_seed: u32,
    split: f32,
    // Whether it takes its parent's looks too: the one child that stands
    // where the parent stood.
    anchored: bool,
    mirrored: u32,
    limb: u32,
};

fn forest_leaf(item: PackedLeaf, tree: ForestTreeGpu, tree_id: u32) -> ForestLeaf {
    let id = item.node_id & 0x7FFFFFFFu;
    var words: vec3<u32>;
    var shape: u32;
    var info: u32;
    var mirrored: u32;
    if ((item.node_id & 0x80000000u) != 0u) {
        let c = clusters[min(id, arrayLength(&clusters) - 1u)];
        words = cluster_words(c);
        shape = c.shape;
        info = c.sky_vis;
        mirrored = (info >> 16u) & 1u;
    } else {
        let base = id * CROWN_WORDS;
        words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
        shape = placements[base + 3u];
        info = placements[base + 4u];
        mirrored = (info >> 10u) & 1u;
    }
    // The selected seat always supplies its own wind limb, including
    // the anchor during a handoff. Its shape is already in registers.
    let limb = shape & 0xFFFFu;
    let stretch = crown_reach(shape, shape, 1.0);
    let sky = crown_sky(info);
    let lit = crown_lit(info);
    let detail = (item.tree_id & 0x80000000u) != 0u;
    let box_min = select(tree.base_min_scale.xyz, tree.box_min_overlap.xyz, detail);
    let box_ext = select(tree.base_ext_scale.xyz, tree.box_ext_prefix.xyz, detail);
    let seat = leaf_position(words, box_min, box_ext);
    let quat = leaf_quat(words.x);
    let scale = leaf_scale(words) * item.comp_scale;
    let withered = select(0u, RECORD_WITHERED, leaf_withered(words));
    let bearer = leaf_bearer(tree_id, tree.crown_min_valid.w, tree.curve_shape.x);
    let seed = forest_leaf_seed(words, bearer);
    let split = group_split(item);
    let parent_id = item.parent_id & 0x7FFFFFFFu;
    if (parent_id == 0x7FFFFFFFu || split >= 1.0) {
        return ForestLeaf(seat, quat.yzwx, scale, stretch, sky, lit, withered, seed, seed, split, false, mirrored, limb);
    }

    let parent = clusters[min(parent_id, arrayLength(&clusters) - 1u)];
    let p_words = cluster_words(parent);
    let p_quat = leaf_quat(p_words.x);
    let q_mix = mix(p_quat, select(quat, -quat, dot(p_quat, quat) < 0.0), split);
    let q_len = length(q_mix);
    let turn = select(quat, q_mix / q_len, q_len > 1e-6).yzwx;
    let at = mix(leaf_position(p_words, box_min, box_ext), seat, split);
    if ((item.parent_id & 0x80000000u) == 0u) {
        return ForestLeaf(at, turn, scale * split, stretch, sky, lit, withered, seed, seed, split, false, mirrored, limb);
    }
    let p_scale = leaf_scale(p_words) * item.comp_scale;
    return ForestLeaf(at, turn,
        sqrt(max(mix(p_scale * p_scale, scale * scale, split * split), 0.0)),
        crown_reach(parent.shape, shape, split),
        mix(crown_sky(parent.sky_vis), sky, split),
        mix(crown_lit(parent.sky_vis), lit, split),
        withered | select(0u, RECORD_PARENT_WITHERED, leaf_withered(p_words)),
        seed, forest_leaf_seed(p_words, bearer), split, true, mirrored, limb);
}

/// What is the same all over one drawn leaf, in the sixty-eight bytes
/// `slot.rs` sizes: the pose the wind gives it in the world, and its looks.
struct LeafRecord {
    x: f32,
    y: f32,
    z: f32,
    turn_a: u32,   // `pack_turn`
    turn_b: u32,
    scale: f32,
    seed: u32,
    parent_seed: u32,
    bits: u32,     // `record_bits`
    stretch: u32,  // `crown_reach`
    sky_lit: u32,
    shade: u32,    // the sky the crown over it lets through, how deep it stands
    outward: u32,
    cohort: u32,
    tint_warmth: u32,
    up: u32,       // the tree's upward, as the leaf itself has it
    material: u32,
};

const RECORD_ANCHORED: u32 = 1024u;
const RECORD_MIRRORED: u32 = 2048u;
const RECORD_VOLUMETRIC: u32 = 4096u;
const RECORD_WITHERED: u32 = 8192u;
const RECORD_PARENT_WITHERED: u32 = 16384u;

fn octahedral(v: vec3f) -> u32 {
    let l1 = abs(v.x) + abs(v.y) + abs(v.z);
    // Two is out of reach of every direction and stands for none.
    if (l1 < 1e-6) { return 0x80008000u; }
    let p = v.xy / l1;
    let folded = (1.0 - abs(p.yx)) * select(vec2f(-1.0), vec2f(1.0), p >= vec2f(0.0));
    return pack2x16snorm(select(folded, p, v.z >= 0.0));
}

fn from_octahedral(word: u32) -> vec3f {
    if (word == 0x80008000u) { return vec3f(0.0); }
    let p = unpack2x16snorm(word);
    let z = 1.0 - abs(p.x) - abs(p.y);
    let folded = (1.0 - abs(p.yx)) * select(vec2f(-1.0), vec2f(1.0), p >= vec2f(0.0));
    return normalize(vec3f(select(folded, p, z >= 0.0), z));
}

/// A turn by its three smaller parts, twenty bits each, and which the largest
/// is. Over a spray a metre long that is a few thousandths of a millimetre.
fn pack_turn(turn: vec4f) -> vec2u {
    let size = abs(turn);
    var largest = 0u;
    if (size.y > size[largest]) { largest = 1u; }
    if (size.z > size[largest]) { largest = 2u; }
    if (size.w > size[largest]) { largest = 3u; }
    let q = select(turn, -turn, turn[largest] < 0.0);
    let rest = select(select(select(q.xyz, q.xyw, largest == 2u), q.xzw, largest == 1u), q.yzw, largest == 0u);
    let steps = vec3u(vec3i(round(clamp(rest * 1.41421356, vec3f(-1.0), vec3f(1.0)) * 524287.0)) + 524288);
    return vec2u(steps.x | (steps.y << 20u), (steps.y >> 12u) | (steps.z << 8u) | (largest << 28u));
}

fn record_turn(leaf: LeafRecord) -> vec4f {
    let steps = vec3u(leaf.turn_a & 0xFFFFFu, (leaf.turn_a >> 20u) | ((leaf.turn_b & 0xFFu) << 12u),
        (leaf.turn_b >> 8u) & 0xFFFFFu);
    let rest = vec3f(vec3i(steps) - 524288) * (0.70710678 / 524287.0);
    let most = sqrt(max(1.0 - dot(rest, rest), 0.0));
    switch (leaf.turn_b >> 28u) {
        case 0u: { return vec4f(most, rest); }
        case 1u: { return vec4f(rest.x, most, rest.yz); }
        case 2u: { return vec4f(rest.xy, most, rest.z); }
        default: { return vec4f(rest, most); }
    }
}

fn record_stretch(leaf: LeafRecord) -> vec3f {
    let reach = unpack2x16float(leaf.stretch);
    return exp2(vec3f(reach.x, 0.0, reach.y) / 8.0);
}

/// How far the leaf at `at` in `packed` is on its way from its parent's looks
/// to its own. Not rounded: the seeds it is between say which samples of a
/// pixel the leaf takes.
fn record_split(bits: u32, at: u32) -> f32 {
    if ((bits & RECORD_ANCHORED) == 0u) { return 1.0; }
    return group_split(packed[at]);
}

/// Channel `ch` of the seed of the blade that `sheet` and `pivot` describe.
fn forest_seed(leaf: LeafRecord, split: f32, sheet: vec4f, pivot: vec4f, ch: u32) -> vec2f {
    var own = vary_ch(leaf.seed, ch);
    // The one that stands where its parent stood takes on its own by degrees.
    if ((leaf.bits & RECORD_ANCHORED) != 0u) {
        own = mix(vary_ch(leaf.parent_seed, ch), own, split);
    }
    return blade_seed(sheet, pivot, own, ch);
}

fn record_withered(bits: u32, split: f32) -> f32 {
    let own = select(0.0, 1.0, (bits & RECORD_WITHERED) != 0u);
    if ((bits & RECORD_ANCHORED) == 0u) { return own; }
    let parent = select(0.0, 1.0, (bits & RECORD_PARENT_WITHERED) != 0u);
    return mix(parent, own, split);
}

/// How far on its way to a coarser level its shape is.
fn record_morph(bits: u32) -> f32 {
    return f32(bits >> 16u) * (1.0 / 65535.0);
}

fn record_chirality(bits: u32) -> f32 {
    return select(1.0, -1.0, (bits & RECORD_MIRRORED) != 0u);
}

/// How the leaf `item` names looks, all but its pose.
fn leaf_looks(item: PackedLeaf, tree: ForestTreeGpu, leaf: ForestLeaf) -> LeafRecord {
    let tree_id = item.tree_id & 0x7fffffffu;
    let mat_id = u32(tree.sin_cos_mat_h.z + 0.5);
    let mat = forest_material(mat_id);

    var crown_depth = 0.0;
    var outward = vec3f(0.0);
    var overhead = 1.0;
    let crown_flags = u32(tree.crown_min_valid.w + 0.5);
    let has_crown = (crown_flags & 1u) != 0u;
    let volumetric = (crown_flags & 2u) != 0u;
    let centre = 0.5 * (tree.crown_min_valid.xyz + tree.crown_max_phase.xyz);
    let radii = max(0.5 * (tree.crown_max_phase.xyz - tree.crown_min_valid.xyz), vec3f(1e-4));
    if (has_crown) {
        outward = crown_outward(leaf.seat, centre, radii);
        if (fell_cut(tree.fell)) {
            outward = fell_direction(outward, tree.fell);
        }
        outward = forest_rotate_y(outward, tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y);
    }
    if (volumetric) {
        crown_depth = 1.0 - leaf.sky;
        if (mat.crown_shade.x > 0.0) {
            overhead = crown_sky_occlusion(leaf.sky, mat.crown_shade.x);
        }
    } else if (has_crown) {
        crown_depth = 1.0 - clamp(length((leaf.seat - centre) / radii), 0.0, 1.0);
        if (mat.crown_shade.x > 0.0) {
            let chord = crown_chord(leaf.seat, vec3f(0.0, 1.0, 0.0), centre, radii);
            overhead = through_crown(chord, mat.crown_shade.x);
        }
    }

    let hue = mat.leaf_variation;
    let side = select(0.75, 0.25, (leaf.mirrored ^ (tree_id & 1u)) != 0u);
    let mirrored = !is_clay() && leaf_chirality(side, mat.bark_height.z) < 0.0;
    let axis_x = 1.0 - 2.0 * (leaf.turn.y * leaf.turn.y + leaf.turn.z * leaf.turn.z);

    var out: LeafRecord;
    out.scale = leaf.scale;
    out.seed = leaf.seed;
    out.parent_seed = leaf.parent_seed;
    out.bits = select(0u, RECORD_ANCHORED, leaf.anchored)
        | select(0u, RECORD_MIRRORED, mirrored)
        | select(0u, RECORD_VOLUMETRIC, volumetric)
        | leaf.withered_bits
        | (item.split_morph & 0xFFFF0000u);
    out.stretch = pack2x16float(leaf.stretch);
    // Its few steps end at none, and no leaf is without.
    out.sky_lit = pack2x16unorm(vec2f(leaf.sky, max(leaf.lit, 1e-3)));
    out.shade = pack2x16unorm(vec2f(overhead, crown_depth));
    out.outward = octahedral(outward);
    out.cohort = pack2x16float(leaf_cohort_shift(leaf.limb, tree.wind_meta.y > 0.0, leaf.seat,
        abs(hue.y - hue.x) + abs(hue.w - hue.z), mat.bark_height.w));
    let alive = 1.0 - record_withered(out.bits, leaf.split);
    out.tint_warmth = pack2x16snorm(alive * vec2f(leaf_tint(mat.phenology, leaf.sky, axis_x),
        (tree.crown_max_phase.w - 0.5) * min(0.32, hue.w - hue.z)));
    out.up = octahedral(qrot(vec4f(-leaf.turn.xyz, leaf.turn.w), vec3f(0.0, 1.0, 0.0)));
    out.material = mat_id;
    return out;
}

/// The turn `forest_rotate_y` makes.
fn yaw_quat(s: f32, c: f32) -> vec4f {
    if (c >= 0.0) {
        let w = sqrt(0.5 + 0.5 * c);
        return vec4f(0.0, 0.5 * s / w, 0.0, w);
    }
    let y = sqrt(0.5 - 0.5 * c) * select(1.0, -1.0, s < 0.0);
    return vec4f(0.0, y, 0.0, 0.5 * s / y);
}

/// All of it: how the leaf `item` names looks and where the wind has it. A
/// vertex at `p` of its element stands at the record's place plus `p`, scaled
/// and turned.
fn leaf_record(item: PackedLeaf) -> LeafRecord {
    let tree_id = item.tree_id & 0x7fffffffu;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    let leaf = forest_leaf(item, tree, tree_id);
    var out = leaf_looks(item, tree, leaf);
    var at = leaf.seat;
    var turn = leaf.turn;
    // Every leaf of a felled tree turns with it and sways no more.
    if (fell_cut(tree.fell)) {
        at = fell_point(at, tree.fell);
        let half_angle = 0.5 * max(tree.fell.z, 0.0);
        turn = qmul(vec4f(vec3f(tree.fell.x, 0.0, tree.fell.y) * sin(half_angle), cos(half_angle)), turn);
    } else if (wind_domain.z > 0.0 || tree.wind_meta.y > 0.0 || u.wind.z > 0.0) {
        let detail = (item.tree_id & 0x80000000u) != 0u;
        let xform = forest_wind(at, vec4f(tree.pos_yaw.xz, tree.sin_cos_mat_h.xy),
            tree.sin_cos_mat_h.w, tree.wind_sway.xyw, tree.wind_meta.xyz,
            leaf.limb, select(BASE_OWNER, DETAIL_OWNER, detail), true);
        var hinge = leaf_hinge_quat(at, leaf.seed, u.wind.w, xform.gust, 0.35);
        if (leaf.anchored) {
            let parent = leaf_hinge_quat(at, leaf.parent_seed, u.wind.w, xform.gust, 0.35);
            let own = select(hinge, -hinge, dot(parent, hinge) < 0.0);
            let between = mix(parent, own, leaf.split);
            let long = length(between);
            hinge = select(hinge, between / long, long > 1e-6);
        }
        at = xform.pos;
        turn = qmul(xform.rot, qmul(turn, hinge));
    }
    at = forest_rotate_y(at, tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y) + tree.pos_yaw.xyz;
    turn = normalize(qmul(yaw_quat(tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y), turn));
    out.x = at.x;
    out.y = at.y;
    out.z = at.z;
    let packed_turn = pack_turn(turn);
    out.turn_a = packed_turn.x;
    out.turn_b = packed_turn.y;
    return out;
}

/// What says which samples of a pixel a blade takes. Looked up first: where it
/// takes none, the rest is not needed.
struct Blade {
    seed_edge: vec2f,
    // Of a shaft, and of a blade a coarser level draws, its marker.
    mark: f32,
    mat_id: u32,
    // Which samples of a pixel it takes first.
    key: u32,
};

/// The rest of what one blade has over all its fragments.
struct Unit {
    seed_shape: vec2f,
    seed_col: vec2f,
    // The colour its bough shares.
    cohort: vec2f,
    // Away from the crown's middle, in the world.
    outward: vec3f,
    crown_depth: f32,
    // The share of the sky the crown over it lets through.
    overhead: f32,
    // The share the sun behind it reaches.
    lit: f32,
    volumetric: bool,
    tint: f32,
    withered: f32,
    // How far up its spray it stands.
    along: f32,
    span: f32,
    // Minus one where the leaf is mirrored.
    chirality: f32,
    // How much of its own form is left on the way to a coarser level.
    keep: f32,
    // How warm its tree's green is.
    warmth: f32,
};

fn sheet_of(vertex: u32) -> vec4f {
    let row = vertex * 13u + 2u;
    return vec4f(sheets[row], sheets[row + 1u], sheets[row + 2u], sheets[row + 3u]);
}

fn pivot_of(vertex: u32) -> vec4f {
    let row = vertex * 13u + 6u;
    return vec4f(sheets[row], sheets[row + 1u], sheets[row + 2u], sheets[row + 3u]);
}

/// The blade that a fragment's `unit` names.
fn blade_of(at: vec4<u32>) -> Blade {
    let mark = sheets[(at.y & ~NO_RECORD) * 13u + 5u];
    var mat_id: u32;
    if ((at.y & NO_RECORD) == 0u) {
        mat_id = records[at.x].material;
    } else {
        let tree = trees[min(packed[at.x].tree_id & 0x7fffffffu, arrayLength(&trees) - 1u)];
        mat_id = u32(tree.sin_cos_mat_h.z + 0.5);
    }
    return Blade(bitcast<vec2f>(at.zw), select(0.0, mark, abs(mark) >= 1024.0), mat_id, at.z ^ (at.w >> 3u));
}

/// Set beside the vertex a fragment's `unit` names where the leaf has no record.
const NO_RECORD: u32 = 0x80000000u;

/// The rest, for a blade that is seen.
fn unit_of(at: vec4<u32>) -> Unit {
    var leaf: LeafRecord;
    if ((at.y & NO_RECORD) == 0u) {
        leaf = records[at.x];
    } else {
        let item = packed[at.x];
        let tree_id = item.tree_id & 0x7fffffffu;
        let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
        leaf = leaf_looks(item, tree, forest_leaf(item, tree, tree_id));
    }
    let vertex = at.y & ~NO_RECORD;
    let sheet = sheet_of(vertex);
    let pivot = pivot_of(vertex);
    let shade = unpack2x16unorm(leaf.shade);
    let tint_warmth = unpack2x16snorm(leaf.tint_warmth);
    let split = record_split(leaf.bits, at.x);
    var unit: Unit;
    unit.seed_shape = forest_seed(leaf, split, sheet, pivot, 0u);
    unit.seed_col = forest_seed(leaf, split, sheet, pivot, 3u);
    unit.cohort = unpack2x16float(leaf.cohort);
    unit.outward = from_octahedral(leaf.outward);
    unit.crown_depth = shade.y;
    unit.overhead = shade.x;
    unit.lit = unpack2x16unorm(leaf.sky_lit).y;
    unit.volumetric = (leaf.bits & RECORD_VOLUMETRIC) != 0u;
    unit.tint = tint_warmth.x;
    unit.withered = record_withered(leaf.bits, split);
    unit.along = pivot.w;
    unit.span = length(sheet.xyz);
    unit.chirality = record_chirality(leaf.bits);
    unit.keep = 1.0 - record_morph(leaf.bits);
    unit.warmth = tint_warmth.y;
    return unit;
}
