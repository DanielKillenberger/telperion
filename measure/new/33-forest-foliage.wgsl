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

fn bark_noise(t: f32) -> f32 {
    let cell = floor(t);
    let f = fract(t);
    return mix(
        bark_hash(vec2f(cell, 7.0)),
        bark_hash(vec2f(cell + 1.0, 7.0)),
        f * f * (3.0 - 2.0 * f),
    );
}

fn bark_noise2(p: vec2f) -> f32 {
    let c = floor(p);
    let f = fract(p);
    let w = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(bark_hash(c), bark_hash(c + vec2f(1.0, 0.0)), w.x),
        mix(bark_hash(c + vec2f(0.0, 1.0)), bark_hash(c + vec2f(1.0, 1.0)), w.x),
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

fn bark_blend(circle: vec2f) -> f32 {
    return smoothstep(0.36, 0.64, circle.x * circle.x);
}

fn bark_relief(radius: f32, ridge: f32) -> f32 {
    let ratio = radius / max(ridge, 0.0001);
    return smoothstep(0.0, 0.0001, ridge)
        * smoothstep(1.0, 2.5, ratio)
        * (0.67 + 0.33 * smoothstep(2.5, 20.0, ratio));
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

fn bark_tile_size(ridge: f32) -> vec2f {
    let tile_x = clamp(ridge * 12.0, 0.36, 1.44);
    return vec2f(tile_x, tile_x * (4.0 / 3.0));
}

fn bark_coords(circle: vec2f, along: f32, radius: f32, ridge: f32) -> vec4f {
    let tile = bark_tile_size(ridge);
    let arc = circle * radius;
    // Low-frequency rest-space domain warp (~1.5 m wavelength) eliminates
    // circumferential wallpaper tiling on massive 1.2-1.5 m DBH trunks while
    // staying dormant on thin shoots.
    let macro_gate = smoothstep(0.08, 0.28, radius);
    let macro_u = bark_noise2(vec2f(dot(arc, vec2f(0.62, -0.48)), along * 0.58 + 11.3)) - 0.5;
    let macro_v = bark_noise2(vec2f(dot(arc, vec2f(-0.44, 0.66)) + 7.1, along * 0.52)) - 0.5;
    let macro_warp = vec2f(0.24 * macro_u, 0.22 * macro_v) * macro_gate;
    let drift = bark_noise2(vec2f(dot(arc, vec2f(5.1, 3.7)), along * 2.3)) - 0.5;
    let around = arc / tile.x + 0.114 * drift + macro_warp.x;
    let run = along / tile.y + 0.19 * drift + macro_warp.y;
    let skew = 0.32 * (0.36 / tile.x);
    return vec4f(
        around.x,
        run + skew * arc.y,
        around.y + 0.37,
        run - skew * arc.x + 0.57,
    );
}

// Smooth C-infinity anatomical bark-flow swirl around healed knots & branch-collar
// whorls: deflects axial bark ridges cleanly around dormant bud scars / branch eyes
// and compresses callus rings above/below each whorl with zero cell-boundary or
// derivative jumps. Strictly zero when `flow == 0` or on thin shoots.
fn bark_coords_collar(circle: vec2f, along: f32, radius: f32, ridge: f32, flow: f32) -> vec4f {
    var uv = bark_coords(circle, along, radius, ridge);
    let warp = clamp(flow, 0.0, 1.0) * smoothstep(0.035, 0.12, radius);
    if (warp > 0.001) {
        let arc = circle * radius;
        let phase_a = dot(arc, vec2f(3.4, -2.6)) + along * 1.9;
        let phase_b = dot(arc, vec2f(2.1, 3.1)) - along * 1.35;
        let site = smoothstep(0.28, 0.92, sin(phase_b) * sin(phase_a * 0.65 + 1.1));
        let deflect = 0.105 * warp * site * cos(phase_a);
        let compress = -0.072 * warp * site * sin(phase_b);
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
    let a = bark_hash(c);
    let b = bark_hash(c + vec2f(1.0, 0.0));
    let d = bark_hash(c + vec2f(0.0, 1.0));
    let e = bark_hash(c + vec2f(1.0, 1.0));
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

// The mesh takes the relief of furrowed bark on wood too stout to bear
// leaves. Papery bark (its furrow gated to nothing), twigs, and ridges finer
// than the closest vertices follow (`bark_mesh_spacing`) keep the ray. The
// gate says which of the two carries the relief, never how deep it is.
fn bark_mesh_share(radius: f32, ridge: f32, furrow: f32) -> f32 {
    return bark_furrowed(furrow) * smoothstep(0.025, 0.065, radius)
        * smoothstep(0.005, 0.01, ridge);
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
fn bark_mesh_lod(spacing: f32, ridge: f32, edge: f32) -> f32 {
    return log2(max(0.75 * spacing * edge / bark_tile_size(ridge).x, 1.0));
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

// The light a leaf or a stretch of wood takes from the crown around it: what
// the crown hides of the sky, what neighbouring leaves and the ground return,
// and what a leaf passes through. Every light here is in the caller's own
// unit. Reads `material_math.wgsl`; the renderer, the forest and the three.js
// materials (`three.rs`) share it.

// UE TwoSidedBxDF wrap times GGX. Incident already includes 1/pi,
// so the distribution here omits that factor. The directional
// and diffuse terms share one coefficient and the same sun visibility.
fn leaf_scatter(n: vec3f, eye: vec3f, sun: vec3f, incident: vec3f,
    behind: vec3f, transmittance: vec3f, diffuse: f32) -> vec3f {
    let back = dot(-n,sun);
    let wrap = saturate((back + 0.5) / 2.25);
    let forward = saturate(-dot(eye,sun));
    let d = 1.0 - 0.64 * forward * forward;
    let beam = wrap * 0.36 / (d*d);
    return transmittance * (incident * mix(beam,saturate(back),diffuse) + behind * diffuse);
}

// What the crown leaves of the light at a leaf that sees `sky` of it.
struct LeafShade {
    sky: f32,
    interior: f32,
    exposed: f32,
    ambient: f32,
}

// `overhead` is the share of the sky the crown standing over the leaf lets
// through, `darkening` the family's sky occlusion and interior darkening, and
// `depth_shade` how strongly the crown's own depth dims what is left.
fn leaf_shade(sky: f32, overhead: f32, darkening: vec2f, depth_shade: f32) -> LeafShade {
    let depth = 1.0 - sky;
    let interior = 1.0 - darkening.y*depth;
    let exposed = (1.0 - darkening.x*depth)*interior*overhead;
    let strength = clamp(depth_shade * 2.4, 0.0, 1.0);
    let ambient = mix(1.0, mix(0.48, 1.0, smoothstep(0.04, 0.86, sky)), strength);
    return LeafShade(sky, interior, exposed, ambient);
}

// Same filtered cuticle, sky and ground exchange for either draw path.
struct LeafLight {
    above: vec3f,
    below: vec3f,
    exposed: f32,
}

const LEAF_TISSUE = vec3f(0.86, 1.0, 0.46);

// Light that wraps through a neighbour takes on the colour of its tissue.
fn leaf_bounce(front: vec3f, wrap: f32, tissue: vec3f) -> vec3f {
    return min(vec3f(0.88), 0.45*front + tissue*wrap);
}

fn leaf_light(sky: vec3f, ground: vec3f, scatter: vec3f, interior: f32,
    exposed: f32, sun_on_ground: vec3f) -> LeafLight {
    // The ground returns both skylight and incident sunlight. The same
    // overhead visibility attenuates the sunlit share under a dense crown.
    return leaf_light_over((sky + sun_on_ground * exposed) * ground, sky, scatter, interior, exposed);
}

// The same over a ground whose returned light, `floor_light`, is known.
fn leaf_light_over(floor_light: vec3f, sky: vec3f, scatter: vec3f, interior: f32, exposed: f32) -> LeafLight {
    // Oblique skylight and light returned by neighbouring leaves reach
    // both hemispheres even when the chord overhead closes. The far face
    // transmits this diffuse field through the same optical depth as sun.
    let indirect = sky * (1.0-exposed) * (0.07 + scatter);
    let below = floor_light * (0.5*interior + 0.5*exposed);
    return LeafLight(sky*exposed + indirect, below + indirect, exposed);
}

// The sky a face at height `y` of its normal sees past the crown, the light
// that wraps onto it from the horizon, and the floor's light in the shade.
fn leaf_open_light(shade: LeafShade, light: LeafLight, ibl: vec3f, horizon: vec3f,
    y: f32, wrap: f32, thickness: f32) -> vec3f {
    let shade_floor = light.below * (1.0 - shade.exposed) * (0.5 - 0.5 * y) * (0.76 + 0.24 * shade.sky);
    let wrap_fill = horizon * (wrap * (0.28 + 1.10 * thickness) * (1.0 - 0.5 * y) * shade.exposed);
    return (ibl * shade.exposed + wrap_fill) * shade.ambient + shade_floor;
}

// What the leaves around a leaf return to it, coloured by their own tissue.
fn leaf_neighbours(shade: LeafShade, sky: vec3f, scatter: vec3f, transmission: vec3f) -> vec3f {
    let deep_core = (1.0 - shade.sky) * (1.0 - shade.sky);
    return sky * (
        canopy_interior_bounce(shade.sky, shade.exposed, scatter, transmission)
        + (1.0 - shade.exposed) * deep_core * (0.066 + 0.68 * scatter)
    );
}

// The ground and neighbouring leaves return light from outside the local
// occlusion footprint. Integrate the projected sun over a horizontal floor
// and over randomly oriented sunlit leaves (mean cosine 1/2). The rough
// dielectric reflects the incident field without the second pigment tint.
// `open` is what the leaf's own cluster leaves of the sky beside it.
fn leaf_fill(sky: vec3f, open: f32, sun_ground: vec3f, ground: vec3f, scatter: vec3f,
    exposed: f32, colour: vec3f, f0: f32) -> vec3f {
    return leaf_fill_over(ground * (sky * exposed + sun_ground), sky, open, sun_ground, scatter, exposed, colour, f0);
}

// The same over a ground whose returned light, `floor_light`, is known.
fn leaf_fill_over(floor_light: vec3f, sky: vec3f, open: f32, sun_ground: vec3f, scatter: vec3f,
    exposed: f32, colour: vec3f, f0: f32) -> vec3f {
    let ambient = sky * exposed;
    let canopy = scatter * (ambient + 0.5 * sun_ground);
    // Cosine-weighted average of Schlick over the hemisphere.
    let fresnel = f0 + (1.0 - f0) * smoothstep(0.0, 0.04, f0) / 21.0;
    return mix(colour * (floor_light + canopy), floor_light + 0.5 * (sky * open + ambient), fresnel);
}

// The share of its reflected surroundings a leaf keeps in the crown.
fn leaf_reflected_share(shade: LeafShade) -> f32 {
    return mix(0.28 * shade.interior, 1.0, shade.exposed);
}

// How much the crown hides of the sky from wood that sees `sky` of it.
fn wood_occlusion(sky: f32, strength: f32) -> f32 {
    return 1.0 - volumetric_sky_occlusion(sky, strength, 1.72, 0.10);
}

// The share of the sky the crown leaves a leaf, by the family's `strength`.
fn crown_sky_occlusion(sky: f32, strength: f32) -> f32 {
    return volumetric_sky_occlusion(sky, strength, 1.65, 0.12);
}

// Wood under a crown: the sky the crown leaves it, and the sunlight the
// ground (`floor_sun`) and the leaves (`leaf_sun`) return to its unlit side.
// `y` is the normal's height and `direct` the share of the sun it takes.
fn wood_sky_light(y: f32, occlusion: f32, ibl: vec3f, floor_sun: vec3f, leaf_sun: vec3f, direct: f32) -> vec3f {
    let up = 0.5 + 0.5 * y;
    let sky_vis = 1.0 - occlusion * mix(0.45, 1.0, up);
    let bounce = mix(floor_sun, leaf_sun, 0.35 + 0.48 * up);
    let canopy_pocket = 1.0 - 0.50 * occlusion;
    let scatter = bounce * vec3f(0.24, 0.17, 0.12) * (1.0 - direct) * canopy_pocket;
    return ibl * (0.72 * sky_vis) + scatter;
}

// The share of a petal's eye at `at`, its coordinate over [0, 1] from the
// base: the band as far as `reach`, its edge filtered over the pixel's
// `footprint` and, on a petal (1, else 0), feathered over the eye's own
// length. Where the footprint spans the whole petal it is the band's share of
// the coordinate (fn-217 DESIGN.md 8.2). A coordinate that stands still, as a
// stamen's does, is wholly in or out.
fn eye_share(at: f32, reach: f32, petal: f32, footprint: f32) -> f32 {
    let half = 0.5 * max(max(footprint, petal * min(0.21, reach)), 1e-6);
    let start = max(at - half, 0.0);
    let end = min(at + half, 1.0);
    return max(min(end, reach) - start, 0.0) / max(end - start, 1e-12);
}

// What every lit shader is drawn under: the one uniform block, the sun's map
// and the terms all of them share. WGSL has no include, so this prelude is
// concatenated in front of each shader's own stages when the module is built.
//
// Nothing here names a tree. Every appearance value arrives as a number in the
// block below - the material row for the subject, the scene row for the sky,
// the sun and the ground - so a shader has nothing to branch on but the frame.

struct Emitter {
    sphere: vec4f, // centre, radius
    colour: vec4f, // cycle-scaled linear radiance, irradiance gain
    haze: vec4f, // airlight, leaf lustre, throat concentration, reserved
};

struct Uniforms {
    view_projection: mat4x4<f32>,
    /// The clay room's own hemisphere, and its one flat value. `clay.w` is 1
    /// when the frame being drawn is that room rather than the outdoors.
    sky: vec4<f32>,
    ground: vec4<f32>,
    clay: vec4<f32>,
    light_view_projection: mat4x4<f32>,
    shadow_filter: vec4<f32>, // radius in texels, inverse map edge; w the leaves' overlap
    shadow_offset: vec4<f32>, // normal displacement in metres
    sun: vec4<f32>,
    /// The direction towards the sun, unit.
    sun_direction: vec4<f32>,
    /// Where the eye stands, and the picture's own axes: a ray through the
    /// frame is the forward axis plus the two edges scaled by the pixel's
    /// place in it, which is how the sky knows which way a pixel looks.
    eye: vec4<f32>,
    ray_right: vec4<f32>,
    ray_up: vec4<f32>,
    ray_forward: vec4<f32>,
    /// The scene row: the sky it stands under and the ground it stands on.
    sky_zenith: vec4<f32>,
    sky_horizon: vec4<f32>,
    ground_colour: vec4<f32>,
    /// The material row: bark colour with its roughness in `w`, the leaf's two
    /// faces with the interior darkening amount in the front's `w`, and the
    /// hue and brightness offsets one leaf may take (low, high, low, high).
    bark: vec4<f32>,
    bark_detail: vec4<f32>,
    leaf_detail: vec4<f32>, // vein scale, contrast, roundness, thickness
    transmission: vec4<f32>, // tint, strength
    leaf_front: vec4<f32>,
    leaf_back: vec4<f32>,
    leaf_variation: vec4<f32>,
    /// The ellipsoid the crown's placements fill. `crown_centre.w` is 1 when a
    /// leaf is darkened by how deep in it stands, and 0 where there is no
    /// crown to be deep in - one leaf on its own is not an interior.
    /// `crown_radii.w` is the share of the crown that is drawn, which is the
    /// share of the sky it keeps from the floor under it: none in bare wood.
    crown_centre: vec4<f32>,
    crown_radii: vec4<f32>,
    /// The box the core quantised every leaf position against, which
    /// `leaf.wgsl` decodes the crown's three-word placements with.
    leaf_box_min: vec4<f32>,
    leaf_box_extent: vec4<f32>,
    fissure: vec4<f32>, // fissure RGB offsets, strength
    crest: vec4<f32>, // crest RGB offsets, strength
    bark_colour_detail: vec4<f32>, // mottle scale, mottle strength, cavity strength, sky occlusion strength
    leaf_colour_detail: vec4<f32>, // mottle scale, mottle strength, cuticle gloss, the margin band's area share
    margin: vec4<f32>, // RGB offsets, width
    /// The plate network: how wide one plate is across the run in metres
    /// before girth stretches it, how far it runs along, how far its face
    /// domes and how far its rim lifts off the furrow beside it.
    plate: vec4<f32>,
    /// What a plate keeps of its own, how far a furrow floor is darkened by
    /// its own crest against the sun, and how far the relief is given depth.
    bark_structure: vec4<f32>, // identity, directional occlusion, depth, reserved
    weathering: vec4<f32>, // RGB offsets, strength
    orientation: vec4<f32>, // RGB offsets, strength
    /// Young wood's own colour, and in `w` the radius below which wood takes
    /// it; zero is a row with no young wood.
    shoot: vec4<f32>,
    /// The leaf lit as a mass: the bend of its lighting normal toward the
    /// crown's outward direction, the sun's wrap past the terminator, the
    /// diffuse share of its transmission, and its sheen. All zero is a card.
    canopy: vec4<f32>,
    /// Sky loss through one crown radius, local shade, organ draw, reserved.
    crown_shade: vec4<f32>,
    /// Smooth bark: a lichen patch's colour and how far it covers the bark,
    /// the size of the cells its patches scatter over and the share holding
    /// one, lenticel dash rows per metre, the longest dash, its strength and
    /// its tint, and the inner bark a peeled strip shows with how far strips
    /// curl away.
    lichen: vec4<f32>, // RGB, strength
    lichen_detail: vec4<f32>, // cell size, coverage, form and chroma variation
    lenticel: vec4<f32>, // rows per metre, length, strength, tint
    peel: vec4<f32>, // RGB, curl
    /// What the bark and the cuticle mirror of the sun at normal incidence,
    /// the foot of each material's one highlight.
    reflectance: vec4<f32>, // bark, leaf, margin, the group's roughness
    /// The grain below the relief: the bark's cell size in metres and its
    /// strength, the leaf's cells per leaf length and its strength.
    grain: vec4<f32>,
    plate_profile: vec4<f32>, // edge shape, reserved, reserved, reserved
    phenology: vec4f, // autumn clock, spring flush, anthocyanin, persistent share
    leaf_dead: vec4<f32>, // dry RGB, dead-frond blend
    /// Old bark: its colour and the furrow strength it takes, the radius it
    /// starts at with the span it turns over, and the height above the foot
    /// where it starts giving way to upper bark with the span it fades over.
    mature: vec4<f32>, // RGB, furrow strength
    mature_radius: vec4<f32>, // radius start, radius span, upper bark height, upper bark span
    /// The supernatural group's mirror on a leaf's underside: its tint and
    /// its reflectance at normal incidence. The margin's reflectance and
    /// both mirrors' roughness are `reflectance.zw`. Zero on every natural
    /// leaf and on every flower.
    leaf_reflection: vec4<f32>, // back tint RGB, back reflectance
    /// A floret's eye: the colour its petals turn toward at their base, and
    /// the share of their length it reaches. Zero on every leaf.
    bloom_eye: vec4<f32>, // eye RGB, share of the petal
    /// A floret's stalks (fn-253): the rachis's length, its droop, the
    /// pedicel's half width the stalks narrow to, and the pedicel's length.
    /// Zero on every leaf; the organ's rachis instances are none there.
    stalk: vec4<f32>,
    /// The scene row's air: the glow round the sun as a multiple of it, the
    /// distance in metres the far floor hazes over (zero hazes none), and
    /// the ground disc's reach; and the ground's dry colour with how far the
    /// ground turns toward it (zero is the flat ground colour).
    atmosphere: vec4<f32>, // glow, haze distance, ground reach, reserved
    volumetric: vec4f, // density, height scale (m), HG anisotropy, leaf back pubescence
    ground_dry: vec4<f32>, // RGB, variation
    /// Consumer wind control (`fn-388`): `(dir_x, dir_z, strength, time_s)`.
    wind: vec4<f32>,
    /// Core `MotionRig` trunk terms: `(height, trunk_compliance, trunk_freq, gust)`.
    motion_trunk: vec4<f32>,
    /// Core `MotionRig` branch/leaf terms: `(branch_compliance, branch_freq, flutter_amp, flex_radius)`.
    motion_branch: vec4<f32>,
    /// Core `MotionRig` spatial gust term: `(gust_wavelength, reserved, reserved, reserved)`.
    motion_gust: vec4<f32>,
    sources: array<Emitter,2>,
    emission: vec4f,
    dew: vec4f, // seconds, fall speed, radius, effective count
    atlas_layers: vec4<u32>, // bark, leaf, reserved, reserved
    /// A contact holds the limbs off rest with no wind to open their sway.
    contact: vec4<f32>, // posed, impulse slot count, forest limb base and count
    /// The contact impulses ringing in the twigs (`wind.wgsl`), a slot a
    /// column each: where its axis starts and its radius, the axis and one
    /// over its squared length, and its deflection.
    twig: array<mat3x4<f32>, 8>,
    shedding: array<vec4f, 4>,
    wind_frame: vec4f, // world xz and (sin, cos) of yaw. No rotation basis on the static mirror page.
    leaf_pose: vec4<f32>,
    inner_bark: vec4<f32>, // inner periderm RGB, exposure
    moss: vec4<f32>, // how much the bark carries, reserved, reserved, reserved
};

@group(0) @binding(0) var<uniform> u: Uniforms;

/// The frame's twig contact impulses, as `eval_limb` reads them in a lit
/// pass; the sun's passes read their own light block's.
fn twig_slot_count() -> u32 {
    return u32(u.contact.y);
}
fn twig_slot(k: u32) -> mat3x4<f32> {
    return u.twig[k];
}
/// The sky as light: the scene's sky and the ground under it, baked into a
/// cube whose levels run from a mirror's view to diffuse light (`ibl.rs`).
@group(0) @binding(1) var sky_map: texture_cube<f32>;
@group(0) @binding(2) var sky_sampler: sampler;
/// Half-resolution GTAO (`.r`), screen-space sun contact shadow (`.g`),
/// half-res linear depth (`.b`), and active flag (`.a > 0.5`).
@group(0) @binding(3) var ssao_tex: texture_2d<f32>;

/// The cube's sharpest face in texels, and its last level, the diffuse one.
const SKY_FACE = 64u;
const SKY_ROUGHEST = 3.0;

@group(2) @binding(0) var shadow_map: texture_depth_2d;
@group(2) @binding(1) var shadow_sampler: sampler_comparison;

/// Whether this frame is the clay room rather than the outdoors. The room is
/// the neutral inspection the look must never be allowed to replace: no sun,
/// no material, no depth term and no tone map.
fn is_clay() -> bool {
    return u.clay.w > 0.5;
}

/// Deterministic interleaved gradient noise in `[0, 1)` for rotated PCSS kernels.
fn shadow_ign(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715))));
}

/// Depth-aware 4-tap bilateral upsample of half-res GTAO (`.x`, indirect only)
/// and screen-space sun contact shadow (`.y`, direct only). Returns `(1, 1)`
/// immediately when dormant (Clay, `View::Leaf`, mirror pass) or on depth
/// discontinuity (un-prepassed foreground foliage over distant ground).
fn screen_occlusion(clip_xy: vec2<f32>, world_pos: vec3<f32>) -> vec2<f32> {
    let probe = textureLoad(ssao_tex, vec2<i32>(0, 0), 0);
    if (probe.a < 0.5) {
        return vec2<f32>(1.0);
    }
    let dims = vec2<i32>(textureDimensions(ssao_tex, 0));
    let fcoord = clip_xy * 0.5 - vec2<f32>(0.5);
    let base = vec2<i32>(floor(fcoord));
    let frac = fract(fcoord);
    let z_frag = max(dot(world_pos - u.eye.xyz, u.ray_forward.xyz), 0.02);
    let inv_z = 1.0 / z_frag;

    let c00 = clamp(base, vec2<i32>(0), dims - vec2<i32>(1));
    let c10 = clamp(base + vec2<i32>(1, 0), vec2<i32>(0), dims - vec2<i32>(1));
    let c01 = clamp(base + vec2<i32>(0, 1), vec2<i32>(0), dims - vec2<i32>(1));
    let c11 = clamp(base + vec2<i32>(1, 1), vec2<i32>(0), dims - vec2<i32>(1));

    let t00 = textureLoad(ssao_tex, c00, 0);
    let t10 = textureLoad(ssao_tex, c10, 0);
    let t01 = textureLoad(ssao_tex, c01, 0);
    let t11 = textureLoad(ssao_tex, c11, 0);

    let s00 = (1.0 - frac.x) * (1.0 - frac.y);
    let s10 = frac.x * (1.0 - frac.y);
    let s01 = (1.0 - frac.x) * frac.y;
    let s11 = frac.x * frac.y;

    let d00 = select(0.0, 1.0 / (0.002 + abs(t00.b - z_frag) * inv_z * 24.0), t00.b > 0.0);
    let d10 = select(0.0, 1.0 / (0.002 + abs(t10.b - z_frag) * inv_z * 24.0), t10.b > 0.0);
    let d01 = select(0.0, 1.0 / (0.002 + abs(t01.b - z_frag) * inv_z * 24.0), t01.b > 0.0);
    let d11 = select(0.0, 1.0 / (0.002 + abs(t11.b - z_frag) * inv_z * 24.0), t11.b > 0.0);

    let w00 = s00 * d00;
    let w10 = s10 * d10;
    let w01 = s01 * d01;
    let w11 = s11 * d11;
    let w_sum = w00 + w10 + w01 + w11;
    if (w_sum < 0.08) {
        return vec2<f32>(1.0);
    }
    let upsampled = (t00.rg * w00 + t10.rg * w10 + t01.rg * w01 + t11.rg * w11) / w_sum;
    let confidence = smoothstep(0.08, 0.40, w_sum);
    return mix(vec2<f32>(1.0), upsampled, confidence);
}

/// `screen_occlusion` as a leaf takes it: less, the smaller the leaf is on the
/// screen (`leaf_filter`). Its search takes the leaves a few texels away for
/// walls, and the few broad ones of a far step for more of them than the
/// many small ones they stand for.
fn leaf_occlusion(clip_xy: vec2<f32>, world_pos: vec3<f32>, subpixel: f32) -> vec2<f32> {
    return mix(screen_occlusion(clip_xy, world_pos), vec2<f32>(1.0), subpixel);
}

/// Precomputed unit Vogel-disk tap tables for 6-, 8-, and 12-tap PCSS kernels,
/// avoiding per-tap sqrt/cos/sin evaluations in fragment shaders.
const VOGEL_6 = array<vec2<f32>, 6>(
    vec2<f32>(0.2886751, 0.0000000), vec2<f32>(-0.3686844, 0.3377451),
    vec2<f32>(0.0564331, -0.6430256), vec2<f32>(0.4647029, 0.6061226),
    vec2<f32>(-0.8527869, -0.1508460), vec2<f32>(0.8078342, -0.5138780),
);
const VOGEL_8 = array<vec2<f32>, 8>(
    vec2<f32>(0.2500000, 0.0000000), vec2<f32>(-0.3192901, 0.2924959),
    vec2<f32>(0.0488725, -0.5568765), vec2<f32>(0.4024445, 0.5249176),
    vec2<f32>(-0.7385351, -0.1306365), vec2<f32>(0.6996049, -0.4450314),
    vec2<f32>(-0.2340042, 0.8704838), vec2<f32>(-0.4462713, -0.8592682),
);
const VOGEL_12 = array<vec2<f32>, 12>(
    vec2<f32>(0.2041241, 0.0000000), vec2<f32>(-0.2606993, 0.2388219),
    vec2<f32>(0.0399042, -0.4546878), vec2<f32>(0.3285945, 0.4285934),
    vec2<f32>(-0.6030114, -0.1066642), vec2<f32>(0.5712250, -0.3633666),
    vec2<f32>(-0.1910636, 0.7107470), vec2<f32>(-0.3643790, -0.7015896),
    vec2<f32>(0.7905567, 0.2887100), vec2<f32>(-0.8224425, 0.3394923),
    vec2<f32>(0.3964716, -0.8472368), vec2<f32>(0.2929824, 0.9340742),
);
const VOGEL_STEP_ROT = vec2<f32>(0.4266598, 0.9044122); // (cos(1.13), sin(1.13))

fn vogel_rot(v: vec2<f32>, cs: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(v.x * cs.x - v.y * cs.y, v.x * cs.y + v.y * cs.x);
}

/// Contact-hardening PCSS evaluation on `shadow_map` (`texture_depth_2d`):
/// 8-tap blocker search via `textureLoad` (early-outs when fully sunlit)
/// followed by 12-tap rotated Vogel-disk hardware comparison PCF whose radius
/// scales continuously with physical blocker distance along the sun ray.
fn pcss_main_shadow(
    uv: vec2<f32>,
    z: f32,
    light_mat: mat4x4<f32>,
    texel_inv: f32,
    filter_texels: f32,
    sun_tan: f32,
    angle: f32,
) -> f32 {
    let dims = vec2<i32>(textureDimensions(shadow_map, 0));
    let dims_f = vec2<f32>(dims);
    let rot0 = vec2<f32>(cos(angle), sin(angle));
    let filter_scale = max(filter_texels * 0.5, 0.25);
    let search_uv = clamp(5.5 * filter_scale, 2.0, 9.0) * texel_inv;
    let search_rot = rot0 * search_uv;
    var blocker_sum = 0.0;
    var blocker_count = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let tap_uv = uv + vogel_rot(VOGEL_8[i], search_rot);
        if (all(tap_uv >= vec2<f32>(0.0)) && all(tap_uv <= vec2<f32>(1.0))) {
            let px = clamp(vec2<i32>(tap_uv * dims_f), vec2<i32>(0), dims - vec2<i32>(1));
            let d = textureLoad(shadow_map, px, 0);
            if (d < z - 0.00015) {
                blocker_sum += d;
                blocker_count += 1.0;
            }
        }
    }
    if (blocker_count < 0.5) {
        return 1.0;
    }
    let avg_blocker = blocker_sum / blocker_count;
    let dz_per_m = length(vec3<f32>(light_mat[0].z, light_mat[1].z, light_mat[2].z));
    let du_per_m = 0.5 * length(vec3<f32>(light_mat[0].x, light_mat[1].x, light_mat[2].x));
    let blocker_m = max(z - avg_blocker, 0.0) / max(dz_per_m, 1e-6);
    let penumbra_uv = clamp(
        blocker_m * sun_tan * du_per_m,
        0.55 * texel_inv,
        clamp(6.5 * filter_scale, 2.0, 11.0) * texel_inv,
    );
    let pcf_rot = vogel_rot(rot0, VOGEL_STEP_ROT) * penumbra_uv;
    var sum = 0.0;
    for (var i = 0u; i < 12u; i++) {
        let tap = uv + vogel_rot(VOGEL_12[i], pcf_rot);
        if (any(tap < vec2<f32>(0.0)) || any(tap > vec2<f32>(1.0))) {
            sum += 1.0;
        } else {
            sum += textureSampleCompareLevel(shadow_map, shadow_sampler, tap, z);
        }
    }
    return sum / 12.0;
}

/// The normal-offset receiver against the shadow map: uses contact-hardening
/// PCSS when `u.shadow_filter.z > 0` and `u.shadow_filter.x > 0`, falling back
/// to the exact box average when `u.shadow_filter.z == 0` (unit kernel probe)
/// or single tap when `u.shadow_filter.x <= 0`.
fn sunlight_at(world: vec3<f32>, normal: vec3<f32>, screen_xy: vec2<f32>) -> f32 {
    let receiver = world + normal * u.shadow_offset.x;
    let position = u.light_view_projection * vec4<f32>(receiver, 1.0);
    let ndc = position.xyz / position.w;
    let uv = vec2<f32>(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y);
    if (ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let radius = i32(u.shadow_filter.x);
    if (radius <= 0) {
        if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
            return 1.0;
        }
        return textureSampleCompareLevel(shadow_map, shadow_sampler, uv, ndc.z);
    }
    if (u.shadow_filter.z > 0.0) {
        return pcss_main_shadow(
            uv,
            ndc.z,
            u.light_view_projection,
            u.shadow_filter.y,
            f32(radius),
            u.shadow_filter.z,
            0.37,
        );
    }
    var sum = 0.0;
    for (var y = -radius; y <= radius; y += 1) {
        for (var x = -radius; x <= radius; x += 1) {
            let tap = uv + vec2<f32>(f32(x), f32(y)) * u.shadow_filter.y;
            if (any(tap < vec2<f32>(0.0)) || any(tap > vec2<f32>(1.0))) {
                sum += 1.0;
            } else {
                sum += textureSampleCompareLevel(shadow_map, shadow_sampler, tap, ndc.z);
            }
        }
    }
    let width = f32(2 * radius + 1);
    return sum / (width * width);
}

fn sunlight(world: vec3<f32>, normal: vec3<f32>) -> f32 {
    let screen_xy = floor((u.view_projection * vec4<f32>(world, 1.0)).xy * 1024.0);
    return sunlight_at(world, normal, screen_xy);
}

/// The clay room's light: one neutral hemisphere and nothing else, so form
/// reads off the surface normal with no key for weak geometry to hide behind.
fn clay_light(n: vec3<f32>) -> vec3<f32> {
    return mix(u.ground.rgb, u.sky.rgb, 0.5 + 0.5 * n.y);
}

// A soft sphere's projected area falls as inverse distance squared.
// Inside the source the incident hemisphere becomes isotropic.
fn bloom_light(world: vec3f, n: vec3f) -> vec3f {
    var sum = vec3f(0.0);
    for (var i=0u; i<2u; i++) {
        let s = u.sources[i];
        if (s.colour.w > 0.0) {
            let to = s.sphere.xyz - world;
            let r2 = s.sphere.w * s.sphere.w;
            let area = r2 / (r2 + dot(to,to));
            let facing = saturate(dot(n,to) * inverseSqrt(r2 + dot(to,to)));
            sum += s.colour.rgb * (s.colour.w * area * mix(facing,1.0,area));
        }
    }
    return sum;
}

// Integrate (1 + distance²)^(-5/2) in crown radii along the visible
// ray. With q = 1 + perpendicular² the normalized primitive is
// w*(1.5 - 0.5*w²)/q², w = x/sqrt(q+x²).
fn airlight(ray: vec3f, far: f32) -> vec3f {
    var sum = vec3f(0.0);
    for (var i=0u; i<2u; i++) {
        let s = u.sources[i];
        if (s.haze.x > 0.0) {
            let to = (s.sphere.xyz - u.eye.xyz) / s.sphere.w;
            let mid = dot(ray,to);
            let across = to - ray * mid;
            let q = 1.0 + dot(across,across);
            let end = far / s.sphere.w - mid;
            let x = vec2f(end,mid);
            let w = x * inverseSqrt(q + x*x);
            let integral = dot(w,vec2f(1.5) - 0.5*w*w);
            sum += s.colour.rgb * (s.haze.x * 0.5 * integral / (q*q));
        }
    }
    return sum;
}

fn veil(world: vec3f) -> vec3f {
    let delta = world - u.eye.xyz;
    let d = max(length(delta),1e-6);
    return airlight(delta/d,d);
}

/// The diffuse light a surface of this normal takes from the scene round
/// it: the sky's radiance weighted by the cosine about the normal, brighter
/// toward the sun's side, and the sunlit ground's bounce from below.
fn ibl_diffuse(n: vec3<f32>) -> vec3<f32> {
    return textureSampleLevel(sky_map, sky_sampler, n, SKY_ROUGHEST).rgb;
}

/// What a surface of this roughness mirrors along `r`: the scene itself at
/// nought, gathered through a wider cone as it roughens, and the diffuse
/// light at one. The sun's disc is not in it; its highlight is the key's.
fn ibl_specular(r: vec3<f32>, roughness: f32) -> vec3<f32> {
    let level = clamp(roughness, 0.0, 1.0) * SKY_ROUGHEST;
    return textureSampleLevel(sky_map, sky_sampler, r, level).rgb;
}

/// What a surface of this normal takes from everything that is not the sun:
/// the sky over it, and what the ground throws back under it.
fn ambient(n: vec3<f32>) -> vec3<f32> {
    return ibl_diffuse(n);
}

/// How deep a point stands inside the crown: one at the centre of the
/// ellipsoid the placements fill, nought at its shell and outside it. The
/// leaf's placement supplies one depth at every level; wood uses its fragment.
fn depth_in_crown(position: vec3<f32>) -> f32 {
    if (u.crown_centre.w < 0.5) {
        return 0.0;
    }
    let offset = (position - u.crown_centre.xyz) / max(u.crown_radii.xyz, vec3<f32>(1e-6));
    return 1.0 - clamp(length(offset), 0.0, 1.0);
}

// Only the sky hemisphere is hidden by the crown.
fn occluded_ambient(n: vec3<f32>, depth: f32) -> vec3<f32> {
    let sky = 0.5 * (u.sky_zenith.rgb + u.sky_horizon.rgb);
    return ambient(n) - sky * (0.5 + 0.5 * n.y) * u.bark_colour_detail.w * depth;
}

/// The sun on a surface of this normal, shadowed by the map it threw.
fn key(n: vec3<f32>, world: vec3<f32>) -> vec3<f32> {
    return u.sun.rgb * max(dot(n, u.sun_direction.xyz), 0.0) * sunlight(world, n);
}

/// A lit stage's radiance on its way to the frame. The frame is a float
/// picture and the one post pass rolls it into the display's range
/// (`hdr_post.wgsl`), so nothing is toned here: radiance passes through
/// as it is.
fn tone(colour: vec3<f32>) -> vec3<f32> {
    return colour;
}

// Canonical `vary`, `hue_shift`, `bark_hash`, `bark_noise`, `bark_noise2`,
// `bark_pass`, `bark_noise_filtered`, and `bark_noise2_filtered` are prepended
// from `telperion-materials` (`material_math.wgsl`).

// The lattice basis one value of the noise above is weighted by: a
// smoothstep rising over the cell before its point and falling over the
// cell after, and its antiderivative from far below.
fn bark_basis(v: f32) -> f32 {
    if (v <= -1.0 || v >= 1.0) { return 0.0; }
    let f = select(v, 1.0 + v, v < 0.0);
    let s = f * f * (3.0 - 2.0 * f);
    return select(1.0 - s, s, v < 0.0);
}

fn bark_basis_integral(v: f32) -> f32 {
    if (v <= -1.0) { return 0.0; }
    if (v >= 1.0) { return 1.0; }
    if (v < 0.0) {
        let f = 1.0 + v;
        return f * f * f * (1.0 - 0.5 * f);
    }
    return 0.5 + v - v * v * v * (1.0 - 0.5 * v);
}

// The most lattice points the box below spans on one axis: a box of three
// cells, past which the window stops growing and the value is the
// three-cell average about the point, within a third of the noise's
// deviation of the mean it converges to.
const BARK_BOX_REACH = 4;

// The noise above averaged over a box of `width` cells on each axis, with
// its gradient: the box integral of every lattice value's basis, exact, so a
// half-size draw reads the box mean of the four full-size samples it stands
// for and a term linear in this noise agrees across resolution by
// construction, and leaves only by that averaging. The window grows with
// the box, so the cost a pixel pays rises as the pixels fall; a box under a
// thousandth of a cell is the point sample, which is what it averages to.
fn bark_noise2_box(p: vec2<f32>, width: vec2<f32>) -> vec3<f32> {
    let w = clamp(width, vec2(0.0), vec2(f32(BARK_BOX_REACH - 1)));
    if (max(w.x, w.y) < 0.001) {
        let c = floor(p);
        let f = fract(p);
        let a = bark_hash(c);
        let b = bark_hash(c + vec2(1.0, 0.0));
        let d = bark_hash(c + vec2(0.0, 1.0));
        let e = bark_hash(c + vec2(1.0));
        let wx = f.x * f.x * (3.0 - 2.0 * f.x);
        let wy = f.y * f.y * (3.0 - 2.0 * f.y);
        let dwx = 6.0 * f.x * (1.0 - f.x);
        let dwy = 6.0 * f.y * (1.0 - f.y);
        let value = mix(mix(a, b, wx), mix(d, e, wx), wy);
        return vec3(value, mix(b - a, e - d, wy) * dwx, (mix(d, e, wx) - mix(a, b, wx)) * dwy);
    }
    let low = p - 0.5 * w;
    let high = p + 0.5 * w;
    let first = floor(low);
    let count = min(vec2<i32>(ceil(high) - first) + vec2(1), vec2(BARK_BOX_REACH));
    var weight_x: array<f32, BARK_BOX_REACH>;
    var weight_y: array<f32, BARK_BOX_REACH>;
    var slope_x: array<f32, BARK_BOX_REACH>;
    var slope_y: array<f32, BARK_BOX_REACH>;
    for (var i = 0; i < BARK_BOX_REACH; i++) {
        let site = first + f32(i);
        weight_x[i] = bark_basis_integral(high.x - site.x) - bark_basis_integral(low.x - site.x);
        weight_y[i] = bark_basis_integral(high.y - site.y) - bark_basis_integral(low.y - site.y);
        slope_x[i] = bark_basis(high.x - site.x) - bark_basis(low.x - site.x);
        slope_y[i] = bark_basis(high.y - site.y) - bark_basis(low.y - site.y);
    }
    var total = vec3(0.0);
    for (var y = 0; y < count.y; y++) {
        var row = vec2(0.0);
        for (var x = 0; x < count.x; x++) {
            let value = bark_hash(first + vec2(f32(x), f32(y)));
            row += vec2(weight_x[x], slope_x[x]) * value;
        }
        total += vec3(weight_y[y] * row.x, weight_y[y] * row.y, slope_y[y] * row.x);
    }
    let area = max(w.x, 0.001) * max(w.y, 0.001);
    return vec3(total.x / area, total.y / area, total.z / area);
}

/// The air a ray crosses on its way out of the atmosphere, in the air
/// straight up: one at the zenith and about forty along the horizon
/// (Rozenberg's fit to the curved atmosphere).
fn air_mass(height: f32) -> f32 {
    let y = clamp(height, 0.0, 1.0);
    return 1.0 / (y + 0.025 * exp(-11.0 * y));
}

/// How far a sky colour has turned from the zenith's to the horizon's along
/// a ray this high: the air's scattered light saturating as the ray crosses
/// more of it, so most of the change is in the last few degrees.
const RAYLEIGH_DEPTH = 0.1;
/// The share of the sky's light scattered once, which keeps the Rayleigh
/// phase's shape; the rest has been scattered round until it has none.
const RAYLEIGH_SINGLE = 0.5;
/// The haze's forward lean (Henyey and Greenstein's g) and how much of the
/// sun a glow of one throws at its peak.
const MIE_LEAN = 0.76;
const MIE_SHARE = 0.045;

/// The sky's radiance along a direction, shaped by the air and coloured by
/// the row: Rayleigh scatter turning the row's zenith into its horizon with
/// the air crossed, darkest a quarter turn from the sun as its phase has
/// it, and the haze's glow round the sun over that. Below the horizon the
/// sky is the horizon, which is what the far floor fades into, so the
/// skyline draws no seam. The row's zenith is the sky straight up.
fn sky_radiance(direction: vec3<f32>) -> vec3<f32> {
    let depth = 1.0 - exp(-RAYLEIGH_DEPTH * (air_mass(direction.y) - 1.0));
    let gradient = mix(u.sky_zenith.rgb, u.sky_horizon.rgb, depth);
    let cosine = dot(direction, u.sun_direction.xyz);
    let overhead = u.sun_direction.y;
    let phase = (1.0 + cosine * cosine) / (1.0 + overhead * overhead);
    return gradient * mix(1.0, phase, RAYLEIGH_SINGLE) + sun_glow_radiance(direction);
}

/// The glow round the sun: sunlight the haze throws forward (Mie scatter,
/// as Henyey and Greenstein have it), a tight aureole on a broad skirt, as a
/// multiple of the sun the row states. A glow of nought is none.
fn sun_glow_radiance(direction: vec3<f32>) -> vec3<f32> {
    let g = MIE_LEAN;
    let cosine = dot(direction, u.sun_direction.xyz);
    let d = max(1.0 + g * g - 2.0 * g * cosine, 1e-4);
    let forward = (1.0 - g * g) / (12.566371 * d * sqrt(d));
    return u.sun.rgb * (u.atmosphere.x * MIE_SHARE * forward);
}

/// The clear blue of a valley's mid sky (fn-393): the row's zenith opened
/// toward cerulean as far as the zenith is blue, so a grey sky stays grey.
fn valley_cerulean() -> vec3<f32> {
    let z = u.sky_zenith.rgb;
    let blue = clamp((z.b - z.r) * 2.5, 0.0, 1.0);
    return mix(z, z * vec3<f32>(3.2, 2.3, 1.35), blue);
}

/// The valley's clear sky (fn-393): the row's horizon at the skyline, so
/// the haze below it draws no seam, held only through a thin luminous
/// apricot ribbon (y 0 to 0.045) and opening fast into a clean alpine
/// cerulean by y 0.14 (about 8 degrees), deepening to the zenith overhead.
/// The blend runs in log space, so gold and blue meet as a soft blue rather
/// than a muddy grey; an aerial view looking down still sees blue over the
/// ridges. The valley's sky draws it and the sky's baked light holds it.
fn valley_gradient(direction: vec3<f32>) -> vec3<f32> {
    let y = clamp(direction.y, 0.0, 1.0);
    let horizon = max(u.sky_horizon.rgb, vec3<f32>(1e-4));
    let cerulean = max(valley_cerulean(), vec3<f32>(1e-4));
    let up = smoothstep(0.03, 0.14, y);
    let open = exp(mix(log(horizon), log(cerulean), up));
    let high = mix(open, u.sky_zenith.rgb, 0.85 * smoothstep(0.32, 1.0, y));
    let band = smoothstep(0.0, 0.012, y) * (1.0 - smoothstep(0.025, 0.045, y));
    let apricot = horizon * vec3<f32>(1.08, 0.88, 0.64);
    return mix(high, apricot, 0.6 * band) + sun_glow_radiance(direction);
}

/// A reflection of the scene along `dir`, without the solar disc (the
/// direct highlight accounts for it): the sky's baked light, the scene
/// itself on a polished surface and the diffuse hemisphere on a rough one.
/// The creek's mirror and a leaf's polished underside read the same sky.
fn valley_env_radiance(dir: vec3<f32>, roughness: f32) -> vec3<f32> {
    return ibl_specular(dir, roughness);
}

/// The low sun's forward scatter in the air between the eye and a far
/// surface (fn-393): warm light thrown toward the eye the more nearly it
/// looks into the sun, as far as `atmosphere.w` asks. Nought on every frame
/// that does not ask, which is every frame but a sculpted valley's, so the
/// haze it is added to is the plain skyline there.
fn haze_scatter(view_dir: vec3<f32>) -> vec3<f32> {
    let facing = max(dot(view_dir, u.sun_direction.xyz), 0.0);
    let forward = facing * facing * facing * facing * facing;
    return u.sun.rgb * (0.22 * forward * u.atmosphere.w);
}

/// Where a fragment stands: as deep along its pixel's ray as its `w` says.
fn seen_at(clip: vec4f) -> vec3f {
    let ndc = 2.0 * clip.xy * u.shadow_offset.yz - 1.0;
    let ray = u.ray_forward.xyz + ndc.x * u.ray_right.xyz - ndc.y * u.ray_up.xyz;
    return u.eye.xyz + ray / clip.w;
}

/// Aerial haze over a lit forest surface, shared by its wood, leaves and
/// ground so a ridge and the trees on it fade alike. Without a sculpted
/// valley (`atmosphere.w` nought) it is the skyline's colour over distance
/// past 60 m, exactly as before. A valley's authored visibility controls
/// both how soon the veil starts and how much of a far ridge it hides.
fn aerial_haze(world: vec3<f32>, radiance: vec3<f32>) -> vec3<f32> {
    let reach = u.atmosphere.y;
    if (reach <= 0.0) {
        return radiance;
    }
    let delta = world - u.eye.xyz;
    let dist = length(delta);
    let view = delta / max(dist, 1e-6);
    let beyond = max(dist - 60.0, 0.0);
    let plain = (1.0 - exp(-beyond / max(reach * 2.0, 1.0))) * 0.72;
    let across = vec3<f32>(delta.x, 0.0, delta.z);
    let skyline = sky_radiance(across / max(length(across), 1e-6));
    let valley = u.atmosphere.w;
    // The 680 m reference retains its 0.36 veil. Density tends to two
    // in short visibility, keeping some ridge contrast even in mist.
    let density = 1360.0 / (680.0 + reach);
    let optical_distance = dist * density;
    // In short visibility ease in only the first veil. Rejoin the
    // original curve once forward scatter is fully developed.
    let onset = smoothstep(100.0, 260.0, optical_distance);
    let mist = smoothstep(1.0, 1.6, density);
    let far = smoothstep(130.0, 540.0, optical_distance) * mix(1.0, onset, mist);
    let factor = mix(plain, 0.36 * density * far, valley);
    let scatter = haze_scatter(view) * mix(1.0, onset, valley);
    let blue = sqrt(max(u.sky_horizon.rgb * valley_cerulean(), vec3<f32>(0.0))) * 1.25;
    let level = normalize(across + vec3<f32>(0.0, 1e-6, 0.0));
    let away = 1.0 - max(dot(level, u.sun_direction.xyz), 0.0);
    let veil = mix(skyline, blue, 0.45 * away * valley) + scatter;
    return mix(radiance, veil, factor);
}

/// The ground's tonal field at a place on it, in 0..1: value noise on the leaf
/// colour hash over three octaves, about thirty, ten and four metres across,
/// each turned and slid off the grid of the one before so no lattice lines up.
fn ground_field(place: vec2<f32>) -> f32 {
    let turn = mat2x2<f32>(0.8, 0.6, -0.6, 0.8);
    let broad = value_noise(place / 31.0);
    let middle = value_noise(turn * place / 11.0 + vec2<f32>(17.3, 5.1));
    let fine = value_noise(turn * turn * place / 4.0 + vec2<f32>(-3.7, 11.9));
    return 0.55 * broad + 0.3 * middle + 0.15 * fine;
}

/// Smooth value noise in 0..1: the hashes of the four lattice corners round a
/// point, eased between. The corners are whole cells, so the same place is
/// the same value on every frame and every device that hashes alike.
fn value_noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = p - cell;
    let w = f * f * (3.0 - 2.0 * f);
    let c = vec2<i32>(cell);
    let below = mix(lattice_value(c), lattice_value(c + vec2<i32>(1, 0)), w.x);
    let above = mix(lattice_value(c + vec2<i32>(0, 1)), lattice_value(c + vec2<i32>(1, 1)), w.x);
    return mix(below, above, w.y);
}

