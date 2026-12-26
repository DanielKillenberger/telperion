// Pre-evaluates hierarchical Mid-tier wind joint chains once per joint on the
// GPU right after `wind_grid`, storing each joint's composed deformed pivot in
// `limbs[idx].base_world.xyz` and composed quaternion in `limbs[idx].base_quat`.
// All downstream vertex passes (`vegetation`, `reflection`, `depth_prepass`,
// `shadow`) then read the composed transform in O(1) with zero loop, zero
// `wind_field` texture fetches, and zero per-vertex trigonometry.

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
    base_min_scale: vec4<f32>,
    base_ext_scale: vec4<f32>,
    bark_relief_a: vec4<f32>,
    bark_relief_b: vec4<f32>,
    bark_place: vec4<f32>,
};

struct MidWindJob {
    joint_base: u32,
    joint_count: u32,
    tree_id: u32,
    weight_bits: u32,
};

struct MidWindJobs {
    count: u32,
    _p0: u32,
    _p1: u32,
    _p2: u32,
    items: array<MidWindJob>,
};

@group(0) @binding(0) var<storage, read> trees: array<ForestTreeGpu>;
@group(0) @binding(1) var<storage, read> jobs: MidWindJobs;
@group(0) @binding(2) var<storage, read_write> limbs: array<LimbPose>;

fn twig_slot_count() -> u32 {
    return 0u;
}
fn twig_slot(k: u32) -> mat3x4<f32> {
    return mat3x4<f32>();
}

@compute @workgroup_size(64)
fn eval_mid_joints(@builtin(global_invocation_id) id: vec3<u32>) {
    let tid = id.x;
    if (tid >= jobs.count) {
        return;
    }
    let job = jobs.items[tid];
    let tree = trees[min(job.tree_id, arrayLength(&trees) - 1u)];
    let weight = bitcast<f32>(job.weight_bits);
    let frame_xy = tree.pos_yaw.xz;
    let local = local_wind_basis(tree.sin_cos_mat_h.xy);
    let local_t = transpose(local);
    let is_windy = weight > 0.0 && wind_domain.z > 0.0;

    for (var j = 0u; j < job.joint_count; j++) {
        let idx = job.joint_base + j;
        var joint = limbs[idx];
        let pivot = joint.base_rest.xyz;
        let parent = u32(joint.base_world.w);
        var q_local = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        if (is_windy && joint.base_rest.w != 0.0) {
            let flow = local * wind_at(frame_xy + local_t * pivot.xz).xy;
            let turn = cross(joint.dir.xyz, vec3<f32>(flow.x, 0.0, flow.y)) * joint.base_rest.w;
            q_local = quat_from_rotvec(turn * (weight / (1.0 + 4.0 * length(turn))));
        }
        // `mid_ownership` emits joints root-first (`parent < j`), so the
        // parent's composed `(base_world.xyz, base_quat)` is already written.
        if (parent < j) {
            let pj = limbs[job.joint_base + parent];
            let q_parent = pj.base_quat;
            joint.base_world = vec4<f32>(
                pj.base_world.xyz + qrot(q_parent, pivot - pj.base_rest.xyz),
                joint.base_world.w,
            );
            joint.base_quat = qmul(q_parent, q_local);
        } else {
            joint.base_world = vec4<f32>(pivot, joint.base_world.w);
            joint.base_quat = q_local;
        }
        limbs[idx] = joint;
    }
}
