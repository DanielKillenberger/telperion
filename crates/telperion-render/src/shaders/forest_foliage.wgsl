// Batched Mid/Far forest foliage pass: reads packed (placement_id, tree_id)
// pairs against shared FoliageArena placements and deduplicated element geometry,
// applying area-preserving enlargement, 1-cantilever trunk sway, canopy shading,
// transmission, leaf variation, shadow map, and aerial perspective.

override single_sample: bool = false;

/// What a vertex hands the fragments of its triangle: what varies over a leaf,
/// and the leaf's name. Tens of millions of corners a frame make what each
/// carries most of what the leaves cost, so a fragment looks the rest up
/// (`unit_of`) and finds where it stands from the camera (`seen_at`).
struct Varying {
    // INSPECT @location(5) inspection: vec3f,
    @builtin(position) @invariant clip: vec4<f32>,
    // Read inside the leaf: at the centre of a pixel a thin leaf only touches,
    // it would point past its edge.
    @location(0) @interpolate(perspective, centroid) normal: vec3<f32>,
    // Undisplaced unscaled element-mesh position (metres).
    @location(1) mesh_pos: vec3<f32>,
    @location(2) coord: vec2<f32>,
    /// Offset from the midrib, `leaf_lateral`.
    @location(3) lateral: f32,
    /// The blade: its leaf's place in `packed`, one vertex of its own in
    /// `sheets`, and the bits of its edge's seed. The seed says which samples
    /// of a pixel it takes, so it is worked out here once for both passes.
    @location(4) @interpolate(flat) unit: vec4<u32>,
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

    // 2. The leaf or cluster, part-way from its parent while a group splits.
    let leaf = forest_leaf(item, tree, tree_id);

    let sin_y = tree.sin_cos_mat_h.x;
    let cos_y = tree.sin_cos_mat_h.y;
    let mat = forest_material(mat_id);