fn lattice_value(c: vec2<i32>) -> f32 {
    return vary((bitcast<u32>(c.x) * 73856093u) ^ (bitcast<u32>(c.y) * 19349663u)).x;
}

/// Ordered 4x4 Bayer screen-door threshold strictly inside (0, 1) for
/// complementary Mid/Hero LOD crossfades and smooth tree fade-in.
fn bayer4x4(p: vec2<f32>) -> f32 {
    let x = u32(p.x) & 3u;
    let y = u32(p.y) & 3u;
    let q = x ^ y;
    let v = ((q & 1u) << 3u) | ((y & 1u) << 2u) | (q & 2u) | ((y & 2u) >> 1u);
    return (f32(v) + 0.5) * (1.0 / 16.0);
}

/// True when a Mid/Far batched pixel is discarded by screen-door fade:
/// `fade > 0` dissolves Mid out as Hero dissolves in (exact complement of
/// `bayer4x4 >= fade`), and `fade < 0` fades a newly streamed tree in.
fn mid_fade_discard(clip: vec4<f32>, fade: f32) -> bool {
    if (fade > 0.0) {
        return bayer4x4(clip.xy) < fade;
    }
    if (fade < 0.0) {
        return bayer4x4(clip.xy) >= (1.0 + fade);
    }
    return false;
}

