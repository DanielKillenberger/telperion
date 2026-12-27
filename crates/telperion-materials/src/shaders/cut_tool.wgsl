// The surface a tool leaves on wood: how far it stands off the plane of the
// cut, along the limb. One function for every tool; a tool is the numbers it is
// given (`tree::CutTool`), and a number at zero leaves its part out.

struct CutTool {
    origin: vec3f, // the middle of the thickest limb the cut went through
    breadth: f32, // and its radius
    seed: u32,
    stroke: vec3f, // depth, spacing, the circle they bend along
    step: f32,
    hinge: f32,
    chip: vec2f, // breadth, lean
    roof: f32,
    splinter: vec2f, // length as a share of the breadth, width
    torn: f32,
    // The wood it met: its rays, the bark's share, how far the grain turns in a
    // metre; its number, and the shares at which it parts along a year.
    grain: vec3f,
    wood: u32,
    weak: u32,
    weak_count: u32,
};

// A whole number from its halves: a float holds no more than 24 bits of one.
fn tool_whole(low: f32, high: f32) -> u32 { return u32(low) | (u32(high) << 16u); }

fn tool_dice(cell: vec2f, seed: u32) -> vec3f {
    var h = vec3u(bitcast<vec2u>(vec2i(cell)), seed);
    h = h * 1664525u + 1013904223u;
    h.x += h.y * h.z; h.y += h.z * h.x; h.z += h.x * h.y;
    h = h ^ (h >> vec3u(16u));
    h.x += h.y * h.z; h.y += h.z * h.x; h.z += h.x * h.y;
    return vec3f(h >> vec3u(8u)) / 16777216.0;
}

fn tool_noise(p: vec2f, seed: u32) -> f32 {
    let c = floor(p);
    let f = p - c;
    let w = f * f * (3.0 - 2.0 * f);
    let a = tool_dice(c, seed).x;
    let b = tool_dice(c + vec2f(1.0, 0.0), seed).x;
    let d = tool_dice(c + vec2f(0.0, 1.0), seed).x;
    let e = tool_dice(c + vec2f(1.0), seed).x;
    return mix(mix(a, b, w.x), mix(d, e, w.x), w.y) - 0.5;
}

// Splinters: blades of wood with upright sides and a top that slants, most of
// them short and a few long.
fn tool_splinters(p: vec2f, seed: u32) -> f32 {
    let base = floor(p);
    var top = 0.0;
    for (var k = 0; k < 9; k++) {
        let id = base + vec2f(f32(k % 3), f32(k / 3)) - 1.0;
        let dice = tool_dice(id, seed);
        let turn = 6.2831853 * dice.z;
        let d = p - id - 0.5 - 0.7 * (dice.xy - 0.5);
        let side = vec2f(dot(d, vec2f(cos(turn), sin(turn))), dot(d, vec2f(-sin(turn), cos(turn))));
        let away = length(side * vec2f(0.8, 1.9));
        let own = tool_dice(id + 37.0, seed);
        let tall = own.x * own.x * own.x;
        let slant = saturate(0.62 + (0.5 + 0.9 * own.y) * side.x + 0.8 * (own.z - 0.5) * side.y);
        top = max(top, tall * slant * saturate(3.2 * (1.0 - away)));
    }
    return top;
}

// No limb grows evenly round its pith. In a round of one, the year at a share
// of the radius is a circle about a middle that moves in from the pith as it
// widens; this is the share a place `at` lies at.
const PITH_ASIDE: f32 = 0.16;

fn pith_at(wood: u32) -> vec2f {
    let dice = tool_dice(vec2f(1.0, 7.0), wood);
    let bearing = 6.2831853 * dice.x;
    return PITH_ASIDE * mix(0.35, 1.0, dice.y) * vec2f(cos(bearing), sin(bearing));
}

fn grown_share(at: vec2f, wood: u32) -> f32 {
    let aside = pith_at(wood);
    let off = at - aside;
    let lean = dot(off, aside);
    let left = 1.0 - dot(aside, aside);
    return (lean + sqrt(lean * lean + dot(off, off) * left)) / left;
}

// Whether a tongue ends at the weak year `k` or runs on through it. Broad rays
// lead a split across the years; without them it keeps to one.
fn tool_parts(tool: CutTool, ray: f32, k: u32) -> bool {
    return tool_dice(vec2f(ray, f32(k) + 200.0), tool.seed).x > 0.85 * tool.grain.x;
}

