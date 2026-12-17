// Negative blend identifies the compact base page. Each surviving joint
// turns about its own rest pivot, then inherits every ancestor's rotation.
// The pivot itself is fixed by the local rotation, including during fades.
fn forest_wind(p: vec3f, tree: ForestTreeGpu, owner: u32) -> LimbTransform {
    let yaw = tree.sin_cos_mat_h.xy;
    let local = mat2x2f(yaw.y, yaw.x, -yaw.x, yaw.y);
    let origin = tree.pos_yaw.xz;
    let velocity = local * wind_at(origin).xy;
    let count = u32(tree.wind_meta.y);
    let base = u32(tree.wind_meta.x);
    let blend = tree.wind_meta.z;
    let sway = tree.wind_sway.xyw;
    var pose = LimbTransform(p, vec4f(0,0,0,1), 0.0);
    if (count > 0u && blend > 0.0) {
        let limb = limbs[base + min(owner, count - 1u)];
        pose = blend_far_wind(p, eval_limb(p, limb), sway, blend);
    } else {
        var i = owner;
        for (var depth = 0u; depth < count && i < count; depth++) {
            let joint = limbs[base + i];
            let pivot = joint.base_rest.xyz;
            let flow = local * wind_at(origin + transpose(local) * pivot.xz).xy;
            let turn = cross(joint.dir.xyz, vec3f(flow.x,0,flow.y));
            let q = quat_from_rotvec(turn * (-blend * joint.base_rest.w));
            pose.pos = pivot + qrot(q, pose.pos - pivot);
            pose.rot = qmul(q, pose.rot);
            i = u32(joint.base_world.w);
        }
        let trunk = blend_far_wind(pose.pos, pose, sway, 0.0);
        pose = LimbTransform(trunk.pos, qmul(trunk.rot, pose.rot), 0.0);
    }
    if (wind_domain.z == 0.0) { return pose; }
    return gust_transform(pose, velocity, tree.sin_cos_mat_h.w);
}
