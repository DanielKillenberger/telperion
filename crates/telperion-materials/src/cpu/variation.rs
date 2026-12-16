//! Reference for the seed-dependent terms in material_math.wgsl.
fn fold(t: f32) -> f32 {
    (2. * (t - t.floor()) - 1.).abs()
}

pub fn shaft_seed([x, y, z, w]: [f32; 4], seed: [f32; 2]) -> [f32; 2] {
    if w < 1024. {
        return seed;
    }
    [
        fold(seed[0] + (83. * x + 137. * y + 41. * z)),
        fold(seed[1] + (151. * x - 53. * y + 107. * z)),
    ]
}

/// CPU reference for radial, axial and transverse shaft displacement.
pub fn shaft_offset(frame: [f32; 4], s: f32, seed: [f32; 2], amount: f32) -> [f32; 3] {
    use telperion_core::math::Vec3;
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
    let radial = (x * ((code % 32 - 16) as f64) + y * ((code / 32 - 16) as f64)) * (span / 128.);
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
    let sweep = 0.055 * (2. * fold(3.17 * a + 5.43 * b) - 1.);
    let width = 0.18 * (2. * a - 1.) * x * (2. - s);
    [
        amount * s * (width + sweep * s * y),
        amount * s * 0.145 * (2. * b - 1.) * y,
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

#[test]
fn pinned_bounded_and_continuous() {
    let rgb = [0.16, 0.45, 0.08];
    for i in 0..=64 {
        let seed = [i as f32 / 64., ((i * 13) % 65) as f32 / 64.];
        let p = [0.02, 0.08];
        let uv = [0.8, 0.3];
        assert_eq!(expansion(p, 0., seed, 1.), [0.; 2]);
        assert_eq!(expansion(p, 1., seed, 0.), [0.; 2]);
        assert_eq!(flex(seed, 0.).to_bits(), 1f32.to_bits());
        assert_eq!(
            pigment(rgb, uv, seed, 0.3, 0.).map(f32::to_bits),
            rgb.map(f32::to_bits)
        );
        let [x, y] = expansion(p, 1., seed, 1.);
        assert!(x.abs() <= 0.00801 && y.abs() <= 0.01161);
        assert_eq!(expansion(p, 1., seed, 0.5), [x * 0.5, y * 0.5]);
        assert!((0.67..=1.54).contains(&flex(seed, 1.)));
        let sun = pigment(rgb, uv, seed, 1., 1.);
        let shade = pigment(rgb, uv, seed, 0., 1.);
        assert!(sun[0] > shade[0] && sun[1] > shade[1] && sun[2] < shade[2]);
        for (c, half) in pigment(rgb, uv, seed, 1., 0.5).iter().enumerate() {
            assert!((half - (sun[c] + rgb[c]) * 0.5).abs() < 1e-6);
            assert!((0.0..=1.).contains(&sun[c]));
        }
    }
}

#[test]
fn seed_wrap_is_continuous() {
    for i in 1..=12 {
        let n = i as f32;
        assert!((fold(n - 1e-5) - fold(n + 1e-5)).abs() < 0.00001);
    }
}