// Wood that broke, in shares of its splinters' length. It parts along its rays
// and along the years its growth changed in, so what stands is tongues between
// two rays and two such years: unequal, most of them short, a few far longer
// than the rest, each frayed along a top that slants. Where it gave way first it
// is a stair of short ends.
fn tool_tongues(tool: CutTool, q: vec2f, edge: f32, pixel: f32) -> f32 {
    let r = max(tool.breadth, 1e-4);
    let rim = 1.0 - tool.grain.y;
    let at = q / max(length(q), 1e-6) * min(edge / rim, 1.0);
    let year = clamp(grown_share(at, tool.wood), 0.0, 1.0);
    let off = at - pith_at(tool.wood);
    // Rays run out from the pith and sway a little on the way. Few of them
    // reach the middle.
    let inner = year < 0.28;
    let rays = max(round(6.2831853 * r / max(tool.splinter.y, 0.13 * r) * select(1.0, 0.3, inner)), 5.0);
    let turn = atan2(off.y, off.x) / 6.2831853 + 0.5
        + 0.035 * tool_noise(vec2f(year * 5.0, 2.0), tool.seed + 20u) + 0.008 * tool_noise(vec2f(year * 23.0, 3.0), tool.seed);
    let s = turn * rays;
    var ray = floor(s);
    var sides = vec2f(ray + tool_ray(tool, ray, rays), ray + 1.0 + tool_ray(tool, ray + 1.0, rays));
    if (s < sides.x) { ray -= 1.0; sides = vec2f(ray + tool_ray(tool, ray, rays), sides.x); }
    else if (s > sides.y) { ray += 1.0; sides = vec2f(sides.y, ray + 1.0 + tool_ray(tool, ray + 1.0, rays)); }
    let u = (s - sides.x) / max(sides.y - sides.x, 1e-3);
    ray = ray - rays * floor(ray / rays) + select(0.0, 500.0, inner);
    let wide = (sides.y - sides.x) / rays * 6.2831853 * max(year, 0.03) * r;

    var low = 0u;
    while (low < tool.weak_count && tool_weak(tool.weak + low) < year) { low++; }
    var high = low;
    while (low > 0u && !tool_parts(tool, ray, low - 1u)) { low--; }
    while (high < tool.weak_count && !tool_parts(tool, ray, high)) { high++; }
    var years = vec2f(select(0.0, 0.28, !inner), select(1.0, 0.28, inner));
    if (low > 0u) { years.x = max(years.x, tool_weak(tool.weak + low - 1u)); }
    if (high < tool.weak_count) { years.y = min(years.y, tool_weak(tool.weak + high)); }
    let v = (year - years.x) / max(years.y - years.x, 1e-3);
    let thick = (years.y - years.x) * r;

    let id = vec2f(ray, f32(low));
    let own = tool_dice(id, tool.seed);
    let more = tool_dice(id + vec2f(0.0, 97.0), tool.seed);
    // Which side held: by where the tongue stands and its own luck.
    let bearing = 6.2831853 * (0.5 * (sides.x + sides.y) / rays - 0.5);
    let slant = cos(bearing) * 0.5 * (years.x + years.y) + 0.7 * (more.x - 0.5);
    // The bark lets go lower down and tears its own way, not along the wood's.
    let bark = smoothstep(rim - 0.09, rim - 0.03, edge);
    let held = smoothstep(-0.35, 0.65, slant) * (1.0 - bark);
    var tall = (0.75 * pow(own.x, 5.0) + 0.7 * pow(own.x, 22.0) + 0.17 * own.y * own.y) * (0.10 + 0.90 * held);
    tall *= 1.0 - bark;
    tall *= smoothstep(0.0, 0.35 * max(tool.splinter.y, 0.06 * r), min(wide, thick));
    // Its top slants to a point at one side, and comes apart in fingers.
    let fingers = max(round(wide / max(0.005, 0.014 * r)), 1.0);
    let finger = tool_dice(vec2f(ray * 9.0 + floor(u * fingers), f32(low) + 300.0), tool.seed);
    let top = (1.0 - 0.72 * pow(abs(u - own.z), 0.8)) * (1.0 - 0.45 * abs(v - more.y));
    let fray = mix(1.0, 0.45 + 0.55 * finger.x, tool_kept(pixel, wide / fingers));
    let wall = min(min(u, 1.0 - u) * wide, min(v, 1.0 - v) * thick) / max(0.0022, pixel);
    let stair = 0.07 * floor(slant * 4.0 + more.z);
    let way = q / max(length(q), 1e-6);
    let torn = 0.24 * way.x * edge + 0.10 * tool_noise(way * 3.1, tool.seed + 22u)
        + 0.13 * tool_noise(way * 9.0, tool.seed + 23u) * (0.3 + tool_dice(vec2f(1.0, 5.0), tool.seed).y)
        + 0.05 * tool_noise(way * 27.0 + 40.0 * tool_noise(way * 1.7, tool.seed), tool.seed + 24u) - 0.05;
    return mix(stair, torn, bark) + tall * top * fray * saturate(wall)
        // What tore off short is a field of stubs.
        + 0.055 * tool_kept(pixel, 0.010) * tool_splinters(q * 85.0, tool.seed + 21u)
        + 0.030 * tool_kept(pixel, 0.004) * tool_splinters(q * 230.0, tool.seed + 25u);
}

