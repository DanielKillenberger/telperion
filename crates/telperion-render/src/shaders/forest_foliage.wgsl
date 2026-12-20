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
    fell: vec4<f32>,
    base_min_scale: vec4f,
    base_ext_scale: vec4f,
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
    phenology: vec4f,
    atlas_layers: vec4<u32>, // bark, leaf, lenticel dimensions, strength/tint
    shedding: array<vec4f, 4>,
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
    sky_vis: u32,
};

@group(3) @binding(0) var<storage, read> placements: array<u32>;
@group(3) @binding(1) var<storage, read> packed: array<PackedLeaf>;
@group(3) @binding(2) var<uniform> draw_slot: vec4<u32>; // x = start, y = level, z = vertex_count
@group(3) @binding(3) var<storage, read> morph_targets: array<MorphTarget>;
@group(3) @binding(4) var<storage, read> clusters: array<ClusterNodeGpu>;
@group(3) @binding(5) var<storage, read> sky_vis_buf: array<u32>;

fn forest_leaf_sky_vis(id: u32) -> f32 {
    let word_idx = id >> 2u;
    if (word_idx >= arrayLength(&sky_vis_buf)) {
        return 1.0;
    }
    let shift = (id & 3u) * 8u;
    return f32((sky_vis_buf[word_idx] >> shift) & 0xFFu) * (1.0 / 255.0);
}

override single_sample: bool = false;

struct Varying {
    // INSPECT @location(11) inspection: vec3f,
    @builtin(position) @invariant clip: vec4<f32>,
    // Only dormant materials retain the historical planar caster.
    @location(9) caster: vec3f,
    @location(10) @interpolate(flat) flush_seed: vec4f,
    @location(0) normal: vec3<f32>,
    @location(1) world: vec3<f32>,
    @location(2) @interpolate(flat) leaf: vec4<f32>,
    @location(3) coord: vec2<f32>,
    @location(4) @interpolate(flat) outward_withered: vec4<f32>,
    @location(5) @interpolate(flat) mat_id: u32,
    @location(6) @interpolate(flat) fade: f32,
    @location(7) @interpolate(flat) warmth: f32,
    // Undisplaced unscaled element-mesh position (metres) + curl LOD weight (`1 - lod_morph`).
    @location(8) mesh_pos: vec4<f32>,
};

