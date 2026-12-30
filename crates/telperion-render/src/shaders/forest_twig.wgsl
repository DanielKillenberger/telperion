// A far tree's thin twigs, gathered into fewer and wider ones
// (`curve_arena/twigs.rs`). A job of them is one size of one tree: its
// `first_point` names the row with their box and bit 31, its `first_seg` the
// first twig and, in its top three bits, the size.
const TWIG_JOB: u32 = 0x80000000u;
const TWIG_LEVEL_SHIFT: u32 = 29u;
// The width of a box in pixels at which its twigs begin to give way to those
// of the boxes half as wide, and at which they have.
const TWIG_SPLIT: vec2f = vec2f(11.0, 15.0);
// The same width of the widest boxes, a quarter of the tree: between the two
// its twigs come to be drawn as wide as a near tree's.
const TWIG_NEAR: vec2f = vec2f(16.0, 40.0);
// How many sizes a near tree has. A far one goes without the finest, which so
// comes in by degree as the tree's own twigs begin to.
const TWIG_SIZES: u32 = 5u;
const TWIG_FINEST_IN: f32 = 0.25;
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
    dead: bool,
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
    // Where some of the tree's are dead, the lowest bit of the width says which.
    let wide = extractBits(look, 16u, 8u);
    twig.dead = (points[head + 7u] & (wide << 16u) & 0x10000u) != 0u;
    twig.half = exp2(f32(wide) * (15.0 / 255.0) - 13.0);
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

// Where a twig is on screen: how long a metre is there in pixels, that of a
// ribbon there (`ribbon_pixels`), and the ribbon's side.
struct TwigView {
    pixels: f32,
    ribbon: f32,
    side: vec3f,
}

fn twig_view(ends: array<vec3f, 2>) -> TwigView {
    let middle = 0.5 * (ends[0] + ends[1]);
    let across = cross(ends[1] - ends[0], middle - cfg.eye.xyz);
    return TwigView(endpoint_r_px(middle, 1.0), ribbon_pixels(middle),
        across / max(length(across), 1e-9));
}

// The radius a near tree's own twig is drawn with there (`emit_ribbon_end`).
fn own_twig(radius: f32, view: TwigView) -> f32 {
    let taper = smoothstep(RIBBON_CULL_PX, RIBBON_FULL_PX, radius * view.pixels);
    return ribbon_width(radius, view.ribbon, view.side, cfg.forward.xyz, taper,
        ribbon_weight(radius, view.ribbon, true));
}

// How wide a twig of this job is drawn, over what it is: its size gives way to a finer one closer by and to a wider
// one further off, and both to the tree's own twigs as those come in. A near
// tree's twigs are drawn wider than they are, so by then these are too. A twig
// alone in its box is the same one in both sizes, so of the full width the wider
// size draws the one side and the finer the other: the second lane is how far
// aside, in half widths. The third is that full width. The fourth
// discounts the minimum screen stroke only. Keep all of the area gathered
// from the other twigs in the box.
fn twig_share(job: CurveJob, twig: Twig, view: TwigView, blend: f32) -> vec4f {
    let pixels = view.pixels;
    let head = (job.first_point & ~TWIG_JOB) * POINT_WORDS;
    let level = job.first_seg >> TWIG_LEVEL_SHIFT;
    let sizes = points[head + 7u] & 0xFFu;
    let own = bitcast<f32>(points[head + 6u]) * pixels * exp2(f32(level));
    let near_by = select(1.0, smoothstep(0.0, TWIG_FINEST_IN, blend), sizes == TWIG_SIZES);
    let finer = select(smoothstep(TWIG_SPLIT.x, TWIG_SPLIT.y, own), 0.0, level == 0u)
        * select(1.0, near_by, level == 1u);
    let wider = select(1.0 - smoothstep(TWIG_SPLIT.x, TWIG_SPLIT.y, 2.0 * own)
        * select(1.0, near_by, level == 0u), 0.0, level + 1u == sizes);
    let widest = own * exp2(f32(sizes - 1u - level));
    // At a wide lens edge the same screen stroke can be narrower in
    // metres. Follow that narrowing as the twig comes in, or the box
    // still draws a sliver beside a twig that has taken its whole place.
    let near = own_twig(twig.radius, view);
    let reach = smoothstep(TWIG_NEAR.x, TWIG_NEAR.y, widest);
    let whole = mix(twig.radius, near, select(reach, blend, near < twig.radius));
    let most = twig.radius * max(1.0, TWIG_MOST / (twig.half * pixels));
    let left = clamp(whole - own_twig(twig.radius * blend, view), 0.0, most);
    let widths = vec3f((1.0 - finer) * (1.0 - wider), finer - wider, 1.0) * left / twig.radius;
    return vec4f(widths, twig.radius / clamp(whole, twig.radius, most) - 1.0);
}

