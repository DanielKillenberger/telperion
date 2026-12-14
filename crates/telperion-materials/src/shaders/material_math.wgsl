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
    return bark_relief(radius, ridge)
        * smoothstep(0.0, 0.02, ridge)
        * (0.003 + 0.031 * furrow);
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

fn bark_coords(circle: vec2f, along: f32, radius: f32) -> vec4f {
    let arc = circle * radius;
    let drift = bark_noise2(vec2f(dot(arc, vec2f(5.1, 3.7)), along * 2.3)) - 0.5;
    let around = arc / 0.36 + 0.114 * drift;
    let run = along / 0.48 + 0.19 * drift;
    return vec4f(
        around.x,
        run + 0.32 * arc.y,
        around.y + 0.37,
        run - 0.32 * arc.x + 0.57,
    );
}

// Smooth C-infinity anatomical bark-flow swirl around healed knots & branch-collar
// whorls: gently deflects & compresses bark ridges along mature stems with zero
// cell-boundary or derivative jumps. Strictly zero when `flow == 0` or on thin shoots.
fn bark_coords_collar(circle: vec2f, along: f32, radius: f32, flow: f32) -> vec4f {
    var uv = bark_coords(circle, along, radius);
    let warp = clamp(flow, 0.0, 1.0) * smoothstep(0.035, 0.12, radius);
    if (warp > 0.001) {
        let arc = circle * radius;
        let phase_a = dot(arc, vec2f(3.4, -2.6)) + along * 1.9;
        let phase_b = dot(arc, vec2f(2.1, 3.1)) - along * 1.35;
        let site = smoothstep(0.35, 0.95, sin(phase_b) * sin(phase_a * 0.65 + 1.1));
        let deflect = 0.075 * warp * site * cos(phase_a);
        let compress = -0.055 * warp * site * sin(phase_b);
        uv += vec4f(deflect, compress, -deflect, compress);
    }
    return uv;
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

fn cork(uv: vec2f, cell: f32, width: vec2f) -> vec3f {
    let scale = vec2f(0.36, 0.48) / cell;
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
fn bark_micro_fibre(uv: vec2f, width: vec2f, pixel: f32, ridged: f32, papery: f32) -> vec3f {
    let orient = ridged * (1.0 - 0.92 * papery);
    let pitch_a = mix(vec2f(42.0, 290.0), vec2f(225.0, 38.0), orient);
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
    let pitch_b = mix(vec2f(175.0, 620.0), vec2f(620.0, 230.0), orient);
    let box_b = width * pitch_b;
    let keep_b = bark_pass(0.95 * max(box_b.x, box_b.y)) * (1.0 - smoothstep(0.00035, 0.0014, pixel));
    if (keep_b > 0.0) {
        let f_b = cork_filtered(uv * pitch_b + vec2f(7.3, 13.1), box_b);
        out_v += keep_b * vec3f(2.15 * (f_b.x - 0.5), 1.15 * f_b.y, 0.82 * f_b.z);
    }
    let pitch_c = mix(vec2f(460.0, 1420.0), vec2f(1480.0, 520.0), orient);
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

fn bark_rosette_chart(p_uv: vec2f, w_uv: vec2f, fleck: f32) -> f32 {
    let cells = vec2f(11.0, 14.0);
    let foot = max(w_uv.x * cells.x, w_uv.y * cells.y);
    let keep = bark_pass(foot * 1.15);
    let mean_cover = 0.038;
    if (keep <= 0.0) {
        return mean_cover;
    }
    let p = p_uv * cells;
    let id = floor(p);
    let present = smoothstep(0.72, 0.84, bark_hash(id + vec2f(89.2, 23.4)));
    if (present <= 0.0) {
        return mix(mean_cover, 0.0, keep);
    }
    let h1 = bark_hash(id + vec2f(17.3, 41.9));
    let h2 = bark_hash(id + vec2f(53.1, 11.7));
    let delta = p - id - 0.5 - 0.16 * (vec2f(h1, h2) - 0.5);
    let d2 = dot(delta, delta);
    if (d2 > 0.155) {
        return mix(mean_cover, 0.0, keep);
    }
    let d = sqrt(d2);
    let ang = atan2(delta.y, delta.x);
    let phase = h1 * 6.2831853;
    let lobes = 1.0
        + 0.18 * cos(5.0 * ang + phase)
        + 0.12 * sin(9.0 * ang - phase)
        + 0.10 * clamp(fleck, -0.5, 0.5);
    let r_lim = (0.15 + 0.12 * h2) * lobes;
    let aa = max(foot * 0.95, r_lim * 0.24);
    let body = 1.0 - smoothstep(r_lim - aa, r_lim + 0.40 * aa, d);
    let rim = smoothstep(r_lim * 0.55, r_lim * 0.86, d) * body;
    let crust = body * (0.72 + 0.35 * rim + 0.22 * clamp(fleck, -0.4, 0.4));
    return mix(mean_cover, saturate(crust) * present, keep);
}

fn bark_rosette_patina(uv: vec4f, blend: f32, width: vec4f, fleck: f32) -> f32 {
    var r = 0.0;
    if (blend < 1.0) {
        r = bark_rosette_chart(uv.xy, width.xy, fleck);
    }
    if (blend > 0.0) {
        r = mix(r, bark_rosette_chart(uv.zw, width.zw, fleck), blend);
    }
    return r;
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

// Girth-gated 3D trunk silhouette ridge displacement in metres along outward normal.
// Strictly 0.0 on all attachment-bearing twigs (`radius <= max(ridge, 0.025)`),
// smooth/papery bark (`|h| <= 0.035`), and past 2.35 m viewing distance.
fn bark_displacement_offset(h: f32, radius: f32, ridge: f32, furrow: f32, dist: f32) -> f32 {
    if (radius <= max(ridge, 0.025) || ridge <= 0.004 || furrow <= 0.14) {
        return 0.0;
    }
    let near = (1.0 - smoothstep(1.65, 2.35, dist)) * smoothstep(0.08, 0.24, dist);
    if (near <= 0.0) {
        return 0.0;
    }
    let twig_clear = smoothstep(0.025, 0.065, radius);
    let furrow_gate = smoothstep(0.14, 0.42, furrow);
    let relief = bark_relief(radius, ridge) * twig_clear * furrow_gate;
    if (relief <= 0.0) {
        return 0.0;
    }
    let plate_signal = smoothstep(0.035, 0.11, abs(h));
    if (plate_signal <= 0.0) {
        return 0.0;
    }
    let proud = max(h + 0.12 * plate_signal, 0.0) * plate_signal;
    let girth = clamp(radius / 0.14, 0.35, 1.25);
    let amp = relief * near * girth * (0.012 + 0.016 * furrow);
    return proud * amp;
}

// Canonical POM tangent-space UV ray span and linear intersection refinement.
fn bark_pom_fade(dist: f32, pixel: f32, radius: f32, ridge: f32, facing: f32) -> f32 {
    let extent = min(ridge, 0.035) * smoothstep(0.015, 0.11, radius);
    let proximity = 1.0 - smoothstep(3.0, 8.0, dist);
    return proximity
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
        saturate(1.30 * field),
        smoothstep(0.012, 0.05, max(coord_fw.x, 0.5 * coord_fw.y)),
    );
}

fn leaf_margin_eval(field: f32, field_fw: f32, width: f32) -> f32 {
    let edge = 0.5 + 0.5 * width / (width + 0.025);
    let aa = max(field_fw, 0.002);
    return (1.0 - smoothstep(edge - aa, edge + aa, field)) * min(1.0, 1024.0 * width);
}

fn leaf_pigment(face: vec3f, relief: f32, age: f32, mottle: f32) -> vec3f {
    let warm = vec3f(1.0, 0.78, 0.32);
    let pigment = face * (1.0 + vec3f(0.75, 0.12, -0.36) * (age + 0.45 * mottle));
    return mix(pigment, warm * (0.08 + max(face.g, face.r)), 0.52 * relief);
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

// Slab refraction (index 1.44) + Henyey-Greenstein forward phase (g = 0.45).
fn transmitted(
    normal: vec3f,
    to_eye: vec3f,
    to_sun: vec3f,
    tint: vec3f,
    strength: f32,
    thickness: f32,
    visibility: f32,
) -> vec3f {
    let back = max(dot(-normal, to_sun), 0.0);
    let exit = saturate(abs(dot(normal, to_eye)));
    let path = inverseSqrt(1.0 - (1.0 - back * back) / 2.0736);
    let out_path = inverseSqrt(1.0 - (1.0 - exit * exit) / 2.0736);
    let forward = normalize(-to_sun + normal * (0.44 * (1.0 - back)));
    let ratio = 0.3025 / (1.2025 - 0.9 * dot(to_eye, forward));
    let edge = 1.0 - exit;
    let escape = 1.0 - edge * edge * edge * edge * edge;
    let beam = strength * exp(-0.5 * thickness * (path + out_path)) * visibility * back;
    return tint * (beam * escape * ratio * sqrt(ratio));
}

fn leaf_thickness_depth(relief_depth: vec2f) -> f32 {
    return relief_depth.y / max(1.0 - relief_depth.y, 0.001) * (1.0 + relief_depth.x);
}

fn leaf_transmission_tint(row: vec4f, relief_depth: vec2f, depth: f32) -> vec3f {
    let green = saturate(row.g - 0.5 * (row.r + row.b));
    let absorption = green * saturate(depth) * (0.4 + 0.6 * relief_depth.x);
    return row.rgb * (1.0 - absorption * vec3f(0.58, 0.0, 0.84));
}

// Physical leaf transmittance albedo for deferred PBR two-sided foliage (e.g. UE5
// MSM_TwoSidedFoliage SubsurfaceColor), sharing the canonical thickness, chlorophyll
// absorption, diffuse transmission, and shell warmth law without pre-multiplying dot(-n, sun).
fn leaf_transmittance_albedo(
    row: vec4f,
    relief_depth: vec2f,
    diffuse: f32,
    shell: f32,
) -> vec3f {
    let depth = leaf_thickness_depth(relief_depth);
    let tint = leaf_transmission_tint(row, relief_depth, depth);
    let green = saturate(row.g - 0.5 * (row.r + row.b));
    let scatter = saturate(3.0 * green) * shell * (1.0 - 0.75 * relief_depth.x);
    let warm = 1.0 + vec3f(0.32, 0.09, -0.15) * shell + scatter * vec3f(0.65, 0.36, 0.04);
    let atten = exp(-0.24 * depth) * (0.85 + 0.35 * diffuse);
    return saturate(tint * row.w * atten * warm);
}

fn leaf_scatter(
    n: vec3f,
    eye: vec3f,
    sun: vec3f,
    incident: vec3f,
    behind: vec3f,
    row: vec4f,
    relief_depth: vec2f,
    diffuse: f32,
    shell: f32,
) -> vec3f {
    let depth = leaf_thickness_depth(relief_depth);
    let green = saturate(row.g - 0.5 * (row.r + row.b));
    let tint = leaf_transmission_tint(row, relief_depth, depth);
    var beam = vec3f(0.0);
    if (dot(n, sun) < 0.0 && diffuse < 1.0) {
        beam = transmitted(n, eye, sun, tint, row.w, depth, 1.0);
    }
    let broad = tint * (row.w * diffuse * exp(-depth));
    let leaf = saturate(3.0 * green) * shell;
    let scatter = leaf * (1.0 - 0.75 * relief_depth.x);
    let warm = 1.0 + vec3f(0.35, 0.08, -0.18) * shell + scatter * vec3f(1.65, 0.87, 0.08);
    return incident * warm * (beam * (1.0 - diffuse) + broad * max(dot(-n, sun), 0.0))
        + behind * broad * (1.0 + scatter * vec3f(0.85, 0.68, 0.04));
}

// Volumetric 3D canopy sky-visibility attenuation (PR #235).
fn volumetric_sky_occlusion(sky_vis: f32, strength: f32, scale: f32, floor_min: f32) -> f32 {
    let depth = clamp(1.0 - sky_vis, 0.0, 1.0);
    return max(1.0 - clamp(strength, 0.0, 1.0) * scale * depth, floor_min);
}
