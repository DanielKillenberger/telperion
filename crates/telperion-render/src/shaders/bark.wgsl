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
        * (0.67 + 0.33 * smoothstep(2.5, 20.0, ratio));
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
    let around = arc / 0.36 + 0.114 * drift;
    let run = along / 0.48 + 0.19*drift;
    return vec4f(around.x, run + 0.32 * arc.y,
        around.y + 0.37, run - 0.32 * arc.x + 0.57);
}

// Take all derivatives before branching on projected radius. Both the
// view walk and the atlas sampler see the same undisturbed gradients.
struct BarkFrame {
    dx: vec3f, dy: vec3f, sx: vec3f, sy: vec3f,
    cx: vec2f, cy: vec2f, uv: vec4f, ux: vec4f, uy: vec4f,
}

fn bark_frame(world: vec3f, surface: vec3f, radius: f32) -> BarkFrame {
    let circle = normalize(surface.yz);
    let uv = bark_coords(circle, surface.x, radius);
    return BarkFrame(dpdx(world), dpdy(world), dpdx(surface), dpdy(surface),
        dpdx(circle), dpdy(circle), uv, dpdx(uv), dpdy(uv));
}

fn bark_surface(surface: vec3f, hit: BarkHit, radius: f32, frame: BarkFrame, n: vec3f,
    ridge: f32, strength: f32, layer: i32, grain: vec2f) -> BarkSample {
    let circle = normalize(surface.yz);
    let uv = hit.uv;
    let w = smoothstep(0.22, 0.78, circle.x * circle.x);
    // Increasing angle spans a line of constant branch distance. Orient it
    // by the UV Jacobian, then orthogonalize against the smooth wood normal.
    let side = vec2f(-circle.y, circle.x);
    let du = vec2f(dot(frame.cx, side), dot(frame.cy, side));
    let dv = vec2f(frame.sx.x, frame.sy.x);
    let across = (frame.dx * dv.y - frame.dy * dv.x) * sign(du.x * dv.y - du.y * dv.x);
    // Use the limiting mip as a subpixel twig's circumference vanishes.
    // Explicit gradients let the resolved taps run only where needed.
    let x = frame.ux;
    let y = frame.uy;
    let along = frame.dx * dv.x + frame.dy * dv.y;
    // Filter pore contrast independently of the ridges in the mip chain.
    let pixel = max(length(frame.dx), length(frame.dy));
    let blur = smoothstep(0.0005, 0.002, pixel);
    let poreContrast = 1.0 - 0.82 * blur;
    let span = max(length(frame.cx), length(frame.cy));
    let kept = 1.0 - smoothstep(0.24, 0.85, span);
    let last = i32(textureNumLevels(bark_atlas_b)) - 1;
    if (kept <= 0.0) {
        let mean = textureLoad(bark_atlas_b, vec2i(0), layer, last);
        return BarkSample(n, 0.0, 1.0, vec4f(mean.xy, 0.0, 0.0));
    }
    // On the broad face of either projection its neighbour has zero
    // weight. Sample only the live projections, with the filtered gradients.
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
        detail = mix(textureLoad(bark_atlas_b, vec2i(0), layer, last), detail, kept);
    }
    let centre = 128.0 / 255.0;
    let packed = mix(a, b, w);
    // Fine texture develops before the limb can carry projecting plates.
    // Only the macro profile drives parallax and horizon shadow.
    let skin = smoothstep(0.004, 0.013, radius);
    let relief = kept * skin * bark_relief(radius, ridge);
    // Deep crevices cover only part of a texel. Compress the darkest
    // response before lighting so a narrow cut cannot black out its rim.
    let height = packed.z - centre;
    let depth = height / (1.0 + 2.2 * abs(height));
    let xy = vec2f(mix(-circle.y * (a.x - centre), circle.x * (b.x - centre), w),
        packed.y - centre) * (255.0 / 127.0);

    let tangent = across - n * dot(n, across);
    let t = tangent * inverseSqrt(max(dot(tangent, tangent), 1e-24));
    let axis = cross(n, t);
    let up = axis * sign(dot(axis, along));
    let z = sqrt(max(0.02, 1.0 - dot(xy, xy)));
    let shallow = kept * skin * (0.32 + 0.24 * smoothstep(0.01, 0.05, radius));
    let ridged = smoothstep(0.0, 0.002, ridge);
    let slope = max(relief, shallow) * mix(0.32, strength, ridged);
    var normal = normalize(n * z + (t * xy.x + up * xy.y) * slope);
    let cell = max(1.15 * grain.x, 1e-5);
    let micro = grain.y * kept * skin * smoothstep(0.0, 0.001, grain.x)
        * bark_pass(pixel / cell);
    if (micro > 0.0) {
        let width = abs(x) + abs(y);
        var fibre = vec3f(0.0);
        if (w < 1.0) {
            fibre = cork(uv.xy, cell, width.xy) * vec3f(1.0, -circle.y, 1.0);
        }
        if (w > 0.0) {
            let other = cork(uv.zw, cell, width.zw) * vec3f(1.0, circle.x, 1.0);
            fibre = mix(fibre, other, w);
        }
        fibre *= micro;
        detail.z += 0.28 * fibre.x;
        normal = normalize(normal - 0.30 * (t * fibre.y + up * fibre.z));
    }
    let pigment = 2.0 * skin * (detail.zw - centre);
    return BarkSample(normal, depth * slope * ridged,
        mix(1.0, packed.w, slope), vec4f(detail.xy, pigment.x, pigment.y * poreContrast));
}
fn bark_roughness(sample: BarkSample, base: f32, variation: f32,
    furrow: f32, age: f32, cover: f32, damp: f32) -> f32 {
    let recess = saturate(-1.85 * sample.height);
    let young = base + variation * (recess * (0.5 + 0.5 * furrow)
        - 1.4 * sample.height + 0.36 * sample.detail.z);
    return saturate(mix(young, sample.detail.x, age) + 0.55 * variation * cover - 0.28 * damp);
}
// End bark sample

