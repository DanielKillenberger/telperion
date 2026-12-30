// Batched wood reads conventional vertices or reconstructs strip corners
// from their two ends. Apply single-cantilever quadratic trunk
// sway and rigid yaw/translation, and shades filtered bark with sun, sky
// hemisphere, shadow map, and aerial perspective.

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
    bark_tissue: vec4f, // long fibres, reserved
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
    // INSPECT @location(11) inspection: vec3f,
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) world: vec3<f32>,
    @location(7) maturity: f32,
    @location(12) strip: vec2f,
    @location(6) parent: vec4f,
    @location(2) surface: vec3<f32>,
    @location(3) radius_depth_height: vec4<f32>,
    @location(4) @interpolate(flat) mat_id: u32,
    @location(5) @interpolate(flat) fade: f32,
    // The rest position in the tree's frame and its carving's slot, if any.
    @location(8) rest: vec4f,
    @location(9) @interpolate(flat) carve: u32,
    // The valley depth or signed ribbon excess, how far the bark's relief has moved the mesh
    // in metres, how much of it the mesh leaves to the ray, and papery
    // bark's gate on it.
    @location(10) relief: vec4f,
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

fn forest_haze(world: vec3<f32>, radiance: vec3<f32>) -> vec3<f32> {
    return aerial_haze(world, radiance);
}

fn tree_material(tree: ForestTreeGpu) -> ForestMaterialGpu {
    return materials[min(u32(tree.sin_cos_mat_h.z + 0.5), arrayLength(&materials) - 1u)];
}

// How far the mesh stands off the smooth wood at `world`, in metres.
fn mesh_lift(world: vec3f, position: vec3f, hold: f32, charts: BarkCharts, tree: ForestTreeGpu) -> f32 {
    if (is_clay() || hold >= 1.0 || max(tree.bark_relief_a.x, tree.bark_relief_a.y) <= 0.14 || charts.child.z <= 0.0) { return 0.0; }
    let mat = tree_material(tree);
    let spacing = bark_mesh_spacing(bark_pixel(world));
    var lift = chart_lift(charts.child, position.y, spacing, 0.0, mat, tree);
    if (charts.share > 0.0) {
        let bearer = chart_lift(charts.parent, position.y, spacing, charts.share, mat, tree);
        lift = bark_skirt_lift(lift, bearer, charts.share);
    }
    return lift * (1.0 - hold);
}

// How far this bark is a stack of layers (`layers.wgsl`).
fn forest_layered(furrow: f32, mat: ForestMaterialGpu) -> f32 {
    var share = 0.0;
    share = bark_layer_share(furrow, mat.shedding[1].w, mat.shedding[0].w); // LAYER
    return share;
}

fn chart_lift(chart: vec3f, height: f32, spacing: f32, skirt: f32, mat: ForestMaterialGpu, tree: ForestTreeGpu) -> f32 {
    let ridge = mat.bark_profile.x;
    let age = bark_age_eval(chart.z, max(height, 0.0), mat.bark_mature.w, mat.bark_detail.x,
        mat.bark_height.x, mat.bark_height.y);
    let furrow = mix(mat.bark_detail.w, mat.bark_profile.z, age);
    bark_shuts = forest_layered(furrow * tree.bark_relief_b.z, mat); // LAYER
    let taken = bark_mesh_share(chart.z, ridge, furrow * tree.bark_relief_b.z)
        * bark_relief_metres(bark_tearing(chart.z, mat.bark_tissue.x), ridge, furrow, mat.bark_extra.w);
    let flow = bark_relief(chart.z, ridge) * bark_flow(ridge, mat.bark_tissue.x);
    return bark_mesh_lift(chart, ridge, mat.shedding[3].y, taken, flow, i32(mat.atlas_layers.x), spacing, skirt);
}

@vertex
fn vertex(
    // INSPECT @builtin(vertex_index) vertex_id: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) raw_coord: vec2<f32>,
    @location(3) raw_radius: f32,
    @location(4) limb: u32,
    @location(5) local_limb: u32,
) -> Varying {
    return shade_corner(WoodCorner(position, normal, raw_coord, raw_radius, limb, local_limb),
        // INSPECT vertex_id,
    );
}

@vertex
fn curve_vertex(@builtin(vertex_index) id: u32, @builtin(instance_index) instance: u32) -> Varying {
    return shade_corner(read_corner(id, instance),
        // INSPECT id,
    );
}

