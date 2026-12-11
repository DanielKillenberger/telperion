// The creek over sculpted ground (fn-393): its rippled surface, the bed seen
// through it and the valley's mirrored picture on it. Composed in front of
// `forest_terrain.wgsl`, whose noise bands, pebbles and shading call it.

/// The creek's mirror (fn-393): the half-size picture of the valley seen
/// from under the water's plane, and how to read it: the frame's inverse
/// size in `x, y`, whether the picture was drawn this frame in `z`, and the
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

/// The slope of the creek's surface: six wavelets 1.6 to 0.21 m long, each
/// a straight train on its own fixed heading, four running downstream
/// (towards -z) and two across it on the breeze, over a fine fBm whose
/// gradient drifts with the current. A slow warp moves the place itself a
/// few centimetres to bend the crests; no heading or phase is ever taken
/// from noise, so no phase grows with distance into contour rings. A band
/// fades once its wavelength spans under a few pixels, so the far water
/// settles into a calm mirror instead of sparkling noise.
// xy = slopes, z = converging curvature of the same wave field.
fn terrain_ripple(place: vec2<f32>, time: f32, texel: f32, current: f32) -> vec3<f32> {
    let warp = vec2<f32>(
        value_noise(place * 0.31 + vec2<f32>(1.3, time * 0.07)),
        value_noise(place * 0.31 + vec2<f32>(-4.1, 2.6 - time * 0.05)),
    ) - 0.5;
    // Two streams slide past each other. Blend amplitudes, never the
    // coefficient of time in a phase (that would wind up at the banks).
    let p = place + warp * (0.24 + 0.29 * current);
    var focus = 0.0;
    let steepness = (0.022 + 0.026 * u.wind.z) * 0.62;
    let headings = array<f32, 6>(-0.34, 0.27, -1.02, 0.86, 1.62, -0.58);
    let lengths = array<f32, 6>(1.6, 1.05, 0.72, 0.47, 0.31, 0.21);
    let shares = array<f32, 6>(1.0, 0.85, 0.7, 0.58, 0.46, 0.36);
    var slope = vec2<f32>(0.0);
    for (var i = 0; i < 6; i++) {
        let heading = headings[i];
        let dir = vec2<f32>(sin(heading), -cos(heading));
        let k = 6.2831853 / lengths[i];
        // Deep-water dispersion, carried on by the current where a train
        // runs with it.
        let omega = sqrt(9.81 * k) + 0.55 * k * max(cos(heading), 0.0);
        let phase = k * dot(dir, p) - omega * time + f32(i) * 1.7;
        let kept = terrain_pass(2.3 * texel / lengths[i]);
        let fast = select(1.0 - current, current, i < 4);
        let amplitude = steepness * shares[i] * kept * (0.52 + 0.75 * fast);
        slope += dir * (amplitude * cos(phase));
        focus += amplitude * k * sin(phase);
    }
    let scale = 0.38;
    let kept = terrain_pass(4.0 * texel / scale);
    if (kept > 0.0) {
        let q = (p + vec2<f32>(0.08, 0.55) * time) / scale;
        let e = 0.12;
        let h0 = terrain_fbm(q, 3);
        let hx = terrain_fbm(q + vec2<f32>(e, 0.0), 3);
        let hz = terrain_fbm(q + vec2<f32>(0.0, e), 3);
        let strength = (0.0045 + 0.004 * u.wind.z) * kept / (e * scale);
        slope += vec2<f32>(hx - h0, hz - h0) * strength;
    }
    return vec3<f32>(slope, focus);
}

/// Back from the tone curve to radiance, for the mirror's picture, which was
/// drawn through `tone`: the curve's quadratic solved for its input, held
/// short of white where the curve flattens out.
fn terrain_untone(display: vec3<f32>) -> vec3<f32> {
    let y = clamp(display, vec3<f32>(0.0), vec3<f32>(0.985));
    let a = 2.43 * y - 2.51;
    let b = 0.59 * y - 0.03;
    let c = 0.14 * y;
    let root = sqrt(max(b * b - 4.0 * a * c, vec3<f32>(0.0)));
    return ((-b - root) / (2.0 * a)) / 0.6;
}

