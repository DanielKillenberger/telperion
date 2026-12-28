// Bark that is a stack of thin layers: it sheds from the faces between its
// fissures, and a fissure cuts through the stack. The map holds the fissures
// alone (`bark_bake.wgsl::fissures`); the layers and the flakes are drawn here,
// from the tree's rows, over the map and the shedding of `exfoliation.wgsl`.

// How thick a layer is, in metres, and how many of them one unit of the map's
// height cuts through.
const LAYER: f32 = 0.002;
const STACK: f32 = 22.0;
// How deep that is where the count holds: thinner bark has fewer layers to cut.
const DEEP: f32 = 0.036;

// Two noises for one hash, each like `peel_noise`.
fn twin_noise(p: vec2f) -> vec2f {
    let c = vec2i(floor(p));
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let x = bitcast<vec4u>(c.x + vec4i(0, 1, 0, 1));
    let y = bitcast<vec4u>(c.y + vec4i(0, 0, 1, 1));
    var h = x * 0x9e3779b9u + y * 0x85ebca6bu + 0x68bc21ebu;
    h = (h ^ (h >> vec4u(16u))) * 0x7feb352du;
    h = (h ^ (h >> vec4u(15u))) * 0x846ca68bu;
    h ^= h >> vec4u(16u);
    let weight = vec4f((1.0 - w.x) * (1.0 - w.y), w.x * (1.0 - w.y), (1.0 - w.x) * w.y, w.x * w.y);
    return vec2f(dot(vec4f(h & vec4u(4095u)), weight), dot(vec4f(h >> vec4u(20u)), weight)) / 4096.0 - 0.5;
}

// `peel_strands`, two for the price of one.
fn twin_strands(p: vec3f, rate: vec2f, pixel: vec2f) -> vec2f {
    let keep = bark_pass(max(pixel.x * rate.x, pixel.y * rate.y));
    if (keep <= 0.0) { return vec2f(0.0); }
    let q = p * rate.xxy;
    return 0.72 * keep * (twin_noise(q.xz) + twin_noise(-q.yz));
}

// Grain on the stem's surface: each projection counts by how squarely it meets
// the bark (`squarely`), so neither draws out into threads.
fn face_grain(p: vec3f, rate: vec2f, square: vec2f, pixel: vec2f) -> vec2f {
    let keep = bark_pass(max(pixel.x * rate.x, pixel.y * rate.y));
    if (keep <= 0.0) { return vec2f(0.0); }
    let q = p * rate.xxy;
    return 1.4 * keep * (square.x * twin_noise(q.xz) + square.y * twin_noise(-q.yz));
}

fn squarely(tangent: vec2f) -> vec2f {
    let w = tangent * tangent * tangent * tangent;
    return w / (w.x + w.y);
}

struct Wall { slope: vec2f, shade: f32, tone: f32, face: f32, under: f32 }