// The atlas stores a unit height around 128. A mature furrow spans about
// 0.6 of that range. Smooth periderm retains only the shallow relief.
fn bark_depth(radius: f32, ridge: f32, furrow: f32) -> f32 {
    return bark_relief(radius, ridge) * smoothstep(0.0, 0.02, ridge)
        * (0.003 + 0.031 * furrow);
}

fn bark_ray_height(uv: vec4f, blend: f32, layer: i32, lod: f32) -> f32 {
    var h = 0.0;
    if (blend < 1.0) {
        h = textureSampleLevel(bark_atlas_a, bark_repeat, uv.xy, layer, lod).z;
    }
    if (blend > 0.0) {
        h = mix(h, textureSampleLevel(bark_atlas_a, bark_repeat, uv.zw, layer, lod).z, blend);
    }
    return h - 128.0 / 255.0;
}

fn bark_intersect(uv: vec4f, ray: vec4f, blend: f32, layer: i32, lod: f32, stride: f32) -> f32 {
    let crest = 127.0 / 255.0;
    var gap = crest - bark_ray_height(uv, blend, layer, lod);
    var travel = 0.0;
    // The caller sets a positive stride spanning the full profile
    // in four to six intervals. Sample the floor exactly once.
    for (var i = 1; travel < 1.0; i++) {
        let next = min(1.0, f32(i) * stride);
        let residual = crest - next - bark_ray_height(uv - next * ray, blend, layer, lod);
        if (residual <= 0.0) {
            travel = mix(travel, next, gap / max(gap - residual, 1e-6));
            break;
        }
        gap = residual;
        travel = next;
    }
    return travel;
}

fn bark_horizon(hit: vec4f, light: vec4f, blend: f32, layer: i32, lod: f32,
    travel: f32, cosine: f32) -> f32 {
    let height = 127.0 / 255.0 - travel;
    var horizon = 0.0;
    for (var i = 1; i <= 3; i++) {
        let reach = 0.075 * f32(i*i);
        let blocker = bark_ray_height(hit + reach * light, blend, layer, lod);
        let excess = blocker - height - reach * cosine;
        horizon = max(horizon, smoothstep(0.025, 0.12 + reach * 0.13, excess));
    }
    return horizon;
}

struct BarkHit { coord: vec3f, uv: vec4f, shade: f32 }

