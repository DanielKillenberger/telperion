// What every lit shader is drawn under: the one uniform block, the sun's map
// and the terms all of them share. WGSL has no include, so this prelude is
// concatenated in front of each shader's own stages when the module is built.
//
// Nothing here names a tree. Every appearance value arrives as a number in the
// block below - the material row for the subject, the scene row for the sky,
// the sun and the ground - so a shader has nothing to branch on but the frame.

struct Emitter {
    sphere: vec4f, // centre, radius
    colour: vec4f, // cycle-scaled linear radiance, irradiance gain
    haze: vec4f, // airlight, leaf lustre, throat concentration, reserved
};

struct Uniforms {
    view_projection: mat4x4<f32>,
    /// The clay room's own hemisphere, and its one flat value. `clay.w` is 1
    /// when the frame being drawn is that room rather than the outdoors.
    sky: vec4<f32>,
    ground: vec4<f32>,
    clay: vec4<f32>,
    light_view_projection: mat4x4<f32>,
    shadow_filter: vec4<f32>, // radius in texels, inverse map edge
    shadow_offset: vec4<f32>, // normal displacement in metres
    sun: vec4<f32>,
    /// The direction towards the sun, unit.
    sun_direction: vec4<f32>,
    /// Where the eye stands, and the picture's own axes: a ray through the
    /// frame is the forward axis plus the two edges scaled by the pixel's
    /// place in it, which is how the sky knows which way a pixel looks.
    eye: vec4<f32>,
    ray_right: vec4<f32>,
    ray_up: vec4<f32>,
    ray_forward: vec4<f32>,
    /// The scene row: the sky it stands under and the ground it stands on.
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    ground_colour: vec4<f32>,
    /// The material row: bark colour with its roughness in `w`, the leaf's two
    /// faces with the interior darkening amount in the front's `w`, and the
    /// hue and brightness offsets one leaf may take (low, high, low, high).
    bark: vec4<f32>,
    bark_detail: vec4<f32>,
    leaf_detail: vec4<f32>, // vein scale, contrast, roundness, thickness
    transmission: vec4<f32>, // tint, strength
    leaf_front: vec4<f32>,
    leaf_back: vec4<f32>,
    leaf_variation: vec4<f32>,
    /// The ellipsoid the crown's placements fill. `crown_centre.w` is 1 when a
    /// leaf is darkened by how deep in it stands, and 0 where there is no
    /// crown to be deep in - one leaf on its own is not an interior.
    /// `crown_radii.w` is the share of the crown that is drawn, which is the
    /// share of the sky it keeps from the floor under it: none in bare wood.
    crown_centre: vec4<f32>,
    crown_radii: vec4<f32>,
    /// The box the core quantised every leaf position against, which
    /// `leaf.wgsl` decodes the crown's three-word placements with.
    leaf_box_min: vec4<f32>,
    leaf_box_extent: vec4<f32>,
    fissure: vec4<f32>, // fissure RGB offsets, strength
    crest: vec4<f32>, // crest RGB offsets, strength
    bark_colour_detail: vec4<f32>, // mottle scale, mottle strength, cavity strength, sky occlusion strength
    leaf_colour_detail: vec4<f32>, // mottle scale, mottle strength, cuticle gloss, the margin band's area share
    margin: vec4<f32>, // RGB offsets, width
    /// The plate network: how wide one plate is across the run in metres
    /// before girth stretches it, how far it runs along, how far its face
    /// domes and how far its rim lifts off the furrow beside it.
    plate: vec4<f32>,
    /// What a plate keeps of its own, how far a furrow floor is darkened by
    /// its own crest against the sun, and how far the relief is given depth.
    bark_structure: vec4<f32>, // identity, directional occlusion, depth, reserved
    weathering: vec4<f32>, // RGB offsets, strength
    orientation: vec4<f32>, // RGB offsets, strength
    /// Young wood's own colour, and in `w` the radius below which wood takes
    /// it; zero is a row with no young wood.
    shoot: vec4<f32>,
    /// The leaf lit as a mass: the bend of its lighting normal toward the
    /// crown's outward direction, the sun's wrap past the terminator, the
    /// diffuse share of its transmission, and its sheen. All zero is a card.
    canopy: vec4<f32>,
    /// Sky loss through one crown radius, local shade, organ draw, reserved.
    crown_shade: vec4<f32>,
    /// Smooth bark: a lichen patch's colour and how far it covers the bark,
    /// the size of the cells its patches scatter over and the share holding
    /// one, lenticel dash rows per metre, the longest dash, its strength and
    /// its tint, and the inner bark a peeled strip shows with how far strips
    /// curl away.
    lichen: vec4<f32>, // RGB, strength
    lichen_detail: vec4<f32>, // cell size, coverage, reserved, reserved
    lenticel: vec4<f32>, // rows per metre, length, strength, tint
    peel: vec4<f32>, // RGB, curl
    /// What the bark and the cuticle mirror of the sun at normal incidence,
    /// the foot of each material's one highlight.
    reflectance: vec4<f32>, // bark, leaf, margin, the group's roughness
    /// The grain below the relief: the bark's cell size in metres and its
    /// strength, the leaf's cells per leaf length and its strength.
    grain: vec4<f32>,
    plate_profile: vec4<f32>, // edge shape, reserved, reserved, reserved
    /// The colour a withered leaf turns to, both faces alike, and how far
    /// it has turned: the dead fronds a rosette keeps below its living
    /// crown, wholly, and a falling leaf in autumn (fn-270 R5c).
    leaf_dead: vec4<f32>, // RGB, how far
    /// Old bark: its colour and the furrow strength it takes, the radius it
    /// starts at with the span it turns over, and the height above the foot
    /// where it starts giving way to upper bark with the span it fades over.
    mature: vec4<f32>, // RGB, furrow strength
    mature_radius: vec4<f32>, // radius start, radius span, upper bark height, upper bark span
    /// The supernatural group's mirror on a leaf's underside: its tint and
    /// its reflectance at normal incidence. The margin's reflectance and
    /// both mirrors' roughness are `reflectance.zw`. Zero on every natural
    /// leaf and on every flower.
    leaf_reflection: vec4<f32>, // back tint RGB, back reflectance
    /// A floret's eye: the colour its petals turn toward at their base, and
    /// the share of their length it reaches. Zero on every leaf.
    bloom_eye: vec4<f32>, // eye RGB, share of the petal
    /// A floret's stalks (fn-253): the rachis's length, its droop, the
    /// stamen's half width the stalks narrow to, and the pedicel's length.
    /// Zero on every leaf; the organ's rachis instances are none there.
    stalk: vec4<f32>,
    /// The scene row's air: the glow round the sun as a multiple of it, the
    /// distance in metres the far floor hazes over (zero hazes none), and
    /// the ground disc's reach; and the ground's dry colour with how far the
    /// ground turns toward it (zero is the flat ground colour).
    atmosphere: vec4<f32>, // glow, haze distance, ground reach, reserved
    ground_dry: vec4<f32>, // RGB, variation
    /// Consumer wind control (`fn-388`): `(dir_x, dir_z, strength, time_s)`.
    wind: vec4<f32>,
    /// Core `MotionRig` trunk terms: `(height, trunk_compliance, trunk_freq, gust)`.
    motion_trunk: vec4<f32>,
    /// Core `MotionRig` branch/leaf terms: `(branch_compliance, branch_freq, flutter_amp, flex_radius)`.
    motion_branch: vec4<f32>,
    /// Core `MotionRig` spatial gust term: `(gust_wavelength, reserved, reserved, reserved)`.
    motion_gust: vec4<f32>,
    sources: array<Emitter,2>,
    emission: vec4f,
    dew: vec4f, // seconds, fall speed, radius, effective count
    atlas_layers: vec4<u32>, // bark, leaf, reserved, reserved
    /// A contact holds the limbs off rest with no wind to open their sway.
    contact: vec4<f32>, // posed, reserved, reserved, reserved
};

