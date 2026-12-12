// The bark: the material row's colour and roughness over the plaited surface,
// under the sun it stands in and the sky it stands beneath. In the clay room it
// is the one flat value it has always been, so form can still be judged with no
// material over it.

struct Varying {
    // Invariant: the depth prepass and the lit pass compute the same position
    // in two pipelines, and the lit pass tests against the prepass's depth.
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) world: vec3<f32>,
    // A circle survives the shared wrap triangle; a scalar angle does not.
    @location(2) surface: vec3<f32>,
    @location(3) radius: f32,
};

@group(1) @binding(0) var<storage, read> limbs: array<LimbPose>;

// The wood the curve's passes surfaced (fn-208): every attribute a vertex.
@vertex
fn vertex(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) coord: vec2<f32>,
    @location(3) radius: f32,
    @location(4) limb: u32,
) -> Varying {
    var out: Varying;
    var pos = position;
    var nrm = normal;
    if (u.wind.z > 0.0) {
        let idx = min(limb, arrayLength(&limbs) - 1u);
        let xform = blend_far_wind(position, eval_limb(position, limbs[idx]), u.motion_gust.yzw, u.plate_profile.z);
        pos = xform.pos;
        nrm = qrot(xform.rot, normal);
    }
    out.clip = u.view_projection * vec4<f32>(pos, 1.0);
    out.normal = nrm;
    out.world = pos;
    out.radius = radius;
    out.surface = vec3<f32>(coord.x, cos(coord.y), sin(coord.y));
    return out;
}

// The depth prepass: the wood's depth alone, so the bark below runs once a
// pixel rather than once for every surface the pixel's ray crosses.
@fragment
fn depth_only() {}

@fragment
fn depth_fade(@builtin(position) clip: vec4<f32>) {
    if (u.plate_profile.w > 0.0 && bayer4x4(clip.xy) >= u.plate_profile.w) {
        discard;
    }
}


// Explicit LOD for the dependent reads along the view ray. The final
// shading sample still uses the two full anisotropic footprints.
fn bark_groove(circle: vec2f, along: f32, radius: f32, footprint: vec2f) -> f32 {
    if (!SMOOTH_BARK || u.lenticel.z <= 0.0 || u.lenticel.y <= 0.0) { return 0.0; }
    return lenticel_groove(circle, along, radius, footprint);
}

fn bark_height(circle: vec2f, along: f32, radius: f32, footprint: vec2f,
    groove: f32) -> f32 {
    let uv = bark_coords(circle, along, radius);
    let lod = log2(max(1.0, max(footprint.x / 0.36, footprint.y / 0.48) * 512.0));
    let layer = i32(u.atlas_layers.x);
    let a = textureSampleLevel(bark_atlas_a, bark_repeat, uv.xy, layer, lod).z;
    let b = textureSampleLevel(bark_atlas_a, bark_repeat, uv.zw, layer, lod).z;
    let height = mix(a, b, smoothstep(0.22, 0.78, circle.x * circle.x)) - 128.0 / 255.0;
    return parallax_scale(radius) * (0.0038 * height - groove);
}

fn parallax_scale(radius: f32) -> f32 {
    let ridge = u.bark_detail.x;
    // Domes and lifted edges stand proud in the view-ray walk. These
    // authored controls are per draw, independent of the baked layer.
    let proud = smoothstep(0.0, 0.01, u.plate.x) * (u.plate.z + u.plate.w);
    return bark_relief(radius, ridge) * smoothstep(0.0, 0.02, ridge)
        * (0.32 + 0.75 * bark_furrow(radius)) * (1.0 + 0.20 * proud);
}

// How old the bark is at a radius: none below the row's start radius, all
// of it past the start and the span, on a smoothstep between. A start of
// zero is a row with no old bark.
fn bark_age(radius: f32) -> f32 {
    let t = clamp((radius - u.mature_radius.x) / max(u.mature_radius.y, 1e-6), 0.0, 1.0);
    return select(0.0, t * t * (3.0 - 2.0 * t), u.mature_radius.x > 0.0);
}

// The furrow strength at a radius: the row's own, giving way to old bark's.
fn bark_furrow(radius: f32) -> f32 {
    return select(u.bark_detail.w, mix(u.bark_detail.w, u.mature.w, bark_age(radius)),
        u.mature_radius.x > 0.0);
}

