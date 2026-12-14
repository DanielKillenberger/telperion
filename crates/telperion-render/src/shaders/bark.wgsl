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
// flatter projection gives way to the other in a tight band around 45 deg
// so fine fracture cracks never visibly double-blur across trunk faces.
struct BarkSample { normal: vec3f, height: f32, cavity: f32, detail: vec4f }

fn bark_blend(circle: vec2f) -> f32 {
    return smoothstep(0.36, 0.64, circle.x * circle.x);
}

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

// Physical Sky IBL wood ambient: upward faces catch cool directional skylight
// from the baked 64x64x6 cubemap, undersides catch warm sunlit earth bounce
// from its lower hemisphere, and shaded limbs receive soft canopy scatter.
fn wood_ambient_ibl(n: vec3f, occlusion: f32, leaf: vec3f, direct: f32, ibl: vec3f) -> vec3f {
    let up = 0.5 + 0.5 * n.y;
    let sky_vis = 1.0 - occlusion * mix(0.35, 1.0, up);
    let floor_sun = u.sun.rgb * max(u.sun_direction.y, 0.0);
    let bounce = mix(u.ground_colour.rgb, leaf, 0.35 + 0.45 * up);
    let scatter = floor_sun * bounce * vec3f(0.24, 0.17, 0.12) * (1.0 - direct) * (1.0 - 0.35 * occlusion);
    return ibl * (0.72 * sky_vis) + scatter;
}

fn bark_coords(circle: vec2f, along: f32, radius: f32) -> vec4f {
    let arc = circle * radius;
    let drift = bark_noise2(vec2f(dot(arc, vec2f(5.1, 3.7)), along * 2.3)) - 0.5;
    let around = arc / 0.36 + 0.114 * drift;
    let run = along / 0.48 + 0.19 * drift;
    return vec4f(around.x, run + 0.32 * arc.y,
        around.y + 0.37, run - 0.32 * arc.x + 0.57);
}

// Smooth C-infinity anatomical bark-flow swirl around healed knots & branch-
// collar whorls: gently deflects & compresses bark ridges around organic whorl
// sites along mature stems with zero cell-boundary or derivative jumps.
// Strictly zero on thin shoots and papery/smooth barks (`flow == 0`).
fn bark_coords_collar(circle: vec2f, along: f32, radius: f32, flow: f32) -> vec4f {
    var uv = bark_coords(circle, along, radius);
    let warp = clamp(flow, 0.0, 1.0) * smoothstep(0.035, 0.12, radius);
    if (warp > 0.001) {
        let arc = circle * radius;
        let phase_a = dot(arc, vec2f(3.4, -2.6)) + along * 1.9;
        let phase_b = dot(arc, vec2f(2.1, 3.1)) - along * 1.35;
        let site = smoothstep(0.35, 0.95, sin(phase_b) * sin(phase_a * 0.65 + 1.1));
        let deflect = 0.075 * warp * site * cos(phase_a);
        let compress = -0.055 * warp * site * sin(phase_b);
        uv += vec4f(deflect, compress, -deflect, compress);
    }
    return uv;
}

// Take all derivatives before branching on projected radius. Both the
// view walk and the atlas sampler see the same undisturbed gradients.
struct BarkFrame {
    dx: vec3f, dy: vec3f, sx: vec3f, sy: vec3f,
    cx: vec2f, cy: vec2f, uv: vec4f, ux: vec4f, uy: vec4f,
}

fn bark_frame_collar(world: vec3f, surface: vec3f, radius: f32, flow: f32) -> BarkFrame {
    let circle = normalize(surface.yz);
    let uv = bark_coords_collar(circle, surface.x, radius, flow);
    return BarkFrame(dpdx(world), dpdy(world), dpdx(surface), dpdy(surface),
        dpdx(circle), dpdy(circle), uv, dpdx(uv), dpdy(uv));
}

fn bark_frame(world: vec3f, surface: vec3f, radius: f32) -> BarkFrame {
    return bark_frame_collar(world, surface, radius, 0.0);
}

