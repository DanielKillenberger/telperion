// A floor plant's blades (`undergrowth/blades.rs`): grass, reeds. Each is a
// curve with a width along it and a fold across it, given by knots, and drawn
// by as many pieces as the eye can tell from the curve. A job is one bed: its
// `first_point` names the row of its first plant, its `tree_id` the row of its
// kind, its `first_seg` how strongly the wind bends them, for a blade has no
// segment, and its count is every plant's every blade.
// The top two bits of a bed's `first_point`.
const BLADE_JOB: u32 = 1u;
// How far a drawn line may lie off its curve, in pixels at the view's middle.
// A pixel spans less towards the corners, where it comes to half of one.
const BLADE_ERROR: f32 = 0.35;
const BLADE_PIECES: u32 = 64u;
// The second derivative of `growth_push` (forest_undergrowth.wgsl) up a blade
// at the strongest gust, by its height and the wind's sway.
const SWAY_BEND: f32 = 3.9;

struct BladeKind {
    blades: u32,    // the row of its first
    count: u32,     // how many a plant has
    fade: vec2f,    // metres off at which a plant begins to shrink, and is gone
    reach: f32,     // how far a plant of scale one can be from its foot
    mirrored: bool, // drawn in the creek too, whose eye sees others
}

struct Plant {
    foot: vec3f,
    scale: f32,
    turn: vec2f, // sine and cosine
    lean: f32,
    shade: f32,
    tint: f32,
    grown: f32,
}

struct Blade {
    knots: u32, // the row of its first
    count: u32, // three or more
    bend: f32,  // the greatest second derivative of its lines
    fold: f32,  // how deep, over half its width
    rise: vec2f,
    hint: vec2f,
}

// Where a blade is at a share of its way.
struct Knot {
    at: vec3f,
    half: f32,
    side: vec3f,
}

fn is_blade_job(job: CurveJob) -> bool {
    return (job.first_point >> 30u) == BLADE_JOB;
}

fn row_f(row: u32, word: u32) -> f32 {
    return bitcast<f32>(points[row * POINT_WORDS + word]);
}

fn blade_kind(row: u32) -> BladeKind {
    let at = row * POINT_WORDS;
    return BladeKind(points[at], points[at + 1u], vec2f(row_f(row, 2u), row_f(row, 3u)),
        row_f(row, 4u), points[at + 5u] != 0u);
}

fn load_plant(job: CurveJob, i: u32, fade: vec2f) -> Plant {
    let row = extractBits(job.first_point, 0u, 30u) + i;
    var plant: Plant;
    plant.foot = vec3f(row_f(row, 0u), row_f(row, 1u), row_f(row, 2u));
    plant.scale = row_f(row, 3u);
    plant.turn = vec2f(sin(row_f(row, 4u)), cos(row_f(row, 4u)));
    plant.lean = row_f(row, 5u);
    plant.shade = row_f(row, 6u);
    plant.tint = row_f(row, 7u);
    plant.grown = 1.0 - smoothstep(fade.x, fade.y, distance(plant.foot, cfg.eye.xyz));
    return plant;
}

fn load_blade(row: u32) -> Blade {
    let at = row * POINT_WORDS;
    return Blade(points[at], points[at + 1u], row_f(row, 2u), row_f(row, 3u),
        vec2f(row_f(row, 4u), row_f(row, 5u)), vec2f(row_f(row, 6u), row_f(row, 7u)));
}

fn load_knot(blade: Blade, i: u32) -> Knot {
    let row = blade.knots + i;
    return Knot(vec3f(row_f(row, 0u), row_f(row, 1u), row_f(row, 2u)), row_f(row, 3u),
        vec3f(row_f(row, 4u), row_f(row, 5u), row_f(row, 6u)));
}

// The knot past the end `a` of a line whose next are `b` and `c`: it bends on
// as it came.
fn past_end(a: Knot, b: Knot, c: Knot) -> Knot {
    return Knot(3.0 * (a.at - b.at) + c.at, 3.0 * (a.half - b.half) + c.half,
        3.0 * (a.side - b.side) + c.side);
}

// The curve through the knots at `t`, 0 to 1: `Blade::at` in blades.rs.
fn blade_at(blade: Blade, t: f32) -> Knot {
    let last = blade.count - 1u;
    let way = clamp(t, 0.0, 1.0) * f32(last);
    let i = min(u32(way), last - 1u);
    let u = way - f32(i);
    let a = load_knot(blade, i);
    let b = load_knot(blade, i + 1u);
    var before: Knot;
    var after: Knot;
    if (i > 0u) { before = load_knot(blade, i - 1u); } else { before = past_end(a, b, load_knot(blade, 2u)); }
    if (i + 1u < last) { after = load_knot(blade, i + 2u); } else { after = past_end(b, a, before); }
    let w = vec4f(((2.0 - u) * u - 1.0) * u, (3.0 * u - 5.0) * u * u + 2.0,
        ((4.0 - 3.0 * u) * u + 1.0) * u, (u - 1.0) * u * u) * 0.5;
    return Knot(before.at * w.x + a.at * w.y + b.at * w.z + after.at * w.w,
        max(dot(vec4f(before.half, a.half, b.half, after.half), w), 0.0),
        before.side * w.x + a.side * w.y + b.side * w.z + after.side * w.w);
}

// A point of the plant's own shape where it stands, from its foot: grown,
// leant and turned.
fn plant_place(plant: Plant, p: vec3f) -> vec3f {
    var at = p * plant.scale;
    at.y *= plant.grown;
    at.x += plant.lean * max(at.y, 0.0);
    return rotate_y(at, plant.turn.x, plant.turn.y);
}

