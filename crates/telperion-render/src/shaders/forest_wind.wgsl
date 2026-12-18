// A compact owner (static wood, mirror, or base caster), a detail owner
// (leaf, organ or detail caster), or whichever curve page is on screen.
const DETAIL_OWNER = 0u;
const BASE_OWNER = 1u;
const CURVE_OWNER = 2u;

// Mid joints follow their parents up to the root. Rotation about a
// child's own pivot leaves its collar on the parent even during a glide.
fn forest_wind(p: vec3f, frame: vec4f, height: f32, sway: vec3f,
               descriptor: vec3f, owner: u32, page: u32, foliage: bool) -> LimbTransform {
    let base = u32(descriptor.x);
    let count = u32(descriptor.y);
    let resident = count > 0u && descriptor.z >= 0.0;
    var joint_base = base;
    var joint_count = count;
    var mid = owner;
    var weight = -descriptor.z;
    var hero = LimbTransform(p, vec4f(0,0,0,1), 0.0);
    if (resident) {
        // The two arrays share a buffer. Rest-geometry links cross in
        // either direction, independent of run numbering on each page.
        let header = limbs[base];
        let compact = page == BASE_OWNER || (page == CURVE_OWNER && header.twig_reach.w < 0.0);
        joint_base += count;
        joint_count = u32(abs(header.twig_reach.w));
        weight = 0.0;
        if (joint_count > 0u) { weight = limbs[joint_base].dir.w; }
        var index = owner;
        if (compact && owner < joint_count) {
            index = u32(limbs[joint_base + owner].bend.w);
        }
        let limb = limbs[base + min(index, count - 1u)];
        if (!compact) { mid = u32(limb.twig_reach.z); }
        if (descriptor.z > 0.0) {
            if (foliage) { hero = eval_bearer(p, limb); }
            else { hero = eval_limb(p, limb); }
        }
        if (descriptor.z >= 1.0) { return placed_wind(hero, height, frame); }
    }
    var pose = LimbTransform(p, vec4f(0,0,0,1), 0.0);
    if (weight > 0.0 && wind_domain.z > 0.0) {
        let local = local_wind_basis(frame.zw);
        for (var depth = 0u; depth < joint_count && mid < joint_count; depth++) {
            let joint = limbs[joint_base + mid];
            let pivot = joint.base_rest.xyz;
            let flow = local * wind_at(frame.xy + transpose(local) * pivot.xz).xy;
            let turn = cross(joint.dir.xyz, vec3f(flow.x,0,flow.y)) * joint.base_rest.w;
            let q = quat_from_rotvec(turn * (weight / (1.0 + 4.0 * length(turn))));
            pose.pos = pivot + qrot(q, pose.pos - pivot);
            pose.rot = qmul(q, pose.rot);
            mid = u32(joint.base_world.w);
        }
    }
    let trunk = blend_far_wind(pose.pos, pose, sway, 0.0);
    pose = LimbTransform(trunk.pos, qmul(trunk.rot, pose.rot), 0.0);
    if (resident && descriptor.z > 0.0) {
        let t = smoothstep(0.0, 1.0, descriptor.z);
        let sign_q = select(1.0, -1.0, dot(pose.rot, hero.rot) < 0.0);
        pose = LimbTransform(mix(pose.pos, hero.pos, t),
            normalize(mix(pose.rot, hero.rot * sign_q, t)), hero.gust * t);
    }
    return placed_wind(pose, height, frame);
}
