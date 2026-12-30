// Shared GPU view-evaluated forest foliage selection & compaction pass:
// goes from a crown's widest groups to those in them, down to its leaves,
// by how wide a group is on screen, culls off-screen and zero-scale nodes
// before rasterization, selects each surviving node's `ElementBucket` level with
// continuous vertex geomorph factor `lod_morph` over `[0.35 px, 0.70 px]` at the finest,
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
    counts_c: vec4<u32>,    // x = vertex_count, y = disjoint_mask, z = total_levels, w = how many leaves can have a record
    section: vec4f,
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
    parent_base: u32,       // the first group of level 1, or NO_PARENT
    size: f32,              // how wide the level's groups count for being split, in metres
    level_flags: u32,       // bits 0..1: node_level (0..3), bit 3: finest, bits 4..15: how far leaves leave their groups, bits 16..31: prefix_mod
    comp_scale_bits: u32,   // bitcast<f32> = area compensation scale
    share: f32,             // the share of its size a leaf's shape is chosen for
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
@group(0) @binding(12) var<storage, read> clusters: array<ClusterNodeGpu>;

const WORKGROUP: u32 = 256u;
const MAX_LEVELS: u32 = 16u;
/// Where in `draw_args` its records' dispatch lies.
const RECORD_ARGS: u32 = MAX_LEVELS * 5u;
const WORDS: u32 = WORKGROUP / 32u;
const FLAG_CULLING: u32 = 1u;
const FLAG_FORCE_COARSEST: u32 = 2u;
const FLAG_STILL_AIR: u32 = 4u;
const FLAG_WOODLAND: u32 = 8u;
const CLUSTER_BIT: u32 = 0x80000000u;
/// Its level is the finest this pass draws: none of its groups split.
const JOB_FINEST: u32 = 8u;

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

fn cluster_pos(c: ClusterNodeGpu, tree: ForestTreeGpu) -> vec3<f32> {
    return leaf_position(cluster_words(c), tree.box_min_overlap.xyz, tree.box_ext_prefix.xyz);
}

