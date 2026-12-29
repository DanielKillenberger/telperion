// The six questions a three.js material asks of the crown maths, each one
// call (`packages/three/light.ts`). `kind` is what the point is: wood 0, a
// flower a half, a leaf 1. `hidden` is the share of the sky the crown takes
// from it. `rows` holds the family's sky occlusion, interior darkening, crown
// shade and light wrap; `above` and `below` are the light on a face turned to
// the sky and to the ground, `sun` the sunlight on level ground.

// The colour of a leaf or a petal: the face the eye sees, turned toward the
// eye's colour near a petal's base (`eye.w` its reach, `along` the distance
// from the base, `pixel` its footprint), then varied by the two numbers the
// placement drew between the family's `low_high` of hue and of brightness;
// `chroma` is how far leaves of one tree differ beyond that, more so where
// little is `hidden`.
fn tree_pigment(kind: f32, front: bool, leaf: vec3f, leaf_back: vec3f, petal: vec3f, petal_back: vec3f,
    eye: vec4f, along: f32, pixel: f32, draws: vec2f, low_high: vec4f, chroma: f32, hidden: f32) -> vec3f {
    var face = tree_flushed(select(leaf_back, leaf, front), vec2f(0.5, 0.0), draws, chroma, hidden);
    if (kind < 0.75) {
        face = mix(select(petal_back, petal, front), eye.rgb,
            eye_share(along, eye.w, select(0.0, 1.0, along > 0.0), pixel));
    }
    let varied = leaf_blade_color(face, draws, low_high.xy, low_high.zw, 0.5, vec2f(0.0),
        select(chroma, 0.0, kind < 0.75), 0.0);
    return min(varied, vec3f(1.0));
}

// A leaf's own youth and warmth, drawn with its hue and brightness.
fn tree_flushed(face: vec3f, coord: vec2f, draws: vec2f, chroma: f32, hidden: f32) -> vec3f {
    return leaf_flush(face, coord, leaf_flush_seed(draws, draws), 1.0 - hidden, chroma);
}

// The leaf up close, from its two baked maps: `shape` and `surface` where the
// point stands, `coord` its place along the blade and across it, which a leaf
// drawn without one leaves at nought and is given the maps' means. `place` is
// the point and `eye` the way to it, in the space of the normal `n` that
// faces it. `blade` holds the mottle's strength, the gloss, the felt under the
// leaf and the margin's width; `edge` what the margin adds to the colour, and
// the leaves' chroma, and `edge_share` is how much of the blade the margin
// covers, which is what a leaf too small to show it takes. `mirrors` is what the cuticle mirrors of light met head
// on and its sheen. Answers the colour and the roughness, the normal and the
// face's own mirror, and the face's own sheen.
fn tree_leaf(front: bool, coord: vec2f, shape: vec4f, surface: vec4f, n: vec3f, place: vec3f, eye: vec3f,
    leaf: vec3f, leaf_back: vec3f, draws: vec2f, low_high: vec4f, blade: vec4f, edge: vec4f, edge_share: f32, mirrors: vec2f, hidden: f32) -> mat4x4f {
    let px = dpdx(place);
    let py = dpdy(place);
    let cx = dpdx(coord);
    let cy = dpdy(coord);
    let step = abs(cx) + abs(cy);
    // A leaf without a place is too small to show anything, its margin too.
    let width = select(max(step.x, step.y), 2.0, step.x + step.y == 0.0);
    let subpixel = leaf_filter(width, surface.w);
    let nv = saturate(abs(dot(n, eye)));
    let fields = leaf_detail_fields(surface);
    let modulation = leaf_modulation(shape.z, fields, blade.x);
    let age = leaf_age(draws.x, low_high.zw);
    var pigment = leaf_pigment(front, select(leaf_back, leaf, front), shape.z, age, modulation - 1.0);
    pigment = tree_flushed(pigment, coord, draws, edge.w, hidden);
    let rough = leaf_surface_variation(leaf_roughness(blade.y, shape.z, fields.x, surface.w, subpixel),
        1.0 - hidden, leaf_flush_seed(draws, draws), edge.w).x;
    var coat = leaf_cuticle(front, mirrors.x, rough, mirrors.y, 0.0, 0.0);
    if (blade.z > 0.0 && !front) {
        pigment = leaf_felt(pigment, blade.z, nv, fields.y, subpixel);
        coat = leaf_cuticle(false, mirrors.x, rough, mirrors.y, blade.z, fields.y * (1.0 - subpixel));
    }
    let varied = leaf_blade_color(pigment, draws, low_high.xy, low_high.zw, 0.5, vec2f(0.0), edge.w, 0.0);
    let margin = leaf_margin_seen(leaf_margin_eval(surface.z, fwidth(surface.z), blade.w), edge_share, width);
    let colour = leaf_colour(varied, modulation, margin * edge.rgb);
    let blur = leaf_pleat_blur(subpixel, nv);
    let normal = leaf_surface_normal(n, px, py, cx, cy, shape.xy, vec2f(0.0), select(-1.0, 1.0, front), blur);
    return mat4x4f(vec4f(colour, coat.y), vec4f(normal, coat.x), vec4f(coat.z), vec4f(0.0));
}