@group(0) @binding(0) var<uniform> u: Uniforms;
/// The sky as light: the scene's sky and the ground under it, baked into a
/// cube whose levels run from a mirror's view to diffuse light (`ibl.rs`).
@group(0) @binding(1) var sky_map: texture_cube<f32>;
@group(0) @binding(2) var sky_sampler: sampler;
/// Half-resolution GTAO (`.r`), screen-space sun contact shadow (`.g`),
/// half-res linear depth (`.b`), and active flag (`.a > 0.5`).
@group(0) @binding(3) var ssao_tex: texture_2d<f32>;

/// The cube's sharpest face in texels, and its last level, the diffuse one.
const SKY_FACE = 64u;
const SKY_ROUGHEST = 3.0;

@group(2) @binding(0) var shadow_map: texture_depth_2d;
@group(2) @binding(1) var shadow_sampler: sampler_comparison;

/// Whether this frame is the clay room rather than the outdoors. The room is
/// the neutral inspection the look must never be allowed to replace: no sun,
/// no material, no depth term and no tone map.
fn is_clay() -> bool {
    return u.clay.w > 0.5;
}

/// Deterministic interleaved gradient noise in `[0, 1)` for rotated PCSS kernels.
fn shadow_ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

/// Depth-aware 4-tap bilateral upsample of half-res GTAO (`.x`, indirect only)
/// and screen-space sun contact shadow (`.y`, direct only). Returns `(1, 1)`
/// immediately when dormant (Clay, `View::Leaf`, mirror pass) or on depth
/// discontinuity (un-prepassed foreground foliage over distant ground).
fn screen_occlusion(clip_xy: vec2<f32>, world_pos: vec3<f32>) -> vec2<f32> {
    let probe = textureLoad(ssao_tex, vec2<i32>(0, 0), 0);
    if (probe.a < 0.5) {
        return vec2<f32>(1.0);
    }
    let dims = vec2<i32>(textureDimensions(ssao_tex, 0));
    let fcoord = clip_xy * 0.5 - vec2<f32>(0.5);
    let base = vec2<i32>(floor(fcoord));
    let frac = fract(fcoord);
    let z_frag = max(dot(world_pos - u.eye.xyz, u.ray_forward.xyz), 0.02);
    let inv_z = 1.0 / z_frag;

    let c00 = clamp(base, vec2<i32>(0), dims - vec2<i32>(1));
    let c10 = clamp(base + vec2<i32>(1, 0), vec2<i32>(0), dims - vec2<i32>(1));
    let c01 = clamp(base + vec2<i32>(0, 1), vec2<i32>(0), dims - vec2<i32>(1));
    let c11 = clamp(base + vec2<i32>(1, 1), vec2<i32>(0), dims - vec2<i32>(1));

    let t00 = textureLoad(ssao_tex, c00, 0);
    let t10 = textureLoad(ssao_tex, c10, 0);
    let t01 = textureLoad(ssao_tex, c01, 0);
    let t11 = textureLoad(ssao_tex, c11, 0);

    let s00 = (1.0 - frac.x) * (1.0 - frac.y);
    let s10 = frac.x * (1.0 - frac.y);
    let s01 = (1.0 - frac.x) * frac.y;
    let s11 = frac.x * frac.y;

    let d00 = select(0.0, 1.0 / (0.002 + abs(t00.b - z_frag) * inv_z * 24.0), t00.b > 0.0);
    let d10 = select(0.0, 1.0 / (0.002 + abs(t10.b - z_frag) * inv_z * 24.0), t10.b > 0.0);
    let d01 = select(0.0, 1.0 / (0.002 + abs(t01.b - z_frag) * inv_z * 24.0), t01.b > 0.0);
    let d11 = select(0.0, 1.0 / (0.002 + abs(t11.b - z_frag) * inv_z * 24.0), t11.b > 0.0);

    let w00 = s00 * d00;
    let w10 = s10 * d10;
    let w01 = s01 * d01;
    let w11 = s11 * d11;
    let w_sum = w00 + w10 + w01 + w11;
    if (w_sum < 0.08) {
        return vec2<f32>(1.0);
    }
    let upsampled = (t00.rg * w00 + t10.rg * w10 + t01.rg * w01 + t11.rg * w11) / w_sum;
    let confidence = smoothstep(0.08, 0.40, w_sum);
    return mix(vec2<f32>(1.0), upsampled, confidence);
}