// A fissure cuts through the stack the scales lie in, so its wall is the edges
// of the layers, one step under another. `depth` is how many layers down the
// valley stands here and `fall` how that grows by the metre, round and along.
// Every edge wanders by itself, slowly along the stem: where two draw together
// a layer runs out in a sliver. `light` is the sun on the surface, per unit of
// its height over it.
fn cut_layers(depth: f32, fall: vec2f, rest: vec3f, square: vec2f, foot: vec2f, light: vec2f, seed: f32) -> Wall {
    let px = max(foot.x, foot.y);
    let slant = length(fall);
    let steep = max(slant, 60.0);
    let down = fall / steep;
    let start = max(floor(depth) - 2.0, 0.0);
    let bevel = max(0.0011, 2.0 * px);
    var out = Wall(vec2f(0.0), 0.0, 0.0, 1.0, 0.0);
    var layer = start;
    if (start > 0.0) { out.face = 0.0; }
    // Little light gets down to a fissure's floor.
    out.shade = smoothstep(3.0, 7.0, depth) * (1.0 - smoothstep(100.0, 500.0, slant));
    for (var i = 0; i < 5; i++) {
        let k = start + f32(i);
        // Past the deepest that any edge can wander no layer ends here.
        if (depth - k < -1.9) { break; }
        let own = rest + (k + seed) * vec3f(1.31, 2.17, 0.73);
        let wander = 1.9 * face_grain(own, vec2f(48.0, 9.0), square, foot).x
            + dot(face_grain(own, vec2f(150.0, 38.0), square, foot), vec2f(1.0, 0.45));
        // The outermost layer ends at the valley, never out on the open face.
        // Where the valley lies level no edge wanders into being.
        let loose = select(1.0, 0.35, k == 0.0) * smoothstep(0.0, 160.0, slant);
        // Metres below this layer's edge, on the way down. The wander itself
        // rises by about 150 layers a metre, so the edge lies that much nearer.
        let past = (depth - k - 0.5 - loose * wander) / length(vec2f(steep, 150.0 * loose));
        let under = saturate(past / px + 0.5);
        if (past > 0.0) { layer = max(layer, k + 1.0); }
        if (k == 0.0) { out.face = 1.0 - under; }
        if (past <= 0.0) {
            // The edge itself, a rounded step, on the layer that ends there.
            let t = saturate(-past / bevel);
            out.slope -= down * LAYER * 1.5 * (1.0 - t * t) / bevel;
        } else {
            // Its shadow, only where the sun stands behind it.
            let thrown = max(-LAYER * dot(light, down), 0.0006);
            // Under two pixels it stays as wide and grows paler.
            let wide = max(thrown, 2.2 * px);
            let far = saturate(past / wide);
            out.shade = max(out.shade, (1.0 - far * far) * thrown / wide);
        }
    }
    let own = rest + (layer + seed) * vec3f(1.31, 2.17, 0.73);
    out.under = layer;
    // The torn face of a layer is drawn out in fibres along the stem. One that
    // lies level was never torn.
    let torn = (1.0 - out.face) * smoothstep(0.0, 250.0, slant);
    let fibre = face_grain(own, vec2f(420.0, 60.0), square, foot);
    let slab = face_grain(own, vec2f(170.0, 26.0), square, foot);
    out.slope += torn * vec2f(0.75 * fibre.x + 0.45 * slab.x, 0.3 * fibre.y);
    out.tone = 1.2 * (peel_key(vec3f(layer, seed * 4096.0, 3.0)).x - 0.5)
        + 1.6 * face_grain(own, vec2f(30.0, 7.0), square, foot).x + 0.8 * torn * fibre.x;
    return out;
}

struct Flakes { pigment: vec3f, slope: vec2f, line: f32, tone: f32 }

// How fresh a scale is that lies `rank` of the way up the pile: most weathered
// alike, the fresh ones together in parts of the trunk. The more a bark sheds
// the more of it is fresh.
fn flake_fresh(place: vec3f, rank: f32, own: f32, share: f32) -> f32 {
    let region = peel_strands(place, vec2f(8.0, 5.0), vec2f(0.0)) + 0.4 * peel_strands(place, vec2f(19.0, 13.0), vec2f(0.0));
    let rare = mix(0.35, 0.02, smoothstep(0.1, 0.8, share));
    return smoothstep(rare, rare + 0.24, region + 0.40 * (0.5 - rank) + 0.12 * own);
}

