//! One leaf of a grown crown: which way it points, and its place in the store.
use super::super::{light::quantize_sky_visibility, rng::*};
use crate::{
    math::Vec3,
    memory::reserve,
    pipeline::foliage::{
        axis, drawn, keyed, leaf_senescence, packed::leaf_turn, persistent, Axil, CanopyParams,
        Instances, Reference,
    },
    rng::Rng,
    Result,
};
use std::ops::Range;

/// How many threads `work` is worth, at `least` of it for each.
#[inline(always)]
fn threads(work: usize, least: usize) -> usize {
    const MOST: usize = 4;
    if cfg!(target_arch = "wasm32") {
        return 1;
    }
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
    (work / least).min(MOST).min(cores).max(1)
}

/// What `make` makes of each of `n` parts, side by side and in their order.
fn apart<T: Send>(n: usize, make: impl Fn(usize) -> Result<T> + Sync) -> Result<Vec<T>> {
    let make = &make;
    std::thread::scope(|scope| {
        let start = |i: usize| std::thread::Builder::new().spawn_scoped(scope, move || make(i));
        let started: Vec<_> = (1..n).map(start).collect();
        let first = make(0);
        // A part the system refuses a thread for is made here.
        let rest = started.into_iter().enumerate().map(|(i, t)| match t {
            Ok(t) => t.join().unwrap_or_else(|p| std::panic::resume_unwind(p)),
            Err(_) => make(i + 1),
        });
        std::iter::once(first).chain(rest).collect()
    })
}

/// `a` and `b`, side by side on a tree of `bearers` limbs where that is worth
/// a thread.
pub(super) fn beside<A: Send, B>(
    bearers: usize,
    a: impl Fn() -> A + Sync,
    b: impl FnOnce() -> B,
) -> (A, B) {
    if threads(bearers, 1024) == 1 {
        return (a(), b());
    }
    std::thread::scope(|scope| {
        let started = std::thread::Builder::new().spawn_scoped(scope, &a);
        let b = b();
        let a = match started {
            Ok(t) => t.join().unwrap_or_else(|p| std::panic::resume_unwind(p)),
            Err(_) => a(),
        };
        (a, b)
    })
}

/// How many shoots each of `bearers` limbs has, as `count` tells of a part.
pub(super) fn counted(
    bearers: usize,
    count: impl Fn(Range<usize>) -> Result<Vec<usize>> + Sync,
) -> Result<Vec<usize>> {
    match threads(bearers, 1024) {
        1 => count(0..bearers),
        n => Ok(apart(n, |i| count(bearers * i / n..bearers * (i + 1) / n))?.concat()),
    }
}

/// The leaves `place` makes of all limbs, in their order: in parts side by
/// side where the target has threads and there are leaves enough. `counts` is
/// how many each limb has.
pub(super) fn in_parts(
    counts: &[usize],
    leaves: usize,
    place: impl Fn(Range<usize>) -> Result<Placed> + Sync,
) -> Result<Placed> {
    // The rounds the threads go. While parts are joined their leaves are held
    // twice, so a round is a small share of the crown.
    const ROUNDS: usize = 8;
    let n = threads(leaves, 8_192);
    // A test's record of its leaves is kept by its own thread.
    #[cfg(test)]
    let n = if crate::pipeline::foliage::RECORD_UNQUANTISED.with(|r| r.get()) {
        1
    } else {
        n
    };
    if n == 1 {
        return place(0..counts.len());
    }
    // The threads of a round wait for each other, so parts are even in leaves.
    let (all, mut sum) = (counts.iter().sum::<usize>(), 0);
    let mut ends = vec![0];
    for (limb, count) in counts.iter().enumerate() {
        sum += count;
        let done = sum * n * ROUNDS / all;
        ends.resize(ends.len().max(done + 1), limb + 1);
    }
    let round = |r: usize| {
        let mut parts = apart(n, |i| place(ends[r * n + i]..ends[r * n + i + 1]))?;
        let first = parts.remove(0);
        first.join(parts)
    };
    let mut all = round(0)?;
    for r in 1..ROUNDS {
        all = all.join(vec![round(r)?])?;
    }
    Ok(all)
}

/// The wood a leaf stands on.
pub(super) struct Twig {
    pub tangent: Vec3,
    pub normal: Vec3,
    /// How far the end of the shoot draws its leaves together.
    pub tuft: f64,
}

impl Twig {
    /// The side, axis and face of a leaf at `at` on `side` of the twig, by
    /// the law the stations of an ungrown crown read, scatter and all.
    pub fn leaf(&self, at: Vec3, side: Vec3, key: u64, p: &CanopyParams) -> [Vec3; 3] {
        let tangent = self.tangent;
        let mut heading = axis(at, side.normalized(), tangent, *p);
        if self.tuft > 0. {
            let tucked = heading + tangent * (2. * self.tuft);
            heading = if tucked.length_squared() > 1e-12 {
                tucked.normalized()
            } else {
                tangent
            };
        }
        let mut rng = Rng::new((key ^ (key >> 32)) as u32);
        drawn(heading, [Vec3::Y, tangent, self.normal], p, &mut rng).0
    }
}

/// How a crown between two seasons tells its older leaves from its new ones.
pub(super) struct Cohort {
    pub mixed: bool,
    /// The share of leaves that live past their first year.
    pub retained: f64,
    pub keep: f64,
    pub scale: f64,
    pub senescence: f32,
}

