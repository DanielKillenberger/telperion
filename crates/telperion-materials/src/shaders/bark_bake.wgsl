// Multi-pass directional stress-field bark synthesis (1024^2 periodic tile
// covering 36 by 48 cm of bark). Replaces Voronoi cellular tiling with a
// physically inspired radial-growth circumferential hoop-tension fracture model:
//
// Pass 1 (bake_height):    dense craggy axial/helical primary tension fissures,
//                          sharp ridge-bounded branching/tapering cross-cracks,
//                          asymmetric lifted flake edges & micro-undercuts,
//                          healed branch-whorl knot flow deflection, ragged
//                          horizontally-taut torn lenticels, and rough cork grain.
// Pass 2 (bake_curvature): directional slope-blur fracture erosion, multi-scale
//                          Laplacian curvature, and 8-direction horizon cavity AO.
// Pass 3 (bake_surface):   Scharr normal, eroded height, cavity AO, biological
//                          roughness, crustose lichen rosettes, plate/fibre
//                          contrast, and mm-scale flecking -> mip 0.
// Pass 4 (bake_mip):       periodic 4x4 symmetric tent mip chain with Toksvig
//                          normal-variance roughness preservation -> mips 1..10.

@group(1) @binding(0) var scratch_out: texture_storage_2d<rgba16float, write>;
@group(1) @binding(1) var height_in: texture_2d<f32>;
@group(1) @binding(2) var curv_in: texture_2d<f32>;
@group(1) @binding(3) var mip_src_a: texture_2d<f32>;
@group(1) @binding(4) var mip_src_b: texture_2d<f32>;

const TAU: f32 = 6.28318530718;

// The map is laid like bricks: `material_math.wgsl::bark_lay` starts each
// repeat around the stem this share of the map's height above the one before,
// so that no plate comes back at its own height. The map is drawn with the
// same lean taken out, and nothing on the wood leans.
const COURSE: f32 = 0.38;

// The whole rows a layer of `rows` climbs from one repeat to the next.
fn climb(rows: f32) -> f32 {
    return floor(COURSE * rows + 0.5);
}

// A point of the map in a layer's own cells, upright on the wood to within
// half a row, and back.
fn laid(uv: vec2f, cells: vec2f) -> vec2f {
    return vec2f(uv.x * cells.x, uv.y * cells.y - climb(cells.y) * uv.x);
}

fn unlaid(p: vec2f, cells: vec2f) -> vec2f {
    let x = p.x / cells.x;
    return vec2f(x, (p.y + climb(cells.y) * x) / cells.y);
}

// A column's place in its own repeat. In whole numbers: a card may divide 10
// by 10 to just under 1, and the map would not close around the stem.
fn own_column(column: i32, columns: i32) -> i32 {
    return ((column % columns) + columns) % columns;
}

fn site(cell: vec2f, periods: vec2f) -> f32 {
    let pi = vec2i(round(periods));
    var ci = vec2i(round(cell));
    ci.y += (ci.x - own_column(ci.x, pi.x)) / pi.x * i32(climb(periods.y));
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
    let p = laid(uv, cells);
    let c = floor(p);
    let f = fract(p);
    let t = f * f * (3.0 - 2.0 * f);
    return keep * mix(
        mix(site(c, cells), site(c + vec2f(1.0, 0.0), cells), t.x),
        mix(site(c + vec2f(0.0, 1.0), cells), site(c + vec2f(1.0), cells), t.x),
        t.y,
    );
}

// The height a column starts at, in rows. Rows shared around the stem line up
// into level bands, plates' ends and slow swells alike. A crack relieves the
// bark beside it, which breaks elsewhere: each column starts the golden share
// of a row off its neighbour, give or take a little.
fn start(column: f32, columns: f32, salt: f32) -> f32 {
    let own = f32(own_column(i32(column), i32(columns)));
    return fract(0.618034 * own + 0.15 * site(vec2f(own + salt, 0.0), vec2f(columns, 1.0)));
}

// A slow swell whose columns share no rows.
fn swell(uv: vec2f, cells: vec2f, pixel: vec2f) -> f32 {
    let keep = retained(max(pixel.x * cells.x, pixel.y * cells.y));
    let p = laid(uv, cells);
    let column = floor(p.x);
    var ends: array<f32, 2>;
    for (var k = 0; k < 2; k++) {
        let c = column + f32(k);
        let y = p.y - start(c, cells.x, 61.0 + cells.y);
        let f = fract(y);
        let own = vec2f(c, floor(y));
        ends[k] = mix(site(own, cells), site(own + vec2f(0.0, 1.0), cells), f * f * (3.0 - 2.0 * f));
    }
    let f = p.x - column;
    return keep * mix(ends[0], ends[1], f * f * (3.0 - 2.0 * f));
}

