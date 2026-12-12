// Batched Mid/Far forest wood pass: reads shared 40-byte WoodArena vertices,
// reads raw per-vertex tree_id from word 9, applies 1-cantilever quadratic trunk
// sway and rigid yaw/translation, and shades filtered bark with sun, sky
// hemisphere, shadow map, and aerial perspective.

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

struct ForestMaterialGpu {
    bark: vec4<f32>,
    bark_extra: vec4<f32>,
    bark_shoot: vec4<f32>,
    bark_mature: vec4<f32>,
    bark_detail: vec4<f32>,
    leaf_front: vec4<f32>,
    leaf_back: vec4<f32>,
    transmission: vec4<f32>,
    leaf_variation: vec4<f32>,
    leaf_detail: vec4<f32>,
    leaf_colour_detail: vec4<f32>,
    margin: vec4<f32>,
    canopy: vec4<f32>,
    crown_shade: vec4<f32>,
    leaf_dead: vec4<f32>,
    leaf_reflection: vec4<f32>,
    bark_profile: vec4<f32>,
    bark_grain: vec4<f32>,
    lichen: vec4<f32>,
    blade_surface: vec4<f32>,
    bark_tint: vec4<f32>,
    atlas_layers: vec4<u32>, // bark, leaf, reserved, reserved
};

@group(1) @binding(0) var<storage, read> trees: array<ForestTreeGpu>;
@group(1) @binding(1) var<storage, read> materials: array<ForestMaterialGpu>;
@group(1) @binding(2) var<storage, read> limbs: array<LimbPose>;

struct NearCascade {
    matrix: mat4x4<f32>,
    params: vec4<f32>,
};

@group(2) @binding(2) var near_shadow_map: texture_depth_2d;
@group(2) @binding(3) var<uniform> near_cascade: NearCascade;

struct Varying {
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) world: vec3<f32>,
    @location(2) surface: vec3<f32>,
    @location(3) radius_depth_height: vec3<f32>,
    @location(4) @interpolate(flat) mat_id: u32,
    @location(5) @interpolate(flat) fade: f32,
};

fn forest_rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

fn forest_crown_depth(local_pos: vec3<f32>, tree: ForestTreeGpu) -> f32 {
    if (tree.crown_min_valid.w < 0.5) {
        return 0.0;
    }
    let centre = 0.5 * (tree.crown_min_valid.xyz + tree.crown_max_phase.xyz);
    let radii = max(0.5 * (tree.crown_max_phase.xyz - tree.crown_min_valid.xyz), vec3<f32>(1e-4));
    return 1.0 - clamp(length((local_pos - centre) / radii), 0.0, 1.0);
}

fn forest_shadow_tap(uv: vec2<f32>, z: f32) -> f32 {
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
        return 1.0;
    }
    return textureSampleCompareLevel(shadow_map, shadow_sampler, uv, z);
}

