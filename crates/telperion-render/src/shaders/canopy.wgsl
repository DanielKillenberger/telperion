// A leaf lit as part of its crown rather than as a lone card, and the one
// highlight every material glances the sun off in. Every term here is a pure
// function of directions and one row value, so a synthetic surface can be put
// to it with nothing else bound, and at a value of zero each returns exactly
// what the card was lit by before the term existed.

/// The crown's outward direction at a point: the gradient of the ellipsoid the
/// placements fill, unit. Zero at the centre, where there is no outward.
fn crown_outward(position: vec3<f32>, centre: vec3<f32>, radii: vec3<f32>) -> vec3<f32> {
    let r = max(radii, vec3<f32>(1e-6));
    let gradient = (position - centre) / (r * r);
    let square = dot(gradient, gradient);
    return select(vec3<f32>(0.0), gradient * inverseSqrt(square), square > 1e-12);
}

/// The normal a leaf is lit by: its face's own, bent toward the crown's
/// outward direction by `bend`, so the sunward shell of the mass is lit
/// whichever way its leaves turn. No outward, or no bend, is the face alone.
fn canopy_normal(face: vec3<f32>, outward: vec3<f32>, bend: f32) -> vec3<f32> {
    if (bend <= 0.0 || dot(outward, outward) < 0.25) {
        return face;
    }
    let bent = mix(face, outward, bend);
    let square = dot(bent, bent);
    return select(outward, bent * inverseSqrt(square), square > 1e-8);
}

/// The sun's cosine wrapped past the terminator by `wrap` and renormalised:
/// a face square to the sun takes all of it, one turned edge-on takes
/// wrap / (1 + wrap), and one turned `wrap` past edge-on takes none.
fn wrapped(cosine: f32, wrap: f32) -> f32 {
    if (wrap <= 0.0) {
        return max(cosine, 0.0);
    }
    return max(cosine + wrap, 0.0) / (1.0 + wrap);
}

/// A thin leaf's diffuse transmission: what reaches its far face, the sun
/// where the map lets it through and the sky behind, leaving the near face
/// evenly in every direction. `transmittance` is tint, strength and the
/// thickness's attenuation together.
fn diffuse_through(normal: vec3<f32>, to_sun: vec3<f32>, sun: vec3<f32>,
    visibility: f32, sky_behind: vec3<f32>, transmittance: vec3<f32>) -> vec3<f32> {
    return transmittance * (sun * (visibility * max(dot(-normal, to_sun), 0.0)) + sky_behind);
}

/// The share of the sky a cuticle returns toward the eye: Schlick's Fresnel on
/// the reflectance `f0` at normal incidence, rising to all of it at grazing.
/// A reflectance of zero returns nothing at any angle.
fn sheen(normal: vec3<f32>, to_eye: vec3<f32>, f0: f32) -> f32 {
    if (f0 <= 0.0) {
        return 0.0;
    }
    let grazing = 1.0 - clamp(dot(normal, to_eye), 0.0, 1.0);
    let square = grazing * grazing;
    return f0 + (1.0 - f0) * square * square * grazing;
}

/// The sun a surface returns toward the eye as its one highlight: Schlick's
/// Fresnel on the reflectance `f0` at the half vector, over a Blinn-Phong term
/// normalised to the hemisphere whose width follows `roughness`, with the
/// geometry term that cancels the microfacet denominator. `x` is the share of
/// the sun the surface mirrors, which the diffuse gives up; `y` is that term
/// toward the eye, to multiply by the sun's irradiance the caller has. Over
/// every direction the eye can take the surface returns at most `x` of the
/// sun and never more than the sun. A reflectance of zero mirrors none, and
/// nothing reaches an eye below the surface's own horizon.
fn highlight(n: vec3<f32>, to_sun: vec3<f32>, to_eye: vec3<f32>, f0: f32,
    roughness: f32) -> vec2<f32> {
    if (f0 <= 0.0 || dot(n, to_eye) <= 0.0) {
        return vec2<f32>(0.0);
    }
    let half_way = normalize(to_sun + to_eye);
    // The width is the roughness squared, and a floor keeps a mirror's
    // exponent finite.
    let alpha = max(roughness * roughness, 0.01);
    let exponent = 2.0 / (alpha * alpha) - 2.0;
    let spread = (exponent + 2.0) / 8.0 * pow(max(dot(n, half_way), 1e-6), exponent);
    return vec2<f32>(sheen(half_way, to_eye, f0), spread);
}

