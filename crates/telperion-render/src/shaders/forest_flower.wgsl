// The petals and the fruit of a tree far off, on groups placed as its leaves
// are (`forest_foliage.wgsl`) and shaded as `foliage.wgsl` shades those near
// by. Their material keeps to the leaf's rows (`gpu_table/blossoms.rs`).

/// How much duller the nap makes a petal at most.
const NAPPED: f32 = 0.86;

/// A place on a fruit's skin as if it were a ball: the vertex carries the
/// height along the fruit's axis and the fruit's own section.
fn fruit_place(in: Varying) -> vec3f {
    let y = clamp(in.coord.y, -1.0, 1.0);
    let across = in.mesh_pos.xz;
    let ring = across * sqrt(max(1.0 - y * y, 0.0) / max(dot(across, across), 1e-24));
    return vec3f(ring.x, y, ring.y);
}

fn shade_forest_flower(in: Varying, blade: Blade, front_raw: bool) -> vec4f {
    let world = seen_at(in.clip);
    let pixel = fwidth(in.coord);
    let dpdx_w = dpdx(world);
    let dpdy_w = dpdy(world);
    let dpdx_c = dpdx(in.coord);
    let dpdy_c = dpdy(in.coord);
    let place = fruit_place(in);
    let dpdx_p = dpdx(place);
    let dpdy_p = dpdy(place);
    // Chrome takes no derivative behind a branch.
    let wide = max(length(dpdx(in.mesh_pos)), length(dpdy(in.mesh_pos)));
    // INSPECT if (u.ray_forward.w > 0.0) { return vec4f(in.inspection, 1.0); }
    let unit = unit_of(in.unit);
    let mat = forest_material(blade.mat_id);
    let geometric = normalize(select(-in.normal, in.normal, front_raw));
    if (is_clay()) {
        return vec4f(u.clay.rgb * clay_light(geometric), 1.0);
    }
    let front = leaf_front(blade.mark, front_raw);
    let tree = trees[min(packed[in.unit.x].tree_id & 0x7fffffffu, arrayLength(&trees) - 1u)];
    // Its row tells fruit from petals and only a stamen stays at nought: at the
    // centre of a pixel larger than a petal its coordinate runs on past both.
    let state = tree.crown_max_phase.w;
    // From two on it is a cone's scales, and what lies above tells first how
    // ripe they are and then how far open.
    let scale = state >= 2.0;
    let ripe = select(state, min(state - 2.0, 1.0), scale);
    let fruit = state >= 0.0 && !scale;
    let petal = !fruit && abs(in.coord.x) > 1e-4;
    let coord = vec2f(saturate(in.coord.x), clamp(in.coord.y, -1.0, 1.0));
    let eye = normalize(u.eye.xyz - world);
    let sun = u.sun_direction.xyz;
    let ss = leaf_occlusion(in.clip.xy, world, 0.0);
    let sun_dot = dot(geometric, sun);
    let receiver = select(-geometric, geometric, sun_dot >= 0.0) * max(abs(sun_dot), 0.35);
    let incident = u.sun.rgb * (min(forest_sunlight(world, receiver, in.clip.xy), ss.y)
        * tree_within(unit.lit, eye, sun));

    var face = leaf_face(mat.leaf_front.rgb, mat.leaf_back.rgb, mat.leaf_dead, front, 0.0);
    if (scale) { face = scale_colour(face, mat.leaf_dead.rgb, 0.0, ripe); }
    if (mat.margin.w > 0.0) {
        face = mix(face, mat.margin.rgb,
            eye_share(coord.x, mat.margin.w, select(0.0, 1.0, petal), pixel.x));
    }
    let radius = saturate(length(vec2f(coord.x, 0.48 * coord.y)));
    var thickness = mat.leaf_colour_detail.x * mix(1.08, 0.52, smoothstep(0.0, 1.0, radius));
    var tilt = vec2f(0.0);
    var nap = 0.0;
    if (petal) {
        let tissue = petal_surface(coord, pixel, unit.seed_shape, in.mesh_pos.xz);
        face *= tissue.tint;
        thickness *= tissue.thickness;
        tilt = tissue.slope;
        nap = tissue.nap;
    }
    let solid = thickness / (1.0 + thickness);
    let subpixel = leaf_filter(max(pixel.x, pixel.y), 0.0);
    let nv_geom = saturate(abs(dot(geometric, eye)));
    let n = leaf_surface_normal(geometric, dpdx_w, dpdy_w, dpdx_c, dpdy_c,
        vec2f(128.0 / 255.0) + 0.49 * tilt, vec2f(0.0), select(-1.0, 1.0, front_raw),
        leaf_pleat_blur(subpixel, nv_geom));
    var dull = leaf_roughness(mat.leaf_detail.y, 0.0, 0.0, 0.0, subpixel);
    dull += nap * max(NAPPED - dull, 0.0);
    let coat = leaf_cuticle(front, mat.leaf_detail.z, dull, mat.canopy.w, 0.0, 0.0);
    let varied = leaf_blade_color(face, unit.seed_col, mat.leaf_variation.xy, mat.leaf_variation.zw,
        unit.along, vec2f(0.0), 0.0, 0.0);
    let colour = leaf_colour(varied, 1.0, vec3f(0.0));

    let shade = leaf_shade(1.0 - unit.crown_depth, unit.overhead,
        vec2f(mat.bark_extra.y, mat.leaf_front.w), select(0.0, mat.crown_shade.x, unit.volumetric));
    let direct = incident * wrapped(dot(n, sun), mat.canopy.y);
    let sky_mean = 0.5 * (u.sky_zenith.rgb + u.sky_horizon.rgb) * shade.ambient;
    let sun_ground = u.sun.rgb * max(sun.y, 0.0);
    // A petal returns its own colour, and a fruit a leaf's green.
    let bounce = leaf_bounce(mat.leaf_front.rgb, mat.canopy.y,
        select(mat.leaf_front.rgb, LEAF_TISSUE, fruit));
    let light = leaf_light(sky_mean, u.ground_colour.rgb, bounce, shade.interior, shade.exposed, sun_ground);
    let shaded = leaf_open_light(shade, light, ibl_diffuse(n), u.sky_horizon.rgb, n.y, mat.canopy.y, solid) * ss.x
        + leaf_neighbours(shade, sky_mean, bounce, mat.transmission.rgb) * mix(0.55, 1.0, ss.x);
    if (fruit) {
        let skin = FruitSkin(place, dpdx_p, dpdy_p, dpdx_w, dpdy_w, unit.seed_shape, ripe, mat.leaf_dead);
        let lit = FruitLight(sun, eye, incident, shaded, shade.exposed, mix(0.52, 1.0, ss.x));
        return vec4f(tone(forest_haze(world, shade_fruit(skin, lit, geometric))), 1.0);
    }

    if (scale) {
        let grain = fruit_noise(in.mesh_pos * 900.0, wide * 900.0);
        let tone_of = scale_shade(coord, pixel.x, max(state - 3.0, 0.0), front_raw);
        let bounced = sky_mean * 0.56 + sun_ground * (0.055 * shade.ambient);
        let wood = colour * (1.0 + 0.5 * grain) * tone_of * (max(shaded, bounced) + direct);
        return vec4f(tone(forest_haze(world, wood)), 1.0);
    }

    let behind = mix(light.above, light.below, 0.5 + 0.5 * n.y);
    let transmittance = leaf_optical_transmittance(mat.transmission, solid, coord.x, true, 0.0);
    let through = leaf_scatter(n, eye, sun, incident, behind, transmittance, mat.canopy.z);
    let rough = coat.y;
    let polish = mat.leaf_colour_detail.w;
    let mirrors = LeafMirrors(mat.leaf_reflection, coat.x, 0.0,
        sqrt(mix(polish * polish, 1.0, subpixel)), coat.z);
    let edge = 1.0 - saturate(abs(dot(n, eye)));
    let environment = ibl_specular(reflect(-eye, n), rough)
        * (leaf_reflected_share(shade) * ss.x * (1.0 - 0.80 * rough * edge * edge));
    let grazing = 1.0 - nv_geom;
    let blur = clamp(max(subpixel, 0.78 * rough * grazing * grazing), 0.0, 1.0);
    let fill = leaf_fill(sky_mean, 1.0, sun_ground, u.ground_colour.rgb, bounce, shade.exposed, colour, coat.x);
    let silk = (0.06 + 0.095 * nap) * edge * edge * edge * light.above;
    let radiance = fill + silk + leaf_reflected(n, eye, sun, incident, direct, colour, colour, shaded, vec3f(0.0), through,
        environment, vec3f(0.0), mirrors, front, 0.0, rough, blur);
    return vec4f(tone(forest_haze(world, max(radiance, vec3f(0.0)))), 1.0);
}

