// Batched Mid/Far forest foliage pass: reads packed (placement_id, tree_id)
// pairs against shared FoliageArena placements and deduplicated element geometry,
// applying area-preserving enlargement, 1-cantilever trunk sway, canopy shading,
// transmission, leaf variation, shadow map, and aerial perspective.

struct ForestTreeGpu {
    pos_yaw: vec4<f32>,
    sin_cos_mat_h: vec4<f32>,
    box_min_overlap: vec4<f32>,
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
    bark_relief_a: vec4<f32>,
    bark_relief_b: vec4<f32>,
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
    leaf_pose: vec4<f32>,
    bark_tint: vec4<f32>,
    bark_height: vec4<f32>, // height, span, blade expansion and chroma variation
    phenology: vec4f,
    atlas_layers: vec4<u32>, // bark, leaf, lenticel dimensions, strength/tint
    shedding: array<vec4f, 4>,
    inner_bark: vec4<f32>,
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
    // Read inside the leaf: at the centre of a pixel a thin needle only touches,
    // it would point past the needle's edge.
    @location(0) @interpolate(perspective, centroid) normal: vec3<f32>,
    @location(1) world: vec3<f32>,
    @location(2) @interpolate(flat) leaf: vec4<f32>,
    @location(3) coord: vec2<f32>,
    @location(4) @interpolate(flat) outward_withered: vec4<f32>,
    @location(5) @interpolate(flat) mat_id: u32,
    @location(6) @interpolate(flat) fade_warmth: vec2<f32>,
    @location(7) @interpolate(flat) color_meta: vec4<f32>,
    // Undisplaced unscaled element-mesh position (metres) + curl LOD weight (`1 - lod_morph`).
    @location(8) mesh_pos: vec4<f32>,
    /// Offset from the midrib, `leaf_lateral`.
    @location(13) lateral: f32,
    @location(12) @interpolate(flat) edge_meta: vec4<f32>,
};

fn forest_rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

fn forest_haze(world: vec3<f32>, radiance: vec3<f32>) -> vec3<f32> {
    return aerial_haze(world, radiance);
}

/// How large the finer shape and the coarser one that takes its place are
/// drawn, `t` of the way over. Both stand in the same place and hide each
/// other, so each stays larger than half the area would make it; together
/// they cover what either does alone. `handed_over` in morph.rs is the same.
fn handed_over(t: f32) -> vec2f {
    if (t >= 1.0 - 1e-6) { return vec2f(0.0, 1.0); }
    let turn = t * 1.57079632679;
    return sqrt(max(vec2f(cos(turn), sin(turn)), vec2f(0.0)));
}

