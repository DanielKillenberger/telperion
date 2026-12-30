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
    /// of a pixel it takes; worked out again at the pixel it could round apart.
    @location(4) @interpolate(flat) unit: vec4<u32>,
    @location(6) @interpolate(flat) section_light: f32,
};

/// The leaves' records, in the order of `packed`, as far as they are worked out.
@group(3) @binding(6) var<storage, read> records: array<LeafRecord>;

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
    let index = draw_slot.start + instance;
    let ready = index < draw_slot.ready;
    var leaf: LeafRecord;
    if (ready) {
        leaf = records[index];
    } else {
        leaf = leaf_record(packed[index]);
    }

    // 1. Continuous ElementBucket vertex geomorphing (`lod_morph in [0, 1]`):
    //    - Nested levels (`mt.pos.w == 0`): linear collapse onto coarse section vertices.
    //    - Disjoint levels (`draw_slot.apart != 0`, e.g. coarse envelope vs needle spray):
    //      one shrinks as the other grows (`handed_over`), with
    //      exact discrete triangle sets at both `lod_morph = 0` and `lod_morph = 1`.
    let lod_morph = record_morph(leaf.bits);
    var ribbon = draw_slot.section.w > 0.0 && draw_slot.level == 0u;
    var extent = 1.0;
    var mesh_pos = position;
    var mesh_nrm = normal;
    var mesh_uv = template_uv;
    if (draw_slot.level > 0u && (lod_morph > 0.0 || draw_slot.apart != 0u)) {
        let m_idx = min(draw_slot.level * draw_slot.vertices + vertex_idx, arrayLength(&morph_targets) - 1u);
        let mt = morph_targets[m_idx];
        if (mt.pos.w > 0.5) {
            let s = handed_over(lod_morph).y;
            ribbon = draw_slot.section.w > 0.0;
            extent = s;
            mesh_pos = mix(mt.pos.xyz, position, s);
        } else if (mt.pos.w < -0.5) {
            let s = handed_over(lod_morph).x;
            mesh_pos = mix(mt.pos.xyz, position, s);
        } else if (lod_morph > 0.0) {
            mesh_pos = mix(position, mt.pos.xyz, lod_morph);
            let blended_nrm = mix(normal, mt.nrm.xyz, lod_morph);
            let n_len = length(blended_nrm);
            mesh_nrm = select(normal, blended_nrm / n_len, n_len > 1e-6);
            mesh_uv += vec2f(4.0 * mt.pos.w, mt.nrm.w) * lod_morph;
        }
    }

    // 2. The leaf's own shape.
    let mat = forest_material(leaf.material);
    let tint = unpack2x16snorm(leaf.tint_warmth).x;
    let fold = max(-tint, 0.0) + smoothstep(0.62, 1.0, tint);
    let coord = sheet_coord(mesh_uv, sheet, mat.bark_height.z);
    let split = record_split(leaf.bits, index);
    let seed_shape = forest_seed(leaf, split, sheet, pivot, 0u);
    var expanded = mesh_pos;
    var curl_pos = mesh_pos;
    var curl_nrm = mesh_nrm;
    let chir = record_chirality(leaf.bits);
    let lod_keep = 1.0 - lod_morph;
    if (!ribbon && !is_clay() && coord.x > 0.0 && lod_keep > 0.001) {
        let delta = leaf_offset(sheet, curl_nrm, coord.x, seed_shape, mat.bark_height.z) * lod_keep;
        expanded += delta;
        curl_pos = expanded;
        let curl = leaf_surface_curl(coord, seed_shape, mat.leaf_detail.x, mat.bark_height.z, length(sheet.xyz), fold,
            vec2f(leaf_half_width(sheet, coord.y), 0.0));
        curl_pos += sheet_face(face, curl_nrm) * (curl.x * lod_keep);
        if (sheet.w < 1024.0) {
            var q = leaf_blade_pose(
                sheet,
                forest_seed(leaf, split, sheet, pivot, 1u),
                forest_seed(leaf, split, sheet, pivot, 2u),
                unpack2x16unorm(leaf.sky_lit).x,
                mat.leaf_detail.x,
                mat.bark_height.z,
                mat.leaf_pose.x,
                mat.leaf_pose.y,
                from_octahedral(leaf.up),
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
    let stretch = record_stretch(leaf);
    curl_pos *= stretch * leaf.scale;
    curl_nrm = normalize(curl_nrm / stretch);

    // 3. Where it is.
    let turn = record_turn(leaf);
    let origin = vec3f(leaf.x, leaf.y, leaf.z);
    var gain = 1.0;
    if (ribbon) {
        let section = draw_slot.section;
        let axis = vec3f(0.0, 1.0, 0.0);
        let eye = qrot(vec4f(-turn.xyz, turn.w), normalize(u.eye.xyz - origin));
        let projected = length(eye.xz);
        let side = select(vec3f(1.0,0.0,0.0), cross(axis, eye) / max(1e-6, projected), projected > 1e-6);
        let up = cross(eye, side);
        // Support of the three measured spans at 0 and ±60 degrees.
        let span = abs(side.xz) * stretch.xz;
        let radius = max(section.x * span.x, section.y * dot(span, vec2f(0.5, 0.8660254)));
        // Restore the small end area the taper loses. End-on, keep
        // the area of the circular cap at the mean tapered radius.
        let extra = max(0.42 * radius * abs(eye.y), 1.44513 * radius - projected * section.z);
        let taper = 1.0 - 0.16 * template_uv.x;
        let face_sign = select(-1.0, 1.0, (leaf.seed & 1u) != 0u);
        let lateral = template_uv.y * chir * face_sign;
        let blend = smoothstep(0.35, 0.75, section.w);
        let plane = axis * position.y + side * (lateral * radius * taper)
            + up * ((template_uv.x - 0.5) * extra);
        let outward = normalize(cross(side, axis * section.z + up * extra) + eye * 1e-6);
        let curved = face_sign * normalize(0.54 * outward + 0.84 * lateral * side);
        // Align the fixed and rotating edges before interpolating.
        let sign = select(-1.0, 1.0, side.x >= 0.0) * face_sign;
        let fixed = vec3f(sign * curl_pos.x, curl_pos.yz);
        let tip = plane - axis * position.y;
        let blade = axis * mesh_pos.y + extent * tip;
        curl_pos = mix(fixed, blade * leaf.scale, blend);
        curl_nrm = normalize(mix(curl_nrm, curved, blend));
        // Mean light of the crossed shape over the observed viewing angles.
        gain += 0.05 * blend;
    }
    let world_pos = origin + qrot(turn, curl_pos);
    let world_nrm = qrot(turn, curl_nrm);

    var out: Varying;
    out.clip = u.view_projection * vec4<f32>(world_pos, 1.0);
    out.normal = world_nrm;
    out.section_light = gain;
    out.mesh_pos = expanded;
    out.coord = coord;
    out.lateral = leaf_lateral(sheet, coord.y);
    let seed_edge = bitcast<vec2<u32>>(forest_seed(leaf, split, sheet, pivot, 4u));
    out.unit = vec4<u32>(index, vertex_idx | select(NO_RECORD, 0u, ready), seed_edge);
    // INSPECT let item = packed[index];
    // INSPECT let tree = trees[min(item.tree_id & 0x7fffffffu, arrayLength(&trees) - 1u)];
    // INSPECT let still = forest_leaf(item, tree, item.tree_id & 0x7fffffffu);
    // INSPECT let rest = tree.pos_yaw.xyz + forest_rotate_y(still.seat + qrot(still.turn, curl_pos), tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y);
    // INSPECT var cluster = 0u;
    // INSPECT if ((item.node_id & 0x80000000u) != 0u) { cluster = (clusters[item.node_id & 0x7FFFFFFFu].sky_vis >> 9u) & 3u; }
    // INSPECT out.inspection = inspect_leaf((u32(tree.crown_min_valid.w) >> 2u) & 3u, draw_slot.level, cluster, select(distance(rest, world_pos), 0.0, fell_cut(tree.fell)));
    return out;
}

/// A blade's outline at a pixel.
struct Outline {
    coord: vec2f,
    surface: vec4f,
    field: f32,
    alpha: f32,
};

fn outline(in: Varying, blade: Blade, mat: ForestMaterialGpu) -> Outline {
    // How much the margin varies: not a shaft's, and not in clay.
    let ragged = select(mat.bark_height.z, 0.0, blade.mark >= 1024.0 || is_clay());
    let coord = leaf_sdf_warp_coord(in.coord, blade.seed_edge, ragged);
    let uv = vec2f(coord.x, 0.5 + 0.5 * coord.y);
    let surface = textureSample(leaf_atlas_b, leaf_clamp, uv, i32(mat.atlas_layers.y));
    let field = leaf_edge_cut(coord, surface.z, blade.seed_edge, ragged, mat.phenology.x);
    return Outline(coord, surface, field, leaf_alpha(field, coord, false));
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
    let edge = outline(in, blade, mat);
    let surface = edge.surface;
    let alpha = edge.alpha;
    let uv = vec2f(edge.coord.x, 0.5 + 0.5 * edge.coord.y);
    let shape = textureSampleBias(leaf_atlas_a, leaf_clamp, uv, i32(mat.atlas_layers.y), select(0.0, -0.35, u.sky.w < 0.0));
    let width = max(pixel.x, pixel.y);
    let margin = leaf_margin_seen(leaf_margin(edge.field, mat.margin.w), mat.leaf_colour_detail.y, width);
    if (single_sample && !covered_leaf(in.clip.xy, alpha, blade.key)) { discard; }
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
    let visible_sun = u.sun.rgb * min(forest_sunlight(world, receiver, in.clip.xy), ss.y);
    let incident = visible_sun * tree_within(unit.lit, eye, sun);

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
    let near = abs(u.ground_colour.w) * (1.0 - smoothstep(15.0, 23.0, distance(world, u.eye.xyz)));
    let pocket = smoothstep(0.08, 0.82, unit.crown_depth);
    let access = leaf_access(shade, unit.overhead, bounce_tint, mat.crown_shade.x, unit.volumetric);
    let open_ibl = leaf_diffuse(ibl_diffuse(lit), ground_radiance(), lit.y, access);
    let shaded = leaf_open_light(shade, light, open_ibl,
        u.sky_horizon.rgb * access, lit.y, mat.canopy.y, shape.w) * ss.x
        + leaf_neighbours(shade, sky_mean, bounce_tint, transmission.rgb) * mix(0.55, 1.0, ss.x);
    let behind = mix(light.above,light.below,0.5 + 0.5*lit.y);
    let transmittance = leaf_optical_transmittance(transmission, shape.w, in.coord.x, false, unit.withered) * (1.0 - 0.72 * dry) * surf_var.y;
    // Where the eye sees the sun through a sheet, take the shadow map's
    // visibility once. The crown average otherwise darkens even a lit vein.
    let beam = near * smoothstep(0.76, 0.98, -dot(eye,sun));
    let through = leaf_scatter(n, eye, sun, mix(incident, visible_sun, beam),
        behind * (1.0 - near), transmittance, mat.canopy.z);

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
        environment,underside,mirrors,front,margin,rough,refl_filter) + diffuse
        + colour * bank_fill(world, n, ss.x) * (0.42 - 0.21 * pocket);
    return vec4<f32>(tone(forest_haze(world, max(in.section_light * radiance, vec3<f32>(0.0)))), alpha);
}

fn leaf_pixel(blade: Blade, colour: vec4f) -> LeafPixel {
    return LeafPixel(colour, select(leaf_samples(colour.a, blade.key), 1u, single_sample));
}

/// Only where the leaf is. Every leaf goes through this before any is shaded:
/// cutting its own samples out keeps the card from passing over a leaf behind
/// another, and shading is the dear part.
@fragment
fn fragment_depth(in: Varying) -> @builtin(sample_mask) u32 {
    let blade = blade_of(in.unit);
    let alpha = outline(in, blade, forest_material(blade.mat_id)).alpha;
    if (single_sample && !covered_leaf(in.clip.xy, alpha, blade.key)) { discard; }
    return select(leaf_samples(alpha, blade.key), 1u, single_sample);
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