// Approximate the below-crest intersection by walking away from the eye
// along its tangent projection, then refining against the filtered field.
fn bark_parallax(surface: vec3<f32>, sx: vec3<f32>, sy: vec3<f32>, n: vec3<f32>,
    dx: vec3<f32>, dy: vec3<f32>, world: vec3<f32>, here: f32,
    colour_range: vec2<f32>, radius: f32, footprint: vec2<f32>) -> vec3<f32> {
    let view = normalize(u.eye.xyz - world);
    let facing = dot(n, view);
    let across = view - n * facing;
    let span = length(across);
    if (span < 1e-4 || facing <= 0.0) { return surface; }
    let rx = cross(dy, n);
    let ry = cross(n, dx);
    let det = dot(dx, rx);
    let inverse = sign(det) / max(abs(det), 1e-10);
    let toward = across / span;
    let steps = vec2(dot(toward, rx), dot(toward, ry)) * inverse;
    // How far below the field's crest this fragment stands, and how far the
    // eye travels across the surface to look down that far. The floor of a
    // grazing furrow would walk without bound, so the slope is held.
    let below = max(colour_range.x + colour_range.y - here, 0.0);
    var walk = u.bark_structure.z * below * span / max(facing, 0.3);
    for (var correction = 0u; correction < 2u; correction += 1u) {
        let offset = steps * walk;
        let coord = surface - offset.x * sx - offset.y * sy;
        let circle = normalize(coord.yz);
        let sampled = bark_height(circle, coord.x, radius, footprint,
            bark_groove(circle, coord.x, radius, footprint));
        let corrected_below = max(colour_range.x + colour_range.y - sampled, 0.0);
        walk = mix(walk, u.bark_structure.z * corrected_below * span / max(facing, 0.3), 0.5);
    }
    let offset = steps * walk;
    return surface - offset.x * sx - offset.y * sy;
}


// Minimum principal curvature of the existing smooth surface. A convex tube
// has no contact cavity; the concave direction at a joined neck does. This
// cannot shade two disconnected surfaces merely because they are nearby.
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

