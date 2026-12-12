// Integral of smoothstep, including its constant tails.
fn bark_step_integral(t: f32) -> f32 {
    let x = clamp(t, 0.0, 1.0);
    return x * x * x * (1.0 - 0.5 * x) + max(t - 1.0, 0.0);
}

// A mark of unit half-length with a rim `rim` wide, averaged over a box of
// `width` about `x`, both in the mark's own half-lengths: the exact box
// integral of the mark's own profile, so a dash or a strip leaves the
// picture by that averaging alone and reads wider and fainter, never gone.
fn bark_span(x: f32, width: f32, rim: f32) -> f32 {
    let r = max(rim, 0.001);
    if (width < 0.001) {
        return smoothstep(-1.0 - r, -1.0 + r, x) * (1.0 - smoothstep(1.0 - r, 1.0 + r, x));
    }
    let high = x + 0.5 * width;
    let low = x - 0.5 * width;
    let rise = bark_step_integral((high + 1.0 + r) / (2.0 * r)) - bark_step_integral((low + 1.0 + r) / (2.0 * r));
    let fall = bark_step_integral((high - 1.0 + r) / (2.0 * r)) - bark_step_integral((low - 1.0 + r) / (2.0 * r));
    return 2.0 * r * (rise - fall) / width;
}

fn bark_edge(low: f32, high: f32, at: f32, footprint: f32) -> f32 {
    let span = high - low;
    // The intrinsic cubic edge has derivative variance span^2/20. A pixel
    // box has variance footprint^2/12; add only the missing variance. This
    // keeps already-resolved profiles exactly as authored, including near.
    let width = sqrt(max(footprint * footprint - 0.6 * span * span, 0.0)) / span;
    if (width < 0.001) { return smoothstep(low, high, at); }
    let t = (at - low) / span;
    return (bark_step_integral(t + 0.5 * width)
        - bark_step_integral(t - 0.5 * width)) / width;
}

// Two projections keep the circular seam out of texture derivatives. The
// flatter projection gives way to the other before it folds back on itself.
struct BarkSample { normal: vec3f, height: f32, cavity: f32, detail: vec4f }

fn bark_relief(radius: f32, ridge: f32) -> f32 {
    // Thin shoots carry pigment, but no projecting ridges. Mature relief
    // continues to deepen as the girth grows beyond the initial transition.
    let ratio = radius / max(ridge, 0.0001);
    return smoothstep(0.0, 0.0001, ridge) * smoothstep(1.0, 2.5, ratio)
        * (0.72 + 0.28 * smoothstep(2.5, 20.0, ratio));
}

// Integrate the two diffuse hemispheres and let the shaded side see
// skylight from the horizon and sunlight scattered by leaves and ground.
fn wood_ambient(n: vec3f, occlusion: f32, leaf: vec3f, direct: f32) -> vec3f {
    let sky = 0.5 * (u.sky_zenith.rgb + u.sky_horizon.rgb);
    let up = 0.5 + 0.5 * n.y;
    let diffuse = mix(u.ground_colour.rgb * sky, sky * (1.0 - occlusion), up);
    let floor_sun = u.sun.rgb * max(u.sun_direction.y, 0.0);
    let bounce = mix(u.ground_colour.rgb, leaf, 0.35 + 0.45 * up);
    let horizon = sky * (0.57 + 0.22 * up);
    let scatter = floor_sun * bounce * vec3f(0.64, 0.44, 0.30);
    return diffuse + horizon + scatter * (1.0 - direct);
}

fn bark_coords(circle: vec2f, along: f32, radius: f32) -> vec4f {
    let arc = circle * radius;
    let drift = bark_noise2(vec2f(dot(arc, vec2f(5.1, 3.7)), along * 2.3)) - 0.5;
    let around = arc / 0.36 + 0.066 * drift;
    return vec4f(around.x, along / 0.48 + 0.32 * arc.y,
        around.y + 0.37, along / 0.48 - 0.32 * arc.x + 0.57);
}

