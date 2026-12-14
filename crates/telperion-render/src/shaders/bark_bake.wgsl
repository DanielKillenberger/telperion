// Multi-pass fracture-mechanics bark synthesis (1024^2 periodic tile covering
// 36 by 48 cm of bark). Only integer lattice sites contribute entropy; no
// static textures, species branches, or cache layer indices exist anywhere.
//
// Pass 1 (bake_height):    sheared flat-topped stepped fracture plates, crisp
//                          hoop-tension fissures, torn fibrous bridges,
//                          peeling paper lips, and cork micro-flecking -> Rgba16Float.
// Pass 2 (bake_curvature): directional slope-blur fracture erosion, multi-scale
//                          Laplacian curvature, and 8-direction horizon cavity AO
//                          -> Rgba16Float.
// Pass 3 (bake_surface):   Scharr normal, eroded height, cavity AO, biological
//                          roughness, radial/Voronoi chalky lichen rosettes,
//                          fibrous contrast, and mm-scale flecking -> mip 0.
// Pass 4 (bake_mip):       periodic 4x4 symmetric tent mip chain with Toksvig
//                          normal-variance roughness preservation -> mips 1..10.

@group(1) @binding(0) var scratch_out: texture_storage_2d<rgba16float, write>;
@group(1) @binding(1) var height_in: texture_2d<f32>;
@group(1) @binding(2) var curv_in: texture_2d<f32>;
@group(1) @binding(3) var mip_src_a: texture_2d<f32>;
@group(1) @binding(4) var mip_src_b: texture_2d<f32>;

fn site(cell: vec2f, periods: vec2f) -> f32 {
    let ci = vec2i(round(cell));
    let pi = vec2i(round(periods));
    let q = vec2u(((ci % pi) + pi) % pi);
    var h = q.x * 0x9e3779b9u + q.y * 0x85ebca6bu + 0x68bc21ebu;
    h = (h ^ (h >> 16u)) * 0x7feb352du;
    h = (h ^ (h >> 15u)) * 0x846ca68bu;
    return f32(h ^ (h >> 16u)) * (2.0 / 4294967296.0) - 1.0;
}

fn site01(cell: vec2f, periods: vec2f) -> f32 {
    return 0.5 + 0.5 * site(cell, periods);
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
        mix(site(c, cells), site(c + vec2f(1.0, 0.0), cells), t.x),
        mix(site(c + vec2f(0.0, 1.0), cells), site(c + vec2f(1.0), cells), t.x),
        t.y,
    );
}

// Weighted periodic Voronoi fracture partition returning:
//   x: distance to nearest fissure edge
//   y: signed axial offset from cell centre (lifts one end of a plate/scale)
//   z: per-plate deterministic seed in [-1, 1]
//   w: distance to nearest site (for rosette/radial shapes)
fn fracture_plate(uv: vec2f, cells: vec2f) -> vec4f {
    let point = uv * cells;
    let base = floor(point);
    var first = 16.0;
    var second = 16.0;
    var axial = 0.0;
    var plate_seed = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let id = base + vec2f(f32(x), f32(y));
            let jx = site(id, cells);
            let jy = site(id + vec2f(3.0, 2.0), cells);
            let weight = mix(0.76, 1.24, site01(id + vec2f(7.0, 5.0), cells));
            let delta = (point - id - 0.5 - 0.41 * vec2f(jx, jy)) / weight;
            let d = dot(delta, delta);
            if (d < first) {
                second = first;
                first = d;
                axial = delta.y;
                plate_seed = site(id + vec2f(11.0, 13.0), cells);
            } else if (d < second) {
                second = d;
            }
        }
    }
    let f1 = sqrt(first);
    let f2 = sqrt(second);
    return vec4f(f2 - f1, axial, plate_seed, f1);
}

// Flat-topped, sheared fracture plateau (replaces soft Voronoi pillows).
// Steep fractured cliff wall with broad flat-ish plateau top; stratified
// exfoliation ledges and micro-cracks sculpt the normal & curvature passes.
fn fracture_plateau(edge: f32) -> f32 {
    let cliff = smoothstep(0.016, 0.10, edge);
    let shoulder = smoothstep(0.075, 0.28, edge);
    let crown = smoothstep(0.20, 0.62, edge);
    return 0.54 * cliff + 0.27 * shoulder + 0.19 * crown - 0.68;
}

