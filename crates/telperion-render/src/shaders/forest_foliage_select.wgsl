// Shared GPU view-evaluated forest foliage selection & compaction pass:
// evaluates the 4-level Morton spatial foliage cluster hierarchy
// (`L3 (64) -> L2 (16) -> L1 (4) -> L0 (1)`) continuously from projected
// cluster screen error, culls off-screen and zero-scale nodes before
// rasterization, selects each surviving node's `ElementBucket` level with
// continuous vertex geomorph factor `lod_morph` over `[0.35 px, 0.70 px]`,
// and compacts `PackedLeaf` records into one shared output buffer with
// per-level indirect draw arguments and `atomicMin` clamping.

struct FoliageSelectConfig {
    eye: vec4<f32>,         // xyz = camera world pos, w = near plane
    forward: vec4<f32>,     // xyz = camera unit forward, w = pixels_per_metre
    planes: array<vec4<f32>, 6>,
    sphere: vec4<f32>,      // element bounding sphere: xyz = centre, w = radius
    deviations: array<vec4<f32>, 4>,
    level_index_counts: array<vec4<u32>, 4>,
    level_first_indices: array<vec4<u32>, 4>,
    counts_a: vec4<u32>,    // x = candidate_count, y = job_count, z = levels, w = row_groups
    counts_b: vec4<u32>,    // x = max_output, y = max_trees, z = slot_words, w = flags
    morph_split: vec4<f32>, // x = geomorph_lo, y = geomorph_hi, z = split_lo, w = split_hi
    counts_c: vec4<u32>,    // x = vertex_count, y = disjoint_mask, z = total_levels
};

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

struct FoliageSelectJob {
    node_base: u32,
    out_offset: u32,
    count: u32,
    tree_id: u32,
    parent_base: u32,
    _pad: u32,
    level_flags: u32,       // bits 0..1: node_level (0..3), bit 2: has_l1, bits 16..31: prefix_mod
    comp_scale_bits: u32,   // bitcast<f32> = area compensation scale
};

struct ClusterNodeGpu {
    w0: u32,
    w1: u32,
    w2: u32,
    radius: f32,
    parent_anchor: u32, // low 31: parent cluster idx (0x7FFFFFFF = none), bit 31: anchor flag
    limb_geom: u32,     // low 16: local_limb, high 16: geom_scale f16
    sky_vis: u32,       // low 8: area-weighted volumetric sky_visibility (0..=255)
};

struct PackedLeaf {
    node_id: u32,     // bit 31 = 1 for cluster node, 0 for placement leaf
    tree_id: u32,
    comp_scale: f32,  // area compensation scale
    limb_morph: u32,  // low 16: local_limb_id, high 16: lod_morph unorm16
    parent_id: u32,   // low 31: parent cluster idx (0x7FFFFFFF = none), bit 31: anchor flag
    split_t: f32,     // continuous parent -> child spatial morph in [0, 1]
};

@group(0) @binding(0) var<uniform> cfg: FoliageSelectConfig;
@group(0) @binding(1) var<storage, read> placements: array<u32>;
@group(0) @binding(2) var<storage, read> trees: array<ForestTreeGpu>;
@group(0) @binding(3) var<storage, read> jobs: array<FoliageSelectJob>;
@group(0) @binding(4) var<storage, read_write> leaf_meta: array<u32>;
@group(0) @binding(5) var<storage, read_write> group_counts: array<u32>;
@group(0) @binding(6) var<storage, read_write> level_counts: array<u32>;
@group(0) @binding(7) var<storage, read_write> global_cursor: array<atomic<u32>>;
@group(0) @binding(8) var<storage, read_write> starts: array<u32>;
@group(0) @binding(9) var<storage, read_write> draw_args: array<atomic<u32>>;
@group(0) @binding(10) var<storage, read_write> out_packed: array<PackedLeaf>;
@group(0) @binding(11) var<storage, read> leaf_limbs: array<u32>;
@group(0) @binding(12) var<storage, read> clusters: array<ClusterNodeGpu>;

