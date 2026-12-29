// A flower's stalks under Three.js (`packages/three/stalk.ts`): where the
// Studio's vertex stage lays each of their vertices (`organ.wgsl`).

// What `stalk.wgsl` reads of the Studio's uniforms.
struct Uniforms { stalk: vec4f, eye: vec4f };
var<private> u: Uniforms;

// A stalk's vertex, in the tree's own space: where it stands, the way it
// faces, and one on the stalk or two on the cup, which begins past one.
// `placed` is the floret's or the rachis's instance matrix and `rows` the
// family's; `stage` holds the fruit's size, the share that has emerged and how
// much of the flower has become a cone, which has no cup.
fn tree_stalk(coord: vec2f, placed: mat4x4f, stage: vec3f, rows: vec4f, load: f32) -> mat4x4f {
    u = Uniforms(rows, vec4f(0.0));
    let scale = length(placed[0].xyz);
    let frame = mat3x3f(placed[0].xyz / scale, placed[1].xyz / scale, placed[2].xyz / scale);
    var s = stalk_vertex(coord, placed[3].xyz, frame, scale, stage.y, stage.x, load);
    let pedicel = coord.x > -1.5;
    if (stage.z > 0.0 && pedicel) {
        let code = u32(max(coord.y, 0.0) + 0.5);
        s.at += cone_stalk(frame, code / STALK_SIDES, code % STALK_SIDES, stage.y) * stage.z;
    }
    let cup = pedicel && stage.z < 0.5 && coord.y >= 10.0 * f32(STALK_SIDES);
    return mat4x4f(vec4f(s.at.x, max(s.at.y, 0.0), s.at.z, 1.0), vec4f(s.normal, 0.0),
        vec4f(select(1.0, 2.0, cup)), vec4f(0.0));
}