fn forest_wide_sunlight(world: vec3<f32>, normal: vec3<f32>) -> f32 {
    let receiver = world + normal * u.shadow_offset.x;
    let position = u.light_view_projection * vec4<f32>(receiver, 1.0);
    let ndc = position.xyz / position.w;
    let uv = vec2<f32>(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y);
    if (ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    if (u.shadow_filter.x <= 0.0) {
        return forest_shadow_tap(uv, ndc.z);
    }
    let step = u.shadow_filter.y * max(u.shadow_filter.x * 0.5, 0.5);
    let o0 = vec2<f32>(0.75, 0.25) * step;
    let o1 = vec2<f32>(-0.25, 0.75) * step;
    return 0.25 * (
        forest_shadow_tap(uv + o0, ndc.z)
        + forest_shadow_tap(uv + o1, ndc.z)
        + forest_shadow_tap(uv - o0, ndc.z)
        + forest_shadow_tap(uv - o1, ndc.z)
    );
}

fn forest_near_tap(uv: vec2<f32>, z: f32) -> f32 {
    return textureSampleCompareLevel(near_shadow_map, shadow_sampler, uv, z);
}

fn forest_sunlight(world: vec3<f32>, normal: vec3<f32>) -> f32 {
    if (near_cascade.params.x > 0.5) {
        let near_recv = world + normal * near_cascade.params.z;
        let near_pos = near_cascade.matrix * vec4<f32>(near_recv, 1.0);
        let near_ndc = near_pos.xyz / near_pos.w;
        let near_uv = vec2<f32>(0.5 + 0.5 * near_ndc.x, 0.5 - 0.5 * near_ndc.y);
        let edge = min(min(near_uv.x, 1.0 - near_uv.x), min(near_uv.y, 1.0 - near_uv.y));
        if (edge > 0.02 && near_ndc.z >= 0.0 && near_ndc.z <= 1.0) {
            let step = near_cascade.params.y * max(near_cascade.params.w * 0.5, 0.5);
            let o0 = vec2<f32>(0.75, 0.25) * step;
            let o1 = vec2<f32>(-0.25, 0.75) * step;
            let near_val = 0.25 * (
                forest_near_tap(near_uv + o0, near_ndc.z)
                + forest_near_tap(near_uv + o1, near_ndc.z)
                + forest_near_tap(near_uv - o0, near_ndc.z)
                + forest_near_tap(near_uv - o1, near_ndc.z)
            );
            if (edge >= 0.14) {
                return near_val;
            }
            return mix(forest_wide_sunlight(world, normal), near_val, smoothstep(0.02, 0.14, edge));
        }
    }
    return forest_wide_sunlight(world, normal);
}

fn forest_haze(world: vec3<f32>, radiance: vec3<f32>) -> vec3<f32> {
    return aerial_haze(world, radiance);
}

@vertex
fn vertex(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) coord: vec2<f32>,
    @location(3) radius: f32,
    @location(4) limb: u32,
    @location(5) local_limb: u32,
) -> Varying {
    let tree_id = limb;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    var local_pos = position;
    var local_nrm = normal;
    if (u.wind.z > 0.0) {
        let limb_count = u32(max(tree.wind_meta.y, 0.0) + 0.5);
        let wind_blend = tree.wind_meta.z;
        if (limb_count > 0u && wind_blend > 0.0) {
            let limb_base = u32(max(tree.wind_meta.x, 0.0) + 0.5);
            let max_idx = arrayLength(&limbs) - 1u;
            let l_idx = min(limb_base + min(local_limb, limb_count - 1u), max_idx);
            let hero = eval_limb(position, limbs[l_idx]);
            let far_sway = vec3<f32>(tree.wind_sway.x, tree.wind_sway.y, tree.wind_sway.w);
            let xform = blend_far_wind(position, hero, far_sway, wind_blend);
            local_pos = xform.pos;
            local_nrm = qrot(xform.rot, normal);
        } else {
            let s = clamp(position.y * tree.wind_sway.w, 0.0, 1.0);
            let rv = vec3<f32>(tree.wind_sway.y, 0.0, -tree.wind_sway.x);
            let q_chord = quat_from_rotvec(rv * (0.5 * s));
            let q_tan = quat_from_rotvec(rv * s);
            local_pos = qrot(q_chord, vec3<f32>(0.0, position.y, 0.0))
                + qrot(q_tan, vec3<f32>(position.x, 0.0, position.z));
            local_nrm = qrot(q_tan, normal);
        }
    }
    let sin_y = tree.sin_cos_mat_h.x;
    let cos_y = tree.sin_cos_mat_h.y;
    let world_pos = forest_rotate_y(local_pos, sin_y, cos_y) + tree.pos_yaw.xyz;
    let world_nrm = forest_rotate_y(local_nrm, sin_y, cos_y);

    var out: Varying;
    out.clip = u.view_projection * vec4<f32>(world_pos, 1.0);
    out.normal = world_nrm;
    out.world = world_pos;
    out.surface = vec3<f32>(coord.x, cos(coord.y), sin(coord.y));
    out.radius_depth_height = vec3<f32>(radius, forest_crown_depth(position, tree), position.y);
    out.mat_id = u32(tree.sin_cos_mat_h.z + 0.5);
    out.fade = tree.pos_yaw.w;
    return out;
}