const WORKGROUP: u32 = 256u;
const MAX_LEVELS: u32 = 16u;
const WORDS: u32 = WORKGROUP / 32u;
const FLAG_CULLING: u32 = 1u;
const FLAG_FORCE_COARSEST: u32 = 2u;
const FLAG_HAS_LIMBS: u32 = 4u;
const CLUSTER_BIT: u32 = 0x80000000u;
const ANCHOR_BIT: u32 = 0x80000000u;
const NO_PARENT: u32 = 0x7FFFFFFFu;

var<workgroup> members: array<atomic<u32>, (MAX_LEVELS + 1u) * WORDS>;
var<workgroup> sums: array<u32, WORKGROUP>;

fn forest_rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

fn group_count() -> u32 {
    return (cfg.counts_a.x + WORKGROUP - 1u) / WORKGROUP;
}

fn level_deviation(level: u32) -> f32 {
    return cfg.deviations[level >> 2u][level & 3u];
}

fn level_index_count(level: u32) -> u32 {
    return cfg.level_index_counts[level >> 2u][level & 3u];
}

fn level_first_index(level: u32) -> u32 {
    return cfg.level_first_indices[level >> 2u][level & 3u];
}

fn find_job(tid: u32) -> u32 {
    var lo = 0u;
    var hi = cfg.counts_a.y;
    loop {
        if (lo + 1u >= hi) {
            break;
        }
        let mid = (lo + hi) >> 1u;
        if (jobs[mid].out_offset <= tid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    return lo;
}

fn cluster_words(c: ClusterNodeGpu) -> vec3<u32> {
    return vec3<u32>(c.w0, c.w1, c.w2);
}

fn cluster_pos(c: ClusterNodeGpu, tree: ForestTreeGpu) -> vec3<f32> {
    return leaf_position(cluster_words(c), tree.box_min_overlap.xyz, tree.box_ext_prefix.xyz);
}

fn cluster_scale(c: ClusterNodeGpu) -> f32 {
    return leaf_scale(cluster_words(c));
}

fn cluster_geom_scale(c: ClusterNodeGpu) -> f32 {
    return max(abs(unpack2x16float(c.limb_geom).y), 1e-4);
}

// Where a rest seat of `tree` is in the world: a felled tree's whole crown
// has turned on its hinge.
fn forest_world_seat(local_p: vec3<f32>, tree: ForestTreeGpu) -> vec3<f32> {
    var p = local_p;
    if (fell_cut(tree.fell)) {
        p = fell_point(p, tree.fell);
    }
    return forest_rotate_y(p, tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y) + tree.pos_yaw.xyz;
}

fn cluster_screen_err(c: ClusterNodeGpu, tree: ForestTreeGpu, prefix_mod: f32) -> f32 {
    let world_p = forest_world_seat(cluster_pos(c, tree), tree);
    let d = max(dot(world_p - cfg.eye.xyz, cfg.forward.xyz), cfg.eye.w);
    return c.radius * (cfg.forward.w / d) * prefix_mod;
}

/// Effective projected screen error of cluster `node_idx`, clamped below each
/// ancestor by `band_w = split_hi - split_lo` per hierarchy level:
///   eff_err(root)  = raw_err(root)
///   eff_err(child) = min(raw_err(child), eff_err(parent) - band_w)
///
/// Guarantees strict monotonicity `eff_err(parent) >= eff_err(child) + band_w`,
/// so no descendant can split while any ancestor is still morphing, AND every
/// level handoff starts continuously at `split_t = 0.0` with zero jump even
/// when a child lies closer to the camera than its parent.
fn cluster_eff_err(node_idx: u32, tree: ForestTreeGpu, prefix_mod: f32, band_w: f32) -> f32 {
    let n0 = clusters[node_idx];
    var err = cluster_screen_err(n0, tree, prefix_mod);
    var p = n0.parent_anchor & NO_PARENT;
    var shift = band_w;
    for (var hop = 0u; hop < 3u; hop = hop + 1u) {
        if (p == NO_PARENT) {
            break;
        }
        let anc = clusters[p];
        err = min(err, cluster_screen_err(anc, tree, prefix_mod) - shift);
        p = anc.parent_anchor & NO_PARENT;
        shift = shift + band_w;
    }
    return err;
}

@compute @workgroup_size(256)
fn classify(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let groups = group_count();
    let group = wg.x + wg.y * cfg.counts_a.w;
    if (group >= groups) {
        return;
    }
    let n_levels = min(cfg.counts_a.z, MAX_LEVELS);
    let clear_words = (n_levels + 1u) * WORDS;
    for (var w = local; w < clear_words; w += WORKGROUP) {
        atomicStore(&members[w], 0u);
    }
    workgroupBarrier();

    let tid = group * WORKGROUP + local;
    var chosen = n_levels;
    var lod_morph = 0.0;
    var split_t = 1.0;

    if (tid < cfg.counts_a.x && cfg.counts_a.y > 0u) {
        let job = jobs[find_job(tid)];
        let local_idx = tid - job.out_offset;
        let detail = (job.tree_id & 0x80000000u) != 0u;
        var tree = trees[min(job.tree_id & 0x7fffffffu, cfg.counts_b.y - 1u)];
        if (!detail) {
            tree.box_min_overlap = vec4f(tree.base_min_scale.xyz, tree.box_min_overlap.w);
            tree.box_ext_prefix = vec4f(tree.base_ext_scale.xyz, tree.box_ext_prefix.w);
        }
        let node_level = job.level_flags & 3u;
        let has_l1 = (job.level_flags & 4u) != 0u;
        let comp_scale = bitcast<f32>(job.comp_scale_bits);
        let prefix_mod = f32((job.level_flags >> 16u) & 0xFFFFu) * (1.0 / 65535.0);

        let morph_lo = cfg.morph_split.x;
        let morph_hi = cfg.morph_split.y;
        let split_lo = cfg.morph_split.z;
        let split_hi = cfg.morph_split.w;
        let band_w = max(split_hi - split_lo, 1e-4);

        var emit_node = false;
        var local_seat = vec3<f32>(0.0);
        var eff_scale = 0.0;
        var geom_scale = 1.0;

        if (node_level > 0u) {
            // Cluster node (L1, L2, or L3): exact single-level partition via
            // monotonic effective error `eff_err(child) <= eff_err(parent) - band_w`.
            let c_node = clusters[job.node_base + local_idx];
            let raw_self = cluster_screen_err(c_node, tree, prefix_mod);
            let p_idx = c_node.parent_anchor & NO_PARENT;
            let own_s = cluster_scale(c_node);
            geom_scale = cluster_geom_scale(c_node);
            if (p_idx == NO_PARENT) {
                if (raw_self <= split_lo) {
                    emit_node = true;
                    split_t = 1.0;
                    local_seat = cluster_pos(c_node, tree);
                    eff_scale = own_s * comp_scale;
                }
            } else {
                let p_node = clusters[p_idx];
                let eff_p = cluster_eff_err(p_idx, tree, prefix_mod, band_w);
                let eff_self = min(raw_self, eff_p - band_w);
                if (eff_p > split_lo && eff_self <= split_lo) {
                    split_t = smoothstep(split_lo, split_hi, eff_p);
                    let is_anchor = (c_node.parent_anchor & ANCHOR_BIT) != 0u;
                    if (is_anchor || split_t > 1e-5) {
                        emit_node = true;
                        let own_pos = cluster_pos(c_node, tree);
                        let p_pos = cluster_pos(p_node, tree);
                        local_seat = mix(p_pos, own_pos, split_t);
                        if (is_anchor) {
                            let p_s = cluster_scale(p_node);
                            eff_scale = comp_scale * sqrt(max(mix(p_s * p_s, own_s * own_s, split_t * split_t), 0.0));
                            geom_scale = mix(cluster_geom_scale(p_node), geom_scale, split_t);
                        } else {
                            eff_scale = own_s * comp_scale * split_t;
                        }
                    }
                }
            }
        } else {
            // L0 leaf placement: emit iff L1 parent's effective error exceeds `split_lo`.
            var allow_l0 = true;
            var p_pos = vec3<f32>(0.0);
            var p_scale = 0.0;
            var p_geom = 1.0;
            var is_anchor = false;
            if (has_l1) {
                let p_idx = job.parent_base + (local_idx >> 2u);
                let p_node = clusters[p_idx];
                let eff_p = cluster_eff_err(p_idx, tree, prefix_mod, band_w);
                if (eff_p <= split_lo) {
                    allow_l0 = false;
                } else {
                    split_t = smoothstep(split_lo, split_hi, eff_p);
                    is_anchor = (local_idx & 3u) == 0u;
                    if (!is_anchor && split_t <= 1e-5) {
                        allow_l0 = false;
                    } else {
                        p_pos = cluster_pos(p_node, tree);
                        p_scale = cluster_scale(p_node);
                        p_geom = cluster_geom_scale(p_node);
                    }
                }
            } else {
                split_t = 1.0;
            }
            if (allow_l0) {
                let base = (job.node_base + local_idx) * LEAF_WORDS;
                let words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
                let own_scale = leaf_scale(words);
                let own_pos = leaf_position(words, tree.box_min_overlap.xyz, tree.box_ext_prefix.xyz);
                geom_scale = own_scale;
                if (has_l1 && split_t < 1.0) {
                    local_seat = mix(p_pos, own_pos, split_t);
                    if (is_anchor) {
                        eff_scale = comp_scale * sqrt(max(mix(p_scale * p_scale, own_scale * own_scale, split_t * split_t), 0.0));
                        geom_scale = mix(p_geom, own_scale, split_t);
                    } else {
                        eff_scale = own_scale * comp_scale * split_t;
                    }
                } else {
                    local_seat = own_pos;
                    eff_scale = own_scale * comp_scale;
                }
                emit_node = true;
            }
        }

        // A cleared log has no crown left to draw.
        if (emit_node && eff_scale > 1e-5 && !fell_cleared(tree.fell)) {
            let world_seat_rest = forest_world_seat(local_seat, tree);
            var visible = true;
            if ((cfg.counts_b.w & FLAG_CULLING) != 0u) {
                let s_height = clamp(local_seat.y * tree.wind_sway.w, 0.0, 1.0);
                let sway_pad = (0.30 * abs(local_seat.y) + 0.50 * length(local_seat.xz)) * s_height + 0.25;
                let cull_radius = (length(cfg.sphere.xyz) + cfg.sphere.w) * eff_scale + sway_pad;
                for (var pl = 0u; pl < 6u; pl = pl + 1u) {
                    let plane = cfg.planes[pl];
                    if (dot(plane.xyz, world_seat_rest) + plane.w < -cull_radius) {
                        visible = false;
                        break;
                    }
                }
            }
            if (visible) {
                if ((cfg.counts_b.w & FLAG_FORCE_COARSEST) != 0u || n_levels <= 1u) {
                    chosen = 0u;
                    lod_morph = 0.0;
                } else {
                    let depth = max(dot(world_seat_rest - cfg.eye.xyz, cfg.forward.xyz), cfg.eye.w);
                    let pixels = cfg.forward.w / depth;
                    let scale_px = geom_scale * pixels;
                    chosen = n_levels - 1u;
                    for (var l = 0u; l < n_levels; l = l + 1u) {
                        if (level_deviation(l) * scale_px < morph_lo) {
                            chosen = l;
                            break;
                        }
                    }
                    if (chosen > 0u) {
                        let d_prev = level_deviation(chosen - 1u);
                        let err_prev = d_prev * scale_px;
                        // Cap each transition's upper edge at the next level's entry
                        // threshold independently of draw-level pruning (`total_levels`),
                        // so exposing the next draw level never snaps an instance on
                        // `chosen`, and every positive `d_self` stays continuous.
                        let total_levels = max(n_levels, cfg.counts_c.z);
                        var band_hi = morph_hi;
                        if (chosen + 1u < total_levels) {
                            let d_self = level_deviation(chosen);
                            if (d_self > 0.0) {
                                let ratio = d_prev / d_self;
                                if (ratio < morph_hi / morph_lo) {
                                    band_hi = morph_lo * ratio;
                                }
                            }
                        }
                        if (band_hi > morph_lo) {
                            let u = clamp((err_prev - morph_lo) / (band_hi - morph_lo), 0.0, 1.0);
                            lod_morph = 1.0 - u * u * (3.0 - 2.0 * u);
                        } else {
                            lod_morph = 0.0;
                        }
                    } else {
                        lod_morph = 0.0;
                    }
                }
            }
        }
        atomicOr(&members[chosen * WORDS + local / 32u], 1u << (local % 32u));
    }
    workgroupBarrier();

    if (tid < cfg.counts_a.x) {
        let word = local / 32u;
        var rank = countOneBits(
            atomicLoad(&members[chosen * WORDS + word]) & ((1u << (local % 32u)) - 1u),
        );
        for (var before = 0u; before < word; before += 1u) {
            rank += countOneBits(atomicLoad(&members[chosen * WORDS + before]));
        }
        let morph_q = u32(clamp(lod_morph, 0.0, 1.0) * 511.0 + 0.5);
        let split_q = u32(clamp(split_t, 0.0, 1.0) * 1023.0 + 0.5);
        leaf_meta[tid] = (split_q << 22u) | (morph_q << 13u) | (chosen << 8u) | rank;
    }
    if (local < n_levels) {
        var count = 0u;
        for (var w = 0u; w < WORDS; w += 1u) {
            count += countOneBits(atomicLoad(&members[local * WORDS + w]));
        }
        group_counts[local * groups + group] = count;
    }
}

@compute @workgroup_size(256)
fn prefix(
    @builtin(local_invocation_index) local: u32,
    @builtin(workgroup_id) wg: vec3<u32>,
) {
    let level = wg.x;
    let groups = group_count();
    let chunk = (groups + WORKGROUP - 1u) / WORKGROUP;
    let start = min(local * chunk, groups);
    let end = min(start + chunk, groups);
    var total = 0u;
    for (var i = start; i < end; i += 1u) {
        total += group_counts[level * groups + i];
    }
    sums[local] = total;
    workgroupBarrier();
    for (var step = 1u; step < WORKGROUP; step *= 2u) {
        var previous = 0u;
        if (local >= step) {
            previous = sums[local - step];
        }
        workgroupBarrier();
        sums[local] += previous;
        workgroupBarrier();
    }
    var offset = sums[local] - total;
    for (var i = start; i < end; i += 1u) {
        let slot = level * groups + i;
        let count = group_counts[slot];
        group_counts[slot] = offset;
        offset += count;
    }
    if (local == WORKGROUP - 1u) {
        level_counts[level] = sums[local];
    }
}

@compute @workgroup_size(1)
fn finalize() {
    let n_levels = min(cfg.counts_a.z, MAX_LEVELS);
    var slot_total = 0u;
    for (var l = 0u; l < n_levels; l = l + 1u) {
        slot_total += level_counts[l];
    }
    let base = atomicAdd(&global_cursor[0], slot_total);
    let max_out = cfg.counts_b.x;
    let slot_words = cfg.counts_b.z;
    let v_count = cfg.counts_c.x;
    var cursor = base;
    var slot_tris = 0u;
    for (var l = 0u; l < n_levels; l = l + 1u) {
        let count = level_counts[l];
        let room = select(0u, max_out - cursor, cursor < max_out);
        let drawn = min(count, room);
        let s_base = l * slot_words;
        starts[s_base + 0u] = min(cursor, max_out);
        starts[s_base + 1u] = l;
        starts[s_base + 2u] = v_count;
        starts[s_base + 3u] = (cfg.counts_c.y >> l) & 1u;
        let idx_count = level_index_count(l);
        let arg_base = l * 5u;
        atomicStore(&draw_args[arg_base + 0u], idx_count);
        atomicStore(&draw_args[arg_base + 1u], drawn);
        atomicStore(&draw_args[arg_base + 2u], level_first_index(l));
        atomicStore(&draw_args[arg_base + 3u], 0u);
        atomicStore(&draw_args[arg_base + 4u], 0u);
        slot_tris += drawn * (idx_count / 3u);
        cursor += count;
    }
    if (slot_tris > 0u) {
        atomicAdd(&global_cursor[1], slot_tris);
    }
}

@compute @workgroup_size(256)
fn scatter(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let groups = group_count();
    let group = wg.x + wg.y * cfg.counts_a.w;
    if (group >= groups) {
        return;
    }
    let tid = group * WORKGROUP + local;
    if (tid >= cfg.counts_a.x || cfg.counts_a.y == 0u) {
        return;
    }
    let packed_meta = leaf_meta[tid];
    let level = (packed_meta >> 8u) & 0x1Fu;
    let n_levels = min(cfg.counts_a.z, MAX_LEVELS);
    if (level >= n_levels) {
        return;
    }
    let local_rank = packed_meta & 0xFFu;
    let level_start = starts[level * cfg.counts_b.z];
    let dst = level_start + group_counts[level * groups + group] + local_rank;
    if (dst >= cfg.counts_b.x) {
        let clamped = select(0u, dst - level_start, dst >= level_start);
        atomicMin(&draw_args[level * 5u + 1u], clamped);
        return;
    }
    let job = jobs[find_job(tid)];
    let local_idx = tid - job.out_offset;
    let node_level = job.level_flags & 3u;
    let has_l1 = (job.level_flags & 4u) != 0u;
    let has_limbs = (cfg.counts_b.w & FLAG_HAS_LIMBS) != 0u;

    var node_id = 0u;
    var parent_id = NO_PARENT;
    var limb_id = 0u;

    if (node_level > 0u) {
        let idx = job.node_base + local_idx;
        let c = clusters[idx];
        node_id = idx | CLUSTER_BIT;
        parent_id = c.parent_anchor;
        if (has_limbs) {
            limb_id = c.limb_geom & 0xFFFFu;
        }
    } else {
        let placement_id = job.node_base + local_idx;
        node_id = placement_id;
        if (has_l1) {
            let p = job.parent_base + (local_idx >> 2u);
            let is_anchor = (local_idx & 3u) == 0u;
            parent_id = p | select(0u, ANCHOR_BIT, is_anchor);
        }
        if (has_limbs) {
            limb_id = leaf_limbs[min(placement_id, arrayLength(&leaf_limbs) - 1u)];
        }
    }

    let morph_q = (packed_meta >> 13u) & 0x1FFu;
    let morph_u16 = (morph_q * 65535u + 255u) / 511u;
    let limb_morph = (limb_id & 0xFFFFu) | (morph_u16 << 16u);
    let split_t = f32((packed_meta >> 22u) & 0x3FFu) * (1.0 / 1023.0);
    out_packed[dst] = PackedLeaf(
        node_id,
        job.tree_id,
        bitcast<f32>(job.comp_scale_bits),
        limb_morph,
        parent_id,
        split_t,
    );
}
