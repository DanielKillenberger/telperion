// The wood inside a limb, at any point of it. It is laid out once, in the limb:
// by how far a point is from the pith, which year grew there, and where it lies
// along the grain. What a surface shows follows from the way it goes through.
// Across the grain its years are rings and its fibres dots; along it the same
// years are lines and the same fibres streaks. No surface has a case of its own.
//
// The includer says how the years are kept: `timber_edge(k)` is the outer edge
// of the year `k`, in metres.

struct Timber {
    centre: vec3f, // a point of the limb's middle
    radius: f32, // the limb's, there
    axis: vec3f, // the way it ran
    taper: f32, // metres it thins in one
    rings: u32, // where its years start
    sawn: u32, // the years it had
    count: u32, // and those with what grew since
    heartwood: f32,
    seed: f32,
    sap: vec4f, // colour, latewood's darkness
    heart: vec4f, // colour, latewood's share of a year
    bast: vec4f, // colour, the bark's share of the radius
    grain: vec4f, // earlywood pores, rays, the pith's radius
};

// The share of a year its earlywood's pores stand in.
const TIMBER_PORES: f32 = 0.3;

fn timber_dice(cell: vec3f) -> f32 {
    var h = bitcast<vec3u>(vec3i(cell));
    h = h * 1664525u + 1013904223u;
    h.x += h.y * h.z; h.y += h.z * h.x; h.z += h.x * h.y;
    h = h ^ (h >> vec3u(16u));
    h.x += h.y * h.z;
    return f32(h.x >> 8u) / 16777216.0;
}

// Noise in the wood itself, between a half below and a half above nothing.
fn timber_noise(p: vec3f) -> f32 {
    let c = floor(p);
    let f = p - c;
    let w = f * f * (3.0 - 2.0 * f);
    var sum = 0.0;
    for (var k = 0; k < 8; k++) {
        let o = vec3f(f32(k & 1), f32((k >> 1) & 1), f32(k >> 2));
        let share = mix(1.0 - w, w, o);
        sum += share.x * share.y * share.z * timber_dice(c + o);
    }
    return sum - 0.5;
}

// Dark latewood and open earlywood pores summed from the pith to `r`. Their
// shares of a year do not vary, so what whole years hold is their width times a
// constant, and only the year at `r` is looked up.
fn timber_summed(wood: Timber, r: f32, late: f32) -> vec2f {
    var lo = 0u;
    var hi = wood.sawn;
    while (lo < hi) {
        let mid = (lo + hi) >> 1u;
        if (timber_edge(wood.rings + mid) <= r) { lo = mid + 1u; } else { hi = mid; }
    }
    var inner = 0.0;
    if (lo > 0u) { inner = timber_edge(wood.rings + lo - 1u); }
    if (lo >= wood.sawn) { return inner * vec2f(late / 3.0, TIMBER_PORES); }
    let width = max(timber_edge(wood.rings + lo) - inner, 1e-7);
    let t = saturate((r - inner) / width);
    let x = max(t - (1.0 - late), 0.0) / late;
    return inner * vec2f(late / 3.0, TIMBER_PORES)
        + width * vec2f(late * x * x * x / 3.0, min(t, TIMBER_PORES));
}