/// Vogel-disk unit offset for tap `i` of `count`, rotated by `angle` radians.
fn shadow_vogel(i: u32, count: f32, angle: f32) -> vec2<f32> {
    let r = sqrt((f32(i) + 0.5) / count);
    let theta = f32(i) * 2.39996323 + angle;
    return vec2<f32>(cos(theta), sin(theta)) * r;
}

/// Contact-hardening PCSS evaluation on `shadow_map` (`texture_depth_2d`):
/// 8-tap blocker search via `textureLoad` (early-outs when fully sunlit)
/// followed by 12-tap rotated Vogel-disk hardware comparison PCF whose radius
/// scales continuously with physical blocker distance along the sun ray.
fn pcss_main_shadow(
    uv: vec2<f32>,
    z: f32,
    light_mat: mat4x4<f32>,
    texel_inv: f32,
    filter_texels: f32,
    sun_tan: f32,
    angle: f32,
) -> f32 {
    let dims = vec2<i32>(textureDimensions(shadow_map, 0));
    let dims_f = vec2<f32>(dims);
    let filter_scale = max(filter_texels * 0.5, 0.25);
    let search_uv = clamp(5.5 * filter_scale, 2.0, 9.0) * texel_inv;
    var blocker_sum = 0.0;
    var blocker_count = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let tap_uv = uv + shadow_vogel(i, 8.0, angle) * search_uv;
        if (all(tap_uv >= vec2<f32>(0.0)) && all(tap_uv <= vec2<f32>(1.0))) {
            let px = clamp(vec2<i32>(tap_uv * dims_f), vec2<i32>(0), dims - vec2<i32>(1));
            let d = textureLoad(shadow_map, px, 0);
            if (d < z - 0.00015) {
                blocker_sum += d;
                blocker_count += 1.0;
            }
        }
    }
    if (blocker_count < 0.5) {
        return 1.0;
    }
    let avg_blocker = blocker_sum / blocker_count;
    let dz_per_m = length(vec3<f32>(light_mat[0].z, light_mat[1].z, light_mat[2].z));
    let du_per_m = 0.5 * length(vec3<f32>(light_mat[0].x, light_mat[1].x, light_mat[2].x));
    let blocker_m = max(z - avg_blocker, 0.0) / max(dz_per_m, 1e-6);
    let penumbra_uv = clamp(
        blocker_m * sun_tan * du_per_m,
        0.55 * texel_inv,
        clamp(6.5 * filter_scale, 2.0, 11.0) * texel_inv,
    );
    var sum = 0.0;
    for (var i = 0u; i < 12u; i++) {
        let tap = uv + shadow_vogel(i, 12.0, angle + 1.13) * penumbra_uv;
        if (any(tap < vec2<f32>(0.0)) || any(tap > vec2<f32>(1.0))) {
            sum += 1.0;
        } else {
            sum += textureSampleCompareLevel(shadow_map, shadow_sampler, tap, z);
        }
    }
    return sum / 12.0;
}

