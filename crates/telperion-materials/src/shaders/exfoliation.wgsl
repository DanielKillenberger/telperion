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

// `peel_key(cell).x` of the four corners of a square.
fn peel_corners(p: vec2f) -> vec4f {
    let c = vec2i(floor(p));
    let x = bitcast<vec4u>(c.x + vec4i(0, 1, 0, 1));
    let y = bitcast<vec4u>(c.y + vec4i(0, 0, 1, 1));
    var h = x * 0x9e3779b9u + y * 0x85ebca6bu + 0x68bc21ebu;
    h = (h ^ (h >> vec4u(16u))) * 0x7feb352du;
    h = (h ^ (h >> vec4u(15u))) * 0x846ca68bu;
    h ^= h >> vec4u(16u);
    return vec4f(h & vec4u(4095u)) / 4096.0;
}

// The corners' keys, eased between them.
fn peel_noise(p: vec2f) -> f32 {
    let corner = peel_corners(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    let along = mix(corner.xz, corner.yw, w.x);
    return mix(along.x, along.y, w.y) - 0.5;
}

// Two projections of the rest cylinder keep strands continuous at the wrap.
// The second carries the texture where the first runs tangent to a ring.
fn peel_strands(p: vec3f, rate: vec2f, pixel: vec2f) -> f32 {
    let keep = bark_pass(max(pixel.x * rate.x, pixel.y * rate.y));
    if (keep <= 0.0) { return 0.0; }
    let q = p * rate.xxy;
    return 0.72 * keep * (peel_noise(q.xz) + peel_noise(-q.yz));
}

fn peel_age(key: vec2f) -> f32 {
    return fract(key.x * 91.6875 + key.y * 13.875);
}

fn bark_network(p: vec3<f32>, stretch: vec3<f32>, shedding: bool) -> BarkCell {
    let base = vec3i(floor(p));
    var first = 4096.0;
    var second = 4096.0;
    var nearest = vec3(0.0);
    var next = vec3(0.0);
    var seed = 0.0;
    for (var z = -1; z <= 1; z++) {
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                // In whole numbers, as `bark_beside` steps.
                let id = vec3f(base + vec3i(x, y, z));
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
    // How much of the bark shows its sheds, and how much of the skin under
    // them they take the place of. Paper covers a whole strip before all of it
    // has aged, so `pigment` still holds some of the old colour there.
    amount: f32,
    replaced: f32,
}

// Smooth cambium carries its own fine fibres. The dry outer layer keeps
// its lenticels, coarse normals, fissure tint and cavity occlusion together.
fn peel_outer(fresh: f32) -> f32 {
    return 1.0 - 0.96 * smoothstep(0.08, 0.74, fresh);
}

// The atlas also contains single-age paper tears. Keep their fine striae
// while letting the new edge field supply the deep undercuts.
fn peel_grain(signal: f32, outer: f32, coverage: f32) -> f32 {
    return signal * outer * (1.0 - 0.80 * coverage * smoothstep(0.10, 0.57, -signal));
}

// A zero maturity radius disables radius-based ageing. Keep the original
// tree window there and above 22 mm. The floor keeps hairline shoots clear
// and the transition ordered even for submillimetre maturity settings.
fn peel_amount(radius: f32, mature: f32, strength: f32, zones: vec4f) -> f32 {
    var window = vec2f(0.006, 0.022);
    if (mature > 0.0 && mature < 0.022) {
        let hi = max(0.003, mature);
        window = vec2f(max(0.0015, hi * (6.0 / 22.0)), hi);
    }
    return strength * smoothstep(window.x, window.y, radius)
        * smoothstep(0.0, 0.002, min(zones.x, zones.w));
}

// The shoot blend would otherwise hide the entire field at 4 mm.
// Hand control back to ordinary shoot maturation as the tree window returns.
fn peel_maturity(radius: f32, mature: f32, rows: array<vec4f, 4>) -> f32 {
    if (mature <= 0.0 || mature >= 0.022) { return 0.0; }
    return peel_amount(radius, mature, rows[1].w, rows[3]) * (1.0 - smoothstep(0.012, 0.022, mature));
}

// Bark is shed in patches where it has been stretched and has aged, whatever
// its skin: the curl says how far a patch's edge lifts and how papery the skin
// is. Paper tears across the wood in wide sheets and greys as it dries. Other
// bark lets go of whole flakes, each in one season: 0 for the last one to 1 for
// bark that never went, in thirds. Flakes of one season run together into large
// patches and leave islands of other years, and `share` of the bark has gone.
fn peel_season(site: vec3f, share: f32) -> f32 {
    let climate = peel_strands(site, vec2f(0.23, 0.17), vec2f(0.0));
    let gone = peel_age(peel_key(site)) / max(share * (1.0 + 1.4 * climate), 1e-4);
    return select(1.0, floor(3.0 * sqrt(gone)) / 3.0, gone < 1.0);
}

// Physical rest coordinates in metres. zones = cell size, elongation, edge lift,
// ridge scale. The fourth component of early is the successive shedding weight.
fn peel_response(arc: vec2f, along: f32, radius: f32, mature: f32, foot: vec2f, old: vec3f,
    inner: vec4f, early: vec4f, late: vec4f, zones: vec4f) -> PeelResponse {
    let paper = smoothstep(0.0, 0.08, inner.w);
    // More of a papery skin shows the deeper it peels; flakes are whole, and
    // more of them go.
    let shown = mix(smoothstep(0.0, 0.05, early.w), early.w, paper);
    let amount = peel_amount(radius, mature, shown, zones);
    if (amount <= 0.0) {
        return PeelResponse(old, 0.0, vec2f(0.0), 0.0, 0.0, 0.0);
    }
    let covered = mix(shown, min(1.0, early.w / max(inner.w, 1e-4)), paper);
    let replaced = amount * covered / shown;
    let aged = shown / covered;
    let ratio = radius / zones.w;
    // Keep trunk sites fixed. Narrow sheets on tapering limbs, with a
    // finite lower span for the footprint filter as the shoot takes over.
    let branch = mix(0.5, 1.0, smoothstep(0.006, 0.036, radius));
    let size = zones.x * (0.3 + 0.7 * smoothstep(2.5, 20.0, ratio));
    let axial = smoothstep(4.0, 16.0, zones.y);
    let transverse = paper * (1.0 - smoothstep(0.0, 1.1, zones.y));
    let reference = size * vec2f((1.0 + 3.0 * inner.w) * (1.0 - 0.53 * axial), 1.0 + zones.y);
    let span = vec2f(reference.x * branch, reference.y);
    let pixel = max(foot.x, foot.y) / min(span.x, span.y);
    let keep = bark_pass(pixel);
    let mean = mix(mix(old, (inner.rgb + 3.0 * early.rgb + 5.0 * late.rgb) / 9.0, early.w),
        (inner.rgb + 2.0 * (early.rgb + late.rgb) + old) / 6.0, paper);
    // The mean of the ages `mean` weighs: flakes of a small share are few.
    let rest_age = mix(1.0 - 14.0 / 27.0 * early.w, 0.5, paper);
    if (keep <= 0.0) {
        return PeelResponse(mix(old, mean, aged), (1.0 - rest_age) * amount, vec2f(0.0), 0.0, amount, replaced);
    }

    // The seed only translates the field. Tangents still belong to the
    // unshifted stem, so the wrap closes and wind cannot slide the pattern.
    let origin = fract(late.w * vec3f(1.0, 7.0, 13.0));
    let rest = vec3f(arc, along) + origin;
    let district = peel_strands(rest, vec2f(9.0, 5.5 - 2.5 * axial), foot);
    let cluster = peel_strands(rest, vec2f(17.0, 12.0), foot);
    // Only the local circumference contracts. Scaling the seed offset or
    // the distance from the root would sweep many sites past a taper.
    let p = vec3f(arc / branch + origin.xy, rest.z) / reference.xxy;
    let unit = min(span.x, span.y);
    let tangent = vec2f(-arc.y, arc.x) / radius;
    let drift = peel_strands(p, vec2f(1.6, 1.2), foot / span);
    let weather = peel_strands(p, vec2f(4.3, 3.1), foot / span);
    // Only paper is torn by its fibres. Fissures follow them even on a broad sheet. A transverse
    // fracture instead runs along the ring, with short breaks across it.
    let along_grain = mix(vec2f(1.0, 0.21), vec2f(0.22, 1.0), transverse);
    // A flake breaks away along rounded lobes, as wide as they are long.
    let squat = span.x / span.y;
    let torn = peel_strands(p, mix(vec2f(2.6, 2.6 / squat), 10.0 * along_grain, paper), foot / span);
    let bundles = paper * torn;
    let splits = paper * peel_strands(rest, 285.0 * along_grain, foot);
    let fibres = paper * peel_strands(rest, vec2f(560.0, 29.0), foot);
    let broken = peel_strands(rest, mix(vec2f(3.7 / span.x), vec2f(174.0, 144.0), paper), foot);
    let chips = paper * broken;
    let lobes = 0.62 * (1.0 - paper) * vec2f(torn, squat * broken);
    let split = smoothstep(-0.19, 0.19, splits + 0.45 * fibres) - 0.5;
    let tear = 0.22 * bundles + 0.065 * split + 0.09 * splits;
    let fray = (0.075 * chips + 0.085 * fibres) * (1.0 - 0.60 * axial);
    let across_warp = 0.55 * drift + 0.24 * weather + mix(0.35, 1.0, transverse) * tear + fray;
    let end_warp = 0.39 * weather - 0.36 * drift + mix(1.0, 0.29, transverse) * tear - fray;
    // Across-grain sheets bunch together and separate along the length.
    let spacing = transverse * (0.83 * cluster + 0.44 * weather);
    let q = p + vec3f(tangent * (across_warp + lobes.x), end_warp + spacing + lobes.y);
    let cell = bark_network(q, vec3f(1.0), true);
    let oxidation = 0.33 * drift + 0.20 * weather + 0.095 * bundles + 0.06 * fibres;
    // Neighbouring sites share the climate for shedding but each face
    // releases separately. Quiet zones retain whole mature plates.
    let climate = district + 0.42 * cluster + 0.16 * weather;
    // This side of the edge, then the other.
    var ages = vec2f(0.0);
    var faces: array<vec3f, 2>;
    for (var k = 0; k < 2; k++) {
        let plate = floor(q + cell.next + f32(1 - k) * cell.inward);
        let site = peel_age(peel_key(plate));
        let released = smoothstep(-0.14, 0.04, climate + 0.22 * (0.5 - site));
        ages[k] = mix(peel_season(plate, early.w), mix(1.0, saturate(site + oxidation), released), paper);
        faces[k] = peel_pigment(ages[k], inner.rgb, early.rgb, late.rgb, old);
    }

    let across = length(cell.inward) / max(length(cell.inward / span.xxy), 1e-5);
    let distance_m = cell.edge * across;
    let px = max(foot.x, foot.y);
    let width = max(0.014 * unit, px * 1.08);
    let side = 0.5 + 0.5 * smoothstep(0.0, width, distance_m);
    let age = mix(rest_age, mix(ages.y, ages.x, side), keep);

    // A folded edge has a bright crest and a reverse slope. Its shadow
    // reaches farther across the newly exposed face than the crest is wide.
    let gap = ages.x - ages.y;
    let contrast = smoothstep(0.0, 0.29, abs(gap));
    let detached = smoothstep(-0.27, 0.25, weather + 0.58 * bundles + 0.36 * chips);
    let radius_m = clamp(0.21 * unit, 0.0033, 0.011) * mix(0.32, 1.15, detached);
    let d = distance_m / max(radius_m, px);
    let resolved = keep * bark_pass(0.58 * px / radius_m);
    let edge = zones.z * resolved * contrast * mix(0.12, 1.0, detached)
        * (2.0 * side - 1.0);
    let crest = (1.0 - smoothstep(0.16, 1.0, d)) * select(0.0, edge, gap > 0.0);
    let shade = (1.0 - smoothstep(0.10, 1.28, d)) * select(0.0, edge, gap < 0.0);
    let direction = vec2f(dot(cell.inward.xy, tangent), cell.inward.z) / span;
    let inward = direction / max(length(direction), 1e-5);
    let roll = mix(1.42, -0.94, smoothstep(0.18, 0.56, d));

    // Oxidation varies within one sheet. Fine open cracks and dry fibres
    // remain visible through every age, including newly uncovered tissue.
    let crack = smoothstep(0.20, 0.55, -fibres - 0.28 * bundles);
    let grain = 1.0 + 0.40 * fibres + 0.12 * bundles + 0.15 * weather + 0.18 * chips - 0.47 * crack;
    let face = mix(faces[1], faces[0], side) * grain;
    let dry = mix(face, vec3f(0.86, 0.75, 0.58) * grain, 0.28 * crest);
    let colour = mix(mean, dry, keep);
    let fresh = amount * (1.0 - age) * (1.0 - 0.85 * crest);
    return PeelResponse(mix(old, saturate(colour), aged), fresh,
        inward * roll * amount * crest, 0.86 * amount * shade, amount, replaced);
}
