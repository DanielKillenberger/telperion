//! Small shared utilities used by `telperion-core` without pulling in the legacy
//! `telperion-space` crate (`fn-385.2`): pinned `libm` transcendentals, bit-exact
//! `hypot`, lineage hashes, organ draws, logistic unfolding curves, and build
//! stage tags.
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

/// Number of physiological age slots on the legacy reference axis (`Supernatural*`).
pub const AGES: usize = 15;

/// Pinned pure-Rust transcendentals shared across native and Wasm targets so
/// floating-point results never drift across platform libm implementations.
#[allow(dead_code)]
pub trait Transcendental: Sized {
    fn sin_fixed(self) -> Self;
    fn cos_fixed(self) -> Self;
    fn sin_cos_fixed(self) -> (Self, Self);
    fn tan_fixed(self) -> Self;
    fn asin_fixed(self) -> Self;
    fn acos_fixed(self) -> Self;
    fn atan_fixed(self) -> Self;
    fn atan2_fixed(self, other: Self) -> Self;
    fn exp_fixed(self) -> Self;
    fn exp_m1_fixed(self) -> Self;
    fn ln_fixed(self) -> Self;
    fn ln_1p_fixed(self) -> Self;
    fn log2_fixed(self) -> Self;
    fn exp2_fixed(self) -> Self;
    fn powf_fixed(self, other: Self) -> Self;
    fn cbrt_fixed(self) -> Self;
    fn hypot_fixed(self, other: Self) -> Self;
}

fn square_split(x: f64) -> (f64, f64) {
    const SPLIT: f64 = 134_217_729.0; // 2^27 + 1
    let c = x * SPLIT;
    let head = x - c + c;
    let tail = x - head;
    let hi = x * x;
    (hi, head * head - hi + 2.0 * head * tail + tail * tail)
}

fn hypot_f64(x: f64, y: f64) -> f64 {
    let (mut big, mut small) = (x.to_bits() & !(1 << 63), y.to_bits() & !(1 << 63));
    if big < small {
        std::mem::swap(&mut big, &mut small);
    }
    let (eb, es) = ((big >> 52) as i64, (small >> 52) as i64);
    let (mut x, mut y) = (f64::from_bits(big), f64::from_bits(small));
    if es == 0x7ff {
        return y;
    }
    if eb == 0x7ff || small == 0 {
        return x;
    }
    if eb - es > 64 {
        return x + y;
    }
    let (up, down) = (
        f64::from_bits(0x6bb0_0000_0000_0000),
        f64::from_bits(0x1430_0000_0000_0000),
    );
    let mut z = 1.0;
    if eb > 0x3ff + 510 {
        (z, x, y) = (up, x * down, y * down);
    } else if es < 0x3ff - 450 {
        (z, x, y) = (down, x * up, y * up);
    }
    let (hx, lx) = square_split(x);
    let (hy, ly) = square_split(y);
    z * (ly + lx + hy + hx).sqrt()
}

impl Transcendental for f64 {
    fn sin_fixed(self) -> f64 {
        libm::sin(self)
    }
    fn cos_fixed(self) -> f64 {
        libm::cos(self)
    }
    fn sin_cos_fixed(self) -> (f64, f64) {
        libm::sincos(self)
    }
    fn tan_fixed(self) -> f64 {
        libm::tan(self)
    }
    fn asin_fixed(self) -> f64 {
        libm::asin(self)
    }
    fn acos_fixed(self) -> f64 {
        libm::acos(self)
    }
    fn atan_fixed(self) -> f64 {
        libm::atan(self)
    }
    fn atan2_fixed(self, other: f64) -> f64 {
        libm::atan2(self, other)
    }
    fn exp_fixed(self) -> f64 {
        libm::exp(self)
    }
    fn exp_m1_fixed(self) -> f64 {
        libm::expm1(self)
    }
    fn ln_fixed(self) -> f64 {
        libm::log(self)
    }
    fn ln_1p_fixed(self) -> f64 {
        libm::log1p(self)
    }
    fn log2_fixed(self) -> f64 {
        libm::log2(self)
    }
    fn exp2_fixed(self) -> f64 {
        libm::exp2(self)
    }
    fn powf_fixed(self, other: f64) -> f64 {
        libm::pow(self, other)
    }
    fn cbrt_fixed(self) -> f64 {
        libm::cbrt(self)
    }
    fn hypot_fixed(self, other: f64) -> f64 {
        hypot_f64(self, other)
    }
}