fn shade_corner(v: WoodCorner,
    // INSPECT vertex_id: u32,
) -> Varying {
    let position = v.position;
    let normal = v.normal;
    let raw_coord = v.chart;
    let raw_radius = v.radius;
    let local_limb = v.limb;
    let tree_id = v.tree;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    let charts = bark_placed(bark_charts(raw_coord, raw_radius, tree_material(tree).bark_shoot.w), bark_place(tree.wind_sway.z));
    let coord = charts.child.xy;
    let radius = charts.child.z;
    var local_pos = position;
    var local_nrm = normal;
    let limb_id = local_limb & 0xFFFFu;
    let wood_sky = f32((local_limb >> 16u) & 0xFFu) * (1.0 / 255.0);
    // A felled tree's wood above its cut turns on the hinge and sways no more.
    let felled = fell_turns(position.y, local_limb, tree.fell);
    if (felled) {
        local_pos = fell_point(position, tree.fell);
        local_nrm = fell_direction(normal, tree.fell);
    } else if (wind_domain.z > 0.0 || tree.wind_meta.y > 0.0 || u.wind.z > 0.0) {
        let xform = forest_wind(position, vec4f(tree.pos_yaw.xz, tree.sin_cos_mat_h.xy),
            tree.sin_cos_mat_h.w, tree.wind_sway.xyw, tree.wind_meta.xyz,
            limb_id, select(CURVE_OWNER, BASE_OWNER, all(u.wind_frame.zw == vec2f(0.0))), false);
        local_pos = xform.pos;
        local_nrm = qrot(xform.rot, normal);
    }
    let sin_y = tree.sin_cos_mat_h.x;
    let cos_y = tree.sin_cos_mat_h.y;
    var world_pos = forest_rotate_y(local_pos, sin_y, cos_y) + tree.pos_yaw.xyz;
    var world_nrm = forest_rotate_y(local_nrm, sin_y, cos_y);
    world_nrm = normalize(world_nrm);
    let mat_id = u32(tree.sin_cos_mat_h.z + 0.5);
    let lift = mesh_lift(world_pos, position, unpack_low(normal.y), charts, tree);
    let ridge = materials[min(mat_id, arrayLength(&materials) - 1u)].bark_profile.x;
    let held = 1.0 - (1.0 - unpack_low(normal.y)) * bark_mesh_follow(bark_mesh_spacing(bark_pixel(world_pos)), ridge);
    world_pos += world_nrm * lift;

    var out: Varying;
    let slot = carving_slot(tree_id);
    var offset = 0.0;
    if (slot != CARVING_NONE && !is_clay()) {
        offset = carved_offset(slot, position, radius);
        world_pos += world_nrm * offset;
    }
    out.clip = u.view_projection * vec4<f32>(world_pos, 1.0);
    let lane = section_lane(normal.yz);
    // The larger radius of old bark on dead wood cannot resolve a shoot.
    out.strip = vec2f(section_across(lane), abs(wood_radius(raw_radius)));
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
    out.rest = vec4f(position, offset);
    out.carve = slot;
    out.relief = vec4f(section_relief(normal.z, lift, held, lane), tree.bark_relief_b.z);
    // INSPECT out.inspection = inspect_wood(u32(tree.crown_min_valid.w) >> 2u, vertex_id, coord.x, select(distance(local_pos, position), 0.0, felled));
    return out;
}

struct DepthVarying {
    @location(1) share: f32,
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) @interpolate(flat) fade: f32,
};

