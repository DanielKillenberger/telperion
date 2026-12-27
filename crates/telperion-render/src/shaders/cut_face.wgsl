// The faces cuts left (`curve/faces.rs`): which limb each ends, the years the
// grower wrote down for it, and the tool that made it. The surface is a mesh of
// the core's own (`curve/cuts.rs`), what is finer than its triangles is
// `cut_tool.wgsl`'s, and the wood it goes through is `timber.wgsl`'s.
//
// A tree never cut is drawn without this file and without the other files'
// lines marked for it.

// `curve_emit.wgsl` marks a vertex of a face by an angle no bark has; past it
// is the low half of the first point of the run it ends.
const CUT_MIDDLE: f32 = 1048576.0;
// The rim round it says its limb's years by its angle: eight for each past this.
const CUT_RIM: f32 = 64.0;
// How far in from the outline the core's own mesh begins: `FACE_EDGE`.
const CUT_STRIP: f32 = 0.03124;

// The years a rim's angle says, and zero on any other bark.
fn cut_rim(angle: f32) -> f32 {
    return select(0.0, floor((angle - CUT_RIM) / 8.0), angle >= CUT_RIM && angle < CUT_MIDDLE);
}

fn cut_coord(coord: vec2f) -> vec2f {
    let years = cut_rim(coord.y);
    return vec2f(coord.x, coord.y - select(0.0, CUT_RIM + 8.0 * years, years > 0.0));
}

// Every triangle of a face starts from a vertex of its own, so its row is flat
// over them. `face` falls from one in the middle to zero at the outline and on
// all bark; the fraction of the run's name is the share of the way out.
fn mark_cut(out: ptr<function, Varying>, coord: vec2f) {
    (*out).face = 1.0 - fract(coord.x);
    // Any way round the limb will do, but none at all has no direction.
    (*out).surface = vec3f(0.0, 1.0, 0.0);
    (*out).row = cut_row(u32(coord.x) * 4096u + u32(coord.y - CUT_MIDDLE));
}

// Limbs that grew into each other share one cut. Each point of it belongs to
// the limb whose wood was there first, so a face counts as nearer to the eye
// by its years since: all of them at the pith, none at the smooth outline,
// and by the triangle in between. Only the depth moves; the wood stays put.
fn cut_first(years: f32, at: vec3f, clip: vec4f) -> f32 {
    let away = u.eye.xyz - at;
    let far = length(away);
    let near = u.view_projection * vec4f(at + away / far * years * (2e-5 + 1e-5 * far), 1.0);
    return near.z / near.w * clip.w;
}

struct CutLook {
    at: vec3f, // where the wood grew
    normal: vec3f,
    rho: f32, // the share of the way from the middle to the outline
    turn: f32, // how far the grain has turned the wood there
};

// The surface at one pixel: the mesh is its form, with the normal `form`, and the
// tool's finest marks lean that a little.
fn cut_surface(row: u32, rest: vec3f, dx: vec3f, dy: vec3f, rho: f32, form: vec3f, past: f32) -> CutLook {
    let tool = cut_tool(row);
    let b = CUT_ROWS + CUT_ROW_WORDS * (row - 1u);
    let plane = cut_vec(b + 8u);
    let axis = cut_vec(b + 12u).xyz;
    let axes = tool_axes(plane.xyz);
    // What stands high has turned with the grain: back to where it grew.
    let up = (dot(plane.xyz, rest) - plane.w) / dot(axis, plane.xyz);
    let turn = tool.turn * max(up, 0.0);
    let grown = tool_unspun(tool, axis, rest, up);
    let q = tool_place(tool, plane.xyz, axis, grown);
    let slope = turned_about(axes * tool_slope(tool, q, past, max(length(dx * axes), length(dy * axes))), axis, turn);
    // Between the core's mesh and the bark's end, whose normals are the bark's,
    // the triangles say how the face stands.
    let flat_form = cross(dx, dy) * select(-1.0, 1.0, dot(cross(dx, dy), plane.xyz) > 0.0);
    let normal = normalize(select(form, flat_form, rho > 1.0 - CUT_STRIP));
    let leaning = normalize(normal * (1.0 + dot(slope, normal)) - slope);
    return CutLook(grown, leaning, rho, turn);
}

fn cut_wood(row: u32, cut: CutLook, dx: vec3f, dy: vec3f, lift: f32, bark: vec3f) -> vec3f {
    let wood = cut_timber(row);
    let start = cut.at - wood.centre;
    let outline = length(start - wood.axis * dot(start, wood.axis)) / max(cut.rho, 1e-3);
    return timber(wood, cut.at, cut.normal, turned_about(dx, wood.axis, -cut.turn), turned_about(dy, wood.axis, -cut.turn), max(outline, 0.3 * wood.radius), lift, bark);
}

const CUT_ROUGH: f32 = 0.82;