/// The normal-offset receiver against the shadow map: uses contact-hardening
/// PCSS when `u.shadow_filter.z > 0` and `u.shadow_filter.x > 0`, falling back
/// to the exact box average when `u.shadow_filter.z == 0` (unit kernel probe)
/// or single tap when `u.shadow_filter.x <= 0`.
fn sunlight_at(world: vec3<f32>, normal: vec3<f32>, screen_xy: vec2<f32>) -> f32 {
    let receiver = world + normal * u.shadow_offset.x;
    let position = u.light_view_projection * vec4<f32>(receiver, 1.0);
    let ndc = position.xyz / position.w;
    let uv = vec2<f32>(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y);
    if (ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let radius = i32(u.shadow_filter.x);
    if (radius <= 0) {
        if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
            return 1.0;
        }
        return textureSampleCompareLevel(shadow_map, shadow_sampler, uv, ndc.z);
    }
    if (u.shadow_filter.z > 0.0) {
        return pcss_main_shadow(
            uv,
            ndc.z,
            u.light_view_projection,
            u.shadow_filter.y,
            f32(radius),
            u.shadow_filter.z,
            0.37,
        );
    }
    var sum = 0.0;
    for (var y = -radius; y <= radius; y += 1) {
        for (var x = -radius; x <= radius; x += 1) {
            let tap = uv + vec2<f32>(f32(x), f32(y)) * u.shadow_filter.y;
            if (any(tap < vec2<f32>(0.0)) || any(tap > vec2<f32>(1.0))) {
                sum += 1.0;
            } else {
                sum += textureSampleCompareLevel(shadow_map, shadow_sampler, tap, ndc.z);
            }
        }
    }
    let width = f32(2 * radius + 1);
    return sum / (width * width);
}

fn sunlight(world: vec3<f32>, normal: vec3<f32>) -> f32 {
    let screen_xy = floor((u.view_projection * vec4<f32>(world, 1.0)).xy * 1024.0);
    return sunlight_at(world, normal, screen_xy);
}

/// The clay room's light: one neutral hemisphere and nothing else, so form
/// reads off the surface normal with no key for weak geometry to hide behind.
fn clay_light(n: vec3<f32>) -> vec3<f32> {
    return mix(u.ground.rgb, u.sky.rgb, 0.5 + 0.5 * n.y);
}

// A soft sphere's projected area falls as inverse distance squared.
// Inside the source the incident hemisphere becomes isotropic.
fn bloom_light(world: vec3f, n: vec3f) -> vec3f {
    var sum = vec3f(0.0);
    for (var i=0u; i<2u; i++) {
        let s = u.sources[i];
        if (s.colour.w > 0.0) {
            let to = s.sphere.xyz - world;
            let r2 = s.sphere.w * s.sphere.w;
            let area = r2 / (r2 + dot(to,to));
            let facing = saturate(dot(n,to) * inverseSqrt(r2 + dot(to,to)));
            sum += s.colour.rgb * (s.colour.w * area * mix(facing,1.0,area));
        }
    }
    return sum;
}

// Integrate (1 + distance²)^(-5/2) in crown radii along the visible
// ray. With q = 1 + perpendicular² the normalized primitive is
// w*(1.5 - 0.5*w²)/q², w = x/sqrt(q+x²).
fn airlight(ray: vec3f, far: f32) -> vec3f {
    var sum = vec3f(0.0);
    for (var i=0u; i<2u; i++) {
        let s = u.sources[i];
        if (s.haze.x > 0.0) {
            let to = (s.sphere.xyz - u.eye.xyz) / s.sphere.w;
            let mid = dot(ray,to);
            let across = to - ray * mid;
            let q = 1.0 + dot(across,across);
            let end = far / s.sphere.w - mid;
            let x = vec2f(end,mid);
            let w = x * inverseSqrt(q + x*x);
            let integral = dot(w,vec2f(1.5) - 0.5*w*w);
            sum += s.colour.rgb * (s.haze.x * 0.5 * integral / (q*q));
        }
    }
    return sum;
}

fn veil(world: vec3f) -> vec3f {
    let delta = world - u.eye.xyz;
    let d = max(length(delta),1e-6);
    return airlight(delta/d,d);
}

/// The diffuse light a surface of this normal takes from the scene round
/// it: the sky's radiance weighted by the cosine about the normal, brighter
/// toward the sun's side, and the sunlit ground's bounce from below.
fn ibl_diffuse(n: vec3<f32>) -> vec3<f32> {
    return textureSampleLevel(sky_map, sky_sampler, n, SKY_ROUGHEST).rgb;
}

/// What a surface of this roughness mirrors along `r`: the scene itself at
/// nought, gathered through a wider cone as it roughens, and the diffuse
/// light at one. The sun's disc is not in it; its highlight is the key's.
fn ibl_specular(r: vec3<f32>, roughness: f32) -> vec3<f32> {
    let level = clamp(roughness, 0.0, 1.0) * SKY_ROUGHEST;
    return textureSampleLevel(sky_map, sky_sampler, r, level).rgb;
}