// Rays: thin upright sheets from the pith out. Every doubling of the girth sets
// new ones between the old, so they stand about as far apart all the way.
fn timber_rays(wood: Timber, circle: vec2f, away: f32, along: f32, across: f32, down: f32) -> f32 {
    let turn = atan2(circle.y, circle.x) / 6.2831853 + 0.5;
    let girth = log2(max(away, 1e-4) / 0.0025);
    var rays = 0.0;
    for (var k = 0; k < 3; k++) {
        let level = floor(girth) - f32(k);
        let spokes = 3.0 * exp2(clamp(level, 2.0, 9.0));
        let s = turn * spokes;
        let spoke = floor(s) + spokes * 7.0;
        // A sheet is a hand's breadth tall at most and the next stands beside it.
        let reach = 0.03;
        let stack = along / reach + 7.0 * timber_dice(vec3f(spoke, 3.0, wood.seed));
        let dice = timber_dice(vec3f(spoke, floor(stack), wood.seed + 1.0));
        let wide = 0.00012 + 0.00016 * fract(dice * 17.0);
        let off = abs(fract(s) - 0.25 - 0.5 * dice) * away * 6.2831853 / spokes;
        let seen = saturate((wide + 0.5 * across - off) / across) * min(1.0, 2.0 * wide / across);
        let end = 0.5 * abs(fract(stack) - 0.5) * 2.0;
        let tall = 1.0 - smoothstep(0.38, 0.5, end) * bark_pass(down / reach);
        rays = max(rays, seen * tall * smoothstep(0.0, 0.35, girth - level) * step(0.3, fract(dice * 29.0)));
    }
    return rays;
}

