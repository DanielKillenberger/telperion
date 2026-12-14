// The sky as light: the scene row's sky and the ground under it, baked into
// one small cube every lit surface reads its fill from (`ibl_diffuse`,
// `ibl_specular` in the prelude). Level nought is the scene as a mirror sees
// it; each level after it is that scene gathered through the lobe of a
// rougher surface, and the last is the cosine lobe, which is diffuse light.
// Compute passes write the faces, one dispatch a level, and only when the
// sun, the sky or the ground changed (`ibl.rs`).

@group(1) @binding(0) var bake_target: texture_storage_2d_array<rgba16float, write>;
@group(1) @binding(1) var bake_source: texture_cube<f32>;
@group(1) @binding(2) var bake_sampler: sampler;

/// The share of the ground round a tree that stands in the sun and throws
/// it back up; the rest lies in the shade of what grows on it.
const SUNLIT_GROUND = 0.6;

/// The direction through a place on a cube face, `uv` in -1..1 with v down
/// the face's rows: the faces in the order a cube texture's layers take.
fn cube_direction(face: u32, uv: vec2<f32>) -> vec3<f32> {
    switch face {
        case 0u { return vec3<f32>(1.0, -uv.y, -uv.x); }
        case 1u { return vec3<f32>(-1.0, -uv.y, uv.x); }
        case 2u { return vec3<f32>(uv.x, 1.0, uv.y); }
        case 3u { return vec3<f32>(uv.x, -1.0, -uv.y); }
        case 4u { return vec3<f32>(uv.x, -uv.y, 1.0); }
        default { return vec3<f32>(-uv.x, -uv.y, -1.0); }
    }
}

fn texel_direction(id: vec3<u32>, size: vec2<u32>) -> vec3<f32> {
    let uv = (vec2<f32>(id.xy) + 0.5) / vec2<f32>(size) * 2.0 - 1.0;
    return normalize(cube_direction(id.z, uv));
}

/// What stands round a point along a direction: the sky above the horizon,
/// a sculpted valley's own where the frame has one, and below it the ground
/// under that sky and the sun, as a matt surface throws them back. The sun's
/// disc is not in it; the key light is the sun.
fn environment(direction: vec3<f32>) -> vec3<f32> {
    if (direction.y >= 0.0) {
        return mix(sky_radiance(direction), valley_gradient(direction), u.atmosphere.w);
    }
    let sky = 0.5 * (u.sky_zenith.rgb + u.sky_horizon.rgb);
    let sun = u.sun.rgb * (max(u.sun_direction.y, 0.0) * SUNLIT_GROUND);
    return u.ground_colour.rgb * (sky + sun);
}

@compute @workgroup_size(8, 8, 1)
fn sky(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(bake_target);
    if (any(id.xy >= size)) {
        return;
    }
    let radiance = environment(texel_direction(id, size));
    textureStore(bake_target, id.xy, id.z, vec4<f32>(radiance, 1.0));
}

/// What a gather brings back: the light from above the horizon and the
/// light from below it, apart, since only the first is the sky's.
struct Gathered {
    sky: vec3<f32>,
    ground: vec3<f32>,
};

/// The sharper level gathered through a power of the cosine about `axis`,
/// its taps spread evenly over the lobe's solid angle, out to where it has
/// fallen to a hundredth.
fn gathered(axis: vec3<f32>, exponent: f32, taps: u32) -> Gathered {
    let reach = pow(0.01, 1.0 / exponent);
    // An orthonormal frame about the axis with no branch on which way it
    // leans (Duff and others, 2017).
    let s = select(-1.0, 1.0, axis.z >= 0.0);
    let a = -1.0 / (s + axis.z);
    let b = axis.x * axis.y * a;
    let tangent = vec3<f32>(1.0 + s * axis.x * axis.x * a, s * b, -s * axis.x);
    let bitangent = vec3<f32>(b, s + axis.y * axis.y * a, -axis.y);
    var sky = vec3<f32>(0.0);
    var ground = vec3<f32>(0.0);
    var total = 0.0;
    for (var i = 0u; i < taps; i++) {
        let cosine = mix(1.0, reach, (f32(i) + 0.5) / f32(taps));
        let sine = sqrt(max(1.0 - cosine * cosine, 0.0));
        let weight = pow(cosine, exponent);
        for (var j = 0u; j < taps; j++) {
            let turn = 6.2831855 * (f32(j) + 0.5) / f32(taps);
            let direction = axis * cosine
                + (tangent * cos(turn) + bitangent * sin(turn)) * sine;
            let tap = textureSampleLevel(bake_source, bake_sampler, direction, 0.0).rgb * weight;
            let above = step(0.0, direction.y);
            sky += tap * above;
            ground += tap * (1.0 - above);
            total += weight;
        }
    }
    return Gathered(sky / total, ground / total);
}

/// One level gathered from a sharper one: the lobe of a surface as rough as
/// the level's place in the chain, down to the plain cosine at full
/// roughness, which is diffuse light.
///
/// The diffuse level's sky is balanced to the light the row states. A row's
/// sun is set against a sky whose light on level ground is the mean of its
/// zenith and its horizon, which is what makes a neutral floor neutral in
/// full daylight (fn-228); the sky drawn is bluer overhead than that mean,
/// so the sky's share is scaled, a channel at a time, until a surface facing
/// straight up takes exactly it. The cube gives that light its direction and
/// no more. The ground's bounce is already of the stated sky and the sun,
/// and is left as it is.
@compute @workgroup_size(8, 8, 1)
fn gather(@builtin(global_invocation_id) id: vec3<u32>) {
    let size = textureDimensions(bake_target);
    if (any(id.xy >= size)) {
        return;
    }
    let level = f32(countTrailingZeros(SKY_FACE / size.x));
    let roughness = level / SKY_ROUGHEST;
    let alpha = roughness * roughness;
    let exponent = max(2.0 / (alpha * alpha) - 2.0, 1.0);
    let diffuse = exponent <= 1.0;
    let taps = select(12u, 16u, diffuse);
    let round = gathered(texel_direction(id, size), exponent, taps);
    var sky = round.sky;
    if (diffuse) {
        let stated = 0.5 * (u.sky_zenith.rgb + u.sky_horizon.rgb);
        let overhead = gathered(vec3<f32>(0.0, 1.0, 0.0), exponent, taps).sky;
        sky *= stated / max(overhead, vec3<f32>(1e-4));
    }
    textureStore(bake_target, id.xy, id.z, vec4<f32>(sky + round.ground, 1.0));
}
