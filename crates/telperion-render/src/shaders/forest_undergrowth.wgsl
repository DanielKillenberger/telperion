// The forest floor's undergrowth (fn-393): meadow grass tufts, fern
// rosettes and reed clumps swaying in the frame's wind, and mossy granite
// stones, each layer one shared mesh drawn instanced. A plant shrinks away
// over its kind's fade band and leaves clip space past it, so the far floor
// costs almost nothing; the ground's own paint carries it there. All of it
// is lit by the same sun, two shadow cascades, sky, haze and tone curve as
// the trees and the ground it stands on.

/// One kind's look: `fade` = (start m, end m, translucency, kind), `root` =
/// root colour and sway, `tip` = tip colour and the water's height,
/// `accent` = warm tip colour or moss, then a flag for multisampled grass.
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
    @builtin(position) @invariant clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) rise: f32,
    @location(3) hint: f32,
    @location(4) shade: f32,
    @location(5) tint: f32,
    @location(6) coverage: f32,
};

/// The mirror keeps what stands a little under the water's plane and up.
const GROWTH_MIRROR_CLIP = 0.04;

/// A turn about the vertical, the same one the shadow caster takes.
fn growth_turn(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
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

// Only multisampled grass supplies blade edges. Keep the projected-width
// calculation out of the compiled vertex code for all other plants.
@vertex
fn vertex(in: GrowthVertex) -> GrowthVarying {
    return place_plant(in, vec3f(0.0));
}

@vertex
fn ribbon(in: GrowthVertex, @location(6) edge: vec3f) -> GrowthVarying {
    return place_plant(in, edge);
}

/// A plant placed, shrunk over its fade band, leant and swayed: travelling
/// gusts along the wind bend each tip by the square of its height share,
/// so roots stay planted while tips bow, with a faster flutter across.
fn place_plant(in: GrowthVertex, edge: vec3f) -> GrowthVarying {
    let base = in.pos_scale.xyz;
    let dist = length(base - u.eye.xyz);
    if (dist >= kind.fade.y) {
        return growth_empty();
    }
    // All rows of a tuft can be behind the eye or past the same edge.
    // Include lean, wind and the extra width of unresolved blades. Skip
    // their bends and lighting only if the whole clump is out of view.
    if (kind.fade.w == 0.0 && u.ground_colour.w != 0.0) {
        let p = u.view_projection * vec4f(base, 1.0);
        let radius = in.pos_scale.w * (2.0 + abs(in.rot_tint.y) + abs(u.wind.z) * 2.5);
        let slope = vec2f(length(u.ray_right.xyz), length(u.ray_up.xyz));
        if (any(abs(p.xy) > p.ww + radius * (1.0 + 1.0 / slope))) {
            return growth_empty();
        }
    }
    let grown = 1.0 - smoothstep(kind.fade.x, kind.fade.y, dist);
    let scale = in.pos_scale.w;
    let s = sin(in.rot_tint.x);
    let c = cos(in.rot_tint.x);
    var local = in.position * scale;
    // Only mature woodland tufts raise a seed head. Every vertex of
    // the culm has the same negative hint and moves with its own base.
    if (u.ground_colour.w != 0.0 && in.hint < 0.0) {
        if (in.rot_tint.w < 0.62) {
            return growth_empty();
        }
        local.y *= 0.81 + 0.29 * smoothstep(0.62, 0.82, in.rot_tint.w);
    }
    local.y *= grown;
    local.x += in.rot_tint.y * max(local.y, 0.0);
    let height = max(local.y, 0.0);

    let wind_len = length(u.wind.xy);
    let along = u.wind.xy / max(wind_len, 1e-4);
    let across = vec2<f32>(-along.y, along.x);
    let seed = bark_hash(base.xz * 0.73);
    let phase = dot(base.xz, along) * 0.42 - u.wind.w * 2.3 + seed * 6.2831855;
    let gust = 0.65 + 0.35 * sin(phase) + 0.2 * sin(phase * 2.6 + 1.7);
    let sway = u.wind.z * kind.root.w * select(0.0, 1.0, wind_len > 1e-4);
    let bend = sway * in.rise * in.rise * gust;
    let flutter = 0.18 * sway * in.rise * sin(u.wind.w * 7.3 + phase * 3.1 + in.hint * 6.0);
    let push = (along * bend + across * flutter) * height;

    var world = base + growth_turn(local, s, c);
    world += vec3<f32>(push.x, -0.4 * bend * bend * height, push.y);

    var out: GrowthVarying;
    out.coverage = 1.0;
    // The last row is one point, with no opposite edge. A subpixel
    // ribbon should taper away there rather than regain full coverage.
    if (kind.accent.w > 0.0 && in.rise == 1.0) {
        let distance_px = max(dot(world - u.eye.xyz, u.ray_forward.xyz), 0.0) / u.eye.w;
        out.coverage = 1.0 - smoothstep(0.0006 * scale, 0.0035 * scale, distance_px);
    }
    // A fine blade can slip between samples. Measure its width across
    // the projected tangent, spread the two banks equally, and give the
    // covered samples the original blade's share of the wider strip.
    if (dot(edge, edge) > 0.0) {
        let side = growth_turn(edge, s, c) * scale;
        let axis = growth_turn(cross(edge, in.normal), s, c);
        let eye = u.eye.xyz - world;
        let across = cross(eye, axis);
        let screen = across * inverseSqrt(max(dot(across, across), 1e-18));
        let half_width = dot(side, screen);
        let pixel = max(-dot(eye, u.ray_forward.xyz), 0.0) / u.eye.w;
        let stretch = clamp(1.15 * pixel / max(abs(half_width), 1e-8), 1.0, 8.0);
        world += screen * half_width * (stretch - 1.0);
        out.coverage = 1.0 / stretch;
    }
    out.clip = u.view_projection * vec4<f32>(world, 1.0);
    out.world = world;
    // Inverse transpose of the local lean and horizontal wind shear.
    // A quadratic tip displacement contributes its derivative to the normal.
    let turned = growth_turn(in.normal, s, c);
    let shear = vec2<f32>(c, -s) * in.rot_tint.y + along * (3.0 * bend) + across * (2.0 * flutter);
    out.normal = vec3<f32>(turned.x, turned.y - dot(turned.xz, shear), turned.z);
    out.rise = in.rise;
    out.hint = in.hint;
    out.shade = in.rot_tint.z;
    out.tint = in.rot_tint.w;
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
    let meadow = kind.fade.w == 0.0 && u.ground_colour.w == 0.0;
    let heads = select(0.0, smoothstep(0.64, 0.78, in.tint), meadow);
    let bloom = heads * smoothstep(0.76, 0.92, rise) * map_sun;
    albedo = mix(albedo, vec3<f32>(0.79, 0.53, 0.13), bloom);
    if (u.ground_colour.w != 0.0) {
        // Outer blades dry from their tips before the inner shoots.
        // The ripe spike keeps its straw colour even in shadow.
        if (kind.fade.w == 0.0) {
            let age = in.tint + 0.42 * (in.hint - 0.91);
            let dry = smoothstep(0.53, 0.81, age + 0.19 * (rise - 0.6));
            let straw = mix(vec3<f32>(0.093, 0.059, 0.018), vec3<f32>(0.46, 0.32, 0.12), rise);
            // Pale stands at the water, cooler blades in short patches.
            // Spent outer blades retain a brown sheath at the base.
            let ripe = smoothstep(0.20, 0.65, in.tint);
            albedo *= mix(vec3f(0.46, 0.64, 0.77), vec3f(1.14, 1.08, 1.0), ripe);
            let sheath = smoothstep(0.43, 0.58, age) * (1.0 - smoothstep(0.05, 0.42, rise));
            albedo = mix(albedo, straw, max(dry, sheath));
            if (in.hint < 0.0) {
                albedo = straw * (0.57 + 0.73 * smoothstep(0.81, 0.91, rise));
            }
        } else if (kind.fade.w == 1.0) {
            albedo *= mix(vec3<f32>(0.66, 0.93, 1.16), vec3<f32>(1.28, 1.24, 0.89), in.tint);
        }
    }
    // At four samples even a single lit sample can be much wider than
    // the culm. Ease its sun and glints down together, keeping the sky fill.
    let beam = select(1.0, mix(0.36, 1.0, smoothstep(0.13, 0.86, in.coverage)), kind.accent.w > 0.0);
    let direct = u.sun.rgb * wrap * sun_seen * beam;
    var occlusion = (1.0 - 0.45 * clamp(in.shade, 0.0, 1.0)) * (0.45 + 0.55 * rise);
    // A grass tuft out of the sun takes a softer, fuller sky fill, so it
    // melts into the mossy slope under the trees instead of reading as a
    // dark dash; a sunlit one keeps its warm backlit pop unchanged.
    let shadowed = select(0.0, 1.0 - map_sun, kind.fade.w < 0.5);
    occlusion = mix(occlusion, 0.6 + 0.4 * occlusion, 0.7 * shadowed) * (1.0 + 0.2 * shadowed);
    let contact = smoothstep(0.48, 0.8, in.shade) * (1.0 - rise);
    let sky_light = ambient(n) * occlusion * (1.0 - 0.42 * contact) * ss.x
        + bank_fill(in.world, n, ss.x) * (occlusion * 0.48);
    let behind = clamp(dot(-to_eye, towards), 0.0, 1.0);
    let back = max(dot(-facing, towards), 0.0);
    let scatter = (0.12 + 0.82 * behind * behind * behind) * (0.28 + 0.72 * back);
    // The thin end of a backlit reed transmits more than its stem.
    // Both the canopy shadow and local screen shadow still apply.
    let reed = kind.fade.w == 2.0 && u.ground_colour.w != 0.0;
    let rim = select(0.0, 0.37 * behind * behind * smoothstep(0.67, 1.0, rise), reed);
    let through = u.sun.rgb * ((scatter + rim) * sun_seen * rise * kind.fade.z);
    let mirrored = max(dot(reflect(-towards, n), to_eye), 0.0);
    let glint = pow(mirrored, 16.0) * 0.04 * sun_seen;
    // A narrow blade catches less of the sun across its thickness.
    let thin = select(1.0, mix(0.48, 1.0, in.coverage), kind.accent.w > 0.0);
    let transmitted = mix(kind.tip.rgb, gold, tipped) * (1.24 + 0.52 * tipped) * thin;
    let radiance = albedo * (sky_light + direct) + through * transmitted * beam
        + u.sun.rgb * glint * rise * beam;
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
    // Only resolve the fine broken surface while a mineral grain spans
    // several pixels. Taper both its albedo and its slope with distance.
    let fine = 1.0 - smoothstep(4.0, 11.0, length(to_eye_far));
    let chip = vec3f(
        value_noise(p.zy * 88.0 + p.x * 31.0),
        value_noise(p.xz * 74.0 + p.y * 53.0),
        value_noise(p.xy * 96.0 + p.z * 27.0)) - 0.5;
    let n = normalize(n_geo - 0.10 * near * tilt + 0.52 * fine * chip);

    let grain = value_noise(p.xz * 9.0 + vec2<f32>(p.y * 5.0));
    let speck = value_noise(p.xy * 31.0 + vec2<f32>(p.z * 17.0));
    // Dry outcrops share the slate of the ledges. Creek stones are warmer.
    let damp = 1.0 - smoothstep(kind.tip.w + 0.12, kind.tip.w + 1.3, p.y);
    let granite = mix(kind.root.rgb, kind.tip.rgb, smoothstep(0.25, 0.75, h0 * 0.65 + in.tint * 0.35));
    let woodland = u.ground_colour.w != 0.0;
    let dry = select(vec3f(0.40, 0.48, 0.56), vec3f(0.65, 0.49, 0.32), woodland);
    var albedo = granite * mix(dry, vec3<f32>(1.0), damp);
    albedo *= (0.78 + 0.3 * grain) * (0.9 + 0.22 * speck) * (0.85 + 0.3 * in.hint);
    // Fractures follow the same tilted bedding as the gorge. Pale mineral
    // veins sit just above dark, damp joints. Fade before subpixel speckle.
    let level = p.y + dot(p.xz, vec2<f32>(0.054, -0.032));
    let seam = fract(level * 3.2 + 0.36 * h0 + 0.16 * in.tint);
    let crack = (1.0 - smoothstep(0.02, 0.095, abs(seam - 0.45))) * near;
    let vein = (1.0 - smoothstep(0.01, 0.045, abs(seam - 0.55))) * near;
    albedo *= (1.0 - 0.36 * crack) * (1.0 + 0.31 * vein);
    albedo *= 1.0 + fine * (0.65 * chip.x + 0.45 * chip.z + 0.46 * (speck - 0.5));
    let cap = n_geo.y + (grain - 0.5) * 0.35 + 0.12 * in.shade;
    var lichen = smoothstep(0.24, 0.76, cap) * smoothstep(0.32, 0.64, h0);
    if (woodland) {
        // Lichen also takes hold on the exposed sides. Keep the broken
        // crust out of wet crevices, below the darker moss cushions.
        let crust = 0.47 * grain + 0.26 * speck + 0.27 * h0 + fine * 0.18 * chip.z;
        let exposed = smoothstep(0.38, 0.71, in.rise) * smoothstep(-0.38, 0.28, cap);
        lichen = max(lichen, exposed * smoothstep(0.51, 0.63, crust));
        albedo *= 1.0 + (grain - 0.5) * 0.54 + (speck - 0.5) * 0.43;
    }
    let tuft = h0 + 0.44 * (grain - 0.5) + 0.23 * (speck - 0.5) + 0.1 * fine * chip.y;
    let moss = smoothstep(0.48, 0.81, n_geo.y) * smoothstep(0.40, 0.56, tuft);
    albedo = mix(albedo, vec3<f32>(0.084, 0.095, 0.058), 0.75 * lichen);
    albedo = mix(albedo, kind.accent.rgb * (0.48 + 0.72 * grain + 0.52 * fine * chip.x), moss);
    let hem = in.rise + 0.18 * (h0 - 0.5) + select(0.0, 0.21 * (grain - 0.5), woodland);
    let skirt = (1.0 - damp) * (1.0 - smoothstep(0.27, 0.69, hem));
    albedo = mix(albedo, vec3<f32>(0.032, 0.028, 0.019), skirt);
    let above = p.y - kind.tip.w - 0.04 * (grain - 0.5);
    let wet = 1.0 - smoothstep(0.0, 0.24, above);
    albedo *= 1.0 - 0.5 * wet;

    let towards = u.sun_direction.xyz;
    let ss = screen_occlusion(in.clip.xy, p);
    let sun_seen = min(floor_sunlight(p, n_geo), ss.y) * (1.0 - 0.76 * skirt);
    let terminator = smoothstep(-0.05, 0.12, dot(n_geo, towards));
    let direct = u.sun.rgb * max(dot(n, towards), 0.0) * terminator * sun_seen;
    let under = smoothstep(-0.7, 0.4, n_geo.y) * smoothstep(0.08, 0.39, in.rise);
    let sky_light = ambient(n) * (1.0 - 0.4 * clamp(in.shade, 0.0, 1.0)) * (0.45 + 0.55 * under) * ss.x
        + bank_fill(p, n, ss.x) * (0.28 + 0.89 * under) * (1.0 - 0.62 * skirt);
    let half_way = normalize(towards + to_eye);
    let lit = max(dot(n, half_way), 0.0);
    let gloss = pow(lit, 22.0) * (0.009 + 0.042 * wet) * (1.0 - 0.8 * moss);
    var seen_sky = reflect(-to_eye, n);
    seen_sky.y = abs(seen_sky.y);
    let rim = 1.0 - clamp(dot(n, to_eye), 0.0, 1.0);
    // A little sky on the upper facets. The waterline is a damp gradient,
    // with no bright band around every stone or its reflection.
    let film = wet * smoothstep(0.0, 0.10, above) * (1.0 - 0.75 * moss);
    let sheen = sky_radiance(seen_sky) * (film * (0.008 + 0.024 * rim * rim));
    let radiance = albedo * (sky_light + direct) + u.sun.rgb * (gloss * sun_seen * terminator) + sheen;
    return aerial_haze(p, radiance);
}

@fragment
fn fragment(in: GrowthVarying, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(normalize(in.normal)), 1.0);
    }
    return vec4<f32>(tone(growth_shade(in, front)), in.coverage);
}

