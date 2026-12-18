// Wind-tracked cyan wireframe collision capsule overlay.
// Drawn at the end of the solo vegetation pass with depth writes disabled:
// visible edges render in high-contrast cyan (`fragment_visible`) and occluded
// edges render at low opacity (`fragment_occluded`).

@group(1) @binding(0) var<storage, read> limbs: array<LimbPose>;

struct OverlayVarying {
    @builtin(position) clip: vec4<f32>,
};

@vertex
fn vertex(
    @location(0) local: vec3<f32>,
    @location(1) end_select: f32,
    @location(2) a_radius: vec4<f32>,
    @location(3) b: vec3<f32>,
    @location(4) limb: u32,
) -> OverlayVarying {
    let a = a_radius.xyz;
    let radius = a_radius.w;
    let delta = b - a;
    let seg_len = length(delta);
    let axis = select(vec3<f32>(0.0, 1.0, 0.0), delta / max(seg_len, 1e-6), seg_len > 1e-6);
    let ref_up = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), abs(axis.y) < 0.99);
    let t_x = normalize(cross(ref_up, axis));
    let t_z = cross(axis, t_x);

    let anchor = mix(a, b, end_select);
    var pos = anchor + (t_x * local.x + axis * local.y + t_z * local.z) * radius;

    if (wind_domain.z > 0.0 || u.wind.z > 0.0 || u.contact.x > 0.0) {
        let idx = min(limb, arrayLength(&limbs) - 1u);
        let xform = studio_wind(blend_far_wind(pos, eval_limb(pos, limbs[idx]), u.motion_gust.yzw, u.plate_profile.z), u.motion_trunk.x);
        pos = xform.pos;
    }

    var out: OverlayVarying;
    out.clip = u.view_projection * vec4<f32>(pos, 1.0);
    return out;
}

@fragment
fn fragment_visible() -> @location(0) vec4<f32> {
    return vec4<f32>(0.22, 0.94, 0.98, 0.92);
}

@fragment
fn fragment_occluded() -> @location(0) vec4<f32> {
    return vec4<f32>(0.22, 0.94, 0.98, 0.20);
}
