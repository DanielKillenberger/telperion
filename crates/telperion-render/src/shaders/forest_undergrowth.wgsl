// The forest floor's undergrowth (fn-393): meadow grass tufts, fern
// rosettes and reed clumps swaying in the frame's wind, and mossy granite
// stones. Grass and reeds come as the points forest_blade.wgsl drew from
// their curves, ferns and stones as one shared mesh each, drawn instanced. A plant shrinks away
// over its kind's fade band and leaves clip space past it, so the far floor
// costs almost nothing; the ground's own paint carries it there. All of it
// is lit by the same sun, two shadow cascades, sky, haze and tone curve as
// the trees and the ground it stands on.

/// One kind's look: `fade` = (start m, end m, translucency, kind), `root` =
/// root colour and sway, `tip` = tip colour and the water's height,
/// `accent` = warm tip colour, or a stone's moss.
struct GrowthKind {
    fade: vec4<f32>,
    root: vec4<f32>,
    tip: vec4<f32>,
    accent: vec4<f32>,
};

struct NearCascade {
    matrix: mat4x4<f32>,
    params: vec4<f32>,
};

@group(1) @binding(0) var<uniform> kind: GrowthKind;
@group(2) @binding(2) var near_shadow_map: texture_depth_2d;
@group(2) @binding(3) var<uniform> near_cascade: NearCascade;

struct GrowthVertex {
    @location(0) position: vec3<f32>,
    /// 0 at the root, 1 at the tip; a stone's share of its height.
    @location(1) rise: f32,
    @location(2) normal: vec3<f32>,
    @location(3) hint: f32,
    /// World base and uniform scale.
    @location(4) pos_scale: vec4<f32>,
    /// Yaw, lean or squash, ground shade, colour variant.
    @location(5) rot_tint: vec4<f32>,
};

struct GrowthVarying {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) rise: f32,
    @location(3) hint: f32,
    @location(4) shade: f32,
    @location(5) tint: f32,
};

/// The mirror keeps what stands a little under the water's plane and up.
const GROWTH_MIRROR_CLIP = 0.04;

