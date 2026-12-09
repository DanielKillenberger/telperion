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
// grown from world-space noise at several scales and lit by the same sun,
// shadow map, sky, haze and tone curve as the trees standing on it.

struct TerrainVarying {
    @builtin(position) clip: vec4<f32>,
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

// Linear albedos. Grass and moss are dark the way living cover is; the
// warmth comes from the sun, not from the paint.
const GRASS_LUSH = vec3<f32>(0.030, 0.072, 0.014);
const GRASS_OLIVE = vec3<f32>(0.068, 0.088, 0.024);
const GRASS_DRY = vec3<f32>(0.165, 0.130, 0.052);
const SOIL = vec3<f32>(0.040, 0.032, 0.020);
const HUMUS = vec3<f32>(0.066, 0.050, 0.030);
const MOSS = vec3<f32>(0.030, 0.064, 0.018);
const MOSS_DEEP = vec3<f32>(0.020, 0.044, 0.014);
const FAR_WOOD = vec3<f32>(0.016, 0.034, 0.014);
const ROCK_GREY = vec3<f32>(0.140, 0.145, 0.150);
const ROCK_LICHEN = vec3<f32>(0.165, 0.162, 0.150);
const PATH_EARTH = vec3<f32>(0.205, 0.140, 0.078);
const PEBBLE = vec3<f32>(0.170, 0.160, 0.145);
const WET_STONE = vec3<f32>(0.034, 0.032, 0.028);
const WATER_BODY = vec3<f32>(0.025, 0.085, 0.095);
/// The wooded banks and hills as low reflected rays meet them.
const BANK_MIRROR = vec3<f32>(0.020, 0.040, 0.018);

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

/// The comparison taps the forest's wood takes: four rotated hardware taps
/// across the filter radius, or one where the map is wide.
fn terrain_tap(uv: vec2<f32>, z: f32) -> f32 {
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
        return 1.0;
    }
    return textureSampleCompareLevel(shadow_map, shadow_sampler, uv, z);
}

