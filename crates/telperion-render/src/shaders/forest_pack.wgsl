// Batched forest compute packing passes (zero atomics, deterministic order).
// One workgroup per visible tree job compacts foliage (placement_id, tree_id)
// pairs and offsets coarse wood source indices by each tree's base vertex.

struct PackFoliageJob {
    placement_base: u32,
    out_offset: u32,
    count: u32,
    tree_id: u32,
    stride: u32,
    resident_count: u32,
    perm_step: u32,
    _pad2: u32,
};

struct PackWoodJob {
    first_index: u32,
    out_offset: u32,
    index_count: u32,
    base_vertex: u32,
};

@group(0) @binding(0) var<uniform> foliage_pack_params: vec4<u32>;
@group(0) @binding(1) var<storage, read> foliage_jobs: array<PackFoliageJob>;
@group(0) @binding(2) var<storage, read_write> foliage_out: array<vec2<u32>>;

@group(0) @binding(3) var<uniform> wood_pack_params: vec4<u32>;
@group(0) @binding(4) var<storage, read> wood_jobs: array<PackWoodJob>;
@group(0) @binding(5) var<storage, read> wood_src_indices: array<u32>;
@group(0) @binding(6) var<storage, read_write> wood_out_indices: array<u32>;

fn add_mod_u32(x: u32, y: u32, m: u32) -> u32 {
    let rem = m - x;
    return select(x + y, y - rem, y >= rem);
}

fn mul_mod_u32(a_in: u32, b_in: u32, m: u32) -> u32 {
    if (m <= 1u) {
        return 0u;
    }
    var a = a_in % m;
    var b = b_in % m;
    var res = 0u;
    while (a > 0u) {
        if ((a & 1u) != 0u) {
            res = add_mod_u32(res, b, m);
        }
        b = add_mod_u32(b, b, m);
        a = a >> 1u;
    }
    return res;
}

@compute @workgroup_size(256)
fn pack_foliage(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(num_workgroups) num_wg: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
) {
    let job_idx = wg.x + wg.y * num_wg.x;
    if (job_idx >= foliage_pack_params.x) {
        return;
    }
    let job = foliage_jobs[job_idx];
    let step = max(job.stride, 1u);
    let avail = job.resident_count;
    let perm_step = max(job.perm_step, 1u);
    for (var i = lid.x; i < job.count; i += 256u) {
        var local_idx = i * step;
        if (avail > 0u) {
            // Exact coprime golden-ratio bijection over Morton-sorted
            // placements: single ordering for all 1..=avail, strictly
            // duplicate-free, spatially uniform, and 100% prefix-stable.
            local_idx = mul_mod_u32(i, perm_step, avail);
        }
        // A leaf occupies three words, so a valid placement never needs
        // bit 31. Mark the fractional tail without increasing the pair size.
        let tail = select(0u, 0x80000000u, avail > 0u && i + 1u == job.count);
        foliage_out[job.out_offset + i] = vec2<u32>((job.placement_base + local_idx) | tail, job.tree_id);
    }
}

@compute @workgroup_size(256)
fn pack_wood(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(num_workgroups) num_wg: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
) {
    let job_idx = wg.x + wg.y * num_wg.x;
    if (job_idx >= wood_pack_params.x) {
        return;
    }
    let job = wood_jobs[job_idx];
    for (var i = lid.x; i < job.index_count; i += 256u) {
        wood_out_indices[job.out_offset + i] = wood_src_indices[job.first_index + i] + job.base_vertex;
    }
}