// Periodic branch-history knot / dormant-bud scar flow-field deflection & concentric
// healing callus rings on the [0, 1)^2 torus.
fn stress_knot_warp(uv: vec2f) -> vec3f {
    let cells = vec2f(2.0, 2.0);
    let p = laid(uv, cells);
    let base = floor(p);
    var warp = vec2f(0.0);
    var callus = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let id = base + vec2f(f32(x), f32(y));
            let live = smoothstep(0.42, 0.78, site01(id + vec2f(41.0, 13.0), cells));
            if (live <= 0.001) {
                continue;
            }
            let jx = site(id + vec2f(7.0, 19.0), cells);
            let jy = site(id + vec2f(23.0, 3.0), cells);
            let d = p - id - 0.5 - 0.28 * vec2f(jx, jy);
            let e = vec2f(d.x * 1.25, d.y * 1.85);
            let r2 = dot(e, e);
            if (r2 < 0.56) {
                let r = sqrt(r2 + 0.0025);
                let env = exp(-5.8 * r2) * live;
                warp += vec2f((d.x / max(r, 0.08)) * env * 0.026, -d.y * env * 0.020);
                let eye_pit = -exp(-22.0 * r2);
                callus += live * 0.065 * eye_pit;
            }
        }
    }
    return vec3f(warp, callus);
}

// Physical bark atlas tile dimensions (metres), matching `material_math.wgsl::bark_tile_size`.
fn bake_tile_size(ridge: f32, stretch: f32) -> vec2f {
    let tile_x = clamp(ridge * 12.0, 0.36, 1.44);
    return vec2f(tile_x, tile_x * (4.0 / 3.0) * stretch);
}

// 2D-periodic anisotropic Voronoi ridge-skeleton network on [0, 1)^2.
// Primary fissures naturally fork, weave diagonally, and merge into irregular
// braided spindle ridges with exact Euclidean distance to every Voronoi bisector.
// Uniform cell-independent metric `aniso` guarantees strict C0 continuity across
// every fissure wall and triple-junction; `y in -2..=2` prevents boundary misses.
// `cell` is vec4f(edge_dist, cell_u, cell_v, cell_seed); `across` is how squarely
// the nearest fissure is crossed by going round the stem: 1 where it runs upright.
struct Ridge { cell: vec4f, across: f32 }

fn anastomosing_ridge_field(q: vec2f, cells: vec2f, aniso: f32, seed_off: f32) -> Ridge {
    let p = laid(q, cells);
    let column = floor(p.x);
    // Each column's own cell and the place in it, left to right.
    var base: array<vec2f, 3>;
    var f: array<vec2f, 3>;
    for (var x = 0; x < 3; x++) {
        let cx = column + f32(x - 1);
        let y = p.y - start(cx, cells.x, seed_off + 43.0);
        base[x] = vec2f(cx, floor(y));
        f[x] = vec2f(p.x - cx, y - floor(y));
    }

    var best_d2 = 1e9;
    var best_r = vec2f(0.0);
    var best_id = vec2f(0.0);

    for (var y = -2; y <= 2; y++) {
        for (var x = 0; x < 3; x++) {
            let off = vec2f(0.0, f32(y));
            let id = base[x] + off;
            let jx = 0.38 * site(id + vec2f(seed_off + 3.0, 11.0), cells);
            let jy = 0.38 * site(id + vec2f(17.0, seed_off + 29.0), cells);
            let r = off + vec2f(0.5 + jx, 0.5 + jy) - f[x];
            let rm = vec2f(r.x, r.y * aniso);
            let d2 = dot(rm, rm);
            if (d2 < best_d2) {
                best_d2 = d2;
                best_r = r;
                best_id = id;
            }
        }
    }

    var edge_dist = 1e9;
    var across = 0.0;
    let mr = vec2f(best_r.x, best_r.y * aniso);
    for (var y = -2; y <= 2; y++) {
        for (var x = 0; x < 3; x++) {
            let off = vec2f(0.0, f32(y));
            let id = base[x] + off;
            let did = id - best_id;
            if (dot(did, did) < 0.5) {
                continue;
            }
            let jx = 0.38 * site(id + vec2f(seed_off + 3.0, 11.0), cells);
            let jy = 0.38 * site(id + vec2f(17.0, seed_off + 29.0), cells);
            let r = off + vec2f(0.5 + jx, 0.5 + jy) - f[x];
            let rm = vec2f(r.x, r.y * aniso);
            let diff = rm - mr;
            let diff_len = length(diff);
            if (diff_len > 1e-5) {
                let d = dot(0.5 * (mr + rm), diff / diff_len);
                if (d < edge_dist) {
                    edge_dist = d;
                    across = abs(diff.x) / diff_len;
                }
            }
        }
    }

    let cell_seed = site(best_id + vec2f(seed_off + 71.0, 37.0), cells);
    return Ridge(vec4f(max(edge_dist, 0.0), clamp(-best_r.x, -0.5, 0.5), clamp(-best_r.y, -0.5, 0.5), cell_seed), across);
}