impl Transcendental for f32 {
    fn sin_fixed(self) -> f32 {
        libm::sinf(self)
    }
    fn cos_fixed(self) -> f32 {
        libm::cosf(self)
    }
    fn sin_cos_fixed(self) -> (f32, f32) {
        libm::sincosf(self)
    }
    fn tan_fixed(self) -> f32 {
        libm::tanf(self)
    }
    fn asin_fixed(self) -> f32 {
        libm::asinf(self)
    }
    fn acos_fixed(self) -> f32 {
        libm::acosf(self)
    }
    fn atan_fixed(self) -> f32 {
        libm::atanf(self)
    }
    fn atan2_fixed(self, other: f32) -> f32 {
        libm::atan2f(self, other)
    }
    fn exp_fixed(self) -> f32 {
        libm::expf(self)
    }
    fn exp_m1_fixed(self) -> f32 {
        libm::expm1f(self)
    }
    fn ln_fixed(self) -> f32 {
        libm::logf(self)
    }
    fn ln_1p_fixed(self) -> f32 {
        libm::log1pf(self)
    }
    fn log2_fixed(self) -> f32 {
        libm::log2f(self)
    }
    fn exp2_fixed(self) -> f32 {
        libm::exp2f(self)
    }
    fn powf_fixed(self, other: f32) -> f32 {
        libm::powf(self, other)
    }
    fn cbrt_fixed(self) -> f32 {
        libm::cbrtf(self)
    }
    fn hypot_fixed(self, other: f32) -> f32 {
        libm::hypotf(self, other)
    }
}

/// Lineage hash constants shared with foliage, blooms, clusters, and retention.
#[allow(dead_code)]
pub mod lineage_keys {
    pub const BLOOM: u64 = 0x0b10_0000;
    pub const BLOOM_ROLL: u64 = 0x0b10_0001;
    pub const FLORET: u64 = 0x0b10_0002;
    pub const WOOD_BUD: u64 = 0x0b10_0003;
    pub const FROND_AXIL: u64 = 0x0b10_0004;
    /// Whether a flower stands on a twig or its limb's end, a limb's end's own
    /// family, and how many years a cone there keeps the next one away.
    pub const STAYS: u64 = 0x0b10_0005;
    pub const LIMB_END: u64 = 0x0b10_0006;
    pub const OCCUPIED: u64 = 0x0b10_0007;
    pub const PRICKLE: u64 = 0x0b10_0008;
    pub const FRUIT_SET: u64 = 2;
    pub const FLORET_STALK: u64 = 3;
    pub const FLORET_LEAN: u64 = 4;
    pub const FLORET_TURN: u64 = 5;
    pub const FLORET_VIGOUR: u64 = 6;
    pub const FLORET_SIZE: u64 = 0;
    pub const FLORET_OPENING: u64 = 1;
    pub const CLUSTER: u64 = 0x0c10_0000;
    pub const RETAIN: u64 = 0x0c10_0001;
    pub const ROSETTE: u64 = 0x0c10_0002;
    pub const ORGANS: u64 = u64::MAX - 18;
}

/// Organ row identifiers under `lineage_keys::ORGANS`.
#[allow(dead_code)]
pub mod organ {
    pub const CAULINE: u32 = 0;
    pub const FRONDS: u32 = 1;
    pub const SKIRT: u32 = 2;
    pub const BASES: u32 = 3;
    pub const LEAFLETS: u32 = 4;
    pub const SPINES: u32 = 5;
    pub const CLUSTER: u32 = 6;
    pub const VIGOUR: u32 = 7;
    /// The first of three: about a stalk's side, its face and itself.
    pub const WANDER: u32 = 8;
    pub const WEAR: u32 = 11;
    /// The first of six: a tuft's place, share, side, length, stray, lift.
    pub const FIBRE: u32 = 12;
    pub const TWIST: u32 = 18;
}

/// 32-bit finaliser for lineage/organ keys.
pub fn mix32(z: u32) -> u32 {
    let z = (z ^ (z >> 16)).wrapping_mul(0x21f0_aaad);
    let z = (z ^ (z >> 15)).wrapping_mul(0x735a_2d97);
    z ^ (z >> 15)
}

fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Deterministic 64-bit lineage child and 53-bit draw helpers.
#[allow(dead_code)]
pub mod contract {
    use super::mix64;

    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn child(key: u64, part: u64) -> u64 {
        let step = mix64(part.wrapping_add(0x6a09_e667_f3bc_c909));
        mix64(key.rotate_left(23) ^ step)
    }

    #[cfg_attr(target_arch = "wasm32", inline(never))]
    pub fn draw(key: u64) -> u64 {
        mix64(key ^ 0xd1b5_4a32_d192_ed03) >> 11
    }
}