// How a blade is drawn: by pieces of one length, `asked` to its whole, a last
// short one closing on the tip, and by how much of its fold. As the eye nears
// its points slide down the curve and a new one leaves the tip.
struct BladeCut {
    asked: f32,
    pieces: u32,
    fold: f32,
}

// `sway` is how far the wind lays the tip over, a share of its height.
fn cut_blade(blade: Blade, plant: Plant, sway: f32) -> BladeCut {
    let foot = plant.foot + plant_place(plant, load_knot(blade, 0u).at);
    let tip = plant_place(plant, load_knot(blade, blade.count - 1u).at);
    let way = plant.foot + tip - foot;
    let near = saturate(dot(cfg.eye.xyz - foot, way) / max(dot(way, way), 1e-9));
    let metre = endpoint_r_px(foot + way * near, 1.0);
    let pixels = plant.scale * metre;
    let part = blade.rise.y - blade.rise.x;
    // A blade bends down and outward, the wind across that.
    let bend = length(vec2f(blade.bend * pixels,
        SWAY_BEND * sway * part * part * max(tip.y, 0.0) * metre));
    let asked = clamp(sqrt(bend / (8.0 * BLADE_ERROR)), 1.0, f32(BLADE_PIECES));
    let deep = blade.fold * load_knot(blade, 0u).half * pixels;
    return BladeCut(asked, u32(ceil(asked)), saturate(deep - 1.0));
}

fn count_blade(job: CurveJob, i: u32) -> u32 {
    let kind = blade_kind(job.tree_id);
    let plant = load_plant(job, i / kind.count, kind.fade);
    if (plant.grown <= 0.0) { return 0u; }
    if (!kind.mirrored && !in_view(plant.foot, kind.reach * plant.scale)) { return 0u; }
    let cut = cut_blade(load_blade(kind.blades + i % kind.count), plant, bitcast<f32>(job.first_seg));
    let across = select(2u, 3u, cut.fold > 0.0);
    let triangles = (2u * cut.pieces - 1u) * (across - 1u);
    return (across * cut.pieces + 1u) | (triangles << 16u);
}

fn write_blade(at: u32, plant: Plant, p: vec3f, normal: vec3f, rise: f32, hint: f32) {
    // The inverse transpose of the lean.
    let upright = vec3f(normal.x, normal.y - normal.x * plant.lean, normal.z);
    let n = normalize(rotate_y(upright, plant.turn.x, plant.turn.y));
    // On the octahedron, the lower half folded out.
    var flat = n.xz / (abs(n.x) + abs(n.y) + abs(n.z));
    if (n.y < 0.0) { flat = (1.0 - abs(flat.yx)) * select(vec2f(-1.0), vec2f(1.0), flat >= vec2f(0.0)); }
    let place = plant_place(plant, p);
    let b = at * VERTEX_FLOATS;
    out_vertices[b] = place.x;
    out_vertices[b + 1u] = place.y;
    out_vertices[b + 2u] = place.z;
    out_vertices[b + 3u] = plant.foot.x;
    out_vertices[b + 4u] = plant.foot.y;
    out_vertices[b + 5u] = plant.foot.z;
    out_vertices[b + 6u] = flat.x;
    out_vertices[b + 7u] = flat.y;
    out_vertices[b + 8u] = rise;
    out_vertices[b + 9u] = hint;
    // Two numbers of 0 to 1 in one: the ground's shade in 1024ths, and the tint.
    out_vertices[b + 10u] = floor(saturate(plant.shade) * 1023.0) + 0.999 * saturate(plant.tint);
}

fn emit_blade(job: CurveJob, i: u32, v_dst: u32, i_dst: u32) {
    let kind = blade_kind(job.tree_id);
    let plant = load_plant(job, i / kind.count, kind.fade);
    let blade = load_blade(kind.blades + i % kind.count);
    let cut = cut_blade(blade, plant, bitcast<f32>(job.first_seg));
    let across = select(2u, 3u, cut.fold > 0.0);
    let n = cut.pieces;
    for (var k = emit_lane; k <= n; k += emit_lanes) {
        let t = min(f32(k) / cut.asked, 1.0);
        let here = blade_at(blade, t);
        let step = 0.5 / cut.asked;
        let way = blade_at(blade, t + step).at - blade_at(blade, t - step).at;
        let side = normalize(here.side);
        let up = normalize(cross(side, way));
        let rise = mix(blade.rise.x, blade.rise.y, t);
        let hint = mix(blade.hint.x, blade.hint.y, t);
        let row = v_dst + across * k;
        if (k == n) {
            write_blade(row, plant, here.at, up, rise, hint);
            continue;
        }
        // The keel lies under the edges, whose faces lean to it.
        let deep = blade.fold * cut.fold;
        for (var c = 0u; c < across; c++) {
            let out = 2.0 * f32(c) / f32(across - 1u) - 1.0;
            let keel = select(0.0, deep * here.half, across == 3u && c == 1u);
            write_blade(row + c, plant, here.at + side * (out * here.half) - up * keel,
                normalize(up - side * (out * deep)), rise, hint);
        }
        let next = row + across;
        for (var c = 0u; c + 1u < across; c++) {
            // The last piece closes on the tip.
            let each = select(6u, 3u, k + 1u == n);
            let at = i_dst + 6u * k * (across - 1u) + each * c;
            out_indices[at] = row + c;
            out_indices[at + 1u] = row + c + 1u;
            out_indices[at + 2u] = next + select(c, 0u, k + 1u == n);
            if (k + 1u == n) { continue; }
            out_indices[at + 3u] = row + c + 1u;
            out_indices[at + 4u] = next + c + 1u;
            out_indices[at + 5u] = next + c;
        }
    }
}
