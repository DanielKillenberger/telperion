// The light a leaf or a stretch of wood takes from the crown around it: what
// the crown hides of the sky, what neighbouring leaves and the ground return,
// and what a leaf passes through. Every light here is in the caller's own
// unit. Reads `material_math.wgsl`; the renderer, the forest and the three.js
// materials (`three.rs`) share it.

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

// What the crown leaves of the light at a leaf that sees `sky` of it.
struct LeafShade {
    sky: f32,
    interior: f32,
    exposed: f32,
    ambient: f32,
}

// `overhead` is the share of the sky the crown standing over the leaf lets
// through, `darkening` the family's sky occlusion and interior darkening, and
// `depth_shade` how strongly the crown's own depth dims what is left.
fn leaf_shade(sky: f32, overhead: f32, darkening: vec2f, depth_shade: f32) -> LeafShade {
    let depth = 1.0 - sky;
    let interior = 1.0 - darkening.y*depth;
    let exposed = (1.0 - darkening.x*depth)*interior*overhead;
    let strength = clamp(depth_shade * 2.4, 0.0, 1.0);
    let ambient = mix(1.0, mix(0.48, 1.0, smoothstep(0.04, 0.86, sky)), strength);
    return LeafShade(sky, interior, exposed, ambient);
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
    // The ground returns both skylight and incident sunlight. The same
    // overhead visibility attenuates the sunlit share under a dense crown.
    return leaf_light_over((sky + sun_on_ground * exposed) * ground, sky, scatter, interior, exposed);
}

// The same over a ground whose returned light, `floor_light`, is known.
fn leaf_light_over(floor_light: vec3f, sky: vec3f, scatter: vec3f, interior: f32, exposed: f32) -> LeafLight {
    // Oblique skylight and light returned by neighbouring leaves reach
    // both hemispheres even when the chord overhead closes. The far face
    // transmits this diffuse field through the same optical depth as sun.
    let indirect = sky * (1.0-exposed) * (0.07 + scatter);
    let below = floor_light * (0.5*interior + 0.5*exposed);
    return LeafLight(sky*exposed + indirect, below + indirect, exposed);
}

// The sky a face at height `y` of its normal sees past the crown, the light
// that wraps onto it from the horizon, and the floor's light in the shade.
fn leaf_open_light(shade: LeafShade, light: LeafLight, ibl: vec3f, horizon: vec3f,
    y: f32, wrap: f32, thickness: f32) -> vec3f {
    let shade_floor = light.below * (1.0 - shade.exposed) * (0.5 - 0.5 * y) * (0.76 + 0.24 * shade.sky);
    let wrap_fill = horizon * (wrap * (0.28 + 1.10 * thickness) * (1.0 - 0.5 * y) * shade.exposed);
    return (ibl * shade.exposed + wrap_fill) * shade.ambient + shade_floor;
}

// What the leaves around a leaf return to it, coloured by their own tissue.
fn leaf_neighbours(shade: LeafShade, sky: vec3f, scatter: vec3f, transmission: vec3f) -> vec3f {
    let deep_core = (1.0 - shade.sky) * (1.0 - shade.sky);
    return sky * (
        canopy_interior_bounce(shade.sky, shade.exposed, scatter, transmission)
        + (1.0 - shade.exposed) * deep_core * (0.066 + 0.68 * scatter)
    );
}

// The ground and neighbouring leaves return light from outside the local
// occlusion footprint. Integrate the projected sun over a horizontal floor
// and over randomly oriented sunlit leaves (mean cosine 1/2). The rough
// dielectric reflects the incident field without the second pigment tint.
// `open` is what the leaf's own cluster leaves of the sky beside it.
fn leaf_fill(sky: vec3f, open: f32, sun_ground: vec3f, ground: vec3f, scatter: vec3f,
    exposed: f32, colour: vec3f, f0: f32) -> vec3f {
    return leaf_fill_over(ground * (sky * exposed + sun_ground), sky, open, sun_ground, scatter, exposed, colour, f0);
}

// The same over a ground whose returned light, `floor_light`, is known.
fn leaf_fill_over(floor_light: vec3f, sky: vec3f, open: f32, sun_ground: vec3f, scatter: vec3f,
    exposed: f32, colour: vec3f, f0: f32) -> vec3f {
    let ambient = sky * exposed;
    let canopy = scatter * (ambient + 0.5 * sun_ground);
    // Cosine-weighted average of Schlick over the hemisphere.
    let fresnel = f0 + (1.0 - f0) * smoothstep(0.0, 0.04, f0) / 21.0;
    return mix(colour * (floor_light + canopy), floor_light + 0.5 * (sky * open + ambient), fresnel);
}