// Stratified cork exfoliation terrace signal for crisp stepped normal & lip shading.
fn terrace_steps(edge: f32, strata_seed: f32) -> f32 {
    let base = smoothstep(0.012, 0.34, edge);
    let levels = 3.5 + 0.6 * strata_seed;
    let scaled = base * levels;
    let step_h = (floor(scaled) + smoothstep(0.0, 0.28, fract(scaled))) / levels;
    let flank = smoothstep(0.015, 0.08, edge) * (1.0 - smoothstep(0.18, 0.44, edge));
    return (step_h - base) * flank;
}

// Radial scalloped crustose lichen rosette field on the periodic torus.
fn rosette_field(uv: vec2f, cells: vec2f, micro_warp: f32) -> f32 {
    let point = uv * cells;
    let base = floor(point);
    var best = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let id = base + vec2f(f32(x), f32(y));
            let jx = site(id + vec2f(19.0, 7.0), cells);
            let jy = site(id + vec2f(5.0, 23.0), cells);
            let phase = site(id + vec2f(31.0, 17.0), cells) * 6.2831853;
            let radius_bias = site01(id + vec2f(13.0, 29.0), cells);
            let delta = point - id - 0.5 - 0.38 * vec2f(jx, jy);
            let dist = length(delta);
            let ang = atan2(delta.y, delta.x);
            let lobes = 1.0 + 0.20 * cos(5.0 * ang + phase)
                + 0.13 * sin(8.0 * ang - 1.7 * phase)
                + 0.08 * micro_warp;
            let r_norm = dist / max(0.32 * lobes * (0.65 + 0.65 * radius_bias), 0.05);
            let score = (1.0 - clamp(r_norm, 0.0, 1.5)) * (0.55 + 0.45 * radius_bias);
            best = max(best, score);
        }
    }
    return best;
}

