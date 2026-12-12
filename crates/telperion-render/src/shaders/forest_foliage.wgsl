// Batched Mid/Far forest foliage pass: reads packed (placement_id, tree_id)
// pairs against shared FoliageArena placements and deduplicated element geometry,
// applying area-preserving enlargement, 1-cantilever trunk sway, canopy shading,
// transmission, leaf variation, shadow map, and aerial perspective.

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

struct PackedLeaf {
    node_id: u32,
    tree_id: u32,
    comp_scale: f32,
    limb_morph: u32,
    parent_id: u32,
    split_t: f32,
};

struct MorphTarget {
    pos: vec4<f32>,
    nrm: vec4<f32>,
};

struct ClusterNodeGpu {
    w0: u32,
    w1: u32,
    w2: u32,
    radius: f32,
    parent_anchor: u32,
    limb_geom: u32,
};

@group(3) @binding(0) var<storage, read> placements: array<u32>;
@group(3) @binding(1) var<storage, read> packed: array<PackedLeaf>;
@group(3) @binding(2) var<uniform> draw_slot: vec4<u32>; // x = start, y = level, z = vertex_count
@group(3) @binding(3) var<storage, read> morph_targets: array<MorphTarget>;
@group(3) @binding(4) var<storage, read> clusters: array<ClusterNodeGpu>;

struct Varying {
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) world: vec3<f32>,
    @location(2) @interpolate(flat) leaf: vec4<f32>,
    @location(3) coord: vec2<f32>,
    @location(4) @interpolate(flat) outward_withered: vec4<f32>,
    @location(5) @interpolate(flat) mat_id: u32,
    @location(6) @interpolate(flat) fade: f32,
    @location(7) @interpolate(flat) warmth: f32,
};

fn forest_rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

/// Tree-local shading & wind-phase seed derived from packed leaf/cluster words
/// (invariant to page offsets across shared `FoliageArena` and `DetailFoliagePage`).
fn forest_leaf_seed(w: vec3<u32>, tree_id: u32) -> u32 {
    return w.x ^ (w.y * 1664525u) ^ (w.z * 1013904223u) ^ (tree_id * 2654435761u);
}

