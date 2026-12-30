// The creek over sculpted ground (fn-393): its rippled surface, the bed seen
// through it and the valley's mirrored picture on it. Composed in front of
// `forest_terrain.wgsl`, whose noise bands, pebbles and shading call it.

/// The creek's mirror (fn-393): the reduced picture of the valley seen
/// from under the water's plane, and how to read it: the frame's inverse
/// size in `x, y`, the mirror texel width multiplier (zero if absent) in `z`, and the
/// water's height in `w`.
@group(3) @binding(0) var reflection_tex: texture_2d<f32>;
@group(3) @binding(1) var reflection_sampler: sampler;
@group(3) @binding(2) var<uniform> reflection_info: vec4<f32>;

const WATER_BODY = vec3<f32>(0.025, 0.085, 0.095);
/// Amber sand and mossy stones on the bed, clear in the shallows.
const CREEK_SAND = vec3<f32>(0.200, 0.150, 0.085);
const CREEK_MOSS = vec3<f32>(0.060, 0.080, 0.036);
const FOAM = vec3<f32>(0.52, 0.54, 0.53);
/// The wooded banks and hills as low reflected rays meet them, where no
/// mirrored picture was drawn.
const BANK_MIRROR = vec3<f32>(0.034, 0.054, 0.026);

/// Gradient and Laplacian of quintic noise. Both derivatives vanish
/// across each cell edge in its normal direction, so neither the mirror
/// nor the caustics jump as the current carries a cell past a stone.
fn creek_field(p: vec2<f32>) -> vec3<f32> {
    let c = vec2<i32>(floor(p));
    let a = lattice_value(c);
    let b = lattice_value(c + vec2<i32>(1, 0));
    let d = lattice_value(c + vec2<i32>(0, 1));
    let e = lattice_value(c + vec2<i32>(1, 1));
    let f = fract(p);
    let w = f * f * f * (f * (6.0 * f - 15.0) + 10.0);
    let diff = vec2<f32>(mix(b - a, e - d, w.y), mix(d - a, e - b, w.x));
    let t = f * (1.0 - f);
    return vec3<f32>(diff * 30.0 * t * t, dot(diff, 60.0 * t * (1.0 - 2.0 * f)));
}

/// Advect successively shorter ripples through the curl of a slow eddy.
/// Each band travels at a fixed speed. Changing their weights across the
/// channel leaves pools smooth without shearing the flow as time grows.
fn terrain_ripple(place: vec2<f32>, time: f32, texel: f32, current: f32) -> vec3<f32> {
    let eddy = creek_field(place * 0.38 + vec2<f32>(1.3, time * 0.094));
    let curl = vec2<f32>(eddy.y, -eddy.x);
    let p = place + curl * (0.19 + 0.34 * current);
    let turn = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
    var basis = turn;
    var freq = 0.94;
    var slope = vec2<f32>(0.0);
    var focus = 0.0;
    var strength = (0.013 + 0.012 * select(u.wind.z, wind_at(place).z, wind_domain.z > 0.0)) * (0.53 + 1.08 * current);
    for (var i = 0; i < 5; i++) {
        let kept = terrain_pass(2.5 * texel * freq);
        if (kept <= 0.0) {
            break;
        }
        let drift = vec2<f32>(0.13 * basis[0].x, 0.28 + 0.13 * f32(i));
        let wave = creek_field(basis * (p + drift * time) * freq + vec2<f32>(3.1, 7.8));
        slope += transpose(basis) * wave.xy * (strength * kept);
        focus -= wave.z * (freq * strength * kept);
        strength *= 0.54 + 0.29 * current;
        freq *= 1.94;
        basis = turn * basis;
    }
    return vec3<f32>(slope, focus);
}

