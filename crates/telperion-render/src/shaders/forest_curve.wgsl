// Shared GPU view-evaluated forest wood tessellation: evaluates active Mid/Far
// tree curve segments continuously from camera position, frustum planes, and
// pixels_per_metre. Each page packs rounded and gathered strip ends ahead
// of its 44-byte tube vertices. Near pages keep conventional vertices for
// their shadow pass. All pages share a vertex and index pair per output.

struct CurveFrameConfig {
    eye: vec4<f32>,         // xyz = camera world pos, w = near plane
    forward: vec4<f32>,     // xyz = camera unit forward, w = pixels_per_metre
    planes: array<vec4<f32>, 6>,
    segment_count: u32,
    block_count: u32,
    row_groups: u32,
    job_count: u32,
    max_vertices: u32,
    max_indices: u32,
    max_trees: u32,
    slack: f32, // how far past the view wood is kept, a share of its distance; below zero all is
    strips: vec4u,
    bands: array<vec4f,16>,
};

struct CurveSegment {
    p0: u32, // from the tree's first point; job_segment has it in the page
    flags: u32,
};

struct CurveJob {
    first_seg: u32,
    seg_count: u32,
    out_offset: u32,
    tree_id: u32,
    first_point: u32,
};

struct ForestTreeGpu {
    pos_yaw: vec4<f32>,
    sin_cos_mat_h: vec4<f32>,
    box_min_overlap: vec4<f32>,
    box_ext_prefix: vec4<f32>,
    crown_min_valid: vec4<f32>,
    crown_max_phase: vec4<f32>,
    wind_sway: vec4<f32>,
    curve_shape: vec4<f32>,
    wind_meta: vec4<f32>,
    shadow_meta: vec4<f32>,
    fell: vec4<f32>,
    base_min_scale: vec4f,
    base_ext_scale: vec4f,
    bark_relief_a: vec4<f32>,
    bark_relief_b: vec4<f32>,
};

struct Point {
    centre: vec3<f32>,
    radius: f32,
    along: f32,
    normal: vec3<f32>,
    binormal: vec3<f32>,
    sky_vis: f32,
};

@group(1) @binding(0) var<uniform> cfg: CurveFrameConfig;
@group(1) @binding(1) var<storage, read> points: array<u32>;
@group(1) @binding(2) var<storage, read> segments: array<CurveSegment>;
@group(1) @binding(3) var<storage, read> trees: array<ForestTreeGpu>;
@group(1) @binding(4) var<storage, read> jobs: array<CurveJob>;
// One binding keeps emission at WebGPU's eight storage buffers.
struct SegmentWork {
    counts_job: vec2<u32>,
    offsets: vec2<u32>,
};
// Past the segments' own, the slices of dense segments.
@group(0) @binding(0) var<storage, read_write> work: array<SegmentWork>;
// The slices counted, as an indirect dispatch.
@group(1) @binding(6) var<storage, read_write> dense: array<atomic<u32>, 3>;
struct Block {
    mesh: vec4u,  // vertices, indices, two tube ranks
    ends: vec2u,  // rounded and gathered strips
}
@group(1) @binding(7) var<storage, read_write> scan_blocks: array<Block>;
@group(1) @binding(8) var<storage, read_write> draw_args: array<atomic<u32>>;
@group(1) @binding(9) var<storage, read_write> out_vertices: array<f32>;
@group(1) @binding(10) var<storage, read_write> out_indices: array<u32>;
@group(1) @binding(11) var<storage, read_write> shared_cursor: array<atomic<u32>>;

const PI: f32 = 3.14159265359;
const TAU: f32 = 6.28318530718;
const POINT_WORDS: u32 = 8u;
const VERTEX_FLOATS: u32 = 11u;
const FLAG_ROOT: u32 = 1u;
const FLAG_TRUNK: u32 = 2u;
const FLAG_FINE_TWIG: u32 = 4u;
const FLAG_SURFACE_ROOT: u32 = 8u;
const FLAG_TRUNK_COLLARS: u32 = 16u;
const RIBBON_CULL_PX: f32 = 0.18;
const RIBBON_FULL_PX: f32 = 0.55;
const TUBE_START_PX: f32 = 1.15;
const RIBBON_VERTS: u32 = 6u;
const RIBBON_INDICES: u32 = 12u;
const MIN_TUBE_SIDES: u32 = 8u;
const MAX_TUBE_SIDES: u32 = 24u;

// Match standalone perspective coverage, including at the frustum edges.
fn ribbon_pixels(wp: vec3<f32>) -> f32 {
    return cfg.forward.w / max(dot(wp - cfg.eye.xyz, cfg.forward.xyz), cfg.eye.w);
}

fn endpoint_r_px(wp: vec3<f32>, r: f32) -> f32 {
    let dist = length(wp - cfg.eye.xyz);
    return (r * cfg.forward.w) / max(dist, cfg.eye.w);
}

fn tube_sides(r_px: f32) -> u32 {
    return clamp(u32(round(2.6 * sqrt(max(r_px, 0.0)))), MIN_TUBE_SIDES, MAX_TUBE_SIDES);
}

// Subdivide on both axes where the portrait resolves. Endpoint density
// depends on that endpoint alone, so the next segment meets it exactly.
const PORTRAIT_SIDES = 192u;
const RELIEF_SIDES = 1024u;
const RELIEF_PIXELS = 800.0;
// The interior rings are a portrait's, not the denser end's.
const JOB_PORTRAIT_BIT: u32 = 0x00800000u;
// Triangles one segment may write: its count is packed in sixteen bits.
const SEGMENT_TRIANGLES: u32 = 65535u;
// A segment of many rings is emitted by slices of `SLICE_RINGS` rings, one a
// workgroup: two lanes walking all of it would hold the whole frame.
const JOB_SLICED_BIT: u32 = 0x00400000u;
const DENSE_VERTICES: u32 = 512u;
const SLICE_RINGS: u32 = 4u;
const FLAG_RELIEF_RUN: u32 = 0x80000000u;
const FLAG_DEAD: u32 = 0x40000000u;
// A strand of loose fibre, which no view asks to be round.
const FLAG_FIBRE: u32 = 0x20000000u;
const FIBRE_SIDES: u32 = 4u;
// Whether the wood in hand is dead (`Tree::dead`).
var<private> dead: bool;
fn portrait_sides(p: Point, pixels: f32, band: vec4f) -> u32 {
    if (p.centre.y < band.y-p.radius || p.centre.y > band.z+p.radius) { return tube_sides(pixels); }
    return max(tube_sides(pixels),u32(min(192.0,ceil(3.0*pixels))));
}
// Local continuous bark-relief gate [0, 1], matching `Curve::relief_gate_at`.
fn forest_relief_gate(radius: f32, y: f32, tree: ForestTreeGpu) -> f32 {
    let yf = tree.bark_relief_a.x;
    let mf = tree.bark_relief_a.y;
    if (radius <= 0.025 || (yf <= 0.14 && mf <= 0.14)) { return 0.0; }
    let mr = tree.bark_relief_a.z;
    let ms = tree.bark_relief_a.w;
    let uh = tree.bark_relief_b.x;
    let us = tree.bark_relief_b.y;
    let r_age = select(0.0, smoothstep(mr, mr + max(ms, 1e-6), radius), mr > 0.0);
    let h_age = select(1.0, 1.0 - smoothstep(uh, uh + max(us, 1e-6), max(y, 0.0)), uh > 0.0);
    let age = select(r_age, select(h_age, r_age * h_age, mr > 0.0), uh > 0.0);
    let furrow = select(yf, mix(yf, mf, age), mr > 0.0 || uh > 0.0);
    return smoothstep(0.14, 0.24, furrow);
}
// How far past the view's edge wood at `at` is kept (`standing.rs`).
fn view_slack(at: vec3<f32>) -> f32 {
    return cfg.slack * (distance(at, cfg.eye.xyz) + 8.0);
}
// Whether anything within `reach` of `centre` stands inside the frustum,
// half a metre let to the wind.
fn in_view(centre: vec3<f32>, reach: f32) -> bool {
    if (cfg.slack < 0.0) { return true; }
    let past = reach + 0.5 + view_slack(centre);
    for (var k = 0u; k < 6u; k++) {
        if (dot(cfg.planes[k].xyz, centre) + cfg.planes[k].w < -past) { return false; }
    }
    return true;
}
// How far apart vertices stand to carry the bark's relief here, or zero
// where the mesh has none to carry: `Curve::relief_spacing`.
fn relief_spacing(wp: vec3<f32>, local_y: f32, r: f32, reach: f32, tree: ForestTreeGpu) -> f32 {
    if (!in_view(wp, reach)) { return 0.0; }
    let spacing = 4.0 / min(ribbon_pixels(wp), RELIEF_PIXELS);
    if (spacing >= tree.bark_relief_b.w || forest_relief_gate(r, local_y, tree) <= 0.0) { return 0.0; }
    return spacing;
}
// Doubling from `least`, so a nearer view adds vertices and moves none.
fn relief_steps(length: f32, spacing: f32, least: f32, most: u32) -> u32 {
    return min(u32(least * exp2(ceil(log2(max(length / (spacing * least), 1.0))))), most);
}
// An end's sides where the bark's relief stands on the mesh. They depend on
// that end alone, so the next segment meets it exactly.
fn relief_sides(wp: vec3<f32>, local_y: f32, r: f32, base_sides: u32, tree: ForestTreeGpu) -> u32 {
    let spacing = relief_spacing(wp, local_y, r, 1.5 * r, tree);
    if (spacing <= 0.0) { return base_sides; }
    return max(base_sides, relief_steps(TAU * r, spacing, 8.0, RELIEF_SIDES));
}
// Sides in the job word's high byte: as they are, or a relief's doublings.
// Reserve a second code for an eight-sided end under two pixels
// in radius. Ordinary sides end at 192, relief codes at 210.
const THIN_EIGHT = 255u;
fn pack_sides(sides: u32) -> u32 {
    return select(sides, 200u + firstTrailingBit(sides), sides >= 200u) << 24u;
}
fn unpack_sides(job: u32) -> u32 {
    let code = select(job >> 24u, 8u, (job >> 24u) == THIN_EIGHT);
    return select(code, 1u << (code - min(code, 200u)), code >= 200u);
}

