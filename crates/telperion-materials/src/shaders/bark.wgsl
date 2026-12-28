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

// Canonical `bark_blend`, `bark_relief`, `bark_depth`, `bark_coords`,
// `bark_coords_collar`, `bark_micro_fibre`, `cork_filtered`, `cork`,
// `cork_diffuse`, `bark_rosette_chart`, `bark_rosette_patina`,
// `charlie_sheen_ndf`, `bark_roughness_eval`, `bark_mesh_follow`,
// `bark_pom_fade`, and `bark_pom_refine` live in `telperion-materials`
// (`material_math.wgsl`).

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
    let floor_sun = u.sun.rgb * max(u.sun_direction.y, 0.0);
    return wood_sky_light(n.y, occlusion, ibl, floor_sun*u.ground_colour.rgb, floor_sun*leaf, direct);
}

// What a shoot too thin to show its sides returns, from its `round_mean`:
// its own pigment under the crown's sky and the share `shadow` of the sun.
fn wood_thin(whole: vec4f, pigment: vec3f, occlusion: f32, leaf: vec3f, shadow: f32, open: f32, ibl: vec3f) -> vec3f {
    let direct = whole.w * shadow;
    return pigment * (wood_ambient_ibl(whole.xyz, occlusion, leaf, direct, ibl) * open + u.sun.rgb * direct);
}

// Take all derivatives before branching on projected radius. Both the
// view walk and the atlas sampler see the same undisturbed gradients.
struct BarkFrame {
    dx: vec3f, dy: vec3f, sx: vec3f, sy: vec3f,
    cx: vec2f, cy: vec2f, uv: vec4f, ux: vec4f, uy: vec4f,
    elongation: f32,
}

// Convert circumferential and axial slopes to the screen basis already evaluated
// before the shadow, cut and subpixel returns.
fn peel_normal(frame: BarkFrame, arc: vec2f, world: vec3f, normal: vec3f, slope: vec2f) -> vec3f {
    let side = vec2f(-arc.y, arc.x);
    let sx = vec2f(dot(side, frame.cx), frame.sx.x);
    let sy = vec2f(dot(side, frame.cy), frame.sy.x);
    return relief_normal(normal, world, frame.dx, frame.dy, dot(slope, sx), dot(slope, sy));
}

fn bark_frame_collar(world: vec3f, surface: vec3f, radius: f32, ridge: f32, elongation: f32,
    flow: f32) -> BarkFrame {
    let circle = normalize(surface.yz);
    let uv = bark_coords_collar(circle, surface.x, radius, bark_tile_size(ridge, elongation), flow);
    return BarkFrame(dpdx(world), dpdy(world), dpdx(surface), dpdy(surface),
        dpdx(circle), dpdy(circle), uv, dpdx(uv), dpdy(uv), elongation);
}

// The atlas's slopes at the scale the mesh stands at, or the pixel's where
// that is wider.
fn bark_broad(uv: vec2f, x: vec2f, y: vec2f, layer: i32, tile: vec2f) -> vec2f {
    let edge = f32(textureDimensions(bark_atlas_a, 0).x);
    let pixel = log2(edge) + 0.25 * log2(max(dot(x, x) * dot(y, y), 1e-24));
    let lod = max(bark_mesh_lod(bark_mesh_spacing(0.0), tile, edge), pixel);
    return (textureSampleLevel(bark_atlas_a, bark_repeat, uv, layer, lod).xy - 128.0 / 255.0) * (255.0 / 127.0);
}

// How steep the furrows of `skin` stand before they have relief. Wood thinner
// than one ridge has not split yet: only its skin shows, and the furrows open
// by degree over the thickness that opens their relief. Both are held to the
// species' own ridge, never to one shrunk on young wood.
fn bark_shallow(radius: f32, ridge: f32, skin: f32) -> f32 {
    let split = mix(0.15, 1.0, smoothstep(1.0, 2.5, radius / max(ridge, 0.0001)));
    return skin * split * (0.32 + 0.24 * smoothstep(0.01, 0.05, radius));
}