// How far aside one drawn so wide is in metres: past the tree's own twig in its
// place, which while it comes in is as far to the other side (`emit_curve`). Two
// sizes that share the twig's width go as far as one with all of it.
fn twig_aside(drawn: vec3f, twig: Twig, view: TwigView, blend: f32) -> f32 {
    let own = own_twig(twig.radius * blend, view);
    let more = drawn.z * (1.0 - twig.radius / max(twig.half, twig.radius));
    return drawn.y + own + min(more, own);
}

// Where a point of a twig is drawn as seen from `eye`: further off along the
// line of sight, by its box's width times the leaves' share of leaves and
// twigs. A shoot has its own leaves all round it, but the one drawn for a box
// of them would lie before half of theirs (`TwigLevel::behind`). None
// sinks below the tree's foot. The last lane is how much wider it has to be
// there to look as wide.
fn twig_behind(at: vec3f, eye: vec3f, job: CurveJob) -> vec4f {
    let head = (job.first_point & ~TWIG_JOB) * POINT_WORDS;
    let box = bitcast<f32>(points[head + 6u]) * exp2(f32(job.first_seg >> TWIG_LEVEL_SHIFT));
    let far = max(distance(at, eye), 1e-3);
    let away = (at - eye) / far;
    let ground = max(at.y, 0.0) / max(-away.y, 1e-3);
    let leafy = f32(extractBits(points[head + 7u], 8u, 8u)) / 255.0;
    let back = min(box * leafy, ground);
    return vec4f(at + away * back, 1.0 + back / far);
}

fn count_twig(job: CurveJob, i: u32, tree: ForestTreeGpu) -> u32 {
    if (fell_cleared(tree.fell)) { return 0u; }
    let twig = load_twig(job, i);
    let ends = twig_ends(twig, tree);
    let middle = 0.5 * (ends[0] + ends[1]);
    // The wind's sway past its place, as for a segment of the wood.
    if (!in_view(middle, 0.5 * distance(ends[0], ends[1]) + twig.half + 2.0)) { return 0u; }
    if (twig_share(job, twig, twig_view(ends), saturate(tree.wind_meta.w)).x <= 0.0) { return 0u; }
    return TWIG_VERTS | ((TWIG_INDICES / 3u) << 16u);
}

fn emit_twig(job: CurveJob, i: u32, tree: ForestTreeGpu, v_dst: u32, i_dst: u32) {
    let twig = load_twig(job, i);
    dead = twig.dead;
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
    let behind = twig_behind(twig.ends[emit_lane], eye, job);
    p.centre = behind.xyz;
    p.along = f32(emit_lane) * length(span);
    p.normal = normalize(cross(up, tg));
    p.binormal = cross(tg, p.normal);
    p.sky_vis = twig.sky;
    let blend = saturate(tree.wind_meta.w);
    let view = twig_view(ends);
    let share = twig_share(job, twig, view, blend);
    ring_valley = share.w;
    let drawn = twig.half * behind.w * share.xyz;
    let aside = twig_aside(drawn, twig, view, blend);
    // Both levels hit the same pixel. The composite counts the hits
    // together, so each reports its place across the unsplit stroke.
    let whole = max(drawn.z + (aside - drawn.y), 1e-12);
    let faced = ribbon_facing(p, tg, eye);
    // One pair shares the tree, limb, material radius and length.
    let b = v_dst + 16u * emit_lane;
    let compact = cfg.strips.x != 0u;
    if (compact) {
        store_axis(b, p.centre);
        store_axis(b + 3u, faced.side);
        store_axis(b + 6u, faced.crest);
        out_vertices[b + 13u] = strip_codes(strip_code((-drawn.x + aside) / whole),
            strip_code((drawn.x + aside) / whole), 0u);
        out_vertices[b + 14u] = bitcast<f32>(select(job.tree_id, strip_meta(twig.limb, twig.sky), emit_lane != 0u));
        let radius = select(twig.radius, dead_wood(twig.radius), dead);
        out_vertices[b + 15u] = select(radius, p.along, emit_lane != 0u);
    }
    for (var k = 0u; k < 2u; k++) {
        let edge = 2.0 * f32(k) - 1.0;
        let out = faced.side * edge;
        let n = normalize(faced.crest * 0.25 + out);
        let angle = atan2(dot(n, p.binormal), dot(n, p.normal));
        if (compact) {
            out_vertices[b + 9u + k] = edge * drawn.x + aside;
            out_vertices[b + 11u + k] = angle;
            continue;
        }
        strip_lane = strip_code((edge * drawn.x + aside) / whole);
        write_vertex(v_dst + 2u * emit_lane + k, p.centre + faced.side * (edge * drawn.x + aside), n, p.along, angle,
            twig.radius, true, job.tree_id, twig.limb, p.sky_vis);
    }
    if (emit_lane != 0u || compact) { return; }
    var order = array<u32, 6>(0u, 2u, 1u, 2u, 3u, 1u);
    for (var k = 0u; k < 6u; k++) { out_indices[i_dst + k] = v_dst + order[k]; }
}