@vertex
fn depth_vertex(@builtin(vertex_index) id: u32, @builtin(instance_index) instance: u32) -> DepthVarying {
    let v = read_corner(id, instance);
    let position = v.position;
    let normal = v.normal;
    let raw_coord = v.chart;
    let raw_radius = v.radius;
    let local_limb = v.limb;
    let tree_id = v.tree;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    let charts = bark_placed(bark_charts(raw_coord, raw_radius, tree_material(tree).bark_shoot.w), bark_place(tree.wind_sway.z));
    let radius = charts.child.z;
    var local_pos = position;
    var local_nrm = normal;
    let limb_id = local_limb & 0xFFFFu;
    let felled = fell_turns(position.y, local_limb, tree.fell);
    if (felled) {
        local_pos = fell_point(position, tree.fell);
        local_nrm = fell_direction(normal, tree.fell);
    } else if (wind_domain.z > 0.0 || tree.wind_meta.y > 0.0 || u.wind.z > 0.0) {
        let xform = forest_wind(position, vec4f(tree.pos_yaw.xz, tree.sin_cos_mat_h.xy),
            tree.sin_cos_mat_h.w, tree.wind_sway.xyw, tree.wind_meta.xyz,
            limb_id, select(CURVE_OWNER, BASE_OWNER, all(u.wind_frame.zw == vec2f(0.0))), false);
        local_pos = xform.pos;
        local_nrm = qrot(xform.rot, normal);
    }
    let sin_y = tree.sin_cos_mat_h.x;
    let cos_y = tree.sin_cos_mat_h.y;
    var world_pos = forest_rotate_y(local_pos, sin_y, cos_y) + tree.pos_yaw.xyz;
    let world_nrm = normalize(forest_rotate_y(local_nrm, sin_y, cos_y));
    world_pos += world_nrm * mesh_lift(world_pos, position, unpack_low(normal.y), charts, tree);
    let slot = carving_slot(tree_id);
    if (slot != CARVING_NONE && !is_clay()) {
        world_pos += world_nrm * carved_offset(slot, position, radius);
    }
    let share = section_relief(normal.z, 0.0, 0.0, section_lane(normal.yz)).x;
    return DepthVarying(share, u.view_projection * vec4<f32>(world_pos, 1.0), tree.pos_yaw.w);
}

@fragment
fn depth_sample(in: DepthVarying) {
    if (uncovered_strip(in.clip.xy, in.share)) { discard; }
}

@fragment
fn depth_fade_only(in: DepthVarying) {
    if (uncovered_strip(in.clip.xy, in.share)) { discard; }
    if (mid_fade_discard(in.clip, in.fade)) {
        discard;
    }
}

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
    let base_bark = mix(old, mat.bark_shoot.rgb, bark_youth(radius, mat.bark_shoot.w));

    return Pigment(base_bark, mottle, age);
}