fn terrain_sunlight(world: vec3<f32>, normal: vec3<f32>) -> f32 {
    let receiver = world + normal * u.shadow_offset.x;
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

/// The trees' aerial haze, so a ridge and the trees on it fade alike.
fn terrain_haze(world: vec3<f32>, radiance: vec3<f32>) -> vec3<f32> {
    let reach = u.atmosphere.y;
    if (reach <= 0.0) {
        return radiance;
    }
    let delta = world - u.eye.xyz;
    let beyond = max(length(delta) - 60.0, 0.0);
    let factor = (1.0 - exp(-beyond / max(reach * 2.0, 1.0))) * 0.72;
    let across = vec3<f32>(delta.x, 0.0, delta.z);
    return mix(radiance, sky_radiance(across / max(length(across), 1e-6)), factor);
}

/// The slope of the creek's surface: three octaves of short wavelets, about
/// 1.1, 0.55 and 0.28 m long, each a train running downstream (towards -z)
/// a little off the others' heading, its crests bent by slow noise so no
/// train runs straight. Slopes are analytic; an octave fades out once its
/// wavelength spans under a few pixels, so the far water settles into a
/// calm mirror instead of sparkling noise.
fn terrain_ripple(place: vec2<f32>, time: f32, texel: f32) -> vec2<f32> {
    let bend = 3.2 * value_noise(place * vec2<f32>(0.42, 0.18) + vec2<f32>(0.0, time * 0.28));
    let steepness = 0.022 + 0.026 * u.wind.z;
    var slope = vec2<f32>(0.0);
    var wavelength = 1.15;
    let angles = array<f32, 3>(-0.95, 0.22, 1.18);
    for (var i = 0; i < 3; i++) {
        let f = f32(i);
        let heading = angles[i] + 0.32 * bend;
        let dir = vec2<f32>(sin(heading), -cos(heading));
        let k = 6.2831853 / wavelength;
        // Deep-water dispersion: shorter wavelets run slower, on a current.
        let omega = sqrt(9.81 * k) + 0.55 * k;
        let phase = k * dot(dir, place) - omega * time + bend * (1.0 + f * 0.7);
        let kept = terrain_pass(4.0 * texel / wavelength);
        slope += dir * (steepness * pow(0.76, f) * kept * cos(phase));
        wavelength *= 0.52;
    }
    return slope;
}

/// The creek's open surface: light that enters is absorbed toward a deep
/// clear teal, and Schlick's Fresnel (F0 0.02) hands steep views to that
/// body and grazing ones to the mirror. Low mirrored rays meet the wooded
/// banks; higher ones the sky. On top, the sun's tight golden glint.
fn terrain_water(world: vec3<f32>, sun_seen: f32, shade: f32, texel: f32) -> vec3<f32> {
    let to_eye = normalize(u.eye.xyz - world);
    let slope = terrain_ripple(world.xz, u.wind.w, texel);
    let n = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
    let grazing = 1.0 - clamp(dot(n, to_eye), 0.0, 1.0);
    let g2 = grazing * grazing;
    let fresnel = 0.02 + 0.98 * g2 * g2 * grazing;
    var mirrored = reflect(-to_eye, n);
    mirrored.y = abs(mirrored.y);
    let woods = BANK_MIRROR * (ambient(vec3<f32>(0.0, 1.0, 0.0)) + u.sun.rgb * 0.35);
    let sky_seen = smoothstep(0.02, 0.48, mirrored.y) * (1.0 - 0.38 * shade);
    let mirror = mix(woods, sky_radiance(mirrored), sky_seen);
    let body = WATER_BODY * (ambient(n) + u.sun.rgb * (0.3 * sun_seen));
    let to_sun = max(dot(mirrored, u.sun_direction.xyz), 1e-4);
    let glint = pow(to_sun, 1400.0) * 16.0 + pow(to_sun, 90.0) * 0.1;
    let gold = vec3<f32>(1.0, 0.9, 0.68);
    return mix(body, mirror, fresnel) + u.sun.rgb * gold * (glint * sun_seen);
}

@fragment
fn fragment(in: TerrainVarying) -> @location(0) vec4<f32> {
    let n_geo = normalize(in.normal);
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(n_geo), 1.0);
    }
    let place = in.world.xz;
    let dx = dpdx(in.world);
    let dy = dpdy(in.world);
    let texel = max(max(length(dx), length(dy)), 1e-4);
    let cover = clamp(in.cover, vec4<f32>(0.0), vec4<f32>(1.0));
    let shade = cover.w;
    let steep = 1.0 - n_geo.y;

    // Tens of metres, metres, then a few centimetres: patches, tufts, grit.
    let broad = terrain_fbm(place / 27.0, 3);
    let patches = terrain_fbm(place / 9.0 + vec2<f32>(31.0, -17.0), 2);
    let mid = terrain_band(place, 2.4, texel, vec2<f32>(11.0, -7.0));
    let fine = terrain_band(place, 0.42, texel, vec2<f32>(-3.0, 5.0));
    let grit = terrain_band(place, 0.11, texel, vec2<f32>(7.0, 2.0));

    // Signed distance from the waterline, decoded from cover.x (0.5 = edge,
    // +-6 m full span). Noise wobble is gated to the transition band so
    // cover.x == 0.0 is always strictly dry land and 1.0 always open water.
    let water_band = smoothstep(0.0, 0.15, cover.x) * smoothstep(1.0, 0.85, cover.x);
    let wander = (2.6 * (terrain_fbm(place * vec2<f32>(0.2, 0.08) + vec2<f32>(3.1, 7.7), 3) - 0.5)
        + 0.6 * (value_noise(place * vec2<f32>(0.9, 0.45) + vec2<f32>(-4.0, 2.0)) - 0.5))
        * water_band;
    let from_water = (0.5 - cover.x) * 12.0 + wander;
    let edge = max(fwidth(from_water), 0.02);
    let open = select(
        select(1.0 - smoothstep(-edge, edge, from_water), 1.0, cover.x >= 1.0),
        0.0,
        cover.x <= 0.0,
    );

    // Signed distance from the path edge, decoded from cover.z (0.5 = edge,
    // +-3 m full span). Scuff wobble is gated to the transition band so
    // cover.z == 0.0 is strictly off-path and 1.0 is full path.
    let path_band = smoothstep(0.0, 0.15, cover.z) * smoothstep(1.0, 0.85, cover.z);
    let wobble = (0.55 * (terrain_fbm(place * vec2<f32>(0.3, 0.12) + vec2<f32>(9.0, 1.0), 2) - 0.5)
        + 0.30 * (mid - 0.5))
        * path_band;
    let from_path = (0.5 - cover.z) * 6.0 + wobble;
    let scuff = 0.22 + fwidth(from_path);
    let trodden = select(
        select(1.0 - smoothstep(-scuff, scuff, from_path), 1.0, cover.z >= 1.0),
        0.0,
        cover.z <= 0.0,
    );

    // Meadow grass: lush and olive in broad drifts, warm dry patches where
    // the sun lies longest, tufted at the metre and grained below it.
    var grass = mix(GRASS_LUSH, GRASS_OLIVE, smoothstep(0.3, 0.72, broad));
    grass = mix(grass, GRASS_DRY, smoothstep(0.56, 0.8, patches) * 0.75 * cover.y);
    grass *= (0.62 + 0.7 * fine) * (0.85 + 0.3 * grit);

    // Woodland floor: mostly moss, deep where trunks stand close, opening
    // in dappled patches onto warm humus over dark soil.
    let humus = mix(SOIL, HUMUS, smoothstep(0.3, 0.7, mid * 0.6 + broad * 0.4));
    var floor_tone = mix(MOSS, MOSS_DEEP, shade * 0.7);
    floor_tone = mix(floor_tone, humus, smoothstep(0.55, 0.78, patches) * (0.75 - 0.35 * shade));
    floor_tone *= (0.72 + 0.56 * fine) * (0.85 + 0.3 * grit);

    let grassy = smoothstep(0.18, 0.62, cover.y + 0.3 * (broad - 0.5)) * (1.0 - 0.6 * shade);
    var albedo = mix(floor_tone, grass, grassy);

    // Deep woodland paint driven purely by cover.y and cover.w: heavy canopy
    // shade with no meadow reads as unbroken woodland mottled by stand scale.
    let deep_wood = (1.0 - cover.y) * smoothstep(0.55, 0.95, shade);
    albedo = mix(albedo, FAR_WOOD * (0.7 + 0.6 * broad) * (0.8 + 0.4 * patches), deep_wood);

    // Weathered grey stone only where the slope is truly steep: strata
    // banded by height, lichen and moss in the crevices facing the sky.
    let strata = value_noise(vec2<f32>(in.world.y / 1.3 + mid * 1.6, 0.5));
    var rock = mix(ROCK_GREY, ROCK_LICHEN, strata) * (0.7 + 0.55 * fine);
    rock = mix(rock, MOSS, smoothstep(0.55, 0.8, patches) * 0.6 * smoothstep(0.5, 0.8, n_geo.y));
    let rocky = smoothstep(0.2, 0.38, steep + 0.12 * (mid - 0.5));
    albedo = mix(albedo, rock, rocky);

    // The trodden path: packed ochre earth with pale pebbles through it.
    let pebbles = smoothstep(0.7, 0.8, terrain_band(place, 0.16, texel, vec2<f32>(2.0, 9.0)));
    let earth = mix(PATH_EARTH * (0.8 + 0.4 * grit), PEBBLE, pebbles * 0.6);
    albedo = mix(albedo, earth, trodden * (1.0 - rocky));

    // The wet shore: dark stones at the waterline drying to pale pebbles
    // over the 1.4 m above it. Strictly zero when cover.x == 0.0.
    let up_shore = from_water + 0.3 * (fine - 0.5);
    let shore = select(1.0 - smoothstep(0.6, 1.4, up_shore), 0.0, cover.x <= 0.0);
    let dry = smoothstep(0.1, 1.2, up_shore) * smoothstep(0.55, 0.78, fine);
    let stones = mix(WET_STONE, PEBBLE * 0.6, dry);
    albedo = mix(albedo, stones * (0.8 + 0.4 * grit), shore);

    // Relief below the mesh: tufts and grit, more where there is stone.
    let relief = 0.04 * fine + 0.012 * grit + rocky * 0.22 * mid;
    let n = relief_normal(n_geo, in.world, dx, dy, dpdx(relief), dpdy(relief));

    let sun_seen = terrain_sunlight(in.world, n_geo);
    let towards = u.sun_direction.xyz;
    let terminator = smoothstep(-0.05, 0.12, dot(n_geo, towards));
    let direct = u.sun.rgb * max(dot(n, towards), 0.0) * terminator * sun_seen;
    let sky_light = ambient(n) * (1.0 - 0.35 * shade) * (0.75 + 0.25 * mid);
    // Grass lit from behind glows along its edges at a low sun.
    let to_eye = normalize(u.eye.xyz - in.world);
    let behind = max(dot(-to_eye, towards), 0.0);
    let glow = u.sun.rgb * (behind * behind * behind * 0.06 * grassy * sun_seen);
    var radiance = albedo * (sky_light + direct) + glow * albedo * 6.0;

    if (open > 0.0) {
        radiance = mix(radiance, terrain_water(in.world, sun_seen, shade, texel), open);
    }
    return vec4<f32>(tone(terrain_haze(in.world, radiance)), 1.0);
}