// Lit group 2. Texture arrays use linear RGBA8 with ten mip levels.
@group(2) @binding(4) var bark_atlas_a: texture_2d_array<f32>;
@group(2) @binding(5) var bark_atlas_b: texture_2d_array<f32>;
@group(2) @binding(6) var leaf_atlas_a: texture_2d_array<f32>;
@group(2) @binding(7) var leaf_atlas_b: texture_2d_array<f32>;
@group(2) @binding(8) var bark_repeat: sampler;
@group(2) @binding(9) var leaf_clamp: sampler;

// Hierarchical rigid-joint wind evaluation (shared across wood, foliage,
// depth prepass, and shadow passes so wood, leaves, flowers, and cast shadows
// move in exact lockstep with zero stretching or collar seams).

struct LimbPose {
    base_rest: vec4<f32>,  // xyz = rest collar pivot, w = 1 / length
    base_world: vec4<f32>, // xyz = deformed world pivot, w = local gust [0..2.5]
    base_quat: vec4<f32>,  // xyzw = inherited ancestor world quaternion
    dir: vec4<f32>,        // xyz = rest unit axis, |w| = flexibility weight, w < 0 = ground-anchored trunk
    bend: vec4<f32>,       // xyz = local cantilever bend rotation vector (rad)
    twig: vec4<f32>,       // xyz = the twigs' lag rotation vector (rad, rest-limb space), w = core radius
    twig_reach: vec4<f32>, // x = how far past the core the twigs reach, y = how far along the chord its root wood stands
};