fn shade_wood(in: Varying) -> vec4<f32> {
    let base_normal = normalize(in.normal);
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(base_normal), 1.0);
    }
    let circle = normalize(in.surface.yz);
    let arc = circle * in.radius;
    let footprint = vec2(length(dpdx(arc)) + length(dpdy(arc)), fwidth(in.surface.x));
    // Evaluate geometry derivatives before any per-fragment shortcut. WGSL
    // derivatives require uniform control flow, including in Chromium.
    let dx = dpdx(in.world);
    let dy = dpdy(in.world);
    let nx = dpdx(base_normal);
    let ny = dpdy(base_normal);
    let sx = dpdx(in.surface);
    let sy = dpdy(in.surface);
    // One low-frequency noise sample per fragment, shared by the whole pixel.
    let mottle_scale = max(u.bark_colour_detail.x, 0.0001);
    var mottle = 1.0;
    if (u.bark_colour_detail.x > 0.0 && u.bark_colour_detail.y > 0.0) {
        let noise = bark_noise2_filtered(vec2<f32>(dot(arc, vec2<f32>(0.8, 0.6)), in.surface.x)
            / mottle_scale, footprint / mottle_scale);
        mottle += u.bark_colour_detail.y * (2.0 * noise - 1.0);
    }
    // Ground contact and concave joined necks use geometry, independently
    // of relief height. Derivatives above stay outside material branches.
    let age = bark_age(in.radius);
    let old = mix(u.bark.rgb, u.mature.rgb, age);
    let youth = 1.0 - smoothstep(u.shoot.w, max(2.0 * u.shoot.w, 1e-6), in.radius);
    let base = select(old, mix(old, u.shoot.rgb, youth), u.shoot.w > 0.0);
    let strength = 0.32 + 0.75 * bark_furrow(in.radius);
    var surface = in.surface;
    let scale = smoothstep(1.0, 2.5, in.radius / max(u.bark_detail.x, 0.0001));
    // Once the ray walk fits inside a pixel the filtered shading sample
    // already covers it. Fade its displacement before omitting the walk.
    let resolved = bark_pass(max(footprint.x, footprint.y) / 0.009);
    let amplitude = 0.0019 * parallax_scale(in.radius);
    let facing = dot(base_normal, normalize(u.eye.xyz - in.world));
    if (u.bark_structure.z > 0.0 && amplitude > 0.0 && facing > 0.24 && resolved > 0.0) {
        let flat = bark_height(circle, surface.x, in.radius, footprint,
            bark_groove(circle, surface.x, in.radius, footprint));
        let moved = bark_parallax(surface, sx, sy, base_normal, dx, dy, in.world,
            flat, vec2f(0.0, amplitude), in.radius, footprint);
        surface = mix(surface, moved, resolved * smoothstep(0.24, 0.65, facing));
    }
    let sample = bark_surface(in.surface, surface, in.radius, in.world, base_normal,
        u.bark_detail.x, strength, i32(u.atlas_layers.x));
    let seen = normalize(surface.yz);
    let identity = bark_plate_identity(seen, surface.x, in.radius, u.bark_detail.x,
        footprint, u.plate, vec3(u.bark_structure.xw, u.peel.w));
    var dash = vec2f(0.0);
    if (SMOOTH_BARK && u.lenticel.z > 0.0 && u.lenticel.y > 0.0) {
        dash = u.lenticel.z * lenticel_dash(seen, surface.x, in.radius, footprint,
            u.lenticel, LENTICEL_REACH_CELLS);
    }
    let cover = sample.detail.y * u.lichen.w;
    let bark = smooth_colour(base, vec3f(cover, dash.x, identity.y));
    let crest = max(sample.height, 0.0);
    let recess = max(-sample.height, 0.0);
    let grey = dot(bark, vec3f(0.2126, 0.7152, 0.0722));
    let weathered = vec3f(grey) - bark + u.weathering.rgb;
    let above = max(in.world.y, 0.0);
    let shade = smoothstep(-0.45, 0.65, -dot(base_normal, u.sun_direction.xyz));
    let away = saturate(0.5 - 0.5 * dot(base_normal, u.sun_direction.xyz));
    let orientation = away * mix(0.55, 1.0, 1.0 - smoothstep(0.0, 2.5, above));
    let albedo = bark + u.fissure.rgb * u.fissure.w * recess
        + (u.crest.rgb * u.crest.w + weathered * u.weathering.w) * crest
        + u.orientation.rgb * u.orientation.w * orientation;
    let own = u.bark_structure.x * (2.0 * identity.x - 1.0);
    let plate = vec3f(1.0 + 0.12 * scale * identity.z) + own * vec3f(0.42, 0.34, 0.22);
    let damp = smoothstep(0.01, 0.10, in.radius) * (1.0 - smoothstep(0.12, 0.85 + in.radius, above))
        * saturate(0.65 + recess + (1.0 - mottle));
    let low = smoothstep(0.015, 0.08, in.radius) * (1.0 - smoothstep(0.2, 2.5 + in.radius, above));
    let moss = low * shade * u.bark.w * saturate(0.38 + cover + recess + 1.0 - mottle);
    let stain = vec3f(1.0) + moss * vec3f(-0.46, 0.12, -0.38);
    let grain = 1.0 + sample.detail.z
        + 0.6 * u.bark_colour_detail.y * smoothstep(0.0, 0.02, u.bark_colour_detail.x) * sample.detail.w;
    let colour = saturate(albedo * plate * mottle * grain * stain) * (1.0 - 0.28 * damp);

    let foot = 1.0 - smoothstep(0.0, 0.22 + in.radius, above);
    let contact = max(foot, socket_contact(base_normal, dx, dy, nx, ny, in.radius));
    let visibility = sample.cavity * (1.0 - u.bark_colour_detail.z * contact);
    // A curled rim stands proud of the peeled face. Shade its actual
    // filtered plate slope alongside the impressed pore.
    let groove = scale * (-LENTICEL_DEPTH * LENTICEL_THIN * u.lenticel.y * dash.y
        + 0.018 * u.plate.x * u.peel.w * identity.z);
    let slope = vec2f(dpdx(groove), dpdy(groove));
    var n = sample.normal;
    if (SMOOTH_BARK && (u.lenticel.z > 0.0 || u.peel.w > 0.0)) {
        n = relief_normal(n, in.world, dx, dy, slope.x, slope.y);
    }
    let cosine = max(dot(n, u.sun_direction.xyz), 0.0);
    let occlusion = min(1.0, recess * (2.1 - 1.45 * cosine));
    let shadow = sunlight(in.world, base_normal);
    let sun = u.sun.rgb * cosine * shadow * (1.0 - u.bark_structure.y * occlusion);
    let rough = bark_roughness(sample, u.bark.w, u.bark_detail.z,
        u.bark_detail.w, age, cover, damp);
    var mirrored = vec2f(0.0);
    if (u.reflectance.x > 0.0 && cosine > 0.0 && shadow > 0.0) {
        mirrored = highlight(n, u.sun_direction.xyz, normalize(u.eye.xyz - in.world),
            u.reflectance.x, rough);
    }
    let direct = sun * mix(colour, vec3f(mirrored.y), mirrored.x);
    let indirect = colour * wood_ambient(n, u.bark_colour_detail.w * depth_in_crown(in.world),
        u.leaf_front.rgb, cosine * shadow);
    return vec4f(tone((direct + indirect) * visibility), 1.0);
}

@fragment
fn fragment(in: Varying) -> @location(0) vec4<f32> {
    return shade_wood(in);
}

@fragment
fn fragment_fade(in: Varying) -> @location(0) vec4<f32> {
    let out = shade_wood(in);
    if (u.plate_profile.w > 0.0 && bayer4x4(in.clip.xy) >= u.plate_profile.w) {
        discard;
    }
    return out;
}