fn split(count: f64) -> (u32, u32) {
    let floor = count.floor();
    (floor as u32, ((count - floor) * 65536.0).floor() as u32)
}

fn word(count: f64) -> u32 {
    let (floor, share) = split(count);
    (floor << 16) | share
}

fn drawn(w: u32, key: u32, row: u32) -> u32 {
    let (floor, share) = (w >> 16, w & 0xffff);
    let stream = mix32(key ^ lineage_keys::ORGANS as u32);
    let draw = mix32(stream.wrapping_add(row.wrapping_add(1).wrapping_mul(0x9e37_79b9))) >> 16;
    floor + u32::from(share > 0 && draw < share)
}

/// Fractional organ count drawn deterministically under `(key, row)`.
#[cfg_attr(target_arch = "wasm32", inline(never))]
pub fn organs(count: f64, key: u32, row: u32) -> u32 {
    drawn(word(count), key, row)
}

/// A draw evenly over -1 to 1 under `(key, row)`.
pub fn evenly(key: u32, row: u32) -> f64 {
    let stream = mix32(key ^ lineage_keys::ORGANS as u32);
    let draw = mix32(stream.wrapping_add(row.wrapping_add(1).wrapping_mul(0x9e37_79b9)));
    f64::from(draw) / f64::from(u32::MAX) * 2.0 - 1.0
}

/// Key of placement `ordinal` under bearer `bearer`.
pub fn placement_key(bearer: u32, ordinal: u32) -> u32 {
    mix32(bearer.wrapping_add(ordinal.wrapping_add(1).wrapping_mul(0x9e37_79b9)))
}

/// Logistic unfolding course helpers used by rosette crown establishment.
#[allow(dead_code)]
pub mod unfold {
    use super::Transcendental;

    pub const YEAR: f64 = 365.0;
    const STEEP: f64 = 10.0;

    fn sigmoid(t: f64) -> f64 {
        1.0 / (1.0 + (-t).exp_fixed())
    }

    fn ends() -> (f64, f64) {
        (sigmoid(-STEEP / 2.0), sigmoid(STEEP / 2.0))
    }

    pub fn course(x: f64) -> f64 {
        if x <= 0.0 {
            return 0.0;
        }
        if x >= 1.0 {
            return 1.0;
        }
        let (lo, hi) = ends();
        (sigmoid(STEEP * (x - 0.5)) - lo) / (hi - lo)
    }

    pub fn integral(x: f64) -> f64 {
        let x = x.clamp(0.0, 1.0);
        let (lo, hi) = ends();
        let soft = |t: f64| (1.0 + (STEEP * (t - 0.5)).exp_fixed()).ln_fixed() / STEEP;
        (soft(x) - soft(0.0) - lo * x) / (hi - lo)
    }

    pub fn run(t: f64, days: f64) -> f64 {
        match days > 0.0 {
            true => course(t / days),
            false => f64::from(u8::from(t > 0.0)),
        }
    }
}

/// Atomic build-stage tag for OOM diagnostics when `legacy-space` is disabled.
#[allow(dead_code)]
pub mod stage {
    use super::{AtomicU32, Relaxed};

    pub const BEFORE: u32 = 0;
    pub const SETTLE: u32 = 1001;
    pub const ORDER: u32 = 1002;
    pub const ESTABLISH: u32 = 1003;
    pub const CONVERT: u32 = 1004;
    pub const CLOTHE: u32 = 1005;
    pub const RINGS: u32 = 1006;
    pub const FACES: u32 = 1007;
    pub const PREPARE: u32 = 1008;
    pub const FOLIAGE: u32 = 1009;
    pub const ORGAN: u32 = 1010;
    pub const STRUCTURE: u32 = 1011;
    pub const CURVE: u32 = 1012;
    pub const HANDOUT: u32 = 1013;

    static STAGE: AtomicU32 = AtomicU32::new(BEFORE);

    pub fn at(stage: u32) {
        STAGE.store(stage, Relaxed);
    }

    pub fn now() -> u32 {
        STAGE.load(Relaxed)
    }

    pub fn name(stage: u32) -> &'static str {
        match stage {
            BEFORE => "request",
            1..=999 => "growth",
            SETTLE => "settle",
            ORDER => "lineage order",
            ESTABLISH => "establishing",
            CONVERT => "conversion",
            CLOTHE => "clothing",
            RINGS => "wood's rings",
            FACES => "wood's mesh",
            PREPARE => "leaf plan",
            FOLIAGE => "foliage",
            ORGAN => "flowers",
            STRUCTURE => "structure transfer",
            CURVE => "curve",
            HANDOUT => "handout",
            _ => "build",
        }
    }
}
