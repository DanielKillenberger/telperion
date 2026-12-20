// The sculpted ground under a forest: a surface built once by the caller,
// each vertex carrying four authoritative `cover` channels in `0..=1`:
// - `x`: water signed distance, `clamp(0.5 - dist_m / 12.0, 0.0, 1.0)`
//   (`0.0` >= +6 m dry land, `0.5` exact waterline, `1.0` <= -6 m open water).
// - `y`: sunlit meadow cover (`0.0` woodland floor, `1.0` open meadow).
// - `z`: path signed distance, `clamp(0.5 - dist_m / 6.0, 0.0, 1.0)`
//   (`0.0` >= +3 m off-path, `0.5` exact path edge, `1.0` <= -3 m path interior).
// - `w`: canopy/trunk shade (`0.0` open sky, `1.0` deep wooded shade).
// Shorelines and path margins are decoded per pixel from the interpolated SDF
// channels with subtle organic wobble in the transition band, so edges stay
// smooth and anti-aliased with zero hardcoded valley coordinates. Colour is
// grown from world-space noise at several scales, the normal is tilted by a
// relief field's own gradient (fn-393), and the whole is lit by the same sun,
// shadow maps, sky, haze and tone curve as the trees standing on it. The
// creek itself, with the valley's mirrored picture, is `forest_water.wgsl`.

struct NearCascade {
    matrix: mat4x4<f32>,
    params: vec4<f32>,
};

@group(2) @binding(2) var near_shadow_map: texture_depth_2d;
@group(2) @binding(3) var<uniform> near_cascade: NearCascade;

struct TerrainVarying {
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) world: vec3<f32>,
    /// Water, meadow, path, trunk shade.
    @location(2) cover: vec4<f32>,
};

@vertex
fn vertex(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) cover: vec4<f32>,
) -> TerrainVarying {
    var out: TerrainVarying;
    out.clip = u.view_projection * vec4<f32>(position, 1.0);
    out.normal = normal;
    out.world = position;
    out.cover = cover;
    return out;
}

// Linear albedos in daylight ranges: lush to sunlit yellow-green grass,
// mossy woodland floor with golden leaf litter, warm gravelly path earth.
const GRASS_LUSH = vec3<f32>(0.078, 0.158, 0.041);
const GRASS_OLIVE = vec3<f32>(0.172, 0.224, 0.057);
const GRASS_DRY = vec3<f32>(0.200, 0.165, 0.070);
const SOIL = vec3<f32>(0.075, 0.060, 0.038);
const HUMUS = vec3<f32>(0.139, 0.079, 0.035);
const ROOT_LITTER = vec3<f32>(0.088, 0.068, 0.040);
const MOSS = vec3<f32>(0.065, 0.088, 0.040);
const MOSS_DEEP = vec3<f32>(0.050, 0.070, 0.032);
const FAR_WOOD = vec3<f32>(0.034, 0.054, 0.026);
const ROCK_GREY = vec3<f32>(0.140, 0.145, 0.150);
const ROCK_LICHEN = vec3<f32>(0.165, 0.162, 0.150);
const PATH_EARTH = vec3<f32>(0.180, 0.128, 0.074);
const PATH_GRAVEL = vec3<f32>(0.230, 0.196, 0.148);
const PATH_LITTER = vec3<f32>(0.105, 0.068, 0.036);
const PEBBLE = vec3<f32>(0.170, 0.160, 0.145);
/// The mirror's picture keeps only what stands above the water's plane.
const MIRROR_CLIP = 0.04;

/// Value noise summed over octaves, each turned and slid off the grid of
/// the one before so no lattice lines up across scales.
fn terrain_fbm(p: vec2<f32>, octaves: i32) -> f32 {
    let turn = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
    var q = p;
    var sum = 0.0;
    var weight = 0.5;
    var total = 0.0;
    for (var i = 0; i < octaves; i++) {
        sum += weight * value_noise(q);
        total += weight;
        q = turn * q * 2.03 + vec2<f32>(5.2, 1.3);
        weight *= 0.5;
    }
    return sum / total;
}

/// How much of a noise band survives at this many cells a pixel: all of it
/// while a cell spans three pixels, none once it is smaller than one, so
/// fine detail fades to its mean instead of shimmering in the distance.
fn terrain_pass(cells_per_pixel: f32) -> f32 {
    return 1.0 - smoothstep(0.33, 0.9, cells_per_pixel);
}