// A reflected sky hole must leave one soft spot, not four separate
// highlights. Move the binomial weights (1,4,6,4,1) with the rippled ray.
// Each linear read takes a pair of neighbours in both dimensions.
fn creek_reflection(uv: vec2f, blur: f32) -> vec3f {
    let size = vec2f(textureDimensions(reflection_tex));
    let pos = uv * size - 0.5;
    let f = fract(pos);
    let origin = floor(pos) + 0.5;
    // Pull the outer weights back into the centre pair near the shore.
    // A texel twice as wide carries four times the filter variance.
    let spread = smoothstep(0.0, 1.65, blur) / select(16.0, 64.0, reflection_info.z > 1.5);
    let left = 5.0 - 4.0 * f;
    let right = 1.0 + 4.0 * f;
    let centre = 1.0 - 6.0 * spread;
    let weights = array<vec2f,3>(left * spread, vec2f(centre), right * spread);
    let offsets = array<vec2f,3>(
        -1.0 - (1.0 - f) / left,
        (f + (4.0 - 14.0 * f) * spread) / centre,
        2.0 + f / right);
    var seen = vec3f(0.0);
    for (var y = 0; y < 3; y++) {
        for (var x = 0; x < 3; x++) {
            let p = (origin + vec2f(offsets[x].x, offsets[y].y)) / size;
            let sample = textureSampleLevel(reflection_tex, reflection_sampler, p, 0.0).rgb;
            seen += sample * (weights[x].x * weights[y].y);
        }
    }
    return seen;
}

/// What the creek mirrors along `mirrored`: the valley's own reflected
/// picture where one was drawn this frame, read at this pixel and nudged by
/// the ripples by at most 0.018 of the frame, `calm` less near the shore
/// and far off; otherwise wooded banks under the sky, as a guess.
fn terrain_mirror(clip: vec2<f32>, slope: vec2<f32>, mirrored: vec3<f32>, shade: f32,
    calm: f32, blur: f32) -> vec3<f32> {
    let woods = BANK_MIRROR * (ambient(vec3<f32>(0.0, 1.0, 0.0)) + u.sun.rgb * 0.35);
    let sky_seen = smoothstep(0.02, 0.48, mirrored.y) * (1.0 - 0.38 * shade);
    let guess = mix(woods, sky_radiance(mirrored), sky_seen);
    let screen = vec2<f32>(clip.x * reflection_info.x, 1.0 - clip.y * reflection_info.y);
    let nudge = slope * (0.115 * calm);
    let reach = length(nudge);
    let held = nudge * min(1.0, 0.018 / max(reach, 1e-6));
    let uv = clamp(screen + held, vec2<f32>(0.005), vec2<f32>(0.995));
    // Filter fine canopy gaps in the half-resolution reflection.
    // The calm edge can still take a single sharp sample.
    var seen: vec3<f32>;
    if (u.ground_colour.w != 0.0 && blur > 0.0) {
        seen = creek_reflection(uv, blur);
    } else if (blur > 0.0) {
        // Rotate the kernel off the texel grid to avoid repeating square gaps.
        let texel = vec2<f32>(blur) / vec2<f32>(textureDimensions(reflection_tex));
        let d = vec2<f32>(0.75, 0.35) * texel;
        let e = vec2<f32>(-0.35, 0.75) * texel;
        seen = 0.25 * (
            textureSampleLevel(reflection_tex, reflection_sampler, uv + d, 0.0).rgb +
            textureSampleLevel(reflection_tex, reflection_sampler, uv - d, 0.0).rgb +
            textureSampleLevel(reflection_tex, reflection_sampler, uv + e, 0.0).rgb +
            textureSampleLevel(reflection_tex, reflection_sampler, uv - e, 0.0).rgb);
    } else {
        seen = textureSampleLevel(reflection_tex, reflection_sampler, uv, 0.0).rgb;
    }
    return select(guess, seen, reflection_info.z > 0.5);
}

