// Batched forest depth-only shadow pass: projects WoodArena vertices and packed
// FoliageArena instances into the world shadow light matrix with identical
// 1-cantilever trunk sway and area-conserving caster expansion.

struct ForestLight {
    matrix: mat4x4<f32>,
    caster: vec4<f32>, // x = near flag (foliage) or detail texel width (wood), y = wind strength, or < 0 in a calm pass following a contact's push, z = max_scale, w = has_limbs (> 0.5)
    centre: vec4<f32>, // xyz = surface centre, w = first connector vertex
};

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
    shadow_meta: vec4<f32>, // overlay edge fade, full leaf count, world and near counts
    fell: vec4<f32>,
};

@group(0) @binding(0) var<uniform> light: ForestLight;

/// A forest's passes share one block across trees, so none carries a tree's
/// twig contact impulses (`wind.wgsl`): its twigs lag their limbs and no more.
fn twig_slot_count() -> u32 {
    return 0u;
}
fn twig_slot(k: u32) -> mat3x4<f32> {
    return mat3x4<f32>();
}
@group(1) @binding(0) var<storage, read> trees: array<ForestTreeGpu>;
// ForestMaterialGpu also supplies thickness (row 9.x) and form (row 21.z)
// in addition to the atlas layer used for cutouts.
struct CasterMaterial { rows: array<vec4f,22>, layers: vec4u, shedding: array<vec4f,4> }
@group(1) @binding(1) var<storage,read> caster_materials: array<CasterMaterial>;
@group(1) @binding(2) var<storage, read> limbs: array<LimbPose>;

@group(2) @binding(0) var<storage, read> placements: array<u32>;
@group(2) @binding(1) var<storage, read> packed: array<vec2<u32>>;
@group(2) @binding(2) var<storage, read> leaf_limbs: array<u32>;

fn shadow_rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

@vertex
fn wood(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(3) radius_word: f32,
    @location(4) limb: u32,
    @location(5) local_limb: u32,
) -> @builtin(position) vec4<f32> {
    let tree_id = limb;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    // The resident wood remains intact. Only the shared curve overlay
    // grows radially, weighted by how much of a light texel it resolves.
    let radius = wood_radius(radius_word);
    var rest = position;
    if (light.caster.x > 0.0) {
        let detail = tree.wind_meta.w * tree.shadow_meta.x;
        // A felling cut's face (negative radius) casts nothing of its own.
        if (detail <= 0.0 || radius < 0.0) {
            return vec4<f32>(0.0, 0.0, -1.0, 1.0);
        }
        let resolved = smoothstep(0.0, light.caster.x, 2.0 * radius);
        rest -= normal * radius * (1.0 - resolved * detail);
    }
    var local_pos = rest;
    if (fell_turns(position.y, local_limb, tree.fell)) {
        local_pos = fell_point(rest, tree.fell);
    } else if (light.caster.y > 0.0 || (light.caster.y < 0.0 && tree.wind_meta.y > 0.0)) {
        // A calm pass following a push (y < 0) moves only the trees carrying limbs.
        let limb_count = u32(max(tree.wind_meta.y, 0.0) + 0.5);
        let wind_blend = tree.wind_meta.z * tree.shadow_meta.x;
        if (limb_count > 0u && wind_blend > 0.0) {
            let limb_base = u32(max(tree.wind_meta.x, 0.0) + 0.5);
            let max_idx = arrayLength(&limbs) - 1u;
            let l_idx = min(limb_base + min(local_limb & 0xFFFFu, limb_count - 1u), max_idx);
            let far_sway = vec3<f32>(tree.wind_sway.x, tree.wind_sway.y, tree.wind_sway.w);
            let xform = blend_far_wind(rest, eval_limb(rest, limbs[l_idx]), far_sway, wind_blend);
            local_pos = xform.pos;
        } else {
            let s = clamp(rest.y * tree.wind_sway.w, 0.0, 1.0);
            let rv = vec3<f32>(tree.wind_sway.y, 0.0, -tree.wind_sway.x);
            let q_chord = quat_from_rotvec(rv * (0.5 * s));
            let q_tan = quat_from_rotvec(rv * s);
            local_pos = qrot(q_chord, vec3<f32>(0.0, rest.y, 0.0))
                + qrot(q_tan, vec3<f32>(rest.x, 0.0, rest.z));
        }
    }
    let world_pos = shadow_rotate_y(local_pos, tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y)
        + tree.pos_yaw.xyz;
    return light.matrix * vec4<f32>(world_pos, 1.0);
}

@group(3) @binding(7) var silhouette: texture_2d_array<f32>;
struct Caster {
    @builtin(position) @invariant clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) layer: u32,
}

@fragment
fn cutout(in: Caster) {
    let size = vec2i(textureDimensions(silhouette));
    let xy = clamp(vec2i(in.uv*vec2f(size)), vec2i(0), size-1);
    if (in.uv.x > 0.0 && textureLoad(silhouette, xy, i32(in.layer), 0).z < 0.5) {
        discard;
    }
}