/// What the creek mirrors along `mirrored`: the valley's own reflected
/// picture where one was drawn this frame, read at this pixel and nudged by
/// the ripples by at most 0.018 of the frame, `calm` less near the shore
/// and far off; otherwise wooded banks under the sky, as a guess.
fn terrain_mirror(clip: vec2<f32>, slope: vec2<f32>, mirrored: vec3<f32>, shade: f32,
    calm: f32) -> vec3<f32> {
    let woods = BANK_MIRROR * (ambient(vec3<f32>(0.0, 1.0, 0.0)) + u.sun.rgb * 0.35);
    let sky_seen = smoothstep(0.02, 0.48, mirrored.y) * (1.0 - 0.38 * shade);
    let guess = mix(woods, sky_radiance(mirrored), sky_seen);
    let screen = vec2<f32>(clip.x * reflection_info.x, 1.0 - clip.y * reflection_info.y);
    let nudge = slope * (0.115 * calm);
    let reach = length(nudge);
    let held = nudge * min(1.0, 0.018 / max(reach, 1e-6));
    let uv = clamp(screen + held, vec2<f32>(0.005), vec2<f32>(0.995));
    let seen = textureSampleLevel(reflection_tex, reflection_sampler, uv, 0.0).rgb;
    return select(guess, terrain_untone(seen), reflection_info.z > 0.5);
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
    let current = smoothstep(0.0, 1.0, 0.72 * channel + 0.55 * run);
    let wave = terrain_ripple(world.xz, time, texel, current);
    let slope = wave.xy;
    let n = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
    let grazing = 1.0 - clamp(dot(n, to_eye), 0.0, 1.0);
    let g2 = grazing * grazing;
    let fresnel = 0.0204 + 0.9796 * g2 * g2 * grazing;
    var mirrored = reflect(-to_eye, n);
    mirrored.y = abs(mirrored.y);
    let far = smoothstep(25.0, 160.0, length(u.eye.xyz - world));
    let calm = smoothstep(0.1, 1.2, -from_water) * (1.0 - 0.7 * far);
    let mirror = terrain_mirror(clip, slope, mirrored, shade, calm);

    let depth = min(0.22, max(-from_water, 0.0) * 0.32) + channel * (0.53 + 0.74 * run);
    let ray = refract(-to_eye, n, 1.0 / 1.333);
    let path = depth / max(-ray.y, 0.45);
    let bed_place = world.xz + ray.xz * path;
    let bed = creek_bed(bed_place, texel);
    let up = vec3<f32>(0.0, 1.0, 0.0);
    let overhead = max(u.sun_direction.y, 0.0);
    // A converging bundle brightens the bed, bounded where the focus
    // would become singular. Defocused areas give some light back.
    let convergence = clamp(wave.z * depth * 0.68, -0.55, 0.62);
    let caustic = 1.0 / (1.0 - convergence);
    let bed_lit = bed * (0.92 * ambient(up) + u.sun.rgb * (overhead * sun_seen * caustic));
    let through = exp(-path * vec3<f32>(2.12, 0.92, 0.79));
    let body = WATER_BODY * (ambient(n) + u.sun.rgb * (0.3 * sun_seen));
    let refracted = bed_lit * through + body * (vec3<f32>(1.0) - through);

    let to_sun = max(dot(mirrored, u.sun_direction.xyz), 1e-4);
    let tight = mix(1450.0, 290.0, smoothstep(0.018, 0.18, texel));
    let glint = pow(to_sun, tight) * (tight * 0.011) + pow(to_sun, 90.0) * 0.1;
    let gold = vec3<f32>(1.0, 0.9, 0.68);
    let surface = mix(refracted, mirror, fresnel) + u.sun.rgb * gold * (glint * sun_seen);

    // Froth only where an eddy gathers at the edge, never a line along it.
    let film = smoothstep(0.0, 0.1, -from_water) * (1.0 - smoothstep(0.1, 0.45, -from_water));
    if (film <= 0.0) {
        return surface;
    }
    let swirl = world.xz + 1.7 * slope + vec2<f32>(0.0, time * 0.35);
    let eddy = terrain_fbm(swirl * vec2<f32>(1.4, 0.68), 3);
    let fleck = smoothstep(0.45, 0.8, terrain_band(world.xz + vec2<f32>(0.0, time * 0.35),
        0.12, texel, vec2<f32>(1.0, 7.0)));
    let froth = FOAM * (ambient(up) + u.sun.rgb * (0.55 * overhead * sun_seen + 0.1));
    return mix(surface, froth, film * smoothstep(0.54, 0.74, eddy) * (0.24 + 0.76 * fleck) * 0.61);
}