fn bark_surface(surface: vec3f, hit: BarkHit, radius: f32, frame: BarkFrame, n: vec3f,
    ridge: f32, strength: f32, layer: i32, grain: vec2f, world: vec3f, papery: f32,
    furrowed: f32, metres: f32, whole_ridge: f32, fibre: f32) -> BarkSample {
    let circle = normalize(surface.yz);
    let uv = hit.uv;
    var w = bark_blend(circle);
    let chart = w;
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
    let at = bark_lay(uv);
    let gx = bark_lay(x);
    let gy = bark_lay(y);
    if (w < 1.0) {
        a = textureSampleGrad(bark_atlas_a, bark_repeat, at.xy, layer, gx.xy, gy.xy);
        detail = textureSampleGrad(bark_atlas_b, bark_repeat, at.xy, layer, gx.xy, gy.xy);
    }
    if (w > 0.0) {
        b = textureSampleGrad(bark_atlas_a, bark_repeat, at.zw, layer, gx.zw, gy.zw);
        w = bark_turned(a.z, b.z, w, uv.y);
        detail = mix(detail, textureSampleGrad(bark_atlas_b, bark_repeat, at.zw, layer, gx.zw, gy.zw), w);
    }
    if (kept < 1.0) {
        detail = mix(textureLoad(bark_atlas_b, vec2i(0), layer, last), detail, kept);
    }
    let centre = 128.0 / 255.0;
    let packed = mix(a, b, w);
    // Fine texture develops before the limb can carry projecting plates.
    // Only the macro profile drives parallax and horizon shadow.
    let mature = wood_maturity(radius);
    let skin = mix(0.45 * kept * (1.0-blur), 1.0, mature);
    let relief = kept * mature * bark_relief(bark_tearing(radius, fibre), whole_ridge);
    // Linear un-squashed signed height from BarkAtlasA.z (no double compression).
    let depth = packed.z - centre;
    let xy = vec2f(mix(-circle.y * (a.x - centre), circle.x * (b.x - centre), w),
        packed.y - centre) * (255.0 / 127.0);

    let tangent = across - n * dot(n, across);
    let t = tangent * inverseSqrt(max(dot(tangent, tangent), 1e-24));
    let axis = cross(n, t);
    let up = axis * sign(dot(axis, along));
    let z = sqrt(max(0.02, 1.0 - dot(xy, xy)));
    let ridged = smoothstep(0.0, 0.002, ridge);
    let tile = bark_tile_size(ridge, frame.elongation);
    let view_facing = abs(dot(n, normalize(u.eye.xyz - world)));
    // Relax steep micro-normal tilt and fissure floor visibility near extreme grazing
    // silhouettes (matching common.wgsl::relief_normal): at low incidence the nearer
    // ridge crest hides the narrow crevice floor and prevents back-facing bent normals.
    let grazing_n = mix(0.18, 1.0, smoothstep(0.10, 0.58, view_facing));
    let grazing_h = mix(0.32, 1.0, smoothstep(0.10, 0.54, view_facing));
    let slope = max(relief, kept * bark_shallow(radius, whole_ridge, skin)) * mix(0.32, strength, ridged);
    var lean = xy * (slope * grazing_n);
    if (furrowed > 0.0) {
        // Furrows a mesh can carry stand at their true slope in the light;
        // the grain finer than that keeps its own.
        let steeper = furrowed * kept * max(bark_relief_tilt(metres, ridge) - slope, 0.0);
        var broad = vec2f(0.0);
        if (w < 1.0) { broad = bark_broad(at.xy, x.xy, y.xy, layer, tile) * vec2f(-circle.y, 1.0); }
        if (w > 0.0) {
            broad = mix(broad, bark_broad(at.zw, x.zw, y.zw, layer, tile) * vec2f(circle.x, 1.0), w);
        }
        lean += broad * steeper;
    }
    var normal = normalize(n * z + t * lean.x + up * lean.y);
    let width = abs(x) + abs(y);
    let cell = max(1.15 * grain.x, 1e-5);
    let micro = grain.y * kept * skin * smoothstep(0.0, 0.001, grain.x)
        * bark_pass(pixel / cell);
    if (micro > 0.0) {
        var fibre = vec3f(0.0);
        if (w < 1.0) {
            fibre = cork(uv.xy, cell, width.xy, tile) * vec3f(1.0, -circle.y, 1.0);
        }
        if (w > 0.0) {
            let other = cork(uv.zw, cell, width.zw, tile) * vec3f(1.0, circle.x, 1.0);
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
        * kept * skin
        * (1.0 - bark_shuts) // LAYER
        ;
    // Layers have a grain of their own. // LAYER
    if (close_micro > 0.0) {
        var mf = vec3f(0.0);
        if (w < 1.0) {
            mf = bark_micro_fibre(uv.xy, width.xy, pixel, ridged, papery, tile) * vec3f(1.0, -circle.y, 1.0);
        }
        if (w > 0.0) {
            let mf_b = bark_micro_fibre(uv.zw, width.zw, pixel, ridged, papery, tile) * vec3f(1.0, circle.x, 1.0);
            mf = mix(mf, mf_b, w);
        }
        let ridge_tier = smoothstep(0.004, 0.020, ridge);
        let amp = close_micro * mix(0.24, 0.56, relief) * mix(0.32, 1.0, ridge_tier) * (1.0 - 0.44 * papery);
        detail.z += 0.42 * amp * mf.x;
        detail.w += mix(0.26, 0.64, ridge_tier) * amp * mf.x;
        normal = normalize(normal - (0.86 * amp) * (t * mf.y + up * mf.z));
    }
    var pigment = 2.0 * skin * (detail.zw - centre);
    let cortex = (1.0 - mature) * kept * bark_pass(pixel * 880.0);
    if (cortex > 0.0) {
        let box = vec2f(radius * (length(frame.cx) + length(frame.cy)), abs(dv.x) + abs(dv.y));
        let young = shoot_cortex(circle, surface.x, radius, box, chart);
        normal = normalize(normal - cortex * grazing_n * (t * young.y + up * young.z));
        pigment.x += cortex * (young.x + young.w);
    }
    return BarkSample(normal, depth * slope * ridged * grazing_h,
        mix(1.0, packed.w, slope * grazing_h), vec4f(detail.xy, pigment.x, pigment.y * poreContrast));
}

fn bark_roughness(sample: BarkSample, base: f32, variation: f32,
    furrow: f32, age: f32, cover: f32, damp: f32) -> f32 {
    return bark_roughness_eval(sample.height, sample.detail.x, sample.detail.z,
        base, variation, furrow, age, cover, damp);
}
// End bark sample

// How far the mesh stands off the smooth wood here, in metres along its
// normal. `taken` is the relief the mesh may carry, in metres for one unit of
// height, before `spacing` costs it any. `skirt` is the bearer's share where wood
// lying on its bearer reads the bearer's bark. It crosses those furrows at a
// slant, its vertices drawn apart along the bearer, so it reads them coarser.
fn bark_mesh_lift(chart: vec3f, ridge: f32, elongation: f32, taken: f32, flow: f32,
    layer: i32, spacing: f32, skirt: f32) -> f32 {
    let metres = taken * bark_mesh_follow(spacing, ridge);
    if (metres <= 0.0) { return 0.0; }
    let circle = vec2f(cos(chart.y), sin(chart.y));
    let tile = bark_tile_size(ridge, elongation);
    let uv = bark_coords_collar(circle, chart.x, chart.z, tile, flow);
    let edge = f32(textureDimensions(bark_atlas_a, 0).x);
    let lod = bark_mesh_lod(spacing * select(1.0, 2.5, skirt > 0.0), tile, edge);
    return metres * (bark_ray_height(uv, bark_blend(circle), layer, lod) + bark_skirt_proud(skirt));
}

// The screen's probe of a furrow the mesh carries, where the bark's own shade
// is `own`. Both see the same furrow, so the deeper of the two holds; their
// product would count it twice and blacken it.
fn bark_probe(seen: f32, own: f32, carried: f32) -> f32 {
    return mix(seen, min(seen / max(own, 0.001), 1.0), carried);
}

// Sunlight a furrow's wall gets back from the walls across it: of the sun
// falling on the open bark (`lit`), the part of the wall's view they fill.
fn bark_bounce(pigment: vec3f, n: vec3f, open: vec3f, own: f32, lit: f32, carried: f32) -> vec3f {
    return u.sun.rgb * pigment * (carried * lit * saturate(1.0 - own * dot(n, open)));
}

// Metres a pixel spans at `world`.
fn bark_pixel(world: vec3f) -> f32 {
    return max(dot(world - u.eye.xyz, u.ray_forward.xyz), u.ray_right.w) / u.eye.w;
}

// The inner crotch projects farther along the bearer than the outer
// skirt. Both stations use the same path length at the fork. Unlike
// normal derivatives, their difference varies continuously across quads.
// A small lateral travels farther through the bearer before emerging.
// Shift the fade only for bearers wider than 1.65 lateral radii.
fn socket_contact(child: f32, parent: f32, radius: f32, bearer: f32, share: f32) -> f32 {
    let offset = parent - child + 4.0 * max(bearer - 1.65 * radius, 0.0);
    let inside = smoothstep(-2.0, -0.25, offset / max(radius, 0.0001));
    return inside * smoothstep(0.0, 0.18, share) * (1.0 - 0.90 * share);
}

// Shared geometry-driven biological weathering (Studio & Forest, zero species branches):
// Thin wrapper over canonical `bark_weathering_eval` in `material_math.wgsl`.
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
    valley_concavity: f32,
    arc: vec2f,
    along: f32,
    footprint: vec2f,
    moss: f32,
) -> BarkWeatherOut {
    let sun_dot = dot(base_normal, u.sun_direction.xyz);
    var weather = bark_weathering_eval(
        above,
        radius,
        base_normal.y,
        sun_dot,
        mottle,
        recess,
        cavity,
        socket,
        bark_rough,
        cover,
        valley_concavity,
        arc,
        along,
        footprint,
    );
    weather.moss_mask = bark_moss_cover(weather.moss_mask, moss);
    return weather;
}

// The height where the charts meet, and how far it is the second chart's.
fn bark_met(a: f32, b: f32, blend: f32, along: f32) -> f32 {
    if (bark_shuts > 0.0) { return bark_join(a, b, blend, along).x; } // LAYER
    return mix(a, b, blend);
}

fn bark_turned(a: f32, b: f32, blend: f32, along: f32) -> f32 {
    if (bark_shuts > 0.0) { return bark_join(a, b, blend, along).y; } // LAYER
    return blend;
}

fn bark_ray_height(at: vec4f, blend: f32, layer: i32, lod: f32) -> f32 {
    let uv = bark_lay(at);
    var h = 0.0;
    if (blend < 1.0) {
        h = textureSampleLevel(bark_atlas_a, bark_repeat, uv.xy, layer, lod).z;
    }
    if (blend > 0.0) {
        let other = textureSampleLevel(bark_atlas_a, bark_repeat, uv.zw, layer, lod).z;
        h = bark_met(h, other, blend, at.y);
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
            travel = bark_pom_refine(gap, residual, travel, next);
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
        horizon = max(horizon, bark_horizon_step(blocker, height, reach, cosine));
    }
    return horizon;
}

struct BarkHit { coord: vec3f, uv: vec4f, shade: f32 }

// Project the view and light rays through the same local surface Jacobian.
// March in both charts at fixed LOD, stopping at the first crossing. The ray
// cuts what the mesh leaves: all of it on twigs and smooth bark, and `held`,
// the part the mesh cannot follow or holds back, elsewhere. `furrow` is the bark's, papery bark's gated.
fn bark_trace(surface: vec3f, radius: f32, world: vec3f, n: vec3f, footprint: vec2f,
    depth: f32, furrow: f32, held: f32, ridge: f32, layer: i32, occlusion: f32, frame: BarkFrame) -> BarkHit {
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
    let distance_to_eye = length(eye);
    // Suppress long streaks at the silhouette by shortening the ray,
    // while retaining the full near-field sampling density.
    let share = bark_mesh_share(radius, ridge, furrow);
    let fade = (1.0 - share * (1.0 - held))
        * bark_pom_fade(distance_to_eye, depth, pixel, radius, ridge, facing, bark_furrowed(furrow));
    // The shade of furrows a mesh can carry needs only that the picture
    // resolves them.
    let shaded = mix(fade, bark_pass(pixel / max(0.84 * ridge, 0.0001)), share);
    if (depth * max(fade, shaded) <= 0.0) { return BarkHit(surface, uv, 1.0); }
    let rx = cross(dy, n);
    let ry = cross(n, dx);
    let det = dot(dx, rx);
    let inverse = sign(det) / max(abs(det), 1e-10);
    let step = vec2f(dot(view, rx), dot(view, ry)) * (inverse * depth / max(facing, 0.38));
    let ray = (ux * step.x + uy * step.y) * fade;
    let blend = bark_blend(circle);
    // Resolve a physical profile along the ray: 8 to 12 steps at a sharper
    // level near the eye, 4 further out, and none where `fade` has ended it.
    let close_pom = 1.0 - smoothstep(2.8, 4.5, distance_to_eye);
    let tile = bark_tile_size(ridge, frame.elongation);
    let width_px = max(footprint.x / tile.x, footprint.y / tile.y)
        * f32(textureDimensions(bark_atlas_a, 0).x);
    let far_lod = log2(max(max(1.0, depth / 0.006), 4.0 * distance_to_eye));
    let near_lod = log2(max(1.0, 2.0 * distance_to_eye));
    let lod = max(mix(far_lod, near_lod, close_pom), log2(max(1.0, width_px)));
    let near_steps = mix(8.0, 12.0, smoothstep(0.012, 0.042, depth));
    let steps = mix(4.0, near_steps, close_pom);
    let stride = 1.0 / steps;
    // Centre the relief about the mesh, so a flat patch stays fixed
    // as the viewing angle changes instead of sliding by half a ray.
    let crest = 127.0 / 255.0;
    var travel = 0.0;
    if (fade > 0.0) {
        travel = bark_intersect(uv + crest * ray, ray, blend, layer, lod, stride);
    } else {
        travel = crest - bark_ray_height(uv, blend, layer, lod);
    }
    let offset = select(0.0, travel - crest, fade > 0.0);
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
    return BarkHit(coord, hit, bark_horizon_shade(occlusion, shaded, cosine, horizon));
}

struct BarkLight { pigment: vec3f, direct: vec3f, rough: f32, specular: f32, velvet: vec3f, normal: vec3f }

fn bark_light(n_in: vec3f, world: vec3f, colour: vec3f, sample: BarkSample,
    roughness: f32, f0: f32, shadow: f32, cover: f32,
    ridge_mature: f32, uv: vec4f, blend: f32, uv_width: vec4f,
    inner_bark: vec4f, weathering_strength: f32, moss_mask: f32,
    tile: vec2f, arc: vec2f, along: f32) -> BarkLight {
    let light = u.sun_direction.xyz;
    let eye = u.eye.xyz - world;
    let dist_eye = length(eye);
    let view = normalize(eye);
    let close = 1.0 - smoothstep(24.0, 36.0, dist_eye);
    var n = n_in;
    var pigment = colour;
    var rough = roughness;
    var diffuse = 1.0;
    var mirror = f0;
    var cavity_depth = 0.0;
    var total_lichen = cover;
    if (close > 0.0) {
        cavity_depth = saturate(-2.4 * sample.height) * close;
        let grey = dot(colour, vec3f(0.30, 0.60, 0.10));

        // 1-3. Canonical inner-periderm / cork stratification, weathered ash-grey outer
        // ridge crests, crest roughness, and mm-scale flecking (shared with UE 5.9).
        let surface_mod = bark_close_surface_mod(
            pigment,
            sample.height,
            sample.cavity,
            sample.detail.w,
            ridge_mature,
            close,
            rough,
            inner_bark,
            weathering_strength,
        );
        pigment = surface_mod.rgb;
        rough = surface_mod.w;

        // 4. Macro-clumped chalky crustose lichen rosettes on mature convex ridge crests
        //    (Nyquist-gated out to ~6-8 m, with subtle raised thallus rim normal).
        let crest_gate = ridge_mature
            * (1.0 - smoothstep(5.5, 8.5, dist_eye))
            * smoothstep(0.24, 0.56, abs(dot(n, view)))
            * smoothstep(0.008, 0.095, sample.height)
            * smoothstep(0.55, 0.88, sample.cavity)
            * (1.0 - 0.85 * moss_mask)
            * close;
        if (crest_gate > 0.005) {
            let ros = bark_rosette_patina(uv, blend, uv_width, sample.detail.w, tile, arc, along);
            let rosette = ros.x * crest_gate;
            if (rosette > 0.001) {
                let chalk = vec3f(0.26, 0.29, 0.23) * clamp(grey * 2.0 + 0.42, 0.48, 1.25);
                pigment = mix(pigment, chalk, 0.60 * rosette);
                total_lichen = max(total_lichen, rosette);
                // Subtle raised thallus rim normal around close-up lichen margins.
                let ref_up = select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(n.y) > 0.92);
                let tang_u = normalize(cross(ref_up, n));
                let tang_v = cross(n, tang_u);
                let rim_amt = 0.22 * crest_gate * (1.0 - smoothstep(2.0, 5.0, dist_eye));
                n = normalize(n - rim_amt * (tang_u * ros.y + tang_v * ros.z));
            }
        }

        // Genuine microscopic roughness contrast: chalky ~0.96 lichen & ~0.95 velvet moss
        // vs ~0.90-0.96 weathered outer cork vs ~0.55-0.78 fresh inner-periderm / damp crevices.
        let inner_open = clamp(inner_bark.w * smoothstep(0.01, 0.25, -sample.height), 0.0, 1.0);
        let dry_crevice = cavity_depth * smoothstep(0.58, 0.84, roughness) * (1.0 - 0.75 * inner_open);
        let resin_damp = cavity_depth * (1.0 - smoothstep(0.58, 0.80, roughness));
        rough = saturate(rough + close * (0.14 * total_lichen - 0.10 * sample.detail.z - 0.08 * sample.detail.w));
        rough = mix(rough, 0.96, saturate(0.80 * total_lichen));
        rough = mix(rough, 0.95, saturate(0.85 * moss_mask));
        rough = mix(rough, 0.94, dry_crevice);
        rough = mix(rough, 0.55, 0.65 * resin_damp);
        mirror = max(mirror, 0.030 * resin_damp);
        mirror *= (1.0 - 0.86 * dry_crevice) * (1.0 - 0.82 * total_lichen) * (1.0 - 0.88 * moss_mask);
        diffuse = mix(1.0, cork_diffuse(n, view, light, rough), close);
    }
    var direct = pigment * diffuse;
    let nl = dot(n, light);
    let nv = dot(n, view);
    let grazing = 1.0 - saturate(nv);
    // Velvety grazing micro-fibre & bryophyte rim sheen (Charlie NDF), boosted on
    // mossy root flares and suppressed inside deep fissures so crevices stay rich.
    let bark_fuzz = smoothstep(0.62, 0.94, rough) * sample.cavity * (1.0 - 0.85 * cavity_depth) * close;
    let moss_fuzz = moss_mask * 0.92 * close;
    let fuzz_mask = max(bark_fuzz, moss_fuzz);
    let bark_velvet_tint = mix(pigment * 1.18 + vec3f(0.015), vec3f(0.14, 0.135, 0.12), 0.25);
    let moss_velvet_tint = vec3f(0.18, 0.24, 0.06);
    let velvet_tint = mix(bark_velvet_tint, moss_velvet_tint, saturate(moss_mask * 1.15));
    let velvet_gain = mix(0.11, 0.24, moss_mask);
    let velvet = velvet_tint * (pow(grazing, mix(4.2, 3.0, moss_mask)) * fuzz_mask * velvet_gain);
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
            let d_charlie = charlie_sheen_ndf(mix(0.55, 0.72, moss_mask), nh);
            let sheen_vis = 0.25 / max(nl + nv - nl * nv, 0.12);
            let rim_sun = pow(grazing, mix(3.0, 2.4, moss_mask)) * d_charlie * sheen_vis * fuzz_mask * mix(0.14, 0.26, moss_mask);
            direct += velvet_tint * rim_sun;
        }
    }
    return BarkLight(pigment, direct, rough, mirror, velvet, n);
}


