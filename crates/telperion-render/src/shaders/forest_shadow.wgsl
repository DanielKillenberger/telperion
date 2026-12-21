// Batched forest depth-only shadow pass: projects WoodArena vertices and packed
// FoliageArena instances into the world shadow light matrix with identical
// 1-cantilever trunk sway and area-conserving caster expansion.

struct ForestLight {
    matrix: mat4x4<f32>,
    caster: vec4<f32>, // x = near flag (foliage) or detail texel width (wood), y = wind strength, or < 0 in a calm pass following a contact's push, z = max_scale, w = is_detail (> 0.5)
    centre: vec4<f32>, // xyz = surface centre, w = first connector vertex
    eye: vec4<f32>,    // xyz = camera world pos, w > 0.5 when bark displacement active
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
    base_min_scale: vec4f,
    base_ext_scale: vec4f,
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
struct CasterMaterial { rows: array<vec4f,23>, layers: vec4u, shedding: array<vec4f,4>, inner_bark: vec4f }
@group(1) @binding(1) var<storage,read> caster_materials: array<CasterMaterial>;
@group(1) @binding(2) var<storage, read> limbs: array<LimbPose>;

@group(2) @binding(0) var<storage, read> placements: array<u32>;
@group(2) @binding(1) var<storage, read> packed: array<vec2<u32>>;
@group(2) @binding(2) var<storage, read> leaf_limbs: array<u32>;
@group(2) @binding(3) var<storage, read> sky_vis_buf: array<u32>;

fn forest_shadow_sky_vis(id: u32) -> f32 {
    let w = id >> 2u;
    if (w >= arrayLength(&sky_vis_buf)) { return 1.0; }
    return f32((sky_vis_buf[w] >> ((id & 3u) * 8u)) & 0xFFu) * (1.0 / 255.0);
}

fn shadow_rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

fn moving_caster(tree: ForestTreeGpu) -> bool {
    return light.caster.y > 0.0
        || (light.caster.y < 0.0 && (wind_domain.z > 0.0 || tree.wind_meta.y > 0.0));
}

fn caster_meta(tree: ForestTreeGpu) -> vec3f {
    let blend = tree.wind_meta.z;
    return vec3f(tree.wind_meta.xy, select(blend, blend * tree.shadow_meta.x, blend > 0.0));
}

@group(3) @binding(4) var bark_atlas_a: texture_2d_array<f32>;
@group(3) @binding(8) var bark_repeat: sampler;

fn forest_shadow_displace_chart(
    world_pos: vec3<f32>,
    world_nrm: vec3<f32>,
    rest_y: f32,
    v: vec3<f32>,
    mat: CasterMaterial,
    papery_gate: f32,
) -> vec3<f32> {
    let r = v.z;
    let ridge = mat.rows[16].x;
    if (r <= max(ridge, 0.025) || ridge <= 0.004) {
        return world_pos;
    }
    let dist = length(light.eye.xyz - world_pos);
    let near_hi = clamp(r * 10.0, 2.35, 9.0);
    if (dist >= near_hi || dist <= 0.08) {
        return world_pos;
    }
    let age_v = bark_age_eval(
        r,
        max(rest_y, 0.0),
        mat.rows[3].w,
        mat.rows[4].x,
        mat.rows[21].x,
        mat.rows[21].y,
    );
    let furrow_v = mix(mat.rows[4].w, mat.rows[16].z, age_v) * papery_gate;
    if (furrow_v <= 0.14) {
        return world_pos;
    }
    let circle = vec2f(cos(v.y), sin(v.y));
    let flow = bark_relief(r, ridge) * smoothstep(0.012, 0.032, ridge) * papery_gate;
    let uv = bark_coords_collar(circle, v.x, r, ridge, flow);
    let w = bark_blend(circle);
    let lod = mix(1.4, 2.4, smoothstep(0.5, near_hi, dist));
    let layer = i32(mat.layers.x);
    var h = 0.0;
    if (w < 1.0) { h = textureSampleLevel(bark_atlas_a, bark_repeat, uv.xy, layer, lod).z; }
    if (w > 0.0) { h = mix(h, textureSampleLevel(bark_atlas_a, bark_repeat, uv.zw, layer, lod).z, w); }
    let disp = bark_displacement_offset(h - 128.0 / 255.0, r, ridge, furrow_v, dist);
    if (abs(disp) <= 1e-6) {
        return world_pos;
    }
    var moved = world_pos + world_nrm * disp;
    if (world_pos.y >= 0.0 && moved.y < 0.0) { moved.y = 0.0; }
    return moved;
}

@vertex
fn wood(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) raw_coord: vec2<f32>,
    @location(3) radius_word: f32,
    @location(4) limb: u32,
    @location(5) local_limb: u32,
) -> @builtin(position) vec4<f32> {
    let tree_id = limb;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    // The resident wood remains intact. Only the shared curve overlay
    // grows radially, weighted by how much of a light texel it resolves.
    let charts = bark_charts(raw_coord, radius_word);
    let radius = charts.child.z;
    var rest = position;
    let slot = carving_slot(tree_id);
    if (slot != CARVING_NONE) { rest += normal * carved_offset(slot, position, radius); }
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
    var local_nrm = normal;
    if (fell_turns(position.y, local_limb, tree.fell)) {
        local_pos = fell_point(rest, tree.fell);
        local_nrm = fell_direction(normal, tree.fell);
    } else if (moving_caster(tree)) {
        let xform = forest_wind(rest, vec4f(tree.pos_yaw.xz, tree.sin_cos_mat_h.xy),
            tree.sin_cos_mat_h.w, tree.wind_sway.xyw, caster_meta(tree),
            local_limb & 0xFFFFu, select(BASE_OWNER, CURVE_OWNER, light.caster.x > 0.0), false);
        local_pos = xform.pos;
        local_nrm = qrot(xform.rot, normal);
    }
    var world_pos = shadow_rotate_y(local_pos, tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y)
        + tree.pos_yaw.xyz;
    let max_rad = max(radius, charts.parent.z);
    let near_hi = clamp(max_rad * 10.0, 2.35, 9.0);
    let eye_delta = light.eye.xyz - world_pos;
    if (light.eye.w > 0.5 && radius > 0.0 && max_rad > 0.025 && dot(eye_delta, eye_delta) < near_hi * near_hi) {
        let cut_fade = select(
            1.0,
            smoothstep(0.005, 0.08, abs(position.y - tree.fell.w)),
            tree.fell.w > 0.0,
        );
        if (cut_fade > 0.0) {
            let mat = caster_materials[u32(tree.sin_cos_mat_h.z + 0.5)];
            let dl = unpack2x16unorm(mat.layers.z);
            let st = unpack2x16unorm(mat.layers.w);
            let lenticels = st.x * smoothstep(0.0, 0.001, dl.y * 0.5) * smoothstep(0.0, 1.0, dl.x * 400.0);
            let papery_gate = 1.0 - smoothstep(0.08, 0.35, saturate(lenticels + mat.shedding[0].w));
            if (papery_gate > 0.0) {
                let world_nrm = normalize(shadow_rotate_y(local_nrm, tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y));
                var moved = forest_shadow_displace_chart(world_pos, world_nrm, position.y, charts.child, mat, papery_gate);
                if (charts.share > 0.0) {
                    let parent_moved = forest_shadow_displace_chart(world_pos, world_nrm, position.y, charts.parent, mat, papery_gate);
                    moved = mix(moved, parent_moved, charts.share);
                }
                world_pos = mix(world_pos, moved, cut_fade);
            }
        }
    }
    return light.matrix * vec4<f32>(world_pos, 1.0);
}