fn forest_rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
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
    @location(2) template_uv: vec2<f32>,
    @location(3) sheet: vec4f,
) -> Varying {
    let item = packed[draw_slot.x + instance];
    let detail = (item.tree_id & 0x80000000u) != 0u;
    let tree_id = item.tree_id & 0x7fffffffu;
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
    var mesh_uv = template_uv;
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
            mesh_uv.y += mt.nrm.w * lod_morph;
        }
    }

    // 2. Decode own leaf or cluster node.
    let is_cluster = (item.node_id & 0x80000000u) != 0u;
    let raw_id = item.node_id & 0x7FFFFFFFu;
    var words = vec3<u32>(0u);
    var own_scale = 0.0;
    var own_sky_vis = 1.0;
    if (is_cluster) {
        let c = clusters[min(raw_id, arrayLength(&clusters) - 1u)];
        words = vec3<u32>(c.w0, c.w1, c.w2);
        own_scale = leaf_scale(words);
        own_sky_vis = f32(c.sky_vis & 0xFFu) * (1.0 / 255.0);
    } else {
        let base = raw_id * LEAF_WORDS;
        words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
        own_scale = leaf_scale(words);
        own_sky_vis = forest_leaf_sky_vis(raw_id);
    }

    let box_min = select(tree.base_min_scale.xyz, tree.box_min_radius.xyz, detail);
    let box_ext = select(tree.base_ext_scale.xyz, tree.box_ext_prefix.xyz, detail);
    let own_seat = leaf_position(words, box_min, box_ext);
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
        let p_seat = leaf_position(p_words, box_min, box_ext);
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
            let p_sky = f32(p_node.sky_vis & 0xFFu) * (1.0 / 255.0);
            own_sky_vis = mix(p_sky, own_sky_vis, split_t);
        } else {
            eff_scale = own_s * split_t;
        }
    }

    let sin_y = tree.sin_cos_mat_h.x;
    let cos_y = tree.sin_cos_mat_h.y;
    let mat = materials[min(mat_id, arrayLength(&materials) - 1u)];

    let progress = leaf_senescence(mat.phenology.x, own_sky_vis, rot[1].x) * (1.0 - own_withered);
    let fold = mat.phenology.y + smoothstep(0.62, 1.0, progress);
    let coord = sheet_coord(mesh_uv, sheet, mat.bark_height.z);
    var bend = 0.0;
    var expanded = mesh_pos;
    var curl_pos = mesh_pos;
    let curl_nrm = mesh_nrm;
    let lod_keep = 1.0 - lod_morph;
    if (!is_clay() && coord.x > 0.0 && lod_keep > 0.001) {
        let delta = leaf_offset(sheet, curl_nrm, coord.x, offsets, mat.bark_height.z) * lod_keep;
        expanded += delta;
        curl_pos = expanded;
        let curl = leaf_surface_curl(coord, offsets, mat.leaf_detail.x, mat.bark_height.z, length(sheet.xyz), fold);
        bend = curl.x * lod_keep * eff_scale;
        curl_pos += normalize(curl_nrm) * (curl.x * lod_keep);
    }

    var local_pos = local_seat + rot * (curl_pos * eff_scale);
    var local_nrm = rot * curl_nrm;

    // INSPECT let rest = local_pos;
    // Every leaf of a felled tree turns with it and sways no more.
    let felled = fell_cut(tree.fell);
    if (felled) {
        local_pos = fell_point(local_pos, tree.fell);
        local_nrm = fell_direction(local_nrm, tree.fell);
    } else if (wind_domain.z > 0.0 || tree.wind_meta.y > 0.0 || u.wind.z > 0.0) {
        let xform = forest_wind(local_seat, vec4f(tree.pos_yaw.xz, tree.sin_cos_mat_h.xy),
            tree.sin_cos_mat_h.w, tree.wind_sway.xyw, tree.wind_meta.xyz,
            item.limb_morph & 0xFFFFu, select(BASE_OWNER, DETAIL_OWNER, detail), true);
        var q_hinge = leaf_hinge_quat(local_seat, own_seed, u.wind.w, xform.gust, 0.35);
        if (morph_hinge) {
            let q_hp = leaf_hinge_quat(local_seat, p_seed_val, u.wind.w, xform.gust, 0.35);
            let q_ha = select(q_hinge, -q_hinge, dot(q_hp, q_hinge) < 0.0);
            let q_hm = mix(q_hp, q_ha, split_t);
            let q_hl = length(q_hm);
            q_hinge = select(q_hinge, q_hm / q_hl, q_hl > 1e-6);
        }
        let h_pos = qrot(q_hinge, curl_pos * eff_scale);
        let h_nrm = qrot(q_hinge, curl_nrm);
        local_pos = local_seat + rot * h_pos;
        local_nrm = rot * h_nrm;
        local_pos = xform.pos + qrot(xform.rot, local_pos - local_seat);
        local_nrm = qrot(xform.rot, local_nrm);
    }

    let world_pos = forest_rotate_y(local_pos, sin_y, cos_y) + tree.pos_yaw.xyz;
    let world_nrm = forest_rotate_y(local_nrm, sin_y, cos_y);

    var crown_depth = 0.0;
    var outward_world = vec3<f32>(0.0);
    var overhead = 1.0;
    let crown_flags = u32(tree.crown_min_valid.w + 0.5);
    let has_crown = (crown_flags & 1u) != 0u;
    let has_volumetric = (crown_flags & 2u) != 0u;
    var centre = vec3<f32>(0.0);
    var radii = vec3<f32>(1.0);
    if (has_crown) {
        centre = 0.5 * (tree.crown_min_valid.xyz + tree.crown_max_phase.xyz);
        radii = max(0.5 * (tree.crown_max_phase.xyz - tree.crown_min_valid.xyz), vec3<f32>(1e-4));
        var outward = crown_outward(local_seat, centre, radii);
        if (felled) {
            outward = fell_direction(outward, tree.fell);
        }
        outward_world = forest_rotate_y(outward, sin_y, cos_y);
    }
    if (has_volumetric) {
        crown_depth = 1.0 - own_sky_vis;
        if (mat.crown_shade.x > 0.0) {
            overhead = volumetric_sky_occlusion(own_sky_vis, mat.crown_shade.x, 1.65, 0.12);
        }
    } else if (has_crown) {
        crown_depth = 1.0 - clamp(length((local_seat - centre) / radii), 0.0, 1.0);
        if (mat.crown_shade.x > 0.0) {
            let chord = crown_chord(local_seat, vec3<f32>(0.0, 1.0, 0.0), centre, radii);
            overhead = through_crown(chord, mat.crown_shade.x);
        }
    }

    var out: Varying;
    out.clip = u.view_projection * vec4<f32>(world_pos, 1.0);
    out.normal = world_nrm;
    out.world = world_pos;
    out.caster = world_pos - world_nrm * select(bend, 0.0, mat.bark_height.z > 0.0);
    out.flush_seed = vec4f(shaft_seed(sheet, offsets), length(sheet.xyz), progress);
    out.leaf = vec4<f32>(offsets, crown_depth, overhead);
    out.coord = coord;
    out.outward_withered = vec4<f32>(outward_world, own_withered);
    out.mat_id = (mat_id & 0x7FFFFFFFu) | select(0u, 0x80000000u, has_volumetric);
    out.fade = tree.pos_yaw.w;
    // Sample before wind, at the continuously moving parent/child seat.
    // Two oblique waves break up colour over branch-sized groups of leaves.
    let phase = tree.crown_max_phase.w;
    let sector = sin(dot(local_seat, vec3<f32>(1.8, 2.3, -1.2)) + 6.283 * phase)
        * sin(dot(local_seat, vec3<f32>(-1.4, 0.8, 2.1)));
    out.warmth = (phase - 0.5 + 0.55 * sector)
        * min(0.32, mat.leaf_variation.w - mat.leaf_variation.z) * (1.0 - own_withered);
    out.mesh_pos = vec4<f32>(expanded, lod_keep);
    // INSPECT var cluster = 0u;
    // INSPECT if (is_cluster) { cluster = clusters[raw_id].sky_vis >> 8u; }
    // INSPECT out.inspection = inspect_leaf(u32(tree.crown_min_valid.w) >> 2u, draw_slot.y, cluster, select(distance(rest, local_pos), 0.0, felled));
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

