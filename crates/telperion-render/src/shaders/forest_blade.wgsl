// A floor plant's blades (`undergrowth/blades.rs`): grass, reeds, a fern's
// fronds and their leaflets. Each is a curve with a width along it and a fold
// across it, given by knots, and drawn by as many pieces as the eye can tell
// from the curve. A job is one bed: its
// `first_point` names the row of its first plant, its `tree_id` the row of its
// kind, its `first_seg` how strongly the wind bends them, for a blade has no
// segment, and its count is every plant's every blade.
// Bits of a bed's `first_point`: that it is one, and that the creek mirrors it.
const BLADE_JOB: u32 = 0x40000000u;
const CREEK_JOB: u32 = 0x80000000u;
// How far a drawn line may lie off its curve, in pixels at the view's middle.
// A pixel spans less towards the corners, where it comes to half of one.
const BLADE_ERROR: f32 = 0.35;
// The most the strongest gust bends a blade by `growth_push`
// (forest_undergrowth.wgsl): its second derivative by the wind's sway and the
// blade's height, along and across the wind, and down by the sway once more.
const SWAY_BEND: vec2f = vec2f(4.15, 4.5);
// And the most it carries a point there, by how far up its plant that is too.
const SWAY_PUSH: vec2f = vec2f(1.22, 0.58);
// The most pieces a count holds, four triangles each where a blade is folded.
const MOST_PIECES: f32 = f32((SEGMENT_TRIANGLES / 2u + 1u) / 2u);
// How many pixels a frond's pairs of leaflets stand apart when more of them
// begin to come; at twice that they have (`PAIR_PIXELS` in blades.rs).
const PAIR_PIXELS: f32 = 8.0;
// What a blade is of its plant; a leaflet's part tells its step too.
const WHOLE: u32 = 0u;
const MIDRIB: u32 = 1u;
const LEAFLET: u32 = 2u;

struct BladeKind {
    blades: u32,    // the row of its first
    count: u32,     // how many a plant has
    fade: vec2f,    // metres off at which a plant begins to shrink, and is gone
    reach: f32,     // how far a plant of scale one can be from its foot
    water: f32,     // the height of the water that mirrors it
    apart: f32,     // how far a frond's pairs stand from each other
    wide: f32,      // and how wide a leaflet is
}

struct Plant {
    foot: vec3f,
    scale: f32,
    turn: vec2f, // sine and cosine, as of its lean
    lean: vec2f,
    shade: f32,
    tint: f32,
    grown: f32,
}

struct Blade {
    knots: u32, // the row of its first
    count: u32, // three or more
    part: u32,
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
    return (job.first_point & BLADE_JOB) != 0u;
}

fn row_f(row: u32, word: u32) -> f32 {
    return bitcast<f32>(points[row * POINT_WORDS + word]);
}

fn blade_kind(row: u32) -> BladeKind {
    let at = row * POINT_WORDS;
    return BladeKind(points[at], points[at + 1u], vec2f(row_f(row, 2u), row_f(row, 3u)),
        row_f(row, 4u), row_f(row, 5u), row_f(row, 6u), row_f(row, 7u));
}

fn load_plant(job: CurveJob, i: u32, fade: vec2f) -> Plant {
    let row = extractBits(job.first_point, 0u, 30u) + i;
    var plant: Plant;
    plant.foot = vec3f(row_f(row, 0u), row_f(row, 1u), row_f(row, 2u));
    plant.scale = row_f(row, 3u);
    plant.turn = vec2f(sin(row_f(row, 4u)), cos(row_f(row, 4u)));
    plant.lean = vec2f(sin(row_f(row, 5u)), cos(row_f(row, 5u)));
    plant.shade = row_f(row, 6u);
    plant.tint = row_f(row, 7u);
    plant.grown = 1.0 - smoothstep(fade.x, fade.y, distance(plant.foot, cfg.eye.xyz));
    return plant;
}