/// A reed in the creek's mirror, kept only above the water's plane.
@fragment
fn mirror_fragment(in: GrowthVarying, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    if (in.world.y < kind.tip.w - GROWTH_MIRROR_CLIP) {
        discard;
    }
    return vec4<f32>(tone(growth_shade(in, front)), 1.0);
}

// The dry leaf's two coordinates follow the folds in the mesh. Its age
// band is constant across the blade. Let the fine ribs fade into its face
// once a pixel crosses several of them.
fn dry_lamina(uv: vec2f, footprint: vec2f, age: f32, fleck: f32, wet: f32) -> vec3f {
    let side = abs(uv.x);
    let reach = uv.y;
    let russet = mix(vec3f(0.045, 0.026, 0.011), vec3f(0.146, 0.061, 0.019), age);
    let face = mix(russet, vec3f(0.265, 0.163, 0.056), smoothstep(0.49, 1.0, age));
    let main = 1.0 - smoothstep(0.0, 0.045 + footprint.x, side);
    let ribs = (reach - 0.23 * side - 0.11 * side * side) * 6.0 + 0.13 * uv.x;
    let vein = 1.0 - smoothstep(0.01, 0.09, abs(fract(ribs + 0.5) - 0.5));
    let trace = 1.0 - smoothstep(0.025, 0.11, footprint.y + 0.42 * footprint.x);
    let relief = main * (0.67 - 0.52 * reach) * (0.045 / (0.045 + footprint.x))
        + vein * trace * (1.0 - side) * 0.42;
    return face * (0.83 + 0.37 * fleck + relief - 0.17 * side * side) * (1.0 - 0.54 * wet);
}

