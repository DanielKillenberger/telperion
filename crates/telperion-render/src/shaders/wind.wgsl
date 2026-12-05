// Hierarchical rigid-joint wind evaluation (shared across wood, foliage,
// depth prepass, and shadow passes so wood, leaves, flowers, and cast shadows
// move in exact lockstep with zero stretching or collar seams).

struct LimbPose {
    base_rest: vec4<f32>,  // xyz = rest collar pivot, w = 1 / length
    base_world: vec4<f32>, // xyz = deformed world pivot, w = local gust [0..2.5]
    base_quat: vec4<f32>,  // xyzw = inherited ancestor world quaternion
    dir: vec4<f32>,        // xyz = rest unit axis, w = depth flexibility weight
    bend: vec4<f32>,       // xyz = local cantilever bend rotation vector (rad)
};

struct LimbTransform {
    pos: vec3<f32>,
    rot: vec4<f32>,
    gust: f32,
};

fn qmul(a: vec4<f32>, b: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(
        a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
        a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
        a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
    );
}

fn qrot(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

fn quat_from_rotvec(r: vec3<f32>) -> vec4<f32> {
    let angle = length(r);
    if (angle < 1e-5) {
        return normalize(vec4<f32>(0.5 * r, 1.0));
    }
    let half = 0.5 * angle;
    return vec4<f32>(r * (sin(half) / angle), cos(half));
}

// Rigid, length-preserving cantilever rotation around `limb`'s collar pivot,
// composed onto the ancestor chain (`base_world`, `base_quat`). Matches CPU
// `WindSolver::substep` identically for seamless branch forks.
fn eval_limb(pos: vec3<f32>, limb: LimbPose) -> LimbTransform {
    let rel = pos - limb.base_rest.xyz;
    let proj = dot(rel, limb.dir.xyz);
    let s = clamp(proj * limb.base_rest.w, 0.0, 1.0);
    let axial = limb.dir.xyz * proj;
    let off = rel - axial;
    let q_chord = quat_from_rotvec(limb.bend.xyz * (0.5 * s));
    let q_tan = quat_from_rotvec(limb.bend.xyz * s);
    let local_pos = qrot(q_chord, axial) + qrot(q_tan, off);
    var out: LimbTransform;
    out.pos = limb.base_world.xyz + qrot(limb.base_quat, local_pos);
    out.rot = qmul(limb.base_quat, q_tan);
    out.gust = limb.base_world.w;
    return out;
}

// Rigid petiole-hinged leaf flutter: pure pitch (blade cross-axis) and roll
// (midrib twist) around the petiole origin (0, 0, 0). Preserves exact blade
// geometry while rotating normals for living sunlit canopy shimmer.
fn leaf_hinge_quat(
    seat: vec3<f32>,
    id: u32,
    t: f32,
    local_gust: f32,
    flutter_amp: f32,
) -> vec4<f32> {
    if (local_gust <= 1e-4 || flutter_amp <= 1e-5) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let leaf_soft = clamp(flutter_amp / 0.036, 0.0, 1.5);
    let gust_env = clamp(local_gust, 0.0, 1.8);
    let h = f32(id & 4095u) * 0.00963829;
    let spatial = dot(seat, vec3<f32>(1.3, 0.9, 1.7));
    let f1 = t * (4.6 + 3.8 * gust_env) + h + spatial;
    let f2 = t * (7.9 + 5.2 * gust_env) + h * 1.73 - spatial * 1.3;
    let pitch = (0.58 * sin(f1) + 0.42 * sin(f2)) * (0.28 * gust_env * leaf_soft);
    let roll = (0.62 * cos(f1 * 0.87 + 0.9) + 0.38 * sin(f2 * 1.19 + 2.1))
        * (0.22 * gust_env * leaf_soft);
    let lean = 0.14 * gust_env * gust_env * leaf_soft;
    return quat_from_rotvec(vec3<f32>(pitch + lean, roll, 0.0));
}
