// One leaf of the batched forest, or the group that stands for several, as its
// packed draw record names it. The vertex stage places it and the fragment
// stage looks up what does not vary over it, both through `forest_leaf`, so
// the two never disagree about which leaf they draw.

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
    limb_morph: u32,
    parent_id: u32,
    split_t: f32,
};

struct MorphTarget {
    pos: vec4<f32>,
    nrm: vec4<f32>,
};

struct ClusterNodeGpu {
    w0: u32,
    w1: u32,
    w2: u32,
    radius: f32,
    parent_anchor: u32,
    limb_geom: u32,
    sky_vis: u32,
};

@group(3) @binding(0) var<storage, read> placements: array<u32>;
@group(3) @binding(1) var<storage, read> packed: array<PackedLeaf>;
@group(3) @binding(2) var<uniform> draw_slot: vec4<u32>; // x = start, y = level, z = vertex_count
@group(3) @binding(3) var<storage, read> morph_targets: array<MorphTarget>;
@group(3) @binding(4) var<storage, read> clusters: array<ClusterNodeGpu>;
@group(3) @binding(5) var<storage, read> sky_vis_buf: array<u32>;

fn forest_leaf_sky_vis(id: u32) -> f32 {
    let word_idx = id >> 2u;
    if (word_idx >= arrayLength(&sky_vis_buf)) {
        return 1.0;
    }
    let shift = (id & 3u) * 8u;
    return f32((sky_vis_buf[word_idx] >> shift) & 0xFFu) * (1.0 / 255.0);
}

/// The element's vertices as `foliage.rs`'s `coordinates` lays them: the
/// surface coordinate, the sheet, the pivot and the face, thirteen floats a
/// vertex. The vertex stage is fed the same buffer.
@group(3) @binding(6) var<storage, read> sheets: array<f32>;

fn forest_material(id: u32) -> ForestMaterialGpu {
    return materials[min(id, arrayLength(&materials) - 1u)];
}

/// A packed leaf decoded in its tree's own frame, on the way from its parent
/// group while the group splits: exactly the parent at `split` 0, exactly
/// itself at 1.
struct ForestLeaf {
    seat: vec3f,
    rot: mat3x3f,
    scale: f32,
    sky: f32,
    withered: f32,
    seed: u32,
    parent_seed: u32,
    split: f32,
    // Whether it takes its parent's looks too: the one child that stands
    // where the parent stood.
    anchored: bool,
    mirrored: u32,
};

fn forest_leaf(item: PackedLeaf, tree: ForestTreeGpu, tree_id: u32) -> ForestLeaf {
    let id = item.node_id & 0x7FFFFFFFu;
    var words: vec3<u32>;
    var sky: f32;
    var mirrored: u32;
    if ((item.node_id & 0x80000000u) != 0u) {
        let c = clusters[min(id, arrayLength(&clusters) - 1u)];
        words = vec3<u32>(c.w0, c.w1, c.w2);
        sky = f32(c.sky_vis & 0xFFu) * (1.0 / 255.0);
        mirrored = (c.sky_vis >> 16u) & 1u;
    } else {
        let base = id * LEAF_WORDS;
        words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
        sky = forest_leaf_sky_vis(id);
        mirrored = select(0u, 1u, vary_ch(words.x ^ words.y ^ words.z, 5u).x < 0.5);
    }
    let detail = (item.tree_id & 0x80000000u) != 0u;
    let box_min = select(tree.base_min_scale.xyz, tree.box_min_overlap.xyz, detail);
    let box_ext = select(tree.base_ext_scale.xyz, tree.box_ext_prefix.xyz, detail);
    let seat = leaf_position(words, box_min, box_ext);
    let quat = leaf_quat(words.x);
    let scale = leaf_scale(words) * item.comp_scale;
    let withered = select(0.0, 1.0, leaf_withered(words));
    let seed = forest_leaf_seed(words, tree_id);
    let split = clamp(item.split_t, 0.0, 1.0);
    let parent_id = item.parent_id & 0x7FFFFFFFu;
    if (parent_id == 0x7FFFFFFFu || split >= 1.0) {
        return ForestLeaf(seat, leaf_quat_mat(quat), scale, sky, withered, seed, seed, split, false, mirrored);
    }

    let parent = clusters[min(parent_id, arrayLength(&clusters) - 1u)];
    let p_words = vec3<u32>(parent.w0, parent.w1, parent.w2);
    let p_quat = leaf_quat(p_words.x);
    let q_mix = mix(p_quat, select(quat, -quat, dot(p_quat, quat) < 0.0), split);
    let q_len = length(q_mix);
    let rot = leaf_quat_mat(select(quat, q_mix / q_len, q_len > 1e-6));
    let at = mix(leaf_position(p_words, box_min, box_ext), seat, split);
    if ((item.parent_id & 0x80000000u) == 0u) {
        return ForestLeaf(at, rot, scale * split, sky, withered, seed, seed, split, false, mirrored);
    }
    let p_scale = leaf_scale(p_words) * item.comp_scale;
    let p_sky = f32(parent.sky_vis & 0xFFu) * (1.0 / 255.0);
    return ForestLeaf(at, rot,
        sqrt(max(mix(p_scale * p_scale, scale * scale, split * split), 0.0)),
        mix(p_sky, sky, split),
        mix(select(0.0, 1.0, leaf_withered(p_words)), withered, split),
        seed, forest_leaf_seed(p_words, tree_id), split, true, mirrored);
}