@vertex
fn foliage(
    @builtin(instance_index) instance: u32,
    @builtin(vertex_index) vertex_idx: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3f,
    @location(2) template_uv: vec2f,
    @location(3) sheet: vec4f,
) -> Caster {
    let pair = packed[instance];
    let placement_id = pair.x & 0x7fffffffu;
    let tree_id = pair.y;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];

    let count = select(tree.shadow_meta.z, tree.shadow_meta.w, light.caster.x > 0.5);
    let tail_area = count - (ceil(count) - 1.0);
    let weight = select(1.0, tail_area, (pair.x & 0x80000000u) != 0u);
    let expand_scale = min(sqrt(weight * tree.shadow_meta.y / count), light.caster.z);


    let base = placement_id * LEAF_WORDS;
    let words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
    let placement = leaf_transform(words, tree.box_min_radius.xyz, tree.box_ext_prefix.xyz);
    let m = caster_materials[u32(tree.sin_cos_mat_h.z+0.5)];
    let coord = sheet_coord(template_uv, sheet, m.rows[21].z);
    let p = caster_position(position, normal, coord, sheet, forest_leaf_seed(words, tree_id), vec2f(m.rows[9].x, m.rows[21].z));
    let expanded = light.centre.xyz + (p - light.centre.xyz) * expand_scale;
    let local = select(p * sqrt(weight), expanded, vertex_idx < u32(light.centre.w));
    let local_seat = placement[3].xyz;
    var local_pos = (placement * vec4<f32>(local, 1.0)).xyz;
    if (fell_cut(tree.fell)) {
        // Every leaf of a felled tree turns with it.
        local_pos = fell_point(local_pos, tree.fell);
    } else if (light.caster.y > 0.0 || (light.caster.y < 0.0 && tree.wind_meta.y > 0.0)) {
        // A calm pass following a push (y < 0) moves only the trees carrying limbs.
        let limb_count = u32(max(tree.wind_meta.y, 0.0) + 0.5);
        let wind_blend = tree.wind_meta.z * tree.shadow_meta.x;
        if (limb_count > 0u && wind_blend > 0.0 && light.caster.w > 0.5) {
            let limb_base = u32(max(tree.wind_meta.x, 0.0) + 0.5);
            let local_limb = leaf_limbs[min(placement_id, arrayLength(&leaf_limbs) - 1u)];
            let max_idx = arrayLength(&limbs) - 1u;
            let l_idx = min(limb_base + min(local_limb, limb_count - 1u), max_idx);
            let far_sway = vec3<f32>(tree.wind_sway.x, tree.wind_sway.y, tree.wind_sway.w);
            let xform = blend_far_wind(local_seat, eval_bearer(local_seat, limbs[l_idx]), far_sway, wind_blend);
            local_pos = xform.pos + qrot(xform.rot, local_pos - local_seat);
        } else {
            let s = clamp(local_seat.y * tree.wind_sway.w, 0.0, 1.0);
            let rv = vec3<f32>(tree.wind_sway.y, 0.0, -tree.wind_sway.x);
            let q_chord = quat_from_rotvec(rv * (0.5 * s));
            let q_tan = quat_from_rotvec(rv * s);
            let swayed_seat = qrot(q_chord, vec3<f32>(0.0, local_seat.y, 0.0))
                + qrot(q_tan, vec3<f32>(local_seat.x, 0.0, local_seat.z));
            local_pos = swayed_seat + qrot(q_tan, local_pos - local_seat);
        }
    }
    let world_pos = shadow_rotate_y(local_pos, tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y)
        + tree.pos_yaw.xyz;
    let uv = vec2f(coord.x,0.5 + 0.5*coord.y);
    let layer = caster_materials[u32(tree.sin_cos_mat_h.z+0.5)].layers.y;
    return Caster(light.matrix * vec4<f32>(world_pos, 1.0), uv, layer);
}

// Sculpted ground: hillsides and ridges throw their own shadow into the same
// map. The surface is static, so it is only projected.
@vertex
fn terrain(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
    return light.matrix * vec4<f32>(position, 1.0);
}

// The undergrowth's stones (fn-393): one shared boulder, turned, squashed
// upright and scaled into place exactly as the lit draw places it.
@vertex
fn stone(
    @location(0) position: vec3<f32>,
    @location(4) pos_scale: vec4<f32>,
    @location(5) rot_tint: vec4<f32>,
) -> @builtin(position) vec4<f32> {
    let squash = clamp(rot_tint.y, 0.3, 1.5);
    let local = position * vec3<f32>(1.0, squash, 1.0) * pos_scale.w;
    let world = shadow_rotate_y(local, sin(rot_tint.x), cos(rot_tint.x)) + pos_scale.xyz;
    return light.matrix * vec4<f32>(world, 1.0);
}
