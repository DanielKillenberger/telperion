// The walk one cluster's rings are planned by (fn-208): its points decoded,
// its frustum test, its ring levels, Hermite pieces and sides, and each
// ring's record - where its vertices and indices go and what it joins -
// written or only counted. Concatenated after curve.wgsl.

struct Point {
    centre: vec3<f32>,
    radius: f32,
    along: f32,
    normal: vec3<f32>,
    binormal: vec3<f32>,
    sky_vis: f32,
};

struct Cluster {
    first: u32,
    count: u32,
    grounded: bool,
    relief: bool,
    cut: bool,
    dead: bool,
    run_first: u32,
    run_count: u32,
    flags: u32,
    centre: vec3<f32>,
    reach: f32,
    largest: f32,
    run: u32,
    saw: u32, // CUT
};

fn snorm23(w: u32) -> f32 {
    return f32(bitcast<i32>(w << 9u) >> 9u) / 4194303.0;
}

fn signum(x: f32) -> f32 {
    return select(-1.0, 1.0, x >= 0.0);
}

fn unoctahedral(a: u32, b: u32) -> vec3<f32> {
    var x = snorm23(a);
    var y = snorm23(b);
    let z = 1.0 - abs(x) - abs(y);
    if (z < 0.0) {
        let ox = x;
        x = (1.0 - abs(y)) * signum(ox);
        y = (1.0 - abs(ox)) * signum(y);
    }
    return normalize(vec3(x, y, z));
}

// A word of the points, from whichever binding holds it.
fn word(at: u32) -> u32 {
    if (at < cfg.point_slice) { return points0[at]; }
    return points1[at - cfg.point_slice];
}

fn point(i: u32) -> Point {
    let b = i * POINT_WORDS;
    let w3 = word(b + 3u);
    let w5 = word(b + 5u);
    let w6 = word(b + 6u);
    let w7 = word(b + 7u);
    let sky5 = (w7 >> 28u) | ((w3 >> 31u) << 4u);
    var p: Point;
    p.centre = vec3(bitcast<f32>(word(b)), bitcast<f32>(word(b + 1u)), bitcast<f32>(word(b + 2u)));
    p.radius = bitcast<f32>(w3 & 0x7FFFFFFFu);
    p.along = bitcast<f32>(word(b + 4u));
    p.normal = unoctahedral(w5 & 0x7FFFFFu, (w5 >> 23u) | ((w6 & 0x3FFFu) << 9u));
    p.binormal = unoctahedral((w6 >> 14u) | ((w7 & 0x1Fu) << 18u), (w7 >> 5u) & 0x7FFFFFu);
    p.sky_vis = f32(sky5) * (1.0 / 31.0);
    return p;
}

fn cluster(i: u32) -> Cluster {
    let b = i * CLUSTER_WORDS;
    var c: Cluster;
    c.first = clusters[b];
    c.count = clusters[b + 1u] & 0x0fffffffu;
    c.dead = (clusters[b + 1u] & 0x10000000u) != 0u;
    c.cut = (clusters[b + 1u] & 0x20000000u) != 0u;
    c.relief = (clusters[b + 1u] & 0x40000000u) != 0u;
    c.grounded = (clusters[b + 1u] & 0x80000000u) != 0u;
    c.run_first = clusters[b + 2u];
    c.run_count = clusters[b + 3u];
    c.flags = clusters[b + 4u];
    c.centre = vec3(bitcast<f32>(clusters[b + 5u]), bitcast<f32>(clusters[b + 6u]), bitcast<f32>(clusters[b + 7u]));
    c.reach = bitcast<f32>(clusters[b + 8u]);
    c.largest = bitcast<f32>(clusters[b + 9u]);
    c.run = clusters[b + 16u];
    c.saw = c.count >> 6u; // CUT
    c.count &= 63u; // CUT
    return c;
}

fn ladder(i: u32, k: u32) -> f32 {
    return bitcast<f32>(clusters[i * CLUSTER_WORDS + 10u + k]);
}

// As `Viewer::pixels_at`: a depth counts as a share of the distance at least,
// for the wood beside or behind the eye.
fn pixels_at(c: vec3<f32>) -> f32 {
    if (cfg.orthographic != 0u) { return cfg.forward.w; }
    let v = c - cfg.eye.xyz;
    return cfg.forward.w / max(max(dot(v, cfg.forward.xyz), cfg.depth_share * length(v)), cfg.eye.w);
}

// As `Viewer::pixels_along`.
fn pixels_along(a: vec3<f32>, b: vec3<f32>) -> f32 {
    if (cfg.orthographic != 0u) { return cfg.forward.w; }
    let eye = cfg.eye.xyz;
    let chord = b - a;
    let ahead = min(dot(a - eye, cfg.forward.xyz), dot(b - eye, cfg.forward.xyz));
    let t = clamp(dot(eye - a, chord) / max(dot(chord, chord), 1e-12), 0.0, 1.0);
    let passes = cfg.depth_share * distance(a + chord * t, eye);
    return cfg.forward.w / max(max(ahead, passes), cfg.eye.w);
}

