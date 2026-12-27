// A far tree's thin twigs, gathered into fewer and wider ones
// (`curve_arena/twigs.rs`). A job of them is one size of one tree: its
// `first_point` names the row with their box and bit 31, its `first_seg` the
// first twig and, in its top two bits, the size.
const TWIG_JOB: u32 = 0x80000000u;
const TWIG_LEVEL_SHIFT: u32 = 30u;
// The width of a box in pixels at which its twigs begin to give way to those
// of the boxes half as wide, and at which they have.
const TWIG_SPLIT: vec2f = vec2f(8.0, 11.0);
// The same width of the finest boxes, a thirty-second of the tree: between the
// two its twigs come to be drawn as wide as a near tree's.
const TWIG_NEAR: vec2f = vec2f(2.0, 5.0);
// Half the width in pixels past which none is drawn wider than what it stands
// for: a few thick bars are no crown of fine twigs, however much they hide.
const TWIG_MOST: f32 = 1.5;
// A flat strip, two pixels wide at most: its two sides' normals make it round.
const TWIG_VERTS: u32 = 4u;
const TWIG_INDICES: u32 = 6u;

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

// The radius a tree's own twig is drawn with where a metre is `pixels` long.
fn own_twig(radius: f32, pixels: f32) -> f32 {
    let taper = smoothstep(RIBBON_CULL_PX, RIBBON_FULL_PX, radius * pixels);
    return mix(radius * taper, max(radius, STROKE.x / pixels), ribbon_weight(radius, pixels, true));
}

// How wide a twig of this job is drawn, over what it is, where a metre is
// `pixels` long: its size gives way to a finer one closer by and to a wider
// one further off, and both to the tree's own twigs as those come in. A near
// tree's twigs are drawn wider than they are, so by then these are too.
fn twig_share(job: CurveJob, twig: Twig, pixels: f32, blend: f32) -> f32 {
    let head = (job.first_point & ~TWIG_JOB) * POINT_WORDS;
    let level = job.first_seg >> TWIG_LEVEL_SHIFT;
    let finest = bitcast<f32>(points[head + 6u]) * pixels;
    let own = finest * exp2(f32(level));
    let finer = select(smoothstep(TWIG_SPLIT.x, TWIG_SPLIT.y, own), 0.0, level == 0u);
    let wider = select(1.0 - smoothstep(TWIG_SPLIT.x, TWIG_SPLIT.y, 2.0 * own), 0.0,
        level + 1u == points[head + 7u]);
    let near = max(twig.radius, own_twig(twig.radius, pixels));
    let whole = mix(twig.radius, near, smoothstep(TWIG_NEAR.x, TWIG_NEAR.y, finest));
    let most = twig.radius * max(1.0, TWIG_MOST / (twig.half * pixels));
    let left = clamp(whole - own_twig(twig.radius * blend, pixels), 0.0, most);
    return (1.0 - finer) * (1.0 - wider) * left / twig.radius;
}

// Where a point of a twig is drawn as seen from `eye`: further off along the
// line of sight, by up to its box's width the less sky it has. A shoot deep in
// a crown has its own leaves before it, but the one drawn for a box of them
// would lie before half of theirs. None sinks below the tree's foot. The last
// lane is how much wider it has to be there to look as wide.
fn twig_behind(at: vec3f, eye: vec3f, job: CurveJob, sky: f32) -> vec4f {
    let head = (job.first_point & ~TWIG_JOB) * POINT_WORDS;
    let box = bitcast<f32>(points[head + 6u]) * exp2(f32(job.first_seg >> TWIG_LEVEL_SHIFT));
    let far = max(distance(at, eye), 1e-3);
    let away = (at - eye) / far;
    let ground = max(at.y, 0.0) / max(-away.y, 1e-3);
    let back = min(box * (1.0 - sky), ground);
    return vec4f(at + away * back, 1.0 + back / far);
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
    return TWIG_VERTS | ((TWIG_INDICES / 3u) << 16u);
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
    let behind = twig_behind(twig.ends[emit_lane], eye, job, twig.sky);
    p.centre = behind.xyz;
    p.along = f32(emit_lane) * length(span);
    p.normal = normalize(cross(up, tg));
    p.binormal = cross(tg, p.normal);
    p.sky_vis = twig.sky;
    let drawn = twig.half * behind.w * twig_share(job, twig, twig_pixels(ends), saturate(tree.wind_meta.w));
    let faced = ribbon_facing(p, tg, eye);
    for (var k = 0u; k < 2u; k++) {
        let out = faced.side * (2.0 * f32(k) - 1.0);
        let n = normalize(faced.crest * 0.25 + out);
        let angle = atan2(dot(n, p.binormal), dot(n, p.normal));
        write_vertex(v_dst + 2u * emit_lane + k, p.centre + out * drawn, n, p.along, angle,
            twig.radius, true, job.tree_id, twig.limb, p.sky_vis);
    }
    if (emit_lane != 0u) { return; }
    var order = array<u32, 6>(0u, 1u, 2u, 2u, 1u, 3u);
    for (var k = 0u; k < 6u; k++) { out_indices[i_dst + k] = v_dst + order[k]; }
}
