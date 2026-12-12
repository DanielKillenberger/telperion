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

// Same filtered cuticle, sky and ground exchange for either draw path.
struct LeafLight {
    above: vec3f,
    below: vec3f,
    exposed: f32,
}

fn leaf_bounce(front: vec3f, wrap: f32) -> vec3f {
    return min(vec3f(0.88), 0.45*front + vec3f(0.86, 1.0, 0.46)*wrap);
}

fn leaf_light(sky: vec3f, ground: vec3f, scatter: vec3f, interior: f32,
    exposed: f32, sun_on_ground: vec3f) -> LeafLight {
    // Oblique skylight and light returned by neighbouring leaves reach
    // both hemispheres even when the chord overhead closes. The far face
    // transmits this diffuse field through the same optical depth as sun.
    let indirect = sky * (1.0-exposed) * (0.07 + scatter);
    // The ground returns both skylight and incident sunlight. The same
    // overhead visibility attenuates the sunlit share under a dense crown.
    let floor_light = sky + sun_on_ground * exposed;
    let below = floor_light * ground * (0.5*interior + 0.5*exposed);
    return LeafLight(sky*exposed + indirect, below + indirect, exposed);
}

// Light from the horizon wraps onto the near face. Thick tissue returns
// more of it here as the far face loses transmission.
fn leaf_ambient(light: LeafLight, y: f32, horizon: vec3f, wrap: f32, thickness: f32) -> vec3f {
    return mix(light.below,light.above,0.5 + 0.5*y)
        + horizon * (wrap * (0.45 + 1.6*thickness) * (1.0-0.5*y));
}

fn leaf_roughness(gloss: f32, relief: f32, grain: f32, variance: f32, subpixel: f32) -> f32 {
    let rough = clamp(1.0 - 0.83*sqrt(gloss) + 0.12*relief + 0.16*grain, 0.24, 1.0);
    // Normal variance is stored at eight times its physical value.
    let squared = min(1.0, rough*rough + variance);
    return sqrt(mix(squared,1.0,subpixel));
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

// GGX with height-correlated Smith visibility, in pi-scaled units like
// the diffuse term. Approximate Kulla–Conty with a linear directional
// escape loss k*(0.5+0.5*cos), whose cosine-weighted average is 5k/6.
// The multiple scatter contribution consumes the same Fresnel budget.
fn cuticle_ggx(nl: f32, nv: f32, nh: f32, rough: f32, f0: f32, rise: f32) -> vec2f {
    let alpha = rough * rough;
    let a2 = alpha * alpha;
    let d = 1.0 - nh * nh * (1.0 - a2);
    let v = nl * sqrt(nv*nv*(1.0 - a2) + a2) + nv * sqrt(nl*nl*(1.0 - a2) + a2);
    let single = a2 / max(2.0 * d*d * v, 1e-6);
    let k = 0.68 * alpha;
    let avg = 1.0 - k * (5.0 / 6.0);
    let weight = smoothstep(0.0, 0.02, f0);
    let fresnel = f0 + (1.0 - f0) * weight / 21.0;
    let bounce = fresnel*fresnel*avg / (1.0 - fresnel*(1.0 - avg));
    let reflected = mix(f0, 1.0, rise * weight);
    let multiple = 0.3 * k * (1.0+nl) * (1.0+nv) * bounce;
    return vec2f(reflected, reflected * single + multiple);
}

fn cuticle_glint(n: vec3f, sun: vec3f, eye: vec3f, f0: f32, rough: f32, blur: f32) -> vec2f {
    let nv = dot(n, eye);
    if (nv <= 0.0) { return vec2f(0.0); }
    // The unresolved endpoint is the original unit-roughness reflection.
    let mean = vec2f(f0, 0.25 * f0);
    if (blur >= 1.0) { return mean; }
    let h = normalize(eye + sun);
    let nh = saturate(dot(n,h));
    let nl = saturate(dot(n,sun));
    let edge = 1.0 - saturate(dot(h,eye));
    let rise = edge*edge*edge*edge*edge;
    let wax = max(0.30, rough * (0.48 + 0.52 * blur));
    let broad = mix(rough, 1.0, 0.24);
    // Scale the authored dielectric reference (0.04) to a wax index
    // of 1.44. Zero reflectance still removes both components.
    let coat = cuticle_ggx(nl,nv,nh,wax,0.81*f0,rise);
    let cells = cuticle_ggx(nl,nv,nh,broad,f0,rise);
    return mix(mix(cells, coat, 0.85 * (1.0-rough*rough)), mean, blur);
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
    let indirect = (colour*ambient_light + through)*(1.0-sky_given-cuticle)
        + environment*cuticle + underside*m.back.rgb*sky_given;
    return indirect + direct*colour*(1.0-glint.x-added*share)
        + incident*cosine*(metal + glint.y);
}