// How far a ray strays from its even place, so no two tongues are as broad.
fn tool_ray(tool: CutTool, ray: f32, rays: f32) -> f32 {
    return 0.8 * (tool_dice(vec2f(ray - rays * floor(ray / rays), 400.0 + rays), tool.seed).x - 0.5);
}

// A place on what stands `up` off the plane, turned with the grain about the
// limb.
fn tool_turn(tool: CutTool, up: f32) -> f32 {
    return tool.grain.z * max(up, 0.0) * step(1e-9, tool.splinter.x);
}

fn turned_about(v: vec3f, axis: vec3f, angle: f32) -> vec3f {
    return v * cos(angle) + cross(axis, v) * sin(angle) + axis * dot(axis, v) * (1.0 - cos(angle));
}

// How much further out it leans than it grew.
fn tool_splay(tool: CutTool, up: f32) -> f32 {
    let far = max(up, 0.0) / max(tool.breadth, 1e-4);
    return 1.0 + 0.05 * far * far * step(1e-9, tool.splinter.x);
}

fn tool_spun(tool: CutTool, axis: vec3f, at: vec3f, up: f32) -> vec3f {
    let start = at - tool.origin;
    let along = axis * dot(start, axis);
    return tool.origin + along + turned_about(start - along, axis, tool_turn(tool, up)) * tool_splay(tool, up);
}

// And back to where it grew.
fn tool_unspun(tool: CutTool, axis: vec3f, at: vec3f, up: f32) -> vec3f {
    let start = at - tool.origin;
    let along = axis * dot(start, axis);
    return tool.origin + along + turned_about(start - along, axis, -tool_turn(tool, up)) / tool_splay(tool, up);
}

// The way a tool lies on the face, by its seed.
fn tool_turned(tool: CutTool, q: vec2f) -> vec2f {
    let turn = 6.2831853 * tool_dice(vec2f(13.0, 17.0), tool.seed).x;
    return vec2f(q.x * cos(turn) + q.y * sin(turn), q.y * cos(turn) - q.x * sin(turn));
}

// What is `size` metres broad where a pixel, or the mesh, spans `pixel`.
fn tool_kept(pixel: f32, size: f32) -> f32 {
    return 1.0 - smoothstep(0.3, 0.7, pixel / size);
}

