//! CPU reference for the seed-dependent per-blade variation, petiole pose,
//! multi-scale color, surface optics, and SDF silhouette math in `material_math.wgsl`.
use telperion_core::math::Vec3;

fn fold(t: f32) -> f32 {
    (2. * (t - t.floor()) - 1.).abs()
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn vary(id: u32) -> [f32; 2] {
    crate::inputs::vary_u32(id)
}

pub fn vary_ch(id: u32, ch: u32) -> [f32; 2] {
    crate::inputs::vary_ch_u32(id, ch)
}

pub fn shaft_seed([x, y, z, _w]: [f32; 4], seed: [f32; 2]) -> [f32; 2] {
    if x * x + y * y + z * z <= 1e-14 {
        return seed;
    }
    [
        fold(seed[0] + (83. * x + 137. * y + 41. * z)),
        fold(seed[1] + (151. * x - 53. * y + 107. * z)),
    ]
}

pub fn blade_seed(frame: [f32; 4], pivot: [f32; 4], seed: [f32; 2], ch: u32) -> [f32; 2] {
    let [fx, fy, fz, _] = frame;
    if fx * fx + fy * fy + fz * fz <= 1e-14 {
        return seed;
    }
    let [px, py, pz, pw] = pivot;
    let c = ch as f32;
    let p1 = fx * (83. + 37. * c)
        + fy * (137. - 59. * c)
        + fz * (41. + 73. * c)
        + px * (67. - 43. * c)
        + py * (173. + 29. * c)
        + pz * (29. + 61. * c)
        + pw * (1.618_033_9 + 0.732_050_8 * c);
    let p2 = fx * (151. - 41. * c)
        + fy * (-53. + 83. * c)
        + fz * (107. - 37. * c)
        + px * (-97. + 53. * c)
        + py * (131. - 47. * c)
        + pz * (59. + 71. * c)
        + pw * (2.718_281_8 + 0.414_213_6 * c);
    [fold(seed[0] + p1), fold(seed[1] + p2)]
}

pub fn leaf_chirality(seed_u: f32, form_var: f32) -> f32 {
    if form_var > 0.0 && seed_u < 0.5 {
        -1.0
    } else {
        1.0
    }
}

fn qaxis(axis: [f32; 3], angle: f32) -> [f32; 4] {
    let (s, c) = (0.5 * angle).sin_cos();
    [axis[0] * s, axis[1] * s, axis[2] * s, c]
}

fn cross3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot3(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn qmul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let av = [a[0], a[1], a[2]];
    let bv = [b[0], b[1], b[2]];
    let c = cross3(av, bv);
    [
        a[3] * b[0] + b[3] * a[0] + c[0],
        a[3] * b[1] + b[3] * a[1] + c[1],
        a[3] * b[2] + b[3] * a[2] + c[2],
        a[3] * b[3] - dot3(av, bv),
    ]
}

pub fn leaf_qrot(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    let qv = [q[0], q[1], q[2]];
    let t0 = cross3(qv, v);
    let t = [2. * t0[0], 2. * t0[1], 2. * t0[2]];
    let c = cross3(qv, t);
    [
        v[0] + q[3] * t[0] + c[0],
        v[1] + q[3] * t[1] + c[1],
        v[2] + q[3] * t[2] + c[2],
    ]
}

pub fn leaf_flush_seed(seed_col: [f32; 2], seed_edge: [f32; 2]) -> [f32; 2] {
    [
        fold(seed_col[0] * 3.1 + seed_edge[1] * 5.7),
        fold(seed_col[1] * 4.3 + seed_edge[0] * 2.9),
    ]
}

#[allow(clippy::too_many_arguments)]
pub fn leaf_blade_pose(
    frame: [f32; 4],
    pose_a: [f32; 2],
    pose_b: [f32; 2],
    sky: f32,
    thickness: f32,
    form_var: f32,
    scatter: f32,
    petiole: f32,
    spray_up: [f32; 3],
    chir: f32,
) -> [f32; 4] {
    let span2 = frame[0] * frame[0] + frame[1] * frame[1] + frame[2] * frame[2];
    let flex = (1.0 - smoothstep(1.15, 2.20, thickness)) * form_var;
    if flex <= 0.001 || frame[3] >= 1024.0 || span2 <= 1e-14 {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let span = span2.sqrt();
    let b_axis = [frame[0] / span, frame[1] / span, frame[2] / span];
    let ref_up = if b_axis[2].abs() > 0.92 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let s_raw = cross3(b_axis, ref_up);
    let s_len = dot3(s_raw, s_raw).sqrt();
    let b_side = [s_raw[0] / s_len, s_raw[1] / s_len, s_raw[2] / s_len];
    let b_face = cross3(b_side, b_axis);
    let sc = scatter.clamp(0.0, 1.0);
    let pet = petiole.clamp(0.0, 1.0);
    let sv = sky.clamp(0.0, 1.0);
    let up = [spray_up[0] * chir, spray_up[1], spray_up[2]];
    let axis_up = dot3(b_axis, up);
    let twist = (pose_a[0] * 2.0 - 1.0) * (0.26 + 0.44 * sc) * (0.65 + 0.65 * pet) * flex;
    let sky_incl = -axis_up * (1.0 - sv) * 0.28 * flex + (pose_b[0] * 2.0 - 1.0) * sv * 0.34 * flex;
    let pitch = sky_incl + (pose_a[1] * 2.0 - 1.0) * (0.16 + 0.28 * sc) * flex;
    let yaw = (pose_b[1] * 2.0 - 1.0) * (0.14 + 0.28 * sc) * (0.75 + 0.45 * pet) * flex;
    let mut q = qmul(qaxis(b_side, pitch), qaxis(b_axis, twist));
    q = qmul(qaxis(b_face, yaw), q);
    let neg_up = [-up[0], -up[1], -up[2]];
    let g_raw = cross3(b_axis, neg_up);
    let g_len = dot3(g_raw, g_raw).sqrt();
    if g_len > 1e-4 {
        let load = (span / 0.09).clamp(0.25, 1.45) * (0.45 + 0.95 * pet);
        let droop_u = fold(pose_a[0] * 3.17 + pose_b[1] * 5.41);
        let droop = 0.30 * flex * load * g_len * (0.35 + 1.15 * droop_u);
        q = qmul(
            qaxis(
                [g_raw[0] / g_len, g_raw[1] / g_len, g_raw[2] / g_len],
                droop,
            ),
            q,
        );
    }
    q
}

fn cell_hash(c: [i32; 3]) -> [f32; 2] {
    let h = (c[0] as u32).wrapping_mul(73_856_093)
        ^ (c[1] as u32).wrapping_mul(19_349_663)
        ^ (c[2] as u32).wrapping_mul(83_492_791);
    let v = vary(h);
    [v[0] * 2.0 - 1.0, v[1] * 2.0 - 1.0]
}

pub fn leaf_cohort_shift(
    limb_id: u32,
    has_limb: bool,
    local_pos: [f32; 3],
    var_span: f32,
    chroma_var: f32,
) -> [f32; 2] {
    let active = chroma_var
        .max(smoothstep(0.0, 0.02, var_span))
        .clamp(0.0, 1.0);
    if active <= 0.001 {
        return [0.0, 0.0];
    }
    let p = [
        local_pos[0] / 0.85,
        local_pos[1] / 0.85,
        local_pos[2] / 0.85,
    ];
    let c = [
        p[0].floor() as i32,
        p[1].floor() as i32,
        p[2].floor() as i32,
    ];
    let f = [
        p[0] - p[0].floor(),
        p[1] - p[1].floor(),
        p[2] - p[2].floor(),
    ];
    let w = [
        f[0] * f[0] * (3.0 - 2.0 * f[0]),
        f[1] * f[1] * (3.0 - 2.0 * f[1]),
        f[2] * f[2] * (3.0 - 2.0 * f[2]),
    ];
    let mut spatial = [0.0f32; 2];
    for i in 0u32..8u32 {
        let ox = (i & 1) as i32;
        let oy = ((i >> 1) & 1) as i32;
        let oz = (i >> 2) as i32;
        let wt = (if ox != 0 { w[0] } else { 1.0 - w[0] })
            * (if oy != 0 { w[1] } else { 1.0 - w[1] })
            * (if oz != 0 { w[2] } else { 1.0 - w[2] });
        let h = cell_hash([c[0] + ox, c[1] + oy, c[2] + oz]);
        spatial[0] += h[0] * wt;
        spatial[1] += h[1] * wt;
    }
    let limb = vary(limb_id ^ 0x517c_c1b7);
    let limb_v = [limb[0] * 2.0 - 1.0, limb[1] * 2.0 - 1.0];
    if has_limb {
        [
            (spatial[0] + 0.55 * (limb_v[0] - spatial[0])) * active,
            (spatial[1] + 0.55 * (limb_v[1] - spatial[1])) * active,
        ]
    } else {
        [spatial[0] * active, spatial[1] * active]
    }
}

pub fn hue_shift(colour: [f32; 3], turns: f32) -> [f32; 3] {
    let axis = [0.577_350_3f32; 3];
    let (s, c) = (turns * 6.283_185_5).sin_cos();
    let cr = cross3(axis, colour);
    let d = dot3(axis, colour) * (1.0 - c);
    [
        colour[0] * c + cr[0] * s + axis[0] * d,
        colour[1] * c + cr[1] * s + axis[1] * d,
        colour[2] * c + cr[2] * s + axis[2] * d,
    ]
}

#[allow(clippy::too_many_arguments)]
pub fn leaf_blade_color(
    pigment: [f32; 3],
    seed_col: [f32; 2],
    hue_range: [f32; 2],
    bright_range: [f32; 2],
    along_spray: f32,
    cohort: [f32; 2],
    chroma_var: f32,
    withered: f32,
) -> [f32; 3] {
    let live = chroma_var * (1.0 - withered.clamp(0.0, 1.0));
    let tip = (along_spray.clamp(0.0, 1.0) - 0.5) * 2.0;
    let hue = hue_range[0]
        + (hue_range[1] - hue_range[0]) * seed_col[0]
        + live * (0.018 * (seed_col[0] * 2.0 - 1.0) + 0.013 * cohort[0]);
    let bright = (1.0
        + bright_range[0]
        + (bright_range[1] - bright_range[0]) * seed_col[1]
        + live * (0.46 * (seed_col[1] * 2.0 - 1.0) + 0.24 * cohort[1] + 0.16 * tip))
        .max(0.42);
    let warmth = [
        1.0 + live * (0.28 * cohort[0] + 0.08 * tip),
        1.0 + live * (0.09 * cohort[0] + 0.09 * tip),
        1.0 + live * (-0.18 * cohort[0] - 0.05 * tip),
    ];
    let shifted = hue_shift(pigment, hue);
    let mut col = [
        shifted[0] * bright * warmth[0],
        shifted[1] * bright * warmth[1],
        shifted[2] * bright * warmth[2],
    ];
    let luma = 0.213 * col[0] + 0.715 * col[1] + 0.072 * col[2];
    let sat = live * 0.14 * (fold(seed_col[0] * 3.7 + seed_col[1] * 2.3) * 2.0 - 1.0);
    for c in &mut col {
        *c = (*c + (*c - luma) * sat).max(0.0);
    }
    col
}

pub fn leaf_surface_variation(rough: f32, sky: f32, seed_surf: [f32; 2], active: f32) -> [f32; 2] {
    if active <= 0.001 {
        return [rough, 1.0];
    }
    let sv = sky.clamp(0.0, 1.0);
    let r =
        (rough + active * ((0.5 - sv) * 0.14 + (seed_surf[0] * 2.0 - 1.0) * 0.13)).clamp(0.18, 1.0);
    let t =
        (1.0 + active * ((0.5 - sv) * 0.32 + (seed_surf[1] * 2.0 - 1.0) * 0.14)).clamp(0.55, 1.45);
    [r, t]
}

pub fn canopy_normal_weight(bend: f32, subpixel: f32) -> f32 {
    bend * (0.10 + 0.90 * smoothstep(0.03, 0.50, subpixel.clamp(0.0, 1.0)))
}

pub fn leaf_sdf_warp_coord(coord: [f32; 2], seed_edge: [f32; 2], active: f32) -> [f32; 2] {
    if active <= 0.001 || coord[0] <= 0.0 {
        return coord;
    }
    let s = coord[0].clamp(0.0, 1.0);
    let v = coord[1].clamp(-1.0, 1.0);
    let asym = (seed_edge[0] * 2.0 - 1.0) * 0.11 * active;
    let phase = (seed_edge[1] * 2.0 - 1.0) * 0.075 * active;
    let stagger = (fold(seed_edge[0] * 3.7 + seed_edge[1] * 5.1) * 2.0 - 1.0) * 0.055 * active;
    let sw = (s + (phase + stagger * v) * s * (1.0 - s)).clamp(0.0, 1.0);
    let vw = (v + asym * (1.0 - v * v) * smoothstep(0.0, 0.20, s)).clamp(-1.0, 1.0);
    [sw, vw]
}

pub fn leaf_edge_cut(
    coord: [f32; 2],
    field: f32,
    seed_edge: [f32; 2],
    active: f32,
    season: f32,
) -> f32 {
    if active <= 0.001 || coord[0] <= 0.04 {
        return field;
    }
    let roll = fold(seed_edge[0] * 7.31 + seed_edge[1] * 11.17);
    let seas = season.clamp(0.0, 1.0);
    let chance = (0.14 + 0.22 * seas) * active;
    if roll >= chance {
        return field;
    }
    let side = if fold(seed_edge[0] * 13.7 + 0.31) > 0.5 {
        1.0
    } else {
        -1.0
    };
    let s0 = 0.24 + 0.54 * fold(seed_edge[1] * 5.93 + 0.17);
    let v0 = side * (0.58 + 0.34 * fold(seed_edge[0] * 4.19 + seed_edge[1] * 2.83));
    let r = 0.055 + 0.060 * (seas * 0.5 + 0.5 * fold(seed_edge[0] * 9.13));
    let ds = (coord[0] - s0) / (r * 1.15);
    let dv = (coord[1] - v0) / (r * 1.45);
    let bite = (1.0 - (ds * ds + dv * dv)).max(0.0);
    (field - 0.34 * bite * bite * active).max(0.0)
}

/// CPU reference for radial, axial and transverse shaft displacement.
pub fn shaft_offset(frame: [f32; 4], s: f32, seed: [f32; 2], amount: f32) -> [f32; 3] {
    let [a, b, c, w] = frame;
    if w < 1024. || amount == 0. || s <= 0. {
        return [0.; 3];
    }
    let axis = Vec3::new(a as f64, b as f64, c as f64);
    let span = axis.length();
    if span <= 1e-7 {
        return [0.; 3];
    }
    let n = axis / span;
    let x = n
        .cross(if n.z.abs() < 0.9 { Vec3::Z } else { Vec3::X })
        .normalized();
    let y = n.cross(x);
    let code = (w - 1024.) as i32;
    // A flat blade has no radial pair (`frame.rs`, `BLADE`).
    let pair = if code == 16 { 16 + 32 * 16 } else { code };
    let radial = (x * ((pair % 32 - 16) as f64) + y * ((pair / 32 - 16) as f64)) * (span / 128.);
    let local = shaft_seed(frame, seed);
    let [sweep, axial] = expansion([0., span as f32 * s], s, local, amount);
    let girth = 0.18 * (2. * local[0] - 1.) * amount * s * (2. - s);
    let d = n * axial as f64 + x * sweep as f64 + radial * girth as f64;
    [d.x as f32, d.y as f32, d.z as f32]
}

pub fn expansion([x, y]: [f32; 2], s: f32, [a, b]: [f32; 2], amount: f32) -> [f32; 2] {
    if amount == 0. || s <= 0. {
        return [0.; 2];
    }
    let sweep = 0.085 * (2. * fold(3.17 * a + 5.43 * b) - 1.);
    let width = 0.24 * (2. * a - 1.) * x * (2. - s);
    [
        amount * s * (width + sweep * s * y),
        amount * s * 0.20 * (2. * b - 1.) * y,
    ]
}

pub fn flex([a, b]: [f32; 2], amount: f32) -> f32 {
    1. + amount * (0.85 * fold(5.37 * a + 2.71 * b) - 0.32)
}

pub fn pigment(
    rgb: [f32; 3],
    [u, v]: [f32; 2],
    [a, b]: [f32; 2],
    sky: f32,
    amount: f32,
) -> [f32; 3] {
    if amount == 0. {
        return rgb;
    }
    let flush = 2. * fold(4.91 * a + 7.13 * b) - 1.;
    let warmth = 0.66 * flush + 0.34 * (2. * sky - 1.);
    let distance = (u - a).powi(2) + (v - (2. * b - 1.)).powi(2);
    let mottle = 0.085 * ((1. - 6. * distance).max(0.) - 0.12);
    let lightness = mottle + 0.24 * flush.max(0.) + 0.06 * sky;
    let luma = 0.213 * rgb[0] + 0.715 * rgb[1] + 0.072 * rgb[2];
    std::array::from_fn(|i| {
        let saturation = (rgb[i] - luma) * (0.13 * (2. * b - 1.) + 0.05 * flush);
        let gain = [0.52, 0.21, -0.15][i] * warmth + lightness;
        (rgb[i] + amount * (rgb[i] * gain + saturation)).clamp(0., 1.)
    })
}

#[cfg(test)]
mod tests;
