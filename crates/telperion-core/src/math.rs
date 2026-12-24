pub(crate) use crate::support::Transcendental;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

#[derive(Debug, Default, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "json", derive(serde::Serialize, serde::Deserialize))]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
impl Vec3 {
    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);
    pub const X: Self = Self::new(1.0, 0.0, 0.0);
    pub const Y: Self = Self::new(0.0, 1.0, 0.0);
    pub const Z: Self = Self::new(0.0, 0.0, 1.0);
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    pub fn dot(self, b: Self) -> f64 {
        self.x * b.x + self.y * b.y + self.z * b.z
    }
    pub fn cross(self, b: Self) -> Self {
        Self::new(
            self.y * b.z - self.z * b.y,
            self.z * b.x - self.x * b.z,
            self.x * b.y - self.y * b.x,
        )
    }
    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }
    pub fn distance_squared(self, b: Self) -> f64 {
        (self - b).length_squared()
    }
    pub fn distance(self, b: Self) -> f64 {
        (self - b).length()
    }
    pub fn normalized(self) -> Self {
        let n = self.length();
        if n > 0.0 {
            self / n
        } else {
            Self::ZERO
        }
    }
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
    pub fn lerp(self, b: Self, t: f64) -> Self {
        self + (b - self) * t
    }
    // One copy each on wasm: the package has a size ceiling, and a tree grows
    // as fast through the call.
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn perpendicular(self) -> Self {
        let a = Self::new(self.x.abs(), self.y.abs(), self.z.abs());
        let reference = if a.x <= a.y && a.x <= a.z {
            Self::X
        } else if a.y <= a.z {
            Self::Y
        } else {
            Self::Z
        };
        reference.cross(self).normalized()
    }
    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn rotate(self, axis: Self, angle: f64) -> Self {
        self.rotate_sin_cos(axis, angle.sin_cos_fixed())
    }
    pub(crate) fn rotate_sin_cos(self, axis: Self, (s, c): (f64, f64)) -> Self {
        self * c + axis.cross(self) * s + axis * (axis.dot(self) * (1.0 - c))
    }
}
impl Add for Vec3 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.y + b.y, self.z + b.z)
    }
}
impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.y - b.y, self.z - b.z)
    }
}
impl Mul<f64> for Vec3 {
    type Output = Self;
    fn mul(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
}
impl Div<f64> for Vec3 {
    type Output = Self;
    fn div(self, s: f64) -> Self {
        Self::new(self.x / s, self.y / s, self.z / s)
    }
}
impl Neg for Vec3 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}
impl AddAssign for Vec3 {
    fn add_assign(&mut self, b: Self) {
        *self = *self + b;
    }
}
impl SubAssign for Vec3 {
    fn sub_assign(&mut self, b: Self) {
        *self = *self - b;
    }
}
/// The names of `keyed`, smallest key first and then smallest name. Every
/// ranking of numbered things comes here: each kind of sort is six kilobytes
/// more in the browser's module.
pub(crate) fn ranked(keyed: impl IntoIterator<Item = (f64, usize)>) -> Vec<usize> {
    fn sorted(mut keyed: Vec<(u64, usize)>) -> Vec<usize> {
        keyed.sort_unstable();
        keyed.into_iter().map(|k| k.1).collect()
    }
    // Whole numbers in the order of `total_cmp`.
    let whole = |key: f64| match key.is_sign_negative() {
        true => !key.to_bits(),
        false => key.to_bits() | 1 << 63,
    };
    sorted(keyed.into_iter().map(|(k, i)| (whole(k), i)).collect())
}

pub fn smoothstep(low: f64, high: f64, x: f64) -> f64 {
    if high <= low {
        return if x < low { 0.0 } else { 1.0 };
    }
    let t = ((x - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
