// Canopy light exchange and WebGPU derivative helpers.
// Canonical `crown_outward`, `canopy_normal`, `wrapped`, `sheen`, `highlight`,
// `leaf_roughness`, `leaf_filter`, `leaf_detail_fields`, `leaf_alpha_eval`,
// `leaf_margin_eval`, `leaf_pigment`, `cuticle_ggx`, `cuticle_glint`,
// and `leaf_optical_transmittance` live in `telperion-materials`
// (`material_math.wgsl`), and the light a leaf and the wood take from the crown
// around them beside it (`crown_light.wgsl`).

// All indirect paths see the same blocked sky. Compare their
// requests under a unit sky before applying the scene's radiance.
// Split an oversubscribed channel in proportion, never amplify a dim one.
struct LeafSky {
    access: vec3f,
    neighbours: vec3f,
    share: vec3f,
    excess_below: vec3f,
}

// Wrapping the horizon redistributes the sky already in the cube.
// Under a uniform sky the upward fraction of a diffuse hemisphere is
// (1 + y)/2. Only share it with the wrap where their sum exceeds one.
fn sky_request(y: f32, wrap: f32, thickness: f32) -> f32 {
    let full = LeafShade(1.0, 1.0, 1.0, 1.0);
    let dark = LeafLight(vec3f(0.0), vec3f(0.0), 0.0);
    let cube = vec3f(0.5 + 0.5 * y);
    return max(1.0, leaf_open_light(full, dark, cube, vec3f(1.0), y, wrap, thickness).x);
}

fn leaf_sky(shade: LeafShade, overhead: f32, bounce: vec3f, strength: f32,
    recorded: bool, transmission: vec3f, neighbour_fill: f32, y: f32, sky_weight: f32) -> LeafSky {
    let neighbours = leaf_neighbours(shade, vec3f(shade.ambient * neighbour_fill), bounce, transmission);
    if (!recorded) {
        return LeafSky(vec3f(1.0), neighbours, vec3f(1.0), vec3f(0.0));
    }
    let covered = (1.0 - shade.sky) * saturate(2.4 * strength);
    let scattered = covered * (0.07 * LEAF_TISSUE + 0.4 * bounce);
    let canopy = bounce * (shade.ambient * shade.exposed);
    // The light below a leaf mixes floor and indirect sky. Ask for
    // the latter alone by setting the ground and sun to black.
    let z = vec3f(0.0);
    let indirect = leaf_light(vec3f(shade.ambient), z, bounce, shade.interior, shade.exposed, z);
    let below = leaf_open_light(shade, indirect, z, z, y, 0.0, 0.0);
    let requested = scattered + neighbours + canopy + below;
    let share = min(vec3f(1.0), vec3f(covered) / max(requested, vec3f(1e-8)));
    // Replace the grey sky factor only, keeping material and local
    // occlusion. Recorded overhead >= 0.12 and ambient >= 0.48.
    let access = (1.0 - covered + scattered * share) / (overhead * shade.ambient * sky_weight);
    return LeafSky(access, neighbours * share, share, below * (1.0 - share));
}

// The open term already includes the full return from below. Remove
// only its excess sky, under the same local occlusion as the open term.
fn leaf_ambient_fill(open: vec3f, sky: vec3f, budget: LeafSky, ao: f32) -> vec3f {
    return (open - sky * budget.excess_below) * ao
        + sky * budget.neighbours * mix(0.55, 1.0, ao);
}

// Only the sky in the canopy return draws from the blocked share.
// Keep the ground and sunlight inputs independent of that budget.
fn crown_return(sky: vec3f, open: f32, sun_ground: vec3f, ground: vec3f,
    bounce: vec3f, exposed: f32, colour: vec3f, f0: f32, share: vec3f) -> vec3f {
    let floor_light = ground * (sky * exposed + sun_ground);
    return leaf_fill_over(floor_light, sky * share, open, sun_ground, bounce, exposed, colour, f0);
}

// The diffuse cube includes the ground. Its constant radiance below
// the horizon fills (1-y)/2 of a cosine-weighted hemisphere. Keep it under
// leaf_open_light's original shade. The finite bake can give slightly
// less than the integral, so only a positive remainder counts as sky.
fn leaf_diffuse(ibl: vec3f, ground: vec3f, y: f32, access: vec3f) -> vec3f {
    let sky = max(ibl - ground * (0.5 - 0.5 * y), vec3f(0.0));
    return ibl + sky * (access - vec3f(1.0));
}