fn forest_band(at: f32, low: f32, high: f32, footprint: f32) -> f32 {
    let half = 0.5 * max(footprint, 1e-6);
    let start = max(at - half, 0.0);
    let end = min(at + half, 1.0);
    let inside = max(min(end, high) - max(start, low), 0.0);
    return inside / max(end - start, 1e-12);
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
    @builtin(instance_index) instance: u32,
    @builtin(vertex_index) vertex_idx: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) coord: vec2<f32>,
) -> Varying {
    let item = packed[draw_slot.x + instance];
    let tree_id = item.tree_id;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    let mat_id = u32(tree.sin_cos_mat_h.z + 0.5);

    // 1. Continuous ElementBucket vertex geomorphing (`lod_morph in [0, 1]`):
    //    - Nested levels (`mt.pos.w == 0`): linear collapse onto coarse section vertices.
    //    - Disjoint levels (`draw_slot.w != 0`, e.g. coarse envelope vs needle spray):
    //      area-conserving sin/cos partner transition (`sin^2 + cos^2 == 1`) with
    //      exact discrete triangle sets at both `lod_morph = 0` and `lod_morph = 1`.
    let lod_morph = f32((item.limb_morph >> 16u) & 0xFFFFu) * (1.0 / 65535.0);
    var mesh_pos = position;
    var mesh_nrm = normal;
    if (draw_slot.y > 0u && (lod_morph > 0.0 || draw_slot.w != 0u)) {
        let m_idx = min(draw_slot.y * draw_slot.z + vertex_idx, arrayLength(&morph_targets) - 1u);
        let mt = morph_targets[m_idx];
        if (mt.pos.w > 0.5) {
            let s = select(sin(lod_morph * 1.57079632679), 1.0, lod_morph >= 1.0 - 1e-6);
            mesh_pos = mix(mt.pos.xyz, position, s);
        } else if (mt.pos.w < -0.5) {
            let s = select(cos(lod_morph * 1.57079632679), 0.0, lod_morph >= 1.0 - 1e-6);
            mesh_pos = mix(mt.pos.xyz, position, s);
        } else if (lod_morph > 0.0) {
            mesh_pos = mix(position, mt.pos.xyz, lod_morph);
            let blended_nrm = mix(normal, mt.nrm.xyz, lod_morph);
            let n_len = length(blended_nrm);
            mesh_nrm = select(normal, blended_nrm / n_len, n_len > 1e-6);
        }
    }

    // 2. Decode own leaf or cluster node.
    let is_cluster = (item.node_id & 0x80000000u) != 0u;
    let raw_id = item.node_id & 0x7FFFFFFFu;
    var words = vec3<u32>(0u);
    var own_scale = 0.0;
    if (is_cluster) {
        let c = clusters[min(raw_id, arrayLength(&clusters) - 1u)];
        words = vec3<u32>(c.w0, c.w1, c.w2);
        own_scale = leaf_scale(words);
    } else {
        let base = raw_id * LEAF_WORDS;
        words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
        own_scale = leaf_scale(words);
    }

    let own_seat = leaf_position(words, tree.box_min_radius.xyz, tree.box_ext_prefix.xyz);
    let own_quat = leaf_quat(words.x);
    let own_s = own_scale * item.comp_scale;
    var own_withered = select(0.0, 1.0, leaf_withered(words));

    // 3. Continuous parent -> child spatial morph with exact endpoint identity at t=0 and t=1.
    let parent_idx = item.parent_id & 0x7FFFFFFFu;
    let has_parent = parent_idx != 0x7FFFFFFFu;
    let is_anchor = (item.parent_id & 0x80000000u) != 0u;
    let split_t = clamp(item.split_t, 0.0, 1.0);

    var local_seat = own_seat;
    var rot = leaf_quat_mat(own_quat);
    var eff_scale = own_s;
    let own_seed = forest_leaf_seed(words, tree_id);
    var p_seed_val = own_seed;
    var morph_hinge = false;
    var offsets = vary(own_seed);

    if (has_parent && split_t < 1.0) {
        let p_node = clusters[min(parent_idx, arrayLength(&clusters) - 1u)];
        let p_words = vec3<u32>(p_node.w0, p_node.w1, p_node.w2);
        let p_seat = leaf_position(p_words, tree.box_min_radius.xyz, tree.box_ext_prefix.xyz);
        local_seat = mix(p_seat, own_seat, split_t);

        let p_quat = leaf_quat(p_words.x);
        let q_aligned = select(own_quat, -own_quat, dot(p_quat, own_quat) < 0.0);
        let q_mix = mix(p_quat, q_aligned, split_t);
        let q_len = length(q_mix);
        rot = leaf_quat_mat(select(own_quat, q_mix / q_len, q_len > 1e-6));

        if (is_anchor) {
            let p_s = leaf_scale(p_words) * item.comp_scale;
            eff_scale = sqrt(max(mix(p_s * p_s, own_s * own_s, split_t * split_t), 0.0));
            let p_seed = forest_leaf_seed(p_words, tree_id);
            p_seed_val = p_seed;
            morph_hinge = true;
            offsets = mix(vary(p_seed), offsets, split_t);
            let p_withered = select(0.0, 1.0, leaf_withered(p_words));
            own_withered = mix(p_withered, own_withered, split_t);
        } else {
            eff_scale = own_s * split_t;
        }
    }

    let sin_y = tree.sin_cos_mat_h.x;
    let cos_y = tree.sin_cos_mat_h.y;

    var local_pos = local_seat + rot * (mesh_pos * eff_scale);
    var local_nrm = rot * mesh_nrm;

    if (u.wind.z > 0.0) {
        let limb_count = u32(max(tree.wind_meta.y, 0.0) + 0.5);
        let wind_blend = tree.wind_meta.z;
        if (limb_count > 0u && wind_blend > 0.0) {
            let limb_id = item.limb_morph & 0xFFFFu;
            let limb_base = u32(max(tree.wind_meta.x, 0.0) + 0.5);
            let max_idx = arrayLength(&limbs) - 1u;
            let l_idx = min(limb_base + min(limb_id, limb_count - 1u), max_idx);
            let far_sway = vec3<f32>(tree.wind_sway.x, tree.wind_sway.y, tree.wind_sway.w);
            let xform = blend_far_wind(local_seat, eval_limb(local_seat, limbs[l_idx]), far_sway, wind_blend);
            var q_hinge = leaf_hinge_quat(local_seat, own_seed, u.wind.w, xform.gust, 0.35);
            if (morph_hinge) {
                let q_hp = leaf_hinge_quat(local_seat, p_seed_val, u.wind.w, xform.gust, 0.35);
                let q_ha = select(q_hinge, -q_hinge, dot(q_hp, q_hinge) < 0.0);
                let q_hm = mix(q_hp, q_ha, split_t);
                let q_hl = length(q_hm);
                q_hinge = select(q_hinge, q_hm / q_hl, q_hl > 1e-6);
            }
            let h_pos = qrot(q_hinge, mesh_pos * eff_scale);
            let h_nrm = qrot(q_hinge, mesh_nrm);
            local_pos = local_seat + rot * h_pos;
            local_nrm = rot * h_nrm;
            local_pos = xform.pos + qrot(xform.rot, local_pos - local_seat);
            local_nrm = qrot(xform.rot, local_nrm);
        } else {
            let s = clamp(local_seat.y * tree.wind_sway.w, 0.0, 1.0);
            let rv = vec3<f32>(tree.wind_sway.y, 0.0, -tree.wind_sway.x);
            let q_chord = quat_from_rotvec(rv * (0.5 * s));
            let q_tan = quat_from_rotvec(rv * s);
            let swayed_seat = qrot(q_chord, vec3<f32>(0.0, local_seat.y, 0.0))
                + qrot(q_tan, vec3<f32>(local_seat.x, 0.0, local_seat.z));
            local_pos = swayed_seat + qrot(q_tan, local_pos - local_seat);
            local_nrm = qrot(q_tan, local_nrm);
        }
    }

    let world_pos = forest_rotate_y(local_pos, sin_y, cos_y) + tree.pos_yaw.xyz;
    let world_nrm = forest_rotate_y(local_nrm, sin_y, cos_y);

    let mat = materials[min(mat_id, arrayLength(&materials) - 1u)];
    var crown_depth = 0.0;
    var outward_world = vec3<f32>(0.0);
    var overhead = 1.0;
    if (tree.crown_min_valid.w > 0.5) {
        let centre = 0.5 * (tree.crown_min_valid.xyz + tree.crown_max_phase.xyz);
        let radii = max(0.5 * (tree.crown_max_phase.xyz - tree.crown_min_valid.xyz), vec3<f32>(1e-4));
        crown_depth = 1.0 - clamp(length((local_seat - centre) / radii), 0.0, 1.0);
        outward_world = forest_rotate_y(crown_outward(local_seat, centre, radii), sin_y, cos_y);
        if (mat.crown_shade.x > 0.0) {
            let chord = crown_chord(local_seat, vec3<f32>(0.0, 1.0, 0.0), centre, radii);
            overhead = through_crown(chord, mat.crown_shade.x);
        }
    }

    var out: Varying;
    out.clip = u.view_projection * vec4<f32>(world_pos, 1.0);
    out.normal = world_nrm;
    out.world = world_pos;
    out.leaf = vec4<f32>(offsets, crown_depth, overhead);
    out.coord = vec2<f32>(coord.x, coord.y * sign(mesh_pos.x));
    out.outward_withered = vec4<f32>(outward_world, own_withered);
    out.mat_id = mat_id;
    out.fade = tree.pos_yaw.w;
    // Sample before wind, at the continuously moving parent/child seat.
    // Two oblique waves break up colour over branch-sized groups of leaves.
    let phase = tree.crown_max_phase.w;
    let sector = sin(dot(local_seat, vec3<f32>(1.8, 2.3, -1.2)) + 6.283 * phase)
        * sin(dot(local_seat, vec3<f32>(-1.4, 0.8, 2.1)));
    out.warmth = (phase - 0.5 + 0.55 * sector)
        * min(0.32, mat.leaf_variation.w - mat.leaf_variation.z) * (1.0 - own_withered);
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

// Widths in blade coordinates. Widen the profile by the footprint and
// reduce its amplitude, so unresolved veins cannot brighten a whole crown.
fn forest_veins(uv: vec2<f32>, pixel: vec2<f32>, pairs: f32) -> f32 {
    let across = abs(uv.y);
    let rib_width = 0.022 + pixel.y;
    let rib = (1.0 - smoothstep(0.0, rib_width, across)) * (0.022 / rib_width);
    let span = pixel.x * pairs + 0.65 * pixel.y;
    let phase = uv.x * pairs - 0.65 * across;
    let dist = abs(fract(phase + 0.5) - 0.5);
    let width = 0.04 + span;
    let side = (1.0 - smoothstep(0.0, width, dist)) * (0.04 / width)
        * bark_pass(2.0 * span) * smoothstep(0.0, 1.0, pairs)
        * (1.0 - smoothstep(0.65, 0.96, across));
    return max(rib, 0.65 * side);
}

// Beer–Lambert through a slab. Snell's law with effective index 1.4
// bounds the internal path even when sunlight grazes the blade.
fn forest_transmission(back_cos: f32, forward: f32, thickness: f32, vein: f32,
    shell: f32, diffuse: f32, behind: vec3<f32>, visibility: f32) -> vec3<f32> {
    let path = inverseSqrt(1.0 - (1.0 - back_cos * back_cos) / (1.4 * 1.4));
    let depth = thickness * (1.0 + 1.6 * vein);
    let scatter = forward * (0.55 + 0.45 * forward);
    let beam = u.sun.rgb * (visibility * back_cos * mix(scatter, 1.0, diffuse));
    // Light through the outer crown travels through fewer overlapping
    // blades. Warm the direct beam only, keeping blue sky in the shadows.
    let glow = shell * (0.55 + 0.45 * forward);
    let tint = vec3<f32>(1.0) + vec3<f32>(1.25, 0.42, -0.42) * glow;
    return beam * tint * exp(-depth * path) + behind * (diffuse * exp(-depth));
}

fn shade_forest_foliage(in: Varying, front: bool) -> vec4<f32> {
    let n = normalize(select(-in.normal, in.normal, front));
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(n), 1.0);
    }
    let pixel = fwidth(in.coord);
    let mat = materials[min(in.mat_id, arrayLength(&materials) - 1u)];

    // The anchor inherits the parent's colour continuously during a split.
    let living = select(mat.leaf_back.rgb, mat.leaf_front.rgb, front);
    let face = mix(living, mat.leaf_dead.rgb, in.outward_withered.w * mat.leaf_dead.w);
    let width = max(pixel.x, pixel.y);
    let blade = mat.blade_surface;
    var veins = 0.0;
    var grain = 0.0;
    if (width < 1.0) {
        veins = forest_veins(in.coord, pixel, blade.x) * blade.y
            * (1.0 - mat.leaf_back.w) * bark_pass(width);
        if (blade.z > 0.0 && blade.w > 0.0) {
            let cells = vec2<f32>(1.0, 0.5) * blade.z;
            let noise = bark_noise2_filtered(in.coord * cells + in.leaf.xy * 53.0, 2.0 * pixel * cells);
            grain = (noise - 0.5) * blade.w * bark_pass(width);
        }
    }
    var modulation = 1.0 + 0.45 * veins + grain;
    let mottle_scale = mat.leaf_detail.w;
    if (mottle_scale > 0.0 && mat.leaf_colour_detail.x > 0.0) {
        let mottle = bark_noise2_filtered(in.coord * mottle_scale + in.leaf.xy * 37.0, pixel * mottle_scale);
        modulation += mat.leaf_colour_detail.x * (2.0 * mottle - 1.0);
    }

    let edge = max(abs(in.coord.y), in.coord.x);
    let area = mat.leaf_colour_detail.y / max(mat.margin.w, 1e-6);
    let margin = forest_band(edge, 1.0 - mat.margin.w, 1.0, width)
        * mix(1.0, area, smoothstep(0.5, 2.0, width))
        * select(0.0, 1.0, mat.margin.w > 0.0);

    let hue = mix(mat.leaf_variation.x, mat.leaf_variation.y, in.leaf.x);
    let brightness = 1.0 + mix(mat.leaf_variation.z, mat.leaf_variation.w, in.leaf.y);
    let vitality = vec3<f32>(1.0) + vec3<f32>(1.55, 0.42, -0.85) * in.warmth;
    let colour = clamp(
        hue_shift(face, hue) * brightness * modulation * vitality + margin * mat.margin.rgb,
        vec3<f32>(0.0),
        vec3<f32>(1.0),
    );

    var lit = n;
    if (mat.canopy.x > 0.0) {
        lit = canopy_normal(n, in.outward_withered.xyz, mat.canopy.x);
    }
    let to_eye = normalize(u.eye.xyz - in.world);
    let crown_depth = in.leaf.z;
    let overhead = in.leaf.w;
    let interior = 1.0 - mat.leaf_front.w * crown_depth;
    // Sky is occluded along the overhead chord. Ground and neighbouring
    // foliage still provide a little reflected light below the canopy.
    let sky = 0.5 * (u.sky_zenith.rgb + u.sky_horizon.rgb);
    let exposed = (1.0 - mat.bark_extra.y * crown_depth) * interior * overhead;
    let cool = mix(sky, u.sky_zenith.rgb, 0.72 * (1.0 - exposed));
    let above = cool * mix(0.10, 1.0, exposed);
    let bounce = mat.leaf_front.rgb * (0.60 * (1.0 - exposed));
    let below = cool * (u.ground_colour.rgb * interior + bounce);
    let shaded = mix(below, above, 0.5 + 0.5 * lit.y);
    let behind = mix(above, below, 0.5 + 0.5 * n.y);

    let visibility = forest_sunlight(in.world, n);
    let incident = u.sun.rgb * visibility;
    let direct = incident * wrapped(dot(lit, u.sun_direction.xyz), mat.canopy.y);
    let cosine = dot(n, u.sun_direction.xyz);
    let forward = max(dot(to_eye, -u.sun_direction.xyz), 0.0);
    // A pixel spans more blade normals as it approaches a whole blade.
    // Broaden the cuticle in squared roughness and diffuse the forward peak.
    let subpixel = smoothstep(0.12, 1.0, width);
    // A blade thins at the edge even without an authored coloured margin.
    // Blend that narrow band away once the pixel cannot resolve it.
    let thin = smoothstep(0.76, 1.0, edge) * (1.0 - subpixel) * (1.0 - mat.leaf_back.w);
    let shell = (1.0 - crown_depth) * (1.0 - in.outward_withered.w);
    let through = mat.transmission.rgb * vitality * mat.transmission.w * forest_transmission(
        max(-cosine, 0.0), forward * (1.0 - 0.20 * subpixel),
        mat.leaf_detail.x * (1.0 - 0.55 * thin), veins, shell, mat.canopy.z, behind, visibility);

    // Keep a finite lobe even on polished blades. A subpixel blade
    // reflects a broad hemisphere, including on the underside and rim.
    let rough = clamp(1.0 - 1.28 * sqrt(mat.leaf_detail.y) + 0.12 * veins + 0.25 * grain, 0.36, 1.0);
    let leaf_rough = sqrt(mix(rough * rough, 1.0, subpixel));
    var mirrored = vec2<f32>(0.0);
    if (front && mat.leaf_detail.z > 0.0 && cosine > 0.0 && visibility > 0.0) {
        mirrored = highlight(n, u.sun_direction.xyz, to_eye, mat.leaf_detail.z, leaf_rough);
        // Return unresolved grazing reflection to the diffuse term.
        mirrored.x -= subpixel * max(mirrored.x - mat.leaf_detail.z, 0.0);
    }

    let back = select(mat.leaf_reflection.w, 0.0, front);
    let polished = mat.leaf_colour_detail.w;
    let mirror_rough = sqrt(mix(polished * polished, 1.0, subpixel));
    var silver = vec2<f32>(0.0);
    var rim = vec2<f32>(0.0);
    if (any(direct > vec3<f32>(0.0))) {
        if (back > 0.0) {
            silver = highlight(n, u.sun_direction.xyz, to_eye, back, mirror_rough);
        }
        if (mat.leaf_colour_detail.z > 0.0 && margin > 0.0) {
            rim = highlight(n, u.sun_direction.xyz, to_eye, mat.leaf_colour_detail.z, mirror_rough);
        }
    }
    let added = silver.x + margin * rim.x;
    let room = max(1.0 - mirrored.x, 0.0);
    let share = select(1.0, room / added, added > room);
    let given = mirrored.x + added * share;
    let metal = (mat.leaf_reflection.rgb * (silver.x * silver.y)
        + colour * (margin * rim.x * rim.y)) * share;

    // The cuticle and underside share the incident environment. The
    // underside keeps its authored tint and first claim on that energy.
    // Interpolated shading normals can cross the view horizon on curved
    // blades. Use the visible side rather than a fully mirrored backface.
    let visible = select(-n, n, dot(n, to_eye) >= 0.0);
    let sky_given = mix(sheen(visible, to_eye, back), back, subpixel);
    let fresnel = sheen(visible, to_eye, mat.canopy.w);
    let cuticle = mix(fresnel, mat.canopy.w, subpixel) * (1.0 - sky_given);
    let mirror = reflect(-to_eye, n);
    let mirror_amb = valley_env_radiance(mirror, select(leaf_rough, mirror_rough, back > 0.0));
    let indirect = (colour * shaded + through) * (1.0 - sky_given - cuticle)
        + mirror_amb * exposed * (mat.leaf_reflection.rgb * sky_given + vec3<f32>(cuticle));
    let radiance = indirect + direct * (colour * (1.0 - given) + metal)
        + incident * (max(cosine, 0.0) * mirrored.x * mirrored.y);
    return vec4<f32>(tone(forest_haze(in.world, max(radiance, vec3<f32>(0.0)))), 1.0);
}

@fragment
fn fragment(in: Varying, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    return shade_forest_foliage(in, front);
}

@fragment
fn fragment_fade(in: Varying, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let out = shade_forest_foliage(in, front);
    if (mid_fade_discard(in.clip, in.fade)) {
        discard;
    }
    return out;
}