// Pass 1: fracture-mechanics height field + fibrous strands + plate identity + micro-fleck.
fn synthesize_height(uv: vec2f, pixel: vec2f, p: BakeInputs) -> vec4f {
    let size = max(pixel.x, pixel.y);
    let ridged = smoothstep(0.0, 0.02, p.x.x);
    let broad = p.x.x / (0.026 + p.x.x);
    let long_plate = p.x.y / (0.065 + p.x.y);
    let scales = p.x.y / (0.018 + p.x.y);
    let wide = smoothstep(0.010, 0.044, p.x.x);
    let peel_skin = smoothstep(0.0, 0.08, p.z.w);
    let pore_skin = smoothstep(0.0, 0.35, p.x.z);
    let loose = 1.0 - (1.0 - peel_skin) * (1.0 - pore_skin);
    let skin = loose * long_plate * smoothstep(0.0, 0.002, p.x.x);

    // Multi-scale domain warp: hoop-tension meander + crisp periodic oblique fracture shear.
    // Every linear shear shifts the lattice by an exact integer across uv + (0, 1) / (1, 0)
    // so repeating the 1024^2 atlas is 100% seam-free on both axes.
    let coarse = band(uv, vec2f(5.0, 4.0), pixel);
    let med = band(uv, vec2f(15.0, 10.0), pixel);
    let chips = band(uv, vec2f(41.0, 43.0), pixel);
    let splinters = band(uv, vec2f(119.0, 61.0), pixel);
    let grit = band(uv, vec2f(223.0, 197.0), pixel);
    let oblique = band(vec2f(uv.x + uv.y, 2.0 * uv.y), vec2f(8.0, 3.0), pixel);
    let drift_x = 0.030 * coarse + 0.012 * med + 0.007 * oblique + 0.0030 * chips + 0.0018 * splinters;
    let drift_y = 0.036 * band(uv, vec2f(6.0, 4.0), pixel) + 0.004 * chips + 0.002 * grit;
    let q = uv + vec2f(drift_x, drift_y);

    // Longitudinal hoop-tension ridge network & periodic oblique fork cracks.
    let spine = band(q, vec2f(12.0, 4.0), pixel);
    let forks_meso = band(q, vec2f(26.0, 9.0), pixel);
    let forks = band(q, vec2f(47.0, 13.0), pixel);
    let oblique_crack = band(vec2f(q.x + q.y, 2.0 * q.y), vec2f(12.0, 3.0), pixel);

    // Primary and secondary sheared fracture plates.
    let main = fracture_plate(q, vec2f(8.0, 3.0));
    let split = fracture_plate(q + vec2f(0.17, 0.23), vec2f(14.0, 7.0));
    let sub_flake = fracture_plate(q + vec2f(0.41, 0.13), vec2f(29.0, 13.0));

    // Chip plate borders at meso fracture scale in the height field; finer
    // torn fibrils, chips, and splinters drive the normal map & fibre contrast in Pass 3.
    let edge_tear = 0.016 * med + 0.008 * oblique;
    let main_edge = max(main.x + edge_tear, 0.0);
    let split_edge = max(split.x + 0.014 * med, 0.0);

    let main_plateau = fracture_plateau(main_edge) * smoothstep(0.0, 0.012, p.x.y);
    let split_plateau = fracture_plateau(split_edge);
    let strata_detail = terrace_steps(main_edge, main.z) * smoothstep(0.0, 0.012, p.x.y)
        + 0.75 * scales * terrace_steps(split_edge, split.z);

    // Proudness and subtle shingle overlap per fractured plate.
    let main_proud = 0.12 * main.z * smoothstep(0.02, 0.10, main_edge);
    let overlap = split.y * smoothstep(0.0, 0.12, split_edge) * 0.24;

    // Crisp V-notched vertical & oblique hoop-tension fissures.
    let tension_line = abs(spine + 0.24 * forks_meso + 0.16 * oblique_crack);
    let v_fissure = 1.0 - smoothstep(0.008, 0.19, tension_line);
    let main_slit = 1.0 - smoothstep(0.010, 0.10, main_edge);
    let split_slit = 1.0 - smoothstep(0.010, 0.085, split_edge);
    let fracture_var = smoothstep(-0.55, 0.35, forks_meso + 0.35 * med);

    // Torn fibrous wood strands bridging across the fissure lips + crisp dry
    // surface stress cracks across the flat plate tops (sculpt normal & contrast).
    let bridge_zone = smoothstep(0.004, 0.032, main_edge) * (1.0 - smoothstep(0.038, 0.155, main_edge));
    let bridge_fine = smoothstep(0.02, 0.58,
        0.55 * (1.0 - abs(band(q, vec2f(173.0, 19.0), pixel)))
        + 0.45 * (1.0 - abs(band(q, vec2f(311.0, 31.0), pixel))) - 0.35);
    let craze_a = 1.0 - smoothstep(0.015, 0.13, abs(band(q + vec2f(0.05 * splinters, 0.0), vec2f(67.0, 17.0), pixel)));
    let craze_b = 1.0 - smoothstep(0.012, 0.11, abs(band(q + vec2f(0.0, 0.04 * chips), vec2f(19.0, 73.0), pixel)));
    let plate_craze = smoothstep(0.06, 0.18, main_edge) * (0.58 * craze_a + 0.42 * craze_b);
    let rough_cork = 0.55 * (1.0 - abs(band(q, vec2f(157.0, 41.0), pixel)))
        + 0.45 * band(q, vec2f(277.0, 113.0), pixel);

    // Transverse fracture checks cutting across tall vertical plates.
    let crosscut = band(q, vec2f(8.0, 32.0), pixel) + 0.12 * med;
    let tear = smoothstep(0.32, 0.68, crosscut);

    // Raised sharp flake lip right behind a peeling split margin (feeds normal & curvature).
    let flake_lip = (smoothstep(0.018, 0.075, split_edge) - smoothstep(0.075, 0.21, split_edge))
        * (0.45 + 0.55 * split.y);

    // Fibrous cork grain or broad elongated plates drive deep vertical oak/willow
    // hoop-tension fissures; non-fibrous small-plate barks (e.g. Scots pine) stay
    // in the shallow flaky overlapping plate regime with zero deep oak furrows.
    // Effective grain vanishes continuously at either zero grain scale or zero strength.
    let eff_grain = p.z.x * p.y.w / (0.001 + p.y.w);
    let fibrous = smoothstep(0.0, 0.10, eff_grain);
    let oak_furrow = max(fibrous, smoothstep(0.052, 0.14, p.x.y));

    let ridge_h = mix(0.28, 0.36 + 0.24 * broad, oak_furrow) * main_plateau
        + main_proud * mix(0.55, 1.0, oak_furrow)
        + 0.12 * coarse * mix(0.45, 1.0, oak_furrow)
        + 0.14 * spine * oak_furrow
        - (0.14 + 0.15 * wide) * oak_furrow * v_fissure
        - mix(0.05, 0.24, oak_furrow) * main_slit * (0.45 + 0.55 * fracture_var);

    let plate_h = mix(0.65 * scales, scales, oak_furrow) * (
        mix(0.32, 0.42 - 0.24 * long_plate, oak_furrow) * split_plateau
        + overlap * mix(0.75, 1.0, oak_furrow)
        - mix(0.045, 0.14, oak_furrow) * split_slit
        - mix(0.04, 0.13, oak_furrow) * tear
    );

    // Smooth/papery peeling bark regime (birch, cherry): delicate horizontal strata
    // and crisp curled paper edges with ZERO oak furrows and sleek cylinder height.
    let paper_curl = smoothstep(0.18, 0.46, crosscut) - 1.50 * smoothstep(0.43, 0.66, crosscut);
    let paper_strata = band(uv + vec2f(0.0, 0.005 * coarse), vec2f(7.0, 33.0), pixel);
    let paper_fine = band(uv + vec2f(0.0, 0.002 * med), vec2f(13.0, 149.0), pixel);
    let stripe = band(uv + vec2f(0.0, 0.0012 * chips), vec2f(11.0, 93.0), pixel);
    let pore = stripe + 0.12 * grit;
    let rim = smoothstep(0.22, 0.39, pore) - 1.65 * smoothstep(0.39, 0.56, pore);
    let dashes = loose * (0.68 * smoothstep(0.26, 0.78, stripe)
        + 1.38 * smoothstep(0.24, 0.66, paper_strata));

    let bark_h = ridged * (
        (ridge_h + plate_h) * (1.0 - loose)
        + skin * paper_curl * 0.024
    );

    // Fine vertical cork fibres & bundles (dormant when bark_grain_strength == 0).
    let grain_on = p.z.x * p.y.w / (0.001 + p.y.w);
    let fibre = mix(
        band(q, vec2f(237.0, 53.0), pixel),
        band(q, vec2f(127.0, 29.0), pixel),
        p.y.w / (0.005 + p.y.w),
    );
    let run = uv + vec2f(0.012 * coarse, 0.004 * chips);
    let bundles = band(run, vec2f(48.0, 12.0), pixel);
    let folds = band(run, vec2f(18.0, 6.0), pixel);
    let creases = band(run, vec2f(7.0, 38.0), pixel);
    let strand = band(run + vec2f(0.0012 * forks, 0.0), vec2f(383.0, 71.0), pixel);
    let amount = grain_on * (1.0 - 0.50 * wide);
    let grain = amount * (0.38 * fibre + 0.20 * grit + 1.25 * bundles + 1.08 * folds + 0.48 * creases);
    let threads = amount * (0.88 * fibre + 0.96 * strand + 0.34 * splinters);

    // Dry scale fraying + micro-splinter cracks on mature bark faces.
    let split_line = abs(forks + 0.25 * splinters + 0.15 * strand);
    let split_mask = (1.0 - smoothstep(0.01, 0.16, split_line)) * smoothstep(-0.45, 0.40, chips);
    let dry = scales * ridged * (1.0 - loose);
    let fray = dry * (0.30 * strand + 0.18 * grit + 0.04 - 0.82 * split_mask);

    let total_h = bark_h + 0.060 * grain + 0.016 * loose * rim;
    let micro_relief = ridged * (1.0 - loose) * (
        0.52 * bridge_zone * bridge_fine
        + 0.65 * strata_detail
        + 0.45 * scales * flake_lip
        - 0.34 * plate_craze
        + 0.22 * (rough_cork - 0.25)
        + 0.14 * (sub_flake.x - 0.32) * splinters
    );
    let fibre_signal = grain + threads + fray
        + loose * (0.24 * rim + 0.22 * skin * paper_curl + 0.12 * paper_fine - 0.36 * dashes - 0.32 * skin * tear)
        + 0.48 * micro_relief;

    // Per-plate tonal variation aligned 1:1 with the fracture plates (zero sticker mismatch).
    let plate_tone = ridged * (1.0 - loose) * (0.14 * main.z + 0.08 * split.z * scales - 0.14 * plate_craze);

    // Dense mm-scale cork flecking (breaks smooth CG gradients).
    let fleck_hi = band(uv, vec2f(317.0, 293.0), pixel);
    let fleck_pin = band(uv + vec2f(0.13, 0.29), vec2f(461.0, 419.0), pixel);
    let micro_fleck = (0.34 * chips + 0.34 * grit + 0.24 * fleck_hi + 0.18 * fleck_pin + 0.22 * fibre * grain_on)
        * smoothstep(0.0, 0.002, p.x.x + p.y.w * p.z.x);

    return vec4f(total_h, fibre_signal, plate_tone, micro_fleck);
}

