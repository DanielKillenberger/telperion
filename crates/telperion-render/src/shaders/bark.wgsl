// A circle embedding preserves the metre arc metric and crosses the angular
// wrap continuously. Sites partition only the circumference, into columns;
// their slow axial drift is independent of the shorter scale breaks.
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

// Box response for a sinusoidal band: sinc(pi * footprint). The polynomial
// avoids a sine in the roughness estimate (error <0.003 over [0, 1/2]).
fn bark_box(footprint: f32) -> f32 {
    let x = 3.14159265 * min(footprint, 1.0);
    let x2 = x * x;
    return max(0.0, 1.0 - x2 / 6.0 + x2 * x2 / 120.0 - x2 * x2 * x2 / 5040.0);
}

// Signed distance to the nearest column boundary, plus the column's seed.
// Dividing the squared-distance difference gives shoulders of physical width,
// rather than hairlines whose widths depend on the distance between sites.
fn bark_column(p: vec2<f32>) -> vec2<f32> {
    let cell = floor(p);
    var first = 10.0;
    var second = 10.0;
    var nearest = vec2(0.0);
    var next = vec2(0.0);
    var seed = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let id = cell + vec2(f32(x), f32(y));
            let random = vec2(bark_hash(id), bark_hash(id + vec2(19.1, 3.7)));
            let offset = id + 0.2 + 0.6 * random - p;
            let distance = dot(offset, offset);
            if (distance < first) {
                second = first;
                next = nearest;
                first = distance;
                nearest = offset;
                seed = bark_hash(id + vec2(41.3, 11.9));
            } else if (distance < second) {
                second = distance;
                next = offset;
            }
        }
    }
    return vec2(0.5 * (second - first) / max(length(next - nearest), 0.001), seed);
}

// Uneven intervals, independently staggered per column. The short upward
// step at a plate's lower edge faces away from the overhead light; above it
// a lifted lip falls back onto a flat face. This is height, not painted shade.
fn bark_scale(along: f32, seed: f32, footprint: f32) -> vec2<f32> {
    let cell = floor(along);
    var result = vec2(0.0);
    // Include neighbours whose edge support crosses the cut. Widening only
    // the selected plate shrinks its face and changes its mean with resolution.
    for (var i = -2; i <= 1; i++) {
        let site = cell + f32(i);
        let lower = site + 0.15 + 0.7 * bark_hash(vec2(site, seed));
        let upper = site + 1.15 + 0.7 * bark_hash(vec2(site + 1.0, seed));
        let t = (along - lower) / (upper - lower);
        let width = 0.15;
        let support = footprint / (upper - lower);
        let face = bark_edge(0.045 - max(0.045, width), 0.045 + max(0.045, width), t, support)
            * (1.0 - bark_edge(0.93 - max(0.07, width), 0.93 + max(0.07, width), t, support));
        let lip = bark_edge(0.0325 - max(0.0325, width), 0.0325 + max(0.0325, width), t, support)
            * (1.0 - bark_edge(0.1875 - max(0.1125, width), 0.1875 + max(0.1125, width), t, support));
        let strength = mix(0.65, 1.3, bark_hash(vec2(lower, seed + 29.0)));
        result += vec2(strength * (face + 0.18 * lip), face * (1.0 - lip));
    }
    return result;
}

fn bark_flakes(arc: vec2<f32>, along: f32, spacing: f32, pixel: vec2<f32>,
    seed: f32, face: f32, shoulder: f32) -> f32 {
    let mean = 0.89 * 0.75 * 0.5;
    let width = pixel.y / 0.19 + pixel.x * 5.64;
    let band = bark_pass(max(pixel.x / 0.19, width));
    if (band <= 0.0) { return 0.012 * mean; }
    let at = along / (spacing * 0.19)
        + bark_noise_filtered(dot(arc, vec2(4.7, -3.1)), pixel.x * 5.64);
    let fine = bark_scale(at, seed * 173.0, width);
    return 0.012 * mix(mean, fine.x * face * shoulder * shoulder, band);
}

// Two projections keep the circular seam out of texture derivatives. The
// flatter projection gives way to the other before it folds back on itself.
struct BarkSample { normal: vec3f, height: f32, cavity: f32, detail: vec4f }