// The most a twig turns from everything on it, in radians (`twig.rs`).
const TWIG_MAX_FLEX: f32 = 0.6;
// The share of a limb's reach its twigs bend over (`twig.rs`).
const TWIG_BEND: f32 = 0.5;

struct LimbTransform {
    pos: vec3<f32>,
    rot: vec4<f32>,
    gust: f32,
};

fn qmul(a: vec4<f32>, b: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(
        a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
        a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
        a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
    );
}

fn qrot(q: vec4<f32>, v: vec3<f32>) -> vec3<f32> {
    let t = 2.0 * cross(q.xyz, v);
    return v + q.w * t + cross(q.xyz, t);
}

fn quat_square(q: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(q.xyz * (2.0 * q.w), 2.0 * q.w * q.w - 1.0);
}

fn quat_from_rotvec(r: vec3<f32>) -> vec4<f32> {
    let angle = length(r);
    if (angle < 1e-5) {
        return normalize(vec4<f32>(0.5 * r, 1.0));
    }
    let half = 0.5 * angle;
    return vec4<f32>(r * (sin(half) / angle), cos(half));
}

// The squared distance between the segment from `p` along `u` and the one
// from `q` along `v`, where `inverse` is one over `v`'s squared length, or
// zero for a `v` of no length (`apart_sq` in `twig.rs`).
fn twig_apart_sq(p: vec3<f32>, u: vec3<f32>, q: vec3<f32>, v: vec3<f32>, inverse: f32) -> f32 {
    let r = p - q;
    let a = dot(u, u);
    let inv_a = select(0.0, 1.0 / a, a > 0.0);
    let b = dot(u, v);
    let c = dot(u, r);
    let f = dot(v, r);
    let denom = a - b * b * inverse;
    var s = select(0.0, clamp((b * f * inverse - c) / denom, 0.0, 1.0), denom > 1e-9);
    var t = (b * s + f) * inverse;
    if (t < 0.0) {
        t = 0.0;
        s = clamp(-c * inv_a, 0.0, 1.0);
    } else if (t > 1.0) {
        t = 1.0;
        s = clamp((b - c) * inv_a, 0.0, 1.0);
    }
    let gap = r + u * s - v * t;
    return dot(gap, gap);
}

// What the wood too fine to be a limb does on top of its limb's pose
// (`flex` in `twig.rs`): past the limb's core a point rides its lever, which
// bends from its foot on the core as a cantilever, an arc over the inner
// `TWIG_BEND` of the limb's reach and straight beyond, by the twigs' lag
// behind the limb and by every contact impulse that reaches its line. Root
// wood, at or before `twig_reach.y` along the chord, takes none of it.
// Nothing is added to a tree no wind or contact has moved.
fn flex_twig(rel: vec3<f32>, limb: LimbPose, posed: LimbTransform) -> LimbTransform {
    let len = 1.0 / max(limb.base_rest.w, 1e-6);
    let stands = clamp(dot(rel, limb.dir.xyz), 0.0, len);
    let lever_rest = rel - limb.dir.xyz * stands;
    let far = length(lever_rest);
    let lever_len = far - limb.twig.w;
    let root = limb.twig_reach.y;
    let free = select(1.0, clamp((stands - root) / limb.twig.w, 0.0, 1.0), root > 0.0);
    let slots = twig_slot_count();
    if (lever_len <= 0.0 || free == 0.0 || (slots == 0u && all(limb.twig.xyz == vec3<f32>(0.0)))) {
        return posed;
    }
    let along = qrot(posed.rot, lever_rest / far);
    let lever = along * lever_len;
    let foot = posed.pos - lever;
    let reach = max(limb.twig_reach.x, lever_len);
    var turn = qrot(posed.rot, limb.twig.xyz);
    for (var k = 0u; k < slots; k++) {
        let slot = twig_slot(k);
        if (slot[0].w <= 0.0) {
            continue;
        }
        let gap = twig_apart_sq(foot, along * reach, slot[0].xyz, slot[1].xyz, slot[1].w);
        let weight = 1.0 - gap / slot[0].w / slot[0].w;
        if (weight > 0.0) {
            turn += cross(along, slot[2].xyz) * (weight * weight);
        }
    }
    // A twig's twist about its own line moves nothing on it.
    turn -= along * dot(turn, along);
    let angle = length(turn);
    if (angle == 0.0) {
        return posed;
    }
    turn *= free * min(1.0, TWIG_MAX_FLEX / angle);
    let bend = TWIG_BEND * reach;
    let arc = min(lever_len, bend);
    let here = turn * (arc / bend);
    let half = 0.5 * length(here);
    let chord = select(1.0, sin(half) / max(half, 1e-3), half > 1e-3);
    let end = qrot(quat_from_rotvec(0.5 * here), along) * (arc * chord)
        + qrot(quat_from_rotvec(here), along) * (lever_len - arc);
    var out = posed;
    out.pos = posed.pos + (end - lever);
    out.rot = normalize(qmul(quat_from_rotvec(here), posed.rot));
    return out;
}

// Rigid, length-preserving cantilever rotation around `limb`'s collar pivot,
// composed onto the ancestor chain (`base_world`, `base_quat`), then the
// limb's twigs' flex on it. Matches CPU `WindSolver::substep` identically
// for seamless branch forks.
fn eval_bearer(pos: vec3<f32>, limb: LimbPose) -> LimbTransform {
    let rel = pos - limb.base_rest.xyz;
    let proj = dot(rel, limb.dir.xyz);
    let s = clamp(select(proj, pos.y, limb.dir.w < 0.0) * limb.base_rest.w, 0.0, 1.0);
    let axial = limb.dir.xyz * proj;
    let off = rel - axial;
    let q_chord = quat_from_rotvec(limb.bend.xyz * (0.5 * s));
    let q_tan = quat_square(q_chord);
    let local_pos = qrot(q_chord, axial) + qrot(q_tan, off);
    var out: LimbTransform;
    out.pos = limb.base_world.xyz + qrot(limb.base_quat, local_pos);
    out.rot = qmul(limb.base_quat, q_tan);
    out.gust = limb.base_world.w;
    return flex_twig(rel, limb, out);
}

// Leaves and flowers never map to passive supports. Only wood and
// its contact geometry need to evaluate a possible ground pin.
fn eval_limb(pos: vec3<f32>, limb: LimbPose) -> LimbTransform {
    var out = eval_bearer(pos, limb);
    // Only the passive root row carries a contact height.
    if (limb.bend.w > 0.0 && pos.y < limb.bend.w) {
        let w = smoothstep(0.0, limb.bend.w, pos.y);
        out.pos = mix(pos, out.pos, w);
        out.rot = normalize(mix(vec4f(0.0,0.0,0.0,1.0), out.rot, w));
    }
    return out;
}

/// Blends a Hero hierarchical `LimbTransform` from the tree's 1-cantilever
/// `FarWindState` pose at `blend = 0` to full hierarchical displacement at
/// `blend = 1`, so Mid <-> Hero crossfades overlap spatially with zero wind
/// double-vision ghosting. Completely dormant when `far_sway.z <= 0` or `blend >= 1`.
fn blend_far_wind(
    rest_pos: vec3<f32>,
    hero: LimbTransform,
    far_sway: vec3<f32>,
    blend: f32,
) -> LimbTransform {
    if (far_sway.z <= 0.0 || blend >= 1.0) {
        return hero;
    }
    let s = clamp(rest_pos.y * far_sway.z, 0.0, 1.0);
    let rv = vec3<f32>(far_sway.y, 0.0, -far_sway.x);
    let q_chord = quat_from_rotvec(rv * (0.5 * s));
    let q_tan = quat_square(q_chord);
    let far_pos = qrot(q_chord, vec3<f32>(0.0, rest_pos.y, 0.0))
        + qrot(q_tan, vec3<f32>(rest_pos.x, 0.0, rest_pos.z));
    let t = clamp(blend, 0.0, 1.0);
    let smooth_t = t * t * (3.0 - 2.0 * t);
    var out: LimbTransform;
    out.pos = mix(far_pos, hero.pos, smooth_t);
    let sign_q = select(1.0, -1.0, dot(q_tan, hero.rot) < 0.0);
    out.rot = normalize(mix(q_tan, hero.rot * sign_q, smooth_t));
    out.gust = hero.gust * smooth_t;
    return out;
}

// Rigid petiole-hinged leaf flutter: pure pitch (blade cross-axis) and roll
// (midrib twist) around the petiole origin (0, 0, 0). Preserves exact blade
// geometry while rotating normals for natural canopy shimmer.
// Frequencies stay strictly constant in `t` (never multiplied by time-varying
// gust_env, which would cause phase-chirp strobe flicker) and neighboring
// leaves move semi-coherently as a leafy cluster rather than per-leaf static.
fn leaf_hinge_quat(
    seat: vec3<f32>,
    id: u32,
    t: f32,
    local_gust: f32,
    flutter_amp: f32,
) -> vec4<f32> {
    if (local_gust <= 1e-4 || flutter_amp <= 1e-5) {
        return vec4<f32>(0.0, 0.0, 0.0, 1.0);
    }
    let leaf_soft = clamp(flutter_amp / 0.036, 0.0, 1.4);
    let gust_env = clamp(local_gust, 0.0, 1.4);
    // Smooth saturation so high wind streams leaves back instead of strobing.
    let flutter = gust_env / (1.0 + 0.55 * gust_env);
    let micro_phase = (f32(id & 63u) / 64.0) * 1.4;
    let spatial = dot(seat, vec3<f32>(0.55, 0.35, 0.65));
    let f1 = t * 2.9 + spatial + micro_phase;
    let f2 = t * 4.8 - spatial * 0.8 + micro_phase * 1.618;
    let pitch = (0.65 * sin(f1) + 0.35 * sin(f2)) * (0.17 * flutter * leaf_soft);
    let roll = (0.65 * cos(f1 * 0.83 + 0.8) + 0.35 * sin(f2 * 1.13 + 1.9))
        * (0.13 * flutter * leaf_soft);
    // Sustained downwind leaf lay-back under high wind pressure.
    let lean = 0.20 * flutter * leaf_soft;
    return quat_from_rotvec(vec3<f32>(pitch + lean, roll, 0.0));
}

// All colour and depth passes read the same texels and domain. A zero
// reciprocal width leaves calm frames independent of the texture contents.
@group(0) @binding(4) var<uniform> wind_domain: vec4f;
@group(0) @binding(5) var wind_field: texture_2d<f32>;
@group(0) @binding(6) var wind_linear: sampler;

fn wind_at(xz: vec2f) -> vec3f {
    if (wind_domain.z == 0.0) { return vec3f(0.0); }
    let uv = (xz - wind_domain.xy) * wind_domain.z + 0.5;
    return textureSampleLevel(wind_field, wind_linear, uv, 0.0).xyz;
}

// An additional world-space sway shared across a whole tree. Evaluating
// on the already deformed position keeps coincident collars coincident.
fn gust_transform(pose: LimbTransform, velocity: vec2f, height: f32) -> LimbTransform {
    let v_len = length(velocity);
    if (v_len <= 1e-6) {
        return pose;
    }
    let s = clamp(pose.pos.y / max(height, 0.5), 0.0, 1.0);
    let rv = vec3f(velocity.y, 0.0, -velocity.x) * (0.105 * s / (1.0 + 0.35 * v_len));
    let q_half = quat_from_rotvec(0.5 * rv);
    let q = quat_square(q_half);
    let p = qrot(q_half, vec3f(0.0, pose.pos.y, 0.0))
        + qrot(q, vec3f(pose.pos.x, 0.0, pose.pos.z));
    return LimbTransform(p, qmul(q, pose.rot), max(pose.gust, v_len));
}