/// Which samples of a pixel a blade takes first (`leaf_samples`). The depth
/// and the lit pass are two programs and must agree on it to the bit, so it
/// is taken from stored bits alone: a computed seed may round apart.
fn forest_blade_key(leaf: ForestLeaf, sheet: vec4f, pivot: vec4f) -> u32 {
    let own = select(leaf.seed, leaf.parent_seed, leaf.split < 0.5);
    let s = bitcast<vec3<u32>>(sheet.xyz) * vec3<u32>(73856093u, 19349663u, 83492791u);
    let p = bitcast<vec3<u32>>(pivot.xyz) * vec3<u32>(1664525u, 1013904223u, 2654435761u);
    return own ^ s.x ^ s.y ^ s.z ^ p.x ^ p.y ^ p.z;
}

/// Channel `ch` of the seed of the blade that `sheet` and `pivot` describe.
fn forest_seed(leaf: ForestLeaf, sheet: vec4f, pivot: vec4f, ch: u32) -> vec2f {
    var own = vary_ch(leaf.seed, ch);
    if (leaf.anchored) {
        own = mix(vary_ch(leaf.parent_seed, ch), own, leaf.split);
    }
    return blade_seed(sheet, pivot, own, ch);
}

fn forest_leaf_tint(leaf: ForestLeaf, mat: ForestMaterialGpu) -> f32 {
    return leaf_tint(mat.phenology, leaf.sky, leaf.rot[0].x) * (1.0 - leaf.withered);
}

fn forest_chirality(leaf: ForestLeaf, tree_id: u32, mat: ForestMaterialGpu) -> f32 {
    let side = select(0.75, 0.25, (leaf.mirrored ^ (tree_id & 1u)) != 0u);
    return select(1.0, leaf_chirality(side, mat.bark_height.z), !is_clay());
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

/// The blade that `at` names: its leaf's place in `packed`, and the vertex
/// whose sheet it stands on.
fn blade_of(at: vec2<u32>) -> Blade {
    let item = packed[at.x];
    let tree_id = item.tree_id & 0x7fffffffu;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    let leaf = forest_leaf(item, tree, tree_id);
    let sheet = sheet_of(at.y);
    let pivot = pivot_of(at.y);
    return Blade(forest_seed(leaf, sheet, pivot, 4u), select(0.0, sheet.w, abs(sheet.w) >= 1024.0),
        u32(tree.sin_cos_mat_h.z + 0.5), forest_blade_key(leaf, sheet, pivot));
}

/// The rest, for a blade that is seen.
fn unit_of(at: vec2<u32>) -> Unit {
    let item = packed[at.x];
    let tree_id = item.tree_id & 0x7fffffffu;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    let mat = forest_material(u32(tree.sin_cos_mat_h.z + 0.5));
    let leaf = forest_leaf(item, tree, tree_id);
    let sheet = sheet_of(at.y);
    let pivot = pivot_of(at.y);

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
    let cohort = leaf_cohort_shift(item.limb_morph & 0xFFFFu, tree.wind_meta.y > 0.0, leaf.seat,
        abs(hue.y - hue.x) + abs(hue.w - hue.z), mat.bark_height.w);
    var unit: Unit;
    unit.seed_shape = forest_seed(leaf, sheet, pivot, 0u);
    unit.seed_col = forest_seed(leaf, sheet, pivot, 3u);
    unit.cohort = cohort;
    unit.outward = outward;
    unit.crown_depth = crown_depth;
    unit.overhead = overhead;
    unit.volumetric = volumetric;
    unit.tint = forest_leaf_tint(leaf, mat);
    unit.withered = leaf.withered;
    unit.along = pivot.w;
    unit.span = length(sheet.xyz);
    unit.chirality = forest_chirality(leaf, tree_id, mat);
    unit.keep = 1.0 - f32(item.limb_morph >> 16u) * (1.0 / 65535.0);
    unit.warmth = (tree.crown_max_phase.w - 0.5) * min(0.32, hue.w - hue.z) * (1.0 - leaf.withered);
    return unit;
}
