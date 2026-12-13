// Hierarchical rigid-joint wind evaluation (shared across wood, foliage,
// depth prepass, and shadow passes so wood, leaves, flowers, and cast shadows
// move in exact lockstep with zero stretching or collar seams).

struct LimbPose {
    base_rest: vec4<f32>,  // xyz = rest collar pivot, w = 1 / length
    base_world: vec4<f32>, // xyz = deformed world pivot, w = local gust [0..2.5]
    base_quat: vec4<f32>,  // xyzw = inherited ancestor world quaternion
    dir: vec4<f32>,        // xyz = rest unit axis, |w| = flexibility weight, w < 0 = ground-anchored trunk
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
    let s = clamp(select(proj, pos.y, limb.dir.w < 0.0) * limb.base_rest.w, 0.0, 1.0);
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

/// Blends a Hero hierarchical `LimbTransform` from the tree's 1-cantilever
/// `FarWindState` pose at `blend = 0` to full hierarchical displacement at
/// `blend = 1`, so Mid <-> Hero crossfades overlap spatially with zero wind
/// double-vision ghosting. Completely dormant when `far_sway.z <= 0` or `blend >= 1`.
fn blend_far_wind(
    rest_pos: vec3<f32>,
    hero: LimbTransform,
    far_sway: vec3<f32>,
    blend: f32,
) -> LimbTransform {
    if (far_sway.z <= 0.0 || blend >= 1.0) {
        return hero;
    }
    let s = clamp(rest_pos.y * far_sway.z, 0.0, 1.0);
    let rv = vec3<f32>(far_sway.y, 0.0, -far_sway.x);
    let q_chord = quat_from_rotvec(rv * (0.5 * s));
    let q_tan = quat_from_rotvec(rv * s);
    let far_pos = qrot(q_chord, vec3<f32>(0.0, rest_pos.y, 0.0))
        + qrot(q_tan, vec3<f32>(rest_pos.x, 0.0, rest_pos.z));
    let t = clamp(blend, 0.0, 1.0);
    let smooth_t = t * t * (3.0 - 2.0 * t);
    var out: LimbTransform;
    out.pos = mix(far_pos, hero.pos, smooth_t);
    let sign_q = select(1.0, -1.0, dot(q_tan, hero.rot) < 0.0);
    out.rot = normalize(mix(q_tan, hero.rot * sign_q, smooth_t));
    out.gust = hero.gust * smooth_t;
    return out;
}

// Rigid petiole-hinged leaf flutter: pure pitch (blade cross-axis) and roll
// (midrib twist) around the petiole origin (0, 0, 0). Preserves exact blade
// geometry while rotating normals for natural canopy shimmer.
// Frequencies stay strictly constant in `t` (never multiplied by time-varying
// gust_env, which would cause phase-chirp strobe flicker) and neighboring
// leaves move semi-coherently as a leafy cluster rather than per-leaf static.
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
    let leaf_soft = clamp(flutter_amp / 0.036, 0.0, 1.4);
    let gust_env = clamp(local_gust, 0.0, 1.4);
    // Smooth saturation so high wind streams leaves back instead of strobing.
    let flutter = gust_env / (1.0 + 0.55 * gust_env);
    let micro_phase = (f32(id & 63u) / 64.0) * 1.4;
    let spatial = dot(seat, vec3<f32>(0.55, 0.35, 0.65));
    let f1 = t * 2.9 + spatial + micro_phase;
    let f2 = t * 4.8 - spatial * 0.8 + micro_phase * 1.618;
    let pitch = (0.65 * sin(f1) + 0.35 * sin(f2)) * (0.17 * flutter * leaf_soft);
    let roll = (0.65 * cos(f1 * 0.83 + 0.8) + 0.35 * sin(f2 * 1.13 + 1.9))
        * (0.13 * flutter * leaf_soft);
    // Sustained downwind leaf lay-back under high wind pressure.
    let lean = 0.20 * flutter * leaf_soft;
    return quat_from_rotvec(vec3<f32>(pitch + lean, roll, 0.0));
}