fn local_wind_basis(yaw: vec2f) -> mat2x2f {
    return mat2x2f(yaw.y, yaw.x, -yaw.x, yaw.y);
}

fn placed_wind(pose: LimbTransform, height: f32, frame: vec4f) -> LimbTransform {
    if (wind_domain.z == 0.0) { return pose; }
    return gust_transform(pose, local_wind_basis(frame.zw) * wind_at(frame.xy).xy, height);
}

fn studio_wind(pose: LimbTransform, height: f32) -> LimbTransform {
    if (wind_domain.z == 0.0) { return pose; }
    return gust_transform(pose, wind_at(vec2f(0.0)).xy, height);
}

// Canopy light exchange and WebGPU derivative helpers.
// Canonical `crown_outward`, `canopy_normal`, `wrapped`, `sheen`, `highlight`,
// `leaf_roughness`, `leaf_filter`, `leaf_detail_fields`, `leaf_alpha_eval`,
// `leaf_margin_eval`, `leaf_pigment`, `cuticle_ggx`, `cuticle_glint`,
// and `leaf_optical_transmittance` live in `telperion-materials`
// (`material_math.wgsl`), and the light a leaf and the wood take from the crown
// around them beside it (`crown_light.wgsl`).

// Resolve the two axes of signed leaf coordinates on the actual triangle,
// including reflected UVs. A degenerate mapping contributes no tilt.
fn leaf_normal(n: vec3f, world: vec3f, coord: vec2f, encoded: vec2f, face_sign: f32, blur: f32) -> vec3f {
    let dx = dpdx(world);
    let dy = dpdy(world);
    let cx = dpdx(coord);
    let cy = dpdy(coord);
    if (blur >= 1.0) {
        return n;
    }
    let along = dx * cy.y - dy * cx.y;
    let across = dy * cx.x - dx * cy.x;
    let orientation = sign(cx.x * cy.y - cy.x * cx.y) * face_sign;
    let tilt = (encoded - 128.0 / 255.0) * (orientation * (1.0 - blur) / 0.49);
    let t = along * inverseSqrt(max(dot(along, along), 1e-24));
    let b = across * inverseSqrt(max(dot(across, across), 1e-24));
    let offset = tilt.x * t + tilt.y * b;
    return normalize(n + (offset - n * dot(n, offset)));
}

fn leaf_alpha(field: f32, coord: vec2f, organ: bool) -> f32 {
    return leaf_alpha_eval(field, fwidth(field), coord, fwidth(coord), organ);
}

/// Which of a pixel's four samples a leaf that covers `alpha` of it draws.
/// Each leaf starts from a sample of its own: started from the same one, as
/// alpha to coverage does, leaves over one another would all leave the same
/// sample open, and a crown of cut leaves would thin with distance.
fn leaf_samples(alpha: f32, leaf: u32) -> u32 {
    let own = (leaf ^ (leaf >> 15u)) * 2654435769u;
    let rest = f32((own >> 14u) & 0xFFFFu) / 65536.0;
    let few = (1u << u32(clamp(4.0 * alpha + rest, 0.0, 4.0))) - 1u;
    let turn = own >> 30u;
    return ((few << turn) | (few >> (4u - turn))) & 15u;
}

/// Whether a leaf that covers `alpha` of a pixel is drawn where it has one
/// sample alone: every leaf holds its own bar, so far leaves keep their cover.
fn leaf_takes(alpha: f32, leaf: u32) -> bool {
    return (leaf_samples(alpha, leaf) & 1u) != 0u;
}

/// A lit leaf and the samples of the pixel it covers.
struct LeafPixel {
    @location(0) colour: vec4f,
    @builtin(sample_mask) samples: u32,
}

fn leaf_margin(field: f32, width: f32) -> f32 {
    return leaf_margin_eval(field, fwidth(field), width);
}

/// How much crown lies ahead of a point along a direction: the chord, in
/// crown radii, that the ray from the point cuts through the ellipsoid the
/// placements fill. Nothing once the ray has left it; two across a diameter.
fn crown_chord(position: vec3<f32>, direction: vec3<f32>, centre: vec3<f32>,
    radii: vec3<f32>) -> f32 {
    let r = max(radii, vec3<f32>(1e-6));
    let q = (position - centre) / r;
    // Solve in unit-sphere distances directly. The forward interval is
    // the far crossing clipped to the length of the entire chord.
    let d = normalize(direction / r);
    let along = -dot(q,d);
    let half_span = sqrt(max(0.0, along*along + 1.0 - dot(q,q)));
    return clamp(along + half_span, 0.0, 2.0*half_span);
}

/// The share of the sky that reaches a leaf along a direction through the
/// mass: each crown radius of chord takes `shade` of it, none at zero.
fn through_crown(chord: f32, shade: f32) -> f32 {
    return max(1.0 - shade * chord, 0.0);
}

// Light from the horizon wraps onto the near face. Thick tissue returns
// more of it here as the far face loses transmission.
fn leaf_ambient(light: LeafLight, y: f32, horizon: vec3f, wrap: f32, thickness: f32) -> vec3f {
    return mix(light.below,light.above,0.5 + 0.5*y)
        + horizon * (wrap * (0.45 + 1.6*thickness) * (1.0-0.5*y));
}

// A smooth reflection crosses the horizon sharply. As variance fills
// the footprint, converge to the diffuse hemispherical average.
fn leaf_environment(light: LeafLight, y: f32, rough: f32) -> vec3f {
    let blur = rough*rough;
    let span = 0.035 + 0.55*blur;
    let sky = mix(smoothstep(-span,span,y), 0.5 + 0.5*y, blur);
    return mix(light.below,light.above,sky);
}

struct LeafMirrors {
    back: vec4f,
    cuticle: f32,
    rim: f32,
    polish: f32,
    sheen: f32,
}

fn leaf_reflected(n: vec3f, eye: vec3f, sun: vec3f, incident: vec3f, direct: vec3f,
    colour: vec3f, ambient_light: vec3f, through: vec3f, environment: vec3f,
    underside: vec3f, m: LeafMirrors, front: bool, margin: f32, rough: f32, subpixel: f32) -> vec3f {
    let back = select(m.back.w,0.0,front);
    let cosine = max(dot(n,sun),0.0);
    var glint = vec2f(0.0);
    var silver = vec2f(0.0);
    var rim = vec2f(0.0);
    if (cosine > 0.0 && any(incident > vec3f(0.0))) {
        if (m.cuticle > 0.0) {
            glint = cuticle_glint(n,sun,eye,m.cuticle,rough,subpixel);
        }
        if (back > 0.0) {
            silver = highlight(n,sun,eye,back,m.polish);
            silver.x *= smoothstep(0.0,0.04,back);
        }
        if (m.rim > 0.0 && margin > 0.0) {
            rim = highlight(n,sun,eye,m.rim,m.polish);
            rim.x *= smoothstep(0.0,0.04,m.rim);
        }
    }
    let added = silver.x + margin*rim.x;
    let share = min(1.0, (1.0-glint.x)/max(added,1e-6));
    let metal = (m.back.rgb*(silver.x*silver.y) + colour*(margin*rim.x*rim.y))*share;
    // The cuticle and polished back share a grazing angle. Integrate
    // its Fresnel rise away as the footprint covers the whole surface.
    let grazing = 1.0 - saturate(abs(dot(n,eye)));
    let square = grazing*grazing;
    let rise = square*square*grazing*(1.0-subpixel);
    let sky_given = back + (1.0-back)*rise*smoothstep(0.0,0.04,back);
    let sheen_share = select(0.0, m.sheen + (1.0-m.sheen)*rise, m.sheen > 0.0);
    let cuticle = sheen_share*(1.0-sky_given);
    let indirect = (colour*ambient_light + through)*(1.0-sky_given-cuticle)
        + environment*cuticle + underside*m.back.rgb*sky_given;
    return indirect + direct*colour*(1.0-glint.x-added*share)
        + incident*cosine*(metal + glint.y);
}

const leaf_felt_enabled = false;
// One leaf in twelve bytes, read exactly as the core packed it. Every shader
// that binds the placement buffer prepends this file, so the three that do -
// the crown, the selection pass and the sun's own pass - decode one leaf one
// way and no reader can drift from the writer.
//
// Word 0 is the rotation as a smallest-three quaternion: the index of the
// dropped largest component in the top two bits, the other three below it, ten
// bits each, over plus or minus one over root two. Word 1 is x and y over the
// reference box. Word 2 is z in its low half and the scale as a half float in
// its high half, whose sign bit marks a withered leaf.

const LEAF_WORDS: u32 = 3u;
/// The top bit of word 2, the scale's sign: set on a withered leaf.
const LEAF_WITHERED: u32 = 0x80000000u;
/// The largest a dropped component leaves the other three.
const LEAF_RANGE: f32 = 0.7071067811865476;

/// The unit quaternion `(w, x, y, z)` stored in rotation word 0.
fn leaf_quat(word: u32) -> vec4<f32> {
    let codes = vec3<f32>(
        f32(word & 1023u),
        f32((word >> 10u) & 1023u),
        f32((word >> 20u) & 1023u),
    );
    let v = codes / 1023.0 * (2.0 * LEAF_RANGE) - vec3<f32>(LEAF_RANGE);
    var q = vec4<f32>(v, sqrt(max(0.0, 1.0 - dot(v, v))));
    let largest = word >> 30u;
    if (largest == 0u) {
        q = q.wxyz;
    } else if (largest == 1u) {
        q = q.xwyz;
    } else if (largest == 2u) {
        q = q.xywz;
    }
    return q;
}

/// Converts a unit quaternion `(w, x, y, z)` to its 3x3 column-major basis.
fn leaf_quat_mat(q: vec4<f32>) -> mat3x3<f32> {
    let w = q.x;
    let x = q.y;
    let y = q.z;
    let z = q.w;
    return mat3x3<f32>(
        vec3<f32>(1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)),
        vec3<f32>(2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)),
        vec3<f32>(2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)),
    );
}

/// The rotation word 0 carries, as the three columns of its matrix: side, the
/// leaf's own axis, face.
fn leaf_rotation(word: u32) -> mat3x3<f32> {
    return leaf_quat_mat(leaf_quat(word));
}

/// The uniform scale a leaf carries, out of the high half of word 2. A scale
/// is never negative, so the half float's sign bit is free, and it carries
/// whether the leaf is withered instead.
fn leaf_scale(words: vec3<u32>) -> f32 {
    return abs(unpack2x16float(words.z).y);
}

/// Whether a leaf is one of the dead a rosette keeps: word 2's top bit.
fn leaf_withered(words: vec3<u32>) -> bool {
    return (words.z & LEAF_WITHERED) != 0u;
}

/// Where a leaf stands: its three unsigned normals over the reference box.
fn leaf_position(words: vec3<u32>, box_min: vec3<f32>, box_extent: vec3<f32>) -> vec3<f32> {
    let xy = unpack2x16unorm(words.y);
    let z = unpack2x16unorm(words.z).x;
    return box_min + box_extent * vec3<f32>(xy.x, xy.y, z);
}

/// The size on screen, in pixels across its bounding sphere, below which a
/// leaf or a flower is thinned (fn-246). Fitted with `examples/crown_truth`:
/// the largest of 1, 2, 3, 4 and 6 px that keeps every species' thinned
/// whole and mid view at 1920x1080 within 3.0 mean code values of its
/// unthinned distance to the unthinned crown drawn at 4x and box-reduced
/// (Telperion's whole view is the binding one: +2.97 at 2 px, +9.5 at 3).
const THIN_PIXELS: f32 = 2.0;

/// The share of the organs `across` pixels wide that are drawn: all of them
/// at THIN_PIXELS and above, and below it the share whose kept organs, enlarged
/// by `leaf_enlarged`, cover what all of them would. Continuous in
/// size, so nothing pops as the camera moves.
fn leaf_kept(across: f32) -> f32 {
    let r = clamp(across / THIN_PIXELS, 0.0, 1.0);
    return r * r;
}

/// How many times its size a leaf is drawn at where a `share` of the crown
/// stands for all of it. Leaves that lie over one another cover less than
/// their area, and fewer, larger ones hide each other less, so the kept ones
/// need `share^overlap` of the crown's leaf area. The core counts `overlap`
/// (`Instances::overlap`); `foliage::enlarged` is the same rule.
fn leaf_enlarged(share: f32, overlap: f32) -> f32 {
    return pow(share, 0.5 * overlap - 0.5);
}

/// Default relative width coefficient of the smooth leaf-emergence transition
/// band in rank space (`band = coeff * k * (1 - k)`), tapering smoothly to 0
/// at `k == 1` so full close-up crowns stay unattenuated at exact 1.0 scale.
const LEAF_EMERGE_BAND_COEFF: f32 = 0.45;
/// Exact integral of `t^2` over `[0, 1]` = 1 / 3 for a linear emergence ramp
/// `w(t) = t` (which minimizes peak single-frame scale velocity `dw/dt = 1`),
/// normalizing emerging-leaf scale so total projected canopy area stays invariant.
const LEAF_EMERGE_RAMP_AREA: f32 = 0.33333334;

/// Smooth emergence transition band width in rank space for `share in (0, 1]`.
fn leaf_emerge_band(share: f32, coeff: f32) -> f32 {
    let s = clamp(share, 1e-4, 1.0);
    return max(coeff, 0.0) * s * (1.0 - s);
}

/// Continuous area-preserving linear scale factor for a leaf with unified
/// midpoint stratified rank `rank = (idx + 0.5) / total` in `(0, 1)` at kept
/// share `kept in (0, 1]` over a finite crown of `total_count` leaves.
/// Normalizes against the exact O(1) closed-form discrete sum of squared ramp
/// weights across all emitted midpoint ranks, preserving exact 1.0x total
/// projected crown area for every crown size from 1 leaf to millions.
fn leaf_emerge_scale_n(kept: f32, rank: f32, total_count: f32) -> f32 {
    let n = max(total_count, 1.0);
    let min_k = clamp(1.0 / n, 1e-4, 1.0);
    let k = clamp(max(kept, min_k), 1e-4, 1.0);
    if (rank >= k) {
        return 0.0;
    }
    let kn = k * n;
    let m = clamp(ceil(kn - 0.5), 1.0, n);
    let band = leaf_emerge_band(k, LEAF_EMERGE_BAND_COEFF);
    let band_n = band * n;
    var w = 1.0;
    var sum_w2 = m;
    if (band_n > 1e-5) {
        w = clamp((k - rank) / band, 0.0, 1.0);
        let m_full = clamp(floor(kn - band_n - 0.5) + 1.0, 0.0, m);
        let p = max(m - m_full, 0.0);
        if (p > 0.0) {
            let a = kn - 0.5 - m_full;
            let inv_b = 1.0 / band_n;
            let u = (a - 0.5 * (p - 1.0)) * inv_b;
            let dp = p * inv_b;
            let ramp_sum = p * u * u + p * max(dp * dp - inv_b * inv_b, 0.0) / 12.0;
            sum_w2 = m_full + ramp_sum;
        } else {
            sum_w2 = m_full;
        }
    }
    let eff_kept = max(sum_w2 / n, 1e-4);
    return w / sqrt(eff_kept);
}

/// Continuous cover-preserving linear scale factor for crowns whose
/// resident buffer holds `prefix_keep` of the full crown and whose per-leaf
/// rank `rank in [0, 1)` (`leaf_draw_rank`) filters down to `min(prefix_keep,
/// raw_kept)`. Dormant (`band == 0`, exact `leaf_enlarged(k)`) when `band_coeff == 0`.
fn leaf_emerge_ratio_scale(
    prefix_keep: f32,
    raw_kept: f32,
    rank: f32,
    band_coeff: f32,
    overlap: f32,
) -> f32 {
    let pk = clamp(prefix_keep, 1e-4, 1.0);
    let raw_ratio = clamp(raw_kept / pk, 0.0, 1.0);
    if (raw_kept < pk && rank >= raw_ratio) {
        return 0.0;
    }
    let band = max(band_coeff, 0.0) * raw_ratio * (1.0 - raw_ratio);
    var w = 1.0;
    if (band > 1e-12) {
        w = clamp((raw_ratio - rank) / band, 0.0, 1.0);
    }
    let eff_ratio = max(raw_ratio - (1.0 - LEAF_EMERGE_RAMP_AREA) * band, 1e-4);
    let eff_kept = max(pk * eff_ratio, 1e-4);
    return w * leaf_enlarged(eff_kept, overlap);
}

