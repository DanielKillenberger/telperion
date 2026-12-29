// The bark of a tree another engine draws: the Studio's own skin (`skin.wgsl`)
// at one fragment, read from the family's rows and its two baked maps. Lengths
// are the tree's own metres about its foot, so a scaled tree keeps its bark.
// three.js (`packages/three/bark.ts`) has the lines `ALONE`, with directions in
// the world, Unreal (`TelperionBark.ush`) the lines `BEARER`, for its mesh
// says where a limb lies on its bearer, with directions in the tree's space.

// The rows `skin.wgsl` and what it calls read, named as the Studio's
// (`common.wgsl`). The last five belong to its light, which the engine brings.
struct Uniforms {
    bark: vec4f, bark_detail: vec4f, bark_structure: vec4f, bark_colour_detail: vec4f,
    fissure: vec4f, crest: vec4f, weathering: vec4f, orientation: vec4f,
    shoot: vec4f, mature: vec4f, mature_radius: vec4f, inner_bark: vec4f,
    lichen: vec4f, lenticel: vec4f, peel: vec4f, reflectance: vec4f,
    plate: vec4f, plate_profile: vec4f, grain: vec4f, moss: vec4f,
    eye: vec4f, sun_direction: vec4f, atlas_layers: vec4u,
    sky_zenith: vec4f, sky_horizon: vec4f, ground_colour: vec4f, sun: vec4f, leaf_front: vec4f,
    ray_forward: vec4f, ray_right: vec4f,
    shedding: array<vec4f, 4>, // PEEL
};
var<private> u: Uniforms;

@group(0) @binding(0) var bark_atlas_a: texture_2d_array<f32>;
@group(0) @binding(1) var bark_atlas_b: texture_2d_array<f32>;
@group(0) @binding(2) var bark_repeat: sampler;

struct Varying {
    clip: vec4f, // BEARER
    normal: vec3f,
    world: vec3f,
    surface: vec3f, // metres along, cosine and sine around
    radius_height_sky: vec4f,
    relief: vec3f, // the root valley, the mesh's own lift, what the ray is left
};

// Colour and roughness; normal and the share of all light that reaches the
// point; the share of the sun's that its own furrows leave it, how much it
// mirrors and, with `BEARER`, the share of the sky's light it gets.
fn tree_bark(place: vec3f, chart: vec4f, normal: vec3f, eye: vec3f, sun: vec3f,
    a: mat4x4f, b: mat4x4f, c: mat4x4f, d: mat4x4f, e: mat4x4f
    , peel: mat4x4f // PEEL
    // The bearer's chart by its share; that share, the root valley, how much // BEARER
    // of the relief the mesh carries and of the sky the crown leaves; and the // BEARER
    // pixel's place on the screen. // BEARER
    , weighted: vec4f, stand: vec4f, pixel: vec2f // BEARER
    ) -> mat4x4f {
    let none = vec4f(0.0);
    let sheds = array<vec4f, 4>(peel[0], peel[1], peel[2], peel[3]); // PEEL
    u = Uniforms(a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3], c[0], c[1], c[2], c[3],
        d[0], d[1], d[2], d[3], e[0], e[1], e[2], e[3],
        vec4f(eye, 1.0), vec4f(sun, 0.0), vec4u(0u), none, none, none, none, none, none, none
        , sheds // PEEL
        );
    // The long fibres that tear, as `inputs.rs` gives them to the Studio.
    u.moss.w *= 1.0 - bark_papery(u.peel.w * min(u.bark_detail.x / 0.002, 1.0),
        u.lenticel.z * min(u.lenticel.x * u.lenticel.y, 1.0));
    let radius = chart.w;
    let circle = normalize(chart.yz);
    let arc = circle * radius;
    let in = Varying(normal, place, vec3f(chart.x, circle), vec4f(radius, place.y, 1.0, 0.0), vec3f(0.0, 0.0, 1.0)); // ALONE
    // The mesh mixes what the limb and its bearer are due, so what it leaves is // BEARER
    // measured against that mix. The limb's own comes last: it sets `bark_shuts`. // BEARER
    let bearer = weighted.w / max(stand.x, 0.001); // BEARER
    let lent = mesh_share(bearer, bark_furrow(bark_age(bearer, max(place.y, 0.0)))); // BEARER
    let own = mesh_share(radius, bark_furrow(bark_age(radius, max(place.y, 0.0)))); // BEARER
    let held = 1.0 - saturate(stand.z / max(mix(own, lent, stand.x), 0.0001)); // BEARER
    let in = Varying(vec4f(pixel, 0.0, 1.0), normal, place, vec3f(chart.x, circle), // BEARER
        vec4f(radius, place.y, 1.0, stand.x), vec3f(stand.y, 0.0, held)); // BEARER
    let footprint = vec2f(length(dpdx(arc)) + length(dpdy(arc)), fwidth(chart.x));
    let flow = bark_flow(u.bark_detail.x, u.moss.w) * papery_gate();
    let frame = bark_frame_collar(place, in.surface, radius, u.bark_detail.x, u.plate.y,
        bark_relief(radius, u.bark_detail.x) * flow);
    let skin = hero_skin(in, frame, footprint, 0.0); // ALONE
    let w = stand.x; // BEARER
    let parent = parent_frame(place, weighted, w, u.bark_detail.x, u.plate.y, // BEARER
        bark_relief(weighted.w / max(w, 0.001), u.bark_detail.x) * flow); // BEARER
    let contact = socket_contact(chart.x, parent.surface.x, radius, parent.radius, w); // BEARER
    let resolved = 1.0; // BEARER
    LIMB_AND_BEARER; // BEARER
    let skin = mat; // BEARER
    let slope = bark_groove_slope(skin.groove, dpdx(place), dpdy(place));
    var bent = skin.sample.normal;
    if (SMOOTH_BARK && (u.lenticel.z > 0.0 || u.peel.w > 0.0)) {
        bent = relief_normal(bent, place, dpdx(place), dpdy(place), slope.x, slope.y);
    }
    let finish = bark_light(bent, place, skin.colour, skin.sample, skin.rough, u.reflectance.x, 0.0, skin.cover,
        skin.ridge, skin.uv, skin.blend, skin.footprint, u.inner_bark, u.weathering.w, skin.moss,
        bark_tile_size(u.bark_detail.x, u.plate.y), arc, chart.x);
    let recess = max(-skin.sample.height, 0.0);
    let cosine = max(dot(finish.normal, sun), 0.0);
    let floor_shade = 1.0 - u.bark_structure.y * bark_recess_loss(recess, cosine);
    return mat4x4f(vec4f(finish.pigment, finish.rough), vec4f(finish.normal, skin.visibility),
        vec4f(skin.shade * floor_shade, finish.specular, 0.0, 0.0), none); // ALONE
        vec4f(skin.shade * floor_shade, finish.specular, 1.0 - wood_occlusion(stand.w, u.bark_colour_detail.w), 0.0), none); // BEARER
}
