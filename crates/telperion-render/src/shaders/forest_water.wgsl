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
fn terrain_ripple(place: vec2<f32>, time: f32, texel: f32) -> vec2<f32> {
    let warp = vec2<f32>(
        value_noise(place * 0.31 + vec2<f32>(1.3, time * 0.07)),
        value_noise(place * 0.31 + vec2<f32>(-4.1, 2.6 - time * 0.05)),
    ) - 0.5;
    let p = place + warp * 0.22;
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
        let kept = terrain_pass(4.0 * texel / lengths[i]);
        slope += dir * (steepness * shares[i] * kept * cos(phase));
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
    return slope;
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
    let nudge = slope * (0.16 * calm);
    let reach = length(nudge);
    let held = nudge * min(1.0, 0.018 / max(reach, 1e-6));
    let uv = clamp(screen + held, vec2<f32>(0.005), vec2<f32>(0.995));
    let seen = textureSampleLevel(reflection_tex, reflection_sampler, uv, 0.0).rgb;
    return select(guess, terrain_untone(seen), reflection_info.z > 0.5);
}

/// The creek's open surface. Under it the bed - sand and mossy pebbles,
/// wavering with the surface - shows clear in the shallows and is absorbed
/// toward a deep emerald teal across the channel; Schlick's Fresnel (F0
/// 0.025) hands grazing views to the mirror, less of them in the clear
/// shallows. Light focused by the ripples dapples the bed, froth breaks
/// white only where eddies gather at the wetted stones, and on top lies the
/// sun's tight golden glint.
fn terrain_water(world: vec3<f32>, clip: vec2<f32>, from_water: f32, sun_seen: f32,
    shade: f32, texel: f32) -> vec3<f32> {
    let to_eye = normalize(u.eye.xyz - world);
    let time = u.wind.w;
    let slope = terrain_ripple(world.xz, time, texel);
    let n = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));
    let grazing = 1.0 - clamp(dot(n, to_eye), 0.0, 1.0);
    let g2 = grazing * grazing;
    let shallow = smoothstep(0.0, 1.0, -from_water);
    let fresnel = (0.025 + 0.975 * g2 * g2 * grazing) * (0.45 + 0.55 * shallow);
    var mirrored = reflect(-to_eye, n);
    mirrored.y = abs(mirrored.y);
    let far = smoothstep(25.0, 160.0, length(u.eye.xyz - world));
    let calm = smoothstep(0.1, 1.2, -from_water) * (1.0 - 0.7 * far);
    let mirror = terrain_mirror(clip, slope, mirrored, shade, calm);

    let depth = clamp(-from_water * 0.35, 0.0, 1.0);
    let bed_place = world.xz + slope * (6.0 * depth + 0.4);
    let stones = terrain_band(bed_place, 0.2, texel, vec2<f32>(5.0, -3.0));
    let weed = terrain_band(bed_place, 0.9, texel, vec2<f32>(-8.0, 4.0));
    var bed = mix(CREEK_SAND, PEBBLE * 0.8, smoothstep(0.45, 0.7, stones));
    bed = mix(bed, CREEK_MOSS, smoothstep(0.5, 0.75, weed) * 0.7);
    let up = vec3<f32>(0.0, 1.0, 0.0);
    let overhead = max(u.sun_direction.y, 0.0);
    let net = abs(value_noise(bed_place * 1.7 + vec2<f32>(0.0, time * 0.4))
        - value_noise(bed_place * 1.7 + vec2<f32>(3.7, -time * 0.3)));
    let dapple = (1.0 - smoothstep(0.0, 0.12, net)) * terrain_pass(texel / 0.6) * (1.0 - depth);
    let bed_lit = bed * (0.8 * ambient(up)
        + u.sun.rgb * (overhead * sun_seen * (1.0 + 0.6 * dapple)));
    let through = exp(-depth * vec3<f32>(2.4, 0.95, 0.85));
    let body = WATER_BODY * (ambient(n) + u.sun.rgb * (0.3 * sun_seen));
    let refracted = bed_lit * through + body * (vec3<f32>(1.0) - through);

    let to_sun = max(dot(mirrored, u.sun_direction.xyz), 1e-4);
    let glint = pow(to_sun, 1400.0) * 16.0 + pow(to_sun, 90.0) * 0.1;
    let gold = vec3<f32>(1.0, 0.9, 0.68);
    let surface = mix(refracted, mirror, fresnel) + u.sun.rgb * gold * (glint * sun_seen);

    // Froth only where an eddy gathers at the edge, never a line along it.
    let film = smoothstep(0.0, 0.1, -from_water) * (1.0 - smoothstep(0.1, 0.45, -from_water));
    let eddy = terrain_fbm(world.xz * vec2<f32>(0.9, 0.35) + vec2<f32>(0.0, time * 0.45), 3);
    let fleck = smoothstep(0.45, 0.8, terrain_band(world.xz + vec2<f32>(0.0, time * 0.35),
        0.12, texel, vec2<f32>(1.0, 7.0)));
    let froth = FOAM * (ambient(up) + u.sun.rgb * (0.55 * overhead * sun_seen + 0.1));
    return mix(surface, froth, film * smoothstep(0.6, 0.78, eddy) * (0.4 + 0.6 * fleck) * 0.4);
}