fn load_wrap(tex: texture_2d<f32>, coord: vec2i, extent: vec2i) -> vec4f {
    let w = ((coord % extent) + extent) % extent;
    return textureLoad(tex, w, 0);
}

fn sample_wrap_linear(tex: texture_2d<f32>, pos: vec2f, extent: vec2i) -> vec4f {
    let f = floor(pos);
    let t = pos - f;
    let c = vec2i(f);
    let a = load_wrap(tex, c, extent);
    let b = load_wrap(tex, c + vec2i(1, 0), extent);
    let d = load_wrap(tex, c + vec2i(0, 1), extent);
    let e = load_wrap(tex, c + vec2i(1, 1), extent);
    return mix(mix(a, b, t.x), mix(d, e, t.x), t.y);
}

// Pass 1 entry: 1024x1024 fracture-mechanics height + fibres + plate tone + flecking.
@compute @workgroup_size(8, 8)
fn bake_height(@builtin(global_invocation_id) id: vec3u) {
    let extent = textureDimensions(scratch_out);
    if (any(id.xy >= extent)) { return; }
    let footprint = 1.0 / vec2f(extent);
    let uv = (vec2f(id.xy) + 0.5) * footprint;
    let h = synthesize_height(uv, footprint, params);
    textureStore(scratch_out, id.xy, h);
}