struct ParentFrame { surface: vec3f, radius: f32, footprint: vec2f, frame: BarkFrame }

// Mask costly chart generation, then take derivatives in uniform control
// flow. The second ray march and atlas reads run only on welded fragments.
fn parent_frame(world: vec3f, weighted: vec4f, share: f32, ridge: f32, elongation: f32,
    flow: f32) -> ParentFrame {
    var p = vec4f(0.0);
    var circle = vec2f(0.0);
    var uv = vec4f(0.0);
    if (share > 0.001) {
        p = weighted/share;
        circle = normalize(p.yz);
        uv = bark_coords_collar(circle, p.x, p.w, bark_tile_size(ridge, elongation), flow);
    }
    let arc = circle*p.w;
    let footprint = vec2f(length(dpdx(arc))+length(dpdy(arc)), fwidth(p.x));
    let frame = BarkFrame(dpdx(world), dpdy(world), dpdx(p.xyz), dpdy(p.xyz),
        dpdx(circle), dpdy(circle), uv, dpdx(uv), dpdy(uv), elongation);
    return ParentFrame(p.xyz, p.w, footprint, frame);
}

struct WoodSkin {
    sample: BarkSample, colour: vec3f, rough: f32, cover: f32, visibility: f32,
    groove: f32, shade: f32, ridge: f32, uv: vec4f, blend: f32, footprint: vec4f,
    moss: f32,
}