// Irregular diagonal & horizontal cross-check fractures bounded inside each
// anastomosing ridge island. Strictly fades to 0 before Voronoi bisectors so
// zero discontinuity can cross any primary fissure wall.
// Returns vec3f(best_dy, signed_dy, taper).
fn cross_check_field(
    cell_u: f32,
    cell_v: f32,
    cell_seed: f32,
    edge_dist: f32,
    warp_y: f32,
) -> vec3f {
    let slant = 0.44 * cell_seed;
    let y_line = cell_v + slant * cell_u + warp_y;
    let c1 = -0.19 + 0.15 * sin(cell_seed * 11.3);
    let c2 = 0.23 + 0.14 * cos(cell_seed * 7.9);
    let d1 = abs(y_line - c1);
    let d2 = abs(y_line - c2);
    let best_d = min(d1, d2);
    let signed_d = select(y_line - c2, y_line - c1, d1 <= d2);
    let idx_bias = select(1.7, 0.0, d1 <= d2);
    let presence = smoothstep(-0.62, 0.20, sin(cell_seed * 19.7 + idx_bias));
    let full_cut = smoothstep(-0.35, 0.25, cos(cell_seed * 13.1 + idx_bias));
    let blind_reach = smoothstep(0.46, 0.06, edge_dist);
    let edge_guard = smoothstep(0.025, 0.11, edge_dist);
    let taper = presence * mix(blind_reach, 1.0, full_cut) * edge_guard;
    return vec3f(best_d, signed_d, taper);
}

// Steep sheared fractured cork ridge profile centered near zero for balanced crests and furrows.
fn ridge_plateau(edge: f32) -> f32 {
    let cliff = smoothstep(0.025, 0.14, edge);
    let shoulder = smoothstep(0.11, 0.30, edge);
    let crown = smoothstep(0.24, 0.52, edge);
    return 0.54 * cliff + 0.27 * shoulder + 0.19 * crown - 0.52;
}

// Stratified cork exfoliation terrace ledges along furrow flanks.
fn terrace_steps(edge: f32, strata_seed: f32) -> f32 {
    let base = smoothstep(0.012, 0.26, edge);
    let levels = 3.6 + 0.7 * strata_seed;
    let scaled = base * levels;
    let step_h = (floor(scaled) + smoothstep(0.0, 0.24, fract(scaled))) / levels;
    let flank = smoothstep(0.012, 0.065, edge) * (1.0 - smoothstep(0.16, 0.38, edge));
    return (step_h - base) * flank;
}

// Irregular horizontally-taut torn lenticels for smooth/papery bark (birch, cherry).
// Crisp splintered end-taper and jagged rims without wavy worm oscillation or geometric ellipses.
fn torn_lenticels(uv: vec2f, med: f32, chips: f32, splinters: f32, grit: f32, pixel: vec2f) -> vec3f {
    let rows_a = vec2f(5.0, 31.0);
    let rows_b = vec2f(9.0, 67.0);

    var slit_sum = 0.0;
    var rim_sum = 0.0;
    var mask_sum = 0.0;

    // Layer A: longer ragged torn horizontal lenticel strips (crisp dark charcoal contrast).
    {
        let p = laid(uv, rows_a) + vec2f(0.025 * med, 0.045 * chips + 0.035 * splinters);
        let base = floor(p);
        let fy = fract(p.y);
        let fx = fract(p.x);
        let live = smoothstep(0.36, 0.62, site01(base + vec2f(3.0, 7.0), rows_a));
        let half_len = mix(0.22, 0.46, site01(base + vec2f(11.0, 17.0), rows_a));
        let cx = 0.5 + 0.18 * site(base + vec2f(19.0, 29.0), rows_a);
        let cy = 0.5 + 0.24 * site(base + vec2f(31.0, 5.0), rows_a);
        let dx = abs(fx - cx) / max(half_len, 0.08);
        let end_tear = 1.0 - smoothstep(0.46, 0.98, dx + 0.26 * chips + 0.18 * grit);
        let half_thick = mix(0.055, 0.150, end_tear) * (1.0 + 0.38 * splinters);
        let dy = fy - cy;
        let ady = abs(dy);
        let slit = live * end_tear * (1.0 - smoothstep(0.20 * half_thick, 0.88 * half_thick, ady));
        let rim_band = smoothstep(0.65 * half_thick, 1.35 * half_thick, ady)
            * (1.0 - smoothstep(1.35 * half_thick, 2.55 * half_thick, ady));
        let lip_asym = mix(0.45, 1.15, smoothstep(-0.07, 0.07, dy));
        slit_sum += slit;
        rim_sum += live * end_tear * rim_band * lip_asym;
        mask_sum += slit * (0.82 + 0.18 * end_tear);
    }

    // Layer B: finer jagged horizontal micro-lenticels & splinter tears.
    {
        let p = laid(uv, rows_b) + vec2f(0.02 * chips, 0.04 * splinters + 0.03 * grit);
        let base = floor(p);
        let fy = fract(p.y);
        let fx = fract(p.x);
        let live = smoothstep(0.42, 0.68, site01(base + vec2f(13.0, 23.0), rows_b));
        let half_len = mix(0.18, 0.44, site01(base + vec2f(37.0, 41.0), rows_b));
        let cx = 0.5 + 0.20 * site(base + vec2f(43.0, 11.0), rows_b);
        let cy = 0.5 + 0.22 * site(base + vec2f(53.0, 17.0), rows_b);
        let dx = abs(fx - cx) / max(half_len, 0.08);
        let end_tear = 1.0 - smoothstep(0.40, 0.96, dx + 0.30 * splinters + 0.20 * grit);
        let half_thick = mix(0.045, 0.135, end_tear);
        let ady = abs(fy - cy);
        let slit = live * end_tear * (1.0 - smoothstep(0.20 * half_thick, 0.85 * half_thick, ady));
        let rim = live * end_tear * smoothstep(0.68 * half_thick, 1.35 * half_thick, ady)
            * (1.0 - smoothstep(1.35 * half_thick, 2.50 * half_thick, ady));
        slit_sum += 0.72 * slit;
        rim_sum += 0.55 * rim;
        mask_sum += 0.70 * slit;
    }

    let keep = retained(max(pixel.x * 9.0, pixel.y * 67.0));
    return vec3f(clamp(slit_sum, 0.0, 1.0), clamp(rim_sum, 0.0, 1.0), clamp(mask_sum, 0.0, 1.0)) * keep;
}

