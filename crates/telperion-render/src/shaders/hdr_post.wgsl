// The one way a frame leaves the renderer: the scene's linear radiance, read
// from the float picture every lit pass drew into, takes a soft glow from
// whatever in it outshines a lit white surface, is rolled into the display's
// range by AgX, and is written to the caller's target. Every pass is one
// triangle over the whole target. The clay room passes through untouched.

struct PostParams {
    /// Exposure, glow threshold, glow knee, glow strength.
    light: vec4<f32>,
    /// How far the frame is tone mapped (nought is the clay room, exact),
    /// vignette, cinema grade.
    grade: vec4<f32>,
};

@group(0) @binding(0) var source_tex: texture_2d<f32>;
@group(0) @binding(1) var glow_tex: texture_2d<f32>;
@group(0) @binding(2) var post_sampler: sampler;
@group(0) @binding(3) var<uniform> params: PostParams;
/// The scene's own samples, which the composite reads where a frame has
/// several.
@group(0) @binding(4) var samples_tex: texture_multisampled_2d<f32>;
/// The scene's owned sampleable depth, copied per-sample into the caller's
/// `Target.depth` during composite so subsequent depth-tested draws work even
/// when the caller created `Target.depth` with `RENDER_ATTACHMENT` only.
@group(0) @binding(5) var depth_tex: texture_depth_2d;
@group(0) @binding(6) var depth_samples_tex: texture_depth_multisampled_2d;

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

fn post_luma(colour: vec3<f32>) -> f32 {
    return dot(colour, vec3<f32>(0.2126, 0.7152, 0.0722));
}

