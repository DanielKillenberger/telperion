// The five questions a three.js material asks of the crown maths, each one
// call (`packages/three/light.ts`). `kind` is what the point is: wood 0, a
// flower a half, a leaf 1. `hidden` is the share of the sky the crown takes
// from it. `rows` holds the family's sky occlusion, interior darkening, crown
// shade and light wrap; `above` and `below` are the light on a face turned to
// the sky and to the ground, `sun` the sunlight on level ground.

// The colour of a leaf or a petal: the face the eye sees, turned toward the
// eye's colour near a petal's base (`eye.w` its reach, `along` the distance
// from the base, `pixel` its footprint), then varied by the two numbers the
// placement drew between the family's `low_high` of hue and of brightness.
fn tree_pigment(kind: f32, front: bool, leaf: vec3f, leaf_back: vec3f, petal: vec3f, petal_back: vec3f,
    eye: vec4f, along: f32, pixel: f32, draws: vec2f, low_high: vec4f) -> vec3f {
    var face = select(leaf_back, leaf, front);
    if (kind < 0.75) {
        face = mix(select(petal_back, petal, front), eye.rgb,
            eye_share(along, eye.w, select(0.0, 1.0, along > 0.0), pixel));
    }
    let varied = leaf_blade_color(face, draws, low_high.xy, low_high.zw, 0.5, vec2f(0.0), 0.0, 0.0);
    return min(varied, vec3f(1.0));
}

// What the tissue passes: `leaf` and `flower` hold a pigment and a strength.
fn tree_tissue(kind: f32, leaf: vec4f, flower: vec4f, thickness: f32) -> vec3f {
    if (kind < 0.25) { return vec3f(0.0); }
    let petal = kind < 0.75;
    return leaf_optical_transmittance(select(leaf, flower, petal), thickness / (1.0 + thickness), 1.0, petal, 0.0);
}

// What a light adds to a leaf past the plain cosine: it wraps round the
// blade and shines through it. One unit of light; wood takes none.
fn tree_through(kind: f32, colour: vec3f, tissue: vec3f, n: vec3f, eye: vec3f, sun: vec3f, wrap: f32, diffuse: f32) -> vec3f {
    if (kind < 0.25) { return vec3f(0.0); }
    let cosine = dot(n, sun);
    return colour * (wrapped(cosine, wrap) - saturate(cosine))
        + leaf_scatter(n, eye, sun, vec3f(1.0), vec3f(0.0), tissue, diffuse);
}

fn tree_shade(hidden: f32, rows: vec4f) -> LeafShade {
    let sky = 1.0 - hidden;
    return leaf_shade(sky, volumetric_sky_occlusion(sky, rows.z, 1.65, 0.12), rows.xy, rows.z);
}

// The light a point returns of everything but the lights themselves. `facing`
// is the light on the point's own face, `y` its normal's height, `lit` the
// share of the sun it takes, `around` the colour of the leaves or flowers
// around it, and `gloss` what a leaf reflects of light met head on.
fn tree_ambient(kind: f32, hidden: f32, y: f32, colour: vec3f, tissue: vec3f, around: vec3f, rows: vec4f,
    diffuse: f32, gloss: f32, facing: vec3f, above: vec3f, below: vec3f, sun: vec3f, lit: f32) -> vec3f {
    if (kind < 0.25) {
        return colour * wood_sky_light(y, wood_occlusion(1.0 - hidden, rows.x), facing, below, sun * around, lit);
    }
    let shade = tree_shade(hidden, rows);
    let sky = above * shade.ambient;
    let scatter = leaf_bounce(around, rows.w, select(LEAF_TISSUE, around, kind < 0.75));
    let light = leaf_light_over(below, sky, scatter, shade.interior, shade.exposed);
    let taken = leaf_open_light(shade, light, facing, sky, y, rows.w, 0.0)
        + leaf_neighbours(shade, sky, scatter, tissue);
    let behind = mix(light.above, light.below, 0.5 + 0.5 * y);
    return colour * taken + tissue * behind * diffuse
        + leaf_fill_over(below, sky, 1.0, sun, scatter, shade.exposed, colour, gloss);
}

// The share of its mirrored surroundings a point keeps in the crown. Three.js
// mirrors 0.04 of the light met head on; a leaf or a petal mirrors its `sheen`.
fn tree_reflected(kind: f32, hidden: f32, rows: vec4f, sheen: f32) -> f32 {
    if (kind < 0.25) { return 1.0 - wood_occlusion(1.0 - hidden, rows.x); }
    return leaf_reflected_share(tree_shade(hidden, rows)) * sheen / 0.04;
}