// The flakes on a face: round scales that lie over one another, each as high
// as it is old. The youngest have gone, and where every scale has gone the
// skin under them shows. A scale's rim is one step down to what lies beneath,
// and the step keeps a thin line of shade.
fn shed_flakes(rest: vec3f, tangent: vec2f, foot: vec2f, old: vec3f, rows: array<vec4f, 4>) -> Flakes {
    let share = rows[1].w;
    let size = rows[3].x;
    let span = size * vec3f(1.0, 1.0, 1.0 + 0.5 * rows[3].y);
    let px = max(foot.x, foot.y);
    // Scales under a pixel leave their mean.
    let keep = bark_pass(px / (0.25 * size));
    var top = -1.0;
    var own = vec2f(0.5);
    var site = rest;
    var out = Flakes(old, vec2f(0.0), 0.0, 0.0);
    if (keep > 0.0) {
        let near = foot / size;
        let q = rest / span;
        let wander = twin_strands(q, vec2f(1.7), near);
        let warp = 0.80 * wander + 0.20 * twin_strands(q, vec2f(3.4), near) + 0.07 * twin_strands(q, vec2f(7.0), near);
        let p = q + vec3f(tangent * warp.x, warp.y);
        let base = vec3i(floor(p));
        let reach = max(0.0055, px) / size;
        var inside = 0.0;
        var outward = vec3f(0.0);
        // The last rims met whose line of shade reaches here: their scales'
        // ages and how far off they are.
        var ages = vec4f(-1.0);
        var gaps = vec4f(reach);
        site = p;
        for (var i = 0; i < 27; i++) {
            let id = vec3f(base + vec3i(i % 3, (i / 3) % 3, i / 9) - 1);
            let key = peel_key(id);
            let age = peel_age(key);
            if (age < share) { continue; }
            let more = peel_key(id + vec3f(101.0, 57.0, 211.0));
            let at = id + vec3f(key, more.x);
            let r = mix(0.45, 0.98, more.y);
            let away = p - at;
            let far = length(away);
            if (far >= r + reach) { continue; }
            if (far >= r) {
                ages = vec4f(age, ages.xyz);
                gaps = vec4f(far - r, gaps.xyz);
            } else if (age > top) {
                top = age;
                inside = r - far;
                outward = away / max(far, 1e-4);
                own = key;
                site = at;
            }
        }
        site *= span;
        // The nearest of the scales that lie above this one.
        let above = select(vec4f(reach), gaps, ages > vec4f(top));
        let beside = min(min(above.x, above.y), min(above.z, above.w));
        // A scale holds fast along part of its rim, and there its edge is faint.
        let loose = twin_strands(q, vec2f(1.1), near);
        let hold = smoothstep(-0.30, 0.22, loose.x);
        let covered = select(0.0, 1.0, top >= 0.0);
        let bevel = max(0.0014, 2.0 * px);
        let t = saturate(inside * size / bevel);
        let fall = vec2f(dot(outward.xy, tangent), outward.z);
        out.line = 0.85 * mix(0.18, 1.0, hold) * pow(1.0 - beside / reach, 1.6) * min(1.0, 0.0055 / px);
        // The face of a scale is finely pitted. Dry scales warp: each stands a
        // little askew and catches its own light.
        let square = squarely(tangent);
        let pit = pitted(rest, square, tangent, foot);
        out.slope = pit.yz + covered * (0.22 * (own - 0.5) - fall * hold * mix(0.5, 1.3, own.y) * LAYER * (1.0 - t * t) / bevel);
        // Hairlines where a scale has begun to split.
        let split = face_grain(rest + 0.035 * wander.y, vec2f(38.0, 11.0), square, foot).x;
        let hair = smoothstep(0.05, 0.25, wander.x) * bark_pass(px * 900.0) * (1.0 - smoothstep(0.0, 0.035, abs(split)));
        out.tone = 1.5 * (own.y - 0.5) + 1.7 * face_grain(rest, vec2f(75.0, 48.0), square, foot).x + pit.x - 1.8 * hair;
    }
    // One age for a whole scale, and where they are too small to tell, one of
    // their middle age.
    let left = 1.0 - share;
    var shows = 0.0;
    if (keep > 0.0) {
        let rank = select(0.0, saturate((top - share) / max(left, 1e-4)), top >= 0.0);
        shows += keep * (0.34 * (1.0 - rank) + 0.72 * flake_fresh(site, rank, own.x - 0.5, share));
    }
    if (keep < 1.0) {
        let rank = FLAKE_RANK * (1.0 - share * share);
        shows += (1.0 - keep) * (0.34 * (1.0 - rank) + 0.72 * flake_fresh(rest, rank, 0.0, share));
    }
    out.pigment = peel_pigment(saturate(1.0 - shows), rows[0].rgb, rows[1].rgb, rows[2].rgb, old);
    out.slope *= keep;
    out.tone *= keep;
    out.line = mix(FLAKE_LINE * left, out.line, keep);
    return out;
}

// Pits a millimetre or two across, a third of a millimetre deep: how light the
// skin is there, and its slope round the stem and along it.
fn pitted(rest: vec3f, square: vec2f, tangent: vec2f, foot: vec2f) -> vec3f {
    const RATE: vec2f = vec2f(560.0, 470.0);
    const DEEP: f32 = 0.00042;
    let keep = bark_pass(max(foot.x * RATE.x, foot.y * RATE.y));
    if (keep <= 0.0) { return vec3f(0.0); }
    let q = rest * RATE.xxy;
    let a = square.x * peel_rise(q.xz);
    let b = square.y * peel_rise(-q.yz);
    return keep * vec3f(0.55 * (a.x + b.x), DEEP * RATE * vec2f(tangent.x * a.y - tangent.y * b.y, a.z - b.z));
}