fn bark_relief(radius: f32, ridge: f32) -> f32 {
    return mix(0.22, 1.0, smoothstep(0.25, 2.5, radius / max(ridge, 0.0001)));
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
    let w = smoothstep(0.12, 0.88, circle.x * circle.x);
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
    let span = max(length(dpdx(circle)), length(dpdy(circle)));
    let kept = 1.0 - smoothstep(0.24, 0.85, span);
    if (kept <= 0.0) {
        let mean = textureLoad(bark_atlas_b, vec2i(0), layer, 9);
        return BarkSample(n, 0.0, 1.0, vec4f(mean.xy, 0.0, 0.0));
    }
    let a = textureSampleGrad(bark_atlas_a, bark_repeat, uv.xy, layer, x.xy, y.xy);
    let b = textureSampleGrad(bark_atlas_a, bark_repeat, uv.zw, layer, x.zw, y.zw);
    var detail = mix(textureSampleGrad(bark_atlas_b, bark_repeat, uv.xy, layer, x.xy, y.xy),
        textureSampleGrad(bark_atlas_b, bark_repeat, uv.zw, layer, x.zw, y.zw), w);
    if (kept < 1.0) {
        detail = mix(textureLoad(bark_atlas_b, vec2i(0), layer, 9), detail, kept);
    }
    let centre = 128.0 / 255.0;
    let packed = mix(a, b, w);
    let relief = kept * bark_relief(radius, ridge);
    let xy = vec2f(mix(-circle.y * (a.x - centre), circle.x * (b.x - centre), w),
        packed.y - centre) * (255.0 / 127.0);

    let tangent = across - n * dot(n, across);
    let t = tangent * inverseSqrt(max(dot(tangent, tangent), 1e-24));
    let axis = cross(n, t);
    let up = axis * sign(dot(axis, along));
    let z = sqrt(max(0.02, 1.0 - dot(xy, xy)));
    let normal = normalize(n * z + (t * xy.x + up * xy.y) * relief * strength);
    return BarkSample(normal, (packed.z - centre) * relief * strength,
        mix(1.0, packed.w, relief * strength), vec4f(detail.xy, 2.0 * (detail.zw - centre)));
}
fn bark_roughness(sample: BarkSample, base: f32, variation: f32,
    furrow: f32, age: f32, cover: f32, damp: f32) -> f32 {
    let recess = saturate(-1.85 * sample.height);
    let young = base + variation * (recess * (0.5 + 0.5 * furrow)
        - 1.4 * sample.height + 0.36 * sample.detail.z);
    return saturate(mix(young, sample.detail.x, age) + 0.55 * variation * cover - 0.28 * damp);
}
// End bark sample

// The same nominal depth and integrated face bands anchor colour and the
// constant-height shortcut. Their units become metres only at the end.
const BARK_DEPTH_RANGE = vec2(0.55, 1.35);

fn bark_depth(elongated: f32) -> f32 {
    return mix(0.095, 0.20, elongated);
}

fn bark_ridge_mean(elongated: f32, furrow: f32) -> f32 {
    return 0.7 * bark_depth(elongated) * 0.95 * mix(0.575, 1.0, elongated) * furrow;
}

fn bark_colour_range(radius: f32, ridge_scale: f32, plate_scale: f32,
    furrow: f32, plate: vec4<f32>, furrow_width: f32, curl: f32) -> vec2<f32> {
    if (ridge_scale <= 0.0 || radius <= ridge_scale) { return vec2(0.0); }
    let maturity = smoothstep(2.0, 5.0, 2.0 * radius / ridge_scale);
    let girth = 0.3 + 0.7 * smoothstep(2.5, 20.0, radius / ridge_scale);
    let elongated = smoothstep(2.0, 6.0, plate_scale / ridge_scale);
    let ridge_mean = bark_ridge_mean(elongated, furrow);
    let face_bands = 0.05 * 0.7 * 0.89 + 0.012 * 0.89 * 0.75 * 0.5;
    // The network sits on top of the ridges, so the untinted face is the mean
    // of both. A plate face rises above it and a furrow floor falls below it,
    // which is what makes the existing crest and fissure tints follow the
    // structure rather than the ridge alone.
    let cut = bark_plate_depth(plate, ridge_scale, girth);
    let profile = bark_plate_mean(plate.z, bark_peel_lift(plate.w, curl), furrow_width);
    let mean = ridge_mean + face_bands + cut * profile;
    let amplitude = bark_depth(elongated) * BARK_DEPTH_RANGE.y * furrow + face_bands
        + cut * profile;
    return ridge_scale * maturity * girth * vec2(mean, amplitude);
}

// How much of a band whose features are one unit wide a footprint of
// `pixel` units keeps (fn-246): all of it while a feature spans four pixels
// or more, none once it spans two, by degree between. A band the pixel
// cannot hold leaves the picture as its mean, and its slopes go to the
// roughness the caller adds (`bark_lost_variance`).
fn bark_resolved(pixel: f32) -> f32 {
    return bark_pass(2.0 * pixel);
}