fn crown_leaf(id: u32) -> CrownLeaf {
    let i = id * CROWN_WORDS;
    return CrownLeaf(vec3u(placements[i], placements[i + 1u], placements[i + 2u]),
        placements[i + 3u], placements[i + 4u]);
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

/// Work in split-band units. The woodland's old cell width can shrink
/// with distance even as its representative stretches over a whole spray.
/// Project the shape actually drawn, using the near side of its sphere.
fn cluster_screen_err(c: ClusterNodeGpu, size: f32, tree: ForestTreeGpu,
                      prefix_mod: f32, scale: f32) -> f32 {
    let seat = forest_world_seat(cluster_pos(c, tree), tree);
    let depth = max(dot(seat - cfg.eye.xyz, cfg.forward.xyz), cfg.eye.w);
    let width = size * (cfg.forward.w / depth) * prefix_mod;
    if ((cfg.counts_b.w & FLAG_WOODLAND) == 0u) { return width; }
    if ((cfg.counts_b.w & FLAG_FORCE_COARSEST) != 0u) { return width * 0.45; }
    let range_m = distance(seat, cfg.eye.xyz);
    let elevation = (seat.y - cfg.eye.y) / max(range_m, 0.1);
    let away = smoothstep(26.0, 34.0, range_m) * (1.0 - smoothstep(0.192, 0.24, elevation));
    if (away == 0.0) { return width; }
    let stretch = crown_stretch(c.shape);
    let unit = scale * leaf_scale(cluster_words(c));
    let local = leaf_rotation(c.w0) * (cfg.sphere.xyz * stretch * unit);
    let centre = seat + forest_rotate_y(local, tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y);
    let radius = cfg.sphere.w * unit * max(1.0, max(stretch.x, stretch.z));
    let z = max(cfg.eye.w, dot(centre - cfg.eye.xyz, cfg.forward.xyz) - radius);
    let diameter = 2.0 * radius * cfg.forward.w / z;
    let band = cfg.morph_split.zw;
    let projected = band.x + (band.y - band.x) * ((diameter - 12.0) / 6.0);
    return mix(width, projected, away);
}

/// The place in the page of the group `c` lies in, or NO_PARENT, under its
/// anchor bit. `base` is where the tree's groups start.
fn group_parent(c: ClusterNodeGpu, base: u32) -> u32 {
    let none = (c.parent_anchor & NO_PARENT) == NO_PARENT;
    return c.parent_anchor + select(base, 0u, none);
}

/// Effective width on screen of cluster `node_idx`, clamped below each
/// ancestor by `band_w = split_hi - split_lo` per hierarchy level:
///   eff_err(root)  = raw_err(root)
///   eff_err(child) = min(raw_err(child), eff_err(parent) - band_w)
///
/// Guarantees strict monotonicity `eff_err(parent) >= eff_err(child) + band_w`,
/// so no descendant can split while any ancestor is still morphing, AND every
/// level handoff starts continuously at `split_t = 0.0` with zero jump even
/// when a child lies closer to the camera than its parent.
fn cluster_eff_err(node_idx: u32, base: u32, size: f32, tree: ForestTreeGpu, prefix_mod: f32, band_w: f32, scale: f32) -> f32 {
    let n0 = clusters[node_idx];
    var err = cluster_screen_err(n0, size, tree, prefix_mod, scale);
    var p = group_parent(n0, base) & NO_PARENT;
    var shift = band_w;
    var wide = 2.0 * size;
    for (var hop = 0u; hop < 3u; hop = hop + 1u) {
        if (p == NO_PARENT) {
            break;
        }
        let anc = clusters[p];
        err = min(err, cluster_screen_err(anc, wide, tree, prefix_mod, scale) - shift);
        p = group_parent(anc, base) & NO_PARENT;
        shift = shift + band_w;
        wide = 2.0 * wide;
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
        let comp_scale = bitcast<f32>(job.comp_scale_bits);
        let prefix_mod = f32((job.level_flags >> 16u) & 0xFFFFu) * (1.0 / 65535.0);

        let morph_lo = cfg.morph_split.x;
        let morph_hi = cfg.morph_split.y;
        let split_lo = cfg.morph_split.z;
        let split_hi = cfg.morph_split.w;
        let band_w = max(split_hi - split_lo, 1e-4);
        // The finest groups open no further than the tree's detail is in.
        let leaves = f32((job.level_flags >> 4u) & 0xFFFu) * (1.0 / 4095.0);
        let opens = select(split_lo + leaves * band_w, 1e9, leaves >= 1.0);

        // The node, its shape and the group it lies in.
        let id = job.node_base + local_idx;
        var words = vec3u(0u);
        var shape = 0u;
        var parent = NO_PARENT;
        if (node_level > 0u) {
            let own = clusters[id];
            words = cluster_words(own);
            shape = own.shape;
            parent = group_parent(own, job.parent_base);
        } else {
            let own = crown_leaf(id);
            words = own.words;
            shape = own.shape;
            if (job.parent_base != NO_PARENT) {
                parent = crown_parent(own.info, job.parent_base);
            }
        }
        let p_idx = parent & NO_PARENT;
        let is_anchor = (parent & ANCHOR_BIT) != 0u;

        // It is drawn iff the group it lies in splits and it does not: `eff_err`
        // falls by at least `band_w` from a group to those in it, so exactly one
        // level is drawn, and two while one turns into the next.
        var own_err = 0.0;
        if (node_level > 0u && (job.level_flags & JOB_FINEST) == 0u) {
            own_err = cluster_screen_err(clusters[id], job.size, tree, prefix_mod, comp_scale);
            if (node_level == 1u) {
                own_err = min(own_err, opens);
            }
        }
        var emit_node = own_err <= split_lo;
        if (p_idx != NO_PARENT) {
            var eff_p = cluster_eff_err(p_idx, job.parent_base, 2.0 * job.size, tree, prefix_mod, band_w, comp_scale);
            if (node_level == 0u) {
                eff_p = min(eff_p, opens);
            }
            split_t = smoothstep(split_lo, split_hi, eff_p);
            emit_node = eff_p > split_lo && min(own_err, eff_p - band_w) <= split_lo
                && (is_anchor || split_t > 1e-5);
        }

        var local_seat = leaf_position(words, tree.box_min_overlap.xyz, tree.box_ext_prefix.xyz);
        let own_scale = leaf_scale(words);
        var eff_scale = own_scale * comp_scale;
        var geom_scale = own_scale * crown_leaf_share(shape);
        var stretch = crown_stretch(shape);
        if (p_idx != NO_PARENT && split_t < 1.0) {
            let p_node = clusters[p_idx];
            local_seat = mix(cluster_pos(p_node, tree), local_seat, split_t);
            if (is_anchor) {
                let p_scale = leaf_scale(cluster_words(p_node));
                eff_scale = comp_scale * sqrt(max(mix(p_scale * p_scale, own_scale * own_scale, split_t * split_t), 0.0));
                geom_scale = mix(p_scale * crown_leaf_share(p_node.shape), geom_scale, split_t);
                stretch = crown_stretch_between(p_node.shape, shape, split_t);
            } else {
                eff_scale *= split_t;
            }
        }

        // A cleared log has no crown left to draw.
        if (emit_node && eff_scale > 1e-5 && !fell_cleared(tree.fell)) {
            let world_seat_rest = forest_world_seat(local_seat, tree);
            var visible = true;
            if ((cfg.counts_b.w & FLAG_CULLING) != 0u) {
                let s_height = clamp(local_seat.y * tree.wind_sway.w, 0.0, 1.0);
                let sway = (0.30 * abs(local_seat.y) + 0.50 * length(local_seat.xz)) * s_height;
                let sway_pad = select(sway + 0.25, 0.25, (cfg.counts_b.w & FLAG_STILL_AIR) != 0u);
                let reach = eff_scale * max(1.0, max(stretch.x, stretch.z));
                let cull_radius = (length(cfg.sphere.xyz) + cfg.sphere.w) * reach + sway_pad;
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
                    let scale_px = geom_scale * pixels * job.share;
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
        starts[s_base + 4u] = min(max_out, cfg.counts_c.w);
        let section = select(vec4f(0.0), cfg.section, l <= 1u);
        for (var j = 0u; j < 4u; j++) {
            starts[s_base + 8u + j] = bitcast<u32>(section[j]);
        }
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
    // Its records' dispatch (`forest_leaf_record.wgsl`), behind the draws.
    let recorded = min(max_out, cfg.counts_c.w);
    let count = min(slot_total, recorded - min(base, recorded));
    let rows = (count + 64u * RECORD_ROW - 1u) / (64u * RECORD_ROW);
    starts[5] = base;
    starts[6] = count;
    atomicStore(&draw_args[RECORD_ARGS], select(RECORD_ROW, (count + 63u) / 64u, rows <= 1u));
    atomicStore(&draw_args[RECORD_ARGS + 1u], rows);
    atomicStore(&draw_args[RECORD_ARGS + 2u], 1u);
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

    let id = job.node_base + local_idx;
    var node_id = id;
    var parent_id = NO_PARENT;
    var limb_id = 0u;
    if (node_level > 0u) {
        let c = clusters[id];
        node_id = id | CLUSTER_BIT;
        parent_id = group_parent(c, job.parent_base);
        limb_id = c.shape & 0xFFFFu;
    } else {
        let own = crown_leaf(id);
        limb_id = own.shape & 0xFFFFu;
        if (job.parent_base != NO_PARENT) {
            parent_id = crown_parent(own.info, job.parent_base);
        }
    }

    let morph_q = (packed_meta >> 13u) & 0x1FFu;
    let morph_u16 = (morph_q * 65535u + 255u) / 511u;
    let limb_morph = limb_id | (morph_u16 << 16u);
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
