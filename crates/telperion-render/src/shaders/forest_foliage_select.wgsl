// Shared GPU view-evaluated forest foliage selection & compaction pass:
// evaluates active Mid/Far candidate leaves continuously from camera frustum
// planes, pixels_per_metre, and smooth stratified emergence (`leaf_emerge_scale`),
// culls off-screen and zero-weight leaves before rasterization, selects each
// leaf's coarsest `ElementBucket` level under 0.5 px deviation, and compacts
// surviving `PackedLeaf` records into one shared output buffer with per-level
// indirect draw arguments and `atomicMin` capacity clamping.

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
};

struct ForestTreeGpu {
    pos_yaw: vec4<f32>,
    sin_cos_mat_h: vec4<f32>,
    box_min_radius: vec4<f32>,
    box_ext_prefix: vec4<f32>,
    crown_min_valid: vec4<f32>,
    crown_max_phase: vec4<f32>,
    wind_sway: vec4<f32>,
    curve_shape: vec4<f32>,
    wind_meta: vec4<f32>,
    shadow_meta: vec4<f32>,
};

struct FoliageSelectJob {
    placement_base: u32,
    out_offset: u32,
    count: u32,
    tree_id: u32,
    total_count: u32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
};

struct PackedLeaf {
    placement_id: u32,
    tree_id: u32,
    drawn_scale: f32,
    limb_id: u32,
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

const WORKGROUP: u32 = 256u;
const MAX_LEVELS: u32 = 16u;
const WORDS: u32 = WORKGROUP / 32u;
const THRESHOLD: f32 = 0.5;
const FLAG_CULLING: u32 = 1u;
const FLAG_FORCE_COARSEST: u32 = 2u;
const FLAG_HAS_LIMBS: u32 = 4u;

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
    var drawn_scale = 0.0;
    if (tid < cfg.counts_a.x && cfg.counts_a.y > 0u) {
        let job = jobs[find_job(tid)];
        let local_idx = tid - job.out_offset;
        let placement_id = job.placement_base + local_idx;
        let tree = trees[min(job.tree_id, cfg.counts_b.y - 1u)];

        let base = placement_id * LEAF_WORDS;
        let words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
        let scale = leaf_scale(words);
        let local_seat = leaf_position(words, tree.box_min_radius.xyz, tree.box_ext_prefix.xyz);
        let sin_y = tree.sin_cos_mat_h.x;
        let cos_y = tree.sin_cos_mat_h.y;
        let world_seat_rest = forest_rotate_y(local_seat, sin_y, cos_y) + tree.pos_yaw.xyz;

        let depth = max(dot(world_seat_rest - cfg.eye.xyz, cfg.forward.xyz), cfg.eye.w);
        let reach = tree.box_min_radius.w * scale;
        let prefix_keep = clamp(tree.box_ext_prefix.w, 1e-4, 1.0);
        let dist_keep = leaf_kept(2.0 * reach * cfg.forward.w / max(depth, 1e-4));
        let kept = clamp(min(prefix_keep, dist_keep), 1e-4, 1.0);
        let total_f = f32(max(job.total_count, 1u));
        let rank = (f32(local_idx) + 0.5) / total_f;
        drawn_scale = leaf_emerge_scale_n(kept, rank, total_f);

        if (drawn_scale > 1e-4) {
            let eff_scale = scale * drawn_scale;
            var visible = true;
            if ((cfg.counts_b.w & FLAG_CULLING) != 0u) {
                // Bound the leaf's rotated bounding sphere conservatively around
                // `world_seat_rest` plus the maximum cantilever wind displacement
                // (`<= 0.25 * y + 0.45 * r_xz` at peak bend) so wind gusts never
                // clip leaves swaying into the frustum even on tall 30+ m trees.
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
                } else {
                    // Judge geometric mesh detail against true botanical leaf size
                    // (`scale * pixels`) so prefix density-compensation stretch on
                    // distant Far crowns does not subdivide them into Hero meshes.
                    let pixels = cfg.forward.w / depth;
                    chosen = n_levels - 1u;
                    for (var l = 0u; l < n_levels; l = l + 1u) {
                        if (level_deviation(l) * scale * pixels < THRESHOLD) {
                            chosen = l;
                            break;
                        }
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
        let scale_f16 = pack2x16float(vec2<f32>(drawn_scale, 0.0)) & 0xFFFFu;
        leaf_meta[tid] = (scale_f16 << 16u) | (chosen << 8u) | rank;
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
    var cursor = base;
    var slot_tris = 0u;
    for (var l = 0u; l < n_levels; l = l + 1u) {
        let count = level_counts[l];
        let room = select(0u, max_out - cursor, cursor < max_out);
        let drawn = min(count, room);
        starts[l * slot_words] = min(cursor, max_out);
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
    let placement_id = job.placement_base + (tid - job.out_offset);
    let drawn_scale = unpack2x16float(packed_meta >> 16u).x;
    var limb_id = 0u;
    if ((cfg.counts_b.w & FLAG_HAS_LIMBS) != 0u) {
        limb_id = leaf_limbs[min(placement_id, arrayLength(&leaf_limbs) - 1u)];
    }
    out_packed[dst] = PackedLeaf(placement_id, job.tree_id, drawn_scale, limb_id);
}