    let tint = forest_leaf_tint(leaf, mat);
    let fold = max(-tint, 0.0) + smoothstep(0.62, 1.0, tint);
    let coord = sheet_coord(mesh_uv, sheet, mat.bark_height.z);
    let seed_shape = forest_seed(leaf, sheet, pivot, 0u);
    var expanded = mesh_pos;
    var curl_pos = mesh_pos;
    var curl_nrm = mesh_nrm;
    let chir = forest_chirality(leaf, tree_id, mat);
    let lod_keep = 1.0 - lod_morph;
    if (!is_clay() && coord.x > 0.0 && lod_keep > 0.001) {
        let delta = leaf_offset(sheet, curl_nrm, coord.x, seed_shape, mat.bark_height.z) * lod_keep;
        expanded += delta;
        curl_pos = expanded;
        let curl = leaf_surface_curl(coord, seed_shape, mat.leaf_detail.x, mat.bark_height.z, length(sheet.xyz), fold,
            vec2f(leaf_half_width(sheet, coord.y), 0.0));
        curl_pos += sheet_face(face, curl_nrm) * (curl.x * lod_keep);
        if (sheet.w < 1024.0) {
            let spray_up = vec3f(leaf.rot[0].y, leaf.rot[1].y, leaf.rot[2].y);
            var q = leaf_blade_pose(
                sheet,
                forest_seed(leaf, sheet, pivot, 1u),
                forest_seed(leaf, sheet, pivot, 2u),
                leaf.sky,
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

    var local_pos = leaf.seat + leaf.rot * (curl_pos * leaf.scale);
    var local_nrm = leaf.rot * curl_nrm;

    // INSPECT let rest = local_pos;
    // Every leaf of a felled tree turns with it and sways no more.
    let felled = fell_cut(tree.fell);
    if (felled) {
        local_pos = fell_point(local_pos, tree.fell);
        local_nrm = fell_direction(local_nrm, tree.fell);
    } else if (wind_domain.z > 0.0 || tree.wind_meta.y > 0.0 || u.wind.z > 0.0) {
        let xform = forest_wind(leaf.seat, vec4f(tree.pos_yaw.xz, tree.sin_cos_mat_h.xy),
            tree.sin_cos_mat_h.w, tree.wind_sway.xyw, tree.wind_meta.xyz,
            item.limb_morph & 0xFFFFu, select(BASE_OWNER, DETAIL_OWNER, detail), true);
        var q_hinge = leaf_hinge_quat(leaf.seat, leaf.seed, u.wind.w, xform.gust, 0.35);
        if (leaf.anchored) {
            let q_hp = leaf_hinge_quat(leaf.seat, leaf.parent_seed, u.wind.w, xform.gust, 0.35);
            let q_ha = select(q_hinge, -q_hinge, dot(q_hp, q_hinge) < 0.0);
            let q_hm = mix(q_hp, q_ha, leaf.split);
            let q_hl = length(q_hm);
            q_hinge = select(q_hinge, q_hm / q_hl, q_hl > 1e-6);
        }
        let h_pos = qrot(q_hinge, curl_pos * leaf.scale);
        let h_nrm = qrot(q_hinge, curl_nrm);
        local_pos = leaf.seat + leaf.rot * h_pos;
        local_nrm = leaf.rot * h_nrm;
        local_pos = xform.pos + qrot(xform.rot, local_pos - leaf.seat);
        local_nrm = qrot(xform.rot, local_nrm);
    }

    let world_pos = forest_rotate_y(local_pos, sin_y, cos_y) + tree.pos_yaw.xyz;
    let world_nrm = forest_rotate_y(local_nrm, sin_y, cos_y);

    var out: Varying;
    out.clip = u.view_projection * vec4<f32>(world_pos, 1.0);
    out.normal = world_nrm;
    out.mesh_pos = expanded;
    out.coord = coord;
    out.lateral = leaf_lateral(sheet, coord.y);
    let seed_edge = bitcast<vec2<u32>>(forest_seed(leaf, sheet, pivot, 4u));
    out.unit = vec4<u32>(draw_slot.x + instance, vertex_idx, seed_edge);
    // INSPECT var cluster = 0u;
    // INSPECT if ((item.node_id & 0x80000000u) != 0u) { cluster = (clusters[item.node_id & 0x7FFFFFFFu].sky_vis >> 8u) & 0xFFu; }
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

fn leaf_cut(coord: vec2f, blade: Blade, mat: ForestMaterialGpu) -> Cut {
    // How much the margin varies: not a shaft's, and not in clay.
    let ragged = select(mat.bark_height.z, 0.0, blade.mark >= 1024.0 || is_clay());
    let wcoord = leaf_sdf_warp_coord(coord, blade.seed_edge, ragged);
    let uv = vec2f(wcoord.x, 0.5 + 0.5 * wcoord.y);
    let layer = i32(mat.atlas_layers.y);
    let surface = textureSample(leaf_atlas_b, leaf_clamp, uv, layer);
    let field = leaf_edge_cut(wcoord, surface.z, blade.seed_edge, ragged, mat.phenology.x);
    return Cut(uv, layer, surface, field, leaf_alpha(field, wcoord, false));
}

/// The same coverage as the lit stage, and no colour.
@fragment
fn depth_only(in: Varying) -> LeafPixel {
    let blade = blade_of(in.unit);
    let alpha = leaf_cut(in.coord, blade, forest_material(blade.mat_id)).alpha;
    if (single_sample && !leaf_takes(alpha, blade.key)) { discard; }
    return leaf_pixel(blade, vec4f(0.0, 0.0, 0.0, alpha));
}

fn shade_forest_foliage(in: Varying, blade: Blade, front_raw: bool) -> vec4<f32> {
    let world = seen_at(in.clip);
    let pixel = fwidth(in.coord);
    let eye = normalize(u.eye.xyz - world);
    let dpdx_w = dpdx(world);
    let dpdy_w = dpdy(world);
    let dpdx_m = dpdx(in.mesh_pos);
    let dpdy_m = dpdy(in.mesh_pos);
    let dpdx_c = dpdx(in.coord);
    let dpdy_c = dpdy(in.coord);
    let d_lateral = vec2f(dpdx(in.lateral), dpdy(in.lateral));
    let mat = forest_material(blade.mat_id);
    let cut = leaf_cut(in.coord, blade, mat);
    let shape = textureSample(leaf_atlas_a, leaf_clamp, cut.uv, cut.layer);
    let surface = cut.surface;
    let alpha = cut.alpha;
    let width = max(pixel.x, pixel.y);
    let margin = leaf_margin_seen(leaf_margin(cut.field, mat.margin.w), mat.leaf_colour_detail.y, width);
    if (single_sample && !leaf_takes(alpha, blade.key)) { discard; }
    // INSPECT if (u.ray_forward.w > 0.0) { return vec4f(in.inspection, alpha); }
    // Under 4x MSAA, a leaf that takes none of the pixel's samples: skip
    // screen-space occlusion, 14-tap PCSS shadows, IBL, and PBR shading.
    if (!single_sample && leaf_samples(alpha, blade.key) == 0u) { return vec4<f32>(0.0); }
    let unit = unit_of(in.unit);
    let toward = front_raw != (unit.chirality < 0.0);
    let geometric = normalize(select(-in.normal, in.normal, toward));
    let front = leaf_front(blade.mark, toward);
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(geometric),alpha);
    }

    let sun = u.sun_direction.xyz;
    // A transmitting sheet receives sunlight on the sunward side, even
    // when the eye sees the other face. Bias into light, never into itself.
    let subpixel = leaf_filter(width, surface.w);
    let ss = leaf_occlusion(in.clip.xy, world, subpixel);
    let sun_dot = dot(geometric, sun);
    let receiver = select(-geometric, geometric, sun_dot >= 0.0) * max(abs(sun_dot), 0.35);
    let incident = u.sun.rgb * min(forest_sunlight(world, receiver, in.clip.xy), ss.y);

    // The anchor inherits the parent's colour continuously during a split.
    let face = leaf_face(mat.leaf_front.rgb, mat.leaf_back.rgb, mat.leaf_dead, front, unit.withered);
    let nv_geom = saturate(abs(dot(geometric, eye)));
    let atlas_blur = leaf_pleat_blur(subpixel, nv_geom);
    let progress = max(unit.tint, 0.0);
    let young = max(-unit.tint, 0.0);
    let dry = smoothstep(0.42, 0.92, progress);
    var curl_slope = vec2f(0.0);
    if (in.coord.x > 0.0 && unit.keep > 0.001) {
        curl_slope = leaf_surface_curl_slopes(
            in.coord,
            unit.seed_shape,
            mat.leaf_detail.x,
            mat.bark_height.z,
            unit.span, young + smoothstep(0.62, 1.0, progress),
            dpdx_m,
            dpdy_m,
            dpdx_c,
            dpdy_c,
            d_lateral,
        ) * ((1.0 - 0.5 * subpixel) * unit.keep);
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
    let seed_col = unit.seed_col;
    let seed_flush = leaf_flush_seed(seed_col, blade.seed_edge);
    let vitality = vec3<f32>(1.0) + vec3<f32>(1.55, 0.42, -0.85) * unit.warmth;
    let age = leaf_age(seed_col.x, mat.leaf_variation.zw);
    var pigment = leaf_pigment(front, face, shape.z, age, modulation - 1.0);
    pigment = leaf_flush(pigment, in.coord, seed_flush, 1.0 - unit.crown_depth, mat.bark_height.w * (1.0 - unit.withered));
    pigment = leaf_season(pigment, mat.leaf_dead.rgb, 1.0 - unit.crown_depth, mat.phenology.z, progress, young);
    // Light through the tissue meets the same pigments.
    let transmission = vec4f(leaf_season(mat.transmission.rgb, mat.leaf_dead.rgb, 1.0 - unit.crown_depth, mat.phenology.z, progress, young), mat.transmission.w);
    let var_active = smoothstep(0.0, 0.02, abs(mat.leaf_variation.y - mat.leaf_variation.x) + abs(mat.leaf_variation.w - mat.leaf_variation.z));
    let living_crown = (1.0 - unit.withered) * var_active;
    if (living_crown > 0.01) {
        let cluster_wave = 0.5 + 0.5 * sin(dot(world, vec3<f32>(0.9, 0.6, -0.75)));
        let stress_roll = fract(seed_col.x * 13.7 + seed_col.y * 7.3 + 0.18 * cluster_wave);
        let stressed = smoothstep(0.945, 0.992, stress_roll) * living_crown;
        if (stressed > 0.001) {
            let bronze = pigment * vec3<f32>(1.26, 1.06, 0.58);
            pigment = mix(pigment, bronze, 0.52 * stressed);
        }
    }
    var tissue_rough = leaf_roughness(mat.leaf_detail.y, shape.z, fields.x, surface.w, subpixel);
    tissue_rough = mix(tissue_rough, 0.93, dry);
    let surf_var = leaf_surface_variation(tissue_rough, 1.0 - unit.crown_depth, seed_flush, mat.bark_height.w * (1.0 - unit.withered));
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
        unit.along,
        unit.cohort,
        mat.bark_height.w,
        unit.withered,
    );
    let colour = leaf_colour(varied * vitality, modulation, margin * mat.margin.rgb);

    let lit = canopy_normal(n, unit.outward, canopy_normal_weight(mat.canopy.x, subpixel));
    let shade = leaf_shade(1.0 - unit.crown_depth, unit.overhead, vec2f(mat.bark_extra.y, mat.leaf_front.w),
        select(0.0, mat.crown_shade.x, unit.volumetric));
    let exposed = shade.exposed;
    let direct = incident * wrapped(dot(lit,sun), mat.canopy.y);
    let sky_mean = 0.5*(u.sky_zenith.rgb + u.sky_horizon.rgb) * shade.ambient;
    let sun_ground = u.sun.rgb * max(sun.y, 0.0);
    let bounce_tint = leaf_bounce(mat.leaf_front.rgb, mat.canopy.y, LEAF_TISSUE);
    let light = leaf_light(sky_mean, u.ground_colour.rgb, bounce_tint, shade.interior, exposed, sun_ground);
    let shaded = leaf_open_light(shade, light, ibl_diffuse(lit), u.sky_horizon.rgb, lit.y, mat.canopy.y, shape.w) * ss.x
        + leaf_neighbours(shade, sky_mean, bounce_tint, transmission.rgb) * mix(0.55, 1.0, ss.x);
    let behind = mix(light.above,light.below,0.5 + 0.5*lit.y);
    let transmittance = leaf_optical_transmittance(transmission, shape.w, in.coord.x, false, unit.withered) * (1.0 - 0.72 * dry) * surf_var.y;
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
    return vec4<f32>(tone(forest_haze(world, max(radiance, vec3<f32>(0.0)))), alpha);
}

fn leaf_pixel(blade: Blade, colour: vec4f) -> LeafPixel {
    return LeafPixel(colour, select(leaf_samples(colour.a, blade.key), 1u, single_sample));
}

@fragment
fn fragment(in: Varying, @builtin(front_facing) front: bool) -> LeafPixel {
    let blade = blade_of(in.unit);
    return leaf_pixel(blade, shade_forest_foliage(in, blade, front));
}

@fragment
fn fragment_fade(in: Varying, @builtin(front_facing) front: bool) -> LeafPixel {
    let blade = blade_of(in.unit);
    let out = leaf_pixel(blade, shade_forest_foliage(in, blade, front));
    let tree = trees[min(packed[in.unit.x].tree_id & 0x7fffffffu, arrayLength(&trees) - 1u)];
    if (mid_fade_discard(in.clip, tree.pos_yaw.w)) {
        discard;
    }
    return out;
}
