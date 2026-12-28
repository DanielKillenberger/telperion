// The faces cuts left (`curve/faces.rs`): which limb each ends, the years the
// grower wrote down for it, and the tool that made it. The surface is a mesh of
// the core's own (`curve/cuts.rs`), and what a pixel of it shows is
// `cut_look.wgsl`'s.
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
    // Any way round the limb will do, but none at all has no direction.
    (*out).surface = vec3f(0.0, 1.0, 0.0);
    (*out).row = cut_row(u32(coord.x) * 4096u + u32(coord.y - CUT_MIDDLE));
}

// Limbs that grew into each other share one cut. Each point of it belongs to
// the limb whose wood was there first, so a face counts as nearer to the eye
// by its years since: all of them at the pith, none at the smooth outline,
// and by the triangle in between. A young tree's years count for more
// (`curve/faces.rs`, `apart`). Only the depth moves; the wood stays put.
fn cut_first(years: f32, at: vec3f, clip: vec4f) -> f32 {
    let away = u.eye.xyz - at;
    let far = length(away);
    let near = u.view_projection * vec4f(at + away / far * years * timber_edge(CUT_YEAR) * (2e-5 + 1e-5 * far), 1.0);
    return near.z / near.w * clip.w;
}