/// One band of noise at `scale` metres a cell, faded by the pixel's size.
fn terrain_band(place: vec2<f32>, scale: f32, texel: f32, offset: vec2<f32>) -> f32 {
    let kept = terrain_pass(texel / scale);
    if (kept <= 0.0) {
        return 0.5;
    }
    return 0.5 + (value_noise(place / scale + offset) - 0.5) * kept;
}

/// Stepped ledges in stone: broad noise cut into terraces about 0.16 m
/// high, each rising over the last third of its run.
fn terrain_terrace(place: vec2<f32>) -> f32 {
    return terrain_fbm(place / 3.4 + vec2<f32>(12.0, 3.0), 2) * 5.0;
}

/// The ground's relief below the mesh, in metres: tufts of grass and moss,
/// stepped ledges where stone shows, uneven earth and pebbles on the path.
/// Bands too fine for the pixel fade to their mean.
fn terrain_relief(place: vec2<f32>, texel: f32, rocky: f32, trodden: f32) -> f32 {
    let tufts = 0.045 * terrain_band(place, 0.55, texel, vec2<f32>(1.7, -4.2))
        + 0.022 * terrain_band(place, 0.21, texel, vec2<f32>(-6.1, 2.4));
    var relief = tufts;
    if (trodden > 0.0) {
        let gravel = terrain_band(place, 0.16, texel, vec2<f32>(2.0, 9.0));
        let earth = 0.018 * terrain_band(place, 0.6, texel, vec2<f32>(-2.2, 5.5))
            + 0.03 * smoothstep(0.58, 0.86, gravel);
        relief = mix(relief, earth, trodden);
    }
    if (rocky > 0.0) {
        let terrace = terrain_terrace(place);
        let ledge = floor(terrace) + smoothstep(0.62, 0.96, fract(terrace));
        let stone = 0.16 * ledge + 0.05 * terrain_band(place, 0.9, texel, vec2<f32>(4.4, 8.8));
        relief = mix(relief, stone, rocky);
    }
    return relief;
}

/// The mesh normal tilted by the relief's gradient, taken by differences a
/// little wider than the pixel; the tilt fades out as pixels grow past a
/// metre, so far hills keep their mesh shading and never shimmer.
fn terrain_bumped(n_geo: vec3<f32>, place: vec2<f32>, texel: f32, rocky: f32, trodden: f32) -> vec3<f32> {
    let eps = max(0.08, texel * 1.2);
    let fade = 1.0 - smoothstep(0.35, 1.6, texel);
    if (fade <= 0.0) {
        return n_geo;
    }
    let h0 = terrain_relief(place, texel, rocky, trodden);
    let hx = terrain_relief(place + vec2<f32>(eps, 0.0), texel, rocky, trodden);
    let hz = terrain_relief(place + vec2<f32>(0.0, eps), texel, rocky, trodden);
    let gradient = vec3<f32>(hx - h0, 0.0, hz - h0) * (fade / eps);
    let along = gradient - n_geo * dot(n_geo, gradient);
    return normalize(n_geo - along);
}

/// The comparison taps the forest's wood takes: four rotated hardware taps
/// across the filter radius, or one where the map is wide.
fn terrain_tap(uv: vec2<f32>, z: f32) -> f32 {
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
        return 1.0;
    }
    return textureSampleCompareLevel(shadow_map, shadow_sampler, uv, z);
}