fn mix_skin(a: WoodSkin, b: WoodSkin, w: f32) -> WoodSkin {
    let sample = BarkSample(normalize(mix(a.sample.normal, b.sample.normal, w)),
        mix(a.sample.height, b.sample.height, w), mix(a.sample.cavity, b.sample.cavity, w),
        mix(a.sample.detail, b.sample.detail, w));
    // The last four inputs drive the secondary ridge highlight.
    return WoodSkin(sample, mix(a.colour, b.colour, w), mix(a.rough, b.rough, w),
        mix(a.cover, b.cover, w), mix(a.visibility, b.visibility, w), mix(a.groove, b.groove, w),
        mix(a.shade, b.shade, w), mix(a.ridge, b.ridge, w), mix(a.uv, b.uv, w),
        mix(a.blend, b.blend, w), mix(a.footprint, b.footprint, w), mix(a.moss, b.moss, w));
}

/// A normal tilted by a height field's differences over one pixel, from the
/// screen-space derivatives of the surface: surface-gradient bump mapping,
/// which needs no tangent attribute and displaces no vertex. The determinant
/// handles either orientation of the screen axes. Relief cannot keep its full
/// shading slope at a grazing silhouette, so the tilt is blended out as the
/// surface turns away and large slopes cannot defeat visibility.
fn relief_normal(n: vec3<f32>, world: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>,
    height_x: f32, height_y: f32) -> vec3<f32> {
    let rx = cross(dy, n);
    let ry = cross(n, dx);
    let det = dot(dx, rx);
    let facing = abs(dot(n, normalize(u.eye.xyz - world)));
    let gradient = height_x * rx + height_y * ry;
    let perturbed = normalize(n - gradient * sign(det) / max(abs(det), 1e-10));
    return normalize(mix(n, perturbed, smoothstep(0.0, 0.6, facing)));
}

// How a groove's depth changes across the pixel whose sides are `dx` and
// `dy`, no steeper than a groove's own walls.
fn bark_groove_slope(groove: f32, dx: vec3f, dy: vec3f) -> vec2f {
    let steepest = 0.22 * max(length(dx), length(dy));
    return clamp(vec2f(dpdx(groove), dpdy(groove)), vec2f(-steepest), vec2f(steepest));
}

// How far the bark's pattern follows the limb's own twist and collars: ridged
// bark does, fine bark does not. Sheets of long `fibre` bend round a knot
// without turning back on themselves.
fn bark_flow(ridge: f32, fibre: f32) -> f32 {
    return smoothstep(0.012, 0.032, ridge) * (1.0 - 0.8 * fibre);
}

// The share of the sun a furrow `recess` deep loses to its own walls, most
// where the sun grazes the bark.
fn bark_recess_loss(recess: f32, cosine: f32) -> f32 {
    return min(1.0, recess * (2.1 - 1.45 * cosine));
}