// Pass 2 entry: directional slope-blur erosion, multi-scale Laplacian curvature,
// and 8-direction multi-radius horizon cavity AO.
@compute @workgroup_size(8, 8)
fn bake_curvature(@builtin(global_invocation_id) id: vec3u) {
    let extent = vec2i(textureDimensions(scratch_out));
    let p = vec2i(id.xy);
    if (p.x >= extent.x || p.y >= extent.y) { return; }

    let center = load_wrap(height_in, p, extent);
    let h0 = center.x;
    let ridged = smoothstep(0.0, 0.02, params.x.x);
    let peel_skin = smoothstep(0.0, 0.08, params.z.w);
    let pore_skin = smoothstep(0.0, 0.35, params.x.z);
    let loose = 1.0 - (1.0 - peel_skin) * (1.0 - pore_skin);
    let eff_grain = params.z.x * params.y.w / (0.001 + params.y.w);
    let oak_furrow = max(smoothstep(0.0, 0.10, eff_grain), smoothstep(0.052, 0.14, params.x.y));
    let fracture_amt = ridged * (1.0 - loose) * mix(0.32, 1.0, oak_furrow);

    // 3x3 Scharr gradient of base height for directional slope-blur.
    let h_tl = load_wrap(height_in, p + vec2i(-1, -1), extent).x;
    let h_t  = load_wrap(height_in, p + vec2i( 0, -1), extent).x;
    let h_tr = load_wrap(height_in, p + vec2i( 1, -1), extent).x;
    let h_l  = load_wrap(height_in, p + vec2i(-1,  0), extent).x;
    let h_r  = load_wrap(height_in, p + vec2i( 1,  0), extent).x;
    let h_bl = load_wrap(height_in, p + vec2i(-1,  1), extent).x;
    let h_b  = load_wrap(height_in, p + vec2i( 0,  1), extent).x;
    let h_br = load_wrap(height_in, p + vec2i( 1,  1), extent).x;
    let gx = (3.0 * (h_tr - h_tl) + 10.0 * (h_r - h_l) + 3.0 * (h_br - h_bl)) * (1.0 / 32.0);
    let gy = (3.0 * (h_bl - h_tl) + 10.0 * (h_b - h_t) + 3.0 * (h_br - h_tr)) * (1.0 / 32.0);
    let g_len = length(vec2f(gx, gy));

    // Directional slope-blur (Substance Min-erosion on flanks): bilinearly stepped
    // along -grad(h) to sharpen rounded shoulders into sheared cork fracture planes
    // with zero pixel stairstepping.
    var eroded = h0;
    if (fracture_amt > 0.001 && g_len > 1e-4) {
        let dir = vec2f(gx, gy) / g_len;
        let jitter = 0.82 + 0.36 * clamp(0.5 + 0.8 * center.z, 0.0, 1.0);
        var min_h = h0;
        let pf = vec2f(p);
        let radii = array<f32, 3>(1.5, 3.5, 6.0);
        for (var i = 0; i < 3; i++) {
            let s = sample_wrap_linear(height_in, pf - dir * (radii[i] * jitter), extent).x;
            min_h = min(min_h, mix(h0, s, 0.60 - 0.12 * f32(i)));
        }
        // Erode flanks and shoulders while preserving sharp flat ridge crests.
        let slope_weight = smoothstep(0.004, 0.045, g_len) * fracture_amt;
        eroded = mix(h0, min_h, 0.48 * slope_weight);
    }

    // Explicit multi-scale finite-difference Laplacian curvature at r = 1, 3, 8 px.
    let avg1 = 0.25 * (h_l + h_r + h_t + h_b);
    let avg3 = 0.25 * (
        load_wrap(height_in, p + vec2i(-3, 0), extent).x
        + load_wrap(height_in, p + vec2i( 3, 0), extent).x
        + load_wrap(height_in, p + vec2i( 0, -3), extent).x
        + load_wrap(height_in, p + vec2i( 0,  3), extent).x
    );
    let avg8 = 0.25 * (
        load_wrap(height_in, p + vec2i(-8, 0), extent).x
        + load_wrap(height_in, p + vec2i( 8, 0), extent).x
        + load_wrap(height_in, p + vec2i( 0, -8), extent).x
        + load_wrap(height_in, p + vec2i( 0,  8), extent).x
    );
    let curv = 0.45 * (eroded - avg1) + 0.35 * (eroded - avg3) + 0.20 * (eroded - avg8);

    // 8-direction multi-radius horizon cavity AO.
    let dirs = array<vec2i, 8>(
        vec2i( 1,  0), vec2i(-1,  0), vec2i( 0,  1), vec2i( 0, -1),
        vec2i( 1,  1), vec2i(-1,  1), vec2i( 1, -1), vec2i(-1, -1),
    );
    let dir_inv = array<f32, 8>(1.0, 1.0, 1.0, 1.0, 0.7071, 0.7071, 0.7071, 0.7071);
    var horizon_occ = 0.0;
    for (var d = 0; d < 8; d++) {
        var max_tan = 0.0;
        let off2 = dirs[d] * 2;
        let off6 = dirs[d] * 6;
        let off14 = dirs[d] * 14;
        let s2 = (load_wrap(height_in, p + off2, extent).x - eroded) * (dir_inv[d] * 1.65);
        let s6 = (load_wrap(height_in, p + off6, extent).x - eroded) * (dir_inv[d] * 0.95);
        let s14 = (load_wrap(height_in, p + off14, extent).x - eroded) * (dir_inv[d] * 0.52);
        max_tan = max(0.0, max(s2, max(s6, s14)));
        horizon_occ += clamp(max_tan * 2.8, 0.0, 1.0);
    }
    horizon_occ *= 0.125;

    let recess = smoothstep(0.03, 0.48, -eroded);
    let pocket = recess * (1.0 - recess);
    let combined_occ = clamp(0.55 * horizon_occ + 0.45 * (recess + 0.42 * pocket), 0.0, 1.0);
    let cavity = 1.0 - params.y.z * combined_occ;

    // Deep fresh crevice mask for warm inner bark exposure.
    let fissure_mask = smoothstep(0.06, 0.34, -eroded) * smoothstep(0.01, -0.055, curv) * fracture_amt;

    textureStore(scratch_out, id.xy, vec4f(eroded, curv, cavity, fissure_mask));
}