// Whether the picture holds a ball, or its image in the creek does.
fn blade_in_view(job: CurveJob, water: f32, centre: vec3f, reach: f32) -> bool {
    let image = vec3f(centre.x, 2.0 * water - centre.y, centre.z);
    return in_view(centre, reach) || ((job.first_point & CREEK_JOB) != 0u && in_view(image, reach));
}

fn load_blade(row: u32) -> Blade {
    let at = row * POINT_WORDS;
    return Blade(points[at], points[at + 1u] & 0xFFu, points[at + 1u] >> 8u, row_f(row, 2u), row_f(row, 3u),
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

// A way of the plant's own shape as the plant stands, leant and turned.
fn plant_way(plant: Plant, v: vec3f) -> vec3f {
    let leant = vec3f(v.x * plant.lean.y + v.y * plant.lean.x, v.y * plant.lean.y - v.x * plant.lean.x, v.z);
    return rotate_y(leant, plant.turn.x, plant.turn.y);
}

// And a point of it from its foot, grown.
fn plant_place(plant: Plant, p: vec3f) -> vec3f {
    return plant_way(plant, p * plant.scale * vec3f(1.0, plant.grown, 1.0));
}

// How far a frond's leaflets have come. Far off a frond is one blade as wide as
// they reach. As its pairs come to stand apart every second one, as wide as two,
// grows out of the midrib along that blade, which then draws in to the midrib
// and leaves them standing; then grow the pairs between.
struct Come {
    steps: vec2f,
    wide: f32,  // how many times as wide as itself a leaflet is
    pixel: f32, // what a pixel spans at the plant, in its own metres
}

fn leaflets_come(kind: BladeKind, plant: Plant) -> Come {
    // One distance for the whole plant, that its parts agree.
    let near = max(distance(plant.foot, cfg.eye.xyz) - kind.reach * plant.scale, cfg.eye.w);
    let pixel = near / (plant.scale * cfg.forward.w);
    let steps = saturate(vec2f(2.0, 1.0) * kind.apart / (pixel * PAIR_PIXELS) - 1.0);
    let filled = kind.apart * (2.0 - steps.y);
    return Come(steps, max(filled / max(kind.wide, 1e-6), 1.0), pixel);
}

// What is drawn of a blade: how long and how wide of its own, how much of the
// way from its leaflets to its midrib, and the least that is wide on either
// side, that no leaflet hangs in the air.
struct Shown {
    long: f32,
    wide: f32,
    bare: f32,
    least: f32,
}

fn blade_shown(blade: Blade, kind: BladeKind, plant: Plant) -> Shown {
    if (blade.part == WHOLE) { return Shown(1.0, 1.0, 0.0, 0.0); }
    let come = leaflets_come(kind, plant);
    if (blade.part == MIDRIB) { return Shown(1.0, 1.0, saturate(2.0 * come.steps.x - 1.0), 0.5 * come.pixel); }
    let long = select(come.steps.y, saturate(2.0 * come.steps.x), blade.part == LEAFLET);
    return Shown(long, come.wide * long, 0.0, 0.0);
}

fn shown_at(blade: Blade, shown: Shown, t: f32) -> Knot {
    var knot = blade_at(blade, t);
    if (blade.part == WHOLE) { return knot; }
    if (blade.part == MIDRIB) {
        // It closes on its tip, where a new point leaves it.
        let radius = max(row_f(blade.knots, 7u) * (1.0 - t), shown.least * min(8.0 - 8.0 * t, 1.0));
        knot.half = mix(knot.half, radius, shown.bare);
        return knot;
    }
    let root = load_knot(blade, 0u).at;
    knot.at = mix(root, knot.at, shown.long);
    knot.half *= shown.wide;
    return knot;
}

// How a blade is drawn: by pieces of one length, `asked` to its whole, a last
// short one closing on the tip, and by how much of its fold. As the eye nears
// its points slide down the curve and a new one leaves the tip.
struct BladeCut {
    asked: f32,
    pieces: u32,
    fold: f32,
}

fn cut_blade(job: CurveJob, blade: Blade, shown: Shown, plant: Plant, water: f32) -> BladeCut {
    if (shown.long <= 0.0) { return BladeCut(0.0, 0u, 0.0); }
    let foot = plant.foot + plant_place(plant, load_knot(blade, 0u).at);
    let tip = plant_place(plant, load_knot(blade, blade.count - 1u).at);
    let way = plant.foot + tip - foot;
    // How far the wind lays the tip over, a share of its height.
    let sway = bitcast<f32>(job.first_seg);
    // The half metre `in_view` adds is room for the wind.
    if (!blade_in_view(job, water, foot + 0.5 * way, length(way))) { return BladeCut(0.0, 0u, 0.0); }
    // The curve lies no nearer than the lines between its knots, less its most
    // bend over one of them and what the wind may carry it.
    let spans = f32(blade.count - 1u);
    let push = sway * length(SWAY_PUSH * vec2f(1.0, sway));
    var away = 1e9;
    var here = foot;
    var top = 0.0;
    for (var k = 1u; k < blade.count; k++) {
        let to = plant.foot + plant_place(plant, load_knot(blade, k).at);
        let line = to - here;
        let near = saturate(dot(cfg.eye.xyz - here, line) / max(dot(line, line), 1e-9));
        let rise = mix(blade.rise.x, blade.rise.y, f32(k) / spans);
        let high = max(abs(here.y - plant.foot.y), abs(to.y - plant.foot.y));
        top = max(top, high);
        away = min(away, distance(here + line * near, cfg.eye.xyz) - push * rise * high);
        here = to;
    }
    away -= plant.scale * blade.bend / (8.0 * spans * spans);
    let metre = cfg.forward.w / max(away, cfg.eye.w);
    let pixels = plant.scale * metre;
    let part = blade.rise.y - blade.rise.x;
    // The wind may bend it the way it bends.
    let bend = blade.bend * max(shown.long, shown.wide) * pixels
        + sway * length(SWAY_BEND * vec2f(1.0, sway)) * part * part * top * metre;
    let asked = clamp(sqrt(bend / (8.0 * BLADE_ERROR)), 1.0, MOST_PIECES);
    let deep = blade.fold * shown_at(blade, shown, 0.5).half * pixels;
    return BladeCut(asked, u32(ceil(asked)), saturate(deep - 1.0));
}

fn count_blade(job: CurveJob, i: u32) -> u32 {
    let kind = blade_kind(job.tree_id);
    let plant = load_plant(job, i / kind.count, kind.fade);
    if (plant.grown <= 0.0) { return 0u; }
    if (!blade_in_view(job, kind.water, plant.foot, kind.reach * plant.scale)) { return 0u; }
    let blade = load_blade(kind.blades + i % kind.count);
    let cut = cut_blade(job, blade, blade_shown(blade, kind, plant), plant, kind.water);
    if (cut.pieces == 0u) { return 0u; }
    let across = select(2u, 3u, cut.fold > 0.0);
    let triangles = (2u * cut.pieces - 1u) * (across - 1u);
    return (across * cut.pieces + 1u) | (triangles << 16u);
}

fn write_blade(at: u32, plant: Plant, p: vec3f, normal: vec3f, rise: f32, hint: f32) {
    let n = normalize(plant_way(plant, normal));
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
    let shown = blade_shown(blade, kind, plant);
    let cut = cut_blade(job, blade, shown, plant, kind.water);
    let across = select(2u, 3u, cut.fold > 0.0);
    let n = cut.pieces;
    for (var k = emit_lane; k <= n; k += emit_lanes) {
        let t = min(f32(k) / cut.asked, 1.0);
        let here = shown_at(blade, shown, t);
        let step = 0.5 / cut.asked;
        let way = shown_at(blade, shown, t + step).at - shown_at(blade, shown, t - step).at;
        let side = normalize(here.side);
        let up = normalize(cross(side, way));
        // The wind bends as much of a leaflet as has come.
        let rise = mix(blade.rise.x, blade.rise.y, t * shown.long);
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
