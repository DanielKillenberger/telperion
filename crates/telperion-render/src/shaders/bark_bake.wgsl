// One repeat covers 36 by 48 cm of bark. Only integer lattice sites
// contribute entropy. Scale changes crossfade bands on that same lattice.
fn site(cell: vec2f, periods: vec2f) -> f32 {
    let q = vec2u(cell - periods * floor(cell / periods));
    var h = q.x * 0x9e3779b9u + q.y * 0x85ebca6bu + 0x68bc21ebu;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    return f32(h ^ (h >> 16u)) * (2.0 / 4294967296.0) - 1.0;
}

fn retained(pixel: f32) -> f32 {
    return 1.0 - smoothstep(0.27, 0.86, pixel);
}

fn band(uv: vec2f, cells: vec2f, pixel: vec2f) -> f32 {
    let keep = retained(max(pixel.x * cells.x, pixel.y * cells.y));
    let p = uv * cells;
    let c = floor(p);
    let f = fract(p);
    let t = f * f * (3.0 - 2.0 * f);
    return keep * mix(
        mix(site(c, cells), site(c + vec2f(1,0), cells), t.x),
        mix(site(c + vec2f(0,1), cells), site(c + 1.0, cells), t.x), t.y);
}

// Signed height, fibres and fine colour. Use the same filtered field for
// both slopes. Widen the crack shoulders before their spacing disappears.
fn relief(uv: vec2f, pixel: vec2f, p: BakeInputs) -> vec3f {
    let size = max(pixel.x, pixel.y);
    let broad = p.x.x / (0.026 + p.x.x);
    let long = p.x.y / (0.065 + p.x.y);
    let coarse = band(uv, vec2f(7,5), pixel);
    let chips = band(uv, vec2f(39,43), pixel);
    let grit = band(uv, vec2f(213,197), pixel);
    let drift = 0.016 * coarse + 0.004 * band(uv, vec2f(19,12), pixel)
        + 0.0016 * chips + 0.0006 * grit;
    let q = uv + vec2f(drift, 0.009 * band(uv, vec2f(16,9), pixel));
    let spine = mix(band(q, vec2f(33,8), pixel), band(q, vec2f(13,4), pixel), broad);
    let forks = band(q, vec2f(62,14), pixel);
    let vein = abs(spine + 0.24 * forks + 0.08 * chips);
    let crack = (0.24 - (1.0 - smoothstep(0.034, 0.14 + 15.0 * size, vein)))
        * retained(48.0 * size);
    let edge = mix(band(q, vec2f(21,29), pixel), band(q, vec2f(17,8), pixel), long);
    let seam = (0.21 - (1.0 - smoothstep(0.022, 0.13 + 14.0 * size, abs(edge + 0.09 * grit))))
        * retained(62.0 * size);
    let scales = p.x.y / (0.018 + p.x.y);
    let plates = scales * (0.26 * seam + 0.12 * edge + 0.07 * chips);
    // The normal and height encode unit relief. The fragment knows
    // the local radius and applies the actual age-dependent amplitude.
    let ridge = 0.39 * crack + 0.21 * spine + 0.05 * forks + 0.046 * coarse;
    let bark = smoothstep(0.0, 0.02, p.x.x) * (ridge + plates);
    let fibre = mix(band(q, vec2f(237,53), pixel), band(q, vec2f(127,29), pixel),
        p.y.w / (0.005 + p.y.w));
    let grain = p.z.x * p.y.w / (0.001 + p.y.w) * (1.14 * fibre + 0.98 * grit);
    let fine = band(uv, vec2f(17,123), pixel);
    let dashes = smoothstep(0.48, 0.85, fine + 0.12 * grit) * retained(132.0 * size)
        * (1.0 - p.x.z) * long * scales * smoothstep(0.0, 0.002, p.x.x);
    return vec3f(bark + 0.095 * grain, grain - 0.18 * dashes,
        (0.43 * chips + 0.44 * grit + 0.24 * fibre * p.z.x * p.y.w / (0.001 + p.y.w))
            * smoothstep(0.0, 0.002, p.x.x + p.y.w * p.z.x));
}

fn colony(field: f32, coverage: f32, keep: f32) -> f32 {
    let mask = mix(smoothstep(0.61, 0.82, field), smoothstep(0.08, 0.32, field), coverage);
    return mix(mix(0.034, 0.33, coverage), mask, keep);
}

fn evaluate(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair {
    let h = relief(uv, footprint, p);
    let dx = vec2f(0.5 * footprint.x, 0.0);
    let dy = vec2f(0.0, 0.5 * footprint.y);
    let gradient = vec2f(
        relief(uv + dx, footprint, p).x - relief(uv - dx, footprint, p).x,
        relief(uv + dy, footprint, p).x - relief(uv - dy, footprint, p).x);
    // The narrow lips cannot keep their full slope beyond the base
    // texel. Preserve broad relief and fade the steep component first.
    let resolved = 1.0 - smoothstep(1.0, 4.0, 512.0 * footprint.x);
    let slope = mix(0.0030, 0.0065, resolved);
    let normal = normalize(vec3f(-slope * gradient / (footprint * vec2f(0.36, 0.48)), 1.0));
    let recess = saturate(-2.2 * h.x);
    let cavity = 1.0 - p.y.z * recess;
    // Crossfade two fixed patch scales. Each octave returns to its
    // own areal mean once its outline is smaller than a pixel.
    let flecks = -band(uv, vec2f(34,42), footprint) + 0.15 * h.z;
    let islands = -band(uv, vec2f(7,9), footprint) + 0.15 * h.z;
    let coverage = p.z.z * p.z.y / (0.008 + p.z.y);
    // The small high-contrast colonies appear first, then spread.
    let cover = mix(colony(flecks, coverage, retained(52.0 * footprint.x)),
        colony(islands, coverage, retained(13.0 * footprint.x)), p.z.y / (0.035 + p.z.y));
    let lichen = cover * smoothstep(0.0, 0.08, coverage);
    let micro = h.z + 0.25 * band(uv, vec2f(5,6), footprint) * p.z.w / (0.32 + p.z.w);
    // The mature endpoint of roughness. Only the draw knows how much
    // of that endpoint this part of the tree has actually reached.
    let rough = p.y.x + p.y.y * (recess * (0.5 + 0.5 * p.x.w)
        - 1.4 * h.x + 0.36 * h.y);
    let centre = 128.0 / 255.0;
    return SurfacePair(vec4f(centre + normal.xy * (127.0 / 255.0), centre + h.x, cavity),
        vec4f(rough, lichen, centre + 0.5 * h.y, centre + 0.5 * micro));
}