/// A number in [0, 1) that is the organ's own: a hash of its stored words,
/// so the same organs stay drawn from frame to frame and a smaller share is
/// always a subset of a larger one.
fn leaf_draw_rank(words: vec3<u32>) -> f32 {
    var h = words.x * 747796405u + 2891336453u;
    h = (h ^ words.y) * 747796405u + 2891336453u;
    h = (h ^ words.z) * 277803737u;
    h = h ^ (h >> 16u);
    h = h * 2246822519u;
    h = h ^ (h >> 13u);
    return f32(h >> 8u) / 16777216.0;
}

/// The whole transform three words stand for, column-major, as the sixteen
/// floats the core used to write were.
fn leaf_transform(words: vec3<u32>, box_min: vec3<f32>, box_extent: vec3<f32>) -> mat4x4<f32> {
    let rotation = leaf_rotation(words.x);
    let scale = leaf_scale(words);
    let at = leaf_position(words, box_min, box_extent);
    return mat4x4<f32>(
        vec4<f32>(rotation[0] * scale, 0.0),
        vec4<f32>(rotation[1] * scale, 0.0),
        vec4<f32>(rotation[2] * scale, 0.0),
        vec4<f32>(at, 1.0),
    );
}

/// Tree-local shading & wind-phase seed derived from packed leaf/cluster words
/// (invariant to page offsets across shared `FoliageArena` and `DetailFoliagePage`).
fn forest_leaf_seed(w: vec3<u32>, tree_id: u32) -> u32 {
    return w.x ^ (w.y * 1664525u) ^ (w.z * 1013904223u) ^ (tree_id * 2654435761u);
}

// A shoot sheath has an axial UV but no transverse surface. Keep it
// rigid with its attached scales. Dormant draws retain the original UV.
fn sheet_coord(uv: vec2f, sheet: vec4f, amount: f32) -> vec2f {
    if (amount > 0.0 && uv.x > 0.0 && all(sheet == vec4f(0.0, 0.0, 0.0, 1.0))) { return vec2f(0.0); }
    return uv;
}

// A felled tree's hinge (`forest-physical-felling`), shared by every pass
// that places a tree: `fell` is `ForestTreeGpu.fell`,
// `(axis.x, axis.z, tilt, cut)` in the tree's own frame. The wood and leaves
// above the cut turn by `tilt` radians about the horizontal unit `axis`
// through the pivot `(0, cut, 0)`; what stands below stays rooted. A zero
// `cut` is a standing tree and moves nothing. A negative `tilt` is a cleared
// log: everything above the cut closes onto the pivot and draws no area.

// Bit 31 of a tessellated vertex's limb word: wood that turns with the tree
// whatever its height (a bough drooping below the cut).
const FELL_HINGED: u32 = 0x80000000u;

fn fell_cut(fell: vec4<f32>) -> bool {
    return fell.w > 0.0;
}

fn fell_cleared(fell: vec4<f32>) -> bool {
    return fell.w > 0.0 && fell.z < 0.0;
}

// Whether wood at rest height `y` with limb word `limb` turns with the tree.
fn fell_turns(y: f32, limb: u32, fell: vec4<f32>) -> bool {
    return fell.w > 0.0 && ((limb & FELL_HINGED) != 0u || y >= fell.w);
}

fn fell_rotate(v: vec3<f32>, fell: vec4<f32>, angle: f32) -> vec3<f32> {
    let axis = vec3<f32>(fell.x, 0.0, fell.y);
    let c = cos(angle);
    return v * c + cross(axis, v) * sin(angle) + axis * (dot(axis, v) * (1.0 - c));
}

// A direction of the standing tree, as the fallen tree carries it.
fn fell_direction(v: vec3<f32>, fell: vec4<f32>) -> vec3<f32> {
    return fell_rotate(v, fell, max(fell.z, 0.0));
}

// A point of the standing tree above the cut, where the fallen tree has it.
fn fell_point(p: vec3<f32>, fell: vec4<f32>) -> vec3<f32> {
    let pivot = vec3<f32>(0.0, fell.w, 0.0);
    if (fell.z < 0.0) {
        return pivot;
    }
    return pivot + fell_rotate(p - pivot, fell, fell.z);
}

// The inverse of `fell_point` and `fell_direction`: a point or direction of
// the fallen tree's surroundings, in the standing tree's rest frame.
fn fell_rest_point(p: vec3<f32>, fell: vec4<f32>) -> vec3<f32> {
    let pivot = vec3<f32>(0.0, fell.w, 0.0);
    return pivot + fell_rotate(p - pivot, fell, -max(fell.z, 0.0));
}

fn fell_rest_direction(v: vec3<f32>, fell: vec4<f32>) -> vec3<f32> {
    return fell_rotate(v, fell, -max(fell.z, 0.0));
}

fn forest_shadow_tap(uv: vec2<f32>, z: f32) -> f32 {
    if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0))) {
        return 1.0;
    }
    return textureSampleCompareLevel(shadow_map, shadow_sampler, uv, z);
}