// What wood shows at `at`, on a surface that looks along `normal`, where a
// pixel spans `dx` and `dy`. `outline` is how far the limb's own form reaches
// that way and `lift` what the bark's ridges add; `bark` is the bark's colour.
fn timber(wood: Timber, at: vec3f, normal: vec3f, dx: vec3f, dy: vec3f,
    outline: f32, lift: f32, bark: vec3f) -> vec3f {
    let start = at - wood.centre;
    let along = dot(start, wood.axis);
    let radial = start - wood.axis * along;
    let smooth_away = max(length(radial), 1e-6);
    let away = smooth_away + lift * smoothstep(0.85, 1.0, smooth_away / outline);
    let way = radial / smooth_away;
    let axes = tool_axes(wood.axis);
    let circle = way * axes;
    let round = cross(wood.axis, way);
    // A pixel's span away from the pith, round it and along the grain.
    let span = max(vec3f(abs(dot(dx, way)) + abs(dot(dy, way)),
        abs(dot(dx, round)) + abs(dot(dy, round)),
        abs(dot(dx, wood.axis)) + abs(dot(dy, wood.axis))), vec3f(1e-6));
    let across = max(span.x, span.y);
    // One where the surface cuts the fibres off, zero where it runs with them.
    let ends = abs(dot(normal, wood.axis));

    let place = vec3f(circle * away, along);
    // In a loop the noise is compiled once.
    var asked = array(
        place * vec3f(1700.0, 1700.0, 70.0), // single fibres
        place * vec3f(420.0, 420.0, 11.0), // bundles of them
        vec3f(circle * (2.1 + 1.4 * away / wood.radius), along * 5.0) + wood.seed, // the years' sway
        place * vec3f(46.0, 46.0, 6.0) - wood.seed, // and their buckling
        place * vec3f(9.0, 9.0, 3.0) + 3.0 * wood.seed, // damp and dry
        place * vec3f(150.0, 150.0, 5.0) + wood.seed);
    var kept = array(bark_pass(max(across * 850.0, span.z * 35.0)), bark_pass(max(across * 210.0, span.z * 6.0)),
        1.0, bark_pass(across * 23.0), 1.0, bark_pass(across * 75.0));
    var drawn: array<f32, 6>;
    for (var k = 0; k < 6; k++) { drawn[k] = timber_noise(asked[k]) * kept[k]; }

    let rim = 1.0 - wood.bast.w;
    let rho = away / outline;
    let within = saturate(rho / rim);
    let even = grown_share(circle * within, wood.seed);
    let free = even * (1.0 - even);
    let share = saturate(even + 0.20 * drawn[2] * free + (0.004 * drawn[3] + 0.0012 * drawn[5]) / wood.radius * min(8.0 * free, 1.0));
    let last = timber_edge(wood.rings + wood.count - 1u);
    // Years lie as cones: a limb thinner here has fewer of them to its bark.
    let r = clamp(share * last + wood.taper * along * share, 0.0, last);
    // Over a little more than the pixel: years stand closer on the pith's side.
    let h = max(0.72 * span.x * last / (rim * outline), 1e-6);

    let late = max(wood.heart.w, 0.02);
    let lo = max(r - h, 0.0);
    let bands = (timber_summed(wood, r + h, late) - timber_summed(wood, lo, late)) / (r + h - lo);
    let heart = wood.heartwood * (1.0 + 0.24 * drawn[2] + 0.10 * drawn[4]) + 0.005 * drawn[3];
    let core = (1.0 - smoothstep(heart * 0.92 - h, heart * 1.03 + h, r)) * step(1e-5, wood.heartwood);
    var out = mix(wood.sap.rgb, wood.heart.rgb, core);
    // No two years are equally dark.
    out *= mix(vec3f(1.0), vec3f(0.56, 0.40, 0.27), saturate(wood.sap.w * bands.x * (1.35 + 1.2 * drawn[3])));
    let hole = mix(0.5, smoothstep(-0.14, 0.16, drawn[0] + 0.6 * drawn[1]), kept[0]);
    out *= 1.0 - 0.8 * wood.grain.x * bands.y * hole;
    let rays = timber_rays(wood, circle, away, along, span.y, span.z);
    out *= mix(vec3f(1.0), vec3f(1.22, 1.25, 1.30), wood.grain.y * rays * step(wood.grain.z, r));
    out *= mix(vec3f(1.0), vec3f(0.55, 0.42, 0.33), 0.8 * (1.0 - smoothstep(wood.grain.z - h, wood.grain.z + h, r)));
    // Fibres cut across drink the light, and side by side they give it back.
    out *= mix(1.10, 1.0, ends) + mix(0.34, 0.20, ends) * drawn[0] + mix(0.22, 0.10, ends) * drawn[1];
    out *= vec3f(1.0) + vec3f(0.24, 0.34, 0.46) * drawn[4];
    // It opens from the pith as it dries, along a ray or two.
    for (var k = 0; k < 3; k++) {
        let split = vec2f(timber_dice(vec3f(f32(k), 21.0, wood.seed)), timber_dice(vec3f(f32(k), 22.0, wood.seed)));
        let toward = 6.2831853 * split.x + 5.0 * drawn[3] * within;
        let to = vec2f(cos(toward), sin(toward));
        let run = dot(circle, to) * within;
        let long = 0.26 * split.y * split.y;
        let half = 0.0005 * (1.0 - saturate(run / max(long, 1e-3)));
        let beside = abs(circle.x * to.y - circle.y * to.x) * away;
        out *= 1.0 - 0.8 * step(0.0, run) * saturate((half + 0.5 * across - beside) / across) * min(1.0, 2.0 * half / across);
    }

    // The bark: living bast inside, the outer bark's own colour at the edge.
    let depth = (rho - rim) / max(wood.bast.w, 1e-4) + 0.5 * drawn[0] + 0.7 * drawn[5];
    let pixel = span.x / outline;
    let soft = pixel / max(wood.bast.w, 1e-4);
    let crust = mix(wood.bast.rgb * (0.86 + 0.6 * drawn[0] + 0.5 * drawn[5]), bark * (0.62 + 0.7 * drawn[5] + 0.5 * drawn[3]), smoothstep(0.12 - soft, 0.55 + soft, depth));
    let seam = (1.0 - smoothstep(0.0, 0.0007 + across, abs(rho - rim) * wood.radius)) * min(1.0, 0.0007 / across);
    let skin = mix(out, crust, smoothstep(rim - 0.5 * pixel, rim + 0.5 * pixel, rho)) * (1.0 - 0.45 * seam);

    // What the limb has gained since it was cut closes in from the edge.
    let gained = last - timber_edge(wood.rings + wood.sawn - 1u);
    let open = last - 2.0 * gained;
    let lip = saturate((r - open) / max(2.0 * gained, 1e-6));
    let young = mix(wood.bast.rgb, bark, smoothstep(0.1, 0.7, lip)) * (0.55 + 0.45 * smoothstep(0.0, 0.2, lip));
    return mix(skin, young, smoothstep(0.0, h, r - open) * step(1e-6, gained));
}
