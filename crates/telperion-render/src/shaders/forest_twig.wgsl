// A far tree's thin twigs, gathered into fewer and wider ones
// (`curve_arena/twigs.rs`). A job of them is one size of one tree: its
// `first_point` names the row with their box and bit 31, its `first_seg` the
// first twig and, in its top two bits, the size.
const TWIG_JOB: u32 = 0x80000000u;
const TWIG_LEVEL_SHIFT: u32 = 30u;
// The width of a box in pixels at which its twigs begin to give way to those
// of the boxes half as wide, and at which they have.
const TWIG_SPLIT: vec2f = vec2f(8.0, 11.0);

struct Twig {
    ends: array<vec3f, 2>,
    half: f32,   // half its drawn width
    radius: f32, // the mean radius of those it stands for
    sky: f32,
    limb: u32,
}

fn is_twig_job(job: CurveJob) -> bool {
    return (job.first_point & TWIG_JOB) != 0u;
}

fn load_twig(job: CurveJob, i: u32) -> Twig {
    let head = (job.first_point & ~TWIG_JOB) * POINT_WORDS;
    let at = head + POINT_WORDS + 4u * (extractBits(job.first_seg, 0u, TWIG_LEVEL_SHIFT) + i);
    let low = vec3f(bitcast<f32>(points[head]), bitcast<f32>(points[head + 1u]), bitcast<f32>(points[head + 2u]));
    let side = vec3f(bitcast<f32>(points[head + 3u]), bitcast<f32>(points[head + 4u]), bitcast<f32>(points[head + 5u]));
    let xy = unpack2x16unorm(points[at]);
    let zx = unpack2x16unorm(points[at + 1u]);
    let yz = unpack2x16unorm(points[at + 2u]);
    let look = points[at + 3u];
    var twig: Twig;
    twig.ends[0] = low + side * vec3f(xy, zx.x);
    twig.ends[1] = low + side * vec3f(zx.y, yz);
    twig.half = exp2(f32(extractBits(look, 16u, 8u)) * (15.0 / 255.0) - 13.0);
    twig.radius = exp2(f32(extractBits(look, 24u, 4u)) * (6.0 / 15.0) - 12.0);
    twig.sky = f32(look >> 28u) / 15.0;
    twig.limb = look & 0xFFFFu;
    return twig;
}

fn twig_ends(twig: Twig, tree: ForestTreeGpu) -> array<vec3f, 2> {
    var fs: FellSegment;
    fs.p0.centre = twig.ends[0];
    fs.p1.centre = twig.ends[1];
    fs.kind = select(0u, FELL_UPPER, fell_cut(tree.fell));
    return segment_world(fs, tree);
}

// The share of its width a twig of this job is drawn with where a metre is
// `pixels` long: its size gives way to a finer one closer by and to a wider
// one further off, and both to the tree's own twigs as they come in.
fn twig_share(job: CurveJob, twig: Twig, pixels: f32, blend: f32) -> f32 {
    let head = (job.first_point & ~TWIG_JOB) * POINT_WORDS;
    let level = job.first_seg >> TWIG_LEVEL_SHIFT;
    let own = bitcast<f32>(points[head + 6u]) * exp2(f32(level)) * pixels;
    let finer = select(smoothstep(TWIG_SPLIT.x, TWIG_SPLIT.y, own), 0.0, level == 0u);
    let wider = select(1.0 - smoothstep(TWIG_SPLIT.x, TWIG_SPLIT.y, 2.0 * own), 0.0,
        level + 1u == points[head + 7u]);
    let near = twig.radius * blend;
    let taper = smoothstep(RIBBON_CULL_PX, RIBBON_FULL_PX, near * pixels);
    let drawn = mix(near * taper, max(near, STROKE.x / pixels), ribbon_weight(near, pixels, true));
    return (1.0 - finer) * (1.0 - wider) * saturate(1.0 - drawn / twig.radius);
}

fn twig_pixels(ends: array<vec3f, 2>) -> f32 {
    return endpoint_r_px(0.5 * (ends[0] + ends[1]), 1.0);
}

fn count_twig(job: CurveJob, i: u32, tree: ForestTreeGpu) -> u32 {
    if (fell_cleared(tree.fell)) { return 0u; }
    let twig = load_twig(job, i);
    let ends = twig_ends(twig, tree);
    let middle = 0.5 * (ends[0] + ends[1]);
    // The wind's sway past its place, as for a segment of the wood.
    if (!in_view(middle, 0.5 * distance(ends[0], ends[1]) + twig.half + 2.0)) { return 0u; }
    if (twig_share(job, twig, twig_pixels(ends), saturate(tree.wind_meta.w)) <= 0.0) { return 0u; }
    return RIBBON_VERTS | ((RIBBON_INDICES / 3u) << 16u);
}

fn emit_twig(job: CurveJob, i: u32, tree: ForestTreeGpu, v_dst: u32, i_dst: u32) {
    let twig = load_twig(job, i);
    let ends = twig_ends(twig, tree);
    let felled = fell_cut(tree.fell);
    fell_hinged = select(0u, FELL_HINGED, felled);
    fell_ceiling = 1e30;
    fell_floor = -1e30;
    fell_plane = 0.0;
    cut_height = tree.fell.w;
    var eye = rotate_y(cfg.eye.xyz - tree.pos_yaw.xyz, -tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y);
    if (felled) { eye = fell_rest_point(eye, tree.fell); }
    let span = twig.ends[1] - twig.ends[0];
    let tg = span / max(length(span), 1e-6);
    let up = select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(tg.y) > 0.9);
    var p: Point;
    p.centre = twig.ends[emit_lane];
    p.along = f32(emit_lane) * length(span);
    p.normal = normalize(cross(up, tg));
    p.binormal = cross(tg, p.normal);
    p.sky_vis = twig.sky;
    let share = twig_share(job, twig, twig_pixels(ends), saturate(tree.wind_meta.w));
    let facing = ribbon_facing(p, tg, eye);
    emit_strip_end(p, facing, twig.radius, twig.half * share, v_dst + 3u * emit_lane, true, job.tree_id, twig.limb);
    if (emit_lane == 0u) { emit_strip(v_dst, i_dst); }
}
