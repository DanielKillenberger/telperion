// Canopy light exchange and WebGPU derivative helpers.
// Canonical `crown_outward`, `canopy_normal`, `wrapped`, `sheen`, `highlight`,
// `leaf_roughness`, `leaf_filter`, `leaf_detail_fields`, `leaf_alpha_eval`,
// `leaf_margin_eval`, `leaf_pigment`, `cuticle_ggx`, `cuticle_glint`,
// and `leaf_optical_transmittance` live in `telperion-materials`
// (`material_math.wgsl`).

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

// UE TwoSidedBxDF wrap times GGX. Incident already includes 1/pi,
// so the distribution here omits that factor. The directional
// and diffuse terms share one coefficient and the same sun visibility.
fn leaf_scatter(n: vec3f, eye: vec3f, sun: vec3f, incident: vec3f,
    behind: vec3f, transmittance: vec3f, diffuse: f32) -> vec3f {
    let back = dot(-n,sun);
    let wrap = saturate((back + 0.5) / 2.25);
    let forward = saturate(-dot(eye,sun));
    let d = 1.0 - 0.64 * forward * forward;
    let beam = wrap * 0.36 / (d*d);
    return transmittance * (incident * mix(beam,saturate(back),diffuse) + behind * diffuse);
}

// Same filtered cuticle, sky and ground exchange for either draw path.
struct LeafLight {
    above: vec3f,
    below: vec3f,
    exposed: f32,
}

const LEAF_TISSUE = vec3f(0.86, 1.0, 0.46);

// Light that wraps through a neighbour takes on the colour of its tissue.
fn leaf_bounce(front: vec3f, wrap: f32, tissue: vec3f) -> vec3f {
    return min(vec3f(0.88), 0.45*front + tissue*wrap);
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

// The ground and neighbouring leaves return light from outside the local
// occlusion footprint. Integrate the projected sun over a horizontal floor
// and over randomly oriented sunlit leaves (mean cosine 1/2). The rough
// dielectric reflects the incident field without the second pigment tint.
// `open` is what the leaf's own cluster leaves of the sky beside it.
fn leaf_fill(sky: vec3f, open: f32, sun_ground: vec3f, ground: vec3f, scatter: vec3f,
    exposed: f32, colour: vec3f, f0: f32) -> vec3f {
    let ambient = sky * exposed;
    let floor = ground * (ambient + sun_ground);
    let canopy = scatter * (ambient + 0.5 * sun_ground);
    // Cosine-weighted average of Schlick over the hemisphere.
    let fresnel = f0 + (1.0 - f0) * smoothstep(0.0, 0.04, f0) / 21.0;
    return mix(colour * (floor + canopy), floor + 0.5 * (sky * open + ambient), fresnel);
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
    colour: vec3f, ambient_light: vec3f, through: vec3f, environment: vec3f,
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
    let indirect = (colour*ambient_light + through)*(1.0-sky_given-cuticle)
        + environment*cuticle + underside*m.back.rgb*sky_given;
    return indirect + direct*colour*(1.0-glint.x-added*share)
        + incident*cosine*(metal + glint.y);
}
