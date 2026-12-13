// The forest's optional cinema grade (fn-393): the toned frame's brightest
// light gathered at a quarter of its size, softened by two separable
// Gaussian passes, and laid back over the frame as a soft golden halation,
// with a gentle contrast curve, a little warmth, a faint vignette and a
// highlight roll-off so nothing clips harshly. Every pass is one triangle
// over the whole target.

struct PostParams {
    /// One source texel in uv, and the blur's direction.
    texel: vec4<f32>,
    /// Threshold, knee, glow strength, vignette.
    grade: vec4<f32>,
};

@group(0) @binding(0) var source_tex: texture_2d<f32>;
@group(0) @binding(1) var glow_tex: texture_2d<f32>;
@group(0) @binding(2) var post_sampler: sampler;
@group(0) @binding(3) var<uniform> params: PostParams;

struct PostVarying {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vertex(@builtin(vertex_index) index: u32) -> PostVarying {
    let x = f32((index << 1u) & 2u);
    let y = f32(index & 2u);
    var out: PostVarying;
    out.clip = vec4<f32>(2.0 * x - 1.0, 1.0 - 2.0 * y, 0.0, 1.0);
    out.uv = vec2<f32>(x, y);
    return out;
}

fn post_source(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(source_tex, post_sampler, uv, 0.0).rgb;
}

/// The light above a soft knee, warmed a little: sunlit cloud rims, the
/// halo round the sun, backlit leaf edges and glints on the water, while
/// ordinary lit grass stays under the threshold.
@fragment
fn extract(in: PostVarying) -> @location(0) vec4<f32> {
    let o = params.texel.xy;
    let colour = 0.25 * (post_source(in.uv + vec2<f32>(-o.x, -o.y))
        + post_source(in.uv + vec2<f32>(o.x, -o.y))
        + post_source(in.uv + vec2<f32>(-o.x, o.y))
        + post_source(in.uv + vec2<f32>(o.x, o.y)));
    let luma = dot(colour, vec3<f32>(0.2126, 0.7152, 0.0722));
    let bright = max(luma, 0.85 * max(colour.r, max(colour.g, colour.b)));
    let threshold = params.grade.x;
    let knee = max(params.grade.y, 1e-4);
    let soft = clamp(bright - threshold + knee, 0.0, 2.0 * knee);
    let kept = max(soft * soft / (4.0 * knee), bright - threshold) / max(bright, 1e-4);
    let warm = vec3<f32>(1.018, 1.0, 0.966);
    return vec4<f32>(colour * kept * warm, 1.0);
}

fn post_pair(uv: vec2<f32>, offset: vec2<f32>, weight: f32) -> vec3<f32> {
    return (post_source(uv + offset) + post_source(uv - offset)) * weight;
}

/// Nine Gaussian taps along `texel.zw`, one texel apart.
@fragment
fn blur(in: PostVarying) -> @location(0) vec4<f32> {
    let along = params.texel.xy * params.texel.zw;
    var sum = post_source(in.uv) * 0.2270270270;
    sum += post_pair(in.uv, along, 0.1945945946);
    sum += post_pair(in.uv, along * 2.0, 0.1216216216);
    sum += post_pair(in.uv, along * 3.0, 0.0540540541);
    sum += post_pair(in.uv, along * 4.0, 0.0162162162);
    return vec4<f32>(sum, 1.0);
}

/// The frame with its glow laid over it, graded.
@fragment
fn composite(in: PostVarying) -> @location(0) vec4<f32> {
    let scene = post_source(in.uv);
    let glow = textureSampleLevel(glow_tex, post_sampler, in.uv, 0.0).rgb;
    var colour = scene + glow * params.grade.z;
    // Compress the brightest channel into a smooth shoulder and scale
    // all channels together to retain the hue of sky and specular glints.
    let peak = max(colour.r, max(colour.g, colour.b));
    let over = max(peak - 0.76, 0.0);
    colour *= 1.0 - over * over / ((0.24 + over) * max(peak, 0.01));
    // A gentle S-curve in a perceptual space, mixed in lightly so the
    // shadows keep their detail.
    let p = sqrt(clamp(colour, vec3<f32>(0.0), vec3<f32>(1.0)));
    let curved = p * p * (vec3<f32>(3.0) - 2.0 * p);
    let graded = mix(p, curved, 0.115 * smoothstep(0.015, 0.18, peak));
    // Warm sunlit midtones, leaving cool mist, deep shade and the
    // highlight shoulder alone.
    let warm = smoothstep(0.0, 0.16, scene.r - scene.b);
    let middle = smoothstep(0.05, 0.24, scene.r) * (1.0 - smoothstep(0.46, 0.88, scene.r));
    colour = graded * graded * (vec3<f32>(1.0) + vec3<f32>(0.048, 0.011, -0.045) * warm * middle);
    let d = in.uv - vec2<f32>(0.5);
    let r2 = 2.0 * dot(d, d);
    colour *= 1.0 - params.grade.w * r2;
    return vec4<f32>(colour, 1.0);
}