/// The light above the threshold, and none at or below it: the sun's disc,
/// its halo, a glint on water or wax, a white petal in full sun. The four
/// taps are weighted down by their own brightness, so one burning pixel
/// does not flicker as a whole glowing block.
@fragment
fn extract(in: PostVarying) -> @location(0) vec4<f32> {
    let o = 1.0 / vec2f(textureDimensions(source_tex));
    var sum = vec3<f32>(0.0);
    var total = 0.0;
    for (var i = 0u; i < 4u; i++) {
        let corner = vec2<f32>(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0;
        let tap = clamp(post_source(in.uv + corner * o), vec3<f32>(0.0), vec3<f32>(64.0));
        let weight = 1.0 / (1.0 + post_luma(tap));
        sum += tap * weight;
        total += weight;
    }
    let colour = sum / total;
    let bright = post_luma(colour);
    let knee = max(params.light.z, 1e-4);
    let over = max(bright - params.light.y, 0.0);
    let soft = min(over, 2.0 * knee);
    let kept = max(soft * soft / (4.0 * knee), over - knee);
    return vec4<f32>(colour * (kept / max(bright, 1e-4)), 1.0);
}

fn post_pair(uv: vec2<f32>, offset: vec2<f32>, weight: f32) -> vec3<f32> {
    return (post_source(uv + offset) + post_source(uv - offset)) * weight;
}

// Dual Kawase: centre plus the four diagonals, then a separable
// 1:2:1 tent on the way back. Additive blending retains each finer level.
@fragment
fn downsample(in: PostVarying) -> @location(0) vec4f {
    let d = 1.0 / vec2f(textureDimensions(source_tex));
    let diagonals = post_pair(in.uv, d, 0.125) + post_pair(in.uv, vec2f(d.x, -d.y), 0.125);
    return vec4f(post_source(in.uv) * 0.5 + diagonals, 1.0);
}

@fragment
fn upsample(in: PostVarying) -> @location(0) vec4f {
    let d = 1.0 / vec2f(textureDimensions(source_tex));
    let axes = post_pair(in.uv, vec2f(d.x, 0), 0.125) + post_pair(in.uv, vec2f(0, d.y), 0.125);
    let corners = post_pair(in.uv, d, 0.0625) + post_pair(in.uv, vec2f(d.x, -d.y), 0.0625);
    return vec4f(0.65 * (post_source(in.uv) * 0.25 + axes + corners), 1.0);
}

// AgX (Troy Sobotka), in the sRGB-primaries form of Benjamin Wrensch's
// minimal implementation: an inset that pulls every colour a little toward
// grey before the curve, so a bright saturated leaf or petal rolls toward
// white along its own hue instead of clipping to a neon primary, and the
// outset that gives the chroma back after it.
const AGX_INSET = mat3x3<f32>(
    0.842479062253094, 0.0423282422610123, 0.0423756549057051,
    0.0784335999999992, 0.878468636469772, 0.0784336,
    0.0792237451477643, 0.0791661274605434, 0.879142973793104);
const AGX_OUTSET = mat3x3<f32>(
    1.19687900512017, -0.0528968517574562, -0.0529716355144438,
    -0.0980208811401368, 1.15190312990417, -0.0980434501171241,
    -0.0989611768448433, -0.0989611768448433, 1.15107367264116);
/// The stops below and above middle grey the curve spans.
const AGX_MIN_EV = -12.47393;
const AGX_MAX_EV = 4.026069;
/// Neutral photographic daylight AgX look: grounded shadow-to-highlight
/// contrast and near-unity chroma restoration so foliage, bark and grass hold
/// calm natural daylight tones instead of arcade-saturated CGI.
const AGX_CONTRAST = 1.08;
const AGX_SATURATION = 1.03;

/// The sigmoid, as a sixth-order fit over the log-encoded 0..1.
fn agx_curve(x: vec3<f32>) -> vec3<f32> {
    let x2 = x * x;
    let x4 = x2 * x2;
    return 15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x
        + 0.4298 * x2 + 0.1191 * x - 0.00232;
}

/// Linear radiance to linear display light in 0..1. A colour the look
/// carries past the display's brightest is drawn back toward its own grey
/// until it fits, so its brightness and hue hold and no channel is cut off.
fn agx(radiance: vec3<f32>) -> vec3<f32> {
    let inset = AGX_INSET * max(radiance, vec3<f32>(0.0));
    let stops = clamp(log2(max(inset, vec3<f32>(1e-10))), vec3<f32>(AGX_MIN_EV),
        vec3<f32>(AGX_MAX_EV));
    let curved = agx_curve((stops - AGX_MIN_EV) / (AGX_MAX_EV - AGX_MIN_EV));
    let shaped = pow(max(curved, vec3<f32>(0.0)), vec3<f32>(AGX_CONTRAST));
    let grey = post_luma(shaped);
    let look = grey + AGX_SATURATION * (shaped - grey);
    let display = AGX_OUTSET * look;
    let level = post_luma(display);
    let peak = max(display.r, max(display.g, display.b));
    let fit = clamp((1.0 - level) / max(peak - level, 1e-6), 0.0, 1.0);
    let held = level + (display - level) * fit;
    return pow(clamp(held, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(2.2));
}

/// Subtle cinema grade over neutral AgX: a gentle perceptual S-curve and
/// restrained warm sunlight kiss that never oversaturates greens or reds.
fn cinema(colour: vec3<f32>, amount: f32) -> vec3<f32> {
    let p = sqrt(colour);
    let curved = p * p * (vec3<f32>(3.0) - 2.0 * p);
    let graded = mix(p, curved, 0.045 * amount);
    let warm = smoothstep(0.0, 0.16, colour.r - colour.b);
    let middle = smoothstep(0.05, 0.24, colour.r) * (1.0 - smoothstep(0.46, 0.88, colour.r));
    return graded * graded
        * (vec3<f32>(1.0) + vec3<f32>(0.022, 0.005, -0.020) * (warm * middle * amount));
}

/// The scene with its glow laid over it, tone mapped and graded.
fn finished(scene: vec3<f32>, uv: vec2<f32>) -> vec4<f32> {
    var colour = scene;
    if (params.grade.x > 0.0) {
        let glow = textureSampleLevel(glow_tex, post_sampler, uv, 0.0).rgb;
        colour = agx((scene + glow * params.light.w) * params.light.x);
        colour = cinema(colour, params.grade.z);
        let d = uv - vec2<f32>(0.5);
        colour *= 1.0 - params.grade.y * 2.0 * dot(d, d);
    }
    return vec4<f32>(colour, 1.0);
}

// Without another draw the canvas consumes only colour. Keep the same
// per-sample shading and resolve order as the depth-writing entries below.
@fragment
fn colour(in: PostVarying) -> @location(0) vec4f {
    return finished(post_source(in.uv), in.uv);
}

@fragment
fn colour_samples(in: PostVarying, @builtin(sample_index) sample: u32) -> @location(0) vec4f {
    return composite_sample(in, sample).colour;
}

struct CompositeOut {
    @location(0) colour: vec4<f32>,
    @builtin(frag_depth) depth: f32,
};

/// The frame at one sample a pixel, from the picture the scene drew.
@fragment
fn composite(in: PostVarying) -> CompositeOut {
    let xy = vec2<i32>(in.clip.xy);
    let d = textureLoad(depth_tex, xy, 0);
    return CompositeOut(finished(post_source(in.uv), in.uv), d);
}

/// The frame at several samples a pixel, a sample at a time into the
/// caller's multisampled colour and depth. Each sample is toned as the scene
/// drew it and the target resolves them after, so an edge is the mean of the
/// two things it shows as the display shows them, and an overlay or subsequent
/// depth-tested draw meets at each sample what stands there.
@fragment
fn composite_samples(in: PostVarying, @builtin(sample_index) sample: u32) -> CompositeOut {
    return composite_sample(in, sample);
}

// A canvas can drop the depth write, but fine wood still needs the
// scene's depths to find the surface behind a widened stroke.
fn composite_sample(in: PostVarying, sample: u32) -> CompositeOut {
    let xy = vec2<i32>(in.clip.xy);
    let scene = textureLoad(samples_tex, xy, sample);
    let d = textureLoad(depth_samples_tex, xy, sample);
    var colour = finished(scene.rgb, in.uv);
    if (scene.a < 0.0) {
        // Share the physical area between the samples the strip hit.
        var hits = 1.0;
        var behind = vec4f(0.0);
        for (var i = 1u; i < 4u; i++) {
            let other = sample ^ i;
            let back = textureLoad(samples_tex, xy, other);
            let z = textureLoad(depth_samples_tex, xy, other);
            hits += select(0.0, 1.0, back.a < 0.0);
            if (back.a >= 0.0 && z >= d) { behind = vec4f(back.rgb, 1.0); }
        }
        if (behind.a == 0.0) {
            let across = array<vec2i, 4>(vec2i(0, -1), vec2i(1, 0), vec2i(0, 1), vec2i(-1, 0));
            let edge = vec2i(textureDimensions(samples_tex)) - 1;
            for (var i = 0u; i < 4u; i++) {
                let at = clamp(xy + across[(sample + i) % 4u], vec2i(0), edge);
                let back = textureLoad(samples_tex, at, sample);
                if (back.a >= 0.0 && textureLoad(depth_samples_tex, at, sample) >= d) {
                    behind = vec4f(back.rgb, 1.0);
                    break;
                }
            }
        }
        if (behind.a > 0.0) {
            let fraction = saturate((1.0 + scene.a) * 4.0 / hits);
            colour = mix(finished(behind.rgb, in.uv), colour, fraction);
        }
    }
    return CompositeOut(colour, d);
}

/// Mitchell–Netravali cubic (B = C = 1/3) at the four nearest texel centres.
/// The graded source and canvas have sRGB views. All taps and both weighted
/// sums here are in linear display light.
fn display_weights(f: f32) -> vec4f {
    let d = abs(vec4f(-1.0, 0.0, 1.0, 2.0) - f);
    let inner = (21.0 * d - 36.0) * d * d + 16.0;
    let outer = ((36.0 - 7.0 * d) * d - 60.0) * d + 32.0;
    return select(outer, inner, d < vec4f(1.0)) / 18.0;
}

// The browser's four already graded samples. Read the sRGB view in linear
// display light so a bright sky does not wash out the leaf in front of it.
@group(0) @binding(7) var<uniform> motion: f32;

fn display_mean(p: vec2i) -> vec3f {
    return 0.25 * (textureLoad(samples_tex, p, 0).rgb + textureLoad(samples_tex, p, 1).rgb
        + textureLoad(samples_tex, p, 2).rgb + textureLoad(samples_tex, p, 3).rgb);
}

// At full speed the half-height points of the [1,2,1] kernel are two
// pixels apart. Reduce its side weights continuously as the camera rests.
@fragment
fn moving_edges(in: PostVarying) -> @location(0) vec4f {
    let xy = vec2i(in.clip.xy);
    let edge = vec2i(textureDimensions(samples_tex)) - 1;
    let w = vec3f(0.25 * motion, 1.0 - 0.5 * motion, 0.25 * motion);
    var total = vec3f(0.);
    for (var y = -1; y <= 1; y++) {
        var row = vec3f(0.);
        for (var x = -1; x <= 1; x++) {
            row += w[x+1] * display_mean(clamp(xy + vec2i(x, y), vec2i(0), edge));
        }
        total += w[y+1] * row;
    }
    return vec4f(total, 1.);
}

@fragment
fn display_size(in: PostVarying) -> @location(0) vec4f {
    let size = textureDimensions(source_tex);
    let centre = in.uv * vec2f(size) - 0.5;
    let start = vec2i(floor(centre)) - 1;
    let wx = display_weights(fract(centre.x));
    let wy = display_weights(fract(centre.y));
    var result = vec3f(0.0);
    for (var y = 0; y < 4; y++) {
        var row = vec3f(0.0);
        for (var x = 0; x < 4; x++) {
            let pixel = clamp(start + vec2i(x, y), vec2i(0), vec2i(size) - 1);
            row += wx[x] * textureLoad(source_tex, pixel, 0).rgb;
        }
        result += wy[y] * row;
    }
    return vec4f(result, 1.0);
}

// The previous projection maps a point from the current ray to the
// centre grid of the last displayed picture. Clip W is forward distance.
struct Reprojection {
    eye: vec4f,
    right: vec4f,
    up: vec4f,
    forward: vec4f,
    previous: mat4x4f,
};
@group(0) @binding(8) var<uniform> reprojection: Reprojection;
@group(0) @binding(9) var last_distance: texture_2d<f32>;
struct Accumulated {
    @location(0) display: vec4f,
    @location(1) colour: vec4f,
    @location(2) distance: f32,
};

@fragment
fn accumulate(in: PostVarying) -> Accumulated {
    let p = vec2i(in.clip.xy);
    let size = textureDimensions(source_tex);
    let end = vec2i(size) - 1;
    let view = reprojection;
    let depth = textureLoad(depth_tex, p, 0);
    let near = view.right.w;
    let z = near / (1.0 - depth * (1.0 - near / view.up.w));
    let ndc = (in.uv - 0.5) * vec2f(2.0, -2.0);
    let ray = view.forward.xyz + ndc.x * view.right.xyz + ndc.y * view.up.xyz;
    let clip = view.previous * vec4f(view.eye.xyz + z * ray, 1.0);
    let uv = 0.5 + vec2f(0.5, -0.5) * clip.xy / max(0.01, clip.w);
    let old = textureSampleLevel(glow_tex, post_sampler, uv, 0.0).rgb;
    let was = textureLoad(last_distance, clamp(vec2i(uv * vec2f(size)), vec2i(0), end), 0).x;

    // Bound old colour by the new footprint even where a twig moved
    // independently of the camera or a turn revealed bright sky.
    let centre = textureLoad(source_tex, p, 0).rgb;
    var low = centre;
    var high = centre;
    var local = vec3f(0.0);
    let kernel = vec3f(0.25, 0.5, 0.25);
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let c = textureLoad(source_tex, clamp(p + vec2i(x,y), vec2i(0), end), 0).rgb;
            low = min(low,c);
            high = max(high,c);
            local += c * kernel[x+1] * kernel[y+1];
        }
    }
    let same = 1.0 - smoothstep(0.02, 0.13, abs(was-clip.w)/max(1.0, clip.w));
    let travel = smoothstep(6.0, 22.0, length((uv-in.uv)*vec2f(size)));
    let weight = mix(mix(0.695, 0.85, same), mix(0.04, 0.46, same), travel);
    let inside = clip.w > 0.0 && all(uv > vec2f(0.0)) && all(uv < vec2f(1.0));
    let rgb = mix(mix(local, centre, 0.16), clamp(old,low,high), select(0.0, weight*view.eye.w, inside));
    return Accumulated(vec4f(rgb,1.0), vec4f(rgb,1.0), min(z,65500.0));
}