/// Rounded stones in displaced, staggered gravel runs. Projecting the
/// refracted ray first keeps each pebble planted when the surface moves.
fn creek_bed(place: vec2<f32>, texel: f32) -> vec3<f32> {
    let weed = terrain_band(place, 0.9, texel, vec2<f32>(-8.0, 4.0));
    let bed = mix(CREEK_SAND, CREEK_MOSS, smoothstep(0.47, 0.73, weed));
    let detail = terrain_pass(texel / 0.135);
    if (detail <= 0.0) {
        return bed;
    }
    // A stone can extend across the cell boundary. Visit the four
    // closest grid corners, with jitter + radius always less than one.
    let gravel = terrain_band(place, 0.084, texel, vec2<f32>(5.1, -11.0));
    let p = place * vec2<f32>(5.1, 4.2) + vec2<f32>(weed * 1.6, gravel * 0.26);
    var delta = vec2<f32>(0.0);
    var seed = 0.0;
    var r2 = 1.0;
    for (var i = 0; i < 4; i++) {
        let corner = floor(p) + vec2<f32>(f32(i % 2), f32(i / 2));
        let hash = bark_hash(corner);
        let jitter = (fract(vec2<f32>(hash * 17.0, hash * 43.0)) - 0.5) * 0.73;
        let radius = 0.19 + 0.43 * fract(hash * 7.0);
        let d = (p - corner - jitter) / radius;
        let dist = dot(d, d);
        if (dist < r2) {
            delta = d;
            seed = hash;
            r2 = dist;
        }
    }
    let cap = sqrt(max(0.0, 1.0 - r2));
    let sun = clamp(dot(vec3<f32>(delta.x, cap, delta.y), u.sun_direction.xyz), 0.0, 1.0);
    let colour = mix(PEBBLE, CREEK_MOSS, seed * seed) * (0.48 + 0.43 * cap + 0.45 * sun);
    let stone = (1.0 - smoothstep(0.51, 1.0, r2)) * smoothstep(0.22, 0.58, weed + 0.16 * seed);
    let sand = bed * (0.77 + 0.46 * gravel);
    return mix(bed, mix(sand, colour, stone), detail);
}