fn forest_skin(in: Varying, mat: ForestMaterialGpu, frame: BarkFrame, footprint: vec2f,
    socket: f32, pigment: Pigment) -> WoodSkin {
    let age = pigment.age;
    let base_bark = pigment.base;
    let mottle = pigment.mottle;
    let n = normalize(in.normal);
    let radius = in.radius_depth_height.x;
    let grown =
        max(peel_maturity(radius, mat.bark_mature.w, mat.shedding), // PEEL
            wood_maturity(radius)
        ) // PEEL
        ;

    let above = max(in.radius_depth_height.z, 0.0);
    let circle = normalize(in.surface.yz);
    let arc = circle * radius;
    let mottle_scale = mat.bark_detail.z;
    let fork_socket = socket
        * (1.0 - smoothstep(0.0, 0.38, in.maturity))
        * smoothstep(1.8, 3.5, above / max(radius, 1e-6));
    let furrow = mix(mat.bark_detail.w, mat.bark_profile.z, age);
    // The same radius/height transition drives colour and the depth of old furrows.
    let layered = forest_layered(furrow * in.relief.w, mat);
    bark_shuts = layered; // LAYER
    let furrowed = bark_mesh_share(radius, mat.bark_profile.x, furrow * in.relief.w);
    let metres = grown * bark_relief_metres(bark_tearing(radius, mat.bark_tissue.x), mat.bark_profile.x, furrow, mat.bark_extra.w);
    var hit = bark_trace(in.surface, radius, in.world, n, footprint, metres,
        furrow * in.relief.w, in.relief.z, mat.bark_profile.x, i32(mat.atlas_layers.x), mat.bark_tint.w, frame);
    let papery_f = 1.0 - smoothstep(0.12, 0.28, furrow);
    var sample = bark_surface(in.surface, hit, radius, frame, n, mat.bark_profile.x * grown,
        bark_macro_slope_strength(mat.bark_profile.x * grown, furrow * grown), i32(mat.atlas_layers.x), mat.bark_grain.xy, in.world, mix(1.0,papery_f,grown),
        furrowed, metres, mat.bark_profile.x, mat.bark_tissue.x);
    var shoot:WoodSkin;
    if (grown<1.0) {
        let dim=unpack2x16unorm(mat.atlas_layers.z)*vec2f(400.0,0.5);
        let tint=unpack2x16unorm(mat.atlas_layers.w);
        let row=vec4f(dim,tint.x,2.0*tint.y-1.0);
        let youth=bark_youth(radius,mat.bark_shoot.w);
        shoot=shoot_skin(in.surface,radius,sample,frame,footprint,
            base_bark*mottle,mat.bark.w,youth,row,socket);
        if (grown<=0.0) {return shoot;}
    }
    var peel: PeelResponse; // PEEL
    if (mat.shedding[1].w > 0.0 && layered < 1.0) { // PEEL
        let rows = mat.shedding; // PEEL
        peel = peel_response(arc, in.surface.x, radius, mat.bark_mature.w, footprint, // PEEL
            base_bark, rows[0], rows[1], rows[2], rows[3]); // PEEL
        peel = peel_yields(peel, layered); // LAYER
        if (peel.amount > 0.0) { // PEEL
            let outer = peel_outer(peel.fresh); // PEEL
            sample.normal = normalize(mix(n, sample.normal, outer)); // PEEL
            sample.normal = peel_normal(frame, arc, in.world, sample.normal, peel.slope); // PEEL
            sample.detail.z = peel_grain(sample.detail.z, outer, peel.amount); // PEEL
            sample.height *= outer; // PEEL
            sample.cavity = mix(1.0, sample.cavity, outer); // PEEL
            hit.shade = mix(1.0, hit.shade, outer); // PEEL
        } // PEEL
    } // PEEL
    if (layered > 0.0) { // LAYER
        let layers = layered_bark(sample, in.surface, radius, hit.uv, bark_tile_size(mat.bark_profile.x, mat.shedding[3].y), // LAYER
            i32(mat.atlas_layers.x), frame, n, in.world, u.eye.xyz - in.world, u.sun_direction.xyz, footprint, metres, base_bark, // LAYER
            select(mat.bark.rgb, mat.bark_mature.rgb, mat.bark_mature.w > 0.0 || mat.bark_height.x > 0.0), mat.shedding); // LAYER
        sample = layer_sample(sample, layers.sample, layered); // LAYER
        peel = layer_peel(peel, layers, layered); // LAYER
    } // LAYER
    let recess = max(-sample.height, 0.0);
    let cavity = sample.cavity;
    let foot = 1.0 - smoothstep(0.0, 0.22 + radius, above);
    let contact = 1.0 - mat.bark_detail.y * max(foot, fork_socket);
    let cover = sample.detail.y;
    let grain = 1.0 + sample.detail.z
        + 0.6 * mat.bark_extra.z * smoothstep(0.0, 0.02, mottle_scale) * sample.detail.w;
    var exposed = base_bark;
    if (peel.amount > 0.0) { exposed = mix(base_bark, peel.pigment, peel.replaced); } // PEEL
    var visibility = contact*cavity;
    let wood = exposed * mottle * grain + mat.bark_tint.rgb * sample.height;
    let patch_cover = cover * mat.lichen.w;
    let weather = bark_weathering(
        above, radius, n, mottle, recess, cavity,
        fork_socket, mat.bark.w, patch_cover, max(0.0, in.relief.x), arc, in.surface.x, footprint, mat.crown_shade.z,
    );
    let damp = weather.damp;
    let bare_colour = clamp(mix(wood, mat.lichen.rgb, patch_cover) * weather.stain,
        vec3<f32>(0.0), vec3<f32>(1.0)) * (1.0 - 0.28 * damp);
    let colour = mix(bare_colour, weather.moss_albedo, weather.moss_mask);
    if (weather.moss_mask > 0.001) {
        let tuft_up = normalize(n + vec3f(0.0, 0.48, 0.0));
        sample.normal = normalize(mix(sample.normal, tuft_up, 0.52 * weather.moss_mask));
    }

    // Slopes too fine for a normal broaden the reflected lobe instead.
    var rough = bark_roughness(sample, mat.bark.w, mat.bark_profile.w,
        furrow, age, patch_cover, damp);
    rough = mix(rough, 0.95, 0.85 * weather.moss_mask);
    if (peel.amount > 0.0) { // PEEL
        rough = saturate(rough - 0.19 * peel.fresh); // PEEL
        visibility *= 1.0 - peel.shadow; // PEEL
    } // PEEL
    let ridge_mature = bark_relief(bark_tearing(radius, mat.bark_tissue.x), mat.bark_profile.x)
        * smoothstep(0.015, 0.032, mat.bark_profile.x)
        * smoothstep(0.02, 0.12, furrow);
    let old_skin=WoodSkin(sample, colour, rough, patch_cover, visibility, 0.0, hit.shade,
        ridge_mature, hit.uv, bark_blend(circle), abs(frame.ux)+abs(frame.uy), weather.moss_mask);
    if (grown<1.0) {return mix_skin(shoot,old_skin,grown);}
    return old_skin;
}

