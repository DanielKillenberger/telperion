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

// A grazing pixel on the bank can be eight times longer than wide.
// Average four strips along its long axis, retaining detail across it.
// Use the axes of the projected footprint so a camera turn cannot flip
// the taps between the two screen derivatives.
fn ground_grain(place: vec2f, dx: vec2f, dy: vec2f, scale: f32, offset: vec2f) -> f32 {
    let axes = vec2f(dx.x * dx.x + dy.x * dy.x, dx.y * dx.y + dy.y * dy.y);
    let skew = dx.x * dx.y + dy.x * dy.y;
    let span = length(vec2f(axes.x - axes.y, 2.0 * skew));
    let major = 0.5 * (axes.x + axes.y + span);
    let minor = max(0.0, major - span);
    let width = sqrt(max(minor, major / 16.0));
    let kept = terrain_pass(width / scale);
    if (kept <= 0.0) { return 0.5; }
    let axis = select(vec2f(skew, major - axes.x), vec2f(major - axes.y, skew), axes.x > axes.y);
    let step = axis * (sqrt(span / max(dot(axis, axis), 1e-24)) * 0.125 / scale);
    let p = place / scale + offset;
    let n = (value_noise(p - 3.0 * step) + value_noise(p - step)
        + value_noise(p + step) + value_noise(p + 3.0 * step)) * 0.25;
    return mix(0.5, n, kept);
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
        wander = 2.6 * (terrain_fbm(place * vec2<f32>(0.2, 0.08) + vec2<f32>(3.1, 7.7), 3) - 0.5)
            + 0.6 * (value_noise(place * vec2<f32>(0.9, 0.45) + vec2<f32>(-4.0, 2.0)) - 0.5);
        if (u.ground_colour.w != 0.0) {
            wander += 0.31 * (terrain_band(place, 0.14, texel, vec2f(4.8, 3.1)) - 0.5);
        }
        wander *= water_band;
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
    let map_sun = floor_sunlight(world, n_geo);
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

    let grassy = smoothstep(0.20, 0.64, cover.y + 0.26 * (broad - 0.5))
        * (1.0 - smoothstep(0.1, 0.6, shade));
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

    // Damp hollows hold moss, the drier patches gather leaf fragments and
    // twigs. Share the tree floor's scatter, at twice the fragment size.
    let to_eye = normalize(u.eye.xyz - world);
    var tilt = vec2f(0);
    // Flood debris stays under the canopy. On open, gentle banks grass
    // can grow right to the wet gravel.
    let shelter = smoothstep(0.0, 0.05, shade);
    let bank = 1.0 - smoothstep(1.6, 4.8, from_water + tufts);
    let debris = bank * shelter * (0.54 + 0.46 * smoothstep(0.13, 0.41, gathered));
    let woods = max(smoothstep(0.06, 0.42, gathered), debris) * (1.0 - rocky) * (1.0 - deep_wood)
        * (1.0 - trodden) * smoothstep(0.06, 0.84, from_water);
    if (woods > 0.0) {
        // Beyond a four-to-one footprint the four strips can no longer
        // resolve the long axis. Keep the broad moss patches and let the
        // fine relief settle to its mean before it becomes streaks.
        let detail = select(1.0, smoothstep(0.075, 0.25, abs(dot(n_geo, to_eye))), u.ground_colour.w != 0.0);
        let pores = mix(0.5, ground_grain(place, dx.xz, dy.xz, 0.018, vec2f(3.9, 1.7)), detail);
        let crumbs = mix(0.5, ground_grain(place, dx.xz, dy.xz, 0.047, vec2f(-8.5, 4.1)), detail);
        let fleck = mix(0.5, grit, detail);
        let hollow = terrain_band(place, 1.1, texel, vec2f(-3.1, 8.4));
        let tuft = hollow * 0.48 + fine * 0.17 + fleck * 0.16 + crumbs * 0.19 + bank * 0.035;
        let softness = 0.038 + 0.12 * smoothstep(0.025, 0.15, texel);
        let damp = smoothstep(0.51 - softness, 0.51 + softness, tuft);
        let earth = mix(SOIL, HUMUS, fleck) * (0.29 + 0.55 * fine + 0.23 * crumbs);
        let moss = mix(vec3f(0.014, 0.021, 0.010), MOSS_DEEP, smoothstep(0.28, 0.71, crumbs));
        albedo = mix(albedo, mix(earth, moss, damp), woods);
        let gather = woods * detail * (0.37 + 0.72 * patches) * (1.0 - 0.83 * damp);
        let drift = vec2f(tufts, fine - 0.5) * 0.08;
        let bed = fallen_litter((place + drift) * 0.5, texel * 0.5, gather, grit, fine,
            ROOT_LITTER * 0.65, vec3f(0.21, 0.112, 0.048), SOIL * 0.48, 0.48);
        albedo = mix(albedo, bed.albedo, bed.coverage);
        albedo *= 1.0 + woods * (1.16 * (pores - 0.5) + 0.56 * (crumbs - 0.5)
            - 0.48 * damp * (1.0 - damp));
        tilt = bed.tilt + woods * 0.82 * (vec2f(crumbs, pores) - 0.5);
    }

    // The gravel runs out in tongues of wet sand between patches of litter.
    let up_shore = from_water + 0.57 * (fine - 0.5) + 0.32 * (grit - 0.5);
    let width = mix(0.42, 1.28, max(shelter, smoothstep(0.035, 0.16, steep)));
    let shore = select(1.0 - smoothstep(0.10, width, up_shore), 0.0, cover.x <= 0.0);
    var film = 0.0;
    if (shore > 0.0) {
        let grain = ground_grain(place, dx.xz, dy.xz, 0.027, vec2f(5.2, -1.3));
        let gravel = creek_bed(place, texel);
        let sand = mix(SOIL, gravel, smoothstep(0.28, 0.74, grit + 0.22 * grain));
        let damp = 1.0 - smoothstep(0.0, 0.61, up_shore + (grain - 0.5) * 0.38);
        albedo = mix(albedo, sand * (0.12 + 0.49 * grain + 0.18 * fine) * (1.0 - 0.225 * damp), shore);
        tilt += shore * 0.72 * (vec2f(grain, grit) - 0.5);
        film = shore * damp * (0.24 + 0.76 * smoothstep(0.22, 0.78, grain));
    }

    let surface = terrain_bumped(n_geo, place, texel, rocky, trodden * (1.0 - shore));
    let n = normalize(surface + vec3f(tilt.x, 0.0, tilt.y) * 0.65);

    // Golden sun, cool sky fill grounded by interlocking canopy & root AO,
    // and warm sunlit valley bounce suppressed beneath dense groves.
    let towards = u.sun_direction.xyz;
    let terminator = smoothstep(-0.05, 0.12, dot(n_geo, towards));
    let grove_ao = 1.0 - 0.29 * smoothstep(0.03, 0.53, gathered);
    let occlusion = grove_ao * (1.0 - 0.19 * root);
    let direct = u.sun.rgb * max(dot(n, towards), 0.0) * terminator * sun_seen * (1.0 - 0.13 * root);
    let bounce = u.sun.rgb * vec3<f32>(1.0, 0.82, 0.6) * (0.024 * (1.0 - 0.72 * shade));
    let contact = mix(1.0, ss.x, abs(u.ground_colour.w) * max(woods, shore));
    let sky_light = (ambient(n) * (1.0 - 0.25 * shade) * (0.84 + 0.16 * mid) + bounce) * (occlusion * ss.x * contact)
        + bank_fill(world, n, ss.x) * (occlusion * max(woods, shore));
    // Grass lit from behind glows along its edges at a low sun; stone takes
    // a little grazing sheen, and the wet bank (roughness about 0.3) a
    // tighter one with the sky mirrored in it.
    let behind = max(dot(-to_eye, towards), 0.0);
    let glow = u.sun.rgb * (behind * behind * behind * 0.06 * grassy * sun_seen * (1.0 - bank));
    let half_way = normalize(towards + to_eye);
    let facing = max(dot(n, half_way), 0.0);
    let gloss = pow(facing, 24.0) * 0.04 * rocky + pow(facing, 60.0) * 0.034 * film;
    let rim = 1.0 - clamp(dot(n, to_eye), 0.0, 1.0);
    var seen_sky = reflect(-to_eye, n);
    seen_sky.y = abs(seen_sky.y);
    let sheen = sky_radiance(seen_sky) * (film * (0.007 + 0.065 * rim * rim * rim * rim * rim));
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