@vertex
fn vertex(
    @builtin(instance_index) instance: u32,
    @builtin(vertex_index) vertex_idx: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) template_uv: vec2<f32>,
    @location(3) sheet: vec4f,
    @location(4) pivot: vec4f,
    @location(5) face: vec3f,
) -> Varying {
    let item = packed[draw_slot.x + instance];
    let detail = (item.tree_id & 0x80000000u) != 0u;
    let tree_id = item.tree_id & 0x7fffffffu;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    let mat_id = u32(tree.sin_cos_mat_h.z + 0.5);

    // 1. Continuous ElementBucket vertex geomorphing (`lod_morph in [0, 1]`):
    //    - Nested levels (`mt.pos.w == 0`): linear collapse onto coarse section vertices.
    //    - Disjoint levels (`draw_slot.w != 0`, e.g. coarse envelope vs needle spray):
    //      one shrinks as the other grows (`handed_over`), with
    //      exact discrete triangle sets at both `lod_morph = 0` and `lod_morph = 1`.
    let lod_morph = f32((item.limb_morph >> 16u) & 0xFFFFu) * (1.0 / 65535.0);
    var mesh_pos = position;
    var mesh_nrm = normal;
    var mesh_uv = template_uv;
    if (draw_slot.y > 0u && (lod_morph > 0.0 || draw_slot.w != 0u)) {
        let m_idx = min(draw_slot.y * draw_slot.z + vertex_idx, arrayLength(&morph_targets) - 1u);
        let mt = morph_targets[m_idx];
        if (mt.pos.w > 0.5) {
            let s = handed_over(lod_morph).y;
            mesh_pos = mix(mt.pos.xyz, position, s);
        } else if (mt.pos.w < -0.5) {
            let s = handed_over(lod_morph).x;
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
    var chir_bit = 0u;
    if (is_cluster) {
        let c = clusters[min(raw_id, arrayLength(&clusters) - 1u)];
        words = vec3<u32>(c.w0, c.w1, c.w2);
        own_scale = leaf_scale(words);
        own_sky_vis = f32(c.sky_vis & 0xFFu) * (1.0 / 255.0);
        chir_bit = (c.sky_vis >> 16u) & 1u;
    } else {
        let base = raw_id * LEAF_WORDS;
        words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
        own_scale = leaf_scale(words);
        own_sky_vis = forest_leaf_sky_vis(raw_id);
        let leaf_key = words.x ^ words.y ^ words.z;
        chir_bit = select(0u, 1u, vary_ch(leaf_key, 5u).x < 0.5);
    }

    let box_min = select(tree.base_min_scale.xyz, tree.box_min_overlap.xyz, detail);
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
    var ch0 = vary_ch(own_seed, 0u);
    var ch1 = vary_ch(own_seed, 1u);
    var ch2 = vary_ch(own_seed, 2u);
    var ch3 = vary_ch(own_seed, 3u);
    var ch4 = vary_ch(own_seed, 4u);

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
            ch0 = mix(vary_ch(p_seed, 0u), ch0, split_t);
            ch1 = mix(vary_ch(p_seed, 1u), ch1, split_t);
            ch2 = mix(vary_ch(p_seed, 2u), ch2, split_t);
            ch3 = mix(vary_ch(p_seed, 3u), ch3, split_t);
            ch4 = mix(vary_ch(p_seed, 4u), ch4, split_t);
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

    let tint = leaf_tint(mat.phenology, own_sky_vis, rot[1].x) * (1.0 - own_withered);
    let fold = max(-tint, 0.0) + smoothstep(0.62, 1.0, tint);
    let coord = sheet_coord(mesh_uv, sheet, mat.bark_height.z);
    let seed_shape = blade_seed(sheet, pivot, ch0, 0u);
    let seed_col = blade_seed(sheet, pivot, ch3, 3u);
    let seed_edge = blade_seed(sheet, pivot, ch4, 4u);
    var expanded = mesh_pos;
    var curl_pos = mesh_pos;
    var curl_nrm = mesh_nrm;
    let chir_u = select(0.75, 0.25, ((chir_bit ^ (tree_id & 1u)) != 0u));
    let chir = select(1.0, leaf_chirality(chir_u, mat.bark_height.z), !is_clay());
    let lod_keep = 1.0 - lod_morph;
    if (!is_clay() && coord.x > 0.0 && lod_keep > 0.001) {
        let delta = leaf_offset(sheet, curl_nrm, coord.x, seed_shape, mat.bark_height.z) * lod_keep;
        expanded += delta;
        curl_pos = expanded;
        let curl = leaf_surface_curl(coord, seed_shape, mat.leaf_detail.x, mat.bark_height.z, length(sheet.xyz), fold,
            vec2f(leaf_half_width(sheet, coord.y), 0.0));
        curl_pos += sheet_face(face, curl_nrm) * (curl.x * lod_keep);
        if (sheet.w < 1024.0) {
            let spray_up = vec3f(rot[0].y, rot[1].y, rot[2].y);
            var q = leaf_blade_pose(
                sheet,
                blade_seed(sheet, pivot, ch1, 1u),
                blade_seed(sheet, pivot, ch2, 2u),
                own_sky_vis,
                mat.leaf_detail.x,
                mat.bark_height.z,
                mat.leaf_pose.x,
                mat.leaf_pose.y,
                spray_up,
                chir,
            );
            let q_id = vec4f(0.0, 0.0, 0.0, 1.0);
            let q_a = select(q, -q, q.w < 0.0);
            q = normalize(mix(q_id, q_a, lod_keep));
            curl_pos = pivot.xyz + leaf_qrot(q, curl_pos - pivot.xyz);
            expanded = pivot.xyz + leaf_qrot(q, expanded - pivot.xyz);
            curl_nrm = leaf_qrot(q, curl_nrm);
        }
    }
    curl_pos.x *= chir;
    expanded.x *= chir;
    curl_nrm.x *= chir;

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
            overhead = crown_sky_occlusion(own_sky_vis, mat.crown_shade.x);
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
    out.caster = world_pos;
    out.flush_seed = vec4f(seed_col, length(sheet.xyz), tint);
    out.leaf = vec4<f32>(seed_shape, crown_depth, overhead);
    out.coord = coord;
    out.outward_withered = vec4<f32>(outward_world, own_withered);
    out.mat_id = (mat_id & 0x7FFFFFFFu) | select(0u, 0x80000000u, has_volumetric);
    let phase = tree.crown_max_phase.w;
    let tree_warmth = (phase - 0.5) * min(0.32, mat.leaf_variation.w - mat.leaf_variation.z) * (1.0 - own_withered);
    out.fade_warmth = vec2<f32>(tree.pos_yaw.w, tree_warmth);
    let var_span = abs(mat.leaf_variation.y - mat.leaf_variation.x) + abs(mat.leaf_variation.w - mat.leaf_variation.z);
    let cohort = leaf_cohort_shift(item.limb_morph & 0xFFFFu, tree.wind_meta.y > 0.0, local_seat, var_span, mat.bark_height.w);
    out.color_meta = vec4<f32>(cohort, pivot.w, chir);
    // Of a shaft, and of a blade a coarser level draws, its marker.
    out.edge_meta = vec4<f32>(seed_edge, select(0.0, sheet.w, abs(sheet.w) >= 1024.0), mat.phenology.x);
    out.mesh_pos = vec4<f32>(expanded, lod_keep);
    out.lateral = leaf_lateral(sheet, coord.y);
    // INSPECT var cluster = 0u;
    // INSPECT if (is_cluster) { cluster = (clusters[raw_id].sky_vis >> 8u) & 0xFFu; }
    // INSPECT out.inspection = inspect_leaf(u32(tree.crown_min_valid.w) >> 2u, draw_slot.y, cluster, select(distance(rest, local_pos), 0.0, felled));
    return out;
}

/// Where a blade's outline cuts this pixel, and how much of it that leaves.
struct Cut {
    uv: vec2f,
    layer: i32,
    surface: vec4f,
    field: f32,
    alpha: f32,
}

fn leaf_cut(in: Varying, mat: ForestMaterialGpu) -> Cut {
    // How much the margin varies: not a shaft's, and not in clay.
    let ragged = select(mat.bark_height.z, 0.0, in.edge_meta.z >= 1024.0 || is_clay());
    let wcoord = leaf_sdf_warp_coord(in.coord, in.edge_meta.xy, ragged);
    let uv = vec2f(wcoord.x, 0.5 + 0.5 * wcoord.y);
    let layer = i32(mat.atlas_layers.y);
    let surface = textureSample(leaf_atlas_b, leaf_clamp, uv, layer);
    let field = leaf_edge_cut(wcoord, surface.z, in.edge_meta.xy, ragged, in.edge_meta.w);
    return Cut(uv, layer, surface, field, leaf_alpha(field, wcoord, false));
}

fn leaf_material(in: Varying) -> ForestMaterialGpu {
    return materials[min(in.mat_id & 0x7FFFFFFFu, arrayLength(&materials) - 1u)];
}

/// The same coverage as the lit stage, and no colour.
@fragment
fn depth_only(in: Varying) -> LeafPixel {
    let alpha = leaf_cut(in, leaf_material(in)).alpha;
    if (single_sample && !leaf_takes(alpha, leaf_of(in))) { discard; }
    return leaf_pixel(in, vec4f(0.0, 0.0, 0.0, alpha));
}

fn shade_forest_foliage(in: Varying, front_raw: bool) -> vec4<f32> {
    let toward = front_raw != (in.color_meta.w < 0.0);
    let geometric = normalize(select(-in.normal, in.normal, toward));
    let mark = in.edge_meta.z;
    let front = leaf_front(mark, toward);
    let pixel = fwidth(in.coord);
    let eye = normalize(u.eye.xyz - in.world);
    let dpdx_w = dpdx(in.world);
    let dpdy_w = dpdy(in.world);
    let dpdx_m = dpdx(in.mesh_pos.xyz);
    let dpdy_m = dpdy(in.mesh_pos.xyz);
    let dpdx_c = dpdx(in.coord);
    let dpdy_c = dpdy(in.coord);
    let d_lateral = vec2f(dpdx(in.lateral), dpdy(in.lateral));
    let has_volumetric = (in.mat_id & 0x80000000u) != 0u;
    let mat = leaf_material(in);
    let cut = leaf_cut(in, mat);
    let shape = textureSample(leaf_atlas_a, leaf_clamp, cut.uv, cut.layer);
    let surface = cut.surface;
    let alpha = cut.alpha;
    let width = max(pixel.x, pixel.y);
    let margin = leaf_margin_seen(leaf_margin(cut.field, mat.margin.w), mat.leaf_colour_detail.y, width);
    if (single_sample && !leaf_takes(alpha, leaf_of(in))) { discard; }
    // INSPECT if (u.ray_forward.w > 0.0) { return vec4f(in.inspection, alpha); }
    // Under 4x MSAA, a leaf that takes none of the pixel's samples: skip
    // screen-space occlusion, 14-tap PCSS shadows, IBL, and PBR shading.
    if (!single_sample && leaf_samples(alpha, leaf_of(in)) == 0u) { return vec4<f32>(0.0); }
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(geometric),alpha);
    }

    let sun = u.sun_direction.xyz;
    // A transmitting sheet receives sunlight on the sunward side, even
    // when the eye sees the other face. Bias into light, never into itself.
    let subpixel = leaf_filter(width, surface.w);
    let ss = leaf_occlusion(in.clip.xy, in.world, subpixel);
    let sun_dot = dot(geometric, sun);
    let receiver = select(-geometric, geometric, sun_dot >= 0.0) * max(abs(sun_dot), 0.35);
    let incident = u.sun.rgb * min(forest_sunlight(in.caster, receiver, in.clip.xy), ss.y);

    // The anchor inherits the parent's colour continuously during a split.
    let face = leaf_face(mat.leaf_front.rgb, mat.leaf_back.rgb, mat.leaf_dead, front, in.outward_withered.w);
    let nv_geom = saturate(abs(dot(geometric, eye)));
    let atlas_blur = leaf_pleat_blur(subpixel, nv_geom);
    let progress = max(in.flush_seed.w, 0.0);
    let young = max(-in.flush_seed.w, 0.0);
    let dry = smoothstep(0.42, 0.92, progress);
    var curl_slope = vec2f(0.0);
    if (in.coord.x > 0.0 && in.mesh_pos.w > 0.001) {
        curl_slope = leaf_surface_curl_slopes(
            in.coord,
            in.leaf.xy,
            mat.leaf_detail.x,
            mat.bark_height.z,
            in.flush_seed.z, young + smoothstep(0.62, 1.0, progress),
            dpdx_m,
            dpdy_m,
            dpdx_c,
            dpdy_c,
            d_lateral,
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
        select(-1.0, 1.0, toward),
        atlas_blur,
    );
    let fields = leaf_detail_fields(surface);
    let modulation = leaf_modulation(shape.z, fields, mat.leaf_colour_detail.x);
    let seed_col = in.flush_seed.xy;
    let seed_flush = leaf_flush_seed(seed_col, in.edge_meta.xy);
    let vitality = vec3<f32>(1.0) + vec3<f32>(1.55, 0.42, -0.85) * in.fade_warmth.y;
    let age = leaf_age(seed_col.x, mat.leaf_variation.zw);
    var pigment = leaf_pigment(front, face, shape.z, age, modulation - 1.0);
    pigment = leaf_flush(pigment, in.coord, seed_flush, 1.0 - in.leaf.z, mat.bark_height.w * (1.0 - in.outward_withered.w));
    pigment = leaf_season(pigment, mat.leaf_dead.rgb, 1.0 - in.leaf.z, mat.phenology.z, progress, young);
    // Light through the tissue meets the same pigments.
    let transmission = vec4f(leaf_season(mat.transmission.rgb, mat.leaf_dead.rgb, 1.0 - in.leaf.z, mat.phenology.z, progress, young), mat.transmission.w);
    let var_active = smoothstep(0.0, 0.02, abs(mat.leaf_variation.y - mat.leaf_variation.x) + abs(mat.leaf_variation.w - mat.leaf_variation.z));
    let living_crown = (1.0 - in.outward_withered.w) * var_active;
    if (living_crown > 0.01) {
        let cluster_wave = 0.5 + 0.5 * sin(dot(in.world, vec3<f32>(0.9, 0.6, -0.75)));
        let stress_roll = fract(seed_col.x * 13.7 + seed_col.y * 7.3 + 0.18 * cluster_wave);
        let stressed = smoothstep(0.945, 0.992, stress_roll) * living_crown;
        if (stressed > 0.001) {
            let bronze = pigment * vec3<f32>(1.26, 1.06, 0.58);
            pigment = mix(pigment, bronze, 0.52 * stressed);
        }
    }
    var tissue_rough = leaf_roughness(mat.leaf_detail.y, shape.z, fields.x, surface.w, subpixel);
    tissue_rough = mix(tissue_rough, 0.93, dry);
    let surf_var = leaf_surface_variation(tissue_rough, 1.0 - in.leaf.z, seed_flush, mat.bark_height.w * (1.0 - in.outward_withered.w));
    tissue_rough = surf_var.x;
    var coat = leaf_cuticle(front, mat.leaf_detail.z, tissue_rough, mat.canopy.w, 0.0, 0.0);
    if (leaf_felt_enabled && mat.leaf_detail.w > 0.0 && !front && in.coord.x > 0.0) {
        pigment = leaf_felt(pigment, mat.leaf_detail.w, nv_geom, fields.y, subpixel);
        coat = leaf_cuticle(false, mat.leaf_detail.z, tissue_rough, mat.canopy.w, mat.leaf_detail.w, fields.y * (1.0 - subpixel));
    }
    let varied = leaf_blade_color(
        pigment,
        seed_col,
        mat.leaf_variation.xy,
        mat.leaf_variation.zw,
        in.color_meta.z,
        in.color_meta.xy,
        mat.bark_height.w,
        in.outward_withered.w,
    );
    let colour = leaf_colour(varied * vitality, modulation, margin * mat.margin.rgb);

    let lit = canopy_normal(n, in.outward_withered.xyz, canopy_normal_weight(mat.canopy.x, subpixel));
    let shade = leaf_shade(1.0 - in.leaf.z, in.leaf.w, vec2f(mat.bark_extra.y, mat.leaf_front.w),
        select(0.0, mat.crown_shade.x, has_volumetric));
    let exposed = shade.exposed;
    let direct = incident * wrapped(dot(lit,sun), mat.canopy.y);
    let sky_mean = 0.5*(u.sky_zenith.rgb + u.sky_horizon.rgb) * shade.ambient;
    let sun_ground = u.sun.rgb * max(sun.y, 0.0);
    let bounce_tint = leaf_bounce(mat.leaf_front.rgb, mat.canopy.y, LEAF_TISSUE);
    let light = leaf_light(sky_mean, u.ground_colour.rgb, bounce_tint, shade.interior, exposed, sun_ground);
    let shaded = leaf_open_light(shade, light, ibl_diffuse(lit), u.sky_horizon.rgb, lit.y, mat.canopy.y, shape.w) * ss.x
        + leaf_neighbours(shade, sky_mean, bounce_tint, transmission.rgb) * mix(0.55, 1.0, ss.x);
    let behind = mix(light.above,light.below,0.5 + 0.5*lit.y);
    let transmittance = leaf_optical_transmittance(transmission, shape.w, in.coord.x, false, in.outward_withered.w) * (1.0 - 0.72 * dry) * surf_var.y;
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
    let environment = ibl_specular(mirror, rough) * (leaf_reflected_share(shade) * ss.x * env_atten);
    var underside = vec3f(0.0);
    if (!front && mirrors.back.w > 0.0) {
        underside = valley_env_radiance(mirror,mirrors.polish)*light.exposed;
    }
    let grazing_geom = 1.0 - nv_geom;
    let refl_filter = clamp(max(subpixel, 0.78 * rough * grazing_geom * grazing_geom), 0.0, 1.0);
    let diffuse = leaf_fill(sky_mean, 1.0, sun_ground, u.ground_colour.rgb, bounce_tint, exposed, colour, coat.x);
    var radiance = leaf_reflected(n,eye,sun,incident,direct,colour,shaded,through,
        environment,underside,mirrors,front,margin,rough,refl_filter) + diffuse;
    return vec4<f32>(tone(forest_haze(in.world, max(radiance, vec3<f32>(0.0)))), alpha);
}

fn leaf_of(in: Varying) -> u32 {
    return bitcast<u32>(in.edge_meta.x) ^ (bitcast<u32>(in.edge_meta.y) >> 3u);
}

fn leaf_pixel(in: Varying, colour: vec4f) -> LeafPixel {
    return LeafPixel(colour, select(leaf_samples(colour.a, leaf_of(in)), 1u, single_sample));
}

@fragment
fn fragment(in: Varying, @builtin(front_facing) front: bool) -> LeafPixel {
    return leaf_pixel(in, shade_forest_foliage(in, front));
}

@fragment
fn fragment_fade(in: Varying, @builtin(front_facing) front: bool) -> LeafPixel {
    let out = leaf_pixel(in, shade_forest_foliage(in, front));
    if (mid_fade_discard(in.clip, in.fade_warmth.x)) {
        discard;
    }
    return out;
}