// Project the view and light rays through the same local surface Jacobian.
// March in both charts at fixed LOD, stopping at the first crossing.
fn bark_trace(surface: vec3f, radius: f32, world: vec3f, n: vec3f, footprint: vec2f,
    depth: f32, ridge: f32, layer: i32, occlusion: f32, frame: BarkFrame) -> BarkHit {
    let dx = frame.dx;
    let dy = frame.dy;
    let circle = normalize(surface.yz);
    let uv = frame.uv;
    let ux = frame.ux;
    let uy = frame.uy;
    let eye = u.eye.xyz - world;
    let view = normalize(eye);
    let facing = dot(view, n);
    let pixel = max(footprint.x, footprint.y);
    let extent = min(ridge,0.035)*smoothstep(0.015,0.11,radius);
    let distance_to_eye = length(eye);
    let proximity = 1.0 - smoothstep(3.0, 8.0, distance_to_eye);
    // Suppress long streaks at the silhouette by shortening the ray,
    // while retaining the full near-field sampling density.
    let fade = proximity
        * bark_pass(pixel / max(0.0001,0.84*extent))
        * smoothstep(0.32, 0.88, facing);
    if (depth * fade <= 0.0) { return BarkHit(surface, uv, 1.0); }
    let rx = cross(dy, n);
    let ry = cross(n, dx);
    let det = dot(dx, rx);
    let inverse = sign(det) / max(abs(det), 1e-10);
    let step = vec2f(dot(view, rx), dot(view, ry)) * (inverse * depth / max(facing, 0.38));
    let ray = (ux * step.x + uy * step.y) * fade;
    let blend = smoothstep(0.22, 0.78, circle.x * circle.x);
    // Resolve a physical profile along the ray. Changing its mip with
    // the viewport moves crossings between frames. Only the contrast
    // and projected ray length fade with the pixel.
    let lod = log2(max(max(1.0, depth / 0.006), 4.0 * distance_to_eye));
    let stride = 1.0 / mix(4.0, 6.0, proximity * smoothstep(0.0, 0.015, depth));
    // Centre the relief about the mesh, so a flat patch stays fixed
    // as the viewing angle changes instead of sliding by half a ray.
    let crest = 127.0 / 255.0;
    let travel = bark_intersect(uv + crest * ray, ray, blend, layer, lod, stride);
    let offset = travel - crest;
    let hit = uv - offset * ray;
    let sun = u.sun_direction.xyz;
    let cosine = dot(n, sun);
    var horizon = 0.0;
    if (cosine > 0.0 && occlusion > 0.0) {
        let east = vec2f(dot(sun, rx), dot(sun, ry)) * (inverse * depth);
        let light = ux * east.x + uy * east.y;
        horizon = bark_horizon(hit, light, blend, layer, lod, travel, cosine);
    }
    let coord = surface - (frame.sx * step.x + frame.sy * step.y) * (offset * fade);
    let shade = occlusion * fade * smoothstep(0.0, 0.22, cosine) * horizon;
    return BarkHit(coord, hit, 1.0 - 0.72 * shade);
}

// Project the pixel box onto the cubic lattice basis instead of visiting
// neighbouring cells for each strand. For basis b, the box response near
// zero width is 1 - w² integral(b'²)/(24 integral(b²)). For smoothstep
// this coefficient is 7/52, and for its derivative it is 5/12. A rational
// approximation stays positive through the octave's Nyquist fade.
fn cork_filtered(p: vec2f, width: vec2f) -> vec3f {
    let c = floor(p);
    let f = fract(p);
    let a = bark_hash(c);
    let b = bark_hash(c + vec2f(1.0, 0.0));
    let d = bark_hash(c + vec2f(0.0, 1.0));
    let e = bark_hash(c + vec2f(1.0));
    let w = f*f*(3.0 - 2.0*f);
    let slope = 6.0*f*(1.0-f);
    let rows = mix(vec2f(a,d), vec2f(b,e), w.x);
    let value = mix(rows.x, rows.y, w.y);
    let grad = slope * vec2f(mix(b-a, e-d, w.y), rows.y-rows.x);
    let square = width * width;
    let mean = 1.0 / (1.0 + (7.0/52.0) * square);
    let derivative = 1.0 / (1.0 + (5.0/12.0) * square);
    return vec3f(0.5 + (value - 0.5) * mean.x * mean.y, grad * derivative * mean.yx);
}

