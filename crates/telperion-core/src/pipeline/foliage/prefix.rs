//! The crown's leaves in an order whose every prefix covers the whole crown
//! (fn-389 R2). Leaves are sorted along a 3D Morton curve over their packed
//! positions, then read back with a golden-ratio stride coprime with the
//! count, so the first `k` of them sample every region of the crown in
//! proportion to its leaves. A renderer that draws only a prefix thins the
//! crown evenly rather than dropping whole limbs. Deterministic: ties break by
//! placement order.
use super::{overlap::overlap, Element, Instances};
use crate::{Error, Result};

/// The golden ratio's fractional part: the stride that spreads any prefix
/// most evenly along the sorted curve.
const GOLDEN: f64 = 0.618_033_988_749_894_9;

/// Reorders `instances` (and `owners`, in lockstep, where recorded) so every
/// prefix covers the whole crown.
pub(crate) fn order_prefix(
    instances: &mut Instances,
    element: &Element,
    owners: Option<&mut Vec<u32>>,
) -> Result<()> {
    order_with_keys(instances, element, owners, None)
}

/// The same, with their growth `keys`. Reads the crown's overlap off the
/// sorted curve on the way.
pub(crate) fn order_with_keys(
    instances: &mut Instances,
    element: &Element,
    owners: Option<&mut Vec<u32>>,
    keys: Option<&mut Vec<u64>>,
) -> Result<()> {
    let n = instances.leaves.len();
    if n <= 2 {
        return Ok(());
    }
    if owners.as_ref().is_some_and(|v| v.len() != n) {
        return Err(Error::InvalidInput("foliage motion owners out of step"));
    }
    if !instances.sky_visibility.is_empty() && instances.sky_visibility.len() != n {
        return Err(Error::InvalidInput("foliage sky visibility out of step"));
    }
    #[cfg(test)]
    if !instances.unquantised.is_empty() && instances.unquantised.len() != n {
        return Err(Error::InvalidInput("recorded leaf transforms out of step"));
    }
    let order = curve_order(&instances.leaves)?;
    instances.overlap = overlap(instances, element, order.iter().map(|o| o.0));
    let step = stride(n);
    let source = |j: usize| order[((j as u128 * step as u128) % n as u128) as usize].1;
    instances.leaves = permuted(&instances.leaves, source, "foliage prefix order")?;
    if !instances.sky_visibility.is_empty() {
        instances.sky_visibility =
            permuted(&instances.sky_visibility, source, "foliage sky visibility")?;
    }
    #[cfg(test)]
    if !instances.unquantised.is_empty() {
        instances.unquantised = permuted(&instances.unquantised, source, "foliage prefix order")?;
    }
    if let Some(k) = keys {
        *k = permuted(k, source, "foliage growth keys")?;
    }
    if let Some(v) = owners {
        *v = permuted(v, source, "foliage motion owners")?;
    }
    Ok(())
}

/// Keeps the first `prefix` share of `instances`, already in prefix order,
/// and at least one leaf, cutting `owners` in lockstep; `source_prefix`
/// takes the share kept (`Detail::foliage_prefix`). A prefix of one keeps all.
pub(crate) fn truncate_prefix(
    instances: &mut Instances,
    owners: Option<&mut Vec<u32>>,
    prefix: f64,
) {
    let n = instances.leaves.len();
    if prefix >= 1.0 || n == 0 {
        return;
    }
    let keep = (((n as f64) * prefix).ceil() as usize).clamp(1, n);
    instances.leaves.truncate(keep);
    if !instances.sky_visibility.is_empty() {
        instances.sky_visibility.truncate(keep);
    }
    #[cfg(test)]
    instances.unquantised.truncate(keep);
    if let Some(v) = owners {
        v.truncate(keep);
    }
    let kept = keep as f32 / n as f32;
    instances.source_prefix = (instances.source_prefix * kept).clamp(1e-4, 1.0);
}

/// Every leaf's Morton code and index, sorted.
fn curve_order(leaves: &[super::Leaf]) -> Result<Vec<(u64, usize)>> {
    let mut order = reserve(leaves.len(), "foliage prefix order")?;
    order.extend(leaves.iter().enumerate().map(|(i, leaf)| {
        let x = u64::from(leaf[1] & 0xffff);
        let y = u64::from((leaf[1] >> 16) & 0xffff);
        let z = u64::from(leaf[2] & 0xffff);
        (morton3d(x, y, z), i)
    }));
    order.sort_unstable();
    Ok(order)
}

/// The stride nearest `n` times the golden ratio's fraction that is coprime
/// with `n`, so it visits every rank once.
fn stride(n: usize) -> usize {
    let target = ((n as f64) * GOLDEN).round() as usize;
    (0..n)
        .flat_map(|d| [target + d, target.saturating_sub(d)])
        .find(|&s| (1..n).contains(&s) && gcd(s, n) == 1)
        .unwrap_or(1)
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// The 48-bit code interleaving the low sixteen bits of each axis.
pub(crate) fn morton3d(x: u64, y: u64, z: u64) -> u64 {
    spread(x) | (spread(y) << 1) | (spread(z) << 2)
}

/// Sixteen bits spread to every third bit.
fn spread(v: u64) -> u64 {
    let mut v = v & 0xffff;
    v = (v | (v << 16)) & 0x0000_ff00_00ff;
    v = (v | (v << 8)) & 0x00f0_0f00_f00f;
    v = (v | (v << 4)) & 0x0c30_c30c_30c3;
    v = (v | (v << 2)) & 0x2492_4924_9249;
    v
}

fn reserve<T>(n: usize, store: &'static str) -> Result<Vec<T>> {
    let mut v = Vec::new();
    v.try_reserve_exact(n).map_err(|_| Error::Memory {
        store,
        needed: (n as u64).saturating_mul(std::mem::size_of::<T>() as u64),
    })?;
    Ok(v)
}

fn permuted<T: Copy>(
    from: &[T],
    source: impl Fn(usize) -> usize,
    store: &'static str,
) -> Result<Vec<T>> {
    let mut out = reserve(from.len(), store)?;
    out.extend((0..from.len()).map(|j| from[source(j)]));
    Ok(out)
}

#[cfg(test)]
#[path = "prefix_tests.rs"]
mod tests;