fn colony(field: f32, coverage: f32, keep: f32) -> f32 {
    let mask = mix(smoothstep(0.58, 0.80, field), smoothstep(0.10, 0.34, field), coverage);
    return mix(mix(0.034, 0.33, coverage), mask, keep);
}

// Pass 3 entry: bake final mip 0 (1024x1024) normal, height, cavity, roughness,
// radial lichen rosettes, fibrous/plate contrast, and curvature-enhanced flecking.
@compute @workgroup_size(8, 8)
fn bake_surface(@builtin(global_invocation_id) id: vec3u) {
    let extent = vec2i(textureDimensions(out_a));
    let p = vec2i(id.xy);
    if (p.x >= extent.x || p.y >= extent.y) { return; }

    let footprint = 1.0 / vec2f(extent);
    let uv = (vec2f(id.xy) + 0.5) * footprint;
    let h_rec = load_wrap(height_in, p, extent);
    let c_rec = load_wrap(curv_in, p, extent);

    let eroded = c_rec.x;
    let curv = c_rec.y;
    let cavity = c_rec.z;
    let fissure_mask = c_rec.w;

    // 3x3 Scharr normal directly from the slope-blurred fracture height + fine
    // fibrous strands & torn bridge micro-relief from Pass 1 (`height_in.y`).
    let tl = load_wrap(curv_in, p + vec2i(-1, -1), extent).x;
    let t  = load_wrap(curv_in, p + vec2i( 0, -1), extent).x;
    let tr = load_wrap(curv_in, p + vec2i( 1, -1), extent).x;
    let l  = load_wrap(curv_in, p + vec2i(-1,  0), extent).x;
    let r  = load_wrap(curv_in, p + vec2i( 1,  0), extent).x;
    let bl = load_wrap(curv_in, p + vec2i(-1,  1), extent).x;
    let b  = load_wrap(curv_in, p + vec2i( 0,  1), extent).x;
    let br = load_wrap(curv_in, p + vec2i( 1,  1), extent).x;
    let gx = (3.0 * (tr - tl) + 10.0 * (r - l) + 3.0 * (br - bl)) * (1.0 / 16.0);
    let gy = (3.0 * (bl - tl) + 10.0 * (b - t) + 3.0 * (br - tr)) * (1.0 / 16.0);
    let fl = load_wrap(height_in, p + vec2i(-1, 0), extent).y;
    let fr = load_wrap(height_in, p + vec2i( 1, 0), extent).y;
    let ft = load_wrap(height_in, p + vec2i( 0, -1), extent).y;
    let fb = load_wrap(height_in, p + vec2i( 0,  1), extent).y;
    let fg = 0.070 * vec2f(fr - fl, fb - ft);

    let normal = normalize(vec3f(-0.0066 * (vec2f(gx, gy) + fg) / (footprint * vec2f(0.36, 0.48)), 1.0));

    // Radial/Voronoi chalky lichen rosettes growing preferentially on convex ridge crests.
    let coverage = params.z.z * params.z.y / (0.008 + params.z.y);
    let ridge_bias = 0.24 * clamp(curv * 4.5, -0.35, 0.55) + 0.14 * clamp(eroded, -0.35, 0.35);
    let small_ros = rosette_field(uv, vec2f(22.0, 28.0), h_rec.w) + ridge_bias;
    let large_ros = rosette_field(uv, vec2f(7.0, 9.0), h_rec.w) + ridge_bias;
    let cover = mix(
        colony(small_ros, coverage, 1.0),
        colony(large_ros, coverage, 1.0),
        params.z.y / (0.035 + params.z.y),
    );
    let lichen = cover * smoothstep(0.0, 0.08, coverage);

    // Biological roughness: weathered dusty cork on convex edges/ridges, matte chalky
    // on lichen rosettes, and mature furrow roughness modulation (isolating p.x.w).
    let recess = smoothstep(0.04, 0.53, -eroded);
    let pocket = recess * (1.0 - recess);
    let convex_wear = smoothstep(0.006, 0.065, curv);
    let base_rough = params.y.x + params.y.y * (
        recess * (0.5 + 0.5 * params.x.w * smoothstep(0.0, 0.002, params.x.x))
        - 1.35 * eroded
        + 0.34 * h_rec.y
        + 0.35 * pocket
        + 0.38 * convex_wear
    );
    let rough = saturate(mix(base_rough, 0.95, 0.65 * lichen));

    // Multi-layer surface contrast encoded into out_b.zw:
    //   out_b.z: fibrous strands + aligned fracture plate tone + convex edge wear
    //   out_b.w: dense mm-scale pigment flecking + sharp flake lip curvature + fissure cue
    let broad_var = 0.28 * band(uv, vec2f(5.0, 6.0), footprint);
    let detail_z = h_rec.y + h_rec.z + 0.30 * convex_wear - 0.14 * fissure_mask;
    let detail_w = 0.85 * h_rec.w + broad_var + 0.42 * clamp(curv * 4.5, -0.38, 0.55);

    let centre = 128.0 / 255.0;
    textureStore(
        out_a,
        id.xy,
        vec4f(centre + normal.xy * (127.0 / 255.0), clamp(centre + eroded, 0.0, 1.0), cavity),
    );
    textureStore(
        out_b,
        id.xy,
        vec4f(rough, lichen, clamp(centre + 0.5 * detail_z, 0.0, 1.0), clamp(centre + 0.5 * detail_w, 0.0, 1.0)),
    );
}

