//! Deterministic, parallel CPU Path B procedural map synthesis matching
//! `bark_bake.wgsl` and `leaf_bake.wgsl` bit-for-algorithm.

pub mod bark;
pub mod leaf;

pub use bark::bake_bark_maps;
pub use leaf::bake_leaf_maps;

pub(crate) use crate::outline::{clamp01, fract, mix, smoothstep};

/// Rayon's names over the caller's own thread, where the crate has no pool.
#[cfg(not(any(feature = "cpu", test)))]
mod serial {
    pub trait Serial<T> {
        fn par_iter(&self) -> std::slice::Iter<'_, T>;
        fn par_chunks_mut(&mut self, size: usize) -> std::slice::ChunksMut<'_, T>;
    }
    impl<T> Serial<T> for [T] {
        fn par_iter(&self) -> std::slice::Iter<'_, T> {
            self.iter()
        }
        fn par_chunks_mut(&mut self, size: usize) -> std::slice::ChunksMut<'_, T> {
            self.chunks_mut(size)
        }
    }
}
#[cfg(any(feature = "cpu", test))]
pub(crate) use rayon::prelude as threads;
#[cfg(not(any(feature = "cpu", test)))]
pub(crate) use serial as threads;

/// Baked pair of linear RGBA8 procedural maps (`atlas_a` and `atlas_b`) with
/// sequential power-of-two mip levels packed tightly back-to-back.
#[derive(Clone, Debug)]
pub struct BakedMapPair {
    pub edge: u32,
    pub mip_count: u32,
    pub param_hash: u64,
    pub atlas_a: Vec<u8>,
    pub atlas_b: Vec<u8>,
}

impl BakedMapPair {
    /// Total RGBA8 bytes for one atlas texture at `edge` with `mip_count` levels.
    pub fn total_bytes(edge: u32, mip_count: u32) -> usize {
        let mut total = 0usize;
        for m in 0..mip_count {
            let e = (edge >> m).max(1) as usize;
            total += e * e * 4;
        }
        total
    }

    /// Byte offset and byte length of `mip` inside `atlas_a` or `atlas_b`.
    pub fn mip_range(&self, mip: u32) -> Option<(usize, usize)> {
        if mip >= self.mip_count {
            return None;
        }
        let mut off = 0usize;
        for m in 0..mip {
            let e = (self.edge >> m).max(1) as usize;
            off += e * e * 4;
        }
        let e = (self.edge >> mip).max(1) as usize;
        Some((off, e * e * 4))
    }

    /// Borrowed RGBA8 slice for `atlas_a` at `mip`.
    pub fn mip_a(&self, mip: u32) -> Option<&[u8]> {
        let (off, len) = self.mip_range(mip)?;
        Some(&self.atlas_a[off..off + len])
    }

    /// Borrowed RGBA8 slice for `atlas_b` at `mip`.
    pub fn mip_b(&self, mip: u32) -> Option<&[u8]> {
        let (off, len) = self.mip_range(mip)?;
        Some(&self.atlas_b[off..off + len])
    }
}

#[inline]
pub(crate) fn quantize_unorm8(x: f32) -> u8 {
    (clamp01(x) * 255.0 + 0.5) as u8
}

#[inline]
pub(crate) fn dequantize_unorm8(b: u8) -> f32 {
    f32::from(b) * (1.0 / 255.0)
}

#[inline]
pub(crate) fn pack_rgba8(v: [f32; 4]) -> [u8; 4] {
    [
        quantize_unorm8(v[0]),
        quantize_unorm8(v[1]),
        quantize_unorm8(v[2]),
        quantize_unorm8(v[3]),
    ]
}
pub mod variation;
