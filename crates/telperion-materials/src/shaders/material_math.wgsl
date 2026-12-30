// Canonical engine-neutral Path B close-up PBR shader math.
//
// Single source of truth consumed directly by WebGPU (`telperion-render`) and
// transpiled via `naga` (WGSL -> HLSL) into Unreal Engine 5
// (`plugins/unreal/Telperion/Shaders/Private/TelperionMaterialMath.ush`).
//
// Pure math only: zero texture bindings, zero uniform globals, zero species
// switches, and zero derivative intrinsics so every function is deterministic
// across both WebGPU and HLSL SM6/Vulkan.

// ---- Filtered value noise & Nyquist band-pass ----

fn bark_hash(p: vec2f) -> f32 {
    var q = fract(vec3f(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

// The cell `step` away, reached in whole numbers. A compiler may work out
// `(cell + 1.0) * k` as `cell * k + k`, whose last bit differs: the hash then
// reads one corner two ways from its two sides, and the noise steps there.
fn bark_beside(cell: vec2f, step: vec2i) -> vec2f {
    return vec2f(vec2i(cell) + step);
}

fn bark_noise(t: f32) -> f32 {
    let cell = vec2f(floor(t), 7.0);
    let f = fract(t);
    return mix(
        bark_hash(bark_beside(cell, vec2i(0, 0))),
        bark_hash(bark_beside(cell, vec2i(1, 0))),
        f * f * (3.0 - 2.0 * f),
    );
}

fn bark_noise2(p: vec2f) -> f32 {
    let c = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(bark_hash(bark_beside(c, vec2i(0, 0))), bark_hash(bark_beside(c, vec2i(1, 0))), w.x),
        mix(bark_hash(bark_beside(c, vec2i(0, 1))), bark_hash(bark_beside(c, vec2i(1, 1))), w.x),
        w.y,
    );
}

// A whole wavelength starts fading only below two pixels, reaching its mean at one.
fn bark_pass(footprint: f32) -> f32 {
    return 1.0 - smoothstep(0.5, 1.0, footprint);
}

fn bark_noise_filtered(t: f32, footprint: f32) -> f32 {
    return 0.5 + (bark_noise(t) - 0.5) * bark_pass(footprint * 0.5);
}

fn bark_noise2_filtered(p: vec2f, footprint: vec2f) -> f32 {
    let retained = bark_pass(max(footprint.x, footprint.y) * 0.5);
    if (retained <= 0.0) {
        return 0.5;
    }
    return 0.5 + (bark_noise2(p) - 0.5) * retained;
}

// ---- Cylindrical seam-free bark coordinates, knot swirl & girth gating ----

// How far the bark is one whose furrows narrow shut where the charts meet:
// `bark_layer_share`, set before the map or the mesh's share is read.
var<private> bark_shuts: f32 = 0.0; // LAYER

fn bark_blend(circle: vec2f) -> f32 {
    let short = smoothstep(0.36, 0.64, circle.x * circle.x);
    // A furrow needs room to narrow in: there the charts meet over a longer // LAYER
    // way, and evenly. // LAYER
    if (bark_shuts > 0.0) { return mix(short, saturate((circle.x * circle.x - 0.27) / 0.46), bark_shuts); } // LAYER
    return short;
}

fn bark_relief(radius: f32, ridge: f32) -> f32 {
    let ratio = radius / max(ridge, 0.0001);
    return smoothstep(0.0, 0.0001, ridge)
        * smoothstep(1.0, 2.5, ratio)
        * (0.67 + 0.33 * smoothstep(2.5, 20.0, ratio));
}

// The girth a bark tears at. A plate needs a stem stout enough to break it; a
// sheet of long fibres splits along the grain on a stem of any girth, so its
// relief stands at a third of the girth.
fn bark_tearing(radius: f32, fibre: f32) -> f32 {
    return radius * (1.0 + 2.5 * fibre);
}

fn bark_depth(radius: f32, ridge: f32, furrow: f32) -> f32 {
    let coarse_boost = smoothstep(0.032, 0.085, ridge) * smoothstep(0.08, 0.28, radius);
    let depth_m = min(0.003 + (0.031 + 0.021 * coarse_boost) * furrow, 0.055);
    return bark_relief(radius, ridge)
        * smoothstep(0.0, 0.02, ridge)
        * depth_m;
}

fn bark_age_eval(
    radius: f32,
    height: f32,
    mature_radius: f32,
    mature_span: f32,
    upper_height: f32,
    upper_span: f32,
) -> f32 {
    let t = clamp((radius - mature_radius) / max(mature_span, 1e-6), 0.0, 1.0);
    let r_age = t * t * (3.0 - 2.0 * t);
    if (upper_height > 0.0) {
        let h = clamp((max(height, 0.0) - upper_height) / max(upper_span, 1e-6), 0.0, 1.0);
        let h_age = 1.0 - h * h * (3.0 - 2.0 * h);
        return select(h_age, r_age * h_age, mature_radius > 0.0);
    }
    return select(0.0, r_age, mature_radius > 0.0);
}

// The share of young shoot: one up to the family's shoot radius, zero from
// twice it, and none where the family tells no shoot from its bark.
fn bark_youth(radius: f32, shoot_radius: f32) -> f32 {
    return select(0.0, 1.0 - smoothstep(shoot_radius, max(2.0 * shoot_radius, 1e-6), radius), shoot_radius > 0.0);
}

// Physical bark atlas tile dimensions (metres): anchored at 0.36 x 0.48 m for
// fine/medium bark (ridge <= 0.03 m) and scaling linearly up to 1.44 x 1.92 m
// for coarse old-growth bark (ridge = 0.12 m) so primary ridges reach 5-15 cm
// physical width without wallpaper repetition.
// Physical macro-normal slope strength calibrating the age-independent baked
// bark atlas (`relief_baked = max(0.0066, 0.45 * ridge)`) to local `ridge * furrow`.
// Preserves baseline `0.32 + 0.75 * furrow` on fine bark (`ridge <= 0.015 m`) while
// scaling coarse-ridge macro slopes proportionally with local `furrow` (leaving
// independent fine `cork()` / `bark_micro_fibre()` grain untouched at `furrow == 0`).
fn bark_macro_slope_strength(ridge: f32, furrow: f32) -> f32 {
    let f = clamp(furrow, 0.0, 1.0);
    let r = max(ridge, 0.0);
    let baked = max(0.0066, 0.45 * r);
    let desired = max(0.0066 * (0.32 + 0.75 * f), 0.45 * r * (0.04 + 1.03 * f));
    return desired / baked;
}

// The map holds ten plates around by three along, so its height on the wood is
// what makes a plate `1 + elongation` times as long as it is wide: 3.44 gives
// the 4:3 above.
fn bark_tile_size(ridge: f32, elongation: f32) -> vec2f {
    let tile_x = clamp(ridge * 12.0, 0.36, 1.44);
    return vec2f(tile_x, tile_x * (4.0 / 3.0) * ((1.0 + elongation) / 4.44));
}

// Where the map is read for a place on the chart, and for a step along it. The
// map is laid like bricks: each repeat around the stem starts 0.38 of its height
// above the one before, so no plate comes back at its own height. The map is
// baked with that lean taken out (`bark_bake.wgsl::COURSE`).
fn bark_lay(uv: vec4f) -> vec4f {
    return uv + 0.38 * vec4f(0.0, uv.x, 0.0, uv.z);
}

// A slow bend of the whole chart, three quarters of a tile long. The map comes
// round every tile and the bend does not, so where a tree's seed starts it
// (`inputs::bark_place`) also shapes its marks. It reads the chart alone: a mark
// stays where it is on the wood as the trunk thickens.
fn bark_bend(uv: vec4f) -> vec4f {
    let k = 8.37758040957;
    let s = uv.xz;
    let z = uv.yw;
    let o = vec2f(0.3, 2.1);
    let du = 0.02 * sin(k * (z + 0.31 * s) + o);
    let dv = -0.015 * sin(k * (s - 0.41 * z) + o);
    return uv + vec4f(du.x, dv.x, du.y, dv.y);
}

// A noise's cells turned off level: where they stand level, every furrow round
// the stem bends at one height.
fn bark_askew(p: vec2f) -> vec2f {
    return vec2f(0.8 * p.x - 0.6 * p.y, 0.6 * p.x + 0.8 * p.y);
}

// What the bark slides along the stem as it wanders is a length, so its share of
// a taller map is smaller. As a share of every map it pressed the plates of a
// whole ring to a third of their length, one level row round the trunk.
fn bark_slip(tile: vec2f) -> f32 {
    return min(0.48 / tile.y, 1.0);
}

fn bark_coords(circle: vec2f, along: f32, radius: f32, tile: vec2f) -> vec4f {
    let arc = circle * radius;
    // Low-frequency rest-space domain warp (~1.5 m wavelength) eliminates
    // circumferential wallpaper tiling on massive 1.2-1.5 m DBH trunks while
    // staying dormant on thin shoots.
    let macro_gate = smoothstep(0.08, 0.28, radius);
    let macro_u = bark_noise2(bark_askew(vec2f(dot(arc, vec2f(0.62, -0.48)), along * 0.58 + 11.3))) - 0.5;
    let macro_v = bark_noise2(bark_askew(vec2f(dot(arc, vec2f(-0.44, 0.66)) + 7.1, along * 0.52))) - 0.5;
    let macro_warp = vec2f(0.24 * macro_u, 0.22 * macro_v) * macro_gate;
    let drift = bark_noise2(bark_askew(vec2f(dot(arc, vec2f(5.1, 3.7)), along * 2.3))) - 0.5;
    let around = arc / tile.x + 0.114 * drift + macro_warp.x;
    let run = along / tile.y + (0.19 * drift + macro_warp.y) * bark_slip(tile);
    let skew = 0.32 * (0.36 / tile.x);
    return bark_bend(vec4f(
        around.x,
        run + skew * arc.y,
        around.y + 0.37,
        run - skew * arc.x + 0.57,
    ));
}

// Smooth C-infinity anatomical bark-flow swirl around healed knots & branch-collar
// whorls: deflects axial bark ridges cleanly around dormant bud scars / branch eyes
// and compresses callus rings above/below each whorl with zero cell-boundary or
// derivative jumps. Strictly zero when `flow == 0` or on thin shoots.
fn bark_coords_collar(circle: vec2f, along: f32, radius: f32, tile: vec2f, flow: f32) -> vec4f {
    var uv = bark_coords(circle, along, radius, tile);
    let warp = clamp(flow, 0.0, 1.0) * smoothstep(0.035, 0.12, radius);
    if (warp > 0.001) {
        let arc = circle * radius;
        let phase_a = dot(arc, vec2f(3.4, -2.6)) + along * 1.9;
        let phase_b = dot(arc, vec2f(2.1, 3.1)) - along * 1.35;
        let site = smoothstep(0.28, 0.92, sin(phase_b) * sin(phase_a * 0.65 + 1.1));
        let deflect = 0.105 * warp * site * cos(phase_a);
        let compress = -0.072 * bark_slip(tile) * warp * site * sin(phase_b);
        // Secondary sparser healed whorl eyes further up mature trunks.
        let phase_c = dot(arc, vec2f(-2.8, 3.6)) + along * 1.15;
        let eye = smoothstep(0.42, 0.96, cos(phase_c) * sin(along * 2.4 - phase_a * 0.4));
        let eye_deflect = 0.068 * warp * eye * sin(phase_c);
        uv += vec4f(deflect + eye_deflect, compress, -(deflect + eye_deflect), compress);
    }
    return uv;
}

// Physically calibrated rough-dielectric GGX IBL split-sum weights (Lazarov 2013
// analytic DFG + Fdez-Aguera multi-scattering energy conservation, zero plastic
// grazing rim highlight on rough bark). Returns vec2f(diffuse_weight, spec_weight).
fn bark_ibl_ggx_weights(nv: f32, rough: f32, f0: f32) -> vec2f {
    let f0_d = clamp(f0, 0.0, 0.04);
    if (f0_d <= 0.0) {
        return vec2f(1.0, 0.0);
    }
    let c_nv = clamp(nv, 0.0, 1.0);
    let r = clamp(rough, 0.08, 1.0);
    let c0 = vec4f(-1.0, -0.0275, -0.572, 0.022);
    let c1 = vec4f(1.0, 0.0425, 1.04, -0.04);
    let rv = r * c0 + c1;
    let a004 = min(rv.x * rv.x, exp2(-9.28 * c_nv)) * rv.x + rv.y;
    let ab = vec2f(-1.04, 1.04) * a004 + rv.zw;
    let f_env = f0_d * ab.x + ab.y * smoothstep(0.0, 0.015, f0_d);
    let ess = clamp(ab.x + ab.y, 0.0, 1.0);
    let ems = 1.0 - ess;
    let f_avg = f0_d + (1.0 - f0_d) / 21.0;
    let spec_ms = clamp(f_env * (1.0 + f_avg * ems / max(1.0 - f_avg * ems, 0.1)), 0.0, 0.32);
    // Porous organic cork micro-cavities absorb multi-bounce sky reflections at high
    // roughness while preserving calibrated GGX dielectric sheen on smooth/damp bark.
    let s = 1.0 - r;
    let matte_damp = mix(1.0, s * s * 1.15, smoothstep(0.20, 0.72, r));
    let spec_w = spec_ms * matte_damp;
    return vec2f(clamp(1.0 - spec_w, 0.68, 1.0), spec_w);
}

// ---- Close-up analytic micro-fibre, cork grain, POM & silhouette displacement ----

fn cork_filtered(p: vec2f, width: vec2f) -> vec3f {
    let c = floor(p);
    let f = fract(p);
    let a = bark_hash(bark_beside(c, vec2i(0, 0)));
    let b = bark_hash(bark_beside(c, vec2i(1, 0)));
    let d = bark_hash(bark_beside(c, vec2i(0, 1)));
    let e = bark_hash(bark_beside(c, vec2i(1, 1)));
    let w = f * f * (3.0 - 2.0 * f);
    let slope = 6.0 * f * (1.0 - f);
    let rows = mix(vec2f(a, d), vec2f(b, e), w.x);
    let value = mix(rows.x, rows.y, w.y);
    let grad = slope * vec2f(mix(b - a, e - d, w.y), rows.y - rows.x);
    let square = width * width;
    let mean = 1.0 / (1.0 + (7.0 / 52.0) * square);
    let derivative = 1.0 / (1.0 + (5.0 / 12.0) * square);
    return vec3f(0.5 + (value - 0.5) * mean.x * mean.y, grad * derivative * mean.yx);
}

fn cork(uv: vec2f, cell: f32, width: vec2f, tile: vec2f) -> vec3f {
    let scale = tile / cell;
    let pitch = scale * vec2f(1.65, 0.23);
    let bx = width * pitch;
    let strand = bark_pass(0.5 * max(bx.x, bx.y));
    if (strand <= 0.0) {
        return vec3f(0.0);
    }
    let fibre = cork_filtered(uv * pitch, bx);
    var detail = strand * vec3f(fibre.x - 0.5, fibre.y, 0.14 * fibre.z);
    let pore_box = width * (2.7 * scale);
    let pore = bark_pass(0.5 * max(pore_box.x, pore_box.y));
    if (pore > 0.0) {
        let pit = cork_filtered(uv * (2.7 * scale), pore_box);
        detail += pore * vec3f(0.21 - smoothstep(0.62, 0.92, pit.x), -0.55 * pit.yz);
        let pitch_fine = scale * vec2f(13.0, 4.0);
        let fine_box = width * pitch_fine;
        let resolved = bark_pass(max(fine_box.x, fine_box.y));
        if (resolved > 0.0) {
            let p = uv * pitch_fine + vec2f(1.8 * pit.x, fibre.x);
            let fine = cork_filtered(p, fine_box);
            detail += resolved * vec3f(1.8 * (fine.x - 0.5), fine.y, 0.31 * fine.z);
        }
    }
    return detail;
}

// Seamless close-range 3-octave procedural micro-fibre & cork-fleck detail
// with analytic box prefiltering clamped cleanly before Nyquist.
fn bark_micro_fibre(uv: vec2f, width: vec2f, pixel: f32, ridged: f32, papery: f32, tile: vec2f) -> vec3f {
    let orient = ridged * (1.0 - 0.92 * papery);
    let t_scale = tile / vec2f(0.36, 0.48);
    let pitch_a = mix(vec2f(42.0, 290.0), vec2f(225.0, 38.0), orient) * t_scale;
    let box_a = width * pitch_a;
    let keep_a = bark_pass(0.85 * max(box_a.x, box_a.y));
    var out_v = vec3f(0.0);
    if (keep_a > 0.0) {
        let f_a = cork_filtered(uv * pitch_a, box_a);
        let fine_keep = bark_pass(1.6 * max(box_a.x, box_a.y));
        let centered = f_a.x - 0.5;
        let ridge_v = mix(centered, (0.19 - abs(centered)) * 1.4, 0.55 * fine_keep);
        let grad_scale = mix(1.0, 1.35 * clamp(-centered * 6.0, -1.0, 1.0), 0.45 * fine_keep);
        out_v += keep_a * vec3f(
            ridge_v,
            f_a.y * grad_scale * mix(0.30, 0.82, orient),
            f_a.z * grad_scale * mix(0.72, 0.26, orient),
        );
    }
    let pitch_b = mix(vec2f(175.0, 620.0), vec2f(620.0, 230.0), orient) * t_scale;
    let box_b = width * pitch_b;
    let keep_b = bark_pass(0.95 * max(box_b.x, box_b.y)) * (1.0 - smoothstep(0.00035, 0.0014, pixel));
    if (keep_b > 0.0) {
        let f_b = cork_filtered(uv * pitch_b + vec2f(7.3, 13.1), box_b);
        out_v += keep_b * vec3f(2.15 * (f_b.x - 0.5), 1.15 * f_b.y, 0.82 * f_b.z);
    }
    let pitch_c = mix(vec2f(460.0, 1420.0), vec2f(1480.0, 520.0), orient) * t_scale;
    let box_c = width * pitch_c;
    let keep_c = bark_pass(0.95 * max(box_c.x, box_c.y)) * (1.0 - smoothstep(0.00018, 0.00072, pixel));
    if (keep_c > 0.0) {
        let f_c = cork_filtered(uv * pitch_c + vec2f(-19.4, 27.8), box_c);
        out_v += keep_c * vec3f(
            1.95 * (f_c.x - 0.5),
            f_c.y * mix(0.55, 1.32, orient),
            f_c.z * mix(1.20, 0.48, orient),
        );
    }
    return out_v;
}

// Oren-Nayar projected azimuth diffuse term for matte rough cork.
fn cork_diffuse(n: vec3f, eye: vec3f, light: vec3f, rough: f32) -> f32 {
    let nl = saturate(dot(n, light));
    let nv = saturate(dot(n, eye));
    let tang = max(0.0, dot(eye, light) - nl * nv);
    let variance = 0.36 * rough * rough;
    let a = 1.0 - 0.5 * variance / (variance + 0.33);
    let b = 0.45 * variance / (variance + 0.09);
    return a + b * tang / max(0.22, max(nl, nv));
}

// Estevez & Kulla (2017) Charlie sheen NDF for grazing micro-fibre velvet rim.
fn charlie_sheen_ndf(rough: f32, nh: f32) -> f32 {
    let inv_r = 1.0 / max(rough, 0.18);
    let sin2h = max(1.0 - nh * nh, 0.0001);
    return (2.0 + inv_r) * pow(sin2h, 0.5 * inv_r) / 6.2831853;
}

// Returns vec3f(cover, rim_grad_u, rim_grad_v) for a crustose lichen rosette chart.
// Scales cell count with tile physical size so rosettes maintain constant metric size.
fn bark_rosette_chart(p_uv: vec2f, w_uv: vec2f, fleck: f32, tile: vec2f) -> vec3f {
    let cells = vec2f(11.0, 14.0) * (tile / vec2f(0.36, 0.48));
    let foot = max(w_uv.x * cells.x, w_uv.y * cells.y);
    let keep = bark_pass(foot * 1.15);
    let mean_cover = 0.038;
    if (keep <= 0.0) {
        return vec3f(mean_cover, 0.0, 0.0);
    }
    let p = p_uv * cells;
    let id = floor(p);
    let present = smoothstep(0.68, 0.82, bark_hash(id + vec2f(89.2, 23.4)));
    if (present <= 0.0) {
        return vec3f(mix(mean_cover, 0.0, keep), 0.0, 0.0);
    }
    let h1 = bark_hash(id + vec2f(17.3, 41.9));
    let h2 = bark_hash(id + vec2f(53.1, 11.7));
    let delta = p - id - 0.5 - 0.16 * (vec2f(h1, h2) - 0.5);
    let d2 = dot(delta, delta);
    if (d2 > 0.17) {
        return vec3f(mix(mean_cover, 0.0, keep), 0.0, 0.0);
    }
    let d = sqrt(d2);
    let ang = atan2(delta.y, delta.x);
    let phase = h1 * 6.2831853;
    let lobes = 1.0
        + 0.18 * cos(5.0 * ang + phase)
        + 0.12 * sin(9.0 * ang - phase)
        + 0.10 * clamp(fleck, -0.5, 0.5);
    let r_lim = (0.16 + 0.13 * h2) * lobes;
    let aa = max(foot * 0.95, r_lim * 0.22);
    let body = 1.0 - smoothstep(r_lim - aa, r_lim + 0.40 * aa, d);
    let rim = smoothstep(r_lim * 0.55, r_lim * 0.88, d) * body;
    let crust = body * (0.72 + 0.35 * rim + 0.22 * clamp(fleck, -0.4, 0.4));
    // Subtle outward raised thallus rim slope near rosette margin.
    let dir = delta / max(d, 0.02);
    let rim_slope = rim * (1.0 - smoothstep(r_lim * 0.84, r_lim + 0.35 * aa, d)) * present * keep;
    return vec3f(mix(mean_cover, saturate(crust) * present, keep), dir.x * rim_slope, dir.y * rim_slope);
}

// Rest-space macro-clumped crustose lichen colonies (~0.8-2.0 m clump patches) with
// raised thallus rim slope, breaking tile repetition across large old-growth trunks.
// Returns vec3f(cover, rim_grad_u, rim_grad_v).
fn bark_rosette_patina(
    uv: vec4f,
    blend: f32,
    width: vec4f,
    fleck: f32,
    tile: vec2f,
    arc: vec2f,
    along: f32,
) -> vec3f {
    // Macro rest-space colony clumping (~1.2 m primary + ~0.65 m secondary) so lichen
    // gathers in organic multi-decimetre patches instead of repeating per tile.
    let clump_a = bark_noise2(vec2f(dot(arc, vec2f(0.72, -0.54)), along * 0.65 + 4.3));
    let clump_b = bark_noise2(vec2f(dot(arc, vec2f(-0.48, 0.86)) + 13.7, along * 1.35));
    let clump = smoothstep(0.32, 0.78, 0.65 * clump_a + 0.35 * clump_b);
    if (clump <= 0.005) {
        return vec3f(0.0);
    }
    var r = vec3f(0.0);
    if (blend < 1.0) {
        r = bark_rosette_chart(uv.xy, width.xy, fleck, tile);
    }
    if (blend > 0.0) {
        r = mix(r, bark_rosette_chart(uv.zw, width.zw, fleck, tile), blend);
    }
    return r * clump;
}

// Canonical geometry-driven biological weathering shared identically by WebGPU
// (Studio & Forest) and Unreal Engine 5.9:
// - Layered velvet bryophyte (moss) overcoat driven by collar height, upward normal,
//   shade/aspect, bark crevice fill, and root-buttress valley concavity (Phase 4),
// - Sun-exposed upper-trunk silvering vs shaded tannin runoff & basal humic splash.
struct BarkWeatherOut {
    stain: vec3f,
    moss_albedo: vec3f,
    moss_mask: f32,
    damp: f32,
    runoff: f32,
}

fn bark_weathering_eval(
    above: f32,
    radius: f32,
    up_component: f32,
    sun_dot: f32,
    mottle: f32,
    recess: f32,
    cavity: f32,
    socket: f32,
    bark_rough: f32,
    cover: f32,
    valley_concavity: f32,
    arc: vec2f,
    along: f32,
    footprint: vec2f,
) -> BarkWeatherOut {
    let valley = clamp(valley_concavity, 0.0, 1.0);
    let shade = smoothstep(-0.42, 0.65, -sun_dot);
    let sun_bleach = smoothstep(0.10, 0.82, sun_dot) * smoothstep(0.45, 2.8, above) * bark_rough;
    let upward = smoothstep(0.12, 0.70, up_component);
    let mature_girth = smoothstep(0.018, 0.095, radius);
    let low_zone = mature_girth * (1.0 - smoothstep(0.20, 2.6 + radius + 1.5 * valley, above));
    if (low_zone <= 0.0 && socket <= 0.001 && above > 0.36 && sun_bleach <= 0.01) {
        return BarkWeatherOut(vec3f(1.0), vec3f(0.075, 0.12, 0.026), 0.0, 0.0, 0.0);
    }

    // Multi-scale organic colony noise for velvet moss cushions, runoff streaks & soil splash.
    let patch_uv = vec2f(dot(arc, vec2f(0.76, -0.65)), along) * 4.4;
    let patch_n = bark_noise2_filtered(patch_uv, footprint * 4.4);
    let tuft_uv = vec2f(dot(arc, vec2f(-0.55, 0.83)) + 3.7, along) * 14.0;
    let tuft_n = bark_noise2_filtered(tuft_uv, footprint * 14.0);
    let streak_n = bark_noise2_filtered(
        vec2f(dot(arc, vec2f(0.82, 0.57)) * 12.0, along * 1.15),
        vec2f(footprint.x * 12.0, footprint.y * 1.15),
    );

    // Physically layered bryophyte overcoat driven by collar height, upward normal,
    // shade/aspect, bark crevice fill, and root-buttress valley concavity.
    let moss_site = clamp(0.46 * shade + 0.86 * upward + 0.80 * valley, 0.0, 1.0);
    let moss_signal = patch_n + 0.24 * (tuft_n - 0.5)
        + 0.34 * recess
        + 0.32 * (1.0 - cavity)
        + 0.20 * cover
        + 0.42 * valley;
    let moss_patch = smoothstep(0.32, 0.78, moss_signal);
    let moss_mask = clamp(
        low_zone * moss_site * bark_rough * moss_patch
            * (0.44 + 0.38 * (1.0 - mottle) + 0.36 * upward + 0.48 * valley),
        0.0,
        0.84,
    );
    // Natural woodland bryophyte linear reflectance (deep emerald cushions in valleys ->
    // sunlit golden-olive micro-tufts on upward crests).
    let moss_albedo = mix(
        vec3f(0.042, 0.078, 0.018),
        vec3f(0.112, 0.162, 0.032),
        clamp(0.55 * patch_n + 0.30 * tuft_n + 0.25 * upward, 0.0, 1.0),
    );

    // Subtle vertical dark tannin & rainwater streaks below branch forks and shaded crevices.
    let fork_streak = smoothstep(0.26, 0.84, streak_n) * smoothstep(0.02, 0.14, radius);
    let runoff = clamp(
        0.62 * socket * (0.50 + 0.50 * streak_n)
            + low_zone * (1.0 - cavity) * 0.28 * fork_streak * (0.55 + 0.45 * shade)
            + mature_girth * shade * 0.14 * fork_streak * (1.0 - smoothstep(1.2, 6.0, above)),
        0.0,
        0.56,
    );

    // Irregular damp darker soil splash / root-collar humus near y = 0 (< 0.38 m, higher in valleys).
    let splash_height = 0.23 + 0.12 * patch_n + 0.16 * valley;
    let splash = smoothstep(0.015, 0.085, radius) * (1.0 - smoothstep(0.01, splash_height, above));

    // Broad capillary dampness near base + soil splash + wet runoff + root valleys.
    let base_damp = smoothstep(0.01, 0.10, radius)
        * (1.0 - smoothstep(0.12, 0.85 + radius + 0.5 * valley, above))
        * saturate(0.65 + recess + (1.0 - mottle) + 0.45 * valley);
    let damp = clamp(max(base_damp, max(0.76 * splash, 0.52 * runoff)), 0.0, 1.0);

    // Sun-exposed warm-pale silvering on exposed upper bark vs humic soil & tannin runoff.
    let bleach_tint = vec3f(1.0)
        + sun_bleach * (0.09 * smoothstep(0.35, 0.85, patch_n) * (1.0 - recess))
            * vec3f(1.05, 1.00, 0.92);
    let soil_tint = mix(vec3f(1.0), vec3f(0.52, 0.46, 0.38), 0.68 * splash);
    let runoff_tint = vec3f(1.0 - 0.40 * runoff);
    return BarkWeatherOut(bleach_tint * soil_tint * runoff_tint, moss_albedo, moss_mask, damp, runoff);
}

// Moss lies in layers: what bare bark shows through one part of the cover shows
// through it again for every further part. `moss` 0 leaves none, 0.5 the cover
// as `bark_weathering_eval` lays it, and 1 four times that.
fn bark_moss_cover(mask: f32, moss: f32) -> f32 {
    return 1.0 - pow(1.0 - mask, 4.0 * moss * moss);
}

// Canonical close-up inner-periderm / cork stratification, weathered ash-grey outer
// ridge crests, crest roughness, and mm-scale pigment flecking shared identically by
// WebGPU Studio/Forest and Unreal Engine 5.9. Returns vec4f(pigment.rgb, out_rough).
fn bark_close_surface_mod(
    col: vec3f,
    sample_height: f32,
    sample_cavity: f32,
    detail_w: f32,
    ridge_mature: f32,
    close: f32,
    rough: f32,
    inner_bark: vec4f,
    weathering_strength: f32,
) -> vec4f {
    var pigment = col;
    var out_rough = rough;
    if (close > 0.0) {
        let cavity_depth = saturate(-2.4 * sample_height) * close;
        let crest = saturate(2.8 * sample_height) * close;
        let grey = dot(col, vec3f(0.30, 0.60, 0.10));

        // 1. Continuous inner-periderm / cork tissue along deep unweathered fissure walls
        //    and fresh cross-crack faces (at inner_bark.w == 0, retains the baseline warm
        //    cork depth and interpolates smoothly toward authored tissue as exposure rises).
        let inner_fissure = cavity_depth * smoothstep(0.94, 0.30, sample_cavity) * ridge_mature;
        let warm_inner = vec3f(0.30, 0.135, 0.055) * clamp(grey * 3.4 + 0.26, 0.30, 1.45);
        pigment = mix(pigment, warm_inner, 0.54 * inner_fissure);
        let exposure = clamp(inner_bark.w, 0.0, 1.0);
        let unweathered = 1.0 - 0.55 * clamp(weathering_strength, 0.0, 1.0);
        let wall_blend = clamp(exposure * inner_fissure * unweathered * 1.15, 0.0, 0.92);
        pigment = mix(pigment, inner_bark.rgb, wall_blend);
        // Freshly exposed inner-cork fissure walls keep natural dry-wood contrast
        // (lower roughness than chalky weathered outer ridge crowns).
        out_rough = mix(out_rough, clamp(out_rough - 0.22, 0.54, 0.80), 0.78 * wall_blend);
        pigment *= vec3f(1.0) - cavity_depth * vec3f(0.11, 0.20, 0.28);

        // 2. Weathered dusty/ash-grey outer cork on convex lifted flake edges & dry ridges.
        let ash_boost = 1.0 + 0.45 * clamp(weathering_strength, 0.0, 1.0);
        let dusty_cork = vec3f(grey * 1.24) * vec3f(0.99, 0.98, 0.94) + vec3f(0.016, 0.016, 0.014);
        pigment = mix(pigment, dusty_cork, clamp(0.28 * ash_boost * crest, 0.0, 0.52));
        out_rough = mix(out_rough, clamp(0.90 + 0.06 * clamp(weathering_strength, 0.0, 1.0), 0.90, 0.97), crest);

        // 3. Linear zero-mean mm-scale pigment flecking on structured bark.
        pigment *= 1.0 + close * ridge_mature * clamp(0.20 * detail_w, -0.18, 0.22);
    }
    return vec4f(pigment, out_rough);
}

fn bark_roughness_eval(
    height: f32,
    detail_x: f32,
    detail_z: f32,
    base: f32,
    variation: f32,
    furrow: f32,
    age: f32,
    cover: f32,
    damp: f32,
) -> f32 {
    let recess = saturate(-1.85 * height);
    let young = base + variation * (recess * (0.5 + 0.5 * furrow) - 1.4 * height + 0.36 * detail_z);
    return saturate(mix(young, detail_x, age) + 0.55 * variation * cover - 0.28 * damp);
}

// One relief, shared between the mesh and the traced ray: a point stands
// `bark_relief_metres * height` off the smooth wood, `height` the atlas's own
// signed one. The mesh carries the share `bark_mesh_share`, the ray the rest.
fn bark_relief_metres(radius: f32, ridge: f32, furrow: f32, strength: f32) -> f32 {
    return 1.8 * strength * bark_depth(radius, ridge, furrow);
}

// Whether the bark furrows at all, from its furrow with papery bark's gated
// to nothing.
fn bark_furrowed(furrow: f32) -> f32 {
    return smoothstep(0.14, 0.24, furrow);
}

// How far a bark is a stack of layers its furrows cut through: it has furrows,
// it sheds, and what it sheds is no papery skin that curls.
fn bark_layer_share(furrow: f32, shedding: f32, curl: f32) -> f32 {
    return bark_furrowed(furrow) * smoothstep(0.0, 0.1, shedding) * (1.0 - smoothstep(0.0, 0.08, curl));
}

// The mesh takes the relief of furrowed bark on wood too stout to bear
// leaves. Papery bark (its furrow gated to nothing), twigs, and ridges finer
// than the closest vertices follow (`bark_mesh_spacing`) keep the ray. The
// gate says which of the two carries the relief, never how deep it is.
fn bark_mesh_share(radius: f32, ridge: f32, furrow: f32) -> f32 {
    var carried = bark_furrowed(furrow);
    // The map of layered bark holds its deepest fissures wherever it is read, // LAYER
    // so where they only set in the mesh takes less of them. // LAYER
    carried -= bark_shuts * (1.0 - carried); // LAYER
    return carried * smoothstep(0.025, 0.065, radius) * smoothstep(0.005, 0.01, ridge);
}

// How far apart the mesh's vertices stand where a pixel spans `pixel`
// metres: four pixels, and never closer than resolves a plate's edge.
fn bark_mesh_spacing(pixel: f32) -> f32 {
    return max(4.0 * pixel, 0.005);
}

// A limb's or root's skirt lies on its bearer and reads the bearer's bark, by
// `share`. Level with it the two skins would tear through each other, so the
// skirt stands proud by this much of the relief: a little at its edge, where
// it dives, and more within, where its own bark sets in and may lie lower.
fn bark_skirt_proud(share: f32) -> f32 {
    return select(0.0, 0.4 - 0.25 * smoothstep(0.85, 1.0, share), share > 0.0);
}

// The skirt's lift from its own bark's and the bearer's, `share` the bearer's
// part. Until it has left the bearer behind it stands no lower than the
// bearer does, or the ridges below would break through it.
fn bark_skirt_lift(own: f32, bearer: f32, share: f32) -> f32 {
    let level = mix(own, bearer, share);
    return mix(level, max(level, bearer), smoothstep(0.0, 0.5, share));
}

// How well vertices `spacing` apart follow a ridge: wholly while two stand on
// it, and not at all once each ridge has less than one. The ray takes back
// what they lose.
fn bark_mesh_follow(spacing: f32, ridge: f32) -> f32 {
    return 1.0 - smoothstep(0.5, 1.0, spacing / max(ridge, 0.0001));
}

// The atlas level whose texels are as wide as the mesh can follow.
fn bark_mesh_lod(spacing: f32, tile: vec2f, edge: f32) -> f32 {
    return log2(max(0.75 * spacing * edge / min(tile.x, tile.y), 1.0));
}

// How much steeper the relief stands than the atlas's normals were baked for.
fn bark_relief_tilt(metres: f32, ridge: f32) -> f32 {
    return metres / max(0.0066, 0.45 * ridge);
}

// Canonical POM tangent-space UV ray span and linear intersection refinement.
// Where the bark is `furrowed` the ray stops as the depth it would show spans
// less than a pixel. Smooth bark keeps the reach in metres it was judged with.
fn bark_pom_fade(dist: f32, depth_m: f32, pixel: f32, radius: f32, ridge: f32, facing: f32, furrowed: f32) -> f32 {
    let extent = min(ridge, 0.085) * smoothstep(0.015, 0.11, radius);
    let resolved = smoothstep(0.6, 2.0, depth_m / max(pixel, 1e-6));
    let reach = mix(1.0 - smoothstep(3.5, 8.0, dist), resolved, furrowed);
    return reach
        * bark_pass(pixel / max(0.0001, 0.84 * extent))
        * smoothstep(0.32, 0.88, facing);
}

fn bark_pom_uv_ray(view_ts: vec3f, depth_m: f32, tile_m: vec2f, fade: f32) -> vec2f {
    let nz = max(view_ts.z, 0.38);
    return (view_ts.xy / nz) * (depth_m * fade / max(tile_m, vec2f(1e-4)));
}

fn bark_pom_refine(prev_gap: f32, cur_gap: f32, prev_t: f32, cur_t: f32) -> f32 {
    return mix(prev_t, cur_t, prev_gap / max(prev_gap - cur_gap, 1e-6));
}

fn bark_horizon_step(blocker: f32, height: f32, reach: f32, cosine: f32) -> f32 {
    let excess = blocker - height - reach * cosine;
    return smoothstep(0.025, 0.12 + reach * 0.13, excess);
}

fn bark_horizon_shade(occlusion: f32, fade: f32, cosine: f32, horizon: f32) -> f32 {
    let shade = occlusion * fade * smoothstep(0.0, 0.22, cosine) * horizon;
    return 1.0 - 0.72 * shade;
}

// ---- Leaf & canopy optical PBR math (SDF alpha, venation pigment, dual-lobe cuticle, SSS) ----

fn vary(id: u32) -> vec2f {
    var h = id * 747796405u + 2891336453u;
    h = ((h >> ((h >> 28u) + 4u)) ^ h) * 277803737u;
    h = h ^ (h >> 22u);
    let second = (h ^ 61u) * 2654435761u;
    return vec2f(f32(h >> 8u), f32(second >> 8u)) / 16777216.0;
}

fn vary_ch(id: u32, ch: u32) -> vec2f {
    return vary(id ^ (ch * 0x9e3779b9u));
}

fn hue_shift(colour: vec3f, turns: f32) -> vec3f {
    let axis = vec3f(0.5773503);
    let angle = turns * 6.2831855;
    return colour * cos(angle)
        + cross(axis, colour) * sin(angle)
        + axis * dot(axis, colour) * (1.0 - cos(angle));
}

fn crown_outward(position: vec3f, centre: vec3f, radii: vec3f) -> vec3f {
    let r = max(radii, vec3f(1e-6));
    let grad = (position - centre) / (r * r);
    let sq = dot(grad, grad);
    return select(vec3f(0.0), grad * inverseSqrt(sq), sq > 1e-12);
}

fn canopy_normal(face: vec3f, outward: vec3f, bend: f32) -> vec3f {
    if (bend <= 0.0 || dot(outward, outward) < 0.25) {
        return face;
    }
    let bent = mix(face, outward, bend);
    let sq = dot(bent, bent);
    return select(outward, bent * inverseSqrt(sq), sq > 1e-8);
}

fn canopy_normal_weight(bend: f32, subpixel: f32) -> f32 {
    return bend * mix(0.10, 1.0, smoothstep(0.03, 0.50, clamp(subpixel, 0.0, 1.0)));
}

fn wrapped(cosine: f32, wrap: f32) -> f32 {
    if (wrap <= 0.0) {
        return max(cosine, 0.0);
    }
    return max(cosine + wrap, 0.0) / (1.0 + wrap);
}

fn sheen(normal: vec3f, to_eye: vec3f, f0: f32) -> f32 {
    if (f0 <= 0.0) {
        return 0.0;
    }
    let grazing = 1.0 - clamp(dot(normal, to_eye), 0.0, 1.0);
    let sq = grazing * grazing;
    return f0 + (1.0 - f0) * sq * sq * grazing;
}

fn highlight(n: vec3f, to_sun: vec3f, to_eye: vec3f, f0: f32, roughness: f32) -> vec2f {
    if (f0 <= 0.0 || dot(n, to_eye) <= 0.0) {
        return vec2f(0.0);
    }
    let half_way = normalize(to_sun + to_eye);
    let alpha = max(roughness * roughness, 0.01);
    let exponent = 2.0 / (alpha * alpha) - 2.0;
    let spread = (exponent + 2.0) / 8.0 * pow(max(dot(n, half_way), 1e-6), exponent);
    return vec2f(sheen(half_way, to_eye, f0), spread);
}

fn leaf_detail_fields(surface: vec4f) -> vec2f {
    return (surface.xy - 128.0 / 255.0) / 0.49;
}

// What the relief, the fine veins and the mottle of a leaf do to its colour,
// as a factor; `fields` is `leaf_detail_fields`.
fn leaf_modulation(relief: f32, fields: vec2f, mottle: f32) -> f32 {
    return 1.0 + 0.36 * relief + 0.60 * fields.x + mottle * fields.y * 1.48;
}

// How far a leaf's drawn hue ages it: `draw` about its middle, over the span
// of the family's brightness row.
fn leaf_age(draw: f32, brightness: vec2f) -> f32 {
    return (draw - 0.5) * (brightness.y - brightness.x);
}

// The margin where the eye can tell it from the blade, and its `share` of the
// blade where the leaf is too small on the screen (`width`, its footprint).
fn leaf_margin_seen(margin: f32, share: f32, width: f32) -> f32 {
    return mix(margin, share, smoothstep(0.5, 2.0, width));
}

// The varied pigment under the blade's modulation, and what the margin adds.
fn leaf_colour(varied: vec3f, modulation: f32, margin: vec3f) -> vec3f {
    return clamp(varied * modulation + margin, vec3f(0.0), vec3f(1.0));
}

// Horizon-mask high-frequency atlas vein pleats at grazing view angles so
// pleated facets do not flip across the grazing sky Fresnel rim.
fn leaf_pleat_blur(subpixel: f32, nv: f32) -> f32 {
    return 1.0 - (1.0 - subpixel) * smoothstep(0.06, 0.42, nv);
}

fn leaf_filter(width: f32, variance: f32) -> f32 {
    return smoothstep(0.06, 0.6, width * (1.0 + variance));
}

fn leaf_alpha_eval(field: f32, field_fw: f32, coord: vec2f, coord_fw: vec2f, organ: bool) -> f32 {
    let aa = max(field_fw, 0.008);
    if (organ || coord.x <= 0.0) {
        return 1.0;
    }
    return mix(
        saturate(0.5 + (field - 0.5) / aa),
        field,
        smoothstep(0.012, 0.05, max(coord_fw.x, 0.5 * coord_fw.y)),
    );
}

fn leaf_margin_eval(field: f32, field_fw: f32, width: f32) -> f32 {
    let edge = 0.5 + 0.5 * width / (width + 0.025);
    let aa = max(field_fw, 0.002);
    return (1.0 - smoothstep(edge - aa, edge + aa, field)) * min(1.0, 1024.0 * width);
}

fn leaf_pigment(front: bool, face: vec3f, relief: f32, age: f32, mottle: f32) -> vec3f {
    let warm = vec3f(1.0, 0.78, 0.32);
    let pigment = face * (1.0 + vec3f(0.75, 0.12, -0.36) * (age + 0.45 * mottle));
    return mix(pigment, warm * (0.08 + max(face.g, face.r)), select(0.65, 0.52, front) * relief);
}

fn leaf_roughness(gloss: f32, relief: f32, grain: f32, variance: f32, subpixel: f32) -> f32 {
    let rough = clamp(1.0 - 0.83 * sqrt(gloss) + 0.12 * relief + 0.16 * grain, 0.24, 1.0);
    let sq = min(1.0, rough * rough + variance);
    return sqrt(mix(sq, 1.0, subpixel));
}

fn cuticle_ggx(nl: f32, nv: f32, nh: f32, rough: f32, f0: f32, rise: f32) -> vec2f {
    let alpha = rough * rough;
    let a2 = alpha * alpha;
    let d = 1.0 - nh * nh * (1.0 - a2);
    let v = nl * sqrt(nv * nv * (1.0 - a2) + a2) + nv * sqrt(nl * nl * (1.0 - a2) + a2);
    let single = a2 / max(2.0 * d * d * v, 1e-6);
    let k = 0.68 * alpha;
    let avg = 1.0 - k * (5.0 / 6.0);
    let weight = smoothstep(0.0, 0.02, f0);
    let fresnel = f0 + (1.0 - f0) * weight / 21.0;
    let bounce = fresnel * fresnel * avg / (1.0 - fresnel * (1.0 - avg));
    let reflected = mix(f0, 1.0, rise * weight);
    let multiple = 0.3 * k * (1.0 + nl) * (1.0 + nv) * bounce;
    return vec2f(reflected, reflected * single + multiple);
}

fn cuticle_glint(n: vec3f, sun: vec3f, eye: vec3f, f0: f32, rough: f32, blur: f32) -> vec2f {
    let nv = dot(n, eye);
    if (nv <= 0.0) {
        return vec2f(0.0);
    }
    let mean = vec2f(f0, 0.25 * f0);
    if (blur >= 1.0) {
        return mean;
    }
    let h = normalize(eye + sun);
    let nh = saturate(dot(n, h));
    let nl = saturate(dot(n, sun));
    let edge = 1.0 - saturate(dot(h, eye));
    let rise = edge * edge * edge * edge * edge;
    let wax = max(0.30, rough * (0.48 + 0.52 * blur));
    let broad = mix(rough, 1.0, 0.24);
    let coat = cuticle_ggx(nl, nv, nh, wax, 0.81 * f0, rise);
    let cells = cuticle_ggx(nl, nv, nh, broad, f0, rise);
    return mix(mix(cells, coat, 0.85 * (1.0 - rough * rough)), mean, blur);
}

// A passive sheet has the same transmission in either direction. The
// authored RGB is the pigment weight. Veins already lengthen the optical
// path in the bake. The first 2% of a blade tapers into the opaque peg.
fn leaf_optical_transmittance(row: vec4f, alpha: f32, along: f32, flower: bool, withered: f32) -> vec3f {
    let depth = alpha / max(1.0 - alpha, 0.001);
    let blade = select(smoothstep(0.0, 0.02, along), 1.0, flower);
    // Strength owns the amplitude. Normalize the linear pigment ratios,
    // tapering smoothly to zero for near-black tints.
    let peak = max(row.r,max(row.g,row.b));
    let shoulder = 0.12 * (1.0 - peak);
    let pigment = row.rgb * inverseSqrt(peak*peak + shoulder*shoulder);
    // Red-dominant tissue absorbs more green. Fade the correction out
    // for neutral colours and near-black tints.
    let red = saturate((row.r - max(row.g,row.b)) / max(0.06,row.r));
    let tint = pigment * vec3f(1.0,1.0 - 0.80*red,1.0);
    return tint * (row.w * exp(-depth) * blade * (1.0 - 0.75 * saturate(withered)));
}

fn leaf_face(upper: vec3f, lower: vec3f, dead: vec4f, front: bool, withered: f32) -> vec3f {
    let progress = saturate(withered * dead.w);
    return select(mix(select(lower,upper,front), dead.rgb, progress), dead.rgb, progress >= 1.0);
}

// Diffuse scattering by a mat of pale hairs. The projected fibre coverage
// rises at grazing incidence. Filter the local grain with the blade footprint.
fn leaf_felt(col: vec3f, density: f32, nv: f32, grain: f32, blur: f32) -> vec3f {
    if (density == 0.0) { return col; }
    let rim = 1.0 - saturate(nv);
    let silver = vec3f(0.68,0.70,0.63) + 0.21 * rim * rim;
    return mix(col, silver, density * (0.80 + 0.09 * grain * (1.0 - blur)));
}

// Dielectric F0, roughness and sheen on each face.
fn leaf_cuticle(front: bool, f0: f32, rough: f32, sheen_amount: f32, density: f32, grain: f32) -> vec3f {
    if (density > 0.0 && !front) {
        let matte = vec3f(0.12*f0, 0.94 + 0.05*grain, 0.0);
        return mix(vec3f(0.48*f0, mix(rough,1.0,0.54), 0.35*sheen_amount), matte, density);
    }
    return select(vec3f(0.48*f0, mix(rough,1.0,0.54), 0.35*sheen_amount),
                  vec3f(f0,rough,sheen_amount), front);
}

// Filmic front-lit anthocyanin luminance parity calibration for ACES-tonemapped
// deferred foliage (e.g. UE 5.9): lifts deep anthocyanin-red diffuse albedo to
// match WebGPU AgX natural coral-crimson luminance without clipping orange or
// altering any green/neutral foliage (`r <= max(g, b)` returns exact `col`).
fn leaf_anthocyanin_diffuse_lift(col: vec3f) -> vec3f {
    let red_antho = saturate(col.r - max(col.g, col.b));
    if (red_antho <= 0.001) {
        return col;
    }
    let k = smoothstep(0.015, 0.26, red_antho);
    return saturate(col * (1.0 + 0.44 * k) + vec3f(0.088, 0.046, 0.036) * k);
}

// Match ACES daylight on dark green tissue. Relative chroma avoids a
// narrow hue transition on bright veins. The denominator floor fades
// the correction to zero on near-black pigment.
fn leaf_aces_diffuse(col: vec3f) -> vec3f {
    let chroma = (col.g - max(col.r, col.b)) / max(0.06, col.g);
    let lift = smoothstep(0.0, 0.30, chroma) * vec3f(0.026, 0.040, 0.015);
    return saturate(leaf_anthocyanin_diffuse_lift(col) + lift);
}

// A triangular fold keeps the derived coefficients continuous as forest
// clusters interpolate seeds through an integer boundary.
fn leaf_fold(t: f32) -> f32 {
    return abs(2.0 * fract(t) - 1.0);
}

fn leaf_expansion(p: vec2f, s: f32, seed: vec2f, amount: f32) -> vec2f {
    if (amount == 0.0 || s <= 0.0) { return vec2f(0.0); }
    let growth = seed * 2.0 - 1.0;
    let sweep = 0.085 * (2.0 * leaf_fold(dot(seed, vec2f(3.17, 5.43))) - 1.0);
    let width = 0.24 * growth.x * p.x * (2.0 - s);
    return amount * s * vec2f(width + sweep * s * p.y, 0.20 * growth.y * p.y);
}

fn shaft_seed(frame: vec4f, seed: vec2f) -> vec2f {
    if (dot(frame.xyz, frame.xyz) <= 1e-14) { return seed; }
    let phase = vec2f(dot(frame.xyz, vec3f(83.0, 137.0, 41.0)),
                      dot(frame.xyz, vec3f(151.0, -53.0, 107.0)));
    return vec2f(leaf_fold(seed.x + phase.x), leaf_fold(seed.y + phase.y));
}

fn blade_seed(frame: vec4f, pivot: vec4f, seed: vec2f, ch: u32) -> vec2f {
    if (dot(frame.xyz, frame.xyz) <= 1e-14) { return seed; }
    let c = f32(ch);
    let k1 = vec3f(83.0 + 37.0 * c, 137.0 - 59.0 * c, 41.0 + 73.0 * c);
    let k2 = vec3f(67.0 - 43.0 * c, 173.0 + 29.0 * c, 29.0 + 61.0 * c);
    let m1 = vec3f(151.0 - 41.0 * c, -53.0 + 83.0 * c, 107.0 - 37.0 * c);
    let m2 = vec3f(-97.0 + 53.0 * c, 131.0 - 47.0 * c, 59.0 + 71.0 * c);
    let p1 = dot(frame.xyz, k1) + dot(pivot.xyz, k2) + pivot.w * (1.6180339 + 0.7320508 * c);
    let p2 = dot(frame.xyz, m1) + dot(pivot.xyz, m2) + pivot.w * (2.7182818 + 0.4142136 * c);
    return vec2f(leaf_fold(seed.x + p1), leaf_fold(seed.y + p2));
}

fn leaf_flush_seed(seed_col: vec2f, seed_edge: vec2f) -> vec2f {
    return vec2f(
        leaf_fold(seed_col.x * 3.1 + seed_edge.y * 5.7),
        leaf_fold(seed_col.y * 4.3 + seed_edge.x * 2.9),
    );
}

fn leaf_chirality(seed_u: f32, form_var: f32) -> f32 {
    return select(1.0, select(1.0, -1.0, seed_u < 0.5), form_var > 0.0);
}

fn leaf_qaxis(axis: vec3f, angle: f32) -> vec4f {
    let h = 0.5 * angle;
    return vec4f(axis * sin(h), cos(h));
}

fn leaf_qmul(a: vec4f, b: vec4f) -> vec4f {
    return vec4f(
        a.w * b.xyz + b.w * a.xyz + cross(a.xyz, b.xyz),
        a.w * b.w - dot(a.xyz, b.xyz),
    );
}

fn leaf_qrot(q: vec4f, v: vec3f) -> vec3f {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

fn leaf_blade_pose(
    frame: vec4f,
    pose_a: vec2f,
    pose_b: vec2f,
    sky: f32,
    thickness: f32,
    form_var: f32,
    scatter: f32,
    petiole: f32,
    spray_up: vec3f,
    chir: f32,
) -> vec4f {
    let span2 = dot(frame.xyz, frame.xyz);
    let flex = (1.0 - smoothstep(1.15, 2.20, thickness)) * form_var;
    if (flex <= 0.001 || frame.w >= 1024.0 || span2 <= 1e-14) {
        return vec4f(0.0, 0.0, 0.0, 1.0);
    }
    let span = sqrt(span2);
    let b_axis = frame.xyz / span;
    let ref_up = select(vec3f(0.0, 0.0, 1.0), vec3f(1.0, 0.0, 0.0), abs(b_axis.z) > 0.92);
    let b_side = normalize(cross(b_axis, ref_up));
    let b_face = cross(b_side, b_axis);
    let sc = clamp(scatter, 0.0, 1.0);
    let pet = clamp(petiole, 0.0, 1.0);
    let sv = clamp(sky, 0.0, 1.0);
    let up = vec3f(spray_up.x * chir, spray_up.y, spray_up.z);
    let axis_up = dot(b_axis, up);
    let twist = (pose_a.x * 2.0 - 1.0) * (0.26 + 0.44 * sc) * (0.65 + 0.65 * pet) * flex;
    let sky_incl = -axis_up * (1.0 - sv) * 0.28 * flex + (pose_b.x * 2.0 - 1.0) * sv * 0.34 * flex;
    let pitch = sky_incl + (pose_a.y * 2.0 - 1.0) * (0.16 + 0.28 * sc) * flex;
    let yaw = (pose_b.y * 2.0 - 1.0) * (0.14 + 0.28 * sc) * (0.75 + 0.45 * pet) * flex;
    var q = leaf_qmul(leaf_qaxis(b_side, pitch), leaf_qaxis(b_axis, twist));
    q = leaf_qmul(leaf_qaxis(b_face, yaw), q);
    let g_raw = cross(b_axis, -up);
    let g_len = length(g_raw);
    if (g_len > 1e-4) {
        let load = clamp(span / 0.09, 0.25, 1.45) * (0.45 + 0.95 * pet);
        let droop_u = leaf_fold(pose_a.x * 3.17 + pose_b.y * 5.41);
        let droop = 0.30 * flex * load * g_len * (0.35 + 1.15 * droop_u);
        q = leaf_qmul(leaf_qaxis(g_raw / g_len, droop), q);
    }
    return q;
}

fn leaf_cell_hash(c: vec3i) -> vec2f {
    let h = (bitcast<u32>(c.x) * 73856093u)
        ^ (bitcast<u32>(c.y) * 19349663u)
        ^ (bitcast<u32>(c.z) * 83492791u);
    return vary(h) * 2.0 - 1.0;
}

fn leaf_cohort_shift(limb_id: u32, has_limb: bool, local_pos: vec3f, var_span: f32, chroma_var: f32) -> vec2f {
    let strength = clamp(max(chroma_var, smoothstep(0.0, 0.02, var_span)), 0.0, 1.0);
    if (strength <= 0.001) { return vec2f(0.0); }
    let p = local_pos / 0.85;
    let c = vec3i(floor(p));
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    var spatial = vec2f(0.0);
    for (var i = 0u; i < 8u; i++) {
        let o = vec3i(i32(i & 1u), i32((i >> 1u) & 1u), i32(i >> 2u));
        let wt = select(1.0 - w.x, w.x, o.x != 0)
            * select(1.0 - w.y, w.y, o.y != 0)
            * select(1.0 - w.z, w.z, o.z != 0);
        spatial += leaf_cell_hash(c + o) * wt;
    }
    let limb_v = vary(limb_id ^ 0x517cc1b7u) * 2.0 - 1.0;
    return select(spatial, mix(spatial, limb_v, 0.55), has_limb) * strength;
}

fn leaf_blade_color(
    pigment: vec3f,
    seed_col: vec2f,
    hue_range: vec2f,
    bright_range: vec2f,
    along_spray: f32,
    cohort: vec2f,
    chroma_var: f32,
    withered: f32,
) -> vec3f {
    let live = chroma_var * (1.0 - saturate(withered));
    let tip = (clamp(along_spray, 0.0, 1.0) - 0.5) * 2.0;
    let hue = mix(hue_range.x, hue_range.y, seed_col.x)
        + live * (0.018 * (seed_col.x * 2.0 - 1.0) + 0.013 * cohort.x);
    let bright = max(
        0.42,
        1.0 + mix(bright_range.x, bright_range.y, seed_col.y)
            + live * (0.46 * (seed_col.y * 2.0 - 1.0) + 0.24 * cohort.y + 0.16 * tip),
    );
    let warmth = vec3f(1.0) + live * (vec3f(0.28, 0.09, -0.18) * cohort.x + vec3f(0.08, 0.09, -0.05) * tip);
    var col = hue_shift(pigment, hue) * bright * warmth;
    let luma = dot(col, vec3f(0.213, 0.715, 0.072));
    let sat = live * 0.14 * (leaf_fold(seed_col.x * 3.7 + seed_col.y * 2.3) * 2.0 - 1.0);
    col = col + (col - vec3f(luma)) * sat;
    return max(col, vec3f(0.0));
}

fn leaf_surface_variation(rough: f32, sky: f32, seed_surf: vec2f, strength: f32) -> vec2f {
    if (strength <= 0.001) { return vec2f(rough, 1.0); }
    let sv = clamp(sky, 0.0, 1.0);
    let r = clamp(rough + strength * ((0.5 - sv) * 0.14 + (seed_surf.x * 2.0 - 1.0) * 0.13), 0.18, 1.0);
    let t = clamp(1.0 + strength * ((0.5 - sv) * 0.32 + (seed_surf.y * 2.0 - 1.0) * 0.14), 0.55, 1.45);
    return vec2f(r, t);
}

fn leaf_sdf_warp_coord(coord: vec2f, seed_edge: vec2f, strength: f32) -> vec2f {
    if (strength <= 0.001 || coord.x <= 0.0) { return coord; }
    let s = clamp(coord.x, 0.0, 1.0);
    let v = clamp(coord.y, -1.0, 1.0);
    let asym = (seed_edge.x * 2.0 - 1.0) * 0.11 * strength;
    let phase = (seed_edge.y * 2.0 - 1.0) * 0.075 * strength;
    let stagger = (leaf_fold(seed_edge.x * 3.7 + seed_edge.y * 5.1) * 2.0 - 1.0) * 0.055 * strength;
    let sw = clamp(s + (phase + stagger * v) * s * (1.0 - s), 0.0, 1.0);
    let vw = clamp(v + asym * (1.0 - v * v) * smoothstep(0.0, 0.20, s), -1.0, 1.0);
    return vec2f(sw, vw);
}

fn leaf_edge_cut(coord: vec2f, field: f32, seed_edge: vec2f, strength: f32, season: f32) -> f32 {
    if (strength <= 0.001 || coord.x <= 0.04) { return field; }
    let roll = leaf_fold(seed_edge.x * 7.31 + seed_edge.y * 11.17);
    let chance = mix(0.14, 0.36, saturate(season)) * strength;
    if (roll >= chance) { return field; }
    let side = select(-1.0, 1.0, leaf_fold(seed_edge.x * 13.7 + 0.31) > 0.5);
    let s0 = mix(0.24, 0.78, leaf_fold(seed_edge.y * 5.93 + 0.17));
    let v0 = side * mix(0.58, 0.92, leaf_fold(seed_edge.x * 4.19 + seed_edge.y * 2.83));
    let r = mix(0.055, 0.115, saturate(season) * 0.5 + 0.5 * leaf_fold(seed_edge.x * 9.13));
    let ds = (coord.x - s0) / (r * 1.15);
    let dv = (coord.y - v0) / (r * 1.45);
    let bite = max(0.0, 1.0 - (ds * ds + dv * dv));
    return max(0.0, field - 0.34 * bite * bite * strength);
}

// W of a sheet that a coarser level draws as a flat blade for several parts
// (`frame.rs`): one that shows its upper face alone, and below nought one that
// shows both, or its underside alone.
const LEAF_BLADE: f32 = 1040.0;
const LEAF_BLADE_UNDER: f32 = -1048.0;

// Reconstruct a vector in the local frame of this sheet, independent of
// its translation and rotation on a composite spray.
fn leaf_offset(frame: vec4f, normal: vec3f, s: f32, seed: vec2f, amount: f32) -> vec3f {
    if (amount == 0.0 || s <= 0.0) { return vec3f(0.0); }
    let axis = frame.xyz;
    let span = length(axis);
    if (frame.w >= 1024.0 && span > 1e-7) {
        let n = axis / span;
        let reference_axis = select(vec3f(1,0,0), vec3f(0,0,1), abs(n.z) < 0.9);
        let x = normalize(cross(n, reference_axis));
        let y = cross(n, x);
        // A flat blade has no radial pair.
        let pair = select(frame.w - 1024.0, 528.0, frame.w == LEAF_BLADE);
        let hi = floor(pair / 32.0);
        let radial = ((pair - 32.0 * hi - 16.0) * x + (hi - 16.0) * y) * (span / 128.0);
        let local = shaft_seed(frame, seed);
        let d = leaf_expansion(vec2f(0.0, span * s), s, local, amount);
        let girth = 0.18 * (2.0 * local.x - 1.0) * amount * s * (2.0 - s);
        return n * d.y + x * d.x + radial * girth;
    }
    let side = cross(axis, normal);
    let side_len = length(side);
    if (span < 1e-7 || side_len < 1e-7) { return vec3f(0.0); }
    let d = leaf_expansion(vec2f(select(frame.w, 0.0, frame.w <= -1024.0), span * s), s, seed, amount);
    return side * (d.x / side_len) + axis * (d.y / span);
}

// How far across its blade a vertex at `v` stands off the midrib in metres: the
// offset its frame holds, or on a shaft the packed radius's share.
// A blade a coarser level draws holds none and is not cupped, twisted or waved.
fn leaf_lateral(frame: vec4f, v: f32) -> f32 {
    if (leaf_is_flat(frame.w)) { return 0.0; }
    if (frame.w < 1024.0) { return frame.w; }
    let pair = frame.w - 1024.0;
    let hi = floor(pair / 32.0);
    let radius = length(vec2f(pair - 32.0 * hi - 16.0, hi - 16.0)) * length(frame.xyz) / 128.0;
    return radius * v;
}

// The blade's half width there. Zero on the midrib, where nothing that follows
// the width has any height.
fn leaf_half_width(frame: vec4f, v: f32) -> f32 {
    return select(0.0, abs(leaf_lateral(frame, v) / v), abs(v) > 1e-3);
}

// The direction a whole blade bends in: the way its open sheet faces, since the
// cup leans each margin's own normal outward and would spread a narrow tip. A
// closed needle has no one face and keeps the vertex's normal.
fn sheet_face(face: vec3f, normal: vec3f) -> vec3f {
    return select(normalize(normal), face, dot(face, face) > 0.0);
}

// A single per-blade stiffness factor multiplies the existing analytical
// height and both partials, including tip twist and the margin wave.
fn blade_flex(seed: vec2f, amount: f32) -> f32 {
    return 1.0 + amount * (0.85 * leaf_fold(dot(seed, vec2f(5.37, 2.71))) - 0.32);
}

// Young flush and sky exposure warm the blade. Vary saturation independently
// and move a low-frequency patch across the blade in its own coordinates.
fn leaf_flush(rgb: vec3f, uv: vec2f, seed: vec2f, sky: f32, amount: f32) -> vec3f {
    if (amount == 0.0) { return rgb; }
    let flush = 2.0 * leaf_fold(dot(seed, vec2f(4.91, 7.13))) - 1.0;
    let warmth = 0.66 * flush + 0.34 * (2.0 * sky - 1.0);
    let offset_uv = uv - vec2f(seed.x, seed.y * 2.0 - 1.0);
    let mottle = 0.085 * (max(0.0, 1.0 - 6.0 * dot(offset_uv, offset_uv)) - 0.12);
    let luma = dot(rgb, vec3f(0.213, 0.715, 0.072));
    let saturation = (rgb - vec3f(luma)) * (0.13 * (seed.y * 2.0 - 1.0) + 0.05 * flush);
    // Less chlorophyll in the newest tissue raises reflectance in all bands.
    let lightness = mottle + 0.24 * max(flush, 0.0) + 0.06 * sky;
    let gain = vec3f(0.52, 0.21, -0.15) * warmth + vec3f(lightness);
    return saturate(rgb + amount * (rgb * gain + saturation));
}

// Shared with foliage::leaf_senescence. `axis_x` is the x of the leaf's side,
// which no pose row turns; the packed rotation survives compaction.
fn leaf_senescence(clock: f32, sky: f32, axis_x: f32) -> f32 {
    let delay = 0.38 * (1.0 - sky) + 0.08 * (1.0 + axis_x);
    return saturate((clock - delay) / 0.46);
}

// Signed phase in a single interpolant. A persistent blade neither
// flushes with the new cohort nor takes on its autumn colour.
fn leaf_tint(phase: vec4f, sky: f32, axis_x: f32) -> f32 {
    if (phase.w >= 1.0 || saturate(0.5 + 0.5 * axis_x) < phase.w) { return 0.0; }
    return leaf_senescence(phase.x, sky, axis_x) - phase.y;
}

fn leaf_season(rgb: vec3f, dead: vec3f, sky: f32, red: f32, progress: f32, young: f32) -> vec3f {
    let flush = rgb * vec3f(1.0 + 0.85 * young, 1.0 + 0.08 * young, 1.0 - 0.18 * young);
    let gold = vec3f(0.72, 0.40, 0.024);
    let crimson = vec3f(0.57, 0.018, 0.008);
    let tint = mix(gold, crimson, red * smoothstep(0.02, 0.74, sky) * smoothstep(0.08, 0.48, progress));
    let colour = mix(flush, tint, smoothstep(0.0, 0.42, progress));
    return mix(colour, dead, smoothstep(0.67, 0.96, progress));
}

// Analytic per-blade 3D physical leaf surface deformation z(s, v) and exact
// parametric partial derivatives (dz/ds, dz/dv), all in metres on the unscaled
// leaf element mesh. Combines midrib longitudinal arch/droop, smooth transverse
// V-fold cupping, asymmetric helical twist, and subtle margin undulation using
// continuous thickness compliance shared identically by WebGPU Studio, Forest,
// and Unreal Engine 5.9.
// Strictly C1-clamped to 0 at the petiole junction (`s == 0`) so zero leaf-petiole
// detachment can ever occur, and vanishes continuously on thick rigid needles.
// `half` is the blade's half width here in metres and its change over s: the
// cup, twist and wave never stand further off the midrib than the blade is wide,
// so a narrow blade runs out to its own tip.
// Returns vec3f(z_m, dz_ds, dz_dv). Pair with `leaf_surface_curl_slopes` to divide
// `(dz_ds, dz_dv)` by each element's actual physical length & half-width `(L, W)`.
fn leaf_surface_curl(
    coord: vec2f,
    seed: vec2f,
    thickness: f32,
    amount: f32,
    span: f32,
    fold: f32,
    half: vec2f,
) -> vec3f {
    let flex = 1.0 - smoothstep(1.15, 2.20, thickness);
    if (coord.x <= 0.0 || flex <= 0.001) {
        return vec3f(0.0);
    }
    let s = clamp(coord.x, 0.0, 1.0);
    let v = clamp(coord.y, -1.0, 1.0);
    let amp_long = 0.068 * (min(span, 0.12) / 0.12);
    // A smooth minimum of the full height and the half width.
    let amp_full = 0.030 * (min(span, 0.12) / 0.12);
    let share = min(half.x / max(amp_full, 1e-9), 8.0);
    let share2 = share * share;
    let share8 = share2 * share2 * share2 * share2;
    let limit = pow(1.0 + share8, -0.125);
    let amp_trans = amp_full * share * limit;
    let taper = half.y * limit / (1.0 + share8);

    let r1 = clamp(seed.x, 0.0, 1.0);
    let r2 = clamp(seed.y, 0.0, 1.0);
    let r3 = fract(r1 * 7.13 + r2 * 3.71);
    let r4 = fract(r1 * 11.37 + r2 * 5.29);

    let droop = mix(0.14, 0.30, r1) * flex;
    let arch = mix(0.08, 0.20, r2) * flex;
    let cup = (mix(0.32, 0.56, r3) + 0.18 * fold) * flex;
    let twist = (r4 - 0.5) * 0.56 * flex;
    let wave_amp = mix(0.055, 0.115, fract(r1 + r2)) * flex;
    let wave_ph = r3 * 6.2831853;

    let s2 = s * s;
    let v2 = v * v;

    // 1. Longitudinal midrib arch & graceful tip droop (vanishes as s^2 at petiole).
    let z_long = amp_long * (arch * s2 * (1.0 - 0.65 * s) - droop * s2);
    let dz_long_ds = amp_long * (arch * (2.0 * s - 1.95 * s2) - 2.0 * droop * s);

    // 2. Transverse V-fold & cupping across midrib (smooth hyperbolic keel at v = 0).
    let env = s2 * (1.75 - 0.75 * s);
    let denv_ds = s * (3.50 - 2.25 * s);
    let v_rad = sqrt(v2 + 0.0225);
    let f_cup = 0.55 * (v_rad - 0.15) + 0.45 * v2;
    let df_cup_dv = 0.55 * (v / v_rad) + 0.90 * v;
    let z_cup = amp_trans * cup * env * f_cup;
    let dz_cup_ds = amp_trans * cup * denv_ds * f_cup;
    let dz_cup_dv = amp_trans * cup * env * df_cup_dv;

    // 3. Asymmetric helical twist & organic margin curl/undulation.
    let z_twist = amp_trans * twist * s2 * v;
    let dz_twist_ds = amp_trans * twist * 2.0 * s * v;
    let dz_twist_dv = amp_trans * twist * s2;

    let w_arg = 4.4 * s + wave_ph + 0.85 * v;
    let sw = sin(w_arg);
    let cw = cos(w_arg);
    let z_wave = amp_trans * wave_amp * s2 * v2 * sw;
    let dz_wave_ds = amp_trans * wave_amp * v2 * (2.0 * s * sw + 4.4 * s2 * cw);
    let dz_wave_dv = amp_trans * wave_amp * s2 * (2.0 * v * sw + 0.85 * v2 * cw);

    let z_m = z_long + z_cup + z_twist + z_wave;
    let rise = cup * env * f_cup + twist * s2 * v + wave_amp * s2 * v2 * sw;
    let dz_ds = dz_long_ds + dz_cup_ds + dz_twist_ds + dz_wave_ds + taper * rise;
    let dz_dv = dz_cup_dv + dz_twist_dv + dz_wave_dv;
    return vec3f(z_m, dz_ds, dz_dv) * blade_flex(seed, amount);
}

// Convert canonical parametric blade-curl derivatives `(dz/ds, dz/dv)` (metres)
// into exact dimensionless physical surface slopes `(dz/dL, dz/dW)` along each
// blade's actual midrib (`s`) and cross-blade (`v`) tangent axes using the 2x2
// inverse Jacobian of the unscaled, undisplaced element mesh position `P_mesh(s, v)`.
// `d_lateral` is the screen derivative pair of `leaf_lateral`.
// Invariant to uniform per-instance scaling and shared identically across WebGPU
// Studio, Forest, and Unreal Engine 5.9.
fn leaf_surface_curl_slopes(
    coord: vec2f,
    seed: vec2f,
    thickness: f32,
    amount: f32,
    span: f32,
    fold: f32,
    dpdx_p: vec3f,
    dpdy_p: vec3f,
    dpdx_uv: vec2f,
    dpdy_uv: vec2f,
    d_lateral: vec2f,
) -> vec2f {
    let det = dpdx_uv.x * dpdy_uv.y - dpdy_uv.x * dpdx_uv.y;
    if (abs(det) <= 1e-12) {
        return vec2f(0.0);
    }
    let inv_det = 1.0 / det;
    let dp_ds = (dpdx_p * dpdy_uv.y - dpdy_p * dpdx_uv.y) * inv_det;
    let dp_dv = (dpdy_p * dpdx_uv.x - dpdx_p * dpdy_uv.x) * inv_det;
    let raw_len = length(dp_ds);
    let raw_hw = length(dp_dv);
    // The half width the vertices were lifted by, which no cup lengthens, and
    // its change along s: at one v the offset moves by v times that.
    let half = (d_lateral.y * dpdx_uv.x - d_lateral.x * dpdy_uv.x) * inv_det;
    let widen = (d_lateral.x * dpdy_uv.y - d_lateral.y * dpdx_uv.y) * inv_det;
    let taper = select(0.0, sign(half) * widen / coord.y, abs(coord.y) > 1e-3);
    let curl = leaf_surface_curl(coord, seed, thickness, amount, span, fold, vec2f(abs(half), taper));
    let slope_s = select(0.0, curl.y / raw_len, raw_len > 1e-7);
    let slope_v = select(0.0, curl.z / raw_hw, raw_hw > 1e-7);
    return vec2f(slope_s, slope_v);
}

// Perturb a leaf's geometric surface normal by both atlas venation/bullation
// tilt (`encoded` in [0, 1]) and exact analytical 3D blade-curl physical slopes
// (`curl_slope = (dz/dL, dz/dW)`), resolving the tangent frame `(dP/ds, dP/dv)`
// orthogonal to `n` from screen-space derivatives (including reflected UVs).
fn leaf_surface_normal(
    n: vec3f,
    dpdx_w: vec3f,
    dpdy_w: vec3f,
    dpdx_c: vec2f,
    dpdy_c: vec2f,
    encoded: vec2f,
    curl_slope: vec2f,
    face_sign: f32,
    blur: f32,
) -> vec3f {
    let det = dpdx_c.x * dpdy_c.y - dpdy_c.x * dpdx_c.y;
    if (abs(det) <= 1e-12) {
        return n;
    }
    let orientation = sign(det) * face_sign;
    let atlas_tilt = select(
        (encoded - 128.0 / 255.0) * ((1.0 - blur) / 0.49),
        vec2f(0.0),
        blur >= 1.0,
    );
    let total_tilt = (atlas_tilt - curl_slope) * orientation;
    let along_raw = dpdx_w * dpdy_c.y - dpdy_w * dpdx_c.y;
    let across_raw = dpdy_w * dpdx_c.x - dpdx_w * dpdy_c.x;
    let along = along_raw - n * dot(n, along_raw);
    let across = across_raw - n * dot(n, across_raw);
    let t = along * inverseSqrt(max(dot(along, along), 1e-24));
    let b = across * inverseSqrt(max(dot(across, across), 1e-24));
    return normalize(n + total_tilt.x * t + total_tilt.y * b);
}

// How far out a blade that stands for round needles turns at its edges, of a
// true circle: the needles are prisms, and turn a little less far. By measure,
// against the finest level under a low, a high and a facing sun.
const LEAF_ROUND: f32 = 0.8;

// The normal of a flat blade a coarser level draws for several parts turned
// every way: toward the eye down its middle and out at its edges, however the
// blade itself is rolled. `v` runs across it from -1 to 1. Unreal's material
// alone reads it: the renderer takes the blade's own normals, which turn as
// far as its plant's parts do (`frame.rs`, `turns`).
fn leaf_round_normal(
    n: vec3f,
    eye: vec3f,
    v: f32,
    dpdx_w: vec3f,
    dpdy_w: vec3f,
    dpdx_c: vec2f,
    dpdy_c: vec2f,
) -> vec3f {
    let det = dpdx_c.x * dpdy_c.y - dpdy_c.x * dpdx_c.y;
    let along = (dpdx_w * dpdy_c.y - dpdy_w * dpdx_c.y) * sign(det);
    let across = (dpdy_w * dpdx_c.x - dpdx_w * dpdy_c.x) * sign(det);
    let side = cross(along, eye);
    let ahead = cross(side, along);
    if (dot(side, side) <= 1e-24 || dot(ahead, ahead) <= 1e-30) {
        return n;
    }
    let out = clamp(LEAF_ROUND * v, -1.0, 1.0) * select(-1.0, 1.0, dot(side, across) >= 0.0);
    return normalize(side) * out + normalize(ahead) * sqrt(1.0 - out * out);
}

fn leaf_is_flat(mark: f32) -> bool {
    return mark <= -1024.0 || abs(mark - LEAF_BLADE) < 0.5;
}

// Whether the eye sees the upper surface of a sheet, by its W, whose face is `toward` it.
// A closed shaft has no underside, and a blade may stand for one side alone.
fn leaf_front(mark: f32, toward: bool) -> bool {
    return mark >= 1024.0 || (toward && mark > LEAF_BLADE_UNDER + 4.0);
}

// Volumetric canopy interior chlorophyll/pigment-filtered bounce light (PR #235 Option 2).
// Peaks in the sunlit-adjacent mid-canopy translucent shell and falls off into rich
// deep ambient occlusion toward the shadowed core so outer clusters pop in 3D depth.
fn canopy_interior_bounce(
    sky_vis: f32,
    exposed: f32,
    leaf_tint: vec3f,
    trans_tint: vec3f,
) -> vec3f {
    let sv = clamp(sky_vis, 0.0, 1.0);
    let shade = clamp(1.0 - exposed, 0.0, 1.0);
    let pocket = 0.05 + 0.62 * sv * sqrt(sv);
    let filtered = mix(leaf_tint, max(trans_tint, leaf_tint), 0.68);
    return shade * pocket * (vec3f(0.010) + 0.36 * filtered);
}

// Volumetric 3D canopy sky-visibility attenuation (PR #235).
fn volumetric_sky_occlusion(sky_vis: f32, strength: f32, scale: f32, floor_min: f32) -> f32 {
    let depth = clamp(1.0 - sky_vis, 0.0, 1.0);
    return max(1.0 - clamp(strength, 0.0, 1.0) * scale * depth, floor_min);
}

// Petal coordinates run from throat to tip and from midline to either edge.
// The caller supplies fwidth(coord). Fade each band before half a cycle per
// pixel, leaving zero mean relief and the authored colour when unresolved.
struct PetalSurface {
    tint: vec3f,
    slope: vec2f,
    thickness: f32,
    nap: f32,
}

fn petal_surface(p: vec2f, pixel: vec2f, seed: vec2f, radial: vec2f) -> PetalSurface {
    let resolved = 1.0 - smoothstep(0.12, 0.85, max(pixel.x, pixel.y));
    let direction = radial * inverseSqrt(max(dot(radial, radial), 1e-12));
    let age = seed.x - 0.5;
    let petal = dot(direction, seed - 0.5);
    let rim = smoothstep(0.08, 1.0, p.x + 0.24*p.y*p.y);
    let blush = (0.5 - rim) * (1.0 + 0.42*age);

    // The secondary ribs peel away from the main fan partway up the blade.
    let flare = 1.18 - 0.46*p.x;
    let fan = p.y*flare + 0.025*sin(5.0*p.x + 6.28*seed.y)*p.y;
    let span = 1.21*pixel.y + 0.59*pixel.x;
    let phase = 6.2831853 * vec3f(3.0*fan, 6.0*fan + 1.2*p.x*p.x, 19.0*fan + seed.x);
    let footprint = vec3f(3.0*span, 6.0*span + 2.4*pixel.x, 19.0*span);
    let weight = vec3f(1.0) - smoothstep(vec3f(0.16), vec3f(0.48), footprint);
    let ribs = dot(cos(phase)*weight, vec3f(0.24, 0.20, 0.18));
    let tilt = dot(sin(phase)*weight, vec3f(0.036, 0.034, 0.041));
    let cell = sin(261.0*p.x + seed.y)*cos(176.0*p.y + seed.x)
        * (1.0 - smoothstep(0.15, 0.46, 42.0*pixel.x + 29.0*pixel.y));
    let density = 0.21*age + 0.145*petal - 0.36*blush - 0.17*ribs + 0.038*cell;
    let warmth = 0.23*blush + 0.105*(seed.y - 0.5) + 0.085*ribs;
    let tint = vec3f(density) + vec3f(0.45, -0.32, -0.72)*warmth;
    return PetalSurface(
        vec3f(1.0) + resolved*tint,
        vec2f(-0.36*p.y, 1.0)*tilt,
        1.0 + resolved*(0.19*ribs - 0.14*rim),
        resolved*(0.70 + 0.16*cell - 0.09*ribs),
    );
}

// A cone's scale: its petal's colour until the petals fall, green as the young
// fruit then, and the fruit's own, `skin`, once it is `ripe`.
fn scale_colour(petal: vec3f, skin: vec3f, petals: f32, ripe: f32) -> vec3f { // FRUIT
    return mix(mix(vec3f(0.052, 0.078, 0.022), petal, petals), skin, ripe); // FRUIT
} // FRUIT

// How light a scale's wood is where the petal it was has `coord`: the other
// scales stand over its foot, less so the wider they are `open`, and over the
// side it turns `inward`. Its end is worn pale, over the shade under its lip.
fn scale_shade(at: vec2f, blur: f32, open: f32, inward: bool) -> f32 { // FRUIT
    let coord = clamp(at, vec2f(0.0, -1.0), vec2f(1.0)); // FRUIT
    let deep = mix(mix(0.40, 0.55, open), 1.0, smoothstep(0.36, 0.97, coord.x)) * select(1.0, 0.8, inward); // FRUIT
    let end = coord.x + coord.y * coord.y / 6.0; // FRUIT
    let wide = max(blur, 0.012); // FRUIT
    let lip = smoothstep(0.945 - wide, 0.945 + wide, end); // FRUIT
    let under = smoothstep(0.80, 0.93, end) * (1.0 - lip); // FRUIT
    return deep * (1.0 + (0.55 * lip - 0.38 * under) * saturate(1.0 - 4.0 * (wide - 0.012))); // FRUIT
} // FRUIT

// Fruit cuticle, in local meridian coordinates. Interpolate between
// offset slices of the shared lattice to avoid seams at the stem and calyx.
fn fruit_noise(p: vec3f, footprint: f32) -> f32 {
    let keep = bark_pass(footprint);
    if (keep <= 0.0) { return 0.0; }
    let stride = vec2f(37.0, 17.0);
    let uv = p.xy + floor(p.z) * stride;
    let value = mix(bark_noise2(uv), bark_noise2(uv + stride), smoothstep(0.0, 1.0, fract(p.z)));
    return (value - 0.5) * keep;
}

// Compact oil glands. Radius < 0.59 and jitter <= 0.41 ensure both // FRUIT
// height and slope are zero before a centre leaves the eight neighbours. // FRUIT
// Differentiate the cubic profile directly, independent of pixel quads. // FRUIT
fn fruit_glands(p: vec3f, footprint: f32, seed: vec2f) -> vec4f { // FRUIT
    let keep = bark_pass(footprint * 60.0); // FRUIT
    if (keep <= 0.0) { return vec4f(0); } // FRUIT
    let q = p * 60.0 + vec3f(seed * 23.0, seed.y * 11.0); // FRUIT
    let cell = vec3i(floor(q)); // FRUIT
    var field = vec4f(0); // FRUIT
    for (var i = 0u; i < 8u; i++) { // FRUIT
        let corner = vec3u(i & 1u, (i >> 1u) & 1u, i >> 2u); // FRUIT
        let v = bitcast<vec3u>(cell) + corner; // FRUIT
        var h = (v.x * 73856093u) ^ (v.y * 19349663u) ^ (v.z * 83492791u); // FRUIT
        h = (h ^ (h >> 16u)) * 0x7feb352du; // FRUIT
        h = (h ^ (h >> 15u)) * 0x846ca68bu; // FRUIT
        let random = unpack4x8unorm(h ^ (h >> 16u)); // FRUIT
        let d = fract(q) - vec3f(corner) - (random.xyz - 0.5) * 0.82; // FRUIT
        let r2 = 0.19 + 0.15 * random.w; // FRUIT
        let k = max(1.0 - dot(d,d) / r2, 0.0); // FRUIT
        field += vec4f((-6.0 / r2) * d, k) * k * k; // FRUIT
    } // FRUIT
    return field * keep; // FRUIT
} // FRUIT
// Project the local slope into the reciprocal world tangent frame.
// Use relative conditioning, fading at grazing angles and smoothly
// limiting the tilt even on a highly stretched or nearly singular frame.
fn fruit_normal(gradient: vec3f, rough: f32, n: vec3f, facing: f32,
                mx: vec3f, my: vec3f, wx: vec3f, wy: vec3f) -> vec3f {
    let span = max(length(wx), length(wy));
    let width = max(length(mx), length(my));
    if (span <= 1e-12 || width <= 1e-8 || dot(gradient,gradient) == 0.0) { return n; }
    let x = wx / span;
    let y = wy / span;
    let sx = cross(y,n);
    let sy = cross(n,x);
    let det = dot(x,sx);
    let quality = abs(det) / max(length(x) * length(y), 1e-10);
    if (abs(det) < 1e-6 || quality < 1e-4) { return n; }
    let fade = smoothstep(0.0, 0.4, quality) * smoothstep(0.0, 0.55, facing);
    let slope = sx * dot(gradient,mx / width) + sy * dot(gradient,my / width);
    let relief = slope * ((0.017 + 0.085 * rough) / det);
    let tilted = n + relief * (fade * inverseSqrt(1.0 + 16.0 * dot(relief,relief)));
    return tilted * inverseSqrt(max(dot(tilted,tilted), 1e-12));
}

// RGBA is linear albedo and cuticle roughness. Long, narrow variations // FRUIT
// follow the fruit axis. Seeded shade survives even at peak ripeness. // FRUIT
fn fruit_skin(p: vec3f, footprint: f32, seed: vec2f, sunward: f32, ripe: f32, skin: vec4f, pore: f32) -> vec4f { // FRUIT
    let offset = vec3f(seed * 23.0, seed.y * 11.0); // FRUIT
    let patches = fruit_noise(p * 3.5 + offset, footprint * 3.5); // FRUIT
    let flecks = fruit_noise(p * 13.0 + offset.zxy, footprint * 13.0); // FRUIT
    let streak = fruit_noise(p * vec3f(22.0, 2.7, 22.0) + offset, footprint * 22.0); // FRUIT
    let blush = clamp(0.46 + 0.38 * sunward + 0.86 * patches + 0.42 * flecks // FRUIT
        + 0.63 * streak + 0.45 * (seed.x - 0.5), 0.0, 1.0); // FRUIT
    let dots = smoothstep(0.86, 0.99, pore); // FRUIT
    let rind = skin.w; // FRUIT
    let shift = vec3f(0.90 + 0.19 * blush, 1.41 - 0.65 * blush, 1.05 - 0.15 * blush); // FRUIT
    let unripe = vec3f(0.10, 0.24, 0.028); // FRUIT
    let gold = vec3f(0.71, 0.52, 0.075) * max(skin.x, skin.y); // FRUIT
    let stage = ripe * (1.0 - 0.10 * seed.y * (1.0 - blush)); // FRUIT
    let coloured = mix(unripe, mix(skin.rgb * shift, gold, 0.42 * pow(1.0 - blush, 2.0)), stage); // FRUIT
    let brightness = 0.92 + 0.16 * seed.x + (0.27 + 0.31 * rind) * patches // FRUIT
        + (0.25 + 0.45 * rind) * flecks + 0.24 * streak - 0.13 * pore; // FRUIT
    let scuff = fruit_noise(p * 34.0 + offset.yzx, footprint * 34.0); // FRUIT
    let wax = 0.18 * flecks + 0.24 * scuff + 0.10 * streak; // FRUIT
    let lenticel = vec3f(0.56, 0.37, 0.15) * (1.0 + flecks); // FRUIT
    let marked = mix(coloured * brightness, lenticel, dots * (0.34 + 0.26 * patches)); // FRUIT
    let basin_edge = abs(p.y) + 0.035 * flecks + 0.016 * scuff; // FRUIT
    let basin = smoothstep(0.92, 0.992, basin_edge) * bark_pass(footprint * 6.0); // FRUIT
    let russet = vec3f(0.074, 0.032, 0.011) * (1.0 + flecks + 0.5 * scuff); // FRUIT
    let matte = clamp(0.47 + 0.48 * rind + wax + 0.12 * pore + 0.28 * basin, 0.44, 1.0); // FRUIT
    return vec4f(mix(marked, russet, basin), matte); // FRUIT
} // FRUIT

// Ordered 4x4 Bayer screen-door threshold strictly inside (0, 1) for
// complementary Mid/Hero LOD crossfades and smooth tree fade-in.
fn bayer4x4(p: vec2<f32>) -> f32 {
    let x = u32(p.x) & 3u;
    let y = u32(p.y) & 3u;
    let q = x ^ y;
    let v = ((q & 1u) << 3u) | ((y & 1u) << 2u) | (q & 2u) | ((y & 2u) >> 1u);
    return (f32(v) + 0.5) * (1.0 / 16.0);
}