fn nearest(c: Cluster) -> f32 {
    if (cfg.orthographic != 0u) { return cfg.forward.w; }
    let depth = dot(c.centre - cfg.eye.xyz, cfg.forward.xyz) - c.reach;
    return cfg.forward.w / max(depth, cfg.eye.w);
}

// Whether any of cluster `i` stands inside the frustum.
fn visible(i: u32) -> bool {
    let c = cluster(i);
    return in_view(c.centre, c.reach);
}

// Whether anything within `reach` of `centre` stands inside the frustum;
// where `reach` is negative, whether all within it does.
fn in_view(centre: vec3<f32>, reach: f32) -> bool {
    if (cfg.culling == 0u) { return true; }
    for (var k = 0u; k < 6u; k++) {
        let p = cfg.planes[k];
        if (dot(p.xyz, centre) + p.w < -reach) { return false; }
    }
    return true;
}

// Whether the cluster being walked stands across the frustum's edge.
var<private> crosses: bool;

// How much coarser wood within `reach` of `centre` is cut: `plan::unseen`.
fn unseen(centre: vec3<f32>, reach: f32) -> f32 {
    return select(1.0, 8.0, crosses && !in_view(centre, reach));
}

const MAX_FLUTE_AMP: f32 = 0.36;
const MAX_SPIRAL_TURNS: f32 = 2.0;
const CAMBIAL_R_LO: f32 = 0.06;
const CAMBIAL_R_HI: f32 = 0.24;
const FURROW_LOBES: f32 = 5.0;
const FURROW_R_LO: f32 = 0.028;
const FURROW_R_HI: f32 = 0.115;
const STRAND_CURVATURE: f32 = 60.0;
const SPIRAL_SAMPLING: f32 = 9.0;
const AXIAL_SAMPLING: f32 = 4.5;