// The share of its reflected surroundings a leaf keeps in the crown.
fn leaf_reflected_share(shade: LeafShade) -> f32 {
    return mix(0.28 * shade.interior, 1.0, shade.exposed);
}

// How much the crown hides of the sky from wood that sees `sky` of it.
fn wood_occlusion(sky: f32, strength: f32) -> f32 {
    return 1.0 - volumetric_sky_occlusion(sky, strength, 1.72, 0.10);
}

// How far a shoot of this many pixels in radius shows sides of its own. Under
// half a pixel it shows none, and one point of its round, lit or shaded by
// chance, would stand for the whole of it.
fn round_resolved(pixels: f32) -> f32 {
    return smoothstep(0.55, 1.5, pixels);
}

// The course of a round, of any length, from how a place on it and the way
// round it, a `circle` of any size, change over the screen: the way that
// place moves while the circle stands still.
fn round_course(dx: vec3f, dy: vec3f, circle: vec2f, cx: vec2f, cy: vec2f) -> vec3f {
    return dx * (circle.x * cy.y - circle.y * cy.x) - dy * (circle.x * cx.y - circle.y * cx.x);
}

// The way a round shoot faces the eye, and the mean over the breadth the eye
// sees of it of how squarely a sun meets it. `along` is the shoot's course, of
// any length.
fn round_mean(along: vec3f, eye: vec3f, sun: vec3f) -> vec4f {
    let axis = along * inverseSqrt(max(dot(along, along), 1e-30));
    let toward = eye - axis * dot(axis, eye);
    let n = toward * inverseSqrt(max(dot(toward, toward), 1e-12));
    let level = vec2f(dot(sun, n), dot(sun, cross(axis, n)));
    let strength = length(level);
    // The sun stands this far round the shoot from the eye.
    let c = clamp(level.x / max(strength, 1e-6), -1.0, 1.0);
    return vec4f(n, 0.25 * strength * ((3.14159265 - acos(c)) * c + sqrt(1.0 - c * c)));
}

// The share of a light that reaches what is seen of a group of leaves drawn as
// one piece, which cannot shade itself. `behind` is that share with the eye and
// the light on opposite sides of it. An eye right before the light sees all it
// reaches, and less from the first step aside: a leaf's shadow is no wider than
// the leaf, and shows at once.
fn tree_within(behind: f32, eye: vec3f, sun: vec3f) -> f32 {
    return mix(1.0, behind, 0.5 * distance(eye, sun));
}

// The share of the sky the crown leaves a leaf, by the family's `strength`.
fn crown_sky_occlusion(sky: f32, strength: f32) -> f32 {
    return volumetric_sky_occlusion(sky, strength, 1.65, 0.12);
}

// Wood under a crown: the sky the crown leaves it, and the sunlight the
// ground (`floor_sun`) and the leaves (`leaf_sun`) return to its unlit side.
// `y` is the normal's height and `direct` the share of the sun it takes.
fn wood_sky_light(y: f32, occlusion: f32, ibl: vec3f, floor_sun: vec3f, leaf_sun: vec3f, direct: f32) -> vec3f {
    let up = 0.5 + 0.5 * y;
    let sky_vis = 1.0 - occlusion * mix(0.45, 1.0, up);
    let bounce = mix(floor_sun, leaf_sun, 0.35 + 0.48 * up);
    let canopy_pocket = 1.0 - 0.50 * occlusion;
    let scatter = bounce * vec3f(0.24, 0.17, 0.12) * (1.0 - direct) * canopy_pocket;
    return ibl * (0.72 * sky_vis) + scatter;
}

// The share of a petal's eye at `at`, its coordinate over [0, 1] from the
// base: the band as far as `reach`, its edge filtered over the pixel's
// `footprint` and, on a petal (1, else 0), feathered over the eye's own
// length. Where the footprint spans the whole petal it is the band's share of
// the coordinate (fn-217 DESIGN.md 8.2). A coordinate that stands still, as a
// stamen's does, is wholly in or out.
fn eye_share(at: f32, reach: f32, petal: f32, footprint: f32) -> f32 {
    let half = 0.5 * max(max(footprint, petal * min(0.21, reach)), 1e-6);
    let start = max(at - half, 0.0);
    let end = min(at + half, 1.0);
    return max(min(end, reach) - start, 0.0) / max(end - start, 1e-12);
}
