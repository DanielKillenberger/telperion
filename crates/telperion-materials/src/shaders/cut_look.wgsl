// What a pixel of a cut face shows: the tool's finest marks (`cut_tool.wgsl`) on
// the core's own mesh, and the wood it goes through (`timber.wgsl`).
//
// The includer says what it knows of the face in `row`: `cut_plane`, the plane
// of the cut and its offset, `cut_timber`, the wood, and `cut_tool`, the tool.

// How far in from the outline the core's own mesh begins: `FACE_EDGE`.
const CUT_STRIP: f32 = 0.03124;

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
    let plane = cut_plane(row);
    let axis = cut_timber(row).axis;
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