fn bark_surface(surface: vec3f, mapped: vec3f, radius: f32, world: vec3f, n: vec3f,
    ridge: f32, strength: f32, layer: i32) -> BarkSample {
    let circle = normalize(surface.yz);
    let uv = bark_coords(normalize(mapped.yz), mapped.x, radius);
    let w = smoothstep(0.22, 0.78, circle.x * circle.x);
    // Increasing angle spans a line of constant branch distance. Orient it
    // by the UV Jacobian, then orthogonalize against the smooth wood normal.
    let side = vec2f(-circle.y, circle.x);
    let du = vec2f(dot(dpdx(circle), side), dot(dpdy(circle), side));
    let dv = vec2f(dpdx(surface.x), dpdy(surface.x));
    let across = (dpdx(world) * dv.y - dpdy(world) * dv.x) * sign(du.x * dv.y - du.y * dv.x);
    // Use the limiting mip as a subpixel twig's circumference vanishes.
    // Explicit gradients let the resolved taps run only where needed.
    let x = dpdx(uv);
    let y = dpdy(uv);
    let along = dpdx(world) * dv.x + dpdy(world) * dv.y;
    // Suppress subpixel cavity contrast before the final mip.
    let pixel = max(length(dpdx(world)), length(dpdy(world)));
    let blur = smoothstep(0.0005, 0.0010, pixel);
    let fine = 1.0 - 0.65 * blur;
    let span = max(length(dpdx(circle)), length(dpdy(circle)));
    let kept = 1.0 - smoothstep(0.24, 0.85, span);
    if (kept <= 0.0) {
        let mean = textureLoad(bark_atlas_b, vec2i(0), layer, 9);
        return BarkSample(n, 0.0, 1.0, vec4f(mean.xy, 0.0, 0.0));
    }
    // On the broad face of either projection its neighbour has zero
    // weight. Sample only the live projections, with their original gradients.
    var a = vec4f(0.0);
    var b = vec4f(0.0);
    var detail = vec4f(0.0);
    if (w < 1.0) {
        a = textureSampleGrad(bark_atlas_a, bark_repeat, uv.xy, layer, x.xy, y.xy);
        detail = textureSampleGrad(bark_atlas_b, bark_repeat, uv.xy, layer, x.xy, y.xy);
    }
    if (w > 0.0) {
        b = textureSampleGrad(bark_atlas_a, bark_repeat, uv.zw, layer, x.zw, y.zw);
        detail = mix(detail, textureSampleGrad(bark_atlas_b, bark_repeat, uv.zw, layer, x.zw, y.zw), w);
    }
    if (kept < 1.0) {
        detail = mix(textureLoad(bark_atlas_b, vec2i(0), layer, 9), detail, kept);
    }
    let centre = 128.0 / 255.0;
    let packed = mix(a, b, w);
    let relief = fine * kept * bark_relief(radius, ridge);
    let xy = vec2f(mix(-circle.y * (a.x - centre), circle.x * (b.x - centre), w),
        packed.y - centre) * (255.0 / 127.0);

    let tangent = across - n * dot(n, across);
    let t = tangent * inverseSqrt(max(dot(tangent, tangent), 1e-24));
    let axis = cross(n, t);
    let up = axis * sign(dot(axis, along));
    let z = sqrt(max(0.02, 1.0 - dot(xy, xy)));
    // Average unresolved slopes more strongly than height and pigment.
    let slope = relief * strength * (1.0 - 0.85 * blur);
    let normal = normalize(n * z + (t * xy.x + up * xy.y) * slope);
    return BarkSample(normal, (packed.z - centre) * relief * strength,
        mix(1.0, packed.w, relief * strength), vec4f(detail.xy, 2.0 * fine * (detail.zw - centre)));
}
fn bark_roughness(sample: BarkSample, base: f32, variation: f32,
    furrow: f32, age: f32, cover: f32, damp: f32) -> f32 {
    let recess = saturate(-1.85 * sample.height);
    let young = base + variation * (recess * (0.5 + 0.5 * furrow)
        - 1.4 * sample.height + 0.36 * sample.detail.z);
    return saturate(mix(young, sample.detail.x, age) + 0.55 * variation * cover - 0.28 * damp);
}
// End bark sample
