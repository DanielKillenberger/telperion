// The plate network, the field's second primitive. Ridges are parallel: they
// cannot branch, cannot merge, and cannot give one plate an identity of its
// own. A cellular partition does all three.
//
// Round one partitioned the circumference into columns and then cut each
// column along its run. That is a wall: the columns run the whole height of
// the trunk, every cut meets one square, and every cell is one size. The
// owner saw it and called it armour plating. This is the partition the
// surface actually wants - sites scattered in the space the bark passes
// through, so a boundary is where two of them are equally near. Three
// boundaries meet at a point because three sites do; a cell is the size its
// own site says it is; and going round the trunk returns to the same sites,
// so the angular wrap has no seam to hide.
//
// The lattice is the circle embedding in plate widths and the run along the
// trunk, so an elongated plate is one whose sites stand further apart
// axially - and the axial offset is scaled back by the same elongation
// before any distance is taken, which keeps a wall the same width in metres
// whichever way it runs. A peeling strip is stretched across the wood the
// same way, so `stretch` carries both: across, across and along.
//
// What it returns for a point: its distance to the nearer boundary in plate
// widths, its site's seed, how far along the run it stands from that site,
// and the offset to the site across the nearer boundary, in plate widths.
struct BarkCell {
    edge: f32,
    seed: f32,
    lean: f32,
    next: vec3<f32>,
    inward: vec3f,
};

// Site keys must survive contraction differences between WGSL and HLSL.
// Integer mixing and binary fractions keep the same exposure on each side.
fn peel_key(id: vec3f) -> vec2f {
    let q = bitcast<vec3u>(vec3i(id));
    var h = q.x * 0x9e3779b9u + q.y * 0x85ebca6bu + q.z * 0xc2b2ae35u + 0x68bc21ebu;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    h ^= h >> 16u;
    return vec2f(f32(h & 4095u), f32(h >> 20u)) / 4096.0;
}

fn peel_noise(p: vec2f) -> f32 {
    let c = vec3f(floor(p), 0.0);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let lower = mix(peel_key(c).x, peel_key(c + vec3f(1,0,0)).x, w.x);
    let upper = mix(peel_key(c + vec3f(0,1,0)).x, peel_key(c + vec3f(1,1,0)).x, w.x);
    return mix(lower, upper, w.y) - 0.5;
}

fn peel_age(key: vec2f) -> f32 {
    return fract(key.x * 91.6875 + key.y * 13.875);
}

fn bark_network(p: vec3<f32>, stretch: vec3<f32>, shedding: bool) -> BarkCell {
    let base = floor(p);
    var first = 4096.0;
    var second = 4096.0;
    var nearest = vec3(0.0);
    var next = vec3(0.0);
    var seed = 0.0;
    for (var z = -1; z <= 1; z++) {
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                let id = base + vec3(f32(x), f32(y), f32(z));
                // Two hashes carry the site: where it stands in its own cell,
                // how big a cell it keeps, and what the plate around it is.
                var jitter: vec3f;
                var weight: f32;
                var age: f32;
                if (shedding) {
                    let key = peel_key(id);
                    jitter = vec3f(key, fract(key.x * 43.6875 + key.y * 71.3125));
                    weight = mix(0.72, 1.28, fract(key.x * 17.3125 + key.y * 31.125));
                    age = peel_age(key);
                } else {
                    let a = bark_hash(id.xy + vec2(37.0, 17.0) * id.z);
                    let b = bark_hash(id.xy + vec2(11.0, 29.0) * id.z + vec2(53.1, 91.7));
                    jitter = vec3(a, b, fract(a * 43.7 + b * 71.3));
                    weight = mix(0.72, 1.28, fract(a * 17.3 + b * 31.1));
                    age = fract(a * 91.7 + b * 13.9);
                }
                let offset = (id + 0.15 + 0.7 * jitter - p) * stretch;
                // Rank squared distances. Only the nearest two need roots
                // for the physical width of the wall between them.
                let distance = dot(offset, offset) / (weight * weight);
                if (distance < first) {
                    second = first;
                    next = nearest;
                    first = distance;
                    nearest = offset;
                    seed = age;
                } else if (distance < second) {
                    second = distance;
                    next = offset;
                }
            }
        }
    }
    // Dividing the difference by how fast it grows gives a boundary of
    // physical width, rather than a hairline whose width depends on how far
    // apart the two sites happened to fall. The site across that boundary is
    // kept too, for a colour that has to change across it; its seed is read
    // only where that colour is, so the loop the relief pays for is unchanged.
    return BarkCell(0.5 * (sqrt(second) - sqrt(first)) / max(length(next - nearest), 0.001), seed,
        nearest.z / max(stretch.z, 0.001), next, nearest - next);
}

