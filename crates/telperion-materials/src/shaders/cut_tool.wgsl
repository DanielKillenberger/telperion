// How a tool's marks look closer than the mesh of its face goes: a saw's
// strokes, the fibres it cut and the nicks of a blade. The surface itself is the
// core's (`curve/face/marks.rs`), and what a tool is given here comes from it.

struct CutTool {
    origin: vec3f, // the middle of the thickest limb the cut went through
    breadth: f32, // and its radius
    stroke: vec3f, // depth, spacing, the circle they bend along
    nicks: f32,
    way: vec2f, // how it lies on the face, as a cosine and a sine
    pivot: f32, // how far beside the middle that circle has its own
    turn: f32, // how far wood that stands high has turned, for each metre
    splay: f32, // and leans out, for each square metre
    seed: u32,
};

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

fn turned_about(v: vec3f, axis: vec3f, angle: f32) -> vec3f {
    return v * cos(angle) + cross(axis, v) * sin(angle) + axis * dot(axis, v) * (1.0 - cos(angle));
}

// Where wood that stands at `at`, `up` metres off the plane of the cut, grew.
fn tool_unspun(tool: CutTool, axis: vec3f, at: vec3f, up: f32) -> vec3f {
    let start = at - tool.origin;
    let along = axis * dot(start, axis);
    let high = max(up, 0.0);
    return tool.origin + along + turned_about(start - along, axis, -tool.turn * high) / (1.0 + tool.splay * high * high);
}

// What is `size` metres broad where a pixel spans `pixel`.
fn tool_kept(pixel: f32, size: f32) -> f32 {
    return 1.0 - smoothstep(0.3, 0.7, pixel / size);
}

// `at` is a place on the plane from the origin, along its two axes, and `past`
// says from which side the cut there came. What is finer than `pixel` is left
// out, so nothing flickers from afar.
fn tool_fine(tool: CutTool, at: vec2f, past: f32, pixel: f32) -> f32 {
    let q = vec2f(dot(at, tool.way), at.y * tool.way.x - at.x * tool.way.y);
    let r = tool.breadth;
    var h = 0.0;
    if (tool.stroke.x > 0.0) {
        let pivot = vec2f(mix(-1.0, 1.0, past) * (r + tool.stroke.z), tool.pivot);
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
        // The cut fibres stand up a little, more where the teeth were dull.
        h += 0.22 * bite * tool.stroke.x * tool_kept(pixel, 0.0018) * tool_noise(q * 1100.0, tool.seed + 2u);
    }
    // The nicks in a blade's edge draw fine lines the way it went.
    return h + tool.nicks * tool_kept(pixel, 0.0028) * tool_noise(vec2f(q.y * 700.0, q.x * 12.0), tool.seed + 3u);
}

// The same as a slope, along the plane's axes.
fn tool_slope(tool: CutTool, at: vec2f, past: f32, pixel: f32) -> vec2f {
    let reach = max(0.7 * pixel, 0.0003);
    let h = tool_fine(tool, at, past, pixel);
    return vec2f(tool_fine(tool, at + vec2f(reach, 0.0), past, pixel) - h,
        tool_fine(tool, at + vec2f(0.0, reach), past, pixel) - h) / reach;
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