/// What a surface of this normal takes from everything that is not the sun:
/// the sky over it, and what the ground throws back under it.
fn ambient(n: vec3<f32>) -> vec3<f32> {
    return ibl_diffuse(n);
}

/// How deep a point stands inside the crown: one at the centre of the
/// ellipsoid the placements fill, nought at its shell and outside it. The
/// leaf's placement supplies one depth at every level; wood uses its fragment.
fn depth_in_crown(position: vec3<f32>) -> f32 {
    if (u.crown_centre.w < 0.5) {
        return 0.0;
    }
    let offset = (position - u.crown_centre.xyz) / max(u.crown_radii.xyz, vec3<f32>(1e-6));
    return 1.0 - clamp(length(offset), 0.0, 1.0);
}

// Only the sky hemisphere is hidden by the crown.
fn occluded_ambient(n: vec3<f32>, depth: f32) -> vec3<f32> {
    let sky = 0.5 * (u.sky_zenith.rgb + u.sky_horizon.rgb);
    return ambient(n) - sky * (0.5 + 0.5 * n.y) * u.bark_colour_detail.w * depth;
}

/// The sun on a surface of this normal, shadowed by the map it threw.
fn key(n: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    return u.sun.rgb * max(dot(n, u.sun_direction.xyz), 0.0) * sunlight(world, n);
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

/// A lit stage's radiance on its way to the frame. The frame is a float
/// picture and the one post pass rolls it into the display's range
/// (`hdr_post.wgsl`), so nothing is toned here: radiance passes through
/// as it is.
fn tone(colour: vec3<f32>) -> vec3<f32> {
    return colour;
}

/// Two unrelated values in 0..1 from one identity, by integer hash. The
/// identity is the leaf's placement index, which every level of the ladder
/// hands the shader alike, so a leaf keeps its own colour when its level
/// changes and the crown does not shimmer as the camera moves.
fn vary(id: u32) -> vec2<f32> {
    var h = id * 747796405u + 2891336453u;
    h = ((h >> ((h >> 28u) + 4u)) ^ h) * 277803737u;
    h = h ^ (h >> 22u);
    let second = (h ^ 61u) * 2654435761u;
    return vec2<f32>(f32(h >> 8u), f32(second >> 8u)) / 16777216.0;
}

/// A colour turned about the grey axis by a fraction of the colour circle:
/// Rodrigues' rotation, which needs no trip through HSV and leaves a grey
/// exactly where it was. Negative channels are clamped away by the caller.
fn hue_shift(colour: vec3<f32>, turns: f32) -> vec3<f32> {
    let axis = vec3<f32>(0.5773503);
    let angle = turns * 6.2831855;
    return colour * cos(angle)
        + cross(axis, colour) * sin(angle)
        + axis * dot(axis, colour) * (1.0 - cos(angle));
}

// Filtered value noise shared by wood relief and leaf/wood colour.
fn bark_hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn bark_noise(t: f32) -> f32 {
    let cell = floor(t);
    let f = fract(t);
    return mix(bark_hash(vec2(cell, 7.0)), bark_hash(vec2(cell + 1.0, 7.0)),
        f * f * (3.0 - 2.0 * f));
}

// Independent axial/circumferential noise avoids diagonal waves in the cuts.
fn bark_noise2(p: vec2<f32>) -> f32 {
    let c = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    return mix(mix(bark_hash(c), bark_hash(c + vec2(1.0, 0.0)), w.x),
        mix(bark_hash(c + vec2(0.0, 1.0)), bark_hash(c + vec2(1.0)), w.x), w.y);
}

// A whole wavelength starts fading only below two pixels, reaching its mean
// at one. Profiles are averaged independently of this final band rejection.
fn bark_pass(footprint: f32) -> f32 {
    return 1.0 - smoothstep(0.5, 1.0, footprint);
}

fn bark_noise_filtered(t: f32, footprint: f32) -> f32 {
    // Alternating lattice values have a two-cell wavelength. Filtering the
    // final warped field averages the profile; fading the warp itself before
    // that wavelength is unresolved would move the coarse outlines.
    return 0.5 + (bark_noise(t) - 0.5) * bark_pass(footprint * 0.5);
}

fn bark_noise2_filtered(p: vec2<f32>, footprint: vec2<f32>) -> f32 {
    let retained = bark_pass(max(footprint.x, footprint.y) * 0.5);
    // A fully rejected band returns its exact mean; avoid four hashes
    // when the filtered value is already known.
    if (retained <= 0.0) { return 0.5; }
    return 0.5 + (bark_noise2(p) - 0.5) * retained;
}

// The lattice basis one value of the noise above is weighted by: a
// smoothstep rising over the cell before its point and falling over the
// cell after, and its antiderivative from far below.
fn bark_basis(v: f32) -> f32 {
    if (v <= -1.0 || v >= 1.0) { return 0.0; }
    let f = select(v, 1.0 + v, v < 0.0);
    let s = f * f * (3.0 - 2.0 * f);
    return select(1.0 - s, s, v < 0.0);
}

fn bark_basis_integral(v: f32) -> f32 {
    if (v <= -1.0) { return 0.0; }
    if (v >= 1.0) { return 1.0; }
    if (v < 0.0) {
        let f = 1.0 + v;
        return f * f * f * (1.0 - 0.5 * f);
    }
    return 0.5 + v - v * v * v * (1.0 - 0.5 * v);
}

// The most lattice points the box below spans on one axis: a box of three
// cells, past which the window stops growing and the value is the
// three-cell average about the point, within a third of the noise's
// deviation of the mean it converges to.
const BARK_BOX_REACH = 4;

// The noise above averaged over a box of `width` cells on each axis, with
// its gradient: the box integral of every lattice value's basis, exact, so a
// half-size draw reads the box mean of the four full-size samples it stands
// for and a term linear in this noise agrees across resolution by
// construction, and leaves only by that averaging. The window grows with
// the box, so the cost a pixel pays rises as the pixels fall; a box under a
// thousandth of a cell is the point sample, which is what it averages to.
fn bark_noise2_box(p: vec2<f32>, width: vec2<f32>) -> vec3<f32> {
    let w = clamp(width, vec2(0.0), vec2(f32(BARK_BOX_REACH - 1)));
    if (max(w.x, w.y) < 0.001) {
        let c = floor(p);
        let f = fract(p);
        let a = bark_hash(c);
        let b = bark_hash(c + vec2(1.0, 0.0));
        let d = bark_hash(c + vec2(0.0, 1.0));
        let e = bark_hash(c + vec2(1.0));
        let wx = f.x * f.x * (3.0 - 2.0 * f.x);
        let wy = f.y * f.y * (3.0 - 2.0 * f.y);
        let dwx = 6.0 * f.x * (1.0 - f.x);
        let dwy = 6.0 * f.y * (1.0 - f.y);
        let value = mix(mix(a, b, wx), mix(d, e, wx), wy);
        return vec3(value, mix(b - a, e - d, wy) * dwx, (mix(d, e, wx) - mix(a, b, wx)) * dwy);
    }
    let low = p - 0.5 * w;
    let high = p + 0.5 * w;
    let first = floor(low);
    let count = min(vec2<i32>(ceil(high) - first) + vec2(1), vec2(BARK_BOX_REACH));
    var weight_x: array<f32, BARK_BOX_REACH>;
    var weight_y: array<f32, BARK_BOX_REACH>;
    var slope_x: array<f32, BARK_BOX_REACH>;
    var slope_y: array<f32, BARK_BOX_REACH>;
    for (var i = 0; i < BARK_BOX_REACH; i++) {
        let site = first + f32(i);
        weight_x[i] = bark_basis_integral(high.x - site.x) - bark_basis_integral(low.x - site.x);
        weight_y[i] = bark_basis_integral(high.y - site.y) - bark_basis_integral(low.y - site.y);
        slope_x[i] = bark_basis(high.x - site.x) - bark_basis(low.x - site.x);
        slope_y[i] = bark_basis(high.y - site.y) - bark_basis(low.y - site.y);
    }
    var total = vec3(0.0);
    for (var y = 0; y < count.y; y++) {
        var row = vec2(0.0);
        for (var x = 0; x < count.x; x++) {
            let value = bark_hash(first + vec2(f32(x), f32(y)));
            row += vec2(weight_x[x], slope_x[x]) * value;
        }
        total += vec3(weight_y[y] * row.x, weight_y[y] * row.y, slope_y[y] * row.x);
    }
    let area = max(w.x, 0.001) * max(w.y, 0.001);
    return vec3(total.x / area, total.y / area, total.z / area);
}

// Whether one of a scattered set - a lichen patch, a lenticel, a peeled
// strip - is present, as a ramp on its own hash rather than a step, so a walk
// between two shares fades it in rather than popping it. At a share of
// nought none is present and at one every one is.
fn smooth_presence(share: f32, own: f32) -> f32 {
    return clamp((1.1 * share - own) / 0.1, 0.0, 1.0);
}

// The ramp's mean over every spot: the share, less half the ramp at each end.
fn smooth_share(share: f32) -> f32 {
    let x = 1.1 * share;
    if (x < 0.1) { return 5.0 * x * x; }
    let over = max(x - 1.0, 0.0);
    return x - 0.05 - 5.0 * over * over;
}

/// The air a ray crosses on its way out of the atmosphere, in the air
/// straight up: one at the zenith and about forty along the horizon
/// (Rozenberg's fit to the curved atmosphere).
fn air_mass(height: f32) -> f32 {
    let y = clamp(height, 0.0, 1.0);
    return 1.0 / (y + 0.025 * exp(-11.0 * y));
}

/// How far a sky colour has turned from the zenith's to the horizon's along
/// a ray this high: the air's scattered light saturating as the ray crosses
/// more of it, so most of the change is in the last few degrees.
const RAYLEIGH_DEPTH = 0.1;
/// The share of the sky's light scattered once, which keeps the Rayleigh
/// phase's shape; the rest has been scattered round until it has none.
const RAYLEIGH_SINGLE = 0.5;
/// The haze's forward lean (Henyey and Greenstein's g) and how much of the
/// sun a glow of one throws at its peak.
const MIE_LEAN = 0.76;
const MIE_SHARE = 0.045;

/// The sky's radiance along a direction, shaped by the air and coloured by
/// the row: Rayleigh scatter turning the row's zenith into its horizon with
/// the air crossed, darkest a quarter turn from the sun as its phase has
/// it, and the haze's glow round the sun over that. Below the horizon the
/// sky is the horizon, which is what the far floor fades into, so the
/// skyline draws no seam. The row's zenith is the sky straight up.
fn sky_radiance(direction: vec3<f32>) -> vec3<f32> {
    let depth = 1.0 - exp(-RAYLEIGH_DEPTH * (air_mass(direction.y) - 1.0));
    let gradient = mix(u.sky_zenith.rgb, u.sky_horizon.rgb, depth);
    let cosine = dot(direction, u.sun_direction.xyz);
    let overhead = u.sun_direction.y;
    let phase = (1.0 + cosine * cosine) / (1.0 + overhead * overhead);
    return gradient * mix(1.0, phase, RAYLEIGH_SINGLE) + sun_glow_radiance(direction);
}

/// The glow round the sun: sunlight the haze throws forward (Mie scatter,
/// as Henyey and Greenstein have it), a tight aureole on a broad skirt, as a
/// multiple of the sun the row states. A glow of nought is none.
fn sun_glow_radiance(direction: vec3<f32>) -> vec3<f32> {
    let g = MIE_LEAN;
    let cosine = dot(direction, u.sun_direction.xyz);
    let d = max(1.0 + g * g - 2.0 * g * cosine, 1e-4);
    let forward = (1.0 - g * g) / (12.566371 * d * sqrt(d));
    return u.sun.rgb * (u.atmosphere.x * MIE_SHARE * forward);
}

/// The clear blue of a valley's mid sky (fn-393): the row's zenith opened
/// toward cerulean as far as the zenith is blue, so a grey sky stays grey.
fn valley_cerulean() -> vec3<f32> {
    let z = u.sky_zenith.rgb;
    let blue = clamp((z.b - z.r) * 2.5, 0.0, 1.0);
    return mix(z, z * vec3<f32>(3.2, 2.3, 1.35), blue);
}

/// The valley's clear sky (fn-393): the row's horizon at the skyline, so
/// the haze below it draws no seam, held only through a thin luminous
/// apricot ribbon (y 0 to 0.045) and opening fast into a clean alpine
/// cerulean by y 0.14 (about 8 degrees), deepening to the zenith overhead.
/// The blend runs in log space, so gold and blue meet as a soft blue rather
/// than a muddy grey; an aerial view looking down still sees blue over the
/// ridges. The valley's sky draws it and the sky's baked light holds it.
fn valley_gradient(direction: vec3<f32>) -> vec3<f32> {
    let y = clamp(direction.y, 0.0, 1.0);
    let horizon = max(u.sky_horizon.rgb, vec3<f32>(1e-4));
    let cerulean = max(valley_cerulean(), vec3<f32>(1e-4));
    let up = smoothstep(0.03, 0.14, y);
    let open = exp(mix(log(horizon), log(cerulean), up));
    let high = mix(open, u.sky_zenith.rgb, 0.85 * smoothstep(0.32, 1.0, y));
    let band = smoothstep(0.0, 0.012, y) * (1.0 - smoothstep(0.025, 0.045, y));
    let apricot = horizon * vec3<f32>(1.08, 0.88, 0.64);
    return mix(high, apricot, 0.6 * band) + sun_glow_radiance(direction);
}

/// A reflection of the scene along `dir`, without the solar disc (the
/// direct highlight accounts for it): the sky's baked light, the scene
/// itself on a polished surface and the diffuse hemisphere on a rough one.
/// The creek's mirror and a leaf's polished underside read the same sky.
fn valley_env_radiance(dir: vec3<f32>, roughness: f32) -> vec3<f32> {
    return ibl_specular(dir, roughness);
}

/// The low sun's forward scatter in the air between the eye and a far
/// surface (fn-393): warm light thrown toward the eye the more nearly it
/// looks into the sun, as far as `atmosphere.w` asks. Nought on every frame
/// that does not ask, which is every frame but a sculpted valley's, so the
/// haze it is added to is the plain skyline there.
fn haze_scatter(view_dir: vec3<f32>) -> vec3<f32> {
    let facing = max(dot(view_dir, u.sun_direction.xyz), 0.0);
    let forward = facing * facing * facing * facing * facing;
    return u.sun.rgb * (0.22 * forward * u.atmosphere.w);
}

/// Aerial haze over a lit forest surface, shared by its wood, leaves and
/// ground so a ridge and the trees on it fade alike. Without a sculpted
/// valley (`atmosphere.w` nought) it is the skyline's colour over distance
/// past 60 m, exactly as before. A valley's authored visibility controls
/// both how soon the veil starts and how much of a far ridge it hides.
fn aerial_haze(world: vec3<f32>, radiance: vec3<f32>) -> vec3<f32> {
    let reach = u.atmosphere.y;
    if (reach <= 0.0) {
        return radiance;
    }
    let delta = world - u.eye.xyz;
    let dist = length(delta);
    let view = delta / max(dist, 1e-6);
    let beyond = max(dist - 60.0, 0.0);
    let plain = (1.0 - exp(-beyond / max(reach * 2.0, 1.0))) * 0.72;
    let across = vec3<f32>(delta.x, 0.0, delta.z);
    let skyline = sky_radiance(across / max(length(across), 1e-6));
    let valley = u.atmosphere.w;
    // The 680 m reference retains its 0.36 veil. Density tends to two
    // in short visibility, keeping some ridge contrast even in mist.
    let density = 1360.0 / (680.0 + reach);
    let optical_distance = dist * density;
    // In short visibility ease in only the first veil. Rejoin the
    // original curve once forward scatter is fully developed.
    let onset = smoothstep(100.0, 260.0, optical_distance);
    let mist = smoothstep(1.0, 1.6, density);
    let far = smoothstep(130.0, 540.0, optical_distance) * mix(1.0, onset, mist);
    let factor = mix(plain, 0.36 * density * far, valley);
    let scatter = haze_scatter(view) * mix(1.0, onset, valley);
    let blue = sqrt(max(u.sky_horizon.rgb * valley_cerulean(), vec3<f32>(0.0))) * 1.25;
    let level = normalize(across + vec3<f32>(0.0, 1e-6, 0.0));
    let away = 1.0 - max(dot(level, u.sun_direction.xyz), 0.0);
    let veil = mix(skyline, blue, 0.45 * away * valley) + scatter;
    return mix(radiance, veil, factor);
}

/// The ground's tonal field at a place on it, in 0..1: value noise on the leaf
/// colour hash over three octaves, about thirty, ten and four metres across,
/// each turned and slid off the grid of the one before so no lattice lines up.
fn ground_field(place: vec2<f32>) -> f32 {
    let turn = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
    let broad = value_noise(place / 31.0);
    let middle = value_noise(turn * place / 11.0 + vec2<f32>(17.3, 5.1));
    let fine = value_noise(turn * turn * place / 4.0 + vec2<f32>(-3.7, 11.9));
    return 0.55 * broad + 0.3 * middle + 0.15 * fine;
}

/// Smooth value noise in 0..1: the hashes of the four lattice corners round a
/// point, eased between. The corners are whole cells, so the same place is
/// the same value on every frame and every device that hashes alike.
fn value_noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = p - cell;
    let w = f * f * (3.0 - 2.0 * f);
    let c = vec2<i32>(cell);
    let below = mix(lattice_value(c), lattice_value(c + vec2<i32>(1, 0)), w.x);
    let above = mix(lattice_value(c + vec2<i32>(0, 1)), lattice_value(c + vec2<i32>(1, 1)), w.x);
    return mix(below, above, w.y);
}

