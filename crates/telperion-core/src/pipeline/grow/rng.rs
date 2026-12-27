//! Pure keyed deterministic hashing and minimal 3D vector math (f64).
use crate::math::Transcendental;

pub type V3 = [f64; 3];

#[inline]
pub fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[cfg_attr(target_arch = "wasm32", inline(never))]
pub fn key_mix(a: u64, b: u64, c: u64, d: u64) -> u64 {
    let h = splitmix64(a ^ splitmix64(b));
    let h = splitmix64(h ^ splitmix64(c));
    splitmix64(h ^ splitmix64(d))
}

#[inline]
pub fn unit_f64(key: u64) -> f64 {
    // Top 53 bits in [0, 1).
    let bits = splitmix64(key) >> 11;
    (bits as f64) * (1.0 / ((1u64 << 53) as f64))
}

#[inline]
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
pub fn scale(a: V3, s: f64) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}

#[inline]
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

#[inline]
pub fn unit_or(a: V3, fallback: V3) -> V3 {
    let n = norm(a);
    if n > 1e-12 {
        scale(a, 1.0 / n)
    } else {
        fallback
    }
}

#[inline]
pub fn to_f32(a: V3) -> [f32; 3] {
    [a[0] as f32, a[1] as f32, a[2] as f32]
}

#[inline]
pub fn from_f32(a: [f32; 3]) -> V3 {
    [f64::from(a[0]), f64::from(a[1]), f64::from(a[2])]
}

/// Orthonormal fallback vector perpendicular to unit vector `h`.
pub fn any_perp(h: V3) -> V3 {
    let ref_v = if h[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    unit_or(cross(h, ref_v), [1.0, 0.0, 0.0])
}

/// Parallel-transport `side` from unit `old_h` to unit `new_h`.
pub fn parallel_transport(side: V3, old_h: V3, new_h: V3) -> V3 {
    let axis = cross(old_h, new_h);
    let s = norm(axis);
    let c = dot(old_h, new_h).clamp(-1.0, 1.0);
    let rotated = if s > 1e-9 {
        let u = scale(axis, 1.0 / s);
        let angle = s.atan2_fixed(c);
        rodrigues(side, u, angle)
    } else if c < 0.0 {
        scale(side, -1.0)
    } else {
        side
    };
    let proj = sub(rotated, scale(new_h, dot(rotated, new_h)));
    unit_or(proj, any_perp(new_h))
}

/// The place of the level flank round a limb of heading `h`, from its `side`.
pub fn flank_at(h: V3, side: V3) -> f64 {
    let flank = unit_or(cross([0.0, 0.0, 1.0], h), side);
    let bn = unit_or(cross(h, side), any_perp(h));
    dot(flank, bn).atan2_fixed(dot(flank, side))
}

/// The short way round the circle, in (-pi, pi].
pub fn short_way(angle: f64) -> f64 {
    let way = angle.rem_euclid(std::f64::consts::TAU);
    if way > std::f64::consts::PI {
        way - std::f64::consts::TAU
    } else {
        way
    }
}

/// The way round to `now` that was the short one at `birth`. What leans part
/// of the way there would leap, not turn, if the ways changed hands.
pub fn from_birth(now: f64, birth: f64) -> f64 {
    let way = short_way(now);
    way + std::f64::consts::TAU * ((short_way(birth) - way) / std::f64::consts::TAU).round()
}

/// Rotate vector `v` around unit `axis` by `angle` radians.
#[inline]
pub fn rodrigues(v: V3, axis: V3, angle: f64) -> V3 {
    let (sa, ca) = angle.sin_cos_fixed();
    let k_cross_v = cross(axis, v);
    let k_dot_v = dot(axis, v);
    [
        v[0] * ca + k_cross_v[0] * sa + axis[0] * k_dot_v * (1.0 - ca),
        v[1] * ca + k_cross_v[1] * sa + axis[1] * k_dot_v * (1.0 - ca),
        v[2] * ca + k_cross_v[2] * sa + axis[2] * k_dot_v * (1.0 - ca),
    ]
}

/// 3x3 rotation matrix stored row-major.
pub type Mat3 = [[f64; 3]; 3];

pub const MAT3_ID: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[inline]
pub fn mat_vec(m: &Mat3, v: V3) -> V3 {
    [dot(m[0], v), dot(m[1], v), dot(m[2], v)]
}

#[inline]
pub fn mat_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            out[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    out
}

pub fn rot_axis_angle(axis: V3, angle: f64) -> Mat3 {
    let (s, c) = angle.sin_cos_fixed();
    let t = 1.0 - c;
    let [x, y, z] = axis;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

/// Deterministic zero-mean vector perpendicular to unit `h` with norm <= 1.
pub fn wander_perp(key: u64, h: V3, side: V3) -> V3 {
    let u1 = unit_f64(key);
    let u2 = unit_f64(splitmix64(key ^ 0xA5A5_5A5A_F00D_CAFE));
    let r = u1.sqrt();
    let theta = 2.0 * std::f64::consts::PI * u2;
    let binorm = unit_or(cross(h, side), any_perp(h));
    add(
        scale(side, r * theta.cos_fixed()),
        scale(binorm, r * theta.sin_fixed()),
    )
}