// `at` is the place on the plane from the origin, along two axes of it, and
// `edge` how near the outline: one there, zero in the middle. What is finer
// than `pixel` is left out, so nothing flickers from afar.
fn tool_height(tool: CutTool, at: vec2f, edge: f32, pixel: f32) -> f32 {
    let q = tool_turned(tool, at);
    let r = max(tool.breadth, 1e-4);
    let dice = tool_dice(vec2f(3.0, 11.0), tool.seed);
    var h = 0.0;
    // The first cut stops short of the far side; the second comes from there,
    // and what stood between tore.
    let meet = r * mix(0.25, 0.6, dice.x) + 0.05 * r * tool_noise(vec2f(q.y / r * 3.0, 1.0), tool.seed);
    let soft = 0.0008 + pixel + 4.0 * max(pixel - 0.001, 0.0);
    let past = smoothstep(-soft, soft, q.x - meet);
    if (tool.stroke.x > 0.0) {
        let side = mix(-1.0, 1.0, past);
        let pivot = vec2f(side * (r + tool.stroke.z), (dice.y - 0.5) * r);
        let run = length(q - pivot) / tool.stroke.y + 1.6 * tool_noise(q / r * 2.3 + 5.0, tool.seed);
        // A stroke rides over the last one or digs in: soft bands of their own
        // breadth, some hardly there, and now and then a tooth that caught.
        let bite = 0.35 + 1.3 * smoothstep(-0.25, 0.3, tool_noise(q / r * 3.1, tool.seed + 9u));
        let bands = tool_noise(vec2f(run, 5.0 + 9.0 * past), tool.seed)
            + 0.5 * tool_kept(pixel, 0.3 * tool.stroke.y) * tool_noise(vec2f(run * 2.3, 6.0 + 9.0 * past), tool.seed);
        let caught = tool_dice(vec2f(floor(run * 0.5), 7.0 + past), tool.seed);
        let groove = step(0.82, caught.x) * (1.0 - smoothstep(0.0, 0.09, abs(fract(run * 0.5) - 0.5)))
            * smoothstep(-0.1, 0.2, tool_noise(q / r * 2.0, tool.seed + 11u));
        h += tool.stroke.x * tool_kept(pixel, 0.6 * tool.stroke.y) * (bite * bands - 0.6 * groove * tool_kept(pixel, 0.3 * tool.stroke.y));
        h += 3.0 * tool.stroke.x * tool_noise(q / r * 1.7, tool.seed + 1u);
        // The cut fibres stand up a little, more where the teeth were dull.
        h += 0.22 * bite * tool.stroke.x * tool_kept(pixel, 0.0018) * tool_noise(q * 1100.0, tool.seed + 2u);
    }
    h += tool.step * past;
    if (tool.hinge > 0.0) {
        // Fibres pulled out in tufts along the line, not all of the way.
        let wide = r * mix(0.05, 0.13, dice.z) * (1.0 + 1.6 * tool_noise(vec2f(q.y / r * 4.0, 7.0), tool.seed + 8u));
        let band = 1.0 - smoothstep(0.1, 1.0, abs(q.x - meet) / wide);
        let tuft = smoothstep(-0.16, 0.3, tool_noise(vec2f(q.y / r * 6.0, q.x / r * 9.0), tool.seed + 7u));
        h += tool.hinge * tool_kept(pixel, 0.005) * band * tuft * (0.25 + 0.9 * tool_kept(pixel, 0.0025) * tool_splinters(q * vec2f(420.0, 170.0), tool.seed));
    }
    if (tool.roof > 0.0) {
        // An axe works down from both sides of a ridge that no one ruled, and
        // the last of it, too thin to stand the blows, broke.
        let bent = q.x - r * (0.25 * (dice.x - 0.5) + 0.22 * tool_noise(vec2f(q.y / r * 2.6, 3.0), tool.seed)
            + 0.07 * tool_noise(vec2f(q.y / r * 11.0, 4.0), tool.seed));
        let steep = select(mix(0.6, 1.0, dice.y), mix(0.9, 1.35, dice.y), bent > 0.0);
        let crest = r * mix(0.05, 0.10, dice.z);
        h += tool.roof * steep * (0.42 * r - max(abs(bent), 0.6 * crest));
        h += 0.22 * tool.roof * r * (1.0 - smoothstep(0.4 * crest, crest, abs(bent)))
            * (tool_splinters(q / vec2f(0.055, 0.11) / r * vec2f(1.0, 0.8), tool.seed + 12u) - 0.05);
    }
    if (tool.chip.x > 0.0) {
        // Each blow leaves a flat floor as broad as the blade that leans its own
        // way and ends in a ledge; the surface is what the deepest of them left.
        let blade = max(tool.chip.x, 0.34 * r);
        let p = q / blade * vec2f(1.0, 0.62);
        let base = floor(p);
        var floor_of = 1e3;
        for (var k = 0; k < 9; k++) {
            let id = base + vec2f(f32(k % 3), f32(k / 3)) - 1.0;
            let blow = tool_dice(id, tool.seed);
            let lean = tool_dice(id + 61.0, tool.seed);
            let d = p - id - 0.5 - 0.6 * (blow.xy - 0.5);
            let off = max(abs(d.x + 0.25 * (lean.z - 0.5) * d.y), abs(d.y) * 0.9);
            floor_of = min(floor_of, 1.1 * (lean.x - 0.5) * d.x + 0.7 * (lean.y - 0.5) * d.y
                + 1.8 * max(off - 0.62, 0.0) + 0.26 * blow.z);
        }
        h += blade * tool.chip.y * min(floor_of, 0.34);
        // The nicks in its edge draw fine lines the way it went.
        h += 0.00025 * tool_kept(pixel, 0.0028) * tool_noise(vec2f(q.y * 700.0, q.x * 12.0), tool.seed + 3u);
    }
    if (tool.splinter.x > 0.0) { h += tool.splinter.x * r * tool_tongues(tool, q, edge, pixel); }
    // The bark lets go in pieces, a little below the wood.
    let bark = smoothstep(0.93, 0.985, edge);
    let bearing = atan2(q.y, q.x) * max(r, 0.03) * 38.0;
    let away = tool_noise(vec2f(bearing, 2.0), tool.seed + 6u) + 0.5 * tool_noise(vec2f(bearing * 3.7, 9.0), tool.seed + 6u);
    return h - tool.torn * bark * smoothstep(-0.12, 0.35, away);
}

// Two axes of the plane a face lies in.
fn tool_axes(normal: vec3f) -> mat2x3f {
    let other = select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(normal.y) > 0.7);
    let x = normalize(cross(other, normal));
    return mat2x3f(x, cross(normal, x));
}

// Where a point of the wood lies on the cut's plane, seen along the limb.
fn tool_place(tool: CutTool, normal: vec3f, axis: vec3f, at: vec3f) -> vec2f {
    let start = at - tool.origin;
    let down = start - axis * (dot(start, normal) / dot(axis, normal));
    return down * tool_axes(normal);
}
