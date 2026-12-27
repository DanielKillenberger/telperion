// The faces cuts left (`curve/faces.rs`): which limb each ends, the years the
// grower wrote down for it, and the tool that made it. The surface is
// `cut_tool.wgsl`'s, and what it goes through is `timber.wgsl`'s.
//
// A tree never cut is drawn without this file and without the other files'
// lines marked for it.

// `curve_emit.wgsl` marks a vertex of a face by an angle no bark has; past it
// is the low half of the first point of the run it ends.
const CUT_MIDDLE: f32 = 1048576.0;
// The rim round it says its limb's years by its angle: eight for each past this.
const CUT_RIM: f32 = 64.0;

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
    (*out).surface = vec3f(0.0);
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
    at: vec3f, // where the surface stands in still air
    normal: vec3f,
    sun: f32, // the shares of the sun and of the sky its own relief leaves it
    sky: f32,
    rho: f32, // the share of the way from the middle to the outline
    turn: f32, // how far the grain has turned the wood there
};

// The surface at one pixel: the mesh carries what is broad, this what is fine.
// `light` is where the sun stands for a limb that wind has not moved.
fn cut_surface(row: u32, rest: vec3f, dx: vec3f, dy: vec3f, rho: f32, light: vec3f) -> CutLook {
    let tool = cut_tool(row);
    let b = CUT_ROWS + CUT_ROW_WORDS * (row - 1u);
    let plane = cut_vec(b + 8u);
    let axis = cut_vec(b + 12u).xyz;
    let axes = tool_axes(plane.xyz);
    // What stands high has turned with the grain: back to where it grew.
    let up = (dot(plane.xyz, rest) - plane.w) / dot(axis, plane.xyz);
    let turn = tool_turn(tool, up);
    let grown = tool_unspun(tool, axis, rest, up);
    let q = tool_place(tool, plane.xyz, axis, grown);
    let pixel = max(length(dx * axes), length(dy * axes));
    let step = max(0.7 * pixel, 0.0003);
    // How far relief throws its shade, by the size of what stands there.
    let reach = clamp(0.25 * tool.splinter.x * tool.breadth + 0.35 * tool.chip.x + 2.0 * tool.hinge, 0.004, 0.06);
    let sun = turned_about(light, axis, -turn);
    let flat_sun = sun * axes;
    let level = max(length(flat_sun), 1e-4);
    let climb = dot(sun, axis) / level;
    // A small face on the screen takes half the soundings.
    let few = pixel > 0.1 * reach;
    var h: array<f32, 13>;
    for (var k = 0; k < 13; k++) {
        if (few && k > 2 && k % 2 == 1) { h[k] = h[0]; continue; }
        var off = vec2f(0.0);
        if (k == 1) { off = vec2f(step, 0.0); }
        if (k == 2) { off = vec2f(0.0, step); }
        if (k > 2 && k < 9) {
            let turn = 1.0471976 * f32(k);
            off = reach * select(0.35, 1.0, k % 2 == 0) * vec2f(cos(turn), sin(turn));
        }
        if (k > 8) { off = flat_sun / level * reach * exp2(f32(k) - 11.0); }
        h[k] = tool_height(tool, q + off, rho * length(q + off) / max(length(q), 1e-5), pixel);
    }
    let x = axes[0] + axis * ((h[1] - h[0]) / step);
    let y = axes[1] + axis * ((h[2] - h[0]) / step);
    var hidden = 0.0;
    for (var k = 3; k < 9; k++) {
        let far = reach * select(0.35, 1.0, k % 2 == 0);
        hidden += max(h[k] - h[0], 0.0) / (max(h[k] - h[0], 0.0) + far);
    }
    var shade = 0.0;
    for (var k = 9; k < 13; k++) {
        let far = reach * exp2(f32(k) - 11.0);
        shade = max(shade, saturate((h[k] - h[0] - climb * far) / (0.35 * far)));
    }
    let on = tool.origin + axes * q;
    let foot = on - axis * ((dot(on, plane.xyz) - plane.w) / dot(axis, plane.xyz));
    return CutLook(foot + axis * h[0], turned_about(normalize(cross(x, y)), axis, turn), 1.0 - shade, 1.0 - 0.85 * hidden / select(6.0, 3.0, few), rho, turn);
}

fn cut_wood(row: u32, cut: CutLook, dx: vec3f, dy: vec3f, lift: f32, bark: vec3f) -> vec3f {
    let wood = cut_timber(row);
    let start = cut.at - wood.centre;
    let outline = length(start - wood.axis * dot(start, wood.axis)) / max(cut.rho, 1e-3);
    return timber(wood, cut.at, cut.normal, turned_about(dx, wood.axis, -cut.turn), turned_about(dy, wood.axis, -cut.turn), max(outline, 0.3 * wood.radius), lift, bark);
}

const CUT_ROUGH: f32 = 0.82;