// Seamless close-range procedural micro-fibre & cork-fleck detail evaluated on
// the stem's UV charts with analytic box prefiltering. Ridged torn fibres run
// vertically on furrowed bark and horizontally on smooth/papery bark (`papery`),
// giving infinite crisp tactile detail even 5 cm from the trunk while keeping
// exact zero-mean linear prefiltering before Nyquist so half-resolution box
// reductions never shift brightness or alias.
fn bark_micro_fibre(uv: vec2f, width: vec2f, pixel: f32, ridged: f32, papery: f32) -> vec3f {
    let orient = ridged * (1.0 - 0.92 * papery);
    // Octave 1: crisp torn wood fibres (~1.6 mm across x 11 mm along on furrowed bark,
    // or delicate horizontal papery striations on birch/cherry).
    let pitch_a = mix(vec2f(42.0, 290.0), vec2f(225.0, 38.0), orient);
    let box_a = width * pitch_a;
    let keep_a = bark_pass(0.85 * max(box_a.x, box_a.y));
    var out = vec3f(0.0);
    if (keep_a > 0.0) {
        let f_a = cork_filtered(uv * pitch_a, box_a);
        // Zero-mean linear fibre + crisp smooth ridge accent only well below Nyquist.
        let fine_keep = bark_pass(1.6 * max(box_a.x, box_a.y));
        let centered = f_a.x - 0.5;
        let ridge_v = mix(centered, (0.19 - abs(centered)) * 1.4, 0.55 * fine_keep);
        let grad_scale = mix(1.0, 1.35 * clamp(-centered * 6.0, -1.0, 1.0), 0.45 * fine_keep);
        out += keep_a * vec3f(
            ridge_v,
            f_a.y * grad_scale * mix(0.30, 0.82, orient),
            f_a.z * grad_scale * mix(0.72, 0.26, orient),
        );
    }
    // Octave 2: crisp sub-millimetre cork grit, pores, and pigment flecking for 5-40 cm macro views.
    let pitch_b = mix(vec2f(175.0, 620.0), vec2f(620.0, 230.0), orient);
    let box_b = width * pitch_b;
    let keep_b = bark_pass(0.95 * max(box_b.x, box_b.y)) * (1.0 - smoothstep(0.00035, 0.0014, pixel));
    if (keep_b > 0.0) {
        let f_b = cork_filtered(uv * pitch_b + vec2f(7.3, 13.1), box_b);
        out += keep_b * vec3f(2.15 * (f_b.x - 0.5), 1.15 * f_b.y, 0.82 * f_b.z);
    }
    // Octave 3: analytic pixel-frequency torn bast micro-fibres & cork pores (~0.25 mm)
    // for infinite close-up sharpness with zero bilinear softening; clamped via fwidth/bark_pass.
    let pitch_c = mix(vec2f(460.0, 1420.0), vec2f(1480.0, 520.0), orient);
    let box_c = width * pitch_c;
    let keep_c = bark_pass(0.95 * max(box_c.x, box_c.y)) * (1.0 - smoothstep(0.00018, 0.00072, pixel));
    if (keep_c > 0.0) {
        let f_c = cork_filtered(uv * pitch_c + vec2f(-19.4, 27.8), box_c);
        out += keep_c * vec3f(
            1.95 * (f_c.x - 0.5),
            f_c.y * mix(0.55, 1.32, orient),
            f_c.z * mix(1.20, 0.48, orient),
        );
    }
    return out;
}

