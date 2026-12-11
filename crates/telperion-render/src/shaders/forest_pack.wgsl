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
    _pad1: u32,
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
    let avail_f = f32(avail);
    for (var i = lid.x; i < job.count; i += 256u) {
        var local_idx = i * step;
        if (avail > 0u) {
            if (job.count >= avail) {
                local_idx = min(i, avail - 1u);
            } else {
                // Base-2 Van der Corput sequence over Morton-sorted placements:
                // 100% spatially uniform across the 3D crown AND 100% prefix-stable
                // as `job.count` grows (existing shadow leaves never relocate).
                let u = f32(reverseBits(i)) * (1.0 / 4294967296.0);
                local_idx = min(u32(u * avail_f), avail - 1u);
            }
        }
        foliage_out[job.out_offset + i] = vec2<u32>(job.placement_base + local_idx, job.tree_id);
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