fn lattice_value(c: vec2<i32>) -> f32 {
    return vary((bitcast<u32>(c.x) * 73856093u) ^ (bitcast<u32>(c.y) * 19349663u)).x;
}

/// Ordered 4x4 Bayer screen-door threshold strictly inside (0, 1) for
/// complementary Mid/Hero LOD crossfades and smooth tree fade-in.
fn bayer4x4(p: vec2<f32>) -> f32 {
    let x = u32(p.x) & 3u;
    let y = u32(p.y) & 3u;
    let q = x ^ y;
    let v = ((q & 1u) << 3u) | ((y & 1u) << 2u) | (q & 2u) | ((y & 2u) >> 1u);
    return (f32(v) + 0.5) * (1.0 / 16.0);
}

/// True when a Mid/Far batched pixel is discarded by screen-door fade:
/// `fade > 0` dissolves Mid out as Hero dissolves in (exact complement of
/// `bayer4x4 >= fade`), and `fade < 0` fades a newly streamed tree in.
fn mid_fade_discard(clip: vec4<f32>, fade: f32) -> bool {
    if (fade > 0.0) {
        return bayer4x4(clip.xy) < fade;
    }
    if (fade < 0.0) {
        return bayer4x4(clip.xy) >= (1.0 + fade);
    }
    return false;
}

// Lit group 2. Texture arrays use linear RGBA8 with ten mip levels.
@group(2) @binding(4) var bark_atlas_a: texture_2d_array<f32>;
@group(2) @binding(5) var bark_atlas_b: texture_2d_array<f32>;
@group(2) @binding(6) var leaf_atlas_a: texture_2d_array<f32>;
@group(2) @binding(7) var leaf_atlas_b: texture_2d_array<f32>;
@group(2) @binding(8) var bark_repeat: sampler;
@group(2) @binding(9) var leaf_clamp: sampler;
