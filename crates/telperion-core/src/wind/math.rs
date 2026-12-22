//! The solver's single-precision vectors and quaternions: the arithmetic the
//! shaders repeat, component for component (`wind.wgsl`).

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct V3(pub(super) f32, pub(super) f32, pub(super) f32);

impl V3 {
    pub(super) const ZERO: Self = Self(0.0, 0.0, 0.0);
    pub(super) const Y: Self = Self(0.0, 1.0, 0.0);

    #[inline]
    pub(super) fn add(self, o: Self) -> Self {
        Self(self.0 + o.0, self.1 + o.1, self.2 + o.2)
    }
    #[inline]
    pub(super) fn sub(self, o: Self) -> Self {
        Self(self.0 - o.0, self.1 - o.1, self.2 - o.2)
    }
    #[inline]
    pub(super) fn scale(self, s: f32) -> Self {
        Self(self.0 * s, self.1 * s, self.2 * s)
    }
    #[inline]
    pub(super) fn dot(self, o: Self) -> f32 {
        self.0 * o.0 + self.1 * o.1 + self.2 * o.2
    }
    #[inline]
    pub(super) fn cross(self, o: Self) -> Self {
        Self(
            self.1 * o.2 - self.2 * o.1,
            self.2 * o.0 - self.0 * o.2,
            self.0 * o.1 - self.1 * o.0,
        )
    }
    #[inline]
    pub(super) fn len_sq(self) -> f32 {
        self.dot(self)
    }
    #[inline]
    pub(super) fn len(self) -> f32 {
        self.len_sq().sqrt()
    }
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Quat(
    pub(super) f32,
    pub(super) f32,
    pub(super) f32,
    pub(super) f32,
);

impl Quat {
    pub(super) const IDENTITY: Self = Self(0.0, 0.0, 0.0, 1.0);

    #[inline]
    pub(super) fn from_rotvec(r: V3) -> Self {
        let angle = r.len();
        if angle < 1e-6 {
            return Self(0.5 * r.0, 0.5 * r.1, 0.5 * r.2, 1.0).normalize();
        }
        let half = 0.5 * angle;
        let s = half.sin() / angle;
        Self(r.0 * s, r.1 * s, r.2 * s, half.cos())
    }

    #[inline]
    pub(super) fn normalize(self) -> Self {
        let n = (self.0 * self.0 + self.1 * self.1 + self.2 * self.2 + self.3 * self.3).sqrt();
        if n > 1e-8 {
            let inv = 1.0 / n;
            Self(self.0 * inv, self.1 * inv, self.2 * inv, self.3 * inv)
        } else {
            Self::IDENTITY
        }
    }

    /// Twice this rotation about its own axis.
    #[inline]
    pub(super) fn square(self) -> Self {
        let k = 2.0 * self.3;
        Self(self.0 * k, self.1 * k, self.2 * k, k * self.3 - 1.0)
    }

    #[inline]
    pub(super) fn conj(self) -> Self {
        Self(-self.0, -self.1, -self.2, self.3)
    }

    #[inline]
    pub(super) fn mul(self, b: Self) -> Self {
        Self(
            self.3 * b.0 + self.0 * b.3 + self.1 * b.2 - self.2 * b.1,
            self.3 * b.1 - self.0 * b.2 + self.1 * b.3 + self.2 * b.0,
            self.3 * b.2 + self.0 * b.1 - self.1 * b.0 + self.2 * b.3,
            self.3 * b.3 - self.0 * b.0 - self.1 * b.1 - self.2 * b.2,
        )
    }

    #[inline]
    pub(super) fn rotate(self, v: V3) -> V3 {
        let qv = V3(self.0, self.1, self.2);
        let t = qv.cross(v).scale(2.0);
        v.add(t.scale(self.3)).add(qv.cross(t))
    }

    #[inline]
    pub(super) fn arr(self) -> [f32; 4] {
        [self.0, self.1, self.2, self.3]
    }
}

pub(super) fn clamp_vec(v: V3, cap: f32) -> V3 {
    let m = v.len();
    if m > cap && m > 1e-6 {
        v.scale(cap / m)
    } else {
        v
    }
}

pub(super) fn saturate_vec(v: V3, cap: f32) -> V3 {
    let m = v.len();
    if m <= 1e-6 || cap <= 1e-6 {
        return V3::ZERO;
    }
    v.scale((m / (1.0 + m / cap)) / m)
}
