// Hierarchical rigid-joint wind evaluation (shared across wood, foliage,
// depth prepass, and shadow passes so wood, leaves, flowers, and cast shadows
// move in exact lockstep with zero stretching or collar seams).

struct LimbPose {
    base_rest: vec4<f32>,  // xyz = rest collar pivot, w = 1 / length
    base_world: vec4<f32>, // xyz = deformed world pivot, w = local gust [0..2.5]
    base_quat: vec4<f32>,  // xyzw = inherited ancestor world quaternion
    dir: vec4<f32>,        // xyz = rest unit axis, |w| = flexibility weight, w < 0 = ground-anchored trunk
    bend: vec4<f32>,       // xyz = local cantilever bend rotation vector (rad)
    twig: vec4<f32>,       // xyz = the twigs' lag rotation vector (rad, rest-limb space), w = core radius
    twig_reach: vec4<f32>, // x = how far past the core the twigs reach, y = how far along the chord its root wood stands
};

// The most a twig turns from everything on it, in radians (`twig.rs`).
const TWIG_MAX_FLEX: f32 = 0.6;
// The share of a limb's reach its twigs bend over (`twig.rs`).
const TWIG_BEND: f32 = 0.5;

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

fn quat_square(q: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(q.xyz * (2.0 * q.w), 2.0 * q.w * q.w - 1.0);
}

fn quat_from_rotvec(r: vec3<f32>) -> vec4<f32> {
    let angle = length(r);
    if (angle < 1e-5) {
        return normalize(vec4<f32>(0.5 * r, 1.0));
    }
    let half = 0.5 * angle;
    return vec4<f32>(r * (sin(half) / angle), cos(half));
}

// The squared distance between the segment from `p` along `u` and the one
// from `q` along `v`, where `inverse` is one over `v`'s squared length, or
// zero for a `v` of no length (`apart_sq` in `twig.rs`).
fn twig_apart_sq(p: vec3<f32>, u: vec3<f32>, q: vec3<f32>, v: vec3<f32>, inverse: f32) -> f32 {
    let r = p - q;
    let a = dot(u, u);
    let inv_a = select(0.0, 1.0 / a, a > 0.0);
    let b = dot(u, v);
    let c = dot(u, r);
    let f = dot(v, r);
    let denom = a - b * b * inverse;
    var s = select(0.0, clamp((b * f * inverse - c) / denom, 0.0, 1.0), denom > 1e-9);
    var t = (b * s + f) * inverse;
    if (t < 0.0) {
        t = 0.0;
        s = clamp(-c * inv_a, 0.0, 1.0);
    } else if (t > 1.0) {
        t = 1.0;
        s = clamp((b - c) * inv_a, 0.0, 1.0);
    }
    let gap = r + u * s - v * t;
    return dot(gap, gap);
}

// What the wood too fine to be a limb does on top of its limb's pose
// (`flex` in `twig.rs`): past the limb's core a point rides its lever, which
// bends from its foot on the core as a cantilever, an arc over the inner
// `TWIG_BEND` of the limb's reach and straight beyond, by the twigs' lag
// behind the limb and by every contact impulse that reaches its line. Root
// wood, at or before `twig_reach.y` along the chord, takes none of it.
// Nothing is added to a tree no wind or contact has moved.
fn flex_twig(rel: vec3<f32>, limb: LimbPose, posed: LimbTransform) -> LimbTransform {
    let len = 1.0 / max(limb.base_rest.w, 1e-6);
    let stands = clamp(dot(rel, limb.dir.xyz), 0.0, len);
    let lever_rest = rel - limb.dir.xyz * stands;
    let far = length(lever_rest);
    let lever_len = far - limb.twig.w;
    let root = limb.twig_reach.y;
    let free = select(1.0, clamp((stands - root) / limb.twig.w, 0.0, 1.0), root > 0.0);
    let slots = twig_slot_count();
    if (lever_len <= 0.0 || free == 0.0 || (slots == 0u && all(limb.twig.xyz == vec3<f32>(0.0)))) {
        return posed;
    }
    let along = qrot(posed.rot, lever_rest / far);
    let lever = along * lever_len;
    let foot = posed.pos - lever;
    let reach = max(limb.twig_reach.x, lever_len);
    var turn = qrot(posed.rot, limb.twig.xyz);
    for (var k = 0u; k < slots; k++) {
        let slot = twig_slot(k);
        if (slot[0].w <= 0.0) {
            continue;
        }
        let gap = twig_apart_sq(foot, along * reach, slot[0].xyz, slot[1].xyz, slot[1].w);
        let weight = 1.0 - gap / slot[0].w / slot[0].w;
        if (weight > 0.0) {
            turn += cross(along, slot[2].xyz) * (weight * weight);
        }
    }
    // A twig's twist about its own line moves nothing on it.
    turn -= along * dot(turn, along);
    let angle = length(turn);
    if (angle == 0.0) {
        return posed;
    }
    turn *= free * min(1.0, TWIG_MAX_FLEX / angle);
    let bend = TWIG_BEND * reach;
    let arc = min(lever_len, bend);
    let here = turn * (arc / bend);
    let half = 0.5 * length(here);
    let chord = select(1.0, sin(half) / max(half, 1e-3), half > 1e-3);
    let end = qrot(quat_from_rotvec(0.5 * here), along) * (arc * chord)
        + qrot(quat_from_rotvec(here), along) * (lever_len - arc);
    var out = posed;
    out.pos = posed.pos + (end - lever);
    out.rot = normalize(qmul(quat_from_rotvec(here), posed.rot));
    return out;
}