/// The leaves placed so far, each with the twig and the key it was asked for.
pub(super) struct Placed {
    pub instances: Instances,
    pub owners: Option<Vec<u32>>,
    pub keys: Option<Vec<u64>>,
    /// Where each was laid, before it was stored.
    pub laid: Option<Vec<[f32; 3]>>,
    /// The flower buds in the leaves' axils, where they are asked for.
    pub axils: Option<Vec<Axil>>,
    /// How many a full crown draws of the leaves asked for so far.
    pub full: usize,
    pub cohort: Option<Cohort>,
}

impl Placed {
    /// Room for `leaves`, with the stores that `(sky, owners, keys, laid)` ask for.
    pub fn new(
        reference: Reference,
        leaves: usize,
        (sky, owners, keys, laid): (bool, bool, bool, bool),
        cohort: Option<Cohort>,
    ) -> Result<Self> {
        let mut placed = Self {
            instances: Instances::new(reference),
            owners: owners.then(Vec::new),
            keys: keys.then(Vec::new),
            laid: laid.then(Vec::new),
            axils: None,
            full: 0,
            cohort,
        };
        placed.reserve(leaves, sky)?;
        Ok(placed)
    }

    /// Room for `leaves` in all, in every store this crown keeps.
    fn reserve(&mut self, leaves: usize, sky: bool) -> Result<()> {
        reserve(&mut self.instances.leaves, leaves, "foliage instances")?;
        if sky {
            let store = &mut self.instances.sky_visibility;
            reserve(store, leaves, "foliage sky visibility")?;
        }
        if let Some(v) = &mut self.owners {
            reserve(v, leaves, "foliage motion owners")?;
        }
        if let Some(v) = &mut self.keys {
            reserve(v, leaves, "foliage growth keys")?;
        }
        if let Some(v) = &mut self.laid {
            reserve(v, leaves, "foliage places")?;
        }
        Ok(())
    }

    /// Takes the leaves of the parts after this one, in their order.
    fn join(mut self, rest: Vec<Self>) -> Result<Self> {
        let leaves = |p: &Self| p.instances.leaves.len();
        let sky = rest.iter().any(|p| !p.instances.sky_visibility.is_empty());
        self.reserve(leaves(&self) + rest.iter().map(leaves).sum::<usize>(), sky)?;
        for mut next in rest {
            let (all, own) = (&mut self.instances, &mut next.instances);
            all.leaves.append(&mut own.leaves);
            all.sky_visibility.append(&mut own.sky_visibility);
            #[cfg(test)]
            all.unquantised.append(&mut own.unquantised);
            if let (Some(all), Some(own)) = (&mut self.owners, &mut next.owners) {
                all.append(own);
            }
            if let (Some(all), Some(own)) = (&mut self.keys, &mut next.keys) {
                all.append(own);
            }
            if let (Some(all), Some(own)) = (&mut self.laid, &mut next.laid) {
                all.append(own);
            }
            if let (Some(all), Some(own)) = (&mut self.axils, &mut next.axils) {
                reserve(all, all.len() + own.len(), "axillary buds")?;
                all.append(own);
            }
            self.full += next.full;
        }
        Ok(self)
    }

    /// Stores the leaf unless the season has dropped it or the crown's
    /// detail omits it.
    #[allow(clippy::too_many_arguments)]
    pub fn put(
        &mut self,
        at: Vec3,
        frame: [Vec3; 3],
        scale: f64,
        key: u64,
        owner: u32,
        sky: Option<f64>,
        (shed, omit): (bool, bool),
    ) {
        let [x, y, z] = frame.map(|a| [a.x, a.y, a.z].map(|v| v as f32 * scale as f32));
        let mut m = [
            x[0],
            x[1],
            x[2],
            0.,
            y[0],
            y[1],
            y[2],
            0.,
            z[0],
            z[1],
            z[2],
            0.,
            at.x as f32,
            at.y as f32,
            at.z as f32,
            1.,
        ];
        let sky = sky.map(quantize_sky_visibility);
        if let (Some(c), false) = (&self.cohort, shed) {
            let turn = leaf_turn(self.instances.reference.pack(&m)[0]);
            let (light, retained) = (sky.map_or(1., |s| f32::from(s) / 255.), c.retained as f32);
            let mut drop = leaf_senescence(c.senescence, light, turn, retained) >= 1.;
            if c.mixed && !persistent(turn, retained) {
                let emergence = (c.keep - c.retained) / (1. - c.retained);
                drop |= unit_f64(key_mix(key, 21, 22, 23)) >= emergence;
                for value in &mut m[..12] {
                    *value *= c.scale as f32;
                }
            }
            if drop {
                self.full -= 1;
                return;
            }
        }
        if omit {
            return;
        }
        match sky {
            Some(sky) => self.instances.push_with_sky(&m, sky),
            None => self.instances.push(&m),
        }
        if let Some(leaf) = self.instances.leaves.last_mut() {
            *leaf = keyed(*leaf, (key ^ (key >> 32)) as u32);
        }
        if let Some(owners) = &mut self.owners {
            owners.push(owner);
        }
        if let Some(keys) = &mut self.keys {
            keys.push(key);
        }
        if let Some(laid) = &mut self.laid {
            laid.push(crate::pipeline::foliage::laid_at(at));
        }
    }
}