// Resolve the two axes of signed leaf coordinates on the actual triangle,
// including reflected UVs. A degenerate mapping contributes no tilt.
fn leaf_normal(n: vec3f, world: vec3f, coord: vec2f, encoded: vec2f, face_sign: f32, blur: f32) -> vec3f {
    let dx = dpdx(world);
    let dy = dpdy(world);
    let cx = dpdx(coord);
    let cy = dpdy(coord);
    if (blur >= 1.0) {
        return n;
    }
    let along = dx * cy.y - dy * cx.y;
    let across = dy * cx.x - dx * cy.x;
    let orientation = sign(cx.x * cy.y - cy.x * cx.y) * face_sign;
    let tilt = (encoded - 128.0 / 255.0) * (orientation * (1.0 - blur) / 0.49);
    let t = along * inverseSqrt(max(dot(along, along), 1e-24));
    let b = across * inverseSqrt(max(dot(across, across), 1e-24));
    let offset = tilt.x * t + tilt.y * b;
    return normalize(n + (offset - n * dot(n, offset)));
}

fn leaf_alpha(field: f32, coord: vec2f, organ: bool) -> f32 {
    return leaf_alpha_eval(field, fwidth(field), coord, fwidth(coord), organ);
}

/// Which of a pixel's four samples a leaf that covers `alpha` of it draws.
/// Each leaf starts from a sample of its own: started from the same one, as
/// alpha to coverage does, leaves over one another would all leave the same
/// sample open, and a crown of cut leaves would thin with distance.
/// A reading this near the whole is a leaf's inside, and leaves none open.
fn leaf_samples(alpha: f32, leaf: u32) -> u32 {
    if (alpha > 0.98) { return 15u; }
    let own = (leaf ^ (leaf >> 15u)) * 2654435769u;
    let rest = f32((own >> 14u) & 0xFFFFu) / 65536.0;
    let few = (1u << u32(clamp(4.0 * alpha + rest, 0.0, 4.0))) - 1u;
    let turn = own >> 30u;
    return ((few << turn) | (few >> (4u - turn))) & 15u;
}

/// Whether a leaf that covers `alpha` of a pixel is drawn where it has one
/// sample alone: every leaf holds its own bar, so far leaves keep their cover.
fn leaf_takes(alpha: f32, leaf: u32) -> bool {
    return (leaf_samples(alpha, leaf) & 1u) != 0u;
}

/// A lit leaf and the samples of the pixel it covers.
struct LeafPixel {
    @location(0) colour: vec4f,
    @builtin(sample_mask) samples: u32,
}

fn leaf_margin(field: f32, width: f32) -> f32 {
    return leaf_margin_eval(field, fwidth(field), width);
}

/// How much crown lies ahead of a point along a direction: the chord, in
/// crown radii, that the ray from the point cuts through the ellipsoid the
/// placements fill. Nothing once the ray has left it; two across a diameter.
fn crown_chord(position: vec3<f32>, direction: vec3<f32>, centre: vec3<f32>,
    radii: vec3<f32>) -> f32 {
    let r = max(radii, vec3<f32>(1e-6));
    let q = (position - centre) / r;
    // Solve in unit-sphere distances directly. The forward interval is
    // the far crossing clipped to the length of the entire chord.
    let d = normalize(direction / r);
    let along = -dot(q,d);
    let half_span = sqrt(max(0.0, along*along + 1.0 - dot(q,q)));
    return clamp(along + half_span, 0.0, 2.0*half_span);
}

/// The share of the sky that reaches a leaf along a direction through the
/// mass: each crown radius of chord takes `shade` of it, none at zero.
fn through_crown(chord: f32, shade: f32) -> f32 {
    return max(1.0 - shade * chord, 0.0);
}

// Light from the horizon wraps onto the near face. Thick tissue returns
// more of it here as the far face loses transmission.
fn leaf_ambient(light: LeafLight, y: f32, horizon: vec3f, wrap: f32, thickness: f32) -> vec3f {
    return mix(light.below,light.above,0.5 + 0.5*y)
        + horizon * (wrap * (0.45 + 1.6*thickness) * (1.0-0.5*y));
}

// A smooth reflection crosses the horizon sharply. As variance fills
// the footprint, converge to the diffuse hemispherical average.
fn leaf_environment(light: LeafLight, y: f32, rough: f32) -> vec3f {
    let blur = rough*rough;
    let span = 0.035 + 0.55*blur;
    let sky = mix(smoothstep(-span,span,y), 0.5 + 0.5*y, blur);
    return mix(light.below,light.above,sky);
}