fn forest_wide_sunlight(world: vec3<f32>, normal: vec3<f32>) -> f32 {
    let receiver = world + normal * u.shadow_offset.x;
    let position = u.light_view_projection * vec4<f32>(receiver, 1.0);
    let ndc = position.xyz / position.w;
    let uv = vec2<f32>(0.5 + 0.5 * ndc.x, 0.5 - 0.5 * ndc.y);
    if (ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    if (u.shadow_filter.x <= 0.0) {
        return forest_shadow_tap(uv, ndc.z);
    }
    let step = u.shadow_filter.y * max(u.shadow_filter.x * 0.5, 0.5);
    let o0 = vec2<f32>(0.75, 0.25) * step;
    let o1 = vec2<f32>(-0.25, 0.75) * step;
    return 0.25 * (
        forest_shadow_tap(uv + o0, ndc.z)
        + forest_shadow_tap(uv + o1, ndc.z)
        + forest_shadow_tap(uv - o0, ndc.z)
        + forest_shadow_tap(uv - o1, ndc.z)
    );
}

fn forest_near_tap(uv: vec2<f32>, z: f32) -> f32 {
    return textureSampleCompareLevel(near_shadow_map, shadow_sampler, uv, z);
}

fn forest_near_pcss(uv: vec2<f32>, z: f32, screen_xy: vec2<f32>) -> f32 {
    let dims = vec2<i32>(textureDimensions(near_shadow_map, 0));
    let dims_f = vec2<f32>(dims);
    let angle = shadow_ign(screen_xy) * 6.2831853;
    let rot0 = vec2<f32>(cos(angle), sin(angle));
    let texel_inv = near_cascade.params.y;
    let filter_scale = max(near_cascade.params.w * 0.5, 0.25);
    let search_rot = rot0 * (clamp(5.0 * filter_scale, 2.0, 8.0) * texel_inv);
    var blocker_sum = 0.0;
    var blocker_count = 0.0;
    for (var i = 0u; i < 6u; i++) {
        let tap_uv = uv + vogel_rot(VOGEL_6[i], search_rot);
        // Keep independent depth loads in flight. A tap off the map
        // contributes neither depth nor weight, including at its rim.
        let px=clamp(vec2i(tap_uv*dims_f),vec2i(0),dims-vec2i(1));
        let d=textureLoad(near_shadow_map,px,0);
        let inside=all(tap_uv>=vec2f(0.0)) && all(tap_uv<=vec2f(1.0));
        let blocked=inside && d<z-0.00015;
        blocker_sum+=select(0.0,d,blocked);
        blocker_count+=select(0.0,1.0,blocked);
    }
    if (blocker_count < 0.5) {
        return 1.0;
    }
    let avg_blocker = blocker_sum / blocker_count;
    let m = near_cascade.matrix;
    let dz_per_m = length(vec3<f32>(m[0].z, m[1].z, m[2].z));
    let du_per_m = 0.5 * length(vec3<f32>(m[0].x, m[1].x, m[2].x));
    let blocker_m = max(z - avg_blocker, 0.0) / max(dz_per_m, 1e-6);
    let penumbra_uv = clamp(
        blocker_m * 0.015 * du_per_m,
        0.50 * texel_inv,
        clamp(6.0 * filter_scale, 2.0, 9.0) * texel_inv,
    );
    let pcf_rot = vogel_rot(rot0, VOGEL_STEP_ROT) * penumbra_uv;
    var sum = 0.0;
    for (var i = 0u; i < 8u; i++) {
        let tap = uv + vogel_rot(VOGEL_8[i], pcf_rot);
        sum += forest_near_tap(clamp(tap, vec2<f32>(0.0), vec2<f32>(1.0)), z);
    }
    return sum / 8.0;
}

fn forest_sunlight(world: vec3<f32>, normal: vec3<f32>, screen_xy: vec2<f32>) -> f32 {
    if (near_cascade.params.x > 0.5) {
        let near_recv = world + normal * near_cascade.params.z;
        let near_pos = near_cascade.matrix * vec4<f32>(near_recv, 1.0);
        let near_ndc = near_pos.xyz / near_pos.w;
        let near_uv = vec2<f32>(0.5 + 0.5 * near_ndc.x, 0.5 - 0.5 * near_ndc.y);
        let edge = min(min(near_uv.x, 1.0 - near_uv.x), min(near_uv.y, 1.0 - near_uv.y));
        if (edge > 0.02 && near_ndc.z >= 0.0 && near_ndc.z <= 1.0) {
            let near_val = forest_near_pcss(near_uv, near_ndc.z, screen_xy);
            if (edge >= 0.14) {
                return near_val;
            }
            return mix(forest_wide_sunlight(world, normal), near_val, smoothstep(0.02, 0.14, edge));
        }
    }
    return forest_wide_sunlight(world, normal);
}
// A compact owner (static wood, mirror, or base caster), a detail owner
// (leaf, organ or detail caster), or whichever curve page is on screen.
const DETAIL_OWNER = 0u;
const BASE_OWNER = 1u;
const CURVE_OWNER = 2u;

// Mid joints follow their parents up to the root. Rotation about a
// child's own pivot leaves its collar on the parent even during a glide.
fn forest_wind(p: vec3f, frame: vec4f, height: f32, sway: vec3f,
               descriptor: vec3f, owner: u32, page: u32, foliage: bool) -> LimbTransform {
    let base = u32(descriptor.x);
    let count = u32(descriptor.y);
    let resident = count > 0u && descriptor.z >= 0.0;
    var joint_base = base;
    var joint_count = count;
    var mid = owner;
    var weight = -descriptor.z;
    var hero = LimbTransform(p, vec4f(0,0,0,1), 0.0);
    if (resident) {
        // The two arrays share a buffer. Rest-geometry links cross in
        // either direction, independent of run numbering on each page.
        let header = limbs[base];
        let compact = page == BASE_OWNER || (page == CURVE_OWNER && header.twig_reach.w < 0.0);
        joint_base += count;
        joint_count = u32(abs(header.twig_reach.w));
        weight = 0.0;
        if (joint_count > 0u) { weight = limbs[joint_base].dir.w; }
        var index = owner;
        if (compact && owner < joint_count) {
            index = u32(limbs[joint_base + owner].bend.w);
        }
        let limb = limbs[base + min(index, count - 1u)];
        if (!compact) { mid = u32(limb.twig_reach.z); }
        if (descriptor.z > 0.0) {
            if (foliage) { hero = eval_bearer(p, limb); }
            else { hero = eval_limb(p, limb); }
        }
        if (descriptor.z >= 1.0) { return placed_wind(hero, height, frame); }
    }
    var pose = LimbTransform(p, vec4f(0,0,0,1), 0.0);
    if (weight > 0.0 && wind_domain.z > 0.0 && mid < joint_count) {
        let joint = limbs[joint_base + mid];
        pose.pos = joint.base_world.xyz + qrot(joint.base_quat, pose.pos - joint.base_rest.xyz);
        pose.rot = joint.base_quat;
    }
    let trunk = blend_far_wind(pose.pos, pose, sway, 0.0);
    pose = LimbTransform(trunk.pos, qmul(trunk.rot, pose.rot), 0.0);
    if (resident && descriptor.z > 0.0) {
        let t = smoothstep(0.0, 1.0, descriptor.z);
        let sign_q = select(1.0, -1.0, dot(pose.rot, hero.rot) < 0.0);
        pose = LimbTransform(mix(pose.pos, hero.pos, t),
            normalize(mix(pose.rot, hero.rot * sign_q, t)), hero.gust * t);
    }
    return placed_wind(pose, height, frame);
}
// One leaf of the batched forest, or the group that stands for several, as its
// packed draw record names it. The vertex stage places it and the fragment
// stage looks up what does not vary over it, both through `forest_leaf`, so
// the two never disagree about which leaf they draw.

struct ForestTreeGpu {
    pos_yaw: vec4<f32>,
    sin_cos_mat_h: vec4<f32>,
    box_min_overlap: vec4<f32>,
    box_ext_prefix: vec4<f32>,
    crown_min_valid: vec4<f32>,
    crown_max_phase: vec4<f32>,
    wind_sway: vec4<f32>,
    curve_shape: vec4<f32>,
    wind_meta: vec4<f32>,
    shadow_meta: vec4<f32>,
    fell: vec4<f32>,
    base_min_scale: vec4f,
    base_ext_scale: vec4f,
    bark_relief_a: vec4<f32>,
    bark_relief_b: vec4<f32>,
};

struct ForestMaterialGpu {
    bark: vec4<f32>,
    bark_extra: vec4<f32>,
    bark_shoot: vec4<f32>,
    bark_mature: vec4<f32>,
    bark_detail: vec4<f32>,
    leaf_front: vec4<f32>,
    leaf_back: vec4<f32>,
    transmission: vec4<f32>,
    leaf_variation: vec4<f32>,
    leaf_detail: vec4<f32>,
    leaf_colour_detail: vec4<f32>,
    margin: vec4<f32>,
    canopy: vec4<f32>,
    crown_shade: vec4<f32>,
    leaf_dead: vec4<f32>,
    leaf_reflection: vec4<f32>,
    bark_profile: vec4<f32>,
    bark_grain: vec4<f32>,
    lichen: vec4<f32>,
    leaf_pose: vec4<f32>,
    bark_tint: vec4<f32>,
    bark_height: vec4<f32>, // height, span, blade expansion and chroma variation
    phenology: vec4f,
    atlas_layers: vec4<u32>, // bark, leaf, lenticel dimensions, strength/tint
    shedding: array<vec4f, 4>,
    inner_bark: vec4<f32>,
};

@group(1) @binding(0) var<storage, read> trees: array<ForestTreeGpu>;
@group(1) @binding(1) var<storage, read> materials: array<ForestMaterialGpu>;
@group(1) @binding(2) var<storage, read> limbs: array<LimbPose>;

struct NearCascade {
    matrix: mat4x4<f32>,
    params: vec4<f32>,
};

@group(2) @binding(2) var near_shadow_map: texture_depth_2d;
@group(2) @binding(3) var<uniform> near_cascade: NearCascade;

struct PackedLeaf {
    node_id: u32,
    tree_id: u32,
    comp_scale: f32,
    limb_morph: u32,
    parent_id: u32,
    split_t: f32,
};

struct MorphTarget {
    pos: vec4<f32>,
    nrm: vec4<f32>,
};

struct ClusterNodeGpu {
    w0: u32,
    w1: u32,
    w2: u32,
    radius: f32,
    parent_anchor: u32,
    limb_geom: u32,
    sky_vis: u32,
};

@group(3) @binding(0) var<storage, read> placements: array<u32>;
@group(3) @binding(1) var<storage, read> packed: array<PackedLeaf>;
@group(3) @binding(2) var<uniform> draw_slot: vec4<u32>; // x = start, y = level, z = vertex_count
@group(3) @binding(3) var<storage, read> morph_targets: array<MorphTarget>;
@group(3) @binding(4) var<storage, read> clusters: array<ClusterNodeGpu>;
@group(3) @binding(5) var<storage, read> sky_vis_buf: array<u32>;

fn forest_leaf_sky_vis(id: u32) -> f32 {
    let word_idx = id >> 2u;
    if (word_idx >= arrayLength(&sky_vis_buf)) {
        return 1.0;
    }
    let shift = (id & 3u) * 8u;
    return f32((sky_vis_buf[word_idx] >> shift) & 0xFFu) * (1.0 / 255.0);
}
/// The element's vertices as `foliage.rs`'s `coordinates` lays them: the
/// surface coordinate, the sheet, the pivot and the face, thirteen floats a
/// vertex. The vertex stage is fed the same buffer.
@group(3) @binding(6) var<storage, read> sheets: array<f32>;

fn forest_material(id: u32) -> ForestMaterialGpu {
    return materials[min(id, arrayLength(&materials) - 1u)];
}

/// A packed leaf decoded in its tree's own frame, on the way from its parent
/// group while the group splits: exactly the parent at `split` 0, exactly
/// itself at 1.
struct ForestLeaf {
    seat: vec3f,
    rot: mat3x3f,
    scale: f32,
    sky: f32,
    withered: f32,
    seed: u32,
    parent_seed: u32,
    split: f32,
    // Whether it takes its parent's looks too: the one child that stands
    // where the parent stood.
    anchored: bool,
    mirrored: u32,
};

fn forest_leaf(item: PackedLeaf, tree: ForestTreeGpu, tree_id: u32) -> ForestLeaf {
    let id = item.node_id & 0x7FFFFFFFu;
    var words: vec3<u32>;
    var sky: f32;
    var mirrored: u32;
    if ((item.node_id & 0x80000000u) != 0u) {
        let c = clusters[min(id, arrayLength(&clusters) - 1u)];
        words = vec3<u32>(c.w0, c.w1, c.w2);
        sky = f32(c.sky_vis & 0xFFu) * (1.0 / 255.0);
        mirrored = (c.sky_vis >> 16u) & 1u;
    } else {
        let base = id * LEAF_WORDS;
        words = vec3<u32>(placements[base], placements[base + 1u], placements[base + 2u]);
        sky = forest_leaf_sky_vis(id);
        mirrored = select(0u, 1u, vary_ch(words.x ^ words.y ^ words.z, 5u).x < 0.5);
    }
    let detail = (item.tree_id & 0x80000000u) != 0u;
    let box_min = select(tree.base_min_scale.xyz, tree.box_min_overlap.xyz, detail);
    let box_ext = select(tree.base_ext_scale.xyz, tree.box_ext_prefix.xyz, detail);
    let seat = leaf_position(words, box_min, box_ext);
    let quat = leaf_quat(words.x);
    let scale = leaf_scale(words) * item.comp_scale;
    let withered = select(0.0, 1.0, leaf_withered(words));
    let seed = forest_leaf_seed(words, tree_id);
    let split = clamp(item.split_t, 0.0, 1.0);
    let parent_id = item.parent_id & 0x7FFFFFFFu;
    if (parent_id == 0x7FFFFFFFu || split >= 1.0) {
        return ForestLeaf(seat, leaf_quat_mat(quat), scale, sky, withered, seed, seed, split, false, mirrored);
    }

    let parent = clusters[min(parent_id, arrayLength(&clusters) - 1u)];
    let p_words = vec3<u32>(parent.w0, parent.w1, parent.w2);
    let p_quat = leaf_quat(p_words.x);
    let q_mix = mix(p_quat, select(quat, -quat, dot(p_quat, quat) < 0.0), split);
    let q_len = length(q_mix);
    let rot = leaf_quat_mat(select(quat, q_mix / q_len, q_len > 1e-6));
    let at = mix(leaf_position(p_words, box_min, box_ext), seat, split);
    if ((item.parent_id & 0x80000000u) == 0u) {
        return ForestLeaf(at, rot, scale * split, sky, withered, seed, seed, split, false, mirrored);
    }
    let p_scale = leaf_scale(p_words) * item.comp_scale;
    let p_sky = f32(parent.sky_vis & 0xFFu) * (1.0 / 255.0);
    return ForestLeaf(at, rot,
        sqrt(max(mix(p_scale * p_scale, scale * scale, split * split), 0.0)),
        mix(p_sky, sky, split),
        mix(select(0.0, 1.0, leaf_withered(p_words)), withered, split),
        seed, forest_leaf_seed(p_words, tree_id), split, true, mirrored);
}

/// Channel `ch` of the seed of the blade that `sheet` and `pivot` describe.
fn forest_seed(leaf: ForestLeaf, sheet: vec4f, pivot: vec4f, ch: u32) -> vec2f {
    var own = vary_ch(leaf.seed, ch);
    if (leaf.anchored) {
        own = mix(vary_ch(leaf.parent_seed, ch), own, leaf.split);
    }
    return blade_seed(sheet, pivot, own, ch);
}

fn forest_leaf_tint(leaf: ForestLeaf, mat: ForestMaterialGpu) -> f32 {
    return leaf_tint(mat.phenology, leaf.sky, leaf.rot[0].x) * (1.0 - leaf.withered);
}

fn forest_chirality(leaf: ForestLeaf, tree_id: u32, mat: ForestMaterialGpu) -> f32 {
    let side = select(0.75, 0.25, (leaf.mirrored ^ (tree_id & 1u)) != 0u);
    return select(1.0, leaf_chirality(side, mat.bark_height.z), !is_clay());
}

/// What says which samples of a pixel a blade takes. Looked up first: most
/// of what a pixel is offered ends there.
struct Blade {
    seed_edge: vec2f,
    // Of a shaft, and of a blade a coarser level draws, its marker.
    mark: f32,
    mat_id: u32,
    // Which samples of a pixel it takes first.
    key: u32,
};

/// The rest of what one blade has over all its fragments.
struct Unit {
    seed_shape: vec2f,
    seed_col: vec2f,
    // The colour its bough shares.
    cohort: vec2f,
    // Away from the crown's middle, in the world.
    outward: vec3f,
    crown_depth: f32,
    // The share of the sky the crown over it lets through.
    overhead: f32,
    volumetric: bool,
    tint: f32,
    withered: f32,
    // How far up its spray it stands.
    along: f32,
    span: f32,
    // Minus one where the leaf is mirrored.
    chirality: f32,
    // How much of its own form is left on the way to a coarser level.
    keep: f32,
    // How warm its tree's green is.
    warmth: f32,
};

fn sheet_of(vertex: u32) -> vec4f {
    let row = vertex * 13u + 2u;
    return vec4f(sheets[row], sheets[row + 1u], sheets[row + 2u], sheets[row + 3u]);
}

fn pivot_of(vertex: u32) -> vec4f {
    let row = vertex * 13u + 6u;
    return vec4f(sheets[row], sheets[row + 1u], sheets[row + 2u], sheets[row + 3u]);
}

/// The blade that `at` names: its leaf's place in `packed`, and the vertex
/// whose sheet it stands on.
fn blade_of(at: vec2<u32>) -> Blade {
    let item = packed[at.x];
    let tree_id = item.tree_id & 0x7fffffffu;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    let leaf = forest_leaf(item, tree, tree_id);
    let sheet = sheet_of(at.y);
    let pivot = pivot_of(at.y);
    return Blade(forest_seed(leaf, sheet, pivot, 4u), select(0.0, sheet.w, abs(sheet.w) >= 1024.0),
        u32(tree.sin_cos_mat_h.z + 0.5), forest_blade_key(leaf, sheet, pivot));
}

fn unit_of(at: vec2<u32>) -> Unit {
    let item = packed[at.x];
    let tree_id = item.tree_id & 0x7fffffffu;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    let mat = forest_material(u32(tree.sin_cos_mat_h.z + 0.5));
    let leaf = forest_leaf(item, tree, tree_id);
    let sheet = sheet_of(at.y);
    let pivot = pivot_of(at.y);

    var crown_depth = 0.0;
    var outward = vec3f(0.0);
    var overhead = 1.0;
    let crown_flags = u32(tree.crown_min_valid.w + 0.5);
    let has_crown = (crown_flags & 1u) != 0u;
    let volumetric = (crown_flags & 2u) != 0u;
    let centre = 0.5 * (tree.crown_min_valid.xyz + tree.crown_max_phase.xyz);
    let radii = max(0.5 * (tree.crown_max_phase.xyz - tree.crown_min_valid.xyz), vec3f(1e-4));
    if (has_crown) {
        outward = crown_outward(leaf.seat, centre, radii);
        if (fell_cut(tree.fell)) {
            outward = fell_direction(outward, tree.fell);
        }
        outward = forest_rotate_y(outward, tree.sin_cos_mat_h.x, tree.sin_cos_mat_h.y);
    }
    if (volumetric) {
        crown_depth = 1.0 - leaf.sky;
        if (mat.crown_shade.x > 0.0) {
            overhead = crown_sky_occlusion(leaf.sky, mat.crown_shade.x);
        }
    } else if (has_crown) {
        crown_depth = 1.0 - clamp(length((leaf.seat - centre) / radii), 0.0, 1.0);
        if (mat.crown_shade.x > 0.0) {
            let chord = crown_chord(leaf.seat, vec3f(0.0, 1.0, 0.0), centre, radii);
            overhead = through_crown(chord, mat.crown_shade.x);
        }
    }

    let hue = mat.leaf_variation;
    let cohort = leaf_cohort_shift(item.limb_morph & 0xFFFFu, tree.wind_meta.y > 0.0, leaf.seat,
        abs(hue.y - hue.x) + abs(hue.w - hue.z), mat.bark_height.w);
    var unit: Unit;
    unit.seed_shape = forest_seed(leaf, sheet, pivot, 0u);
    unit.seed_col = forest_seed(leaf, sheet, pivot, 3u);
    unit.cohort = cohort;
    unit.outward = outward;
    unit.crown_depth = crown_depth;
    unit.overhead = overhead;
    unit.volumetric = volumetric;
    unit.tint = forest_leaf_tint(leaf, mat);
    unit.withered = leaf.withered;
    unit.along = pivot.w;
    unit.span = length(sheet.xyz);
    unit.chirality = forest_chirality(leaf, tree_id, mat);
    unit.keep = 1.0 - f32(item.limb_morph >> 16u) * (1.0 / 65535.0);
    unit.warmth = (tree.crown_max_phase.w - 0.5) * min(0.32, hue.w - hue.z) * (1.0 - leaf.withered);
    return unit;
}
// Batched Mid/Far forest foliage pass: reads packed (placement_id, tree_id)
// pairs against shared FoliageArena placements and deduplicated element geometry,
// applying area-preserving enlargement, 1-cantilever trunk sway, canopy shading,
// transmission, leaf variation, shadow map, and aerial perspective.

override single_sample: bool = false;

/// What a vertex hands the fragments of its triangle: what varies over a leaf,
/// and the leaf's name. Tens of millions of corners a frame make what each
/// carries most of what the leaves cost, so a fragment looks the rest up
/// (`unit_of`) and finds where it stands from the camera (`seen_at`).
struct Varying {
    // INSPECT @location(5) inspection: vec3f,
    @builtin(position) @invariant clip: vec4<f32>,
    // Read inside the leaf: at the centre of a pixel a thin leaf only touches,
    // it would point past its edge.
    @location(0) @interpolate(perspective, centroid) normal: vec3<f32>,
    // Undisplaced unscaled element-mesh position (metres).
    @location(1) mesh_pos: vec3<f32>,
    @location(2) coord: vec2<f32>,
    /// Offset from the midrib, `leaf_lateral`.
    @location(3) lateral: f32,
    /// Its place in `packed`, and one vertex of its own in `sheets`.
    @location(4) @interpolate(flat) unit: vec2<u32>,
};

fn forest_rotate_y(v: vec3<f32>, s: f32, c: f32) -> vec3<f32> {
    return vec3<f32>(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
}

fn forest_haze(world: vec3<f32>, radiance: vec3<f32>) -> vec3<f32> {
    return aerial_haze(world, radiance);
}

/// How large the finer shape and the coarser one that takes its place are
/// drawn, `t` of the way over. Both stand in the same place and hide each
/// other, so each stays larger than half the area would make it; together
/// they cover what either does alone. `handed_over` in morph.rs is the same.
fn handed_over(t: f32) -> vec2f {
    if (t >= 1.0 - 1e-6) { return vec2f(0.0, 1.0); }
    let turn = t * 1.57079632679;
    return sqrt(max(vec2f(cos(turn), sin(turn)), vec2f(0.0)));
}

@vertex
fn vertex(
    @builtin(instance_index) instance: u32,
    @builtin(vertex_index) vertex_idx: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) template_uv: vec2<f32>,
    @location(3) sheet: vec4f,
    @location(4) pivot: vec4f,
    @location(5) face: vec3f,
) -> Varying {
    let item = packed[draw_slot.x + instance];
    let detail = (item.tree_id & 0x80000000u) != 0u;
    let tree_id = item.tree_id & 0x7fffffffu;
    let tree = trees[min(tree_id, arrayLength(&trees) - 1u)];
    let mat_id = u32(tree.sin_cos_mat_h.z + 0.5);

    // 1. Continuous ElementBucket vertex geomorphing (`lod_morph in [0, 1]`):
    //    - Nested levels (`mt.pos.w == 0`): linear collapse onto coarse section vertices.
    //    - Disjoint levels (`draw_slot.w != 0`, e.g. coarse envelope vs needle spray):
    //      one shrinks as the other grows (`handed_over`), with
    //      exact discrete triangle sets at both `lod_morph = 0` and `lod_morph = 1`.
    let lod_morph = f32((item.limb_morph >> 16u) & 0xFFFFu) * (1.0 / 65535.0);
    var mesh_pos = position;
    var mesh_nrm = normal;
    var mesh_uv = template_uv;
    if (draw_slot.y > 0u && (lod_morph > 0.0 || draw_slot.w != 0u)) {
        let m_idx = min(draw_slot.y * draw_slot.z + vertex_idx, arrayLength(&morph_targets) - 1u);
        let mt = morph_targets[m_idx];
        if (mt.pos.w > 0.5) {
            let s = handed_over(lod_morph).y;
            mesh_pos = mix(mt.pos.xyz, position, s);
        } else if (mt.pos.w < -0.5) {
            let s = handed_over(lod_morph).x;
            mesh_pos = mix(mt.pos.xyz, position, s);
        } else if (lod_morph > 0.0) {
            mesh_pos = mix(position, mt.pos.xyz, lod_morph);
            let blended_nrm = mix(normal, mt.nrm.xyz, lod_morph);
            let n_len = length(blended_nrm);
            mesh_nrm = select(normal, blended_nrm / n_len, n_len > 1e-6);
            mesh_uv.y += mt.nrm.w * lod_morph;
        }
    }

    // 2. The leaf or cluster, part-way from its parent while a group splits.
    let leaf = forest_leaf(item, tree, tree_id);
    let own_sky_vis = leaf.sky;
    let local_seat = leaf.seat;
    let rot = leaf.rot;
    let eff_scale = leaf.scale;

    let sin_y = tree.sin_cos_mat_h.x;
    let cos_y = tree.sin_cos_mat_h.y;
    let mat = materials[min(mat_id, arrayLength(&materials) - 1u)];

    let tint = forest_leaf_tint(leaf, mat);
    let fold = max(-tint, 0.0) + smoothstep(0.62, 1.0, tint);
    let coord = sheet_coord(mesh_uv, sheet, mat.bark_height.z);
    let seed_shape = forest_seed(leaf, sheet, pivot, 0u);
    var expanded = mesh_pos;
    var curl_pos = mesh_pos;
    var curl_nrm = mesh_nrm;
    let chir = forest_chirality(leaf, tree_id, mat);
    let lod_keep = 1.0 - lod_morph;
    if (!is_clay() && coord.x > 0.0 && lod_keep > 0.001) {
        let delta = leaf_offset(sheet, curl_nrm, coord.x, seed_shape, mat.bark_height.z) * lod_keep;
        expanded += delta;
        curl_pos = expanded;
        let curl = leaf_surface_curl(coord, seed_shape, mat.leaf_detail.x, mat.bark_height.z, length(sheet.xyz), fold,
            vec2f(leaf_half_width(sheet, coord.y), 0.0));
        curl_pos += sheet_face(face, curl_nrm) * (curl.x * lod_keep);
        if (sheet.w < 1024.0) {
            let spray_up = vec3f(rot[0].y, rot[1].y, rot[2].y);
            var q = leaf_blade_pose(
                sheet,
                forest_seed(leaf, sheet, pivot, 1u),
                forest_seed(leaf, sheet, pivot, 2u),
                own_sky_vis,
                mat.leaf_detail.x,
                mat.bark_height.z,
                mat.leaf_pose.x,
                mat.leaf_pose.y,
                spray_up,
                chir,
            );
            let q_id = vec4f(0.0, 0.0, 0.0, 1.0);
            let q_a = select(q, -q, q.w < 0.0);
            q = normalize(mix(q_id, q_a, lod_keep));
            curl_pos = pivot.xyz + leaf_qrot(q, curl_pos - pivot.xyz);
            expanded = pivot.xyz + leaf_qrot(q, expanded - pivot.xyz);
            curl_nrm = leaf_qrot(q, curl_nrm);
        }
    }
    curl_pos.x *= chir;
    expanded.x *= chir;
    curl_nrm.x *= chir;

    var local_pos = local_seat + rot * (curl_pos * eff_scale);
    var local_nrm = rot * curl_nrm;

    // INSPECT let rest = local_pos;
    // Every leaf of a felled tree turns with it and sways no more.
    let felled = fell_cut(tree.fell);
    if (felled) {
        local_pos = fell_point(local_pos, tree.fell);
        local_nrm = fell_direction(local_nrm, tree.fell);
    } else if (wind_domain.z > 0.0 || tree.wind_meta.y > 0.0 || u.wind.z > 0.0) {
        let xform = forest_wind(local_seat, vec4f(tree.pos_yaw.xz, tree.sin_cos_mat_h.xy),
            tree.sin_cos_mat_h.w, tree.wind_sway.xyw, tree.wind_meta.xyz,
            item.limb_morph & 0xFFFFu, select(BASE_OWNER, DETAIL_OWNER, detail), true);
        var q_hinge = leaf_hinge_quat(local_seat, leaf.seed, u.wind.w, xform.gust, 0.35);
        if (leaf.anchored) {
            let q_hp = leaf_hinge_quat(local_seat, leaf.parent_seed, u.wind.w, xform.gust, 0.35);
            let q_ha = select(q_hinge, -q_hinge, dot(q_hp, q_hinge) < 0.0);
            let q_hm = mix(q_hp, q_ha, leaf.split);
            let q_hl = length(q_hm);
            q_hinge = select(q_hinge, q_hm / q_hl, q_hl > 1e-6);
        }
        let h_pos = qrot(q_hinge, curl_pos * eff_scale);
        let h_nrm = qrot(q_hinge, curl_nrm);
        local_pos = local_seat + rot * h_pos;
        local_nrm = rot * h_nrm;
        local_pos = xform.pos + qrot(xform.rot, local_pos - local_seat);
        local_nrm = qrot(xform.rot, local_nrm);
    }

    let world_pos = forest_rotate_y(local_pos, sin_y, cos_y) + tree.pos_yaw.xyz;
    let world_nrm = forest_rotate_y(local_nrm, sin_y, cos_y);

    var out: Varying;
    out.clip = u.view_projection * vec4<f32>(world_pos, 1.0);
    out.normal = world_nrm;
    out.mesh_pos = expanded;
    out.coord = coord;
    out.lateral = leaf_lateral(sheet, coord.y);
    out.unit = vec2<u32>(draw_slot.x + instance, vertex_idx);
    // INSPECT var cluster = 0u;
    // INSPECT if ((item.node_id & 0x80000000u) != 0u) { cluster = (clusters[item.node_id & 0x7FFFFFFFu].sky_vis >> 8u) & 0xFFu; }
    // INSPECT out.inspection = inspect_leaf(u32(tree.crown_min_valid.w) >> 2u, draw_slot.y, cluster, select(distance(rest, local_pos), 0.0, felled));
    return out;
}

/// Where a blade's outline cuts this pixel, and how much of it that leaves.
struct Cut {
    uv: vec2f,
    layer: i32,
    surface: vec4f,
    field: f32,
    alpha: f32,
}

fn leaf_cut(coord: vec2f, blade: Blade, mat: ForestMaterialGpu) -> Cut {
    // How much the margin varies: not a shaft's, and not in clay.
    let ragged = select(mat.bark_height.z, 0.0, blade.mark >= 1024.0 || is_clay());
    let wcoord = leaf_sdf_warp_coord(coord, blade.seed_edge, ragged);
    let uv = vec2f(wcoord.x, 0.5 + 0.5 * wcoord.y);
    let layer = i32(mat.atlas_layers.y);
    let surface = textureSample(leaf_atlas_b, leaf_clamp, uv, layer);
    let field = leaf_edge_cut(wcoord, surface.z, blade.seed_edge, ragged, mat.phenology.x);
    return Cut(uv, layer, surface, field, leaf_alpha(field, wcoord, false));
}

/// The same coverage as the lit stage, and no colour.
@fragment
fn depth_only(in: Varying) -> LeafPixel {
    let blade = blade_of(in.unit);
    let alpha = leaf_cut(in.coord, blade, forest_material(blade.mat_id)).alpha;
    if (single_sample && !leaf_takes(alpha, blade.key)) { discard; }
    return leaf_pixel(blade, vec4f(0.0, 0.0, 0.0, alpha));
}

fn shade_forest_foliage(in: Varying, blade: Blade, front_raw: bool) -> vec4<f32> {
    let world = seen_at(in.clip);
    let pixel = fwidth(in.coord);
    let eye = normalize(u.eye.xyz - world);
    let dpdx_w = dpdx(world);
    let dpdy_w = dpdy(world);
    let dpdx_m = dpdx(in.mesh_pos);
    let dpdy_m = dpdy(in.mesh_pos);
    let dpdx_c = dpdx(in.coord);
    let dpdy_c = dpdy(in.coord);
    let d_lateral = vec2f(dpdx(in.lateral), dpdy(in.lateral));
    let mat = forest_material(blade.mat_id);
    let cut = leaf_cut(in.coord, blade, mat);
    let shape = textureSample(leaf_atlas_a, leaf_clamp, cut.uv, cut.layer);
    let surface = cut.surface;
    let alpha = cut.alpha;
    let width = max(pixel.x, pixel.y);
    let margin = leaf_margin_seen(leaf_margin(cut.field, mat.margin.w), mat.leaf_colour_detail.y, width);
    if (single_sample && !leaf_takes(alpha, blade.key)) { discard; }
    // INSPECT if (u.ray_forward.w > 0.0) { return vec4f(in.inspection, alpha); }
    // Under 4x MSAA, a leaf that takes none of the pixel's samples: skip
    // screen-space occlusion, 14-tap PCSS shadows, IBL, and PBR shading.
    if (!single_sample && leaf_samples(alpha, blade.key) == 0u) { return vec4<f32>(0.0); }
    let unit = unit_of(in.unit);
    let toward = front_raw != (unit.chirality < 0.0);
    let geometric = normalize(select(-in.normal, in.normal, toward));
    let front = leaf_front(blade.mark, toward);
    if (is_clay()) {
        return vec4<f32>(u.clay.rgb * clay_light(geometric),alpha);
    }

    let sun = u.sun_direction.xyz;
    // A transmitting sheet receives sunlight on the sunward side, even
    // when the eye sees the other face. Bias into light, never into itself.
    let subpixel = leaf_filter(width, surface.w);
    let ss = leaf_occlusion(in.clip.xy, world, subpixel);
    let sun_dot = dot(geometric, sun);
    let receiver = select(-geometric, geometric, sun_dot >= 0.0) * max(abs(sun_dot), 0.35);
    let incident = u.sun.rgb * min(forest_sunlight(world, receiver, in.clip.xy), ss.y);

    // The anchor inherits the parent's colour continuously during a split.
    let face = leaf_face(mat.leaf_front.rgb, mat.leaf_back.rgb, mat.leaf_dead, front, unit.withered);
    let nv_geom = saturate(abs(dot(geometric, eye)));
    let atlas_blur = leaf_pleat_blur(subpixel, nv_geom);
    let progress = max(unit.tint, 0.0);
    let young = max(-unit.tint, 0.0);
    let dry = smoothstep(0.42, 0.92, progress);
    var curl_slope = vec2f(0.0);
    if (in.coord.x > 0.0 && unit.keep > 0.001) {
        curl_slope = leaf_surface_curl_slopes(
            in.coord,
            unit.seed_shape,
            mat.leaf_detail.x,
            mat.bark_height.z,
            unit.span, young + smoothstep(0.62, 1.0, progress),
            dpdx_m,
            dpdy_m,
            dpdx_c,
            dpdy_c,
            d_lateral,
        ) * ((1.0 - 0.5 * subpixel) * unit.keep);
    }
    let n = leaf_surface_normal(
        geometric,
        dpdx_w,
        dpdy_w,
        dpdx_c,
        dpdy_c,
        shape.xy,
        curl_slope,
        select(-1.0, 1.0, toward),
        atlas_blur,
    );
    let fields = leaf_detail_fields(surface);
    let modulation = leaf_modulation(shape.z, fields, mat.leaf_colour_detail.x);
    let seed_col = unit.seed_col;
    let seed_flush = leaf_flush_seed(seed_col, blade.seed_edge);
    let vitality = vec3<f32>(1.0) + vec3<f32>(1.55, 0.42, -0.85) * unit.warmth;
    let age = leaf_age(seed_col.x, mat.leaf_variation.zw);
    var pigment = leaf_pigment(front, face, shape.z, age, modulation - 1.0);
    pigment = leaf_flush(pigment, in.coord, seed_flush, 1.0 - unit.crown_depth, mat.bark_height.w * (1.0 - unit.withered));
    pigment = leaf_season(pigment, mat.leaf_dead.rgb, 1.0 - unit.crown_depth, mat.phenology.z, progress, young);
    // Light through the tissue meets the same pigments.
    let transmission = vec4f(leaf_season(mat.transmission.rgb, mat.leaf_dead.rgb, 1.0 - unit.crown_depth, mat.phenology.z, progress, young), mat.transmission.w);
    let var_active = smoothstep(0.0, 0.02, abs(mat.leaf_variation.y - mat.leaf_variation.x) + abs(mat.leaf_variation.w - mat.leaf_variation.z));
    let living_crown = (1.0 - unit.withered) * var_active;
    if (living_crown > 0.01) {
        let cluster_wave = 0.5 + 0.5 * sin(dot(world, vec3<f32>(0.9, 0.6, -0.75)));
        let stress_roll = fract(seed_col.x * 13.7 + seed_col.y * 7.3 + 0.18 * cluster_wave);
        let stressed = smoothstep(0.945, 0.992, stress_roll) * living_crown;
        if (stressed > 0.001) {
            let bronze = pigment * vec3<f32>(1.26, 1.06, 0.58);
            pigment = mix(pigment, bronze, 0.52 * stressed);
        }
    }
    var tissue_rough = leaf_roughness(mat.leaf_detail.y, shape.z, fields.x, surface.w, subpixel);
    tissue_rough = mix(tissue_rough, 0.93, dry);
    let surf_var = leaf_surface_variation(tissue_rough, 1.0 - unit.crown_depth, seed_flush, mat.bark_height.w * (1.0 - unit.withered));
    tissue_rough = surf_var.x;
    var coat = leaf_cuticle(front, mat.leaf_detail.z, tissue_rough, mat.canopy.w, 0.0, 0.0);
    if (leaf_felt_enabled && mat.leaf_detail.w > 0.0 && !front && in.coord.x > 0.0) {
        pigment = leaf_felt(pigment, mat.leaf_detail.w, nv_geom, fields.y, subpixel);
        coat = leaf_cuticle(false, mat.leaf_detail.z, tissue_rough, mat.canopy.w, mat.leaf_detail.w, fields.y * (1.0 - subpixel));
    }
    let varied = leaf_blade_color(
        pigment,
        seed_col,
        mat.leaf_variation.xy,
        mat.leaf_variation.zw,
        unit.along,
        unit.cohort,
        mat.bark_height.w,
        unit.withered,
    );
    let colour = leaf_colour(varied * vitality, modulation, margin * mat.margin.rgb);

    let lit = canopy_normal(n, unit.outward, canopy_normal_weight(mat.canopy.x, subpixel));
    let shade = leaf_shade(1.0 - unit.crown_depth, unit.overhead, vec2f(mat.bark_extra.y, mat.leaf_front.w),
        select(0.0, mat.crown_shade.x, unit.volumetric));
    let exposed = shade.exposed;
    let direct = incident * wrapped(dot(lit,sun), mat.canopy.y);
    let sky_mean = 0.5*(u.sky_zenith.rgb + u.sky_horizon.rgb) * shade.ambient;
    let sun_ground = u.sun.rgb * max(sun.y, 0.0);
    let bounce_tint = leaf_bounce(mat.leaf_front.rgb, mat.canopy.y, LEAF_TISSUE);
    let light = leaf_light(sky_mean, u.ground_colour.rgb, bounce_tint, shade.interior, exposed, sun_ground);
    let shaded = leaf_open_light(shade, light, ibl_diffuse(lit), u.sky_horizon.rgb, lit.y, mat.canopy.y, shape.w) * ss.x
        + leaf_neighbours(shade, sky_mean, bounce_tint, transmission.rgb) * mix(0.55, 1.0, ss.x);
    let behind = mix(light.above,light.below,0.5 + 0.5*lit.y);
    let transmittance = leaf_optical_transmittance(transmission, shape.w, in.coord.x, false, unit.withered) * (1.0 - 0.72 * dry) * surf_var.y;
    let through = leaf_scatter(n,eye,sun,incident,behind,transmittance,mat.canopy.z);

    let rough = coat.y;
    let polish = mat.leaf_colour_detail.w;
    let mirrors = LeafMirrors(mat.leaf_reflection, coat.x, mat.leaf_colour_detail.z,
        sqrt(mix(polish*polish,1.0,subpixel)), coat.z);
    let mirror = reflect(-eye,n);
    // Waxy leaf cuticles reflect the real directional physical Sky IBL cubemap,
    // attenuated cleanly at grazing angles on rough surfaces to prevent blue sky striping.
    let env_g = 1.0 - saturate(abs(dot(n, eye)));
    let env_atten = 1.0 - 0.80 * rough * env_g * env_g;
    let environment = ibl_specular(mirror, rough) * (leaf_reflected_share(shade) * ss.x * env_atten);
    var underside = vec3f(0.0);
    if (!front && mirrors.back.w > 0.0) {
        underside = valley_env_radiance(mirror,mirrors.polish)*light.exposed;
    }
    let grazing_geom = 1.0 - nv_geom;
    let refl_filter = clamp(max(subpixel, 0.78 * rough * grazing_geom * grazing_geom), 0.0, 1.0);
    let diffuse = leaf_fill(sky_mean, 1.0, sun_ground, u.ground_colour.rgb, bounce_tint, exposed, colour, coat.x);
    var radiance = leaf_reflected(n,eye,sun,incident,direct,colour,shaded,through,
        environment,underside,mirrors,front,margin,rough,refl_filter) + diffuse;
    return vec4<f32>(tone(forest_haze(world, max(radiance, vec3<f32>(0.0)))), alpha);
}

fn leaf_pixel(blade: Blade, colour: vec4f) -> LeafPixel {
    return LeafPixel(colour, select(leaf_samples(colour.a, blade.key), 1u, single_sample));
}

@fragment
fn fragment(in: Varying, @builtin(front_facing) front: bool) -> LeafPixel {
    let blade = blade_of(in.unit);
    return leaf_pixel(blade, shade_forest_foliage(in, blade, front));
}

@fragment
fn fragment_fade(in: Varying, @builtin(front_facing) front: bool) -> LeafPixel {
    let blade = blade_of(in.unit);
    let out = leaf_pixel(blade, shade_forest_foliage(in, blade, front));
    let tree = trees[min(packed[in.unit.x].tree_id & 0x7fffffffu, arrayLength(&trees) - 1u)];
    if (mid_fade_discard(in.clip, tree.pos_yaw.w)) {
        discard;
    }
    return out;
}

fn forest_blade_key(leaf: ForestLeaf, sheet: vec4f, pivot: vec4f) -> u32 {
    let own = select(leaf.seed, leaf.parent_seed, leaf.split < 0.5);
    let s = bitcast<vec3<u32>>(sheet.xyz) * vec3<u32>(73856093u, 19349663u, 83492791u);
    let p = bitcast<vec3<u32>>(pivot.xyz) * vec3<u32>(1664525u, 1013904223u, 2654435761u);
    return own ^ s.x ^ s.y ^ s.z ^ p.x ^ p.y ^ p.z;
}