// Area/silhouette-matched circumradius factor so an N-sided tube matches the
// camera-facing ribbon width within ~4% across all roll angles at N=8 and
// converges to 1.0 as N grows.
fn tube_radius_match(sides: u32) -> f32 {
    return 1.0 / sqrt(max(cos(PI / f32(sides)), 0.5));
}

const MAX_FLUTE_AMP: f32 = 0.36;
const MAX_SPIRAL_TURNS: f32 = 2.0;
const CAMBIAL_R_LO: f32 = 0.06;
const CAMBIAL_R_HI: f32 = 0.24;
const FURROW_LOBES: f32 = 5.0;
const FURROW_R_LO: f32 = 0.028;
const FURROW_R_HI: f32 = 0.115;
fn forest_cambial_weight_and_deriv(radius: f32, is_root: bool) -> vec2<f32> {
    if (is_root) {
        if (radius <= 0.10) { return vec2<f32>(0.0, 0.0); }
        if (radius >= 0.24) { return vec2<f32>(0.35, 0.0); }
        let span = 0.24 - 0.10;
        let t = (radius - 0.10) / span;
        return vec2<f32>(0.35 * t * t * (3.0 - 2.0 * t), 0.35 * 6.0 * t * (1.0 - t) / span);
    }
    if (radius <= CAMBIAL_R_LO) { return vec2<f32>(0.0, 0.0); }
    if (radius >= CAMBIAL_R_HI) { return vec2<f32>(1.0, 0.0); }
    let span = CAMBIAL_R_HI - CAMBIAL_R_LO;
    let t = (radius - CAMBIAL_R_LO) / span;
    return vec2<f32>(t * t * (3.0 - 2.0 * t), 6.0 * t * (1.0 - t) / span);
}

fn forest_furrow_weight_and_deriv(radius: f32) -> vec2<f32> {
    if (radius <= FURROW_R_LO) { return vec2<f32>(0.0, 0.0); }
    if (radius >= FURROW_R_HI) { return vec2<f32>(1.0, 0.0); }
    let span = FURROW_R_HI - FURROW_R_LO;
    let t = (radius - FURROW_R_LO) / span;
    return vec2<f32>(t * t * (3.0 - 2.0 * t), 6.0 * t * (1.0 - t) / span);
}

fn endpoint_flute_scale(r_px: f32, enabled: bool) -> f32 {
    return select(0.0, smoothstep(4.0, 10.0, r_px), enabled);
}

fn eval_forest_profile(
    cambial_fluting: f32,
    spiral_grain: f32,
    furrow_depth: f32,
    inv_h: f32,
    px_scale: f32,
    radius: f32,
    along: f32,
    slope: f32,
    angle: f32,
    is_root: bool,
    relief_gate: f32,
) -> vec3<f32> {
    if (px_scale <= 0.0) { return vec3<f32>(1.0, 0.0, 0.0); }
    var profile = 1.0;
    var d_theta = 0.0;
    var d_s = 0.0;
    if (furrow_depth > 0.0 && cambial_fluting < 1.0) {
        var f_scale = max(1.0 - cambial_fluting, 0.0);
        if (relief_gate > 0.0 && furrow_depth > 0.008 && radius > 0.10) {
            // Where the bark's own relief stands on the mesh, the sine
            // furrow gives way to it.
            f_scale *= 1.0 - smoothstep(0.10, 0.20, radius)
                * smoothstep(0.008, 0.024, furrow_depth)
                * relief_gate;
        }
        let fwd = select(
            vec2<f32>(smoothstep(FURROW_R_LO, FURROW_R_HI, radius), 0.0),
            forest_furrow_weight_and_deriv(radius),
            cambial_fluting > 0.0 || spiral_grain != 0.0,
        );
        let depth = furrow_depth * f_scale * fwd.x * px_scale;
        let dd_ds = furrow_depth * f_scale * fwd.y * slope * px_scale;
        if (depth > 0.0 || dd_ds != 0.0) {
            let d_psi_ds = TAU * MAX_SPIRAL_TURNS * spiral_grain * inv_h;
            let psi = d_psi_ds * along;
            let a = FURROW_LOBES * (angle + psi);
            let c_a = cos(a);
            let d_th = -depth * FURROW_LOBES * sin(a);
            profile += depth * c_a;
            d_theta += d_th;
            d_s += dd_ds * c_a + d_th * d_psi_ds;
        }
    }
    return vec3<f32>(profile, d_theta, d_s);
}

fn index_of(group: vec3<u32>, local: u32) -> u32 {
    return (group.x + group.y * cfg.row_groups) * 256u + local;
}

fn rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

fn snorm23(w: u32) -> f32 {
    return f32(bitcast<i32>(w << 9u) >> 9u) / 4194303.0;
}

fn sign_nonzero(x: f32) -> f32 {
    return select(-1.0, 1.0, x >= 0.0);
}

fn unoctahedral(a: u32, b: u32) -> vec3<f32> {
    var x = snorm23(a);
    var y = snorm23(b);
    let z = 1.0 - abs(x) - abs(y);
    if (z < 0.0) {
        let ox = x;
        x = (1.0 - abs(y)) * sign_nonzero(ox);
        y = (1.0 - abs(ox)) * sign_nonzero(y);
    }
    return normalize(vec3<f32>(x, y, z));
}

fn load_point(i: u32) -> Point {
    let b = i * POINT_WORDS;
    let w3 = points[b + 3u];
    let w5 = points[b + 5u];
    let w6 = points[b + 6u];
    let w7 = points[b + 7u];
    let sky5 = (w7 >> 28u) | ((w3 >> 31u) << 4u);
    var p: Point;
    p.centre = vec3<f32>(
        bitcast<f32>(points[b]),
        bitcast<f32>(points[b + 1u]),
        bitcast<f32>(points[b + 2u]),
    );
    p.radius = bitcast<f32>(w3 & 0x7FFFFFFFu);
    p.along = bitcast<f32>(points[b + 4u]);
    p.normal = unoctahedral(w5 & 0x7FFFFFu, (w5 >> 23u) | ((w6 & 0x3FFFu) << 9u));
    p.binormal = unoctahedral((w6 >> 14u) | ((w7 & 0x1Fu) << 18u), (w7 >> 5u) & 0x7FFFFFu);
    p.sky_vis = f32(sky5) * (1.0 / 31.0);
    return p;
}