// `peel_noise`, and how it rises along each axis.
fn peel_rise(p: vec2f) -> vec3f {
    let corner = peel_corners(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let slope = 6.0 * f * (1.0 - f);
    let along = mix(corner.xz, corner.yw, w.x);
    return vec3f(mix(along.x, along.y, w.y) - 0.5,
        slope.x * mix(corner.y - corner.x, corner.w - corner.z, w.y), slope.y * (along.y - along.x));
}

// The line of shade scales leave on a face and how far up the pile it lies,
// averaged over it where none has gone. Both run out as the last scale goes.
const FLAKE_LINE: f32 = 0.11;
const FLAKE_RANK: f32 = 0.453;

// The shade layers throw on one another, averaged over a wall.
const WALL_SHADE: f32 = 0.75;

// How many pixels a layer needs to be told from the next.
const LAYERS_TOLD: f32 = 3.0;

struct LayeredBark { sample: BarkSample, pigment: vec3f, shadow: f32 }

// The bark at one point of a stack of layers. `skin` is the map's own answer
// there, `metres` its relief for one unit of the map's height, `old` the bark's
// colour here, `ripe` that of its oldest, and `rows` what `peel_response` reads.
fn layered_bark(skin: BarkSample, surface: vec3f, radius: f32, uv: vec4f, tile: vec2f, layer: i32,
    frame: BarkFrame, n: vec3f, world: vec3f, eye: vec3f, sun: vec3f, footprint: vec2f, metres: f32, old: vec3f, ripe: vec3f, rows: array<vec4f, 4>) -> LayeredBark {
    let circle = normalize(surface.yz);
    let arc = circle * radius;
    let tangent = vec2f(-circle.y, circle.x);
    let rest = vec3f(arc, surface.x) + fract(rows[2].w * vec3f(1.0, 7.0, 13.0));
    let blend = bark_blend(circle);
    let texels = f32(textureDimensions(bark_atlas_a, 0).x);
    let lod = log2(max(1.0, max(footprint.x / tile.x, footprint.y / tile.y) * texels));
    let raw = bark_ray_height(uv, blend, layer, lod);
    // Bark a fissure hardly cuts is all face, a layer clear of any wall.
    let thick = saturate(metres / DEEP);
    let depth = thick * STACK * (0.05 - raw) - 1.1 * (1.0 - thick);
    // Layers under a pixel leave a wall that greys and darkens as it goes down.
    var wall = Wall(vec2f(0.0), WALL_SHADE * smoothstep(0.0, 2.0, depth) * mix(0.8, 1.2, smoothstep(3.0, 7.0, depth)), 0.0, 1.0 - smoothstep(0.0, 1.0, depth), max(depth, 0.0));
    let apart = bark_pass(max(footprint.x, footprint.y) / 0.007);
    // The first layer's edge never wanders farther out than this.
    if (depth > -0.35 && apart > 0.0) {
        let reach = 0.0015;
        var fall = vec2f(0.0);
        for (var k = 0; k < 4; k++) {
            let to = vec2f(f32(k & 1), f32((k + 1) & 1)) * f32(1 - (k & 2));
            let at = uv + reach * vec4f(tangent.x * to.x / tile.x, to.y / tile.y, tangent.y * to.x / tile.x, to.y / tile.y);
            fall -= to * bark_ray_height(at, blend, layer, lod) * thick * STACK / (2.0 * reach);
        }
        // Which way is round the bark and which is up it.
        let upward = normalize(vec3f(0.0, 1.0, 0.0) - n * n.y);
        let around = cross(upward, n);
        let hand = sign(dot(frame.dx, around) * dot(tangent, frame.cx) + dot(frame.dy, around) * dot(tangent, frame.cy));
        let light = vec2f(hand * dot(sun, around), dot(sun, upward)) / max(dot(sun, n), 0.15);
        let view = vec2f(hand * dot(eye, around), dot(eye, upward)) / max(dot(eye, n), 0.15 * length(eye));
        // A pixel takes in more of a wall that leans from the eye, and less of
        // one that faces it.
        let lean = clamp(1.0 + dot(fall, view) * metres / (thick * STACK), 0.25, 2.0);
        let foot = footprint / mix(vec2f(1.0), vec2f(lean), abs(fall) / max(length(fall), 1.0));
        // Where a layer goes by in under three pixels its edge breaks into dots,
        // so their mean is drawn.
        let told = apart * bark_pass(LAYERS_TOLD * dot(abs(fall), foot));
        if (told > 0.0) {
            let near = cut_layers(depth, fall, vec3f(arc, surface.x), squarely(tangent), foot, light, rows[2].w);
            wall = Wall(told * near.slope, mix(wall.shade, near.shade, told), told * near.tone,
                mix(wall.face, near.face, told), mix(wall.under, near.under, told));
        }
    }
    var flakes = Flakes(ripe, vec2f(0.0), 0.0, 0.0);
    if (wall.face > 0.0) { flakes = shed_flakes(rest, tangent, footprint, ripe, rows); }
    // The rows state the flakes of the oldest bark. On younger bark they differ
    // from it as much, each way.
    let scale = saturate(flakes.pigment + old - ripe);
    var out = LayeredBark(skin, old, 0.0);
    // Every layer lies flat; only its edge is steep.
    out.sample.normal = normalize(mix(skin.normal, n, mix(0.55, 0.85, wall.face)));
    out.sample.normal = peel_normal(frame, arc, world, out.sample.normal, wall.face * flakes.slope + wall.slope);
    out.sample.detail.z *= 0.25;
    // The oldest wood of all is grey, and dark where the crack is deep.
    let deep = saturate(wall.under / 5.0);
    let greyed = mix(old, vec3f(dot(old, vec3f(0.2126, 0.7152, 0.0722))), 0.12 + 0.38 * deep) * mix(1.0, 0.74, deep);
    let floor_dark = mix(1.0, 0.45, smoothstep(5.5, 10.3, depth));
    out.pigment = mix(greyed * floor_dark * (1.0 + 0.30 * wall.tone), scale * (1.0 + 0.27 * flakes.tone), wall.face);
    out.shadow = max(0.80 * wall.face * flakes.line, 0.62 * wall.shade);
    return out;
}

// Shedding that lays its patches over the furrows gives way to the layers.
fn peel_yields(peel: PeelResponse, share: f32) -> PeelResponse {
    let left = 1.0 - share;
    return PeelResponse(peel.pigment, peel.fresh * left, peel.slope * left, peel.shadow, peel.amount * left, peel.replaced);
}

// Whether a pixel shows a limb or its bearer, the bark of each layered. Mixed,
// their layers would ghost: they meet along an edge that wanders as a flake's.
fn limb_turn(w: f32, rest: vec3f, pixel: vec2f) -> f32 {
    return step(clamp(0.5 + 0.5 * peel_strands(rest, vec2f(31.0, 23.0), pixel), 0.05, 0.95), w);
}

// `peel` and `skin` with their share of the layers.
fn layer_peel(peel: PeelResponse, layers: LayeredBark, share: f32) -> PeelResponse {
    return PeelResponse(mix(peel.pigment, layers.pigment, share), peel.fresh, peel.slope, mix(peel.shadow, layers.shadow, share), mix(peel.amount, 1.0, share),
        mix(peel.replaced, 1.0, share));
}

fn layer_sample(skin: BarkSample, layers: BarkSample, share: f32) -> BarkSample {
    if (share >= 1.0) { return layers; }
    return BarkSample(normalize(mix(skin.normal, layers.normal, share)), skin.height, skin.cavity,
        mix(skin.detail, layers.detail, share));
}

// Where the two charts meet each fills up as it runs out, its deepest floors
// first, and the deeper of the two shows. So a furrow narrows shut on its way
// out of its chart and never fades to a ghost of half its depth. Returns the
// height, and how far it is the second chart's.
fn bark_join(a: f32, b: f32, blend: f32, along: f32) -> vec2f {
    if (blend <= 0.0 || blend >= 1.0) { return vec2f(mix(a, b, blend), blend); }
    // Where each has run out wavers up the stem, or every layer would end on
    // one plumb line.
    let turn = 6.2831853 * along;
    let waver = 0.55 * sin(3.0 * turn) + 0.33 * sin(7.0 * turn + 1.3) + 0.12 * sin(16.0 * turn + 4.1);
    let way = blend + 1.1 * waver * blend * (1.0 - blend);
    let first = max(a, way * way);
    let second = max(b, (1.0 - way) * (1.0 - way));
    let w = smoothstep(-0.05, 0.05, first - second);
    return mix(vec2f(mix(a, b, blend), blend), vec2f(mix(first, second, w), w), bark_shuts);
}