fn bark_field_filtered(circle: vec2<f32>, along: f32, radius: f32,
    ridge_scale: f32, plate_scale: f32, footprint: vec2<f32>, furrow: f32,
    plate: vec4<f32>, structure: vec3<f32>) -> f32 {
    if (ridge_scale <= 0.0 || radius <= ridge_scale) { return 0.0; }
    let maturity = smoothstep(2.0, 5.0, 2.0 * radius / ridge_scale);
    // Girth continues to strengthen mature wood after the young-run fade.
    let girth = 0.3 + 0.7 * smoothstep(2.5, 20.0, radius / ridge_scale);
    let elongated = smoothstep(2.0, 6.0, plate_scale / ridge_scale);
    // Longer furrows retain short scales on their ridges, rather than making
    // every scale as tall as the furrow. Both lengths still come from the row.
    let spacing = clamp(plate_scale, ridge_scale * 1.5, ridge_scale * 2.0);
    let arc = circle * radius / ridge_scale;
    let pixel = footprint / vec2(ridge_scale, spacing);
    let run = spacing * mix(3.5, 8.0, elongated);
    let column_pixel = max(pixel.x, pixel.y * 0.8);
    // One scale must leave both directions together, including its furrow.
    let plate_pixel = max(pixel.y, pixel.x * mix(1.5, 0.45, elongated));
    let scale_pixel = max(pixel.x, pixel.y);
    let ridge_mean = bark_ridge_mean(elongated, furrow);
    let face_bands = 0.05 * 0.7 * 0.89 + 0.012 * 0.89 * 0.75 * 0.5;
    // Each band is kept by how well the pixel resolves it and is its mean
    // past that (fn-246): the ridges and their scales by the ridge width,
    // the plate network by the plate's own, and a zero-mean coarse furrow
    // band (3.5x ridge scale) that preserves macro vertical bark texture at
    // mid-to-hero viewing distances without aliasing or shifting far means.
    let ridges_kept = bark_resolved(scale_pixel);
    let macro_scale = 3.5;
    let macro_kept = select(0.0, bark_resolved(scale_pixel / macro_scale), furrow > 0.0);
    let size = bark_plate_size(plate.x, girth);
    let plates_kept = select(0.0, bark_resolved(max(footprint.x, footprint.y) / size),
        size > 0.0);
    let cut = bark_plate_depth(plate, ridge_scale, girth);
    let curl = select(0.0, structure.z, SMOOTH_BARK);
    let network_mean = bark_plate_mean(plate.z, bark_peel_lift(plate.w, curl), structure.y);
    var plates = cut * network_mean;
    var bands = ridge_mean + face_bands;
    if (ridges_kept <= 0.0 && plates_kept <= 0.0 && macro_kept <= 0.0) {
        return ridge_scale * maturity * girth * (bands + plates);
    }
    let wander = vec2(
        bark_noise2_filtered(vec2(dot(arc, vec2(0.71, 0.53)), along / run),
            vec2(pixel.x * 0.89, footprint.y / run)),
        bark_noise2_filtered(vec2(dot(arc, vec2(-0.61, 0.43)), along / (run * 0.83)),
            vec2(pixel.x * 0.75, footprint.y / (run * 0.83))));
    // Zero-mean smooth physical macro bark furrows (C^1 band-limited noise
    // stretched axially at macro_scale): keeps vertical bark relief and
    // fissure contrast legible at 10-40 m with zero Voronoi cusp aliasing.
    var macro_relief = 0.0;
    if (macro_kept > 0.0) {
        let m_arc = arc / macro_scale;
        let m_along = along / (spacing * macro_scale * 2.4);
        let m_px = vec2(pixel.x / macro_scale, pixel.y / (macro_scale * 2.4));
        let n1 = bark_noise2_filtered(
            vec2(dot(m_arc, vec2(0.82, 0.57)), m_along),
            vec2(m_px.x, m_px.y));
        let n2 = bark_noise2_filtered(
            vec2(dot(m_arc, vec2(-0.57, 0.82)) + 17.3, m_along * 1.6 + 9.1),
            vec2(m_px.x, m_px.y * 1.6));
        let full_amp = bark_depth(elongated) * BARK_DEPTH_RANGE.y * furrow + cut * network_mean;
        macro_relief = ((n1 + n2) - 1.0) * full_amp * 0.42 * macro_kept;
    }
    // The same wander drifts the plates and the ridges, because it is one bark.
    if (plates_kept > 0.0) {
        let network = bark_plate_field(arc, along, ridge_scale, girth, footprint,
            wander, plate, structure).relief;
        plates = cut * mix(network_mean, network, plates_kept);
    }
    if (ridges_kept <= 0.0) {
        return ridge_scale * maturity * girth * (bands + plates + macro_relief);
    }
    // The ridge band leaves the picture by its edge integral while the
    // pixel resolves it (fn-71), and as its mean once it does not.
    let character = bark_noise_filtered(dot(arc, vec2(0.13, -0.17)) + along / (spacing * 9.0),
        pixel.x * 0.22 + pixel.y / 9.0);
    let ragged = vec2(
        bark_noise2_filtered(vec2(dot(arc, vec2(1.71, 1.53)), along / (spacing * 0.23)),
            pixel * vec2(2.3, 1.0 / 0.23)),
        bark_noise2_filtered(vec2(dot(arc, vec2(-1.61, 1.43)), along / (spacing * 0.19)),
            pixel * vec2(2.16, 1.0 / 0.19)));
    let column = bark_column(arc + 0.9 * (wander - vec2(0.5))
        + mix(0.32, 0.08, elongated) * (ragged - vec2(0.5)));
    let width = mix(0.045, 0.14, elongated) * mix(0.7, 1.3, character) * furrow;
    // Both axial wander and foreshortened arc length widen a column outline.
    let edge = mix(0.04, mix(0.28, 0.32, elongated), furrow);
    let shoulder = bark_edge(width, width + edge, column.x, column_pixel);
    let cross_wander = 0.55 * bark_noise2_filtered(vec2(dot(arc, vec2(2.13, -1.79)),
        along / (spacing * 1.7)), pixel * vec2(2.79, 1.0 / 1.7))
        + 0.16 * bark_noise_filtered(dot(arc, vec2(5.3, 4.7)), pixel.x * 7.09);
    let scale_at = along / spacing + cross_wander * mix(1.0, 0.3, elongated);
    let scale = bark_scale(scale_at, column.y * 91.0, plate_pixel);
    let scale_plate = select(vec2(1.0), scale, plate_scale > 0.0);
    // Broad furrows survive successive plates; some shallow columns almost
    // close between breaks. Longer plate ratios reach deep persistent furrows.
    let depth = bark_depth(elongated) * mix(BARK_DEPTH_RANGE.x, BARK_DEPTH_RANGE.y, character) * furrow;
    let broken = mix(0.15, 1.0,
        bark_noise_filtered(along / (spacing * 2.1) + column.y * 73.0, max(pixel.y / 2.1, pixel.x)));
    let ridge = shoulder * depth * mix(broken, 1.0, elongated);
    let plate_relief = shoulder * scale_plate.x;
    // Finer flakes live only on the flat faces, never across a furrow or lip.
    let flake = bark_flakes(arc, along, spacing, pixel, column.y, scale_plate.y, shoulder);
    bands = mix(bands, ridge + 0.05 * plate_relief + flake, ridges_kept);
    return ridge_scale * maturity * girth * (bands + plates + macro_relief);
}