struct LeafMirrors {
    back: vec4f,
    cuticle: f32,
    rim: f32,
    polish: f32,
    sheen: f32,
}

fn leaf_reflected(n: vec3f, eye: vec3f, sun: vec3f, incident: vec3f, direct: vec3f,
    colour: vec3f, shade_colour: vec3f, ambient_light: vec3f, local_light: vec3f,
    through: vec3f, environment: vec3f,
    underside: vec3f, m: LeafMirrors, front: bool, margin: f32, rough: f32, subpixel: f32) -> vec3f {
    let back = select(m.back.w,0.0,front);
    let cosine = max(dot(n,sun),0.0);
    var glint = vec2f(0.0);
    var silver = vec2f(0.0);
    var rim = vec2f(0.0);
    if (cosine > 0.0 && any(incident > vec3f(0.0))) {
        if (m.cuticle > 0.0) {
            glint = cuticle_glint(n,sun,eye,m.cuticle,rough,subpixel);
        }
        if (back > 0.0) {
            silver = highlight(n,sun,eye,back,m.polish);
            silver.x *= smoothstep(0.0,0.04,back);
        }
        if (m.rim > 0.0 && margin > 0.0) {
            rim = highlight(n,sun,eye,m.rim,m.polish);
            rim.x *= smoothstep(0.0,0.04,m.rim);
        }
    }
    let added = silver.x + margin*rim.x;
    let share = min(1.0, (1.0-glint.x)/max(added,1e-6));
    let metal = (m.back.rgb*(silver.x*silver.y) + colour*(margin*rim.x*rim.y))*share;
    // The cuticle and polished back share a grazing angle. Integrate
    // its Fresnel rise away as the footprint covers the whole surface.
    let grazing = 1.0 - saturate(abs(dot(n,eye)));
    let square = grazing*grazing;
    let rise = square*square*grazing*(1.0-subpixel);
    let sky_given = back + (1.0-back)*rise*smoothstep(0.0,0.04,back);
    let sheen_share = select(0.0, m.sheen + (1.0-m.sheen)*rise, m.sheen > 0.0);
    let cuticle = sheen_share*(1.0-sky_given);
    let diffuse = shade_colour * ambient_light + colour * local_light;
    let indirect = (diffuse + through)*(1.0-sky_given-cuticle)
        + environment*cuticle + underside*m.back.rgb*sky_given;
    return indirect + direct*colour*(1.0-glint.x-added*share)
        + incident*cosine*(metal + glint.y);
}

// Sky from outside the crown is screened more than the diffuse light
// returned by neighbouring leaves. Sun reaching the leaf opens the gap.
struct CrownFill {
    shade: f32,
    open: f32,
    neighbours: f32,
    through: f32,
    pigment: vec3f,
}

fn crown_fill(depth: f32, strength: f32, sun: f32, chroma: f32) -> CrownFill {
    let shade = saturate(2.4 * strength) * (1.0 - smoothstep(0.0, 0.58, sun));
    let inside = shade * smoothstep(0.25, 0.98, depth);
    let lost = 0.60 * inside;
    let pigment = vec3f(1.0) - inside * chroma * vec3f(0.36, 0.18, 0.15);
    return CrownFill(shade, 1.0 - lost, 1.0 - 0.65 * lost, 1.0 - 0.70 * lost, pigment);
}

// In sunlight preserve the original warmth. In shade let the hue span
// govern tint even on a material with constant brightness. The default
// six hundredths of a turn keeps the shift a small part of the palette.
fn tree_vitality(phase: f32, variation: vec4f, shade: f32) -> vec3f {
    let warmth = phase * min(0.32, variation.w - variation.z);
    let tint = phase * min(0.06, variation.y - variation.x);
    let sunlight = vec3f(1.0) + vec3f(1.55, 0.42, -0.85) * warmth;
    let indirect = vec3f(1.0 + 0.42 * warmth) + vec3f(1.13, 0.0, -1.27) * tint;
    return mix(sunlight, indirect, shade);
}

// A lightly shaded crown can admit more overhead light than the sky
// recorded at a leaf. Screen that excess once, before local cluster shade.
// The bright part of the sky around the sun reaches the facing side.
fn crown_opening(sky: f32, overhead: f32, shade: f32, toward_sun: f32) -> f32 {
    let minimum = crown_sky_occlusion(0.0, 1.0);
    let excess = max(0.0, overhead - max(sky, minimum)) / max(overhead, minimum);
    return 1.0 - shade * excess * (1.0 - 0.45 * saturate(toward_sun));
}
