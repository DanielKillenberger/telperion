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

// Distance to the margin of a stretched, wandering plate. The two
// nearest sites exchange rank at a fissure. The signed axial offset
// lifts one end of a scale and tucks the opposite end underneath.
fn plate(uv: vec2f, cells: vec2f) -> vec2f {
    let point = uv * cells;
    let base = floor(point);
    var first = 8.0;
    var second = 8.0;
    var axial = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let id = base + vec2f(f32(x),f32(y));
            let jitter = vec2f(site(id,cells),site(id+vec2f(3,2),cells));
            let delta = point - id - 0.5 - 0.42*jitter;
            let d = dot(delta,delta);
            second = min(second, max(d,first));
            axial = select(axial, delta.y, d < first);
            first = min(first,d);
        }
    }
    return vec2f(sqrt(second)-sqrt(first),axial);
}

// A bevel spans a finite fraction of a plate. Its broad shoulders
// survive the smaller mips after the narrow cut has averaged away.
fn bevel(edge: f32) -> f32 {
    return 0.58*smoothstep(0.0,0.21,edge) + 0.42*smoothstep(0.0,0.56,edge) - 0.72;
}

fn relief(uv: vec2f, pixel: vec2f, p: BakeInputs) -> vec3f {
    let size = max(pixel.x,pixel.y);
    let broad = p.x.x / (0.026 + p.x.x);
    let long = p.x.y / (0.065 + p.x.y);
    let coarse = band(uv, vec2f(5,4), pixel);
    let chips = band(uv, vec2f(39,43), pixel);
    let grit = band(uv, vec2f(213,197), pixel);
    let drift = 0.032*coarse + 0.011*band(uv,vec2f(15,10),pixel)
        + 0.0025*chips + 0.00035*grit;
    // Tear the edges at millimetre scale without bending entire plates.
    let splinters = band(uv, vec2f(119, 61), pixel);
    let q = uv + vec2f(drift + 0.0016*splinters, 0.041*band(uv,vec2f(6,4),pixel) + 0.003*chips + 0.002*grit);
    let spine = band(q,vec2f(12,4),pixel);
    let forks = band(q,vec2f(49,13),pixel);
    let main = plate(q,vec2f(9,3));
    let split = plate(q,vec2f(14,7));
    let scales = p.x.y / (0.018 + p.x.y);
    let large = retained(10.0*size);
    let small = retained(22.0*size);
    // At zero axial scale the stem carries only wandering longitudinal
    // ridges. Introduce transverse boundaries as the spacing resolves.
    let shoulder = bevel(main.x)*large*smoothstep(0.0,0.012,p.x.y);
    let flake = bevel(split.x)*small;
    let overlap = split.y*smoothstep(0.0,0.13,split.x)*small;
    let cut = 0.20 - (1.0-smoothstep(0.01,0.26,abs(spine+0.21*forks)));
    let crosscut = band(q,vec2f(8,32),pixel) + 0.16*chips;
    let tear = smoothstep(0.36,0.70,crosscut) * retained(38.0*size);
    // One atlas is shared along the whole stem. Ridge spacing determines
    // the width of the underlying cuts. Age-dependent strength belongs
    // to the draw, where the local branch radius is available.
    let wide = smoothstep(0.010,0.044,p.x.x);
    let ridge = (0.32 + 0.24*broad)*shoulder + 0.12*coarse + 0.14*spine + 0.080*forks
        + (0.105 + 0.13*wide)*cut*retained(30.0*size);
    let plates = scales*((0.43-0.29*long)*flake + 0.22*overlap - 0.15*tear);
    let loose = p.z.w + (1.0 - p.z.w)*p.x.z;
    let skin = loose*long*smoothstep(0.0,0.002,p.x.x);
    let curl = smoothstep(0.18,0.49,crosscut) - 1.45*smoothstep(0.44,0.68,crosscut);
    // A broken slit inside the broad bevel and a lifted, undercut
    // margin on smaller flakes. Average the narrow cut out before
    // the shoulder, keeping the low-frequency silhouette intact.
    let slit = (1.0 - smoothstep(0.012,0.10,main.x)) * retained(140.0*size);
    let fracture = smoothstep(-0.6,0.28,forks + 0.4*chips);
    let scale_edge = split.x + 0.035*splinters;
    let lip = smoothstep(0.02,0.11,scale_edge) - smoothstep(0.11,0.29,scale_edge);
    let flakes = (lip * (0.36 + split.y) - (1.0 - smoothstep(0.0,0.08,scale_edge)))
        * retained(191.0*size);
    let broken = scales * (0.11*flakes - 0.19*slit*(0.35 + 0.65*fracture));
    let bark = smoothstep(0.0,0.02,p.x.x) * ((ridge+plates+broken)*(1.0-0.97*loose)
        + skin*curl*retained(43.0*size)*0.24);
    let fibre = mix(band(q,vec2f(237,53),pixel),band(q,vec2f(127,29),pixel),
        p.y.w/(0.005+p.y.w));
    // A bundle spans several strands. Follow the broad drift without
    // moving the whole bundle with each subpixel chip or pore.
    let run = uv + vec2f(0.012 * coarse, 0.004 * chips);
    let bundles = band(run, vec2f(48, 12), pixel);
    let folds = band(run, vec2f(18, 6), pixel);
    let creases = band(run, vec2f(7, 38), pixel);
    // Where furrows already break up the surface, the exposed fibres
    // occupy a smaller fraction of its projected area.
    let amount = p.z.x * p.y.w / (0.001 + p.y.w) * (1.0 - 0.55*wide);
    let grain = amount * (0.37*fibre + 0.20*grit + 1.31*bundles + 1.14*folds + 0.50*creases);
    let stripe = band(uv+vec2f(0,0.001*chips),vec2f(11,93),pixel);
    // Wider tears remain after the narrow pores disappear. Use the
    // unwarped axial coordinate so the strips follow the circumference.
    let paper = band(uv + vec2f(0,0.004*coarse),vec2f(8,31),pixel);
    let dashes = loose * (0.67*smoothstep(0.26,0.80,stripe)*retained(102.0*size)
        + 1.45*smoothstep(0.24,0.67,paper)*retained(32.0*size));
    // Split bundles into individual vertical fibres. Pores cut
    // across them and leave a thin raised rim on peeling skins.
    let strand = band(run + vec2f(0.001*forks,0), vec2f(383,71), pixel);
    let threads = amount * (0.86*fibre + 0.92*strand + 0.33*splinters);
    // Split the exposed face where a dry scale starts to come loose.
    // A few splinters remain attached across the cut.
    let split_line = abs(forks + 0.24*splinters + 0.14*strand);
    let split_mask = (1.0 - smoothstep(0.01,0.17,split_line)) * smoothstep(-0.5,0.4,chips);
    let dry = scales * smoothstep(0.0,0.02,p.x.x) * (1.0-loose) * retained(342.0*size);
    let fray = dry * (0.27*strand + 0.16*grit + 0.045 - 0.78*split_mask);
    let pore = stripe + 0.11*grit;
    let rim = smoothstep(0.22,0.40,pore) - 1.65*smoothstep(0.40,0.57,pore);
    let rolled = loose * rim * retained(190.0*size);
    return vec3f(bark + 0.075*grain + 0.023*threads + 0.023*rolled,
        grain + threads + fray + 0.23*rolled - 0.36*dashes - 0.34*skin*tear,
        (0.43*chips + 0.44*grit + 0.24*fibre*p.z.x*p.y.w/(0.001+p.y.w))
            * smoothstep(0.0,0.002,p.x.x+p.y.w*p.z.x));
}