fn cambial_weight_and_deriv(radius: f32, is_root: bool) -> vec2<f32> {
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

fn furrow_weight_and_deriv(radius: f32) -> vec2<f32> {
    if (radius <= FURROW_R_LO) { return vec2<f32>(0.0, 0.0); }
    if (radius >= FURROW_R_HI) { return vec2<f32>(1.0, 0.0); }
    let span = FURROW_R_HI - FURROW_R_LO;
    let t = (radius - FURROW_R_LO) / span;
    return vec2<f32>(t * t * (3.0 - 2.0 * t), 6.0 * t * (1.0 - t) / span);
}

fn furrow_weight(radius: f32) -> f32 {
    return smoothstep(FURROW_R_LO, FURROW_R_HI, radius);
}

// Ring radial depth bound and angular curvature factor (mirrored from fluting::ring_depth_and_bend).
fn component_depths() -> vec2<f32> {
    let c = select(0.0, MAX_FLUTE_AMP * cfg.cambial_fluting, cfg.cambial_fluting > 0.0);
    let f = abs(cfg.flute_extra.x) * max(1.0 - cfg.cambial_fluting, 0.0);
    return vec2<f32>(c, f);
}

fn ring_depth_and_bend(radius: f32, is_root: bool) -> vec2<f32> {
    let comps = component_depths();
    let c = select(0.0, comps.x * cambial_weight_and_deriv(radius, is_root).x, comps.x > 0.0);
    let f = select(0.0, comps.y * furrow_weight(radius), comps.y > 0.0);
    let depth = c + f;
    if (depth == 0.0) {
        return vec2<f32>(0.0, 1.0);
    }
    let nf = FURROW_LOBES + 1.0;
    return vec2<f32>(depth, (1.0 + c * STRAND_CURVATURE + f * nf * nf) / (1.0 + depth));
}

// Effective axial phase rate (rad/m) and max depth (mirrored from fluting::twisting_bounds).
fn twisting() -> vec2<f32> {
    let inv_h = select(0.0, 1.0 / cfg.height, cfg.height > 0.0);
    let comps = component_depths();
    let depth = comps.x + comps.y;
    if (comps.x > 0.0) {
        let spiral_rate = SPIRAL_SAMPLING * TAU * MAX_SPIRAL_TURNS * abs(cfg.spiral_grain) * inv_h;
        let organic_rate = AXIAL_SAMPLING * inv_h;
        return vec2<f32>(spiral_rate + organic_rate, depth);
    }
    if (comps.y > 0.0) {
        let rate = FURROW_LOBES * TAU * MAX_SPIRAL_TURNS * abs(cfg.spiral_grain) * inv_h;
        return vec2<f32>(rate, depth);
    }
    return vec2<f32>(0.0, 0.0);
}

fn oval_load(radius: f32) -> f32 {
    return 0.20 * smoothstep(0.014, 0.075, radius)
        + 0.36 * smoothstep(0.0, 0.04, cfg.flute_extra.x) * smoothstep(0.01, 0.04, radius);
}

// Root-flagged ring oval load, mirrored from section::root_oval_load.
fn root_oval_load(radius: f32, y: f32) -> f32 {
    if (radius <= 0.0) { return 0.0; }
    let a = clamp((radius - y) / 0.6, radius / 32.0, radius);
    let ratio = radius / a;
    return max(ratio * ratio - 1.0, 0.0);
}

fn cfg_buttress_amp_bend(y: f32, radius: f32) -> vec2<f32> {
    if (cfg.collar_count == 0u || radius <= 0.0) { return vec2<f32>(0.0, 1.0); }
    var max_amp = 0.0;
    var max_curv = 0.0;
    let n = min(cfg.collar_count, 16u);
    for (var k = 0u; k < n; k++) {
        let rise = cfg.collar_rise[k].x;
        if (rise <= 0.0 || y >= rise) { continue; }
        let om = 1.0 - clamp(y / rise, 0.0, 1.0);
        let c = cfg.collars[k];
        let a = c.w * om * om;
        max_amp = max(max_amp, a);
        max_curv = max(max_curv, a * c.z);
    }
    let bend = select(1.0, 1.0 + max_curv / (radius + max_amp), max_curv > 0.0);
    return vec2<f32>(max_amp, bend);
}

fn cfg_buttress_sag(y0: f32, y1: f32) -> f32 {
    if (cfg.collar_count == 0u) { return 0.0; }
    let lo = min(y0, y1);
    let hi = max(y0, y1);
    if (hi <= lo) { return 0.0; }
    var sum_sq = 0.0;
    let n = min(cfg.collar_count, 16u);
    for (var k = 0u; k < n; k++) {
        let term = buttress_sag_term(cfg.collars[k].w, cfg.collar_rise[k].x, lo, hi);
        sum_sq += term * term;
    }
    return 1.41421356 * sqrt(sum_sq);
}

fn sides(rho: f32, error: f32, b: f32, oval: f32) -> u32 {
    var exact = 3.0;
    if (rho > error) { exact = PI / acos(1.0 - error / rho); }
    // On nearly vertical wood, f32 can round 1 + oval back to one.
    // The CPU's f64 sum exceeds one only above half an ulp at one.
    if (b > 1.0 || oval > 0x1p-53) {
        let curvature = b * (1.0 + oval);
        exact = max(exact, TAU * sqrt(rho * curvature / (8.0 * error)));
    }
    // Round up to 3 times a power of two. firstLeadingBit(0u)
    // is all ones, so the minimum polygon gets a zero shift.
    let rank = (u32(min(ceil(exact), f32(MOST_SIDES))) - 1u) / 3u;
    return 3u << (firstLeadingBit(rank) + 1u);
}

// The CPU's `pieces`: the turn's sag, the cubic's control bound and the
// twisting lobes', the most of them.
fn pieces(a: Point, b: Point, error: f32, is_trunk: bool, is_root: bool, flags: u32, tapered:bool, amp:f32) -> u32 {
    let ta = tangent(a);
    let tb = tangent(b);
    let turn = acos(clamp(dot(ta, tb), -1.0, 1.0));
    let span = distance(a.centre, b.centre);
    let pixels = pixels_along(a.centre, b.centre);
    let chord = b.centre - a.centre;
    let start = chord - (ta * 2.0 + tb) * (span / 3.0);
    let end = (ta + tb * 2.0) * (span / 3.0) - chord;
    let bent = max(length(start), length(end));
    let twist = twisting();
    let comps = component_depths();
    // Same crest and gravity ellipse curvature bounds as Curve::outline.
    let lo = min(a.radius, b.radius);
    let hi = max(a.radius, b.radius);
    let c_eff = select(0.0, comps.x * cambial_weight_and_deriv(hi, is_root).x, comps.x > 0.0);
    let f_eff = select(0.0, comps.y * furrow_weight(hi), comps.y > 0.0);
    let depth_eff = c_eff + f_eff;
    let phase = twist.x * abs(b.along - a.along) * sqrt(depth_eff);
    let dr = hi - lo;
    var winding = shoot_sag(a,b,amp) + hi * phase * phase + select(0.0,6.0*dr,tapered);
    let c_span = CAMBIAL_R_HI - CAMBIAL_R_LO;
    let f_span = FURROW_R_HI - FURROW_R_LO;
    let c_fade = comps.x > 0.0 && hi > select(CAMBIAL_R_LO, 0.10, is_root) && lo < CAMBIAL_R_HI;
    let f_fade = comps.y > 0.0 && hi > FURROW_R_LO && lo < FURROW_R_HI;
    if (c_fade) {
        winding += 6.0 * CAMBIAL_R_HI * comps.x * (dr / c_span) * (dr / c_span);
    }
    if (f_fade) {
        winding += 6.0 * FURROW_R_HI * comps.y * (dr / f_span) * (dr / f_span);
    }
    if (hi > 0.01 && lo < 0.075) {
        let load = 0.36 * smoothstep(0.0, 0.04, cfg.flute_extra.x);
        let slope = 1.5 * (0.20 / 0.061 + load / 0.03);
        let bend = 3.0 * (0.20 * 0.075 / (0.061 * 0.061) + load * 0.04 / (0.03 * 0.03));
        let r = min(hi, 0.075);
        let oval = (1.0 + depth_eff) * (bend + 0.75 * r * slope * slope);
        var cross = 0.0;
        if (c_fade) {
            cross += r * slope * 1.5 * comps.x / c_span;
        }
        if (f_fade) {
            cross += r * slope * 1.5 * comps.y / f_span;
        }
        winding += (oval + cross) * dr * dr;
    }
    if (is_trunk && cfg.collar_count > 0u) {
        winding += cfg_buttress_sag(a.centre.y, b.centre.y);
    }
    if (CAMBIAL_SITES && (flags & 32u) != 0u && hi > 0.035) {
        let ds = b.along - a.along;
        let detail = smoothstep(64.0, 420.0, hi * pixels);
        let local = (flags & 64u) != 0u;
        let curvature = select(c_eff / MAX_FLUTE_AMP * (0.04 + 0.45 * detail), 0.18 + 24.0 * hi * hi * detail, local);
        winding += curvature * ds * ds / hi;
    }
    if (CAMBIAL_SITES && (flags & 128u) != 0u) {
        let ds = b.along - a.along;
        winding += 2.0 * ds * ds / max(hi,0.025);
    }
    let sag = max(span * turn, 6.0 * bent) + winding;
    var m = ceil(sqrt(sag * pixels / (8.0 * error)));
    // The cubic remainder samples its linear second derivative at least
    // a third of a piece in from either end (plan::exact_pieces).
    if (m > 1.0 && twist.y > 0.0) {
        let step = (end - start) * (smoothstep(0.0, 0.015, twist.y) / (3.0 * m));
        let bound = max(length(start + step), length(end - step));
        let tighter = max(span * turn, 6.0 * bound) + winding;
        m = ceil(sqrt(tighter * pixels / (8.0 * error)));
    }
    return clamp(u32(m), 1u, MOST_PIECES);
}


fn slope(g: u32, first: u32, count: u32, resolved:bool) -> f32 {
    let a = point(max(select(g - 1u, g, g == 0u), first));
    let b = point(min(g + 1u, first + count - 1u));
    if (resolved && g>first && g+1u<first+count) {
        return node_slope(a,point(g),b);
    }
    let run = b.along - a.along;
    return select((b.radius - a.radius) / run, 0.0, abs(run) < 1e-12);
}

// One ring of a cluster: its point, the radius's slope, its sides, whether
// it stands wide enough for a tube, and for a shaped run its cell ring
// (section, index, count; section ~0u for none).
struct Ring {
    p: Point,
    slope: f32,
    sides: u32,
    tube: bool,
    section: u32,
    index: u32,
    samples: u32,
    lean: vec2f,         // the slope of a scar on one side, in its frame
};

// What a walk has counted (rings, vertices, tube indices, ribbon indices),
// and the ring it holds back until it knows whether the stretch after it is
// a tube's.
struct Walk {
    site: u32,
    counts: vec4<u32>,
    pending: Ring,
    before: bool,        // the stretch before the pending ring is a tube's
    tube_start: u32,     // the previous ring's polygon and ribbon, as global
    ribbon_start: u32,   // vertex indices, and its sides
    sides: u32,
    run_flags: u32,       // constant across all rings of this cluster
    trunk: bool,         // the cluster is a trunk's run's
    aerial: bool,
    root: bool,          // the cluster is a surface root run's
    run: u32,
    dead: u32,           // DEAD where the cluster's wood is
    face: u32,           // the run's first point, which its cut face is known by
    ends: u32,           // whether the run starts (1) and ends (2) here
};

// Record flags: the ring's polygon, the strip to the previous polygon, the
// caps at its start and end, its ribbon vertices, the quad to the previous
// ribbon, whether it is a trunk's (cluster flag 8), and whether it is a
// surface root's (cluster flag 16).
const POLYGON: u32 = 1u;
const STRIP: u32 = 2u;
const CAP_START: u32 = 4u;
const CAP_END: u32 = 8u;
const RIBBON: u32 = 16u;
const QUAD: u32 = 32u;
const TRUNK: u32 = 64u;
const ROOT: u32 = 128u;
const GROUNDED: u32 = 512u;
const RELIEF_ELIGIBLE: u32 = 1024u;
// The cap at a cut run's end is the face the saw left.
const FACE: u32 = 2048u;
// Above the flags, one more than the saw's place among pairs of section rows.
const SAW_SHIFT: u32 = 12u; // CUT
// Beside a ring's number of sides, whose word has room: its wood is dead.
const DEAD: u32 = 0x80000000u;

// Points round the edge of the mesh a sawn limb ends in this frame, above the // CUT
// number of its sway: six doubled that often, or its middle alone. // CUT
fn face_ring(run: u32) -> u32 { // CUT
    return select(6u << (run >> 24u), 1u, (run >> 24u) == 0u); // CUT
} // CUT

// The light of the sky as a vertex holds it, and beside it a scar's slope to
// either side in steps of a 4,096th.
fn pack_side(sky: f32, lean: vec2f) -> u32 {
    let held = vec2u(vec2i(round(clamp(lean, vec2f(-0.499), vec2f(0.499)) * 4096.0))) & vec2u(0xFFFu);
    return u32(round(saturate(sky) * 255.0)) | (held.x << 8u) | (held.y << 20u);
}

fn put_record(at: u32, ring: Ring, flags: u32, starts: vec3<u32>, previous: vec3<u32>, run: u32, dead: u32) {
    let p = ring.p;
    set_record(at, RingRecord(
        vec4f(p.centre, p.radius), vec4f(p.along, p.normal), vec4f(p.binormal, ring.slope),
        vec4u(ring.sides | dead, flags, ring.section, ring.index | (ring.samples << 16u)),
        vec4u(starts, previous.x), vec4u(previous.yz, run, pack_side(p.sky_vis, ring.lean))));
}

// The pending ring, now that whether a tube stretch follows it is known: its
// polygon where a tube stretch meets it (stitched to the previous one, capped
// where its tube ends), its three ribbon vertices where a ribbon stretch meets
// it (joined to the previous ring's). Where the run goes on in another cluster
// that one may end a tube here: the ribbon caps it. As the CPU reference's `emit`,
// counted here and written by `emit_ring`. `base`: the cluster's first
// ring, vertex, tube index and ribbon index.
fn settle(w: ptr<function, Walk>, after: bool, has_next: bool, write: bool, base: vec4<u32>) {
    var ring = (*w).pending;
    if (CAMBIAL_SITES && (*w).site != 0u) { ring.section = (*w).site; }
    let first = (*w).sides == 0u;
    let before = (*w).before;
    let comes_on = first && ((*w).ends & 1u) == 0u;
    let goes_on = !has_next && ((*w).ends & 2u) == 0u;
    let polygon = before || after || (ring.tube && (comes_on || goes_on));
    let ribbon = (!first && !before) || (has_next && !after);
    var flags = (*w).run_flags;
    let v = base.y + (*w).counts.y;
    let t = base.z + (*w).counts.z;
    var r = base.w + (*w).counts.w;
    // A run's end has no ribbon after it, so its first ribbon index is free.
    if ((flags & FACE) != 0u && before) { r = (*w).face; }
    var tube_start = 0u;
    if (polygon) {
        flags |= POLYGON;
        tube_start = base.y + (*w).counts.y;
        (*w).counts.y += ring.sides;
        if (before) {
            flags |= STRIP;
            (*w).counts.z += 3u * ((*w).sides + ring.sides);
        }
    }
    var ribbon_start = 0u;
    if (ribbon) {
        flags |= RIBBON;
        ribbon_start = base.y + (*w).counts.y;
        (*w).counts.y += 3u;
        if (!first && !before) {
            flags |= QUAD;
            (*w).counts.w += 12u;
        }
    }
    if (polygon) {
        if (!before && !comes_on && (after || goes_on)) { flags |= CAP_START; (*w).counts.y += 1u; (*w).counts.z += 3u * ring.sides; }
        if (!after && !goes_on && (before || comes_on)) { flags |= CAP_END; (*w).counts.y += 1u; (*w).counts.z += 3u * ring.sides; }
        if (!after && (flags >> SAW_SHIFT) != 0u && (flags & FACE) != 0u) { // CUT
            // From the bark's end to the face's own edge, or to one point. // CUT
            let edge = face_ring((*w).run); // CUT
            (*w).counts.y += edge - 1u; // CUT
            (*w).counts.z += select(3u * edge, 0u, edge == 1u); // CUT
        } // CUT
    }
    if (write && base.x + (*w).counts.x < cfg.ring_budget) {
        let previous = vec3((*w).tube_start, (*w).sides, (*w).ribbon_start);
        put_record(base.x + (*w).counts.x, ring, flags, vec3(v, t, r), previous, (*w).run, (*w).dead);
    }
    (*w).counts.x += 1u;
    (*w).tube_start = tube_start;
    (*w).ribbon_start = ribbon_start;
    (*w).sides = ring.sides;
    (*w).before = after;
}

// A new ring: the pending one settles against it, and it waits in its place.
fn push(w: ptr<function, Walk>, ring: Ring, held: bool, write: bool, base: vec4<u32>) {
    if (held) {
        settle(w, (*w).pending.tube && ring.tube, true, write, base);
    }
    (*w).pending = ring;
}

// How far apart vertices stand to carry the bark's relief at `p`, or zero
// where the mesh has none to carry: `Curve::relief_spacing`.
fn relief_spacing(p: Point, error: f32) -> f32 {
    if (cfg.orthographic != 0u || error > 2.0) { return 0.0; }
    let ridge = cfg.bark_relief_b.z;
    let spacing = 4.0 * max(error, 1.0) / min(pixels_at(p.centre), RELIEF_PIXELS);
    if (spacing >= ridge || local_relief_gate(p.radius, p.centre.y) <= 0.0) { return 0.0; }
    return spacing;
}

// Doubling from `least`, so a nearer view adds vertices and moves none.
fn relief_steps(length: f32, spacing: f32, least: f32, most: u32) -> u32 {
    return min(u32(least * exp2(ceil(log2(max(length / (spacing * least), 1.0))))), most);
}

// Local continuous bark-relief gate [0, 1], matching `Curve::relief_gate_at`.
fn local_relief_gate(radius: f32, y: f32) -> f32 {
    let yf = cfg.bark_relief_a.x;
    let mf = cfg.bark_relief_a.y;
    if (radius <= 0.025 || (yf <= 0.14 && mf <= 0.14)) { return 0.0; }
    let mr = cfg.bark_relief_a.z;
    let ms = cfg.bark_relief_a.w;
    let uh = cfg.bark_relief_b.x;
    let us = cfg.bark_relief_b.y;
    let r_age = select(0.0, smoothstep(mr, mr + max(ms, 1e-6), radius), mr > 0.0);
    let h_age = select(1.0, 1.0 - smoothstep(uh, uh + max(us, 1e-6), max(y, 0.0)), uh > 0.0);
    let age = select(r_age, select(h_age, r_age * h_age, mr > 0.0), uh > 0.0);
    let furrow = select(yf, mix(yf, mf, age), mr > 0.0 || uh > 0.0);
    return smoothstep(0.14, 0.24, furrow);
}

fn ring_at(p: Point, slope: f32, finest: f32, shaped: bool, is_trunk: bool, is_root: bool, aerial: bool, relief: bool) -> Ring {
    var r: Ring;
    r.p = p;
    r.slope = slope;
    let db = ring_depth_and_bend(p.radius, is_root);
    let depth = db.x;
    var buttress_amp = 0.0;
    var b_factor = db.y;
    var oval = 0.0;
    if (!shaped) {
        let tilt = p.normal.y * p.normal.y + p.binormal.y * p.binormal.y;
        let load = select(select(oval_load(p.radius), root_oval_load(p.radius, p.centre.y), is_root), 0.0, aerial);
        oval = load * tilt;
        if (is_trunk && cfg.collar_count > 0u) {
            let ab = cfg_buttress_amp_bend(p.centre.y, p.radius);
            buttress_amp = ab.x;
            b_factor *= ab.y;
        }
    }
    let widest = p.radius + buttress_amp;
    let rho = widest * (1.0 + depth) * pixels_at(p.centre);
    let error = finest * unseen(p.centre, 1.5 * widest);
    r.sides = sides(rho, 0.5 * error, b_factor, oval);
    if (!shaped && relief) {
        let spacing = relief_spacing(p, error);
        if (spacing > 0.0) {
            r.sides = max(r.sides, relief_steps(TAU * widest, spacing, 8.0, RELIEF_SIDES));
        }
    }
    let band = cfg.flute_extra.yzw;
    if (is_trunk && band.z > 0.0 && p.centre.y >= band.x-p.radius && p.centre.y <= band.y+p.radius) {
        let density = min(96.0, rho / max(error,0.01));
        r.sides = max(r.sides, u32(clamp(ceil(PI*density/band.z), 3.0, 384.0)));
    }
    r.tube = shaped || rho >= cfg.ribbon;
    r.section = 0xFFFFFFFFu;
    return r;
}

// Cluster `i` at `error`: its counts (rings, vertices, tube indices, ribbon
// indices), and where `write` its ring records at `base`.
fn walk(i: u32, error: f32, write: bool, base: vec4<u32>) -> vec4<u32> {
    var w: Walk;
    let c = cluster(i);
    w.trunk = (c.flags & 8u) != 0u;
    w.root = (c.flags & 16u) != 0u;
    w.aerial = w.root && (c.flags & 64u) != 0u;
    w.run_flags = select(0u, TRUNK, w.trunk) | select(0u, ROOT, w.root)
                | select(0u, 256u, w.aerial) | select(0u, GROUNDED, c.grounded)
                | select(0u, RELIEF_ELIGIBLE, c.relief);
    w.dead = select(0u, DEAD, c.dead);
    w.run = c.run;
    w.ends = c.flags & 3u;
    w.run_flags |= c.saw << SAW_SHIFT; // CUT
    if (CAMBIAL_SITES && (c.flags & 160u) != 0u) {
        w.site = select(0x80000000u, 0xc0000000u, (c.flags & 128u) != 0u) | (c.flags >> 8u);
    }
    let half = 0.5 * error;
    crosses = !in_view(c.centre, -c.reach);
    var held = false;
    if ((c.flags & 4u) != 0u) {
        for (var k = 0u; k < c.count; k++) {
            var r = ring_at(point(c.first + k), slope(c.first + k, c.run_first, c.run_count,false), error, true, false, false, false, false);
            r.section = c.flags >> 8u;
            r.index = k;
            r.samples = c.count;
            push(&w, r, held, write, base);
            held = true;
        }
    } else {
        let pixels = nearest(c);
        var level = 0u;
        for (var k = LEVELS; k > 1u; k--) {
            if (ladder(i, k - 1u) * pixels <= half) { level = k - 1u; break; }
        }
        let link_word=clusters[i*CLUSTER_WORDS+10u];
        let link=select(link_word,link_word&0x80000000u,(c.flags&128u)!=0u)
            | select(0u,0x40000000u,c.cut && (link_word&0x80000000u)!=0u);
        let reverse=(link&0x40000000u)!=0u;
        let axis=!w.root && (c.run_first!=0u || w.trunk || (link&0x80000000u)!=0u);
        let fine=axis && !w.trunk && (c.flags&128u)==0u;
        let distal=bitcast<f32>(word((c.first+c.count-1u)*POINT_WORDS+3u)&0x7fffffffu);
        let shoot=(link!=0u || fine) && (c.largest<=0.025 || (fine && distal<0.018));
        if (shoot && c.largest*pixels>4.0*error) {level=0u;}
        let step = 1u << level;
        let last = c.count - 1u;
        let law=JointLaw(cfg.joints.x,cfg.joints.y,cfg.joints.z,cfg.joints.w,
            select(0.0,cfg.bark_relief_b.w,fine && shoot));
        var whole:Joints;
        if (law.high>0.0) {
            whole=joints_of(law,bitcast<f32>(word(c.run_first*POINT_WORDS+4u)),
                bitcast<f32>(word((c.run_first+c.run_count-1u)*POINT_WORDS+4u)),!c.cut);
        }
        var len=0.0;
        var ka = 0u;
        // cap: ka moves on by step each pass, to last.
        loop {
            if (ka >= last) { break; }
            let kb = min(ka + step, last);
            let a = point(c.first + ka);
            let b = point(c.first + kb);
            let sa = slope(c.first + ka, c.run_first, c.run_count,shoot && a.radius*pixels_at(a.centre)>4.0*error);
            let sb = slope(c.first + kb, c.run_first, c.run_count,shoot && b.radius*pixels_at(b.centre)>4.0*error);
            var flags = c.flags;
            if (CAMBIAL_SITES && (flags & 128u) != 0u) {
                let mask = clusters[i * CLUSTER_WORDS + 10u];
                let spans = (1u << kb) - (1u << ka);
                if ((mask & spans) == 0u) { flags &= ~128u; }
            }
            let rho=a.radius*pixels_at(a.centre)*(0.5/error);
            let rho1=b.radius*pixels_at(b.centre)*(0.5/error);
            let amp=select(0.0,shoot_strength(a,b,min(rho,rho1)),fine && min(rho,rho1)*2.0*error>=cfg.ribbon);
            var middle = a;
            middle.centre = 0.5 * (a.centre + b.centre);
            middle.radius = max(a.radius, b.radius);
            let span = distance(a.centre, b.centre);
            var widest = middle.radius;
            if (w.trunk) { widest += cfg_buttress_amp_bend(min(a.centre.y, b.centre.y), widest).x; }
            let coarser = unseen(middle.centre, 0.5 * span + 1.5 * widest);
            var n = pieces(a, b, half * coarser, w.trunk, w.root, flags, shoot && rho>2.0,amp);
            if (c.relief) {
                let spacing = relief_spacing(middle, error * coarser);
                if (spacing > 0.0) {
                    n = max(n, relief_steps(span, 1.5 * spacing, 1.0, MOST_PIECES));
                }
            }
            let band = cfg.flute_extra.yzw;
            if (w.trunk && band.z > 0.0 && min(a.centre.y,b.centre.y) < band.y+c.largest
                && max(a.centre.y,b.centre.y) > band.x-c.largest) {
                let density = min(120.0/max(band.y-band.x,0.01),pixels/max(2.0*error,1.0));
                n = max(n, u32(min(256.0, ceil(distance(a.centre,b.centre)*density))));
            }
            var socket:Socket;
            if ((link&0x3fffffffu)!=0u && c.first+ka==c.run_first && rho>2.0) {
                let hi=link&0x3fffffffu;
                socket=socket_at(a,b,point(hi-1u),point(hi),rho);
                if (socket.weight>0.0) {
                    // Resolved exits alone carry an auxiliary record. It
                    // writes no vertices and needs no extra storage binding.
                    if (write) {
                        var bearer:Ring;
                        bearer.p=socket.parent;
                        bearer.slope=socket.weight;
                        put_record(base.x,bearer,0u,vec3u(0u),vec3u(0u),0u,0u);
                    }
                    w.counts.x=1u;
                }
            }
            let start=contact_end(socket);
            if(kb==last && (c.flags&2u)!=0u && axis && b.radius<=0.025 && rho1>2.0
                && min(rho,rho1)*2.0*error>=cfg.ribbon) {
                len=tip_length(a,b,link,start);
            }
            let stop=1.0-select(abs(len),0.0,reverse)/max(distance(a.centre,b.centre),1e-9);
            var mark=next_mark(socket,0u,n,stop);
            var joints=joints_on(whole,a,b,start,stop,max(rho,rho1));
            if (max(rho,rho1)<=2.0) {joints.law.high=0.0;}
            var node=joint_mark(joints,a,b,start,n,stop,0u);
            var j=0u;
            while (j<n || mark.x<1.0 || node.x<1.0) {
                var t=stop*f32(j)/f32(n);
                if (mark.x<t) {
                    t=mark.x;
                    mark=next_mark(socket,u32(mark.y),n,stop);
                } else if (node.x<t) {
                    t=node.x;
                    node=joint_mark(joints,a,b,max(start,node.x),n,stop,u32(node.y));
                } else { j++; }
                var pt=hermite(a,b,t);
                var dr=sa+(sb-sa)*t;
                if (shoot && rho>2.0) {
                    let m=taper(a,b,sa,sb,t);
                    pt.radius=m.x;
                    dr=m.y;
                }
                var r=ring_at(pt,dr,error,false,w.trunk,w.root,w.aerial,c.relief);
                if (t>0.0 && t<=start && socket.weight>0.0) {r.index=0x80000000u|base.x;}
                if (amp>0.0 && t>start) {
                    r.sides=sides(pt.radius*pixels_at(pt.centre),half,1.7,0.0);
                    if (write) {
                        let form=shoot_shape(a,b,t,start,stop,amp,&pt,&dr);
                        r.p=pt;
                        r.slope=dr;
                        // Unshaped interior rings have neither a socket nor a pole.
                        // Positive widths below one leave both high bits clear.
                        r.index=0x40000000u|pack2x16float(vec2f(form.y,form.x*32.0));
                    }
                }
                if (write && (t>start || (t==0.0 && c.first+ka!=c.run_first))) {
                    let own=r.p.radius*pixels_at(r.p.centre)*(0.5/error);
                    var on=joints;
                    if (t==0.0) {on=whole;}
                    var raised=r.p;
                    let up=joint_raise(on,own,1.0,&raised);
                    r.slope+=up.x;
                    r.lean=up.yz;
                    r.p=raised;
                }
                push(&w,r,held,write,base);
                held=true;
            }
            if(kb==last){
                var endpoint=ring_at(b,sb,error,false,w.trunk,w.root,w.aerial,c.relief); // WHOLE
                var endpoint=ring_at(b,sb,error,false,w.trunk,w.root,w.aerial,c.relief); // CUT
                if (c.saw!=0u && (c.flags&2u)!=0u && !shoot) { // CUT
                    let spacing=5.0*max(error,1.0)/pixels_at(b.centre); // CUT
                    endpoint.sides=max(endpoint.sides,relief_steps(TAU*b.radius,spacing,8.0,256u)); // CUT
                } // CUT
                if (write && (c.flags&2u)==0u) {
                    var raised=endpoint.p;
                    let up=joint_raise(whole,rho1,1.0,&raised);
                    endpoint.slope+=up.x;
                    endpoint.lean=up.yz;
                    endpoint.p=raised;
                }
                if (abs(len)>=1e-8 && w.pending.tube) {
                    let bands=tip_bands(rho1,len);
                    // All the bands share the endpoint polygon. Count the
                    // internal strips together and settle the last ring below.
                    if (!write) {
                        let inner=bands-1u;
                        w.counts+=vec4u(inner,inner*endpoint.sides,6u*inner*endpoint.sides,0u);
                        push(&w,endpoint,true,false,base);
                        ka=kb;
                        continue;
                    }
                    for(var k=0u;k<bands;k++){
                        var r=endpoint;
                        if(write){
                            var dr=0.0;
                            var pole=0.0;
                            r.p=tip_point(a,b,sa,sb,shoot && rho>2.0,len,k,bands,reverse,&dr,&pole);
                            r.slope=dr;
                            r.index=bitcast<u32>(pole);
                        }
                        push(&w,r,true,write,base);
                    }
                } else {
                    // A ring close behind a sawn end, so the bark turns to
                    // the saw's plane over that little and no further.
                    let back=1.0-0.08*b.radius/max(span,1e-9); // CUT
                    if (c.saw!=0u && (c.flags&2u)!=0u && !shoot && back>1.0-0.5/f32(n)) { // CUT
                        push(&w,ring_at(hermite(a,b,back),sb,error,false,w.trunk,w.root,w.aerial,c.relief),held,write,base); // CUT
                    } // CUT
                    push(&w,endpoint,held,write,base);
                }
            }
            ka = kb;
        }
        held = true;
    }
    if (c.cut && (c.flags & 2u) != 0u) {
        w.run_flags |= FACE;
        w.face = c.run_first;
    }
    if (held) { settle(&w, false, false, write, base); }
    return w.counts;
}