fn shade_forest_foliage(in: Varying, front: bool) -> vec4<f32> {
    let geometric = normalize(select(-in.normal, in.normal, front));
    let pixel = fwidth(in.coord);
    let dpdx_w = dpdx(in.world);
    let dpdy_w = dpdy(in.world);
    let dpdx_m = dpdx(in.mesh_pos.xyz);
    let dpdy_m = dpdy(in.mesh_pos.xyz);
    let dpdx_c = dpdx(in.coord);
    let dpdy_c = dpdy(in.coord);
    let mat_id = in.mat_id & 0x7FFFFFFFu;
    let has_volumetric = (in.mat_id & 0x80000000u) != 0u;
    let mat = materials[min(mat_id, arrayLength(&materials) - 1u)];
    let uv = vec2f(in.coord.x, 0.5 + 0.5*in.coord.y);
    let layer = i32(mat.atlas_layers.y);
    let shape = textureSample(leaf_atlas_a, leaf_clamp, uv, layer);
    let surface = textureSample(leaf_atlas_b, leaf_clamp, uv, layer);
    let alpha = leaf_alpha(surface.z,in.coord,false);
    let width = max(pixel.x,pixel.y);
    let margin = mix(leaf_margin(surface.z,mat.margin.w), mat.leaf_colour_detail.y, smoothstep(0.5,2.0,width));
    if (single_sample && alpha < 0.5) { discard; }
    // INSPECT if (u.ray_forward.w > 0.0) { return vec4f(in.inspection, alpha); }
    // Under 4x MSAA alpha-to-coverage, alpha <= 0 covers 0 samples: skip
    // screen-space occlusion, 14-tap PCSS shadows, IBL, and PBR shading.
    if (!single_sample && alpha <= 0.0) { return vec4<f32>(0.0); }
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(geometric),alpha);
    }

    let sun = u.sun_direction.xyz;
    // A transmitting sheet receives sunlight on the sunward side, even
    // when the eye sees the other face. Bias into light, never into itself.
    let ss = screen_occlusion(in.clip.xy, in.world);
    let sun_dot = dot(geometric, sun);
    let receiver = select(-geometric, geometric, sun_dot >= 0.0) * max(abs(sun_dot), 0.35);
    let incident = u.sun.rgb * min(forest_sunlight(in.caster, receiver, in.clip.xy), ss.y);

    // The anchor inherits the parent's colour continuously during a split.
    let face = leaf_face(mat.leaf_front.rgb, mat.leaf_back.rgb, mat.leaf_dead, front, in.outward_withered.w);
    let subpixel = leaf_filter(width, surface.w);
    let eye = normalize(u.eye.xyz - in.world);
    let nv_geom = saturate(abs(dot(geometric, eye)));
    let atlas_blur = 1.0 - (1.0 - subpixel) * smoothstep(0.06, 0.42, nv_geom);
    let progress = in.flush_seed.w;
    let dry = smoothstep(0.42, 0.92, progress);
    var curl_slope = vec2f(0.0);
    if (in.coord.x > 0.0 && in.mesh_pos.w > 0.001) {
        curl_slope = leaf_surface_curl_slopes(
            in.coord,
            in.leaf.xy,
            mat.leaf_detail.x,
            mat.bark_height.z,
            in.flush_seed.z, mat.phenology.y + smoothstep(0.62, 1.0, progress),
            dpdx_m,
            dpdy_m,
            dpdx_c,
            dpdy_c,
        ) * ((1.0 - 0.5 * subpixel) * in.mesh_pos.w);
    }
    let n = leaf_surface_normal(
        geometric,
        dpdx_w,
        dpdy_w,
        dpdx_c,
        dpdy_c,
        shape.xy,
        curl_slope,
        select(-1.0, 1.0, front),
        atlas_blur,
    );
    let fields = leaf_detail_fields(surface);
    let modulation = 1.0 + 0.36*shape.z + 0.60*fields.x + mat.leaf_colour_detail.x*fields.y*1.48;
    let hue = mix(mat.leaf_variation.x, mat.leaf_variation.y, in.leaf.x);
    let brightness = 1.0 + mix(mat.leaf_variation.z, mat.leaf_variation.w, in.leaf.y);
    let vitality = vec3<f32>(1.0) + vec3<f32>(1.55, 0.42, -0.85) * in.warmth;
    let age = (in.leaf.x-0.5)*(mat.leaf_variation.w-mat.leaf_variation.z);
    var pigment = leaf_pigment(front,face,shape.z,age,modulation-1.0);
    pigment = leaf_flush(pigment, in.coord, in.flush_seed.xy, 1.0 - in.leaf.z,
        mat.bark_height.w * (1.0 - in.outward_withered.w));
    pigment = leaf_season(pigment, mat.leaf_dead.rgb, 1.0 - in.leaf.z,
        mat.phenology.z, progress, mat.phenology.y * (1.0 - in.outward_withered.w));
    // Subtle ~4% deterministic organic aging / sun-stress / warm bronzing in
    // healthy crowns (dormant on withered/autumn leaves or zero-variation tests).
    let var_active = smoothstep(0.0, 0.02, abs(mat.leaf_variation.y - mat.leaf_variation.x) + abs(mat.leaf_variation.w - mat.leaf_variation.z));
    let living_crown = (1.0 - in.outward_withered.w) * var_active;
    if (living_crown > 0.01) {
        let cluster_wave = 0.5 + 0.5 * sin(dot(in.world, vec3<f32>(0.9, 0.6, -0.75)));
        let stress_roll = fract(in.leaf.x * 13.7 + in.leaf.y * 7.3 + 0.18 * cluster_wave);
        let stressed = smoothstep(0.945, 0.992, stress_roll) * living_crown;
        if (stressed > 0.001) {
            let bronze = pigment * vec3<f32>(1.26, 1.06, 0.58);
            pigment = mix(pigment, bronze, 0.52 * stressed);
        }
    }
    var tissue_rough = leaf_roughness(mat.leaf_detail.y,shape.z,fields.x,surface.w,subpixel);
    tissue_rough = mix(tissue_rough, 0.93, dry);
    var coat = leaf_cuticle(front, mat.leaf_detail.z, tissue_rough, mat.canopy.w, 0.0, 0.0);
    if (leaf_felt_enabled && mat.leaf_detail.w > 0.0 && !front && in.coord.x > 0.0) {
        pigment = leaf_felt(pigment, mat.leaf_detail.w, nv_geom, fields.y, subpixel);
        coat = leaf_cuticle(false, mat.leaf_detail.z, tissue_rough, mat.canopy.w, mat.leaf_detail.w, fields.y * (1.0 - subpixel));
    }
    let colour = clamp(
        hue_shift(pigment, hue) * brightness * modulation * vitality + margin * mat.margin.rgb,
        vec3<f32>(0.0),
        vec3<f32>(1.0),
    );

    let interior = 1.0 - mat.leaf_front.w*in.leaf.z;
    let lit = canopy_normal(n, in.outward_withered.xyz, mat.canopy.x);
    let exposed = (1.0 - mat.bark_extra.y*in.leaf.z)*interior*in.leaf.w;
    let sky_vis = 1.0 - in.leaf.z;
    let vol_strength = select(0.0, clamp(mat.crown_shade.x * 2.4, 0.0, 1.0), has_volumetric);
    let vol_t = smoothstep(0.04, 0.86, sky_vis);
    let vol_ambient = mix(1.0, mix(0.48, 1.0, vol_t), vol_strength);
    let direct = incident * wrapped(dot(lit,sun), mat.canopy.y);
    let sky_mean = 0.5*(u.sky_zenith.rgb + u.sky_horizon.rgb);
    let bounce_tint = leaf_bounce(mat.leaf_front.rgb, mat.canopy.y);
    let light = leaf_light(sky_mean * vol_ambient, u.ground_colour.rgb,
        bounce_tint, interior, exposed, u.sun.rgb * max(sun.y, 0.0));
    let sky_ibl = ibl_diffuse(lit);
    let deep_core = (1.0 - sky_vis) * (1.0 - sky_vis);
    let leaf_indirect = sky_mean * vol_ambient * (
        canopy_interior_bounce(sky_vis, exposed, bounce_tint, mat.transmission.rgb)
        + (1.0 - exposed) * deep_core * (0.066 + 0.68 * bounce_tint)
    );
    let shade_floor = light.below * (1.0 - exposed) * (0.5 - 0.5 * lit.y) * (0.76 + 0.24 * sky_vis);
    let wrap_fill = u.sky_horizon.rgb * (mat.canopy.y * (0.28 + 1.10 * shape.w) * (1.0 - 0.5 * lit.y) * exposed);
    let shaded = ((sky_ibl * exposed + wrap_fill) * vol_ambient + shade_floor) * ss.x
        + leaf_indirect * mix(0.55, 1.0, ss.x);
    let behind = mix(light.above,light.below,0.5 + 0.5*lit.y);
    let transmittance = leaf_optical_transmittance(mat.transmission, shape.w, in.coord.x, false, in.outward_withered.w) * (1.0 - 0.72 * dry);
    let through = leaf_scatter(n,eye,sun,incident,behind,transmittance,mat.canopy.z);

    let rough = coat.y;
    let polish = mat.leaf_colour_detail.w;
    let mirrors = LeafMirrors(mat.leaf_reflection, coat.x, mat.leaf_colour_detail.z,
        sqrt(mix(polish*polish,1.0,subpixel)), coat.z);
    let mirror = reflect(-eye,n);
    // Waxy leaf cuticles reflect the real directional physical Sky IBL cubemap,
    // attenuated cleanly at grazing angles on rough surfaces to prevent blue sky striping.
    let env_g = 1.0 - saturate(abs(dot(n, eye)));
    let env_atten = 1.0 - 0.80 * rough * env_g * env_g;
    let environment = ibl_specular(mirror, rough) * (mix(0.28 * interior, 1.0, light.exposed) * ss.x * env_atten);
    var underside = vec3f(0.0);
    if (!front && mirrors.back.w > 0.0) {
        underside = valley_env_radiance(mirror,mirrors.polish)*light.exposed;
    }
    let grazing_geom = 1.0 - nv_geom;
    let refl_filter = clamp(max(subpixel, 0.78 * rough * grazing_geom * grazing_geom), 0.0, 1.0);
    let diffuse = leaf_fill(sky_mean * vol_ambient, u.sun.rgb * max(sun.y, 0.0),
        u.ground_colour.rgb, bounce_tint, exposed, colour, coat.x);
    var radiance = leaf_reflected(n,eye,sun,incident,direct,colour,shaded,through,
        environment,underside,mirrors,front,margin,rough,refl_filter) + diffuse;
    return vec4<f32>(tone(forest_haze(in.world, max(radiance, vec3<f32>(0.0)))), alpha);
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