fn colony(field: f32, coverage: f32, keep: f32) -> f32 {
    let mask = mix(smoothstep(0.61, 0.82, field), smoothstep(0.08, 0.32, field), coverage);
    return mix(mix(0.034, 0.33, coverage), mask, keep);
}

fn bark_texel(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair {
    let h = relief(uv, footprint, p);
    let dx = vec2f(0.5 * footprint.x, 0.0);
    let dy = vec2f(0.0, 0.5 * footprint.y);
    let gradient = vec2f(
        relief(uv + dx, footprint, p).x - relief(uv - dx, footprint, p).x,
        relief(uv + dy, footprint, p).x - relief(uv - dy, footprint, p).x);
    // The narrow lips cannot keep their full slope beyond the base
    // texel. Preserve broad relief and fade the steep component first.
    let resolved = 1.0 - smoothstep(1.0, 4.0, 1024.0 * footprint.x);
    let slope = mix(0.0068, 0.0060, resolved);
    let normal = normalize(vec3f(-slope * gradient / (footprint * vec2f(0.36, 0.48)), 1.0));
    let recess = smoothstep(0.04, 0.53, -h.x);
    let pocket = recess * (1.0 - recess);
    let cavity = 1.0 - p.y.z * (recess + 0.45*pocket);
    // Crossfade two fixed patch scales. Each octave returns to its
    // own areal mean once its outline is smaller than a pixel.
    let flecks = -band(uv, vec2f(34,42), footprint) + 0.15 * h.z + 0.16*pocket;
    let islands = -band(uv, vec2f(7,9), footprint) + 0.15 * h.z + 0.16*pocket;
    let coverage = p.z.z * p.z.y / (0.008 + p.z.y);
    // The small high-contrast colonies appear first, then spread.
    let cover = mix(colony(flecks, coverage, retained(52.0 * footprint.x)),
        colony(islands, coverage, retained(13.0 * footprint.x)), p.z.y / (0.035 + p.z.y));
    let lichen = cover * smoothstep(0.0, 0.08, coverage);
    let micro = h.z + 0.38 * band(uv, vec2f(5,6), footprint);
    // The mature endpoint of roughness. Only the draw knows how much
    // of that endpoint this part of the tree has actually reached.
    let rough = p.y.x + p.y.y * (recess * (0.5 + 0.5 * p.x.w * smoothstep(0.0,0.002,p.x.x))
        - 1.65 * h.x + 0.36 * h.y + 0.4*pocket);
    let centre = 128.0 / 255.0;
    return SurfacePair(vec4f(centre + normal.xy * (127.0 / 255.0), centre + h.x, cavity),
        vec4f(rough, lichen, centre + 0.5 * h.y, centre + 0.5 * micro));
}

// Integrate slopes and occlusion together. Rebuilding a single normal
// from the mean height of a cut misses the opposite slopes of its lips.
fn evaluate(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair {
    let count = select(1u, 2u, footprint.x >= 4.0 / 1024.0);
    let step = footprint / f32(count);
    var sum: SurfacePair;
    for (var y = 0u; y < count; y++) {
        for (var x = 0u; x < count; x++) {
            let site_uv = uv - 0.5 * footprint + (vec2f(f32(x), f32(y)) + 0.5) * step;
            let sample = bark_texel(site_uv, step, p);
            sum.a += sample.a;
            sum.b += sample.b;
        }
    }
    return SurfacePair(sum.a / f32(count * count), sum.b / f32(count * count));
}