// The normal of a flat blade that stands for several round parts
// (`leaf_round_normal`); `coord` runs across it from -1 to 1 in its second.
fn tree_round(n: vec3f, place: vec3f, eye: vec3f, coord: vec2f) -> vec3f {
    return leaf_round_normal(n, eye, coord.y, dpdx(place), dpdy(place), dpdx(coord), dpdy(coord));
}

// How a shoot runs, of any length, and how far it shows sides of its own
// (`round_resolved`), told from how fast its normal turns over the screen, which
// tells a round's width whatever it is made of. `n` is as the vertices give it.
fn tree_shoot(kind: f32, n: vec3f, eye: vec3f) -> vec4f {
    let x = dpdx(n);
    let y = dpdy(n);
    let turn = select(x, y, dot(y, y) > dot(x, x));
    if (kind > 0.25) { return vec4f(0.0, 0.0, 0.0, 1.0); }
    // The rim of a wide limb turns fast too, by how far it faces away.
    return vec4f(cross(n, turn), round_resolved(1.0 / max(length(turn) * abs(dot(n, eye)), 1e-6)));
}

// The normal of a shoot that shows no sides: the way its round faces the eye.
fn tree_facing(n: vec3f, eye: vec3f, shoot: vec4f) -> vec3f {
    if (shoot.w >= 1.0) { return n; }
    return normalize(mix(round_mean(shoot.xyz, eye, eye).xyz, n, shoot.w));
}

// What the tissue passes: `leaf` and `flower` hold a pigment and a strength.
fn tree_tissue(kind: f32, leaf: vec4f, flower: vec4f, thickness: f32) -> vec3f {
    if (kind < 0.25) { return vec3f(0.0); }
    let petal = kind < 0.75;
    return leaf_optical_transmittance(select(leaf, flower, petal), thickness / (1.0 + thickness), 1.0, petal, 0.0);
}

// What a light adds past the plain cosine: to a leaf, that it wraps round the
// blade and shines through it, and to a `shoot` that shows no sides, the mean
// of its lit and its shaded one. One unit of light.
fn tree_through(kind: f32, colour: vec3f, tissue: vec3f, n: vec3f, eye: vec3f, sun: vec3f, wrap: f32, diffuse: f32, shoot: vec4f) -> vec3f {
    let cosine = dot(n, sun);
    if (kind < 0.25) {
        return colour * ((round_mean(shoot.xyz, eye, sun).w - saturate(cosine)) * (1.0 - shoot.w));
    }
    return colour * (wrapped(cosine, wrap) - saturate(cosine))
        + leaf_scatter(n, eye, sun, vec3f(1.0), vec3f(0.0), tissue, diffuse);
}

fn tree_shade(hidden: f32, rows: vec4f) -> LeafShade {
    let sky = 1.0 - hidden;
    return leaf_shade(sky, crown_sky_occlusion(sky, rows.z), rows.xy, rows.z);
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