/// A turn about the vertical, the same one the shadow caster takes.
fn growth_turn(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

/// How the frame's wind lays a plant over: travelling gusts along it bend
/// each tip by the square of its height share, so roots stay planted while
/// tips bow, with a faster flutter across. Both are a share of the height.
struct Sway {
    along: vec2<f32>,
    across: vec2<f32>,
    bend: f32,
    flutter: f32,
};

fn growth_sway(base: vec3<f32>, rise: f32, hint: f32) -> Sway {
    let wind_len = length(u.wind.xy);
    let along = u.wind.xy / max(wind_len, 1e-4);
    let seed = bark_hash(base.xz * 0.73);
    let phase = dot(base.xz, along) * 0.42 - u.wind.w * 2.3 + seed * 6.2831855;
    let gust = 0.65 + 0.35 * sin(phase) + 0.2 * sin(phase * 2.6 + 1.7);
    let sway = u.wind.z * kind.root.w * select(0.0, 1.0, wind_len > 1e-4);
    return Sway(along, vec2<f32>(-along.y, along.x), sway * rise * rise * gust,
        0.18 * sway * rise * sin(u.wind.w * 7.3 + phase * 3.1 + hint * 6.0));
}

/// Where that carries a point `height` metres up its plant.
fn growth_push(sway: Sway, height: f32) -> vec3<f32> {
    let push = (sway.along * sway.bend + sway.across * sway.flutter) * height;
    return vec3<f32>(push.x, -0.4 * sway.bend * sway.bend * height, push.y);
}

/// The shear a normal turns by: the push's derivative up the plant.
fn growth_shear(sway: Sway) -> vec2<f32> {
    return sway.along * (3.0 * sway.bend) + sway.across * (2.0 * sway.flutter);
}

fn growth_empty() -> GrowthVarying {
    var out: GrowthVarying;
    out.clip = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    out.world = vec3<f32>(0.0);
    out.normal = vec3<f32>(0.0, 1.0, 0.0);
    out.rise = 0.0;
    out.hint = 0.0;
    out.shade = 0.0;
    out.tint = 0.0;
    return out;
}

/// A plant placed, shrunk over its fade band, leant and swayed.
@vertex
fn vertex(in: GrowthVertex) -> GrowthVarying {
    let base = in.pos_scale.xyz;
    let dist = length(base - u.eye.xyz);
    if (dist >= kind.fade.y) {
        return growth_empty();
    }
    let grown = 1.0 - smoothstep(kind.fade.x, kind.fade.y, dist);
    let scale = in.pos_scale.w;
    let s = sin(in.rot_tint.x);
    let c = cos(in.rot_tint.x);
    var local = in.position * scale;
    local.y *= grown;
    local.x += in.rot_tint.y * max(local.y, 0.0);
    let height = max(local.y, 0.0);

    let sway = growth_sway(base, in.rise, in.hint);
    let world = base + growth_turn(local, s, c) + growth_push(sway, height);

    var out: GrowthVarying;
    out.clip = u.view_projection * vec4<f32>(world, 1.0);
    out.world = world;
    // Inverse transpose of the local lean and horizontal wind shear.
    let turned = growth_turn(in.normal, s, c);
    let shear = vec2<f32>(c, -s) * in.rot_tint.y + growth_shear(sway);
    out.normal = vec3<f32>(turned.x, turned.y - dot(turned.xz, shear), turned.z);
    out.rise = in.rise;
    out.hint = in.hint;
    out.shade = in.rot_tint.z;
    out.tint = in.rot_tint.w;
    return out;
}

/// A blade's point as forest_blade.wgsl wrote it: grown, leant and turned.
struct BladeVertex {
    /// Metres from the plant's foot, and that foot in the world.
    @location(0) offset: vec3<f32>,
    @location(1) foot: vec3<f32>,
    /// Its normal on the octahedron, `y` up.
    @location(2) normal: vec2<f32>,
    @location(3) rise_hint: vec2<f32>,
    /// The ground's shade in 1023rds, and the colour variant after the point.
    @location(4) shade_tint: f32,
};

@vertex
fn blade_vertex(in: BladeVertex) -> GrowthVarying {
    let sway = growth_sway(in.foot, in.rise_hint.x, in.rise_hint.y);
    let world = in.foot + in.offset + growth_push(sway, max(in.offset.y, 0.0));
    var normal = vec3<f32>(in.normal.x, 1.0 - abs(in.normal.x) - abs(in.normal.y), in.normal.y);
    let folded = max(-normal.y, 0.0);
    normal.x -= select(-folded, folded, normal.x >= 0.0);
    normal.z -= select(-folded, folded, normal.z >= 0.0);
    normal = normalize(normal);
    var out: GrowthVarying;
    out.clip = u.view_projection * vec4<f32>(world, 1.0);
    out.world = world;
    out.normal = vec3<f32>(normal.x, normal.y - dot(normal.xz, growth_shear(sway)), normal.z);
    out.rise = in.rise_hint.x;
    out.hint = in.rise_hint.y;
    out.shade = floor(in.shade_tint) / 1023.0;
    out.tint = fract(in.shade_tint) / 0.999;
    return out;
}

/// A stone placed: turned, squashed upright by `rot_tint.y` and scaled.
@vertex
fn stone_vertex(in: GrowthVertex) -> GrowthVarying {
    let s = sin(in.rot_tint.x);
    let c = cos(in.rot_tint.x);
    let squash = clamp(in.rot_tint.y, 0.3, 1.5);
    let local = in.position * vec3<f32>(1.0, squash, 1.0) * in.pos_scale.w;
    let world = in.pos_scale.xyz + growth_turn(local, s, c);
    var out: GrowthVarying;
    out.clip = u.view_projection * vec4<f32>(world, 1.0);
    out.world = world;
    out.normal = growth_turn(in.normal * vec3<f32>(1.0, 1.0 / squash, 1.0), s, c);
    out.rise = in.rise;
    out.hint = in.hint;
    out.shade = in.rot_tint.z;
    out.tint = in.rot_tint.w;
    return out;
}

/// A plant's lit colour before the tone curve: root to tip gradient with
/// warm tips, a normal bent toward the sky so the strands shade silky,
/// golden light through the leaf when the sun stands behind it, and the
/// ground's shade darkening the sky's light toward the roots.
fn growth_shade(in: GrowthVarying, front: bool) -> vec3<f32> {
    let to_eye = normalize(u.eye.xyz - in.world);
    var facing = normalize(in.normal);
    if (!front) {
        facing = -facing;
    }
    let up = vec3<f32>(0.0, 1.0, 0.0);
    let sky_share = select(0.54, 0.36, kind.fade.w == 1.0);
    let n = normalize(mix(facing, up, sky_share));
    let rise = clamp(in.rise, 0.0, 1.0);
    var albedo = mix(kind.root.rgb, kind.tip.rgb, smoothstep(0.0, 0.85, rise));
    let tipped = smoothstep(0.62, 1.0, rise) * (0.25 + 0.75 * in.tint);
    let gold = kind.accent.rgb * vec3<f32>(1.42, 1.21, 0.78);
    albedo *= vec3<f32>(0.89, 1.13, 0.92);
    albedo = mix(albedo, gold, tipped * 0.78);
    albedo = max(hue_shift(albedo * (0.8 + 0.4 * in.hint), (in.tint - 0.5) * 0.035), vec3<f32>(0.0));

    let towards = u.sun_direction.xyz;
    let ss = screen_occlusion(in.clip.xy, in.world);
    let map_sun = floor_sunlight(in.world, normalize(mix(up, n, 0.32)));
    let sun_seen = min(map_sun, ss.y);
    let wrap = clamp((dot(n, towards) + 0.3) / 1.3, 0.0, 1.0);
    // The warmest open meadow tufts catch a few pale seed heads.
    let heads = select(0.0, smoothstep(0.64, 0.78, in.tint), kind.fade.w == 0.0);
    let bloom = heads * smoothstep(0.76, 0.92, rise) * map_sun;
    albedo = mix(albedo, vec3<f32>(0.79, 0.53, 0.13), bloom);
    let direct = u.sun.rgb * wrap * sun_seen;
    var occlusion = (1.0 - 0.45 * clamp(in.shade, 0.0, 1.0)) * (0.45 + 0.55 * rise);
    // A grass tuft out of the sun takes a softer, fuller sky fill, so it
    // melts into the mossy slope under the trees instead of reading as a
    // dark dash; a sunlit one keeps its warm backlit pop unchanged.
    let shadowed = select(0.0, 1.0 - map_sun, kind.fade.w < 0.5);
    occlusion = mix(occlusion, 0.6 + 0.4 * occlusion, 0.7 * shadowed) * (1.0 + 0.2 * shadowed);
    let contact = smoothstep(0.48, 0.8, in.shade) * (1.0 - rise);
    let sky_light = ambient(n) * occlusion * (1.0 - 0.42 * contact) * ss.x;
    let behind = clamp(dot(-to_eye, towards), 0.0, 1.0);
    let back = max(dot(-facing, towards), 0.0);
    let scatter = (0.12 + 0.82 * behind * behind * behind) * (0.28 + 0.72 * back);
    let through = u.sun.rgb * (scatter * sun_seen * rise * kind.fade.z);
    let mirrored = max(dot(reflect(-towards, n), to_eye), 0.0);
    let glint = pow(mirrored, 16.0) * 0.04 * sun_seen;
    let transmitted = mix(kind.tip.rgb, gold, tipped) * (1.24 + 0.52 * tipped);
    let radiance = albedo * (sky_light + direct) + through * transmitted
        + u.sun.rgb * glint * rise;
    return aerial_haze(in.world, radiance);
}

/// The granite's relief at a place, in about 0..1.
fn stone_relief(p: vec3<f32>) -> f32 {
    return 0.6 * value_noise(p.xz * 2.3 + vec2<f32>(p.y * 1.9, -p.y * 1.3))
        + 0.4 * value_noise(p.zy * 6.1 + vec2<f32>(p.x * 2.7, 3.0));
}

/// A stone's lit colour before the tone curve: weathered granite warm and
/// cool in patches and specks, its normal tilted by the relief's gradient
/// near the eye, emerald moss on the faces turned to the sky, and dark
/// glossy damp along the waterline with the sky mirrored in it.
fn stone_shade(in: GrowthVarying) -> vec3<f32> {
    let p = in.world;
    let n_geo = normalize(in.normal);
    let to_eye_far = u.eye.xyz - p;
    let near = 1.0 - smoothstep(25.0, 90.0, length(to_eye_far));
    let to_eye = normalize(to_eye_far);
    let eps = 0.035;
    let h0 = stone_relief(p);
    let gradient = vec3<f32>(
        stone_relief(p + vec3<f32>(eps, 0.0, 0.0)) - h0,
        stone_relief(p + vec3<f32>(0.0, eps, 0.0)) - h0,
        stone_relief(p + vec3<f32>(0.0, 0.0, eps)) - h0,
    ) / eps;
    let tilt = gradient - n_geo * dot(n_geo, gradient);
    let n = normalize(n_geo - 0.06 * near * tilt);

    let grain = value_noise(p.xz * 9.0 + vec2<f32>(p.y * 5.0));
    let speck = value_noise(p.xy * 31.0 + vec2<f32>(p.z * 17.0));
    // Dry outcrops share the slate of the ledges. Keep the warmer
    // granite and bright wet reflections on the creek stones.
    let damp = 1.0 - smoothstep(kind.tip.w + 0.12, kind.tip.w + 1.3, p.y);
    let granite = mix(kind.root.rgb, kind.tip.rgb, smoothstep(0.25, 0.75, h0 * 0.65 + in.tint * 0.35));
    var albedo = granite * mix(vec3<f32>(0.40, 0.48, 0.56), vec3<f32>(1.0), damp);
    albedo *= (0.78 + 0.3 * grain) * (0.9 + 0.22 * speck) * (0.85 + 0.3 * in.hint);
    // Fractures follow the same tilted bedding as the gorge. Pale mineral
    // veins sit just above dark, damp joints. Fade before subpixel speckle.
    let level = p.y + dot(p.xz, vec2<f32>(0.054, -0.032));
    let seam = fract(level * 3.2 + 0.36 * h0 + 0.16 * in.tint);
    let crack = (1.0 - smoothstep(0.02, 0.095, abs(seam - 0.45))) * near;
    let vein = (1.0 - smoothstep(0.01, 0.045, abs(seam - 0.55))) * near;
    albedo *= (1.0 - 0.36 * crack) * (1.0 + 0.31 * vein);
    let cap = n_geo.y + (grain - 0.5) * 0.35 + 0.27 * in.shade + 0.09 * damp;
    let lichen = smoothstep(0.24, 0.76, cap) * smoothstep(0.32, 0.64, h0);
    let moss = smoothstep(0.40, 0.85, cap) * smoothstep(0.19, 0.59, h0 + 0.15 * in.shade);
    albedo = mix(albedo, vec3<f32>(0.084, 0.095, 0.058), 0.75 * lichen);
    albedo = mix(albedo, kind.accent.rgb * (0.68 + 0.36 * h0), moss);
    let skirt = (1.0 - damp) * (1.0 - smoothstep(0.27, 0.69, in.rise + 0.18 * (h0 - 0.5)));
    albedo = mix(albedo, vec3<f32>(0.032, 0.028, 0.019), skirt);
    let wet = 1.0 - smoothstep(kind.tip.w + 0.05, kind.tip.w + 0.30, p.y);
    albedo *= 1.0 - 0.45 * wet;

    let towards = u.sun_direction.xyz;
    let ss = screen_occlusion(in.clip.xy, p);
    let sun_seen = min(floor_sunlight(p, n_geo), ss.y) * (1.0 - 0.76 * skirt);
    let terminator = smoothstep(-0.05, 0.12, dot(n_geo, towards));
    let direct = u.sun.rgb * max(dot(n, towards), 0.0) * terminator * sun_seen;
    let under = smoothstep(-0.7, 0.4, n_geo.y) * smoothstep(0.08, 0.39, in.rise);
    let sky_light = ambient(n) * (1.0 - 0.4 * clamp(in.shade, 0.0, 1.0)) * (0.45 + 0.55 * under) * ss.x;
    let half_way = normalize(towards + to_eye);
    let lit = max(dot(n, half_way), 0.0);
    let gloss = pow(lit, 14.0) * 0.009 * (1.0 - moss) + pow(lit, 86.0) * 0.41 * wet * (1.0 - 0.65 * moss);
    var seen_sky = reflect(-to_eye, n);
    seen_sky.y = abs(seen_sky.y);
    let rim = 1.0 - clamp(dot(n, to_eye), 0.0, 1.0);
    let sheen = sky_radiance(seen_sky) * (wet * (0.03 + 0.2 * rim * rim * rim));
    let radiance = albedo * (sky_light + direct) + u.sun.rgb * (gloss * sun_seen * terminator) + sheen;
    // Broken film at the actual water contact, including stones that
    // stand beyond the bank's narrow foam band.
    let line = abs(p.y - kind.tip.w - 0.014 - 0.022 * (grain - 0.5));
    let collar = (1.0 - smoothstep(0.004, 0.036, line)) * near * smoothstep(0.3, 0.66, grain);
    let froth = vec3<f32>(0.52, 0.54, 0.53) * (ambient(n) + u.sun.rgb * (0.1 + 0.18 * sun_seen));
    return aerial_haze(p, mix(radiance, froth, 0.74 * collar));
}

@fragment
fn fragment(in: GrowthVarying, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(normalize(in.normal)), 1.0);
    }
    return vec4<f32>(tone(growth_shade(in, front)), 1.0);
}

/// A reed in the creek's mirror, kept only above the water's plane.
@fragment
fn mirror_fragment(in: GrowthVarying, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    if (in.world.y < kind.tip.w - GROWTH_MIRROR_CLIP) {
        discard;
    }
    return vec4<f32>(tone(growth_shade(in, front)), 1.0);
}

@fragment
fn stone_fragment(in: GrowthVarying) -> @location(0) vec4<f32> {
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(normalize(in.normal)), 1.0);
    }
    return vec4<f32>(tone(stone_shade(in)), 1.0);
}

/// A stone in the creek's mirror, kept only above the water's plane.
@fragment
fn stone_mirror_fragment(in: GrowthVarying) -> @location(0) vec4<f32> {
    if (in.world.y < kind.tip.w - GROWTH_MIRROR_CLIP) {
        discard;
    }
    return vec4<f32>(tone(stone_shade(in)), 1.0);
}