fn terrain_wide_sunlight(world: vec3<f32>, normal: vec3<f32>) -> f32 {
    // At normal incidence the receiver needs little separation. Keep
    // the full offset only where a grazing ray runs along the surface.
    let incidence = clamp(dot(normal, u.sun_direction.xyz), 0.0, 1.0);
    let receiver = world + normal * (u.shadow_offset.x * (1.0 - 0.55 * incidence));
    let position = u.light_view_projection * vec4<f32>(receiver, 1.0);
    let ndc = position.xyz / position.w;
    let uv = vec2<f32>(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y);
    if (ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    if (u.shadow_filter.x <= 0.0) {
        return terrain_tap(uv, ndc.z);
    }
    let reach = u.shadow_filter.y * max(u.shadow_filter.x * 0.5, 0.5);
    let o0 = vec2<f32>(0.75, 0.25) * reach;
    let o1 = vec2<f32>(-0.25, 0.75) * reach;
    return 0.25 * (terrain_tap(uv + o0, ndc.z) + terrain_tap(uv + o1, ndc.z)
        + terrain_tap(uv - o0, ndc.z) + terrain_tap(uv - o1, ndc.z));
}

fn terrain_near_tap(uv: vec2<f32>, z: f32) -> f32 {
    return textureSampleCompareLevel(near_shadow_map, shadow_sampler, uv, z);
}

fn terrain_near_pcss(uv: vec2<f32>, z: f32, screen_xy: vec2<f32>) -> f32 {
    let dims = vec2<i32>(textureDimensions(near_shadow_map, 0));
    let dims_f = vec2<f32>(dims);
    let angle = shadow_ign(screen_xy) * 6.2831853;
    let rot0 = vec2<f32>(cos(angle), sin(angle));
    let texel_inv = near_cascade.params.y;
    let filter_scale = max(near_cascade.params.w * 0.5, 0.25);
    let search_rot = rot0 * (clamp(5.0 * filter_scale, 2.0, 8.0) * texel_inv);
    var blocker_sum = 0.0;
    var blocker_count = 0.0;
    for (var i = 0u; i < 6u; i++) {
        let tap_uv = uv + vogel_rot(VOGEL_6[i], search_rot);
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
    let pcf_rot = vogel_rot(rot0, VOGEL_STEP_ROT) * penumbra_uv;
    var sum = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let tap = uv + vogel_rot(VOGEL_8[i], pcf_rot);
        sum += terrain_near_tap(clamp(tap, vec2<f32>(0.0), vec2<f32>(1.0)), z);
    }
    return sum / 8.0;
}

fn terrain_sunlight(world: vec3<f32>, normal: vec3<f32>, screen_xy: vec2<f32>) -> f32 {
    if (near_cascade.params.x > 0.5) {
        let incidence = clamp(dot(normal, u.sun_direction.xyz), 0.0, 1.0);
        let near_recv = world + normal * (near_cascade.params.z * (1.0 - 0.65 * incidence));
        let near_pos = near_cascade.matrix * vec4<f32>(near_recv, 1.0);
        let near_ndc = near_pos.xyz / near_pos.w;
        let near_uv = vec2<f32>(0.5 + 0.5 * near_ndc.x, 0.5 - 0.5 * near_ndc.y);
        let edge = min(min(near_uv.x, 1.0 - near_uv.x), min(near_uv.y, 1.0 - near_uv.y));
        if (edge > 0.02 && near_ndc.z >= 0.0 && near_ndc.z <= 1.0) {
            let near_val = terrain_near_pcss(near_uv, near_ndc.z, screen_xy);
            if (edge >= 0.14) {
                return near_val;
            }
            return mix(terrain_wide_sunlight(world, normal), near_val, smoothstep(0.02, 0.14, edge));
        }
    }
    return terrain_wide_sunlight(world, normal);
}

/// The trees' aerial haze, so a ridge and the trees on it fade alike: the
/// skyline's colour, warmed toward the low sun where the frame asks for it.
fn terrain_haze(world: vec3<f32>, radiance: vec3<f32>) -> vec3<f32> {
    return aerial_haze(world, radiance);
}

/// The ground's lit colour at one fragment, before the tone curve.
fn terrain_shade(clip: vec2<f32>, normal: vec3<f32>, world: vec3<f32>,
    raw_cover: vec4<f32>, mirror: bool) -> vec3<f32> {
    let n_geo = normalize(normal);
    let place = world.xz;
    let dx = dpdx(world);
    let dy = dpdy(world);
    let texel = max(max(length(dx), length(dy)), 1e-4);
    let cover = clamp(raw_cover, vec4<f32>(0.0), vec4<f32>(1.0));
    let shade = cover.w;
    let steep = 1.0 - n_geo.y;

    // Signed distance from the waterline, decoded from cover.x (0.5 = edge,
    // +-6 m full span). Noise wobble is gated to the transition band so
    // cover.x == 0.0 is always strictly dry land and 1.0 always open water.
    let water_band = smoothstep(0.0, 0.15, cover.x) * (1.0 - smoothstep(0.85, 1.0, cover.x));
    var wander = 0.0;
    if (water_band > 0.0) {
        wander = (2.6 * (terrain_fbm(place * vec2<f32>(0.2, 0.08) + vec2<f32>(3.1, 7.7), 3) - 0.5)
            + 0.6 * (value_noise(place * vec2<f32>(0.9, 0.45) + vec2<f32>(-4.0, 2.0)) - 0.5))
            * water_band;
    }
    let from_water = (0.5 - cover.x) * 12.0 + wander;
    // The water thickens over its first 0.35 m from the waterline, so the
    // shallows melt into the wet bank instead of ending on a line.
    let edge = max(fwidth(from_water), 0.02);
    let open = select(
        select(1.0 - smoothstep(-0.35 - edge, edge, from_water), 1.0, cover.x >= 1.0),
        0.0,
        cover.x <= 0.0,
    );

    // Signed distance from the path edge, decoded from cover.z (0.5 = edge,
    // +-3 m full span). Four octaves of world noise wave the edge by about
    // 0.45 m and tufts push in over it, gated to the transition band so
    // cover.z == 0.0 is strictly off-path and 1.0 full path.
    let mid = terrain_band(place, 2.4, texel, vec2<f32>(11.0, -7.0));
    let path_band = smoothstep(0.0, 0.15, cover.z) * (1.0 - smoothstep(0.85, 1.0, cover.z));
    var jitter = 0.0;
    if (path_band > 0.0) {
        jitter = terrain_fbm(place / 1.9 + vec2<f32>(9.0, 1.0), 4) - 0.5;
    }
    let tufts = terrain_band(place, 0.35, texel, vec2<f32>(-1.2, 6.3)) - 0.5;
    let wobble = (2.6 * jitter * (0.4 + 0.6 * terrain_pass(texel / 0.6))
        + 0.5 * (mid - 0.5) + 0.45 * tufts)
        * path_band;
    let from_path = (0.5 - cover.z) * 6.0 + wobble;
    let scuff = 0.22 + fwidth(from_path);

    // All derivatives above are uniform across a quad. Mirror terrain
    // has no second reflection and never needs the streambed shader.
    if (mirror && world.y < reflection_info.w + MIRROR_CLIP) {
        discard;
    }
    let ss = select(screen_occlusion(clip, world), vec2<f32>(1.0), mirror);
    let map_sun = terrain_sunlight(world, n_geo, clip);
    let sun_seen = min(map_sun, ss.y);
    var creek = vec3<f32>(0.0);
    if (!mirror && open > 0.0) {
        creek = terrain_water(world, clip, from_water, sun_seen, shade, texel);
        if (open >= 1.0) {
            return terrain_haze(world, creek);
        }
    }

    // Tens of metres, metres, then a few centimetres: patches, tufts, grit.
    let broad = terrain_fbm(place / 27.0, 3);
    let patches = terrain_fbm(place / 9.0 + vec2<f32>(31.0, -17.0), 2);
    let fine = terrain_band(place, 0.42, texel, vec2<f32>(-3.0, 5.0));
    let grit = terrain_band(place, 0.11, texel, vec2<f32>(7.0, 2.0));

    let trodden = select(
        select(1.0 - smoothstep(-scuff, scuff, from_path), 1.0, cover.z >= 1.0),
        0.0,
        cover.z <= 0.0,
    );

    // Meadow grass: smooth broad olive/emerald drifts with subtle fine grain
    // (avoiding single-octave polka-dot blotches across open clearings).
    let fine_soft = 0.65 * fine + 0.35 * mid;
    var grass = mix(GRASS_LUSH, GRASS_OLIVE, smoothstep(0.26, 0.74, broad));
    grass = mix(grass, GRASS_DRY, smoothstep(0.58, 0.84, patches) * 0.52 * cover.y);
    grass *= (0.80 + 0.36 * fine_soft) * (0.90 + 0.20 * grit);

    // Small pale heads in drifts of flowering grass. Lose individual
    // flecks as soon as a pixel spans a flower.
    let bloom = cover.y * map_sun * smoothstep(0.5, 0.73, patches);
    grass = mix(grass, vec3<f32>(0.67, 0.43, 0.095), bloom * smoothstep(0.78, 0.94, grit));

    // Woodland floor: deep mossy humus under interlocking groves, opening
    // in natural dappled patches onto warm forest litter.
    let humus = mix(SOIL, HUMUS, smoothstep(0.28, 0.72, mid * 0.55 + broad * 0.45));
    var floor_tone = mix(MOSS, MOSS_DEEP, shade * 0.82);
    floor_tone = mix(floor_tone, humus, smoothstep(0.50, 0.78, patches) * (0.68 - 0.28 * shade));
    floor_tone *= (0.82 + 0.34 * fine_soft) * (0.90 + 0.20 * grit);

    let grassy = smoothstep(0.20, 0.64, cover.y + 0.26 * (broad - 0.5)) * (1.0 - 0.72 * shade);
    var albedo = mix(floor_tone, grass, grassy);

    // Deep woodland paint driven purely by cover.y and cover.w: the far
    // wooded hills, whose shade is whole, read as unbroken woodland; a
    // tree's own shade stops below 0.82 (`ground.rs`) and never reaches it.
    let deep_wood = (1.0 - cover.y) * smoothstep(0.86, 0.99, shade);
    albedo = mix(albedo, FAR_WOOD * (0.7 + 0.6 * broad) * (0.8 + 0.4 * patches), deep_wood);

    // Weathered grey stone where the slope steepens: strata banded by
    // height, ledge faces dark in their crevices, moss facing the sky.
    // The same dipping beds as ground.rs, weathered into thinner seams.
    let bed = world.y + dot(place, vec2<f32>(0.054, -0.032));
    let strata = value_noise(vec2<f32>(bed / 1.5 + mid * 0.35, 0.5));
    let layer = fract(bed / 1.5 + 0.09 * fine + 0.14 * mid);
    let seam = abs(layer - 0.45);
    let crevice = (1.0 - smoothstep(0.02, 0.14, seam)) * terrain_pass(texel / 0.42);
    let lip = (1.0 - smoothstep(0.02, 0.09, abs(layer - 0.6))) * terrain_pass(texel / 0.24);
    var rock = mix(ROCK_GREY, ROCK_LICHEN, strata) * (0.64 + 0.66 * fine);
    rock *= 1.0 - 0.59 * crevice + 0.44 * lip;
    let damp_shelf = smoothstep(0.43, 0.74, patches + 0.17 * crevice + 0.14 * tufts)
        * smoothstep(0.64, 0.92, n_geo.y);
    rock = mix(rock, MOSS_DEEP * (0.66 + 0.65 * grit), damp_shelf * 0.87);
    let rocky = smoothstep(0.082, 0.23, steep + 0.068 * (mid - 0.5));
    albedo = mix(albedo, rock, rocky);

    // The trodden path: warm packed loam in gravelly patches, pale pebbles
    // and dark fallen litter scattered through it, damp in two worn ruts
    // with a broken grassy strip between them, and its margins taken back
    // unevenly by moss and grass creeping in over the edge.
    let inside = abs(-from_path - 1.8 + 0.25 * (mid - 0.5));
    let strip = (1.0 - smoothstep(0.18, 0.5, inside)) * smoothstep(0.42, 0.7, fine) * 0.6;
    let rut = 1.0 - smoothstep(0.0, 0.4, abs(inside - 0.85));
    let gravel = smoothstep(0.35, 0.75, patches) * 0.7;
    var earth = mix(PATH_EARTH, PATH_GRAVEL, gravel) * (0.8 + 0.4 * grit);
    let pebbles = smoothstep(0.68, 0.8, terrain_band(place, 0.16, texel, vec2<f32>(2.0, 9.0)));
    earth = mix(earth, PEBBLE * (0.85 + 0.3 * fine), pebbles * 0.6);
    let flecks = smoothstep(0.72, 0.86, terrain_band(place, 0.07, texel, vec2<f32>(-5.0, 3.3)));
    earth = mix(earth, PATH_LITTER, flecks * 0.5) * (1.0 - 0.2 * rut);
    let margin = 4.0 * trodden * (1.0 - trodden) * smoothstep(0.4, 0.7, fine);
    let reclaimed = mix(MOSS, grass, grassy) * (0.8 + 0.5 * fine);
    earth = mix(earth, reclaimed, max(margin * 0.7, strip));
    albedo = mix(albedo, earth, trodden * (1.0 - rocky));

    // Roots: humus and golden fallen litter gathered at every trunk's
    // collar, so the tree stands in the ground rather than on it.
    // Break up the interpolated collar with the same metre-scale patches
    // and smaller tufts as the meadow. Leave the wooded apron untouched.
    let dapple = 0.55 * (mid - 0.5) + 0.30 * (fine - 0.5) + 0.15 * tufts;
    let gathered = shade * (1.0 + 0.68 * dapple);
    let root = smoothstep(0.39, 0.86, gathered) * (1.0 - rocky) * (1.0 - trodden) * (1.0 - deep_wood);
    let litter = mix(ROOT_LITTER, HUMUS, smoothstep(0.3, 0.7, patches)) * (0.75 + 0.5 * fine);
    let duff = smoothstep(0.07, 0.53, gathered) * (1.0 - rocky) * (1.0 - deep_wood);
    let leaves = smoothstep(0.48, 0.76, grit * 0.7 + fine * 0.3);
    albedo = mix(albedo, litter * (0.8 + 0.55 * leaves), max(root * 0.55, duff * leaves * 0.52));

    if (duff > 0.0 && texel < 0.026) {
        // Narrow russet needles in the duff, turned across the path.
        let grain = mat2x2<f32>(0.8, 0.6, -0.6, 0.8) * place;
        let needles = terrain_band(grain * vec2<f32>(1.0, 0.23), 0.028, texel, vec2<f32>(3.9, 1.7));
        albedo = mix(albedo, vec3<f32>(0.32, 0.14, 0.044), duff * smoothstep(0.65, 0.89, needles));
    }

    // The wet shore: the bank's own ground darkened by water to 0.46-0.76
    // of itself, pebbles showing through it and drying pale over the 1.4 m
    // above the waterline. Strictly zero when cover.x == 0.0.
    let up_shore = from_water + 0.3 * (fine - 0.5);
    let shore = select(1.0 - smoothstep(0.6, 1.4, up_shore), 0.0, cover.x <= 0.0);
    let dry = smoothstep(0.1, 1.2, up_shore) * smoothstep(0.55, 0.78, fine);
    if (shore > 0.0) {
        // Continue the actual bed stones up the bank through the wet line.
        let damp = albedo * (0.46 + 0.18 * fine + 0.12 * dry);
        let cobbles = creek_bed(place, texel) * (0.63 + 0.37 * dry);
        let exposed = smoothstep(0.23, 0.72, fine + 0.28 * grit);
        albedo = mix(albedo, mix(damp, cobbles, exposed), shore);
    }

    let n = terrain_bumped(n_geo, place, texel, rocky, trodden * (1.0 - shore));

    // Golden sun, cool sky fill grounded by interlocking canopy & root AO,
    // and warm sunlit valley bounce suppressed beneath dense groves.
    let towards = u.sun_direction.xyz;
    let terminator = smoothstep(-0.05, 0.12, dot(n_geo, towards));
    let grove_ao = 1.0 - 0.29 * smoothstep(0.03, 0.53, gathered);
    let occlusion = grove_ao * (1.0 - 0.19 * root);
    let direct = u.sun.rgb * max(dot(n, towards), 0.0) * terminator * sun_seen * (1.0 - 0.13 * root);
    let bounce = u.sun.rgb * vec3<f32>(1.0, 0.82, 0.6) * (0.024 * (1.0 - 0.72 * shade));
    let sky_light = (ambient(n) * (1.0 - 0.25 * shade) * (0.84 + 0.16 * mid) + bounce) * (occlusion * ss.x);
    // Grass lit from behind glows along its edges at a low sun; stone takes
    // a little grazing sheen, and the wet bank (roughness about 0.3) a
    // tighter one with the sky mirrored in it.
    let to_eye = normalize(u.eye.xyz - world);
    let behind = max(dot(-to_eye, towards), 0.0);
    let glow = u.sun.rgb * (behind * behind * behind * 0.06 * grassy * sun_seen);
    let half_way = normalize(towards + to_eye);
    let facing = max(dot(n, half_way), 0.0);
    let gloss = pow(facing, 24.0) * 0.04 * rocky + pow(facing, 60.0) * 0.10 * shore;
    let rim = 1.0 - clamp(dot(n, to_eye), 0.0, 1.0);
    var seen_sky = reflect(-to_eye, n);
    seen_sky.y = abs(seen_sky.y);
    let sheen = sky_radiance(seen_sky) * (shore * (0.02 + 0.25 * rim * rim * rim * rim * rim));
    var radiance = albedo * (sky_light + direct) + glow * albedo * 6.0 + sheen
        + u.sun.rgb * (gloss * sun_seen * terminator);

    if (!mirror) {
        radiance = mix(radiance, creek, open);
    }
    return terrain_haze(world, radiance);
}

@fragment
fn depth_only() {}

@fragment
fn fragment(in: TerrainVarying) -> @location(0) vec4<f32> {
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(normalize(in.normal)), 1.0);
    }
    return vec4<f32>(tone(terrain_shade(in.clip.xy, in.normal, in.world, in.cover, false)), 1.0);
}

/// The ground in the creek's mirror: the same shading, kept only above the
/// water's plane, so the bed under the eye's reflection never stands in
/// front of the banks, trees and sky it mirrors.
@fragment
fn mirror_fragment(in: TerrainVarying) -> @location(0) vec4<f32> {
    let colour = terrain_shade(in.clip.xy, in.normal, in.world, in.cover, true);
    return vec4<f32>(tone(colour), 1.0);
}