fn shade_forest_wood(in: Varying) -> vec4<f32> {
    // INSPECT if (u.ray_forward.w > 0.0) { return vec4f(in.inspection, 1.0); }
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
    var pigment = bark_pigment(mat, above, in.surface, radius, footprint);
    let age = pigment.age;
    var carve: Carve;
    if (in.carve != CARVING_NONE && in.radius_depth_height.x > 0.0) {
        carve = carve_at(in.carve, in.rest.xyz, radius, max(footprint.x, footprint.y), n, in.world, in.rest.w);
        // A far trunk's mean colour carries the carving too, so it reads
        // the same across the Mid/Far fade as up close.

    }

    // A subpixel shoot has no resolved sides. Integrate down to the
    // shoot pigment under the same crown light and shadow as the limb.
    let nx = dpdx(n);
    let ny = dpdy(n);
    let to_eye = normalize(u.eye.xyz - in.world);
    let course = round_course(dpdx(in.world), dpdy(in.world), in.surface.yz, dpdx(in.surface.yz), dpdy(in.surface.yz));
    let opacity = select(wood_alpha(in.relief.x, in.strip.x), 1.0, u.sky.w < 0.0);
    let whole = round_mean(course, to_eye, u.sun_direction.xyz);
    let resolved = round_resolved(in.strip.y * in.clip.w * u.eye.w);
    let furrow = mix(mat.bark_detail.w, mat.bark_profile.z, age);
    let ridge_flow = bark_relief(radius, mat.bark_profile.x)
        * bark_flow(mat.bark_profile.x, mat.bark_tissue.x)
        * smoothstep(0.02, 0.14, furrow);
    let frame = bark_frame_collar(in.world, in.surface, radius, mat.bark_profile.x, mat.shedding[3].y, ridge_flow);
    let w = in.radius_depth_height.w;
    let pr = in.parent.w/max(w, 0.001);
    var flow = 0.0;
    if (w > 0.001) {
        let pa = bark_age_eval(pr, above, mat.bark_mature.w, mat.bark_detail.x, mat.bark_height.x, mat.bark_height.y);
        flow = bark_relief(pr, mat.bark_profile.x)*bark_flow(mat.bark_profile.x, mat.bark_tissue.x)
            * smoothstep(0.02, 0.14, mix(mat.bark_detail.w, mat.bark_profile.z, pa));
    }
    let parent = parent_frame(in.world, in.parent, w, mat.bark_profile.x, mat.shedding[3].y, flow);
    let relief = cambial_skin(in.surface, radius, parent, w, in.maturity, mat.bark_profile.x, n, in.world, max(length(nx),length(ny)), frame);
    let ss = screen_occlusion(in.clip.xy, in.world);
    // The sun's map holds the smooth wood; the bark shades itself.
    let map_shadow = forest_sunlight(in.world - n * in.relief.y, mix(whole.xyz, n, resolved), in.clip.xy);
    let shadow = min(map_shadow, ss.y);
    // A cut face leaves here, after every screen derivative above is taken:
    // none may follow a branch that differs between neighbouring pixels.
    if (in.radius_depth_height.x < 0.0) {
        return shade_cut_face(in, n, radius, ring, map_shadow, shadow, ss.x);
    }
    let crown_occ = clamp(mat.bark_extra.y * depth, 0.0, 0.88);
    var mean = vec3f(0.0);
    if (resolved < 1.0) {
        let skin = mix(pigment.base, carved_colour(pigment.base, carve), carve.amount) * pigment.mottle;
        // Integrate the same strip of sky over a shoot as over its bearer.
        mean = wood_thin(whole, skin, crown_occ, mat.leaf_front.rgb, shadow, ss.x, ibl_diffuse(whole.xyz))
            + skin * bank_fill(in.world, whole.xyz, ss.x);
        if (resolved <= 0.0) {
            return vec4f(tone(forest_haze(in.world, mean)), opacity);
        }
    }

    let contact = socket_contact(in.surface.x, parent.surface.x, radius, parent.radius, w);
    var bark = forest_skin(in, mat, frame, footprint, contact, pigment);
    var turn = w;
    if (bark_shuts > 0.0) { turn = mix(w, limb_turn(w, vec3f(arc, in.surface.x), footprint), bark_shuts); } // LAYER
    if (turn > 0.001) {
        var bearer = in;
        bearer.surface = parent.surface;
        bearer.radius_depth_height.x = parent.radius;
        let tint = bark_pigment(mat, above, parent.surface, parent.radius, parent.footprint);
        bark = mix_skin(bark, forest_skin(bearer, mat, parent.frame, parent.footprint, contact, tint), turn);
    }
    bark = apply_cambium(bark, relief, in.world, frame);
    if (carve.amount > 0.0) { bark = carve_skin(bark, carve, n); }
    let sample = bark.sample;
    let recess = max(-sample.height, 0.0);
    let cavity = sample.cavity;
    bark_shuts = forest_layered(furrow * in.relief.w, mat); // LAYER
    let carried = bark_mesh_share(radius, mat.bark_profile.x, furrow * in.relief.w) * (1.0 - in.relief.z);
    let ambient_seen = bark_probe(ss.x, bark.visibility, carried);
    let sun_seen = min(map_shadow, bark_probe(ss.y, bark.shade, carried));
    let finish = bark_light(sample.normal, in.world, bark.colour, sample,
        bark.rough, mat.bark_extra.x, sun_seen, bark.cover,
        bark.ridge, bark.uv, bark.blend, bark.footprint,
        mat.inner_bark, mat.crown_shade.w, bark.moss,
        bark_tile_size(mat.bark_profile.x, mat.shedding[3].y), arc, in.surface.x);
    let n_lit = finish.normal;
    let cosine = max(dot(n_lit, u.sun_direction.xyz), 0.0);
    let lit = max(dot(n, u.sun_direction.xyz), 0.0) * map_shadow;
    var amb = wood_ambient_ibl(n_lit, crown_occ, mat.leaf_front.rgb, cosine * map_shadow, ibl_diffuse(n_lit))
        + bark_bounce(finish.pigment, n_lit, n, bark.visibility, lit, carried);
    if (u.ground_colour.w != 0.0) {
        // A strip of open sky follows the water. Its light rakes across
        // the relief even where the crown blocks the beam itself.
        let near = 1.0 - smoothstep(15.0, 27.0, distance(u.eye.xyz, in.world));
        let creek = vec3f(-u.ground_colour.w, 0.45, 0.0);
        let open = max(dot(n_lit, creek), 0.0);
        let ridge = saturate(cavity - 0.87 * recess);
        let light = amb * (0.60 + 0.63 * open) + u.sky_horizon.rgb * (0.31 * open);
        // Sample the existing wide shadow at the patch of floor facing
        // this side of the bole, rather than assuming it is in the sun.
        let bank = in.world - vec3f(0.0, above, 0.0) + n * (radius + 0.68);
        let reach = forest_wide_sunlight(bank, vec3f(0, 1, 0), 1.0);
        let low = (1.0 - smoothstep(0.0, 3.8, above)) * (1.0 - 0.55 * n_lit.y);
        let floor = u.sun.rgb * max(0.0, u.sun_direction.y) * u.ground_colour.rgb;
        let returned = floor * vec3f(1.0, 0.70, 0.44) * low * (0.26 + 0.38 * reach);
        let foot = mix(0.46, 1.0, smoothstep(0.0, 0.35 * radius + 0.12, above));
        amb = mix(amb, (light + returned) * mix(0.38, 1.0, ridge) * foot * sqrt(ss.x), near);
    }
    let occlusion = bark_recess_loss(recess, cosine);
    let sun = u.sun.rgb * cosine * sun_seen * (1.0 - mat.bark_tint.w * occlusion);
    let reflected = ibl_specular(reflect(-to_eye, n_lit), finish.rough);
    let ibl_w = bark_ibl_ggx_weights(dot(n_lit, to_eye), finish.rough, finish.specular);
    let spec_vis = cavity * (1.0 - crown_occ);
    let indirect = (finish.pigment * amb * ibl_w.x + reflected * (ibl_w.y * spec_vis) + finish.velvet * amb) * ambient_seen;
    let direct = sun * bark.shade * finish.direct;
    let radiance = max((indirect + direct) * bark.visibility, vec3<f32>(0.0));
    return vec4<f32>(tone(forest_haze(in.world, mix(mean, radiance, resolved))), opacity);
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