fn bark_surface(surface: vec3f, hit: BarkHit, radius: f32, frame: BarkFrame, n: vec3f,
    ridge: f32, strength: f32, layer: i32, grain: vec2f, world: vec3f, papery: f32) -> BarkSample {
    let circle = normalize(surface.yz);
    let uv = hit.uv;
    let w = bark_blend(circle);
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
    let view_facing = abs(dot(n, normalize(u.eye.xyz - world)));
    // Relax steep micro-normal tilt and fissure floor visibility near extreme grazing
    // silhouettes (matching common.wgsl::relief_normal): at low incidence the nearer
    // ridge crest hides the narrow crevice floor and prevents back-facing bent normals.
    let grazing_n = mix(0.18, 1.0, smoothstep(0.10, 0.58, view_facing));
    let grazing_h = mix(0.32, 1.0, smoothstep(0.10, 0.54, view_facing));
    let slope = max(relief, shallow) * mix(0.32, strength, ridged);
    var normal = normalize(n * z + (t * xy.x + up * xy.y) * (slope * grazing_n));
    let width = abs(x) + abs(y);
    let cell = max(1.15 * grain.x, 1e-5);
    let micro = grain.y * kept * skin * smoothstep(0.0, 0.001, grain.x)
        * bark_pass(pixel / cell);
    if (micro > 0.0) {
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
    // Close-range procedural micro-fibre & cork flecking across all bark regimes
    // (including smooth fine-periderm bark like beech/maple at subdued amplitude),
    // fading cleanly before Nyquist by ~2.35 m so mid/far box reductions stay alias-free.
    let eye_dist = length(u.eye.xyz - world);
    let close_micro = (1.0 - smoothstep(1.4, 2.35, eye_dist))
        * (1.0 - smoothstep(0.0007, 0.0016, pixel))
        * smoothstep(0.18, 0.55, view_facing)
        * kept * skin;
    if (close_micro > 0.0) {
        var mf = vec3f(0.0);
        if (w < 1.0) {
            mf = bark_micro_fibre(uv.xy, width.xy, pixel, ridged, papery) * vec3f(1.0, -circle.y, 1.0);
        }
        if (w > 0.0) {
            let mf_b = bark_micro_fibre(uv.zw, width.zw, pixel, ridged, papery) * vec3f(1.0, circle.x, 1.0);
            mf = mix(mf, mf_b, w);
        }
        let ridge_tier = smoothstep(0.004, 0.020, ridge);
        let amp = close_micro * mix(0.24, 0.56, relief) * mix(0.32, 1.0, ridge_tier) * (1.0 - 0.44 * papery);
        detail.z += 0.42 * amp * mf.x;
        detail.w += mix(0.26, 0.64, ridge_tier) * amp * mf.x;
        normal = normalize(normal - (0.86 * amp) * (t * mf.y + up * mf.z));
    }
    let pigment = 2.0 * skin * (detail.zw - centre);
    return BarkSample(normal, depth * slope * ridged * grazing_h,
        mix(1.0, packed.w, slope * grazing_h), vec4f(detail.xy, pigment.x, pigment.y * poreContrast));
}

fn bark_roughness(sample: BarkSample, base: f32, variation: f32,
    furrow: f32, age: f32, cover: f32, damp: f32) -> f32 {
    let recess = saturate(-1.85 * sample.height);
    let young = base + variation * (recess * (0.5 + 0.5 * furrow)
        - 1.4 * sample.height + 0.36 * sample.detail.z);
    return saturate(mix(young, sample.detail.x, age) + 0.55 * variation * cover - 0.28 * damp);
}
// End bark sample

// Close-up vertex silhouette displacement along the geometric outward normal,
// driven directly by the shared baked fracture height field (`bark_atlas_a.z`).
// Uses an independent thin-wood girth gate (`radius > max(ridge, 0.025)`) plus
// shared atlas plate amplitude and furrow depth so ALL attachment-bearing twigs
// stay at exact 0.0000 mm regardless of ridge scale, papery/peeling barks (birch,
// cherry, upper pine) stay smooth identically in Studio and Forest, and mature
// ridged trunks & roots show organic bark-plate silhouettes.
fn bark_vertex_displacement(
    pos: vec3<f32>,
    nrm: vec3<f32>,
    along: f32,
    angle: f32,
    radius: f32,
    ridge: f32,
    furrow: f32,
    layer: i32,
    flow: f32,
) -> vec3<f32> {
    if (is_clay() || radius <= max(ridge, 0.025) || ridge <= 0.004 || furrow <= 0.14) {
        return pos;
    }
    let dist = length(u.eye.xyz - pos);
    // Full organic bark-plate silhouette relief across macro (0.4 m) and close-up (1.2-1.8 m)
    // inspection; fades smoothly to 0.0 by 2.35 m so mid/far bounds & box-reductions stay exact.
    let near = (1.0 - smoothstep(1.65, 2.35, dist)) * smoothstep(0.08, 0.24, dist);
    if (near <= 0.0) {
        return pos;
    }
    let twig_clear = smoothstep(0.025, 0.065, radius);
    let furrow_gate = smoothstep(0.14, 0.42, furrow);
    let relief = bark_relief(radius, ridge) * twig_clear * furrow_gate;
    if (relief <= 0.0) {
        return pos;
    }
    let circle = vec2f(cos(angle), sin(angle));
    let uv = bark_coords_collar(circle, along, radius, flow);
    let blend = bark_blend(circle);
    let lod = mix(1.5, 2.6, smoothstep(0.4, 2.0, dist));
    let h = bark_ray_height(uv, blend, layer, lod);
    // Only true fractured macro bark plates (|h| > 0.035 in the shared atlas) displace
    // outward; smooth/papery periderm (birch/cherry, |h| <= 0.025) stays exact 0.0 in
    // both Studio and Forest. Outer cork sits proud (disp >= 0), preventing shadow acne.
    let plate_signal = smoothstep(0.035, 0.11, abs(h));
    if (plate_signal <= 0.0) {
        return pos;
    }
    let proud = max(h + 0.12 * plate_signal, 0.0) * plate_signal;
    let girth = clamp(radius / 0.14, 0.35, 1.25);
    let amp = relief * near * girth * (0.012 + 0.016 * furrow);
    var moved = pos + nrm * (proud * amp);
    if (pos.y >= 0.0 && moved.y < 0.0) {
        moved.y = 0.0;
    }
    return moved;
}

// Minimum principal curvature of the smooth wood surface. A convex tube
// has no contact cavity; the concave direction at a joined branch neck does.
fn socket_contact(n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>,
    nx: vec3<f32>, ny: vec3<f32>, radius: f32) -> f32 {
    let rx = cross(dy, n);
    let ry = cross(n, dx);
    let det = dot(dx, rx);
    let inverse = sign(det) / max(abs(det), 1e-10);
    let trace = (dot(nx, rx) + dot(ny, ry)) * inverse;
    let gaussian = dot(cross(nx, ny), n) * inverse;
    let minimum = 0.5 * (trace - sqrt(max(trace * trace - 4.0 * gaussian, 0.0)));
    return clamp(-radius * minimum, 0.0, 1.0);
}

// Shared geometry-driven biological weathering (Studio & Forest, zero species branches):
// - Upward-facing mature root flares & shaded lower trunks gather damp olive moss,
// - Concave branch forks & deep crevices darken subtly from rainwater runoff,
// - Ground collar (< 0.35 m) transitions into irregular damp humic soil splash.
struct BarkWeather { stain: vec3f, damp: f32, runoff: f32 }

fn bark_weathering(
    above: f32,
    radius: f32,
    base_normal: vec3f,
    mottle: f32,
    recess: f32,
    cavity: f32,
    socket: f32,
    bark_rough: f32,
    cover: f32,
    arc: vec2f,
    along: f32,
    footprint: vec2f,
) -> BarkWeather {
    let sun_dot = dot(base_normal, u.sun_direction.xyz);
    let shade = smoothstep(-0.42, 0.65, -sun_dot);
    let sun_bleach = smoothstep(0.10, 0.82, sun_dot) * smoothstep(0.45, 2.8, above) * bark_rough;
    let upward = smoothstep(0.16, 0.72, base_normal.y);
    let mature_girth = smoothstep(0.018, 0.095, radius);
    let low_zone = mature_girth * (1.0 - smoothstep(0.20, 2.6 + radius, above));
    if (low_zone <= 0.0 && socket <= 0.001 && above > 0.36 && sun_bleach <= 0.01) {
        return BarkWeather(vec3f(1.0), 0.0, 0.0);
    }

    // Irregular organic patch noise for moss colonies, sun weathering & ground soil splash.
    let patch_uv = vec2f(dot(arc, vec2f(0.76, -0.65)), along) * 4.8;
    let patch_n = bark_noise2_filtered(patch_uv, footprint * 4.8);
    let streak_n = bark_noise2_filtered(vec2f(dot(arc, vec2f(0.82, 0.57)) * 12.0, along * 1.15),
        vec2f(footprint.x * 12.0, footprint.y * 1.15));

    // Upward root-flare & shaded lower-trunk damp olive moss/algae bias.
    let moss_site = clamp(0.52 * shade + 0.88 * upward, 0.0, 1.0);
    let moss_patch = smoothstep(0.30, 0.78, patch_n + 0.34 * recess + 0.30 * (1.0 - cavity) + 0.22 * cover);
    let moss = clamp(low_zone * moss_site * bark_rough * moss_patch * (0.38 + 0.42 * (1.0 - mottle) + 0.32 * upward), 0.0, 0.64);

    // Subtle vertical dark tannin & rainwater streaks below branch forks and shaded crevices.
    let fork_streak = smoothstep(0.26, 0.84, streak_n) * smoothstep(0.02, 0.14, radius);
    let runoff = clamp(
        0.62 * socket * (0.50 + 0.50 * streak_n)
        + low_zone * (1.0 - cavity) * 0.28 * fork_streak * (0.55 + 0.45 * shade)
        + mature_girth * shade * 0.14 * fork_streak * (1.0 - smoothstep(1.2, 6.0, above)),
        0.0,
        0.56,
    );

    // Irregular damp darker soil splash / root-collar transition near y = 0 (< 0.35 m).
    let splash_height = 0.23 + 0.12 * patch_n;
    let splash = smoothstep(0.015, 0.085, radius) * (1.0 - smoothstep(0.01, splash_height, above));

    // Broad capillary dampness near base + soil splash + wet runoff.
    let base_damp = smoothstep(0.01, 0.10, radius) * (1.0 - smoothstep(0.12, 0.85 + radius, above))
        * saturate(0.65 + recess + (1.0 - mottle));
    let damp = clamp(max(base_damp, max(0.76 * splash, 0.52 * runoff)), 0.0, 1.0);

    // Sun-exposed warm-pale silvering on exposed upper bark vs shaded damp moss & tannin runoff.
    let bleach_tint = vec3f(1.0) + sun_bleach * (0.09 * smoothstep(0.35, 0.85, patch_n) * (1.0 - recess))
        * vec3f(1.05, 1.00, 0.92);
    let moss_tint = vec3f(1.0) - moss * vec3f(0.42, 0.12, 0.50);
    let soil_tint = mix(vec3f(1.0), vec3f(0.52, 0.46, 0.38), 0.68 * splash);
    let runoff_tint = vec3f(1.0 - 0.40 * runoff);
    return BarkWeather(bleach_tint * moss_tint * soil_tint * runoff_tint, damp, runoff);
}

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
    let blend = bark_blend(circle);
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

fn bark_rosette_chart(p_uv: vec2f, w_uv: vec2f, fleck: f32) -> f32 {
    let cells = vec2f(11.0, 14.0);
    let foot = max(w_uv.x * cells.x, w_uv.y * cells.y);
    let keep = bark_pass(foot * 1.15);
    let mean_cover = 0.038;
    if (keep <= 0.0) { return mean_cover; }
    let p = p_uv * cells;
    let id = floor(p);
    let present = smoothstep(0.72, 0.84, bark_hash(id + vec2f(89.2, 23.4)));
    if (present <= 0.0) { return mix(mean_cover, 0.0, keep); }
    let h1 = bark_hash(id + vec2f(17.3, 41.9));
    let h2 = bark_hash(id + vec2f(53.1, 11.7));
    // Bounded jitter (<= 0.08) + bounded radius (<= 0.365) stays strictly inside its cell,
    // giving exact scalloped Voronoi rosettes in O(1) without a 3x3 neighbourhood loop.
    let delta = p - id - 0.5 - 0.16 * (vec2f(h1, h2) - 0.5);
    let d2 = dot(delta, delta);
    if (d2 > 0.155) { return mix(mean_cover, 0.0, keep); }
    let d = sqrt(d2);
    let ang = atan2(delta.y, delta.x);
    let phase = h1 * 6.2831853;
    let lobes = 1.0 + 0.18 * cos(5.0 * ang + phase) + 0.12 * sin(9.0 * ang - phase)
        + 0.10 * clamp(fleck, -0.5, 0.5);
    let r_lim = (0.15 + 0.12 * h2) * lobes;
    let aa = max(foot * 0.95, r_lim * 0.24);
    let body = 1.0 - smoothstep(r_lim - aa, r_lim + 0.40 * aa, d);
    let rim = smoothstep(r_lim * 0.55, r_lim * 0.86, d) * body;
    let crust = body * (0.72 + 0.35 * rim + 0.22 * clamp(fleck, -0.4, 0.4));
    return mix(mean_cover, saturate(crust) * present, keep);
}

// Crisp, chalky crustose lichen rosettes on mature convex bark ridges
// (blended smoothly across both cylindrical charts with no hard seam).
fn bark_rosette_patina(uv: vec4f, blend: f32, width: vec4f, fleck: f32) -> f32 {
    var r = 0.0;
    if (blend < 1.0) {
        r = bark_rosette_chart(uv.xy, width.xy, fleck);
    }
    if (blend > 0.0) {
        r = mix(r, bark_rosette_chart(uv.zw, width.zw, fleck), blend);
    }
    return r;
}

// Estevez & Kulla (2017) Charlie sheen NDF for grazing micro-fibre velvet rim.
fn charlie_sheen_ndf(rough: f32, nh: f32) -> f32 {
    let inv_r = 1.0 / max(rough, 0.18);
    let sin2h = max(1.0 - nh * nh, 0.0001);
    return (2.0 + inv_r) * pow(sin2h, 0.5 * inv_r) / 6.2831853;
}

struct BarkLight { pigment: vec3f, direct: vec3f, rough: f32, specular: f32, velvet: vec3f }

fn bark_light(n: vec3f, world: vec3f, colour: vec3f, sample: BarkSample,
    roughness: f32, f0: f32, shadow: f32, cover: f32,
    ridge_mature: f32, uv: vec4f, blend: f32, uv_width: vec4f) -> BarkLight {
    let light = u.sun_direction.xyz;
    let eye = u.eye.xyz - world;
    let view = normalize(eye);
    let close = 1.0 - smoothstep(24.0, 36.0, length(eye));
    var pigment = colour;
    var rough = roughness;
    var diffuse = 1.0;
    var mirror = f0;
    var cavity_depth = 0.0;
    var total_lichen = cover;
    if (close > 0.0) {
        cavity_depth = saturate(-3.2 * sample.height) * close;
        let crest = saturate(3.8 * sample.height) * close;
        let grey = dot(colour, vec3f(0.30, 0.60, 0.10));

        // 1. Warm ochre/cinnamon inner bark exposed inside deep fresh fissures.
        let inner_fissure = cavity_depth * smoothstep(0.92, 0.35, sample.cavity) * ridge_mature;
        let warm_inner = vec3f(0.28, 0.115, 0.042) * clamp(grey * 3.4 + 0.24, 0.28, 1.45);
        pigment = mix(pigment, warm_inner, 0.50 * inner_fissure);
        pigment *= vec3f(1.0) - cavity_depth * vec3f(0.12, 0.28, 0.42);

        // 2. Weathered dusty/desaturated outer cork on convex ridges & crisp dry flake edges.
        let dusty_cork = vec3f(grey * 1.22) * vec3f(0.99, 0.98, 0.94) + vec3f(0.016, 0.016, 0.014);
        pigment = mix(pigment, dusty_cork, clamp(0.28 * crest, 0.0, 0.42));
        rough = mix(rough, clamp(0.88 + 0.04 * rough, 0.88, 0.92), crest);

        // 3. Linear zero-mean mm-scale pigment flecking & micro-roughness breakup on structured bark.
        pigment *= 1.0 + close * ridge_mature * clamp(0.20 * sample.detail.w, -0.18, 0.22);

        // 4. Chalky crustose lichen rosettes on mature convex ridge crests (roughness ~0.96).
        let crest_gate = ridge_mature
            * (1.0 - smoothstep(1.7, 2.35, length(eye)))
            * smoothstep(0.28, 0.58, abs(dot(n, view)))
            * smoothstep(0.008, 0.095, sample.height)
            * smoothstep(0.58, 0.88, sample.cavity)
            * close;
        if (crest_gate > 0.005) {
            let rosette = bark_rosette_patina(uv, blend, uv_width, sample.detail.w) * crest_gate;
            if (rosette > 0.001) {
                let chalk = vec3f(0.26, 0.29, 0.23) * clamp(grey * 2.0 + 0.42, 0.48, 1.25);
                pigment = mix(pigment, chalk, 0.56 * rosette);
                total_lichen = max(total_lichen, rosette);
            }
        }

        // Genuine microscopic roughness contrast: chalky ~0.96 lichen vs ~0.88 dusty outer cork
        // vs ~0.55 slightly damp/resinous crevices (preserve damp sheen when roughness < 0.72).
        let dry_crevice = cavity_depth * smoothstep(0.58, 0.84, roughness);
        let resin_damp = cavity_depth * (1.0 - smoothstep(0.58, 0.80, roughness));
        rough = saturate(rough + close * (0.14 * total_lichen - 0.10 * sample.detail.z - 0.08 * sample.detail.w));
        rough = mix(rough, 0.96, saturate(0.80 * total_lichen));
        rough = mix(rough, 0.94, dry_crevice);
        rough = mix(rough, 0.55, 0.65 * resin_damp);
        mirror = max(mirror, 0.032 * resin_damp);
        mirror *= (1.0 - 0.75 * dry_crevice) * (1.0 - 0.78 * total_lichen);
        diffuse = mix(1.0, cork_diffuse(n, view, light, rough), close);
    }
    var direct = pigment * diffuse;
    let nl = dot(n, light);
    let nv = dot(n, view);
    let grazing = 1.0 - saturate(nv);
    // Subtle grazing micro-fibre velvet rim sheen on raised rough bark & mossy
    // root tops (Charlie NDF), suppressed inside fissures so dark crevices stay rich.
    let fuzz_mask = smoothstep(0.62, 0.94, rough) * sample.cavity * (1.0 - 0.85 * cavity_depth) * close;
    let velvet_tint = mix(pigment * 1.18 + vec3f(0.015), vec3f(0.14, 0.135, 0.12), 0.25);
    let velvet = velvet_tint * (pow(grazing, 4.2) * fuzz_mask * 0.11);
    if (min(nl, nv) > 0.0 && shadow > 0.0) {
        let h = normalize(light + view);
        let nh = saturate(dot(n, h));
        if (mirror > 0.0) {
            let edge = 1.0 - saturate(dot(h, view));
            let rise = edge*edge*edge*edge*edge * smoothstep(0.0, 0.02, f0);
            let share = mix(mirror, 1.0, rise) * (1.0 - close * saturate(-3.0 * sample.height) * 0.70);
            let alpha = max(0.08, rough * rough);
            let d = 1.0 - nh*nh*(1.0-alpha*alpha);
            let a2 = alpha * alpha;
            let lambda = vec2f(nl, nv) * sqrt(a2 + (1.0 - a2) * vec2f(nv*nv, nl*nl));
            let visibility = 0.5 / max(lambda.x + lambda.y, 1e-6);
            let specular = alpha*alpha * visibility / (d*d);
            direct = mix(direct, vec3f(specular), share);
        }
        if (fuzz_mask > 0.001) {
            let d_charlie = charlie_sheen_ndf(0.55, nh);
            let sheen_vis = 0.25 / max(nl + nv - nl * nv, 0.12);
            let rim_sun = pow(grazing, 3.0) * d_charlie * sheen_vis * fuzz_mask * 0.14;
            direct += velvet_tint * rim_sun;
        }
    }
    return BarkLight(pigment, direct, rough, mirror, velvet);
}