@fragment
fn stone_fragment(in: GrowthVarying) -> @location(0) vec4<f32> {
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(normalize(in.normal)), 1.0);
    }
    if (kind.fade.w == 4.0) {
        let n = normalize(in.normal);
        let ss = screen_occlusion(in.clip.xy, in.world);
        let light = min(floor_sunlight(in.world, n), ss.y);
        // The same hollows as the moss under the litter. Each blade has
        // one age tone across its folds, from dark chestnut to faded tan.
        let hollow = value_noise(in.world.xz / 1.1 + vec2f(-3.1, 8.4));
        let wet = smoothstep(0.32, 0.68, hollow);
        let fleck = value_noise(in.world.xz * 110.0);
        let uv = vec2f(in.hint - 3.0, saturate(fract(in.rise) * 2.0 - 0.5));
        let footprint = fwidth(uv);
        var litter = vec3f(0.0);
        if (in.hint > 1.5) {
            litter = dry_lamina(uv, footprint, floor(in.rise) / 15.0, fleck, wet);
        } else if (in.hint >= 0.0) {
            let wood = mix(vec3f(0.039, 0.027, 0.019), vec3f(0.14, 0.057, 0.028), in.rise);
            litter = wood * (1.0 - 0.58 * wet) * in.hint * (0.79 + 0.42 * fleck);
        }
        // The clumps in the litter bed carry one material per triangle.
        // Relief runs along each shoot or scale, including its shaded base.
        if (in.hint < 0.0) {
            let relief = fract(-in.hint);
            let age = 0.65 + 0.65 * in.rise;
            switch u32(-in.hint) {
                case 1u: {
                    let tip = mix(vec3f(0.05, 0.113, 0.022), vec3f(0.173, 0.202, 0.05), in.rise);
                    litter = mix(vec3f(0.018, 0.028, 0.011), tip, relief) * (0.6 + fleck);
                }
                case 2u: { litter = mix(vec3f(0.046, 0.041, 0.016), vec3f(0.07, 0.22, 0.036), relief) * age; }
                case 3u: { litter = mix(vec3f(0.032, 0.018, 0.014), vec3f(0.22, 0.15, 0.087), relief) * age; }
                default: { litter = mix(vec3f(0.023, 0.013, 0.009), vec3f(0.172, 0.089, 0.041), relief) * age; }
            }
        }
        // Both sides take diffuse bounce from the bank under the leaf.
        let bounce = u.sun.rgb * vec3f(1.0, 0.82, 0.6) * 0.012;
        let sky = (ambient(n) * (0.75 + 0.20 * n.y) + bounce) * ss.x
            + bank_fill(in.world, n, ss.x) * 0.71;
        let sun = u.sun.rgb * light * max(dot(n, u.sun_direction.xyz), 0.0);
        return vec4f(tone(aerial_haze(in.world, litter * (sky + sun))), 1.0);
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