/// Optical path in metres through the water, with a procedural bed under
/// the single level surface. F0 is the air-water interface at n = 1.333.
fn terrain_water(world: vec3<f32>, clip: vec2<f32>, from_water: f32, sun_seen: f32,
    shade: f32, texel: f32) -> vec3<f32> {
    let to_eye = normalize(u.eye.xyz - world);
    let time = u.wind.w;
    let run = terrain_band(world.xz, 5.6, texel, vec2<f32>(8.3, 1.2));
    let channel = smoothstep(0.0, 4.6, -from_water);
    let riffle = smoothstep(0.34, 0.68, run + 0.15 * (channel - 0.5));
    let current = riffle * (0.64 + 0.36 * channel);
    let wave = terrain_ripple(world.xz, time, texel, current);
    // Short waves break up the reflected disc even in sheltered pools.
    // Retire the band before a ripple is too small to resolve.
    let wooded = u.ground_colour.w != 0.0;
    let wrinkles = terrain_pass(2.5 * texel / 0.115);
    var slope = wave.xy;
    if (wooded && wrinkles > 0.0) {
        let small = creek_field((world.xz + vec2f(0.043, 0.16) * time) / 0.115);
        slope += small.xy * (0.016 * wrinkles);
    }
    let n = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
    let grazing = 1.0 - clamp(dot(n, to_eye), 0.0, 1.0);
    let g2 = grazing * grazing;
    let fresnel = 0.0204 + 0.9796 * g2 * g2 * grazing;
    var mirrored = reflect(-to_eye, n);
    mirrored.y = abs(mirrored.y);
    let range_m = length(u.eye.xyz - world);
    let far = smoothstep(25.0, 160.0, range_m);
    let pool = smoothstep(0.1, 1.2, -from_water);
    let calm = select(pool, 0.46 + 0.54 * pool, wooded) * (1.0 - 0.7 * far);
    let shoal = select(0.0, 1.0 - smoothstep(0.35, 2.5, -from_water), wooded);
    var blur = smoothstep(14.0, 48.0, range_m) * smoothstep(0.45, 0.9, grazing);
    if (wooded) {
        // Wind ripples broaden the reflected ray across the open channel.
        blur = max(blur, smoothstep(0.0, 2.8, -from_water) * (1.55 + 0.61 * current));
    }
    var mirror = terrain_mirror(clip, slope, mirrored, shade, calm, blur);
    if (wooded) {
        // The brightest gaps are sky, not foliage. Hold their warmth.
        let light = dot(mirror, vec3f(0.2126, 0.7152, 0.0722));
        let canopy = 1.0 - smoothstep(0.14, 0.86, light);
        mirror = mix(mirror, vec3f(light), 0.42 * canopy) * (1.0 - 0.29 * canopy);
    }

    let depth = (min(0.22, max(-from_water, 0.0) * 0.32) + channel * (0.53 + 0.74 * run))
        * (1.0 - 0.48 * shoal);
    let ray = refract(-to_eye, n, 1.0 / 1.333);
    let path = depth / max(-ray.y, 0.45);
    let bed_place = world.xz + ray.xz * path;
    let bed = creek_bed(bed_place, texel);
    let up = vec3<f32>(0.0, 1.0, 0.0);
    let overhead = max(u.sun_direction.y, 0.0);
    // A converging bundle brightens the bed, bounded where the focus
    // would become singular. Defocused areas give some light back.
    let convergence = clamp(wave.z * min(depth * 1.35, 0.72), -0.48, 0.71);
    let caustic = 1.0 / (1.0 - convergence);
    let bed_lit = bed * (0.92 * ambient(up) + u.sun.rgb * (overhead * sun_seen * caustic));
    // Over a bed of fallen leaves the water carries tannins. The short
    // path across a shoal still shows the colour of the sand and gravel.
    let extinction = select(vec3f(2.12, 0.92, 0.79), vec3f(1.36, 1.24, 2.55), wooded);
    let through = exp(-path * extinction);
    let pigment = select(WATER_BODY, vec3f(0.033, 0.042, 0.013), wooded);
    let body = pigment * (ambient(n) + u.sun.rgb * (0.3 * sun_seen));
    let refracted = bed_lit * through + body * (vec3<f32>(1.0) - through);

    let to_sun = max(dot(mirrored, u.sun_direction.xyz), 1e-4);
    let gold = vec3<f32>(1.0, 0.9, 0.68);
    var surface: vec3f;
    if (wooded) {
        // The mirror already contains the sun. Roll off its hottest texels
        // as one colour and leave headroom for isolated, shadowed glints.
        let reflected = mirror * fresnel;
        let peak = max(reflected.r, max(reflected.g, reflected.b));
        let held = reflected / (1.0 + max(peak - 0.8, 0.0) * 0.32);
        let tight = mix(5200.0, 320.0, smoothstep(0.01, 0.16, texel));
        let glint = pow(to_sun, tight) * (tight * 0.000135) + pow(to_sun, 110.0) * 0.045;
        surface = refracted * (1.0 - fresnel) + held + u.sun.rgb * gold * (glint * sun_seen);
    } else {
        let tight = mix(2300.0, 320.0, smoothstep(0.018, 0.18, texel));
        let glint = pow(to_sun, tight) * (tight * 0.011) + pow(to_sun, 90.0) * 0.1;
        surface = mix(refracted, mirror, fresnel) + u.sun.rgb * gold * (glint * sun_seen);
    }

    // Froth only where an eddy gathers at the edge, never a line along it.
    let bank = -from_water;
    let film = smoothstep(0.0, 0.21, bank) * (1.0 - smoothstep(0.24, 0.94, bank));
    if (wooded || film <= 0.0) {
        return surface;
    }
    let swirl = world.xz + 2.7 * slope + vec2<f32>(0.0, time * 0.35);
    let eddy = terrain_fbm(swirl * vec2<f32>(1.4, 0.68), 3);
    let fleck = terrain_band(swirl, 0.096, texel, vec2<f32>(1.0, 7.0));
    let lace = 1.0 - smoothstep(0.04, 0.24, abs(fleck - 0.6));
    let froth = FOAM * (ambient(up) + u.sun.rgb * (0.55 * overhead * sun_seen + 0.1));
    let gathered = smoothstep(0.44, 0.69, eddy + 0.12 * current);
    return mix(surface, froth, film * gathered * (0.13 + 0.58 * lace * terrain_pass(texel / 0.096)));
}