fn find_job(tid: u32) -> u32 {
    var lo = 0u;
    var hi = cfg.job_count;
    loop {
        if (lo + 1u >= hi) {
            break;
        }
        let mid = (lo + hi) >> 1u;
        if (jobs[mid].out_offset <= tid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    return lo;
}

// Segment `i` of the job's tree, its point found in the page.
fn job_segment(job: CurveJob, i: u32) -> CurveSegment {
    var seg = segments[job.first_seg + i];
    seg.p0 += job.first_point;
    return seg;
}

// How a felled tree's cut meets one segment (`forest-physical-felling`).
const FELL_STUMP: u32 = 1u;  // rooted wood below the cut
const FELL_UPPER: u32 = 2u;  // turns with the fallen tree
const FELL_GONE: u32 = 4u;   // cleared with the fallen log
const FELL_CAP_P0: u32 = 8u; // its first end is the cut's face
const FELL_CAP_P1: u32 = 16u; // its last end is the cut's face
// A stump's wood ends this far under the cut, so no vertex of it reads as
// above it.
const FELL_STUMP_GAP: f32 = 1e-4;

struct FellSegment {
    kind: u32,
    p0: Point,
    p1: Point,
    // The span of the trunk that crosses the cut, low end to high: the
    // stump under it and the wood over it are sawn along the same line.
    across: vec3<f32>,
};

// The point at height `cut` on the span from `low` up to `high`, in
// `high`'s frame.
fn point_at_cut(low: Point, high: Point, cut: f32) -> Point {
    let t = clamp((cut - low.centre.y) / (high.centre.y - low.centre.y), 0.0, 1.0);
    var p = high;
    p.centre = mix(low.centre, high.centre, t);
    p.radius = mix(low.radius, high.radius, t);
    p.along = mix(low.along, high.along, t);
    p.sky_vis = mix(low.sky_vis, high.sky_vis, t);
    return p;
}

// A standing tree's segment is its own. Of a felled tree, the trunk and
// roots under the cut stay as the stump and end on the cut's face; all
// other wood turns with the tree, the trunk's first span above the cut
// starting on that face.
fn fell_segment(seg: CurveSegment, fell: vec4<f32>) -> FellSegment {
    var out: FellSegment;
    out.kind = 0u;
    out.p0 = load_point(seg.p0);
    out.p1 = load_point(seg.p0 + 1u);
    out.across = out.p1.centre - out.p0.centre;
    if (!fell_cut(fell)) {
        return out;
    }
    let cut = fell.w;
    let rooted = (seg.flags & (FLAG_ROOT | FLAG_TRUNK | FLAG_SURFACE_ROOT)) != 0u;
    if (rooted && min(out.p0.centre.y, out.p1.centre.y) < cut) {
        out.kind = FELL_STUMP;
        if (out.p1.centre.y >= cut) {
            out.p1 = point_at_cut(out.p0, out.p1, cut);
            out.kind |= FELL_CAP_P1;
        } else if (out.p0.centre.y >= cut) {
            out.across = -out.across;
            out.p0 = point_at_cut(out.p1, out.p0, cut);
            out.kind |= FELL_CAP_P0;
        }
        return out;
    }
    if (fell_cleared(fell)) {
        out.kind = FELL_GONE;
        return out;
    }
    out.kind = FELL_UPPER;
    if ((seg.flags & FLAG_TRUNK) != 0u && seg.p0 > 0u) {
        // The point before is the same trunk's when the run between them
        // is as long as they are apart.
        let below = load_point(seg.p0 - 1u);
        let run = out.p0.along - below.along;
        let apart = distance(below.centre, out.p0.centre);
        if (below.centre.y < cut && run > 0.0 && abs(apart - run) < 0.1 * run + 1e-3) {
            out.across = out.p0.centre - below.centre;
            out.p0 = point_at_cut(below, out.p0, cut);
            out.kind |= FELL_CAP_P0;
        }
    }
    return out;
}

// A segment's two ends in the world, a fallen tree's turned on its hinge.
fn segment_world(fs: FellSegment, tree: ForestTreeGpu) -> array<vec3<f32>, 2> {
    var c0 = fs.p0.centre;
    var c1 = fs.p1.centre;
    if ((fs.kind & FELL_UPPER) != 0u) {
        c0 = fell_point(c0, tree.fell);
        c1 = fell_point(c1, tree.fell);
    }
    let sin_y = tree.sin_cos_mat_h.x;
    let cos_y = tree.sin_cos_mat_h.y;
    return array<vec3<f32>, 2>(
        rotate_y(c0, sin_y, cos_y) + tree.pos_yaw.xyz,
        rotate_y(c1, sin_y, cos_y) + tree.pos_yaw.xyz,
    );
}

// Lists a segment's slices for `emit_slices`, unless the list is full. A
// dispatch counts at most 65,535 workgroups.
fn slice_segment(tid: u32, rings: u32) -> bool {
    let slices = (rings + SLICE_RINGS - 1u) / SLICE_RINGS;
    let room = min(arrayLength(&work) - cfg.segment_count, 65535u);
    var first = atomicLoad(&dense[0]);
    loop {
        if (first + slices > room) { return false; }
        let taken = atomicCompareExchangeWeak(&dense[0], first, first + slices);
        if (taken.exchanged) { break; }
        first = taken.old_value;
    }
    for (var i = 0u; i < slices; i++) {
        work[cfg.segment_count + first + i].counts_job = vec2u(tid, i);
    }
    return true;
}

@compute @workgroup_size(256)
fn count_segments(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let tid = index_of(group, local);
    if (tid >= cfg.segment_count || cfg.job_count == 0u) {
        return;
    }
    let job_id = find_job(tid);
    let job = jobs[job_id];
    let tree = trees[min(job.tree_id, cfg.max_trees - 1u)];
    if (is_twig_job(job)) {
        work[tid].counts_job = vec2u(count_twig(job, tid - job.out_offset, tree), job_id);
        return;
    }
    let seg = job_segment(job, tid - job.out_offset);
    let fs = fell_segment(seg, tree.fell);
    let p0 = fs.p0;
    let p1 = fs.p1;
    let span = p1.centre - p0.centre;
    if (dot(span, span) < 1e-10 || fs.kind == FELL_GONE) {
        work[tid].counts_job = vec2<u32>(0u, job_id);
        return;
    }

    let is_fine = (seg.flags & FLAG_FINE_TWIG) != 0u;
    let detail_scale = select(1.0, clamp(tree.wind_meta.w, 0.0, 1.0), is_fine);
    if (is_fine && detail_scale <= 1e-4) {
        work[tid].counts_job = vec2<u32>(0u, job_id);
        return;
    }

    let ends = segment_world(fs, tree);
    let wp0 = ends[0];
    let wp1 = ends[1];
    let world_mid = 0.5 * (wp0 + wp1);
    let half_len = 0.5 * length(span);
    var br0 = 0.0;
    var br1 = 0.0;
    if ((seg.flags & FLAG_TRUNK_COLLARS) != 0u) {
        let first_p0 = job_segment(job, 0u).p0;
        if (first_p0 > 0u) {
            let hdr = (first_p0 - 1u) * POINT_WORDS;
            let max_rise = bitcast<f32>(points[hdr + 1u]);
            let max_amp = bitcast<f32>(points[hdr + 2u]);
            if (max_rise > 0.0 && max_amp > 0.0) {
                let om0 = 1.0 - clamp(p0.centre.y / max_rise, 0.0, 1.0);
                let om1 = 1.0 - clamp(p1.centre.y / max_rise, 0.0, 1.0);
                br0 = max_amp * om0 * om0;
                br1 = max_amp * om1 * om1;
            }
        }
    }
    let max_r = max(p0.radius * detail_scale + br0, p1.radius * detail_scale + br1);

    if (cfg.slack >= 0.0) {
        // Pad bounding sphere by 2.5 m so trunk/branch wind sway never clips at screen edges.
        let sphere_r = half_len + max_r + 2.5 + view_slack(world_mid);
        for (var k = 0u; k < 6u; k++) {
            let pl = cfg.planes[k];
            if (dot(pl.xyz, world_mid) + pl.w < -sphere_r) {
                work[tid].counts_job = vec2<u32>(0u, job_id);
                return;
            }
        }
    }

    let w_span = wp1 - wp0;
    let w_len_sq = dot(w_span, w_span);
    let t = select(
        0.5,
        clamp(dot(cfg.eye.xyz - wp0, w_span) / max(w_len_sq, 1e-10), 0.0, 1.0),
        w_len_sq > 1e-10,
    );
    let closest = wp0 + w_span * t;
    let dist = length(closest - cfg.eye.xyz);
    let r_px = (max_r * cfg.forward.w) / max(dist, cfg.eye.w);
    let is_root = (seg.flags & FLAG_ROOT) != 0u;

    var verts = 0u;
    var indices = 0u;
    var job_word = job_id;
    if (!is_root && r_px < RIBBON_CULL_PX &&
        ribbon_weight(max_r, max(ribbon_pixels(wp0), ribbon_pixels(wp1)), is_fine) == 0.0) {
        verts = 0u;
        indices = 0u;
    } else if (r_px < TUBE_START_PX) {
        verts = RIBBON_VERTS;
        indices = RIBBON_INDICES;
    } else {
        let px0 = endpoint_r_px(wp0, p0.radius * detail_scale + br0);
        let px1 = endpoint_r_px(wp1, p1.radius * detail_scale + br1);
        var s0 = tube_sides(px0);
        var s1 = tube_sides(px1);
        if ((seg.flags & FLAG_FIBRE) != 0u) {
            s0 = FIBRE_SIDES;
            s1 = FIBRE_SIDES;
        }
        var extra_rings = 0u;
        var mid_sides = 0u;
        if ((seg.flags & FLAG_TRUNK) != 0u && tree.fell.w <= 0.0 && (seg.flags & 136u) != 128u) {
            for (var i = 0u; i < 16u; i++) {
                let band = cfg.bands[i];
                if (band.w == 0.0) { break; }
                if (u32(band.x) != job.tree_id) { continue; }
                s0 = portrait_sides(p0,px0,band);
                s1 = portrait_sides(p1,px1,band);
                if (min(p0.centre.y,p1.centre.y) < band.z+max_r &&
                    max(p0.centre.y,p1.centre.y) > band.y-max_r && r_px > 12.0) {
                    // 55 interior rings plus both ends fit the 16-bit index count.
                    let density = min(112.0/max(band.z-band.y,0.01),cfg.forward.w/max(dist,0.01));
                    extra_rings = u32(min(55.0, floor(length(span)*density)));
                }
                mid_sides = PORTRAIT_SIDES;
                job_word |= JOB_PORTRAIT_BIT;
                break;
            }
        }
        let faced = (fs.kind & (FELL_CAP_P0 | FELL_CAP_P1)) != 0u;
        if ((seg.flags & FLAG_RELIEF_RUN) != 0u && (seg.flags & 136u) != 128u) {
            // A cut's own ring stays round: the relief fades out before it.
            let cut_p0 = (fs.kind & FELL_CAP_P0) != 0u;
            if (!cut_p0) { s0 = relief_sides(wp0, p0.centre.y, p0.radius * detail_scale + br0, s0, tree); }
            if (!faced || cut_p0) { s1 = relief_sides(wp1, p1.centre.y, p1.radius * detail_scale + br1, s1, tree); }
            let spacing = relief_spacing(closest, mix(p0.centre.y, p1.centre.y, t), max_r, length(span) + 1.5 * max_r, tree);
            if (!faced && spacing > 0.0) {
                extra_rings = max(extra_rings, relief_steps(length(span), 1.5 * spacing, 1.0, 256u) - 1u);
            }
        }
        mid_sides = max(mid_sides, max(s0, s1));
        extra_rings = min(extra_rings, (SEGMENT_TRIANGLES - s0 - s1) / (2u * mid_sides));
        job_word |= select(pack_sides(s0), THIN_EIGHT << 24u, s0 == 8u && r_px < 2.0);
        verts = s0 + s1 + extra_rings*mid_sides;
        if (!faced && verts >= DENSE_VERTICES && slice_segment(tid, extra_rings + 2u)) {
            job_word |= JOB_SLICED_BIT;
        }
        indices = 3u * (s0 + s1) + 6u*extra_rings*mid_sides;
        // A cut's face is its end ring again, closed by a fan.
        if (faced) {
            let face = select(s1, s0, (fs.kind & FELL_CAP_P0) != 0u);
            verts += face;
            indices += 3u * (face - 2u);
        } else if ((seg.flags & 136u) == 128u) {
            let plan=shoot_plan(job,tid-job.out_offset,seg,p0,p1,
                endpoint_r_px(wp0,p0.radius*detail_scale),endpoint_r_px(wp1,p1.radius*detail_scale),detail_scale);
            let extra=max(s0,s1)*plan.extra+s1*(plan.bands-1u);
            verts+=extra+plan.cap;
            indices+=6u*extra+3u*s1*plan.cap;
        }
    }
    // Vertices and triangles, sixteen bits each.
    let packed = (verts & 0xFFFFu) | (((indices / 3u) & 0xFFFFu) << 16u);
    work[tid].counts_job = vec2<u32>(packed, job_word);
}

// Only plain tubes with two eight-sided rings can trade 16 vertices
// and 48 indices for the existing rounded strip's 6 and 12. Count
// the thin ones separately so that they give up their sides first.
fn strip_candidates(rec: vec2u) -> vec2u {
    if (rec.x != (16u | (16u << 16u)) || unpack_sides(rec.y) != 8u) { return vec2u(0); }
    return select(vec2u(0, 1), vec2u(1, 0), (rec.y >> 24u) == THIN_EIGHT);
}

var<workgroup> scan: array<vec4u, 256>;
var<workgroup> strips: array<vec2u, 256>;

fn strip_counts(vertices: u32) -> vec2u {
    return select(vec2u(0), vec2u(vec2<bool>(vertices == RIBBON_VERTS, vertices == TWIG_VERTS)), cfg.strips.x != 0u);
}

// Keep capacity and feedback in units of whole eleven-word vertices.
// Round up once per stream, never once per span.
fn strip_room(counts: vec2u) -> vec2u {
    return (counts * vec2u(36, 32) + 10u) / 11u;
}

fn scan_shared(local: u32) {
    for (var offset = 1u; offset < 256u; offset *= 2u) {
        workgroupBarrier();
        var add = vec4u(0u);
        var ends = vec2u(0);
        if (local >= offset) {
            add = scan[local - offset];
            ends = strips[local - offset];
        }
        workgroupBarrier();
        scan[local] += add;
        strips[local] += ends;
    }
    workgroupBarrier();
}

@compute @workgroup_size(256)
fn scan_local(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let tid = index_of(group, local);
    var v = vec4u(0u);
    var pair = vec2u(0);
    if (tid < cfg.segment_count) {
        let rec = work[tid].counts_job;
        v = vec4u(rec.x & 0xFFFFu, rec.x >> 16u, strip_candidates(rec));
    }
    pair = strip_counts(v.x);
    if (any(pair != vec2u(0))) { v = vec4u(0); }
    strips[local] = pair;
    scan[local] = v;
    scan_shared(local);
    if (tid < cfg.segment_count) {
        let prefix = scan[local] - v;
        // At most 255 preceding segments, each at most 65535
        // vertices or triangles. The top bytes hold the two ranks.
        work[tid].offsets = select(prefix.xy | (prefix.zw << vec2u(24u)),
            strips[local] - pair, any(pair != vec2u(0)));
    }
    let block = group.x + group.y * cfg.row_groups;
    if (local == 255u && block < cfg.block_count) {
        scan_blocks[block] = Block(scan[255] * vec4u(1, 3, 1, 1), strips[255]);
    }
}

@compute @workgroup_size(256)
fn scan_blocks_pass(@builtin(local_invocation_index) local: u32) {
    var carry = vec4u(0u);
    var pairs = vec2u(0);
    for (var base = 0u; base < cfg.block_count; base += 256u) {
        let i = base + local;
        var v = vec4u(0u);
        var pair = vec2u(0);
        if (i < cfg.block_count) {
            v = scan_blocks[i].mesh;
            pair = scan_blocks[i].ends;
        }
        strips[local] = pair;
        scan[local] = v;
        scan_shared(local);
        if (i < cfg.block_count) {
            scan_blocks[i] = Block(scan[local] - v + carry, strips[local] - pair + pairs);
        }
        // The few dense segments of a view hold at most 196,605 indices
        // each, so a 256x256 tile fits u32. Saturate beyond the maximum bindable
        // buffer so a refused frame cannot wrap back into a live range.
        carry = min(carry + scan[255], vec4u(0x3fffffffu));
        pairs += strips[255];
        workgroupBarrier();
    }
    if (local == 0u) {
        // One invocation per page, in ordered dispatches.
        let v_base = atomicLoad(&shared_cursor[0]);
        let i_base = atomicLoad(&shared_cursor[1]);
        let v_avail = select(0u, cfg.max_vertices - v_base, v_base < cfg.max_vertices);
        let i_avail = select(0u, cfg.max_indices - i_base, i_base < cfg.max_indices);
        let room = strip_room(pairs);
        let demand = carry.xy + vec2u(room.x + room.y, 0);
        let need = demand - min(demand, vec2u(v_avail, i_avail));
        // Replacing a tube frees at least twelve whole vertices when
        // its two ends take 36 words. The near mesh still frees ten.
        let compact = cfg.strips.x != 0u;
        let saved = select(vec2u(10, 36), vec2u(12, 48), compact);
        let n = (need + saved - 1u) / saved;
        let reduce = min(carry.z + carry.w, max(n.x, n.y));
        let ends = pairs + vec2u(select(0u, reduce, compact), 0);
        let sizes = strip_room(ends);
        let mesh = carry.xy - reduce * select(vec2u(10, 36), vec2u(16, 48), compact);
        let used = mesh + vec2u(sizes.x + sizes.y, 0);
        // Two fixed index patterns. Base vertex carries the stream's
        // starting vertex and leaves three low bits for its corner.
        // No indirect first-instance feature is required.
        let first = min(ends.x, min(v_avail, cfg.max_vertices) * 11u / 36u);
        let remaining = v_avail - min(v_avail, sizes.x);
        let second = min(ends.y, remaining * 11u / 32u);
        atomicStore(&draw_args[8], 12u);
        atomicStore(&draw_args[9], first);
        atomicStore(&draw_args[10], 0u);
        atomicStore(&draw_args[11], 0x10000000u + 8u * v_base);
        atomicStore(&draw_args[12], 0u);
        atomicStore(&draw_args[13], 6u);
        atomicStore(&draw_args[14], second);
        atomicStore(&draw_args[15], 12u);
        atomicStore(&draw_args[16], 0x40000000u + 8u * (v_base + sizes.x));
        atomicStore(&draw_args[17], 0u);
        atomicStore(&draw_args[18], v_base + sizes.x);
        atomicStore(&draw_args[19], v_base + sizes.x + sizes.y);
        atomicStore(&shared_cursor[0], min(0x3fffffffu, v_base + used.x));
        atomicStore(&shared_cursor[1], min(0x3fffffffu, i_base + used.y));
        // Block zero has no predecessors. Reuse its rank fields to
        // tell every block how many thin and then wider tubes to flatten.
        let thin = min(carry.z, reduce);
        scan_blocks[0].mesh.z = thin;
        scan_blocks[0].mesh.w = reduce - thin;
        scan_blocks[0].ends = pairs;
        let capped_idx = select(0u, min(used.y, i_avail), v_avail > sizes.x + sizes.y);
        atomicStore(&draw_args[0], capped_idx);
        atomicStore(&draw_args[1], select(0u, 1u, capped_idx > 0u));
        atomicStore(&draw_args[2], i_base);
        atomicStore(&draw_args[3], 0u);
        atomicStore(&draw_args[4], 0u);
        atomicStore(&draw_args[5], demand.x);
        atomicStore(&draw_args[6], carry.y);
        atomicStore(&draw_args[7], v_base);
    }
}

@compute @workgroup_size(256)
fn scan_add(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let tid = index_of(group, local);
    if (tid >= cfg.segment_count) {
        return;
    }
    let index = group.x + group.y * cfg.row_groups;
    let block = scan_blocks[index].mesh;
    let kind = strip_counts(work[tid].counts_job.x & 0xffffu);
    if (any(kind != vec2u(0))) {
        let prefix = select(scan_blocks[index].ends, vec2u(0), index == 0u);
        let rank = prefix + work[tid].offsets;
        work[tid].offsets = vec2u(select(rank.x, rank.y, kind.y != 0u), 0);
        return;
    }
    let local_off = work[tid].offsets;
    let before = select(block.zw, vec2u(0), index == 0u) + (local_off >> vec2u(24u));
    let reduce = scan_blocks[0].mesh.zw;
    let full = block.xy + (local_off & vec2u(0xFFFFFFu)) * vec2u(1, 3);
    let saved = min(before, reduce);
    let compact = cfg.strips.x != 0u;
    work[tid].offsets = full - (saved.x + saved.y) * select(vec2u(10, 36), vec2u(16, 48), compact);
    if (any((before < reduce) & (strip_candidates(work[tid].counts_job) != vec2u(0)))) {
        if (compact) {
            // Append the reduced tubes after the original rounded strips.
            work[tid].offsets = vec2u(scan_blocks[0].ends.x + saved.x + saved.y, 0);
        }
        work[tid].counts_job.x = RIBBON_VERTS | ((RIBBON_INDICES / 3u) << 16u);
    }
}

// The felling state of the segment being emitted: the heights its wood is
// held between (a stump's under the cut, the butt of the fallen tree over
// it), the bit that turns a fallen tree's wood, and the way a cut's face
// looks (`0` off a face).
var<private> fell_floor: f32 = -1e30;
var<private> fell_ceiling: f32 = 1e30;
var<private> ring_maturity: f32;
var<private> ring_valley: f32 = 0.0;
var<private> fell_hinged: u32 = 0u;
var<private> fell_face: f32 = 0.0;
// The ring being emitted, where it is a cut's: each vertex slides along the
// trunk by `fell_slide` a metre of height to the height `fell_plane`, so a
// saw's level cut ends a leaning trunk too. Zero off a cut.
var<private> fell_slide: vec3<f32> = vec3<f32>(0.0);
var<private> fell_plane: f32 = 0.0;
var<private> cut_height: f32 = 0.0;

// What carries a point of a trunk running along the span `across` one metre
// up: along the trunk, or straight up where it runs too level to follow
// to a height.
fn fell_slide_along(across: vec3<f32>) -> vec3<f32> {
    let steep = abs(across.y) > 0.2 * length(across);
    return select(vec3<f32>(0.0, 1.0, 0.0), across / across.y, steep);
}

fn write_vertex(
    at: u32,
    pos: vec3<f32>,
    nrm: vec3<f32>,
    along: f32,
    angle: f32,
    radius: f32,
    clear: bool,
    tree_id: u32,
    local_limb: u32,
    sky_vis: f32,
) {
    let b = at * VERTEX_FLOATS;
    let on = pos + fell_slide * (fell_plane - pos.y);
    let y = clamp(select(on.y, 0.0, clear && on.y < 0.0), fell_floor, fell_ceiling);
    let face = fell_face != 0.0;
    // A felled tree's bark meets its cut's face flush: there the mesh leaves
    // its relief to the ray.
    let held = select(0.0, 1.0 - smoothstep(0.005, 0.08, abs(y - cut_height)), cut_height > 0.0);
    let n = select(nrm, vec3<f32>(0.0, fell_face, 0.0), face);
    out_vertices[b + 0u] = on.x;
    out_vertices[b + 1u] = y;
    out_vertices[b + 2u] = on.z;
    out_vertices[b + 3u] = n.x;
    let yz = pack_section(n.yz, held, ring_valley);
    out_vertices[b + 4u] = yz.x;
    out_vertices[b + 5u] = yz.y;
    out_vertices[b + 6u] = along;
    out_vertices[b + 7u] = angle;
    // A cut's face carries its radius negated (`forest_wood.wgsl`).
    out_vertices[b + 8u] = select(select(radius, dead_wood(radius), dead), -radius, face);
    out_vertices[b + 9u] = bitcast<f32>(tree_id);
    let sky_u8 = u32(round(clamp(sky_vis, 0.0, 1.0) * 255.0)) & 0xFFu;
    out_vertices[b + 10u] = bitcast<f32>((local_limb & 0xFFFFu) | (sky_u8 << 16u) | fell_hinged
        | (u32(round(127.0*ring_maturity)) << 24u));
}

struct Facing {
    side: vec3f,  // across the view and the wood
    crest: vec3f, // at the eye
}

// How a strip along `tg` through `p` faces the eye.
fn ribbon_facing(p: Point, tg: vec3f, local_eye: vec3f) -> Facing {
    var view = p.centre - local_eye;
    let vlen = length(view);
    if (vlen > 1e-6) {
        view = view / vlen;
    } else {
        view = vec3<f32>(0.0, 0.0, 1.0);
    }
    var out = Facing(p.binormal, p.normal);
    let across = cross(tg, view);
    if (dot(across, across) > 1e-10) {
        out.side = normalize(across);
    }
    let raw_facing = -view - tg * dot(-view, tg);
    if (dot(raw_facing, raw_facing) > 1e-10) {
        out.crest = normalize(raw_facing);
    }
    return out;
}

fn store_axis(b: u32, v: vec3f) {
    out_vertices[b] = v.x;
    out_vertices[b + 1u] = v.y;
    out_vertices[b + 2u] = v.z;
}

fn strip_meta(limb: u32, sky: f32) -> u32 {
    return (limb & 65535u) | (u32(round(saturate(sky) * 255.0)) << 16u) | fell_hinged;
}

fn strip_codes(a: u32, b: u32, c: u32) -> f32 {
    let excess = u32(round(127.0 * saturate(abs(ring_valley))));
    return bitcast<f32>(a | (b << 8u) | (c << 16u) | (excess << 24u));
}

fn emit_ribbon_end(
    p: Point,
    detail_scale: f32,
    taper: f32,
    full: f32,
    fine: bool,
    pixels: f32,
    tg: vec3<f32>,
    local_eye: vec3<f32>,
    local_forward: vec3<f32>,
    v_at: u32,
    clear: bool,
    tree_id: u32,
    local_limb: u32,
) {
    let faced = ribbon_facing(p, tg, local_eye);
    // Restore true width up close, retaining the original distant taper.
    // Extra sample coverage only moves positions, never the bark input.
    let radius = p.radius * detail_scale;
    let weight = ribbon_weight(radius, pixels, fine);
    let material_r = radius * max(taper, weight);
    let strip = ribbon_profile(radius, pixels, faced.side, local_forward, taper, weight);
    let drawn_r = strip.x;
    let side = faced.side;
    let facing = faced.crest;
    // 3-vertex cylindrical strip matching the front hemisphere of an 8-sided
    // tube: left silhouette (-side), front crest (+facing * 0.85 * r), right (+side).
    let n_left = normalize(facing * 0.25 - side);
    let n_mid = facing;
    let n_right = normalize(facing * 0.25 + side);
    let a_left = atan2(dot(n_left, p.binormal), dot(n_left, p.normal));
    let a_mid = atan2(dot(n_mid, p.binormal), dot(n_mid, p.normal));
    let a_right = atan2(dot(n_right, p.binormal), dot(n_right, p.normal));
    // While the two strips share a twig they must share its opacity
    // too. Its part of a split is narrower, but no more translucent.
    var centre = p.centre;
    var fraction = 1.0;
    ring_valley = strip.y;
    if (detail_scale < 1.0) {
        // The gathered twig draws the remaining width beside it (twig_aside).
        let whole = ribbon_profile(p.radius, pixels, side, local_forward, full,
            ribbon_weight(p.radius, pixels, true));
        ring_valley = whole.y;
        fraction = saturate(drawn_r / max(whole.x, 1e-12));
        centre -= side * max(whole.x - drawn_r, 0.0);
    }
    if (cfg.strips.x != 0u) {
        let b = v_at + 18u * emit_lane;
        store_axis(b, centre);
        store_axis(b + 3u, side);
        store_axis(b + 6u, facing);
        out_vertices[b + 9u] = drawn_r;
        out_vertices[b + 10u] = select(material_r, dead_wood(material_r), dead);
        out_vertices[b + 11u] = p.along;
        out_vertices[b + 12u] = bitcast<f32>(tree_id);
        let flags = u32(clear) | (u32(fell_floor > -1e30) << 1u) | (u32(fell_ceiling < 1e30) << 2u);
        out_vertices[b + 13u] = bitcast<f32>(strip_meta(local_limb, p.sky_vis) | (flags << 24u));
        store_axis(b + 14u, vec3f(a_left, a_mid, a_right));
        out_vertices[b + 17u] = strip_codes(strip_code(-1.0), strip_code(fraction - 1.0),
            strip_code(2.0 * fraction - 1.0));
        return;
    }
    strip_lane = strip_code(-1.0);
    write_vertex(v_at + 0u, centre - side * drawn_r, n_left, p.along, a_left, material_r, clear, tree_id, local_limb, p.sky_vis);
    strip_lane = strip_code(fraction - 1.0);
    write_vertex(v_at + 1u, centre + facing * (drawn_r * 0.85), n_mid, p.along, a_mid, material_r, clear, tree_id, local_limb, p.sky_vis);
    strip_lane = strip_code(2.0 * fraction - 1.0);
    write_vertex(v_at + 2u, centre + side * drawn_r, n_right, p.along, a_right, material_r, clear, tree_id, local_limb, p.sky_vis);
}

fn emit_zipper(at: u32, a: u32, na: u32, b: u32, nb: u32) {
    // Equal polygons pair their edges directly, in the same tie order.
    if (na==nb) {
        for(var k=emit_lane;k<na;k+=emit_lanes){
            let dst=at+6u*k;
            let next=select(k+1u,0u,k+1u==na);
            out_indices[dst]=a+k;
            out_indices[dst+1u]=a+next;
            out_indices[dst+2u]=b+k;
            out_indices[dst+3u]=a+next;
            out_indices[dst+4u]=b+next;
            out_indices[dst+5u]=b+k;
        }
        return;
    }
    for (var i=emit_lane;i<na;i+=emit_lanes) {
        let j=((i+1u)*nb-1u)/na;
        let dst=at+3u*(i+j);
        out_indices[dst]=a+i;
        out_indices[dst+1u]=a+(i+1u)%na;
        out_indices[dst+2u]=b+j;
    }
    for (var j=emit_lane;j<nb;j+=emit_lanes) {
        let i=(j+1u)*na/nb;
        let dst=at+3u*(i+j);
        out_indices[dst]=a+i%na;
        out_indices[dst+1u]=b+(j+1u)%nb;
        out_indices[dst+2u]=b+j;
    }
}

fn eval_forest_buttress(
    collar_base_pt: u32,
    collar_count: u32,
    y: f32,
    radial: vec3<f32>,
    around: vec3<f32>,
) -> vec3<f32> {
    if (collar_count == 0u) { return vec3<f32>(0.0); }
    let h_len = length(radial.xz);
    if (h_len <= 1e-6) { return vec3<f32>(0.0); }
    let inv_h = 1.0 / h_len;
    let hx = radial.x * inv_h;
    let hz = radial.z * inv_h;
    let ha = hx * around.x + hz * around.z;
    var acc = vec3<f32>(0.0);
    for (var k = 0u; k < collar_count; k++) {
        let b = (collar_base_pt + k) * POINT_WORDS;
        let c = vec4<f32>(
            bitcast<f32>(points[b + 0u]),
            bitcast<f32>(points[b + 1u]),
            bitcast<f32>(points[b + 2u]),
            bitcast<f32>(points[b + 3u]),
        );
        let rise = bitcast<f32>(points[b + 4u]);
        acc = buttress_accum(acc, c, rise, y, hx, hz, ha, inv_h, around.xz);
    }
    return buttress_finish(acc);
}

fn fillet_word(i: u32) -> f32 { return bitcast<f32>(points[i]); }

fn emit_ring_vertices(
    p: Point,
    base_r: f32,
    frame: mat3x3<f32>,
    slope: f32,
    sides: u32,
    px_scale: f32,
    cambial_fluting: f32,
    spiral_grain: f32,
    furrow_depth: f32,
    inv_h: f32,
    v_start: u32,
    clear: bool,
    is_surface_root: bool,
    aerial: bool,
    collar_base_pt: u32,
    collar_count: u32,
    buttress_max_amp: f32,
    sites: vec2<u32>,
    fillet: u32,
    tree_id: u32,
    local_limb: u32,
    relief_gate: f32,
) {
    // Crop the summation range once per ring. Keep the original
    // order and include vascular strands regardless of axial support.
    var first = sites.y;
    var end = 0u;
    var stored = 0.0;
    for (var i = 0u; i < sites.y; i++) {
        let b = (sites.x+i)*POINT_WORDS;
        if (bitcast<f32>(points[b+6u]) > 0.0) {
            let centre = bitcast<f32>(points[b+3u]);
            let span = bitcast<f32>(points[b+4u]);
            if (abs(p.along-centre) >= span) { continue; }
            stored = max(stored, lip_maturity(centre,span,bitcast<f32>(points[b+7u]),p.along));
        }
        first = min(first,i);
        end = i+1u;
    }
    let r_match = tube_radius_match(sides);
    let r = base_r * r_match;
    var load_factor = 0.20 * smoothstep(0.014, 0.075, base_r)
        + 0.36 * smoothstep(0.0, 0.04, furrow_depth) * smoothstep(0.01, 0.04, base_r);
    if (aerial) { load_factor = 0.0; } else if (is_surface_root && base_r > 0.0) {
        let a = clamp((base_r - p.centre.y) / 0.6, base_r / 32.0, base_r);
        let ratio = base_r / a;
        load_factor = max(ratio * ratio - 1.0, 0.0);
    }
    let grain_shift = select(
        0.0,
        TAU * MAX_SPIRAL_TURNS * spiral_grain * (p.along * inv_h),
        !is_surface_root && spiral_grain != 0.0 && inv_h > 0.0,
    );
    for (var k = emit_lane; k < sides; k+=emit_lanes) {
        let angle = TAU * f32(k) / f32(sides);
        let ca = cos(angle);
        let sa = sin(angle);
        let rad = frame[0] * ca + frame[1] * sa;
        let around = frame[1] * ca - frame[0] * sa;
        let rate = TAU * MAX_SPIRAL_TURNS * spiral_grain * inv_h;
        let wd = forest_cambial_weight_and_deriv(base_r, is_surface_root);
        ring_maturity = stored;
        var q = mat2x3<f32>();
        var relief = vec3(0.0);
        for (var j = first; j < end; j++) {
            let b = (sites.x+j)*POINT_WORDS;
            let axis = bitcast<vec4<f32>>(vec4(points[b], points[b+1u], points[b+2u], points[b+3u]));
            let shape = bitcast<vec4<f32>>(vec4(points[b+4u], points[b+5u], points[b+6u], points[b+7u]));
            if (shape.z < 0.0) {
                if (wd.x > 0.0) { q += strand_term(axis, shape, p.along, angle, rate); }
            } else {
                relief += cambial_site(axis,shape,p.along,rad,around);
            }
        }
        var contact: Contact;
        if (fillet != 0u) {
            contact = contact_at(fillet,p.along,angle);
            ring_maturity = max(ring_maturity,fillet_word(fillet+4u)*contact.share.x);
        }
        let fp = eval_forest_profile(
            cambial_fluting,
            spiral_grain,
            furrow_depth,
            inv_h,
            px_scale,
            base_r,
            p.along,
            slope,
            angle,
            is_surface_root,
            relief_gate,
        ) + strand_profile(q, wd, slope, cambial_fluting * px_scale, contact);
        var prof = fp.x;
        let flute_turn = fp.y;
        let d_flute_ds = fp.z;
        var turn = flute_turn;
        var oval_scale = 1.0;
        // Gravity ellipse and angular derivative, as in section::oval.
        if (load_factor > 0.0) {
            oval_scale = inverseSqrt(1.0 + load_factor * around.y * around.y);
            let derivative = load_factor * around.y * rad.y * oval_scale * oval_scale * oval_scale;
            turn = turn * oval_scale + prof * derivative;
            prof *= oval_scale;
        }
        var buttress = vec3<f32>(0.0);
        ring_valley = 0.0;
        var uv_angle = angle + grain_shift;
        var root_perim = 1.0;
        if (collar_count > 0u) {
            buttress = eval_forest_buttress(collar_base_pt, collar_count, p.centre.y, rad, around);
            let b_r_eff = base_r + buttress.x;
            uv_angle += buttress_azimuth_fan(buttress.x, buttress.y, b_r_eff);
            ring_valley = buttress_valley_concavity(buttress_max_amp, buttress.x);
        } else if (is_surface_root && !aerial && load_factor > 1e-4) {
            let eu = ellipse_arc_uv(angle, load_factor, frame[0].y, frame[1].y);
            uv_angle = eu.x;
            root_perim = eu.y;
        }
        // The point that closes an end stays one under every relief.
        let r_eff = select(r + (buttress.x + relief.x) * r_match, 0.0, base_r == 0.0);
        let nr_eff = max(r_eff, 1e-5);
        let w = r_eff * prof;
        let nw = nr_eff * prof;
        let uv_radius = select(w, base_r * root_perim, is_surface_root && !aerial);
        let d_width_dtheta = ((buttress.y + relief.y) * r_match) * prof + nr_eff * turn;
        let d_r_ds = slope + buttress.z * r_match * frame[2].y + relief.z * r_match;
        let d_prof_ds = d_flute_ds * oval_scale;
        let d_width_ds = d_r_ds * prof + nr_eff * d_prof_ds;
        let nrm = normalize(rad * nw - around * d_width_dtheta - frame[2] * (nw * d_width_ds));
        let pos = p.centre + rad * w;
        var vertex = array(pos, nrm);
        var chart = vec3f(p.along, uv_angle, uv_radius);
        if (fillet != 0u && base_r > 0.0) {
            if (fell_face == 0.0) { chart = contact_charts(chart, contact); }
            vertex = weld(pos, p.centre, nrm, contact);
        }
        write_vertex(v_start + k, vertex[0], vertex[1], chart.x, chart.y, chart.z, clear, tree_id, local_limb, p.sky_vis);
    }
}

fn ortho_frame(p: Point, fallback_tg: vec3<f32>) -> mat3x3<f32> {
    let raw_tg = cross(p.normal, p.binormal);
    var tg = fallback_tg;
    if (dot(raw_tg, raw_tg) > 1e-10) {
        tg = normalize(raw_tg);
    }
    var n = p.normal - tg * dot(p.normal, tg);
    if (dot(n, n) > 1e-10) {
        n = normalize(n);
    } else {
        let up = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(tg.y) > 0.9);
        n = normalize(cross(up, tg));
    }
    let b = normalize(cross(tg, n));
    return mat3x3<f32>(n, b, tg);
}

var<private> emit_lane:u32;
var<private> emit_lanes:u32;
// The rings being emitted: a slice's, or all.
var<private> emit_first: u32;
var<private> emit_last: u32;

fn emits(ring: u32) -> bool {
    return ring >= emit_first && ring <= emit_last;
}

// Two lanes a segment.
@compute @workgroup_size(64)
fn emit_segments(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let tid = (group.x+group.y*cfg.row_groups)*32u+local/2u;
    if (tid >= cfg.segment_count || (work[tid].counts_job.y & JOB_SLICED_BIT) != 0u) { return; }
    emit_lane = local % 2u;
    emit_lanes = 2u;
    emit_first = 0u;
    emit_last = 0xFFFFFFFFu;
    emit_segment(tid);
}

// A workgroup a slice of a dense segment.
@compute @workgroup_size(64)
fn emit_slices(
    @builtin(workgroup_id) group: vec3<u32>,
    @builtin(local_invocation_index) local: u32,
) {
    let slice = work[cfg.segment_count + group.x].counts_job;
    emit_lane = local;
    emit_lanes = 64u;
    emit_first = slice.y * SLICE_RINGS;
    emit_last = emit_first + SLICE_RINGS - 1u;
    emit_segment(slice.x);
}

fn emit_segment(tid: u32) {
    let count_rec = work[tid].counts_job;
    let packed = count_rec.x;
    let v_cnt = packed & 0xFFFFu;
    let i_cnt = 3u * (packed >> 16u);
    if (v_cnt == 0u || i_cnt == 0u) {
        return;
    }
    let off = work[tid].offsets;
    let v_off = off.x;
    let i_off = off.y;
    let i_base = atomicLoad(&draw_args[2]);
    let v_base = atomicLoad(&draw_args[19]);
    let pair = strip_counts(v_cnt);
    let compact = any(pair != vec2u(0));
    if (!compact && (v_base >= cfg.max_vertices
        || i_base >= cfg.max_indices
        || v_off + v_cnt > cfg.max_vertices - v_base
        || i_off + i_cnt > cfg.max_indices - i_base))
    {
        atomicMin(&draw_args[0], i_off);
        return;
    }
    var v_dst = v_base + v_off;
    if (compact) {
        let twig = pair.y != 0u;
        if (v_off >= atomicLoad(&draw_args[select(9u, 14u, twig)])) { return; }
        let start = atomicLoad(&draw_args[select(7u, 18u, twig)]);
        v_dst = start * VERTEX_FLOATS + v_off * select(36u, 32u, twig);
    }
    let i_dst = i_base + i_off;

    let job = jobs[count_rec.y & 0x003FFFFFu];
    let tree = trees[min(job.tree_id, cfg.max_trees - 1u)];
    if (is_twig_job(job)) {
        emit_twig(job, tid - job.out_offset, tree, v_dst, i_dst);
        return;
    }
    let seg = job_segment(job, tid - job.out_offset);
    let fs = fell_segment(seg, tree.fell);
    let p0 = fs.p0;
    let p1 = fs.p1;
    let upper = (fs.kind & FELL_UPPER) != 0u;
    let face_p0 = (fs.kind & FELL_CAP_P0) != 0u;
    let faced = (fs.kind & (FELL_CAP_P0 | FELL_CAP_P1)) != 0u;
    fell_hinged = select(0u, FELL_HINGED, upper);
    fell_ceiling = select(1e30, tree.fell.w - FELL_STUMP_GAP, (fs.kind & FELL_STUMP) != 0u);
    fell_floor = select(-1e30, tree.fell.w, upper && faced);
    fell_plane = select(fell_ceiling, fell_floor, upper);
    cut_height = tree.fell.w;
    let is_root = (seg.flags & FLAG_ROOT) != 0u;
    let is_trunk = (seg.flags & FLAG_TRUNK) != 0u;
    let is_fine = (seg.flags & FLAG_FINE_TWIG) != 0u;
    let is_surface_root = (seg.flags & FLAG_SURFACE_ROOT) != 0u;
    let local_limb = (seg.flags >> 8u) & 0xFFFFu;
    let relief_run = (seg.flags & FLAG_RELIEF_RUN) != 0u;
    dead = (seg.flags & FLAG_DEAD) != 0u;
    let detail_scale = select(1.0, clamp(tree.wind_meta.w, 0.0, 1.0), is_fine);
    let r0 = p0.radius * detail_scale;
    let r1 = p1.radius * detail_scale;
    let is_aerial = (seg.flags & 136u) == 136u;
    let clear = !is_root && !is_trunk && !is_surface_root;
    let tg = normalize(p1.centre - p0.centre);

    let sin_y = tree.sin_cos_mat_h.x;
    let cos_y = tree.sin_cos_mat_h.y;
    let ends = segment_world(fs, tree);
    let wp0 = ends[0];
    let wp1 = ends[1];

    if (v_cnt == RIBBON_VERTS) {
        let w_span = wp1 - wp0;
        let w_len_sq = dot(w_span, w_span);
        let t_near = select(
            0.5,
            clamp(dot(cfg.eye.xyz - wp0, w_span) / max(w_len_sq, 1e-10), 0.0, 1.0),
            w_len_sq > 1e-10,
        );
        let dist = length(wp0 + w_span * t_near - cfg.eye.xyz);
        let r_px = (max(r0, r1) * cfg.forward.w) / max(dist, cfg.eye.w);
        var local_eye = rotate_y(
            cfg.eye.xyz - tree.pos_yaw.xyz,
            -sin_y,
            cos_y,
        );
        var local_forward = rotate_y(cfg.forward.xyz, -sin_y, cos_y);
        if (upper) {
            // A fallen tree's ribbons face the eye as its rest frame sees it.
            local_eye = fell_rest_point(local_eye, tree.fell);
            local_forward = fell_rest_direction(local_forward, tree.fell);
        }
        let taper = select(smoothstep(RIBBON_CULL_PX, RIBBON_FULL_PX, r_px), 1.0, is_root);
        var p=p0;
        if (emit_lane==1u) {p=p1;}
        let pixels=ribbon_pixels(ends[emit_lane]);
        let full = smoothstep(RIBBON_CULL_PX, RIBBON_FULL_PX, r_px / max(detail_scale, 1e-3));
        emit_ribbon_end(p, detail_scale, taper, full, is_fine, pixels,
            tg,local_eye,local_forward,select(v_dst+3u*emit_lane, v_dst, compact),clear,job.tree_id,local_limb);
        if (emit_lane!=0u || compact) {return;}
        out_indices[i_dst + 0u] = v_dst + 0u;
        out_indices[i_dst + 1u] = v_dst + 3u;
        out_indices[i_dst + 2u] = v_dst + 1u;
        out_indices[i_dst + 3u] = v_dst + 3u;
        out_indices[i_dst + 4u] = v_dst + 4u;
        out_indices[i_dst + 5u] = v_dst + 1u;
        out_indices[i_dst + 6u] = v_dst + 1u;
        out_indices[i_dst + 7u] = v_dst + 4u;
        out_indices[i_dst + 8u] = v_dst + 2u;
        out_indices[i_dst + 9u] = v_dst + 4u;
        out_indices[i_dst + 10u] = v_dst + 5u;
        out_indices[i_dst + 11u] = v_dst + 2u;
        return;
    }

    var sites = vec2(0u);
    var fillet = 0u;
    if ((seg.flags & 32u) != 0u) {
        let tail = job_segment(job, job.seg_count - 1u).p0 + 2u;
        let key = tid - job.out_offset;
        var lo = 0u;
        var hi = points[tail*POINT_WORDS + 1u];
        while (lo < hi) {
            let mid = (lo + hi) >> 1u;
            let at = (tail + 1u + mid)*POINT_WORDS;
            if (key < points[at]) { hi = mid; }
            else if (key >= points[at+1u]) { lo = mid + 1u; }
            else {
                sites = vec2(tail + points[at+2u], points[at+3u]);
                if (points[at+5u] != 0u) {
                    fillet = (tail + points[at+4u]) * POINT_WORDS + 1u;
                }
                break;
            }
        }
    }
    var collar_base_pt = 0u;
    var collar_count = 0u;
    var br0 = 0.0;
    var br1 = 0.0;
    if ((seg.flags & FLAG_TRUNK_COLLARS) != 0u) {
        let first_p0 = job_segment(job, 0u).p0;
        if (first_p0 > 0u) {
            let hdr = (first_p0 - 1u) * POINT_WORDS;
            let cnt = min(points[hdr], 16u);
            let max_rise = bitcast<f32>(points[hdr + 1u]);
            let max_amp = bitcast<f32>(points[hdr + 2u]);
            if (cnt > 0u && first_p0 > cnt && max_rise > 0.0) {
                if (min(p0.centre.y, p1.centre.y) < max_rise) {
                    collar_count = cnt;
                    collar_base_pt = first_p0 - 1u - cnt;
                }
                if (max_amp > 0.0) {
                    let om0 = 1.0 - clamp(p0.centre.y / max_rise, 0.0, 1.0);
                    let om1 = 1.0 - clamp(p1.centre.y / max_rise, 0.0, 1.0);
                    br0 = max_amp * om0 * om0;
                    br1 = max_amp * om1 * om1;
                }
            }
        }
    }
    let r_px0 = endpoint_r_px(wp0, r0 + br0);
    let r_px1 = endpoint_r_px(wp1, r1 + br1);
    // The count pass sized the rings: s0 + s1 + n m vertices and
    // s0 + s1 + 2 n m triangles, or a cut's two rings and its face.
    let shoot = !faced && (seg.flags & 136u) == 128u;
    let s0 = unpack_sides(count_rec.y);
    var s1 = 2u * v_cnt - i_cnt / 3u - s0;
    if (faced) { s1 = select((v_cnt - s0) / 2u, v_cnt - 2u * s0, face_p0); }
    if (shoot) { s1 = tube_sides(r_px1); }
    let mid_sides = max(max(s0, s1), select(0u, PORTRAIT_SIDES, (count_rec.y & JOB_PORTRAIT_BIT) != 0u));
    let extra_rings = select((v_cnt - s0 - s1) / mid_sides, 0u, faced || shoot);
    let f0 = ortho_frame(p0, tg);
    let f1 = ortho_frame(p1, tg);
    let slope = clamp((r1 - r0) / max(p1.along - p0.along, 1e-4), -2.0, 2.0);
    // Compute a shared central-difference taper slope independently at each uncut
    // interior ring so adjacent segments emit bit-identical normals even when the
    // opposite end of a segment is capped by a felling cut.
    var slope0 = slope;
    var slope1 = slope;
    let local_seg = tid - job.out_offset;
    let cap_p0 = faced && face_p0;
    let cap_p1 = faced && !face_p0;
    if (!cap_p0 && local_seg > 0u) {
        let prev_seg = job_segment(job, local_seg - 1u);
        if (prev_seg.p0 + 1u == seg.p0 && (prev_seg.flags & 0x3Fu) == (seg.flags & 0x3Fu)) {
            let prev_fs = fell_segment(prev_seg, tree.fell);
            if ((prev_fs.kind & FELL_CAP_P1) == 0u && (prev_fs.kind & FELL_UPPER) == (fs.kind & FELL_UPPER)) {
                let prev_r0 = prev_fs.p0.radius * detail_scale;
                slope0 = clamp((r1 - prev_r0) / max(p1.along - prev_fs.p0.along, 1e-4), -2.0, 2.0);
                if ((seg.flags & 136u) == 128u && (prev_seg.flags & 136u) == 128u && r_px0>2.0) {
                    slope0=node_slope(prev_fs.p0,p0,p1)*detail_scale;
                }
            }
        }
    }
    if (!cap_p1 && local_seg + 1u < job.seg_count) {
        let next_seg = job_segment(job, local_seg + 1u);
        if (next_seg.p0 == seg.p0 + 1u && (next_seg.flags & 0x3Fu) == (seg.flags & 0x3Fu)) {
            let next_fs = fell_segment(next_seg, tree.fell);
            if ((next_fs.kind & FELL_CAP_P0) == 0u && (next_fs.kind & FELL_UPPER) == (fs.kind & FELL_UPPER)) {
                let next_r1 = next_fs.p1.radius * detail_scale;
                slope1 = clamp((next_r1 - r0) / max(next_fs.p1.along - p0.along, 1e-4), -2.0, 2.0);
                if ((seg.flags & 136u) == 128u && (next_seg.flags & 136u) == 128u && r_px1>2.0) {
                    slope1=node_slope(p0,p1,next_fs.p1)*detail_scale;
                }
            }
        }
    }
    let ring1 = v_dst + s0 + extra_rings*mid_sides;

    let cambial_fluting = tree.curve_shape.x;
    let spiral_grain = tree.curve_shape.y;
    let furrow_depth = tree.curve_shape.z;
    let inv_h = tree.curve_shape.w;
    let flute_active = (cambial_fluting > 0.0 || furrow_depth > 0.0) && inv_h > 0.0;
    let px_scale0 = endpoint_flute_scale(r_px0, flute_active);
    let px_scale1 = endpoint_flute_scale(r_px1, flute_active);

    // The end on a cut is a ring in the cut's plane, the other the trunk's
    // own. Stump and butt slide along the one span that crossed the cut,
    // so the two faces are the same ring where the trunk bends over it.
    let slide = fell_slide_along(fs.across);
    fell_slide = select(vec3<f32>(0.0), slide, faced && face_p0);
    let rg0 = select(0.0, forest_relief_gate(r0, p0.centre.y, tree), relief_run);
    let rg1 = select(0.0, forest_relief_gate(r1, p1.centre.y, tree), relief_run);
    // Keep the profiled side of a wide-to-fine transition identical
    // to the preceding segment, even if the leader ends in a single span.
    if (emits(0u) && (!shoot || p0.radius>0.025)) {
        emit_ring_vertices(p0, r0, f0, slope0, s0, px_scale0, cambial_fluting, spiral_grain, furrow_depth, inv_h, v_dst, clear, is_surface_root, is_aerial, collar_base_pt, collar_count, br0, sites, fillet, job.tree_id, local_limb, rg0);
    }
    if (shoot) {
        let plan=shoot_plan(job,local_seg,seg,p0,p1,r_px0,r_px1,detail_scale);
        emit_shoot(plan,p0,p1,slope0,slope1,s0,tube_sides(r_px1),
            detail_scale,tree,v_dst,i_dst,job.tree_id,local_limb,clear);
        return;
    }
    fell_slide = select(vec3<f32>(0.0), slide, faced && !face_p0);
    let ends_here = emits(extra_rings + 1u);
    if (ends_here) { emit_ring_vertices(p1, r1, f1, slope1, s1, px_scale1, cambial_fluting, spiral_grain, furrow_depth, inv_h, ring1, clear, is_surface_root, is_aerial, collar_base_pt, collar_count, br1, sites, fillet, job.tree_id, local_limb, rg1); }
    var prev = v_dst;
    var sides_before = s0;
    var strip = i_dst;
    for (var k = 1u; k <= extra_rings; k++) {
        let dst = prev + sides_before;
        if (!emits(k)) {
            strip += 3u*(sides_before+mid_sides);
            prev = dst;
            sides_before = mid_sides;
            continue;
        }
        let t = f32(k)/f32(extra_rings+1u);
        let p = Point(mix(p0.centre,p1.centre,t),mix(r0,r1,t),mix(p0.along,p1.along,t),
            mix(p0.normal,p1.normal,t),mix(p0.binormal,p1.binormal,t),mix(p0.sky_vis,p1.sky_vis,t));
        let rgm = select(0.0, forest_relief_gate(p.radius, p.centre.y, tree), relief_run);
        emit_ring_vertices(p,p.radius,ortho_frame(p,tg),mix(slope0,slope1,t),mid_sides,
            mix(px_scale0,px_scale1,t),cambial_fluting,spiral_grain,furrow_depth,inv_h,dst,
            clear,is_surface_root,is_aerial,collar_base_pt,collar_count,mix(br0,br1,t),sites,fillet,job.tree_id,local_limb,rgm);
        emit_zipper(strip,prev,sides_before,dst,mid_sides);
        strip += 3u*(sides_before+mid_sides);
        prev = dst;
        sides_before = mid_sides;
    }
    if (ends_here) { emit_zipper(strip,prev,sides_before,ring1,s1); }
    if (!faced) {
        return;
    }
    // The cut's face: that ring once more and a fan across it, level as
    // the saw left it. A stump's looks up, the fallen tree's butt down.
    let face = ring1 + s1;
    fell_slide = slide;
    fell_face = select(1.0, -1.0, upper);
    var sides = s1;
    if (face_p0) {
        sides = s0;
        emit_ring_vertices(p0, r0, f0, slope, s0, px_scale0, cambial_fluting, spiral_grain, furrow_depth, inv_h, face, clear, is_surface_root, is_aerial, collar_base_pt, collar_count, br0, sites, fillet, job.tree_id, local_limb, rg0);
    } else {
        emit_ring_vertices(p1, r1, f1, slope, s1, px_scale1, cambial_fluting, spiral_grain, furrow_depth, inv_h, face, clear, is_surface_root, is_aerial, collar_base_pt, collar_count, br1, sites, fillet, job.tree_id, local_limb, rg1);
    }
    let fan = i_dst + 3u * (s0 + s1);
    for (var k = 1u+emit_lane; k + 1u < sides; k+=emit_lanes) {
        out_indices[fan + 3u * (k - 1u)] = face;
        out_indices[fan + 3u * (k - 1u) + 1u] = face + k + select(0u, 1u, upper);
        out_indices[fan + 3u * (k - 1u) + 2u] = face + k + select(1u, 0u, upper);
    }
}