@group(3) @binding(7) var silhouette: texture_2d_array<f32>;
struct Caster {
    @builtin(position) @invariant clip: vec4f,
    @location(0) uv: vec2f,
    @location(1) @interpolate(flat) layer: u32,
    @location(2) @interpolate(flat) edge_meta: vec4f,
}

@fragment
fn cutout(in: Caster) {
    if (in.uv.x <= 0.0) { return; }
    let coord = vec2f(in.uv.x, in.uv.y * 2.0 - 1.0);
    let wcoord = leaf_sdf_warp_coord(coord, in.edge_meta.xy, in.edge_meta.z);
    let wuv = vec2f(wcoord.x, 0.5 + 0.5 * wcoord.y);
    let size = vec2i(textureDimensions(silhouette));
    let xy = clamp(vec2i(wuv * vec2f(size)), vec2i(0), size - 1);
    let field = leaf_edge_cut(
        wcoord,
        textureLoad(silhouette, xy, i32(in.layer), 0).z,
        in.edge_meta.xy,
        in.edge_meta.z,
        in.edge_meta.w,
    );
    if (field < 0.5) {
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
    @location(4) pivot: vec4f,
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
    let detail = light.caster.w > 0.5;
    let box_min = select(tree.base_min_scale.xyz, tree.box_min_radius.xyz, detail);
    let box_ext = select(tree.base_ext_scale.xyz, tree.box_ext_prefix.xyz, detail);
    let scale = select(tree.base_min_scale.w, tree.base_ext_scale.w, detail);
    let placement = leaf_transform(words, box_min, box_ext);
    let frame = leaf_rotation(words.x);
    let spray_up = vec3f(frame[0].y, frame[1].y, frame[2].y);
    let m = caster_materials[u32(tree.sin_cos_mat_h.z + 0.5)];
    let form_var = m.rows[21].z;
    let seed_id = forest_leaf_seed(words, tree_id);
    let sky = forest_shadow_sky_vis(placement_id);
    let tint = leaf_tint(m.rows[22], sky, frame[1].x) * select(1.0, 0.0, leaf_withered(words));
    let fold = max(-tint, 0.0) + smoothstep(0.62, 1.0, tint);
    let leaf_key = words.x ^ words.y ^ words.z;
    let chir_bit = select(0u, 1u, vary_ch(leaf_key, 5u).x < 0.5);
    let chir_u = select(0.75, 0.25, ((chir_bit ^ (tree_id & 1u)) != 0u));
    let chir = leaf_chirality(chir_u, form_var);
    let coord = sheet_coord(template_uv, sheet, form_var);
    let p = caster_position(
        position,
        normal,
        coord,
        sheet,
        pivot,
        seed_id,
        vec2f(m.rows[9].x, form_var),
        m.rows[19].xy,
        sky,
        spray_up,
        fold,
        chir,
    );
    let c = vec3f(light.centre.x * chir, light.centre.yz);
    let expanded = c + (p - c) * expand_scale;
    let local = scale * select(p * sqrt(weight), expanded, vertex_idx < u32(light.centre.w));
    let local_seat = placement[3].xyz;
    var local_pos = (placement * vec4<f32>(local, 1.0)).xyz;
    if (fell_cut(tree.fell)) {
        local_pos = fell_point(local_pos, tree.fell);
    } else if (moving_caster(tree)) {
        let owner = leaf_limbs[min(placement_id, arrayLength(&leaf_limbs) - 1u)];
        let xform = forest_wind(local_seat, vec4f(tree.pos_yaw.xz, tree.sin_cos_mat_h.xy),
            tree.sin_cos_mat_h.w, tree.wind_sway.xyw, caster_meta(tree),
            owner, select(BASE_OWNER, DETAIL_OWNER, detail), true);
        local_pos = xform.pos + qrot(xform.rot, local_pos - local_seat);
    }
    let world_pos = shadow_rotate_y(local_pos, tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y)
        + tree.pos_yaw.xyz;
    let uv = vec2f(coord.x, 0.5 + 0.5 * coord.y);
    let seed_edge = blade_seed(sheet, pivot, vary_ch(seed_id, 4u), 4u);
    let edge_active = select(0.0, form_var, sheet.w < 1024.0);
    return Caster(
        light.matrix * vec4<f32>(world_pos, 1.0),
        uv,
        m.layers.y,
        vec4f(seed_edge, edge_active, m.rows[22].x),
    );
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