@fragment
fn depth_only() {}

@fragment
fn depth_fade(in: Varying) {
    if (mid_fade_discard(in.clip, in.fade)) {
        discard;
    }
}

// Two projections keep the circular seam out of texture derivatives. The
// flatter projection gives way to the other before it folds back on itself.
struct BarkSample { normal: vec3f, height: f32, cavity: f32, detail: vec4f }

fn bark_relief(radius: f32, ridge: f32) -> f32 {
    // Thin shoots carry pigment, but no projecting ridges. Mature relief
    // continues to deepen as the girth grows beyond the initial transition.
    let ratio = radius / max(ridge, 0.0001);
    return smoothstep(0.0, 0.0001, ridge) * smoothstep(1.0, 2.5, ratio)
        * (0.72 + 0.28 * smoothstep(2.5, 20.0, ratio));
}

// Integrate the two diffuse hemispheres and let the shaded side see
// skylight from the horizon and sunlight scattered by leaves and ground.
fn wood_ambient(n: vec3f, occlusion: f32, leaf: vec3f, direct: f32) -> vec3f {
    let sky = 0.5 * (u.sky_zenith.rgb + u.sky_horizon.rgb);
    let up = 0.5 + 0.5 * n.y;
    let diffuse = mix(u.ground_colour.rgb * sky, sky * (1.0 - occlusion), up);
    let floor_sun = u.sun.rgb * max(u.sun_direction.y, 0.0);
    let bounce = mix(u.ground_colour.rgb, leaf, 0.35 + 0.45 * up);
    let horizon = sky * (0.57 + 0.22 * up);
    let scatter = floor_sun * bounce * vec3f(0.64, 0.44, 0.30);
    return diffuse + horizon + scatter * (1.0 - direct);
}

fn bark_coords(circle: vec2f, along: f32, radius: f32) -> vec4f {
    let arc = circle * radius;
    let drift = bark_noise2(vec2f(dot(arc, vec2f(5.1, 3.7)), along * 2.3)) - 0.5;
    let around = arc / 0.36 + 0.066 * drift;
    return vec4f(around.x, along / 0.48 + 0.32 * arc.y,
        around.y + 0.37, along / 0.48 - 0.32 * arc.x + 0.57);
}