// A continuous projection around the stem, elongated along its axis.
// Each octave loses its contrast before the cells become subpixel.
fn cork(uv: vec2f, cell: f32, width: vec2f) -> vec3f {
    let scale = vec2f(0.36, 0.48) / cell;
    let pitch = scale * vec2f(1.65, 0.23);
    let box = width * pitch;
    let strand = bark_pass(0.5 * max(box.x, box.y));
    if (strand <= 0.0) { return vec3f(0.0); }
    let fibre = cork_filtered(uv * pitch, box);
    var detail = strand * vec3f(fibre.x - 0.5, fibre.y, 0.14*fibre.z);
    let poreBox = width * (2.7 * scale);
    let pore = bark_pass(0.5 * max(poreBox.x, poreBox.y));
    if (pore > 0.0) {
        let pit = cork_filtered(uv * (2.7 * scale), poreBox);
        detail += pore * vec3f(0.21 - smoothstep(0.62, 0.92, pit.x), -0.55*pit.yz);
        // At macro distances a single atlas texel covers several pixels.
        // Bend the finest fibrils around the pits, fading before Nyquist.
        let pitch_fine = scale * vec2f(13.0, 4.0);
        let fine_box = width * pitch_fine;
        let resolved = bark_pass(max(fine_box.x, fine_box.y));
        if (resolved > 0.0) {
            let p = uv * pitch_fine + vec2f(1.8*pit.x, fibre.x);
            let fine = cork_filtered(p, fine_box);
            detail += resolved * vec3f(1.8*(fine.x - 0.5), fine.y, 0.31*fine.z);
        }
    }
    return detail;
}

// Oren–Nayar's projected azimuth term without angles. The tangential
// dot divided by max(N.L,N.V) is cos(phi) sin(alpha) tan(beta).
fn cork_diffuse(n: vec3f, eye: vec3f, light: vec3f, rough: f32) -> f32 {
    let nl = saturate(dot(n, light));
    let nv = saturate(dot(n, eye));
    let tangent = max(0.0, dot(eye, light) - nl*nv);
    let variance = 0.36 * rough * rough;
    let a = 1.0 - 0.5 * variance / (variance + 0.33);
    let b = 0.45 * variance / (variance + 0.09);
    return a + b * tangent / max(0.22, max(nl,nv));
}

struct BarkLight { pigment: vec3f, direct: vec3f, rough: f32, specular: f32 }

fn bark_light(n: vec3f, world: vec3f, colour: vec3f, sample: BarkSample,
    roughness: f32, f0: f32, shadow: f32, cover: f32) -> BarkLight {
    let light = u.sun_direction.xyz;
    let eye = u.eye.xyz - world;
    let view = normalize(eye);
    let close = 1.0 - smoothstep(24.0, 36.0, length(eye));
    var pigment = colour;
    var rough = roughness;
    var diffuse = 1.0;
    var mirror = f0;
    if (close > 0.0) {
        let cavity = saturate(-3.5 * sample.height) * close;
        let crest = saturate(4.0 * sample.height) * close;
        pigment *= vec3f(1.0) - cavity * vec3f(0.19, 0.37, 0.49);
        let grey = dot(colour,vec3f(0.30,0.60,0.10));
        pigment += crest * (grey*vec3f(0.54,0.59,0.62) - 0.28*colour);
        rough = mix(rough, 0.59 + 0.18 * rough, crest);
        rough = saturate(rough + close * (0.11 * cover - 0.085 * sample.detail.z));
        rough = mix(rough, 0.99, cavity);
        mirror *= 1.0 - 0.85 * cavity;
        diffuse = mix(1.0, cork_diffuse(n, view, light, rough), close);
    }
    var direct = pigment * diffuse;
    let nl = dot(n, light);
    let nv = dot(n, view);
    if (mirror > 0.0 && min(nl, nv) > 0.0 && shadow > 0.0) {
        let h = normalize(light + view);
        let edge = 1.0 - saturate(dot(h, view));
        let rise = edge*edge*edge*edge*edge * smoothstep(0.0, 0.02, f0);
        let share = mix(mirror, 1.0, rise) * (1.0 - close * saturate(-3.0 * sample.height) * 0.75);
        let nh = saturate(dot(n,h));
        let alpha = max(0.08, rough * rough);
        let d = 1.0 - nh*nh*(1.0-alpha*alpha);
        // Height-correlated Smith visibility for GGX. As for the
        // diffuse term, the light already includes the 1/pi factor.
        let a2 = alpha * alpha;
        let lambda = vec2f(nl, nv) * sqrt(a2 + (1.0 - a2) * vec2f(nv*nv, nl*nl));
        let visibility = 0.5 / max(lambda.x + lambda.y, 1e-6);
        let specular = alpha*alpha * visibility / (d*d);
        direct = mix(direct, vec3f(specular), share);
    }
    return BarkLight(pigment, direct, rough, mirror);
}