// A shed face weathers through two independently pigmented stages. Interpolate
// on each face before filtering the edge so cracks never turn into rainbows.
fn peel_pigment(age: f32, fresh: vec3f, early: vec3f, late: vec3f, old: vec3f) -> vec3f {
    let t = age * 3.0;
    let first = mix(fresh, early, smoothstep(0.0, 1.0, t));
    let second = mix(first, late, smoothstep(1.0, 2.0, t));
    return mix(second, old, smoothstep(2.0, 3.0, t));
}

struct PeelResponse {
    pigment: vec3f,
    fresh: f32,
    slope: vec2f,
    shadow: f32,
    amount: f32,
}

// Physical rest coordinates in metres. zones = cell size, elongation, edge lift,
// ridge scale. The fourth component of early is the successive shedding weight.
fn peel_response(arc: vec2f, along: f32, radius: f32, foot: vec2f, old: vec3f,
    inner: vec4f, early: vec4f, late: vec4f, zones: vec4f) -> PeelResponse {
    if (early.w <= 0.0 || inner.w <= 0.0 || zones.x <= 0.0 || zones.w <= 0.0 || radius <= zones.w) {
        return PeelResponse(old, 0.0, vec2f(0.0), 0.0, 0.0);
    }
    let ratio = radius / zones.w;
    let size = zones.x * (0.3 + 0.7 * smoothstep(2.5, 20.0, ratio));
    let amount = early.w * smoothstep(1.0, 2.5, ratio)
        * smoothstep(0.0, 0.002, min(zones.x, zones.w));
    let span = size * (vec2f(1.0) + vec2f(3.0 * inner.w, zones.y));
    let pixel = max(foot.x, foot.y) / min(span.x, span.y);
    let keep = bark_pass(pixel);
    let mean = (inner.rgb + 2.0 * (early.rgb + late.rgb) + old) / 6.0;
    let coverage = amount * inner.w;
    if (keep <= 0.0) {
        return PeelResponse(mix(old, mean, inner.w), 0.5 * coverage, vec2f(0.0), 0.0, amount);
    }

    let p = vec3f(arc, along) / span.xxy;
    let uv = vec2f(dot(p.xy, vec2f(0.71, 0.82)), p.z);
    let drift = peel_noise(uv * 1.6) * bark_pass(pixel * 0.8);
    let tear = peel_noise(uv * 12.0) * bark_pass(pixel * 12.0);
    let q = p + vec3f(0.46, -0.35, 0.37) * (drift + 0.25 * tear);
    let cell = bark_network(q, vec3f(1.0), true);
    let id = floor(q + cell.next);
    let ages = saturate(vec2f(cell.seed, peel_age(peel_key(id))) + 0.24 * drift);
    // Convert lattice distance along the boundary normal back to metres.
    // Stretch changes the patch extent without stretching the rolled rim.
    let across = length(cell.inward) / max(length(cell.inward / span.xxy), 1e-5);
    let distance_m = cell.edge * across;
    let unit = min(span.x, span.y);
    let width = max(0.009 * unit, max(foot.x, foot.y) * 0.55);
    let side = 0.5 + 0.5 * smoothstep(0.0, width, distance_m);
    let here = peel_pigment(ages.x, inner.rgb, early.rgb, late.rgb, old);
    let there = peel_pigment(ages.y, inner.rgb, early.rgb, late.rgb, old);
    let colour = mix(mean, mix(there, here, side), keep);
    let age = mix(0.5, mix(ages.y, ages.x, side), keep);

    // A lip belongs to the older face only. Its height and contact shadow
    // vanish together as the projected edge falls below one pixel.
    let delta = (ages.x - ages.y) * (2.0 * side - 1.0);
    let rim = (1.0 - smoothstep(0.0, 0.065 * unit, distance_m)) * bark_pass(pixel * 10.0);
    let edge = coverage * zones.z * rim;
    let tangent = vec2f(-arc.y, arc.x) / radius;
    let direction = vec2f(dot(cell.inward.xy, tangent), cell.inward.z) / span;
    let inward = direction / max(length(direction), 1e-5);
    let roll = mix(0.64, -0.39, smoothstep(0.009 * unit, 0.025 * unit, distance_m));
    return PeelResponse(mix(old, colour, inner.w), coverage * (1.0 - age),
        inward * roll * edge * max(delta, 0.0), 0.56 * edge * max(-delta, 0.0), amount);
}
