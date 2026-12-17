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
    fell: vec4<f32>,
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
    bark_height: vec4<f32>, // height, span, blade expansion and chroma variation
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
    @location(7) maturity: f32,
    @location(6) parent: vec4f,
    @location(2) surface: vec3<f32>,
    @location(3) radius_depth_height: vec4<f32>,
    @location(4) @interpolate(flat) mat_id: u32,
    @location(5) @interpolate(flat) fade: f32,
};

fn forest_rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

fn forest_crown_depth(local_pos: vec3<f32>, tree: ForestTreeGpu) -> f32 {
    if ((u32(tree.crown_min_valid.w + 0.5) & 1u) == 0u) {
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

fn forest_near_pcss(uv: vec2<f32>, z: f32, screen_xy: vec2<f32>) -> f32 {
    let dims = vec2<i32>(textureDimensions(near_shadow_map, 0));
    let dims_f = vec2<f32>(dims);
    let angle = shadow_ign(screen_xy) * 6.2831853;
    let texel_inv = near_cascade.params.y;
    let filter_scale = max(near_cascade.params.w * 0.5, 0.25);
    let search_uv = clamp(5.0 * filter_scale, 2.0, 8.0) * texel_inv;
    var blocker_sum = 0.0;
    var blocker_count = 0.0;
    for (var i = 0u; i < 6u; i++) {
        let tap_uv = uv + shadow_vogel(i, 6.0, angle) * search_uv;
        if (all(tap_uv >= vec2<f32>(0.0)) && all(tap_uv <= vec2<f32>(1.0))) {
            let px = clamp(vec2<i32>(tap_uv * dims_f), vec2<i32>(0), dims - vec2<i32>(1));
            let d = textureLoad(near_shadow_map, px, 0);
            if (d < z - 0.00015) {
                blocker_sum += d;
                blocker_count += 1.0;
            }
        }
    }
    if (blocker_count < 0.5) {
        return 1.0;
    }
    let avg_blocker = blocker_sum / blocker_count;
    let m = near_cascade.matrix;
    let dz_per_m = length(vec3<f32>(m[0].z, m[1].z, m[2].z));
    let du_per_m = 0.5 * length(vec3<f32>(m[0].x, m[1].x, m[2].x));
    let blocker_m = max(z - avg_blocker, 0.0) / max(dz_per_m, 1e-6);
    let penumbra_uv = clamp(
        blocker_m * 0.015 * du_per_m,
        0.50 * texel_inv,
        clamp(6.0 * filter_scale, 2.0, 9.0) * texel_inv,
    );
    var sum = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let tap = uv + shadow_vogel(i, 8.0, angle + 1.13) * penumbra_uv;
        sum += forest_near_tap(clamp(tap, vec2<f32>(0.0), vec2<f32>(1.0)), z);
    }
    return sum / 8.0;
}

fn forest_sunlight(world: vec3<f32>, normal: vec3<f32>, screen_xy: vec2<f32>) -> f32 {
    if (near_cascade.params.x > 0.5) {
        let near_recv = world + normal * near_cascade.params.z;
        let near_pos = near_cascade.matrix * vec4<f32>(near_recv, 1.0);
        let near_ndc = near_pos.xyz / near_pos.w;
        let near_uv = vec2<f32>(0.5 + 0.5 * near_ndc.x, 0.5 - 0.5 * near_ndc.y);
        let edge = min(min(near_uv.x, 1.0 - near_uv.x), min(near_uv.y, 1.0 - near_uv.y));
        if (edge > 0.02 && near_ndc.z >= 0.0 && near_ndc.z <= 1.0) {
            let near_val = forest_near_pcss(near_uv, near_ndc.z, screen_xy);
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

fn displace(world_pos: vec3f, world_nrm: vec3f, position: vec3f, v: vec3f, mat: ForestMaterialGpu) -> vec3f {
    let coord = v.xy;
    let radius = v.z;
    let above_v = max(position.y, 0.0);
    let age_v = bark_age_eval(
        radius,
        above_v,
        mat.bark_mature.w,
        mat.bark_detail.x,
        mat.bark_height.x,
        mat.bark_height.y,
    );
    let furrow_v = mix(mat.bark_detail.w, mat.bark_profile.z, age_v);
    let ridge_flow_v = bark_relief(radius, mat.bark_profile.x)
        * smoothstep(0.012, 0.032, mat.bark_profile.x)
        * smoothstep(0.02, 0.14, furrow_v);
    return bark_vertex_displacement(
        world_pos,
        normalize(world_nrm),
        coord.x,
        coord.y,
        radius,
        mat.bark_profile.x,
        furrow_v,
        i32(mat.atlas_layers.x),
        ridge_flow_v,
    );
}

@vertex
fn vertex(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) raw_coord: vec2<f32>,
    @location(3) raw_radius: f32,
    @location(4) limb: u32,
    @location(5) local_limb: u32,
) -> Varying {
    let charts = bark_charts(raw_coord, raw_radius);
    let coord = charts.child.xy;
    let radius = charts.child.z;
    let tree_id = limb;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    var local_pos = position;
    var local_nrm = normal;
    let limb_id = local_limb & 0xFFFFu;
    let wood_sky = f32((local_limb >> 16u) & 0xFFu) * (1.0 / 255.0);
    // A felled tree's wood above its cut turns on the hinge and sways no more.
    let felled = fell_turns(position.y, local_limb, tree.fell);
    if (felled) {
        local_pos = fell_point(position, tree.fell);
        local_nrm = fell_direction(normal, tree.fell);
    } else if (u.wind.z > 0.0 || tree.wind_meta.y > 0.0) {
        let limb_count = u32(max(tree.wind_meta.y, 0.0) + 0.5);
        let wind_blend = tree.wind_meta.z;
        if (limb_count > 0u && wind_blend > 0.0) {
            let limb_base = u32(max(tree.wind_meta.x, 0.0) + 0.5);
            let max_idx = arrayLength(&limbs) - 1u;
            let l_idx = min(limb_base + min(limb_id, limb_count - 1u), max_idx);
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
    var world_pos = forest_rotate_y(local_pos, sin_y, cos_y) + tree.pos_yaw.xyz;
    let world_nrm = forest_rotate_y(local_nrm, sin_y, cos_y);
    let mat_id = u32(tree.sin_cos_mat_h.z + 0.5);
    if (!is_clay() && radius > 0.0) {
        let mat = materials[min(mat_id, arrayLength(&materials) - 1u)];
        // Keep a felled tree's positive-radius bark rim strictly coincident with
        // its negative-radius cut-face ring by fading displacement to 0 at the cut plane.
        let cut_fade = select(
            1.0,
            smoothstep(0.005, 0.08, abs(position.y - tree.fell.w)),
            tree.fell.w > 0.0,
        );
        if (cut_fade > 0.0) {
            var displaced = displace(world_pos, world_nrm, position, charts.child, mat);
            if (charts.share > 0.0) {
                displaced = mix(displaced, displace(world_pos, world_nrm, position, charts.parent, mat), charts.share);
            }
            world_pos = mix(world_pos, displaced, cut_fade);
        }
    }

    var out: Varying;
    out.clip = u.view_projection * vec4<f32>(world_pos, 1.0);
    out.normal = world_nrm;
    out.world = world_pos;
    out.maturity = f32((local_limb >> 24u) & 127u) / 127.0;
    out.parent = parent_varying(charts);
    out.surface = vec3<f32>(coord.x, cos(coord.y), sin(coord.y));
    var wood_depth = 0.0;
    if ((u32(tree.crown_min_valid.w + 0.5) & 2u) != 0u) {
        wood_depth = (1.0 - wood_sky) * 1.72;
    } else {
        wood_depth = forest_crown_depth(position, tree);
    }
    out.radius_depth_height = vec4<f32>(radius, wood_depth, position.y, charts.share);
    out.mat_id = mat_id;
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

// The face of a felling cut (`forest_curve.wgsl` writes it with a negative
// radius): pale sapwood round a warmer heart, the years' rings where the
// view resolves them, and the bark's rim. `across` is the face's radius in
// metres and `ring` how far across one pixel reaches there.
fn shade_cut_face(in: Varying, n: vec3<f32>, across: f32, ring: f32, map_shadow: f32, shadow: f32, ao: f32) -> vec4<f32> {
    let mat = materials[min(in.mat_id, arrayLength(&materials) - 1u)];
    let share = clamp(length(in.surface.yz), 0.0, 1.0);
    let years = 0.5 + 0.5 * sin(6.28318 * share * across / 0.006);
    let resolved = 1.0 - smoothstep(0.0015, 0.006, ring);
    let sapwood = vec3<f32>(0.80, 0.62, 0.38);
    let heart = vec3<f32>(0.60, 0.36, 0.19);
    var wood = mix(heart, sapwood, smoothstep(0.35, 0.8, share));
    wood *= 1.0 - 0.16 * resolved * years;
    wood = mix(wood, mat.bark.rgb, smoothstep(0.9, 0.97, share));
    let sun_cos = max(dot(n, u.sun_direction.xyz), 0.0);
    let direct = sun_cos * shadow;
    let ambient = wood_ambient_ibl(n, 0.0, mat.leaf_front.rgb, sun_cos * map_shadow, ibl_diffuse(n)) * ao;
    return vec4<f32>(tone(forest_haze(in.world, wood * (ambient + u.sun.rgb * direct))), 1.0);
}

struct Pigment { base: vec3f, mottle: f32, age: f32 }

fn bark_pigment(mat: ForestMaterialGpu, above: f32, surface: vec3f, radius: f32, footprint: vec2f) -> Pigment {
    let arc = normalize(surface.yz)*radius;
    var mottle = 1.0;
    let mottle_scale = mat.bark_detail.z;
    if (mottle_scale > 0.0 && mat.bark_extra.z > 0.0) {
        let noise = bark_noise2_filtered(
            vec2<f32>(dot(arc, vec2<f32>(0.8, 0.6)), surface.x) / mottle_scale,
            footprint / mottle_scale,
        );
        mottle += mat.bark_extra.z * (2.0 * noise - 1.0);
    }

    let age = bark_age_eval(
        radius,
        above,
        mat.bark_mature.w,
        mat.bark_detail.x,
        mat.bark_height.x,
        mat.bark_height.y,
    );
    let old = select(
        mat.bark.rgb,
        mix(mat.bark.rgb, mat.bark_mature.rgb, age),
        mat.bark_mature.w > 0.0 || mat.bark_height.x > 0.0,
    );
    let youth = 1.0 - smoothstep(mat.bark_shoot.w, 2.0 * mat.bark_shoot.w, radius);
    let base_bark = select(old, mix(old, mat.bark_shoot.rgb, youth), mat.bark_shoot.w > 0.0);

    return Pigment(base_bark, mottle, age);
}

fn forest_skin(in: Varying, mat: ForestMaterialGpu, frame: BarkFrame, footprint: vec2f,
    nx: vec3f, ny: vec3f, pigment: Pigment) -> WoodSkin {
    let age = pigment.age;
    let base_bark = pigment.base;
    let mottle = pigment.mottle;
    let n = normalize(in.normal);
    let radius = in.radius_depth_height.x;
    let above = max(in.radius_depth_height.z, 0.0);
    let circle = normalize(in.surface.yz);
    let arc = circle * radius;
    let mottle_scale = mat.bark_detail.z;
    let dx_w = frame.dx;
    let dy_w = frame.dy;
    let fork_socket = socket_contact(n, dx_w, dy_w, nx, ny, radius)
        * (1.0 - smoothstep(0.0, 0.38, in.maturity))
        * socket_support(in.radius_depth_height.w)
        * smoothstep(1.8, 3.5, above / max(radius, 1e-6));
    let furrow = mix(mat.bark_detail.w, mat.bark_profile.z, age);
    // The same radius/height transition drives colour and the depth of old furrows.
    let hit = bark_trace(in.surface, radius, in.world, n, footprint,
        bark_depth(radius, mat.bark_profile.x, furrow) * mat.bark_extra.w * 1.8,
        mat.bark_profile.x, i32(mat.atlas_layers.x), mat.bark_tint.w, frame);
    let papery_f = 1.0 - smoothstep(0.12, 0.28, furrow);
    let sample = bark_surface(in.surface, hit, radius, frame, n, mat.bark_profile.x,
        0.32 + 0.75 * furrow, i32(mat.atlas_layers.x), mat.bark_grain.xy, in.world, papery_f);
    let recess = max(-sample.height, 0.0);
    let cavity = sample.cavity;
    let foot = 1.0 - smoothstep(0.0, 0.22 + radius, above);
    let contact = 1.0 - mat.bark_detail.y * max(foot, fork_socket);
    let cover = sample.detail.y;
    let grain = 1.0 + sample.detail.z
        + 0.6 * mat.bark_extra.z * smoothstep(0.0, 0.02, mottle_scale) * sample.detail.w;
    let wood = base_bark * mottle * grain + mat.bark_tint.rgb * sample.height;
    let patch_cover = cover * mat.lichen.w;
    let weather = bark_weathering(
        above, radius, n, mottle, recess, cavity,
        fork_socket, mat.bark.w, patch_cover, arc, in.surface.x, footprint,
    );
    let damp = weather.damp;
    let colour = clamp(mix(wood, mat.lichen.rgb, patch_cover) * weather.stain,
        vec3<f32>(0.0), vec3<f32>(1.0)) * (1.0 - 0.28 * damp);

    // Slopes too fine for a normal broaden the reflected lobe instead.
    let rough = bark_roughness(sample, mat.bark.w, mat.bark_profile.w,
        furrow, age, patch_cover, damp);
    let ridge_mature = bark_relief(radius, mat.bark_profile.x)
        * smoothstep(0.015, 0.032, mat.bark_profile.x)
        * smoothstep(0.02, 0.12, furrow);
    return WoodSkin(sample, colour, rough, patch_cover, contact*cavity, 0.0, hit.shade,
        ridge_mature, hit.uv, bark_blend(circle), abs(frame.ux)+abs(frame.uy));
}

fn shade_forest_wood(in: Varying) -> vec4<f32> {
    let n = normalize(in.normal);
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(n), 1.0);
    }
    let radius = abs(in.radius_depth_height.x);
    let ring = fwidth(length(in.surface.yz)) * radius;
    let depth = in.radius_depth_height.y;
    let above = max(in.radius_depth_height.z, 0.0);
    let circle = normalize(in.surface.yz);
    let arc = circle * radius;
    let footprint = vec2<f32>(length(dpdx(arc)) + length(dpdy(arc)), fwidth(in.surface.x));

    let mat = materials[min(in.mat_id, arrayLength(&materials) - 1u)];
    let pigment = bark_pigment(mat, above, in.surface, radius, footprint);
    let age = pigment.age;

    // A subpixel shoot has no resolved sides. Integrate down to the
    // shoot pigment under the same crown light and shadow as the limb.
    let nx = dpdx(n);
    let ny = dpdy(n);
    let furrow = mix(mat.bark_detail.w, mat.bark_profile.z, age);
    let ridge_flow = bark_relief(radius, mat.bark_profile.x)
        * smoothstep(0.012, 0.032, mat.bark_profile.x)
        * smoothstep(0.02, 0.14, furrow);
    let frame = bark_frame_collar(in.world, in.surface, radius, ridge_flow);
    let w = in.radius_depth_height.w;
    let pr = in.parent.w/max(w, 0.001);
    var flow = 0.0;
    if (w > 0.001) {
        let pa = bark_age_eval(pr, above, mat.bark_mature.w, mat.bark_detail.x, mat.bark_height.x, mat.bark_height.y);
        flow = bark_relief(pr, mat.bark_profile.x)*smoothstep(0.012, 0.032, mat.bark_profile.x)
            * smoothstep(0.02, 0.14, mix(mat.bark_detail.w, mat.bark_profile.z, pa));
    }
    let parent = parent_frame(in.world, in.parent, w, flow);
    let relief = cambial_skin(in.surface, radius, parent, w, in.maturity, mat.bark_profile.x, n, in.world, max(length(nx),length(ny)), frame);
    let ss = screen_occlusion(in.clip.xy, in.world);
    let map_shadow = forest_sunlight(in.world, n, in.clip.xy);
    let shadow = min(map_shadow, ss.y);
    // A cut face leaves here, after every screen derivative above is taken:
    // none may follow a branch that differs between neighbouring pixels.
    if (in.radius_depth_height.x < 0.0) {
        return shade_cut_face(in, n, radius, ring, map_shadow, shadow, ss.x);
    }
    let resolved = smoothstep(0.55, 1.5, radius * in.clip.w * u.eye.w);
    let crown_occ = clamp(mat.bark_extra.y * depth, 0.0, 0.88);
    var mean = vec3f(0.0);
    if (resolved < 1.0) {
        let sun_cos = max(0.0, dot(n, u.sun_direction.xyz));
        let direct = sun_cos * shadow;
        let ambient = wood_ambient_ibl(n, crown_occ, mat.leaf_front.rgb, sun_cos * map_shadow, ibl_diffuse(n)) * ss.x;
        mean = pigment.base * pigment.mottle * (ambient + u.sun.rgb * direct);
        if (resolved <= 0.0) {
            return vec4f(tone(forest_haze(in.world, mean)), 1.0);
        }
    }

    var bark = forest_skin(in, mat, frame, footprint, nx, ny, pigment);
    if (w > 0.001) {
        var bearer = in;
        bearer.surface = parent.surface;
        bearer.radius_depth_height.x = parent.radius;
        let tint = bark_pigment(mat, above, parent.surface, parent.radius, parent.footprint);
        bark = mix_skin(bark, forest_skin(bearer, mat, parent.frame, parent.footprint, nx, ny, tint), w);
    }
    bark = apply_cambium(bark, relief, in.world, frame);
    let sample = bark.sample;
    let n_lit = sample.normal;
    let recess = max(-sample.height, 0.0);
    let cavity = sample.cavity;
    let cosine = max(dot(n_lit, u.sun_direction.xyz), 0.0);
    let amb = wood_ambient_ibl(n_lit, crown_occ, mat.leaf_front.rgb, cosine * map_shadow, ibl_diffuse(n_lit));
    let occlusion = min(1.0, recess * (2.1 - 1.45 * cosine));
    let sun = u.sun.rgb * cosine * shadow * (1.0 - mat.bark_tint.w * occlusion);
    let to_eye = normalize(u.eye.xyz - in.world);
    let finish = bark_light(n_lit, in.world, bark.colour, sample,
        bark.rough, mat.bark_extra.x, shadow, bark.cover,
        bark.ridge, bark.uv, bark.blend, bark.footprint);
    let reflected = ibl_specular(reflect(-to_eye, n_lit), finish.rough);
    let ibl_w = bark_ibl_ggx_weights(dot(n_lit, to_eye), finish.rough, finish.specular);
    let spec_vis = cavity * (1.0 - crown_occ);
    let indirect = (finish.pigment * amb * ibl_w.x + reflected * (ibl_w.y * spec_vis) + finish.velvet * amb) * ss.x;
    let direct = sun * bark.shade * finish.direct;
    let radiance = max((indirect + direct) * bark.visibility, vec3<f32>(0.0));
    return vec4<f32>(tone(forest_haze(in.world, mix(mean, radiance, resolved))), 1.0);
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