// Radial scalloped crustose lichen rosette field on the periodic torus.
fn rosette_field(uv: vec2f, cells: vec2f, micro_warp: f32) -> f32 {
    let point = laid(uv, cells);
    let base = floor(point);
    var best = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let id = base + vec2f(f32(x), f32(y));
            let jx = site(id + vec2f(19.0, 7.0), cells);
            let jy = site(id + vec2f(5.0, 23.0), cells);
            let phase = site(id + vec2f(31.0, 17.0), cells) * TAU;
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

// Pass 1: directional stress-field height + fibrous strands + plate tone + micro-fleck.
fn synthesize_height(uv: vec2f, pixel: vec2f, p: BakeInputs) -> vec4f {
    let ridged = smoothstep(0.0, 0.02, p.x.x);
    let broad = p.x.x / (0.026 + p.x.x);
    let long_plate = p.x.y / (0.065 + p.x.y);
    let scales = p.x.y / (0.018 + p.x.y);
    let wide = smoothstep(0.010, 0.044, p.x.x);
    let loose = bark_papery(p.z.w, p.x.z);
    let skin = loose * long_plate * smoothstep(0.0, 0.002, p.x.x);

    // Multi-scale periodic domain warp: restrained macro meander + crisp angular
    // meso/chip fracture jitter + branch-history knot flow deflection.
    let coarse = swell(uv, vec2f(5.0, 3.0), pixel);
    let med = swell(uv, vec2f(17.0, 11.0), pixel);
    let chips = band(uv, vec2f(47.0, 41.0), pixel);
    let splinters = band(uv, vec2f(127.0, 59.0), pixel);
    let grit = band(uv, vec2f(223.0, 197.0), pixel);
    let oblique = band(vec2f(uv.x + uv.y, 2.0 * uv.y), vec2f(11.0, 4.0), pixel);
    let knot = stress_knot_warp(uv);

    // The furrows wander from side to side, none of them at its neighbour's height.
    let weave = 0.040 * swell(uv + vec2f(0.37, 0.0), vec2f(5.0, 2.0), pixel);
    // A map drawn shorter on the wood leans its furrows further over, so their
    // sway shrinks with it and they keep the slant they have at full height.
    let sway = min(p.w.x, 1.0);
    let drift_x = sway * (weave * (1.0 - 0.65 * loose) + 0.022 * coarse + 0.013 * med + 0.009 * oblique
        + knot.x * (1.0 - 0.65 * loose));
    let drift_y = 0.026 * swell(uv, vec2f(6.0, 4.0), pixel)
        + 0.007 * med + knot.y * (1.0 - 0.65 * loose);
    let q = uv + vec2f(drift_x, drift_y);

    // 1. 2D-periodic anastomosing Voronoi ridge-skeleton network:
    //    - Primary braided spindle ridges (10 x 3 cells -> 5-15 cm width as tile scales with ridgeScale)
    //    - Secondary bifurcating sub-plates & braided forks (16 x 7 cells)
    let aniso_pri = mix(1.08, 0.80, long_plate);
    let aniso_sec = mix(1.18, 0.88, long_plate);
    let primary = anastomosing_ridge_field(q, vec2f(10.0, 3.0), aniso_pri, 0.0).cell;
    let secondary = anastomosing_ridge_field(q + vec2f(0.17, 0.31), vec2f(16.0, 7.0), aniso_sec, 53.0).cell;

    // Smooth C1-continuous fissure-width modulation across every ridge and Y-junction.
    let pri_open = mix(0.72, 1.28, 0.5 + 0.5 * swell(q, vec2f(7.0, 5.0), pixel));
    let sec_open = mix(0.76, 1.24, 0.5 + 0.5 * swell(q + vec2f(0.31, 0.13), vec2f(11.0, 7.0), pixel));

    // Band-limited angular fracture tearing along every fissure rim.
    let edge_tear = 0.020 * med + 0.012 * oblique;
    let pri_edge = max(primary.x / pri_open + edge_tear, 0.0);
    let sec_edge = max(secondary.x / sec_open + 0.016 * med, 0.0);

    let sec_gate = smoothstep(0.08, 0.26, primary.x)
        * smoothstep(-0.42, 0.34, swell(q, vec2f(9.0, 5.0), pixel) + 0.22 * med);

    // 2. Irregular diagonal & horizontal cross-checks inside each braided spindle island.
    let cross_warp_pri = 0.16 * oblique + 0.11 * med + 0.05 * chips;
    let cross_warp_sub = 0.14 * oblique + 0.10 * med + 0.04 * chips;
    let cross_pri = cross_check_field(primary.y, primary.z, primary.w, pri_edge, cross_warp_pri);
    let cross_sub = cross_check_field(secondary.y, secondary.z, secondary.w, sec_edge, cross_warp_sub);

    let pri_cross_edge = max(cross_pri.x + 0.018 * med + 0.010 * oblique, 0.0);
    let sub_cross_edge = max(cross_sub.x + 0.014 * med + 0.008 * oblique, 0.0);

    // Combined braided ridge & cross-checked sub-plate elevation.
    let pri_plateau = ridge_plateau(pri_edge) * smoothstep(0.0, 0.012, p.x.y);
    let sec_plateau = ridge_plateau(sec_edge) * sec_gate;

    let pri_slit = 1.0 - smoothstep(0.012, 0.125, pri_edge);
    let sec_slit = (1.0 - smoothstep(0.010, 0.100, sec_edge)) * sec_gate;
    let cross_pri_slit = (1.0 - smoothstep(0.010, 0.095, pri_cross_edge)) * cross_pri.z;
    let cross_sub_slit = (1.0 - smoothstep(0.010, 0.085, sub_cross_edge)) * cross_sub.z * sec_gate;

    // 3. Stepped exfoliating meso sub-plates, lifted flank edges & undercut pockets
    //    (all gated smoothly to 0 at primary Voronoi bisectors for strict C0 continuity).
    let ridge_seed = primary.w;
    let peel_polarity = smoothstep(-0.10, 0.10, primary.y * select(-1.0, 1.0, ridge_seed >= 0.0))
        * smoothstep(0.05, 0.35, abs(ridge_seed))
        * smoothstep(0.012, 0.075, pri_edge);
    let lifted_flank = (smoothstep(0.022, 0.078, pri_edge) - smoothstep(0.085, 0.22, pri_edge))
        * peel_polarity;
    let undercut_pocket = (1.0 - smoothstep(0.0, 0.050, pri_edge)) * peel_polarity;
    let strata_detail = terrace_steps(pri_edge, ridge_seed) * (1.0 - 0.55 * peel_polarity) * smoothstep(0.0, 0.012, p.x.y)
        + 0.78 * scales * terrace_steps(sec_edge, 0.5 * med) * sec_gate;

    // Crisp stepped sub-plate cliff lips along open diagonal/horizontal cross-checks.
    let shingle_lip = (smoothstep(0.016, 0.080, pri_cross_edge) - smoothstep(0.080, 0.21, pri_cross_edge))
        * smoothstep(-0.06, 0.16, cross_pri.y) * cross_pri.z;
    let sub_shingle = (smoothstep(0.014, 0.070, sub_cross_edge) - smoothstep(0.070, 0.19, sub_cross_edge))
        * smoothstep(-0.06, 0.16, cross_sub.y) * cross_sub.z * sec_gate;
    let ridge_undul = swell(q, vec2f(9.0, 4.0), pixel);
    let plate_proud = (0.06 * ridge_seed + 0.10 * ridge_undul + 0.07 * oblique) * smoothstep(0.025, 0.12, pri_edge);

    // Craggy rough-hewn cork surface breakup on plate tops + torn wood-strand bridges.
    let spine = swell(q, vec2f(10.0, 3.0), pixel);
    let forks_meso = swell(q, vec2f(19.0, 7.0), pixel);
    let forks = band(q, vec2f(47.0, 13.0), pixel);
    let oblique_crack = band(vec2f(q.x + q.y, 2.0 * q.y), vec2f(10.0, 3.0), pixel);

    let tension_line = abs(spine + 0.26 * forks_meso + 0.18 * oblique_crack);
    let v_fissure = (1.0 - smoothstep(0.008, 0.14, tension_line)) * smoothstep(0.04, 0.15, pri_edge);
    let fracture_var = smoothstep(-0.50, 0.40, forks_meso + 0.35 * med);

    let bridge_zone = smoothstep(0.004, 0.028, pri_edge) * (1.0 - smoothstep(0.032, 0.13, pri_edge));
    let bridge_fine = smoothstep(0.02, 0.56,
        0.55 * (1.0 - abs(band(q, vec2f(173.0, 17.0), pixel)))
        + 0.45 * (1.0 - abs(band(q, vec2f(311.0, 29.0), pixel))) - 0.34);
    let craze_a = 1.0 - smoothstep(0.012, 0.115, abs(band(q + vec2f(0.04 * splinters, 0.0), vec2f(79.0, 19.0), pixel)));
    let craze_b = 1.0 - smoothstep(0.010, 0.095, abs(band(q + vec2f(0.0, 0.04 * chips), vec2f(23.0, 83.0), pixel)));
    let plate_craze = smoothstep(0.05, 0.16, pri_edge) * (0.58 * craze_a + 0.42 * craze_b);
    let rough_cork = 0.55 * (1.0 - abs(band(q, vec2f(157.0, 37.0), pixel)))
        + 0.45 * band(q, vec2f(277.0, 109.0), pixel);

    // Fibrous cork grain or broad elongated plates drive deep anastomosing furrows;
    // smaller-plate barks stay in the shallower flaky shingled regime.
    let eff_grain = p.z.x * p.y.w / (0.001 + p.y.w);
    let fibrous = smoothstep(0.0, 0.10, eff_grain);
    let oak_furrow = max(fibrous, smoothstep(0.052, 0.14, p.x.y));

    // Promote stepped exfoliating sub-plates (`strata_detail`, `lifted_flank`, `shingle_lip`)
    // and diagonal/horizontal cross-checks directly into `total_h` so Pass-2 curvature,
    // 8-direction horizon AO, Pass-3 Scharr normals, and POM all resolve crisp stepped cliffs.
    let meso_steps_h = mix(0.55, 1.0, oak_furrow) * (
        0.135 * strata_detail
        + 0.105 * lifted_flank
        + 0.075 * shingle_lip
        + 0.055 * scales * sub_shingle
    );
    let ridge_h = mix(0.24, 0.34 + 0.18 * broad, oak_furrow) * pri_plateau
        + plate_proud * mix(0.55, 0.92, oak_furrow)
        + 0.09 * coarse * mix(0.45, 1.0, oak_furrow)
        + 0.10 * spine * oak_furrow
        + knot.z * mix(0.45, 1.0, oak_furrow)
        + meso_steps_h
        - (0.11 + 0.11 * wide) * oak_furrow * v_fissure
        - mix(0.06, 0.22, oak_furrow) * pri_slit * (0.52 + 0.48 * fracture_var)
        - mix(0.04, 0.11, oak_furrow) * undercut_pocket
        - mix(0.07, 0.20, oak_furrow) * cross_pri_slit;

    let plate_h = mix(0.68 * scales, scales, oak_furrow) * (
        mix(0.28, 0.34 - 0.16 * long_plate, oak_furrow) * sec_plateau
        - mix(0.07, 0.14, oak_furrow) * sec_slit
        - mix(0.08, 0.14, oak_furrow) * cross_sub_slit
    );

    // Smooth/papery peeling bark regime (birch, cherry): horizontally-taut ragged
    // torn lenticels + jagged curling paper-bark delamination bands.
    let lent = torn_lenticels(uv, med, chips, splinters, grit, pixel);
    let peel_band = band(uv + vec2f(0.006 * med, 0.004 * coarse + 0.002 * chips), vec2f(5.0, 27.0), pixel);
    let peel_edge = peel_band + 0.14 * splinters + 0.08 * grit;
    let paper_curl = smoothstep(0.16, 0.42, peel_edge) - 1.60 * smoothstep(0.42, 0.62, peel_edge);
    let paper_fine = band(uv + vec2f(0.0, 0.002 * med), vec2f(13.0, 149.0), pixel);
    let paper_tear = smoothstep(0.30, 0.65, peel_edge);

    let bark_h = ridged * (
        (ridge_h + plate_h) * (1.0 - loose)
        + skin * paper_curl * 0.030
    );

    // Fine vertical cork fibres & bundles (dormant when bark_grain_strength == 0).
    let grain_on = eff_grain;
    let fibre = mix(
        band(q, vec2f(237.0, 53.0), pixel),
        band(q, vec2f(127.0, 29.0), pixel),
        p.y.w / (0.005 + p.y.w),
    );
    let run = uv + vec2f(0.012 * coarse, 0.004 * chips);
    let bundles = swell(run, vec2f(48.0, 12.0), pixel);
    let folds = swell(run, vec2f(18.0, 6.0), pixel);
    let creases = band(run, vec2f(7.0, 38.0), pixel);
    let strand = band(run + vec2f(0.0012 * forks, 0.0), vec2f(383.0, 71.0), pixel);
    let amount = grain_on * (1.0 - 0.50 * wide);
    let grain = amount * (0.38 * fibre + 0.20 * grit + 1.25 * bundles + 1.08 * folds + 0.48 * creases);
    let threads = amount * (0.88 * fibre + 0.96 * strand + 0.34 * splinters);

    // Dry scale fraying + micro-splinter cracks on mature bark faces.
    let split_line = abs(forks + 0.25 * splinters + 0.15 * strand);
    let split_mask = (1.0 - smoothstep(0.01, 0.15, split_line)) * smoothstep(-0.45, 0.40, chips);
    let dry = scales * ridged * (1.0 - loose);
    let fray = dry * (0.32 * strand + 0.20 * grit + 0.04 - 0.85 * split_mask);

    var total_h = bark_h + 0.060 * grain + 0.022 * loose * (0.75 * lent.y - 1.40 * lent.x);
    let micro_relief = ridged * (1.0 - loose) * (
        0.50 * bridge_zone * bridge_fine
        + 0.65 * strata_detail
        + 0.44 * lifted_flank
        + 0.16 * shingle_lip
        + 0.26 * scales * sub_shingle
        - 0.40 * plate_craze
        + 0.28 * (rough_cork - 0.25)
    );
    var fibre_signal = grain + threads + fray
        + loose * (0.34 * lent.y - 0.78 * lent.z + 0.24 * skin * paper_curl + 0.14 * paper_fine - 0.34 * skin * paper_tear)
        + 0.48 * micro_relief;

    // Zero-mean smooth per-ridge & multi-scale tonal variation (strictly continuous
    // across transverse cell boundaries so zero horizontal shingle tone bands appear).
    var plate_tone = ridged * (1.0 - loose) * (
        0.06 * ridge_seed * smoothstep(0.02, 0.12, pri_edge)
        + 0.09 * swell(q, vec2f(9.0, 5.0), pixel)
        + 0.06 * med
    );

    let share = p.w.y * ridged * (1.0 - loose);
    var strips = vec4f(0.0);
    if (p.w.y > 0.0) {
        strips = torn_strips(uv, pixel, p.w.y, p.w.x);
        total_h = mix(total_h, strips.x, share);
        fibre_signal = mix(fibre_signal, 0.6 * strips.y, share);
        plate_tone = mix(plate_tone, 0.22 * strips.z, share);
    }

    // Dense mm-scale cork flecking (breaks smooth CG gradients).
    let fleck_hi = band(uv, vec2f(317.0, 293.0), pixel);
    let fleck_pin = band(uv + vec2f(0.13, 0.29), vec2f(461.0, 419.0), pixel);
    var micro_fleck = (0.34 * chips + 0.34 * grit + 0.24 * fleck_hi + 0.18 * fleck_pin + 0.22 * fibre * grain_on)
        * smoothstep(0.0, 0.002, p.x.x + p.y.w * p.z.x);

    micro_fleck = mix(micro_fleck, strips.w, share);

    return vec4f(total_h, fibre_signal, plate_tone, micro_fleck);
}

// Bark that is a stack of layers: the map holds its fissures alone, for the
// layers make the faces between them. Fissures open and close along their run,
// so plates join into larger ones of uneven size.
fn fissures(uv: vec2f, pixel: vec2f) -> vec4f {
    let coarse = swell(uv, vec2f(5.0, 3.0), pixel);
    let med = swell(uv, vec2f(17.0, 11.0), pixel);
    let chips = band(uv, vec2f(47.0, 41.0), pixel);
    let oblique = band(vec2f(uv.x + uv.y, 2.0 * uv.y), vec2f(11.0, 4.0), pixel);
    let q = uv + vec2f(0.030 * coarse + 0.016 * med + 0.004 * chips, 0.030 * swell(uv, vec2f(6.0, 4.0), pixel) + 0.012 * med);
    let ridge = anastomosing_ridge_field(q, vec2f(10.0, 3.0), 0.80, 0.0);
    let net = ridge.cell;
    // The stem swells round, not along: fissures along it gape, and across it
    // a plate only creases, for its flakes' own edges to break it there.
    let upright = smoothstep(0.35, 0.95, ridge.across);
    let open = upright * smoothstep(-0.75, 0.35, swell(uv + vec2f(0.21, 0.43), vec2f(7.0, 4.0), pixel) + 0.35 * oblique);
    // A closing fissure narrows to a crack; it never stops in a blunt end.
    let wide = mix(0.22, 1.0, open);
    let edge = max(net.x + 0.016 * med + 0.010 * chips, 0.0);
    let reach = wide * (0.20 + 0.20 * smoothstep(-0.6, 0.7, coarse + 0.5 * med));
    let slit = 1.0 - smoothstep(0.25, 1.0, edge / (0.055 * wide + 0.008));
    let bank = 1.0 - smoothstep(0.12, 1.0, edge / reach);
    let deep = mix(mix(0.08, 0.35, upright), 1.0, open);
    let h = 0.10 + 0.05 * net.w * smoothstep(0.05, 0.3, net.x) - deep * (0.24 * slit + 0.30 * bank);
    return vec4f(h, 0.0, 0.05 * coarse, 0.0);
}

// What the map is baked from, by how far the bark is a stack of layers.
fn bark_field(uv: vec2f, pixel: vec2f, p: BakeInputs) -> vec4f {
    // Each is called once: every page compiles this before its first tree.
    var whole = vec4f(0.0);
    var cut = vec4f(0.0);
    if (p.w.z < 1.0) { whole = synthesize_height(uv, pixel, p); }
    if (p.w.z > 0.0) { cut = fissures(uv, pixel); }
    return mix(whole, cut, saturate(p.w.z));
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

@compute @workgroup_size(8, 8)
fn bake_height(@builtin(global_invocation_id) id: vec3u) {
    let extent = textureDimensions(scratch_out);
    if (any(id.xy >= extent)) { return; }
    let footprint = 1.0 / vec2f(extent);
    let uv = (vec2f(id.xy) + 0.5) * footprint;
    let h = bark_field(uv, footprint, params);
    textureStore(scratch_out, id.xy, h);
}

@compute @workgroup_size(8, 8)
fn bake_curvature(@builtin(global_invocation_id) id: vec3u) {
    let extent = vec2i(textureDimensions(scratch_out));
    let p = vec2i(id.xy);
    if (p.x >= extent.x || p.y >= extent.y) { return; }

    let center = load_wrap(height_in, p, extent);
    let h0 = center.x;
    let ridged = smoothstep(0.0, 0.02, params.x.x);
    let loose = bark_papery(params.z.w, params.x.z);
    let eff_grain = params.z.x * params.y.w / (0.001 + params.y.w);
    let oak_furrow = max(smoothstep(0.0, 0.10, eff_grain), smoothstep(0.052, 0.14, params.x.y));
    let fracture_amt = ridged * (1.0 - loose) * mix(0.32, 1.0, oak_furrow);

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
        let slope_weight = smoothstep(0.004, 0.045, g_len) * fracture_amt;
        eroded = mix(h0, min_h, 0.48 * slope_weight);
    }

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

    let fissure_mask = smoothstep(0.06, 0.34, -eroded) * smoothstep(0.01, -0.055, curv) * fracture_amt;

    textureStore(scratch_out, id.xy, vec4f(eroded, curv, cavity, fissure_mask));
}

fn colony(field: f32, coverage: f32, keep: f32) -> f32 {
    let mask = mix(smoothstep(0.58, 0.80, field), smoothstep(0.10, 0.34, field), coverage);
    return mix(mix(0.034, 0.33, coverage), mask, keep);
}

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
    // Around the wood is not along the map's rows: it leans by the course.
    let slope = vec2f(gx, gy) + fg;
    let level = vec2f(slope.x + COURSE * slope.y, slope.y);

    let tile = bake_tile_size(params.x.x, params.w.x);
    let relief_depth = max(0.0066, 0.45 * params.x.x);
    let normal = normalize(vec3f(-relief_depth * level / (footprint * tile), 1.0));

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

    let broad_var = 0.28 * swell(uv, vec2f(5.0, 6.0), footprint);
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

    let n_var = max(n_sq - dot(n_mean, n_mean), 0.0);
    b_avg.x = saturate(b_avg.x + min(0.14, 0.34 * n_var));
    let slope_keep = 1.0 / (1.0 + 0.60 * n_var);
    a_avg.x = centre + (a_avg.x - centre) * slope_keep;
    a_avg.y = centre + (a_avg.y - centre) * slope_keep;

    if (extent.x <= 2u) {
        a_avg.x = centre;
        a_avg.y = centre;
    }

    textureStore(out_a, id.xy, a_avg);
    textureStore(out_b, id.xy, b_avg);
}

fn evaluate(uv: vec2f, footprint: vec2f, p: BakeInputs) -> SurfacePair {
    let h = bark_field(uv, footprint, p);
    let centre = 128.0 / 255.0;
    return SurfacePair(
        vec4f(centre, centre, clamp(centre + h.x, 0.0, 1.0), 1.0),
        vec4f(p.y.x, 0.0, clamp(centre + 0.5 * h.y, 0.0, 1.0), clamp(centre + 0.5 * h.w, 0.0, 1.0)),
    );
}