// Rigid, length-preserving cantilever rotation around `limb`'s collar pivot,
// composed onto the ancestor chain (`base_world`, `base_quat`), then the
// limb's twigs' flex on it. Matches CPU `WindSolver::substep` identically
// for seamless branch forks.
fn eval_bearer(pos: vec3<f32>, limb: LimbPose) -> LimbTransform {
    let rel = pos - limb.base_rest.xyz;
    let proj = dot(rel, limb.dir.xyz);
    let s = clamp(select(proj, pos.y, limb.dir.w < 0.0) * limb.base_rest.w, 0.0, 1.0);
    let axial = limb.dir.xyz * proj;
    let off = rel - axial;
    let q_chord = quat_from_rotvec(limb.bend.xyz * (0.5 * s));
    let q_tan = quat_square(q_chord);
    let local_pos = qrot(q_chord, axial) + qrot(q_tan, off);
    var out: LimbTransform;
    out.pos = limb.base_world.xyz + qrot(limb.base_quat, local_pos);
    out.rot = qmul(limb.base_quat, q_tan);
    out.gust = limb.base_world.w;
    return flex_twig(rel, limb, out);
}

// Leaves and flowers never map to passive supports. Only wood and
// its contact geometry need to evaluate a possible ground pin.
fn eval_limb(pos: vec3<f32>, limb: LimbPose) -> LimbTransform {
    var out = eval_bearer(pos, limb);
    // Only the passive root row carries a contact height.
    if (limb.bend.w > 0.0 && pos.y < limb.bend.w) {
        let w = smoothstep(0.0, limb.bend.w, pos.y);
        out.pos = mix(pos, out.pos, w);
        out.rot = normalize(mix(vec4f(0.0,0.0,0.0,1.0), out.rot, w));
    }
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
    let q_tan = quat_square(q_chord);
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

// All colour and depth passes read the same texels and domain. A zero
// reciprocal width leaves calm frames independent of the texture contents.
@group(0) @binding(4) var<uniform> wind_domain: vec4f;
@group(0) @binding(5) var wind_field: texture_2d<f32>;
@group(0) @binding(6) var wind_linear: sampler;

fn wind_at(xz: vec2f) -> vec3f {
    if (wind_domain.z == 0.0) { return vec3f(0.0); }
    let uv = (xz - wind_domain.xy) * wind_domain.z + 0.5;
    return textureSampleLevel(wind_field, wind_linear, uv, 0.0).xyz;
}

// An additional world-space sway shared across a whole tree. Evaluating
// on the already deformed position keeps coincident collars coincident.
fn gust_transform(pose: LimbTransform, velocity: vec2f, height: f32) -> LimbTransform {
    let v_len = length(velocity);
    if (v_len <= 1e-6) {
        return pose;
    }
    let s = clamp(pose.pos.y / max(height, 0.5), 0.0, 1.0);
    let rv = vec3f(velocity.y, 0.0, -velocity.x) * (0.105 * s / (1.0 + 0.35 * v_len));
    let q_half = quat_from_rotvec(0.5 * rv);
    let q = quat_square(q_half);
    let p = qrot(q_half, vec3f(0.0, pose.pos.y, 0.0))
        + qrot(q, vec3f(pose.pos.x, 0.0, pose.pos.z));
    return LimbTransform(p, qmul(q, pose.rot), max(pose.gust, v_len));
}

fn local_wind_basis(yaw: vec2f) -> mat2x2f {
    return mat2x2f(yaw.y, yaw.x, -yaw.x, yaw.y);
}

fn placed_wind(pose: LimbTransform, height: f32, frame: vec4f) -> LimbTransform {
    if (wind_domain.z == 0.0) { return pose; }
    return gust_transform(pose, local_wind_basis(frame.zw) * wind_at(frame.xy).xy, height);
}

fn studio_wind(pose: LimbTransform, height: f32) -> LimbTransform {
    if (wind_domain.z == 0.0) { return pose; }
    return gust_transform(pose, wind_at(vec2f(0.0)).xy, height);
}