struct FruitSkin {
    place: vec3f,
    dpdx_p: vec3f,
    dpdy_p: vec3f,
    dpdx_w: vec3f,
    dpdy_w: vec3f,
    seed: vec2f,
    ripe: f32,
    // Its colour and how rough it is.
    skin: vec4f,
}

struct FruitLight {
    sun: vec3f,
    eye: vec3f,
    incident: vec3f,
    shaded: vec3f,
    exposed: f32,
    contact: f32,
}

/// A fruit's skin as `foliage.wgsl` lights it, but for the pit at its stalk: its
/// coarse meshes there spread the pit's shade over a fruit too small to show one.
fn shade_fruit(f: FruitSkin, l: FruitLight, geometric: vec3f) -> vec3f {
    let width = max(length(f.dpdx_p), length(f.dpdy_p));
    let p = normalize(f.place);
    let nv = saturate(abs(dot(geometric, l.eye)));
    let glands = fruit_glands(p, width, f.seed);
    let toward = 0.65 * dot(geometric, l.sun) + 0.35 * geometric.y;
    let rind = fruit_skin(p, width, f.seed, toward, f.ripe, f.skin, glands.w);
    let n = fruit_normal(glands.xyz, f.skin.w, geometric, nv, f.dpdx_p, f.dpdy_p, f.dpdx_w, f.dpdy_w);
    let cosine = dot(n, l.sun);
    let lit = saturate(cosine);
    let flesh = vec3f(1.0, 0.52, 0.29) * (0.5 * (sqrt(cosine * cosine + 0.04) - abs(cosine)));
    let h = l.sun + l.eye;
    let nh = saturate(dot(n, h) * inverseSqrt(max(dot(h, h), 1e-6)));
    let power = 2.0 / pow(rind.w, 4.0);
    let glint = 0.0025 * (power + 8.0) * pow(nh, power) * lit;
    let sky = ibl_specular(reflect(-l.eye, n), rind.w) * l.exposed;
    let bloom = (1.0 - nv) * (1.0 - nv) * (0.012 + 0.026 * rind.w);
    let body = rind.rgb * (l.shaded + l.incident * (lit + flesh));
    return l.contact * (body + glint * l.incident + 0.014 * sky + bloom * l.shaded);
}

@fragment
fn flower(in: Varying, @builtin(front_facing) front: bool) -> LeafPixel {
    let blade = blade_of(in.unit);
    return leaf_pixel(blade, shade_forest_flower(in, blade, front));
}

@fragment
fn flower_fade(in: Varying, @builtin(front_facing) front: bool) -> LeafPixel {
    let blade = blade_of(in.unit);
    let out = leaf_pixel(blade, shade_forest_flower(in, blade, front));
    let tree = trees[min(packed[in.unit.x].tree_id & 0x7fffffffu, arrayLength(&trees) - 1u)];
    if (mid_fade_discard(in.clip, tree.pos_yaw.w)) {
        discard;
    }
    return out;
}