// The slope variance the bands a footprint fades take with them (fn-246),
// in the units the wood's roughness term reads: the plate network's walls,
// which rise a plate's depth over a wall's width on both sides of every
// plate, by how much of the network the pixel lets go.
fn bark_lost_variance(footprint: vec2<f32>, radius: f32, ridge_scale: f32,
    plate: vec4<f32>) -> f32 {
    if (plate.x <= 0.0 || ridge_scale <= 0.0 || radius <= ridge_scale) { return 0.0; }
    let girth = 0.3 + 0.7 * smoothstep(2.5, 20.0, radius / ridge_scale);
    let kept = bark_resolved(max(footprint.x, footprint.y) / bark_plate_size(plate.x, girth));
    let depth = mix(BARK_PLATE_DEPTH, 0.03, u.plate_profile.x);
    let wall = bark_plate_wall();
    return 2.0 * depth * depth / wall * (1.0 - kept * kept);
}

// Camera-independent physical sampling for field contracts, with the plate
// network left out: the ridges' own arithmetic, unchanged since fn-26.
fn bark_field(circle: vec2<f32>, along: f32, radius: f32,
    ridge_scale: f32, plate_scale: f32) -> f32 {
    return bark_field_filtered(circle, along, radius, ridge_scale, plate_scale,
        vec2(0.0), 1.0, vec4(0.0), vec3(0.0));
}