fn bark_surface(surface: vec3f, mapped: vec3f, radius: f32, world: vec3f, n: vec3f,
    ridge: f32, strength: f32, layer: i32) -> BarkSample {
    let circle = normalize(surface.yz);
    let uv = bark_coords(normalize(mapped.yz), mapped.x, radius);
    let w = smoothstep(0.22, 0.78, circle.x * circle.x);
    // Increasing angle spans a line of constant branch distance. Orient it
    // by the UV Jacobian, then orthogonalize against the smooth wood normal.
    let side = vec2f(-circle.y, circle.x);
    let du = vec2f(dot(dpdx(circle), side), dot(dpdy(circle), side));
    let dv = vec2f(dpdx(surface.x), dpdy(surface.x));
    let across = (dpdx(world) * dv.y - dpdy(world) * dv.x) * sign(du.x * dv.y - du.y * dv.x);
    // Use the limiting mip as a subpixel twig's circumference vanishes.
    // Explicit gradients let the resolved taps run only where needed.
    let x = dpdx(uv);
    let y = dpdy(uv);
    let along = dpdx(world) * dv.x + dpdy(world) * dv.y;
    // Suppress subpixel cavity contrast before the final mip.
    let pixel = max(length(dpdx(world)), length(dpdy(world)));
    let fine = 1.0 - 0.65 * smoothstep(0.0005, 0.0010, pixel);
    let span = max(length(dpdx(circle)), length(dpdy(circle)));
    let kept = 1.0 - smoothstep(0.24, 0.85, span);
    if (kept <= 0.0) {
        let mean = textureLoad(bark_atlas_b, vec2i(0), layer, 9);
        return BarkSample(n, 0.0, 1.0, vec4f(mean.xy, 0.0, 0.0));
    }
    // On the broad face of either projection its neighbour has zero
    // weight. Sample only the live projections, with their original gradients.
    var a = vec4f(0.0);
    var b = vec4f(0.0);
    var detail = vec4f(0.0);
    if (w < 1.0) {
        a = textureSampleGrad(bark_atlas_a, bark_repeat, uv.xy, layer, x.xy, y.xy);
        detail = textureSampleGrad(bark_atlas_b, bark_repeat, uv.xy, layer, x.xy, y.xy);
    }
    if (w > 0.0) {
        b = textureSampleGrad(bark_atlas_a, bark_repeat, uv.zw, layer, x.zw, y.zw);
        detail = mix(detail, textureSampleGrad(bark_atlas_b, bark_repeat, uv.zw, layer, x.zw, y.zw), w);
    }
    if (kept < 1.0) {
        detail = mix(textureLoad(bark_atlas_b, vec2i(0), layer, 9), detail, kept);
    }
    let centre = 128.0 / 255.0;
    let packed = mix(a, b, w);
    let relief = fine * kept * bark_relief(radius, ridge);
    let xy = vec2f(mix(-circle.y * (a.x - centre), circle.x * (b.x - centre), w),
        packed.y - centre) * (255.0 / 127.0);

    let tangent = across - n * dot(n, across);
    let t = tangent * inverseSqrt(max(dot(tangent, tangent), 1e-24));
    let axis = cross(n, t);
    let up = axis * sign(dot(axis, along));
    let z = sqrt(max(0.02, 1.0 - dot(xy, xy)));
    let normal = normalize(n * z + (t * xy.x + up * xy.y) * relief * strength);
    return BarkSample(normal, (packed.z - centre) * relief * strength,
        mix(1.0, packed.w, relief * strength), vec4f(detail.xy, 2.0 * fine * (detail.zw - centre)));
}
fn bark_roughness(sample: BarkSample, base: f32, variation: f32,
    furrow: f32, age: f32, cover: f32, damp: f32) -> f32 {
    let recess = saturate(-1.85 * sample.height);
    let young = base + variation * (recess * (0.5 + 0.5 * furrow)
        - 1.4 * sample.height + 0.36 * sample.detail.z);
    return saturate(mix(young, sample.detail.x, age) + 0.55 * variation * cover - 0.28 * damp);
}
// End bark sample