/// How much crown lies ahead of a point along a direction: the chord, in
/// crown radii, that the ray from the point cuts through the ellipsoid the
/// placements fill. Nothing once the ray has left it; two across a diameter.
fn crown_chord(position: vec3<f32>, direction: vec3<f32>, centre: vec3<f32>,
    radii: vec3<f32>) -> f32 {
    let r = max(radii, vec3<f32>(1e-6));
    let q = (position - centre) / r;
    let d = direction / r;
    let a = max(dot(d, d), 1e-12);
    let b = dot(q, d);
    let discriminant = b * b - a * (dot(q, q) - 1.0);
    if (discriminant <= 0.0) {
        return 0.0;
    }
    let root = sqrt(discriminant);
    let far = (-b + root) / a;
    let near = max((-b - root) / a, 0.0);
    return max(far - near, 0.0) * sqrt(a);
}

/// The share of the sky that reaches a leaf along a direction through the
/// mass: each crown radius of chord takes `shade` of it, none at zero.
fn through_crown(chord: f32, shade: f32) -> f32 {
    return max(1.0 - shade * chord, 0.0);
}

// Same filtered cuticle, sky and ground exchange for either draw path.
struct LeafLight {
    above: vec3f,
    below: vec3f,
    exposed: f32,
}

fn leaf_light(sky: vec3f, ground: vec3f, front: vec3f, interior: f32,
    exposed: f32, sun_on_ground: vec3f) -> LeafLight {
    let indirect = sky * (1.0-exposed) * (0.07 + 0.45*front);
    // The ground returns both skylight and incident sunlight. The same
    // overhead visibility attenuates the sunlit share under a dense crown.
    let floor_light = sky + sun_on_ground * exposed;
    let below = floor_light * ground * (0.5*interior + 0.5*exposed);
    return LeafLight(sky*exposed + indirect, below + indirect, exposed);
}

fn leaf_roughness(surface: vec4f, subpixel: f32) -> f32 {
    // Normal variance is stored at eight times its physical value.
    let squared = min(1.0, surface.x*surface.x + 0.5*surface.w);
    return sqrt(mix(squared,1.0,subpixel));
}

struct LeafMirrors {
    back: vec4f,
    cuticle: f32,
    rim: f32,
    polish: f32,
    sheen: f32,
}

fn leaf_reflected(n: vec3f, eye: vec3f, sun: vec3f, incident: vec3f, direct: vec3f,
    colour: vec3f, ambient_light: vec3f, through: vec3f, environment: vec3f,
    underside: vec3f, m: LeafMirrors, front: bool, margin: f32, rough: f32, subpixel: f32) -> vec3f {
    let back = select(m.back.w,0.0,front);
    let cosine = max(dot(n,sun),0.0);
    var glint = vec2f(0.0);
    var silver = vec2f(0.0);
    var rim = vec2f(0.0);
    if (cosine > 0.0 && any(incident > vec3f(0.0))) {
        if (front && m.cuticle > 0.0) {
            glint = highlight(n,sun,eye,m.cuticle,rough);
            glint.x -= subpixel*max(glint.x-m.cuticle,0.0);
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
    let visible = select(-n,n,dot(n,eye)>=0.0);
    // As the metal coverage vanishes so must its grazing reflection.
    let coverage = smoothstep(0.0,0.04,back);
    let sky_given = mix(back,sheen(visible,eye,back),coverage*(1.0-subpixel));
    let cuticle = mix(sheen(visible,eye,m.sheen),m.sheen,subpixel)*(1.0-sky_given);
    let indirect = (colour*ambient_light + through)*(1.0-sky_given-cuticle)
        + environment*cuticle + underside*m.back.rgb*sky_given;
    return indirect + direct*colour*(1.0-glint.x-added*share)
        + incident*cosine*(metal + glint.x*glint.y);
}