// Pass 4 entry: periodic 4x4 symmetric tent-filtered mip downsample (weights
// [1, 3, 3, 1] / 8 per axis). Every source texel carries exact equal total
// weight (1/4), conserving exact areal means across all 11 mips while giving
// strong Nyquist anti-aliasing for height, normals, and cavity, plus Toksvig
// normal-variance roughness preservation.
@compute @workgroup_size(8, 8)
fn bake_mip(@builtin(global_invocation_id) id: vec3u) {
    let extent = textureDimensions(out_a);
    if (any(id.xy >= extent)) { return; }

    let src_extent = vec2i(textureDimensions(mip_src_a));
    let base = vec2i(id.xy * 2u);
    let w = array<f32, 4>(0.125, 0.375, 0.375, 0.125);
    let off = array<i32, 4>(-1, 0, 1, 2);

    var a_avg = vec4f(0.0);
    var b_avg = vec4f(0.0);
    var n_mean = vec2f(0.0);
    var n_sq = 0.0;
    let centre = 128.0 / 255.0;
    let inv = 255.0 / 127.0;

    for (var j = 0; j < 4; j++) {
        for (var i = 0; i < 4; i++) {
            let wt = w[i] * w[j];
            let coord = base + vec2i(off[i], off[j]);
            let a = load_wrap(mip_src_a, coord, src_extent);
            let b = load_wrap(mip_src_b, coord, src_extent);
            a_avg += wt * a;
            b_avg += wt * b;
            let n = (a.xy - centre) * inv;
            n_mean += wt * n;
            n_sq += wt * dot(n, n);
        }
    }

    // Toksvig normal variance keeps distant bark matte rather than glossy, and
    // gently relaxes sub-texel cliff slope energy into roughness so nonlinear
    // dot(N, L) shading stays alias-free across mip transitions while mip 0
    // retains full fractured sharpness.
    let n_var = max(n_sq - dot(n_mean, n_mean), 0.0);
    b_avg.x = saturate(b_avg.x + min(0.14, 0.34 * n_var));
    let slope_keep = 1.0 / (1.0 + 0.60 * n_var);
    a_avg.x = centre + (a_avg.x - centre) * slope_keep;
    a_avg.y = centre + (a_avg.y - centre) * slope_keep;

    // At 2x2 and 1x1 mips the tile spans less than a texel; settle normal flat.
    if (extent.x <= 2u) {
        a_avg.x = centre;
        a_avg.y = centre;
    }

    textureStore(out_a, id.xy, a_avg);
    textureStore(out_b, id.xy, b_avg);
}

// Prelude hook required by material_bake.wgsl (shared with leaf_bake.wgsl via shaders.rs);
// runtime bark baking always dispatches the 4-pass Graph (bake_height -> bake_curvature -> bake_surface -> bake_mip).
fn evaluate(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair {
    let h = synthesize_height(uv, footprint, p);
    let centre = 128.0 / 255.0;
    return SurfacePair(
        vec4f(centre, centre, clamp(centre + h.x, 0.0, 1.0), 1.0),
        vec4f(p.y.x, 0.0, clamp(centre + 0.5 * h.y, 0.0, 1.0), clamp(centre + 0.5 * h.w, 0.0, 1.0)),
    );
}