fn shade_forest_wood(in: Varying) -> vec4<f32> {
    let n = normalize(in.normal);
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(n), 1.0);
    }
    let radius = in.radius_depth_height.x;
    let depth = in.radius_depth_height.y;
    let circle = normalize(in.surface.yz);
    let arc = circle * radius;
    let footprint = vec2<f32>(length(dpdx(arc)) + length(dpdy(arc)), fwidth(in.surface.x));

    let mat = materials[min(in.mat_id, arrayLength(&materials) - 1u)];
    var mottle = 1.0;
    let mottle_scale = mat.bark_detail.z;
    if (mottle_scale > 0.0 && mat.bark_extra.z > 0.0) {
        let noise = bark_noise2_filtered(
            vec2<f32>(dot(arc, vec2<f32>(0.8, 0.6)), in.surface.x) / mottle_scale,
            footprint / mottle_scale,
        );
        mottle += mat.bark_extra.z * (2.0 * noise - 1.0);
    }

    let age_t = clamp(
        (radius - mat.bark_mature.w) / max(mat.bark_detail.x, 1e-6),
        0.0,
        1.0,
    );
    let age = select(0.0, age_t * age_t * (3.0 - 2.0 * age_t), mat.bark_mature.w > 0.0);
    let old = select(mat.bark.rgb, mix(mat.bark.rgb, mat.bark_mature.rgb, age), mat.bark_mature.w > 0.0);
    let youth = 1.0 - smoothstep(mat.bark_shoot.w, 2.0 * mat.bark_shoot.w, radius);
    let base_bark = select(old, mix(old, mat.bark_shoot.rgb, youth), mat.bark_shoot.w > 0.0);

    // The same radius transition drives colour and the depth of old furrows.
    let furrow = mix(mat.bark_detail.w, mat.bark_profile.z, age);
    let sample = bark_surface(in.surface, in.surface, radius, in.world, n, mat.bark_profile.x,
        0.32 + 0.75 * furrow, i32(mat.atlas_layers.x));
    let n_lit = sample.normal;
    let recess = max(-sample.height, 0.0);
    let cavity = sample.cavity;
    let above = max(in.radius_depth_height.z, 0.0);
    let foot = 1.0 - smoothstep(0.0, 0.22 + radius, above);
    let contact = 1.0 - mat.bark_detail.y * foot;
    let damp = smoothstep(0.01, 0.10, radius) * (1.0 - smoothstep(0.12, 0.85 + radius, above))
        * clamp(0.65 + recess + (1.0 - mottle), 0.0, 1.0);
    let cover = sample.detail.y;
    let grain = 1.0 + sample.detail.z
        + 0.6 * mat.bark_extra.z * smoothstep(0.0, 0.02, mottle_scale) * sample.detail.w;
    let wood = base_bark * mottle * grain + mat.bark_tint.rgb * sample.height;
    // Use the trunk normal for aspect so individual ridges do not
    // alternate between sun and shade. Lichen holds moisture above the foot.
    let shade = smoothstep(-0.45, 0.65, -dot(n, u.sun_direction.xyz));
    let low = smoothstep(0.015, 0.08, radius) * (1.0 - smoothstep(0.2, 2.5 + radius, above));
    let patch_cover = cover * mat.lichen.w;
    let moss = low * shade * mat.bark.w
        * clamp(0.38 + patch_cover + recess + 1.0 - mottle, 0.0, 1.0);
    let stain = vec3<f32>(1.0) + moss * vec3<f32>(-0.46, 0.12, -0.38);
    let colour = clamp(mix(wood, mat.lichen.rgb, patch_cover) * stain,
        vec3<f32>(0.0), vec3<f32>(1.0)) * (1.0 - 0.28 * damp);

    let shadow = forest_sunlight(in.world, n);
    let cosine = max(dot(n_lit, u.sun_direction.xyz), 0.0);
    let amb = wood_ambient(n_lit, mat.bark_extra.y * depth, mat.leaf_front.rgb, cosine * shadow);
    let occlusion = min(1.0, recess * (2.1 - 1.45 * cosine));
    let sun = u.sun.rgb * cosine * shadow * (1.0 - mat.bark_tint.w * occlusion);
    let to_eye = normalize(u.eye.xyz - in.world);
    // Slopes too fine for a normal broaden the reflected lobe instead.
    let rough = bark_roughness(sample, mat.bark.w, mat.bark_profile.w,
        mat.bark_detail.w, age, patch_cover, damp);
    var mirrored = vec2<f32>(0.0);
    if (cosine > 0.0 && shadow > 0.0) {
        mirrored = highlight(n_lit, u.sun_direction.xyz, to_eye, mat.bark_extra.x, rough);
    }
    let reflected = valley_env_radiance(reflect(-to_eye, n_lit), rough);
    let share = sheen(n_lit, to_eye, mat.bark_extra.x) * (1.0 - 0.85 * rough);
    let indirect = mix(colour * amb, reflected * (1.0 - mat.bark_extra.y * depth), share);
    let direct = sun * mix(colour, vec3<f32>(mirrored.y), mirrored.x);
    let radiance = max((indirect + direct) * (contact * cavity), vec3<f32>(0.0));
    return vec4<f32>(tone(forest_haze(in.world, radiance)), 1.0);
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
    return shade_forest_wood(in);
}

@fragment
fn fragment_fade(in: Varying) -> @location(0) vec4<f32> {
    let out = shade_forest_wood(in);
    if (mid_fade_discard(in.clip, in.fade)) {
        discard;
    }
    return out;
}
