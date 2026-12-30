//! A resting tree as bytes, to be taken up by another worker: all of its
//! session but what `GrowthSession::begin` gives any tree of its family.

use super::arena::{Arena, ArenaStocks};
use super::autumn::{Autumn, Bore, Flowered};
use super::bark::Rod;
use super::competition::{CrownSummary, ExternalCanopy};
use super::dead::DeadPiece;
use super::engine::GrowthSession;
use super::light::LightField;
use super::rest::{take, Small};
use super::rings::{Rings, Sawn, Taper};
use super::stance::{Shared, Shot, Side};
use super::storage::Scar;
use super::trim::{Stroke, Trim, TwigEnd};
use super::twigs::{Limb, SegSpan};
use super::unfolded::{Hung, Uncut, Unfolded};
use super::wood::Wood;
use crate::tree::{Before, Coat, CutTool, Drawn, Grain, Stood};
use crate::{Error, Result};

/// A value written as its own bits.
trait Plain: Sized {
    /// The bytes `put` writes, the same for every value of a type.
    fn bytes(&self) -> usize {
        size_of::<Self>()
    }
    fn put(&self, out: &mut Vec<u8>);
    fn get(from: &mut &[u8]) -> Self;
    fn put_each(all: &[Self], out: &mut Vec<u8>) {
        all.iter().for_each(|x| x.put(out));
    }
    fn get_each(count: usize, from: &mut &[u8], all: &mut Vec<Self>) {
        all.extend((0..count).map(|_| Self::get(from)));
    }
}

macro_rules! plain {
    ($($number:ty)*) => {$(
        impl Plain for $number {
            fn put(&self, out: &mut Vec<u8>) {
                out.extend(self.to_le_bytes());
            }
            fn get(from: &mut &[u8]) -> Self {
                Self::from_le_bytes(take(from))
            }
            // A tree is mostly long lists of numbers: these copy them in one go.
            fn put_each(all: &[Self], out: &mut Vec<u8>) {
                let start = out.len();
                out.resize(start + size_of_val(all), 0);
                let to = out[start..].chunks_exact_mut(size_of::<Self>());
                to.zip(all).for_each(|(to, x)| to.copy_from_slice(&x.to_le_bytes()));
            }
            fn get_each(count: usize, from: &mut &[u8], all: &mut Vec<Self>) {
                let (these, rest) = from.split_at(count * size_of::<Self>());
                let numbers = these.chunks_exact(size_of::<Self>());
                all.extend(numbers.map(|x| Self::from_le_bytes(x.try_into().unwrap())));
                *from = rest;
            }
        }
    )*};
    ($($name:ident { $($field:tt),* })*) => {$(
        impl Plain for $name {
            fn bytes(&self) -> usize {
                0 $(+ self.$field.bytes())*
            }
            fn put(&self, out: &mut Vec<u8>) {
                let Self { $($field: _),* } = self;
                $(self.$field.put(out);)*
            }
            fn get(from: &mut &[u8]) -> Self {
                Self { $($field: Plain::get(from)),* }
            }
        }
    )*};
}
plain!(u8 u16 i16 u32 i32 u64 f32 f64);
plain! {
    ArenaStocks { b_wood, b_fine, b_croot, b_leaf, b_froot, total }
    CrownSummary { center, radius, half_height, leaf_area, extinction_k }
    ExternalCanopy { 0 }
    Wood { gap, base, top, depth }
    Scar { parent, station, heading, radius, year }
    DeadPiece {
        on, on_dead, onward, key, year, at, off, way, side, radius, tip, wide, born,
        rings, heartwood, saw
    }
    Trim { seg, share }
    TwigEnd { seg, length, run, saw }
    Hung { key, lever, length, order }
    Stroke { plane, year, tool, grain, drawn }
    Taper { reach, lost }
    Drawn { girth, aside }
    Sawn { seg, year, heartwood, taper, drawn, plane, tool, seed, grain }
    CutTool {
        stroke, stroke_spacing, stroke_radius, step, hinge, chip, chip_lean, roof, splinter,
        splinter_width, torn_bark
    }
    Grain { rays, bark, spiral }
    Coat { stem, run, girth, axis }
    Limb { key, pa, order, birth_year, length, radius, middle, shoots, leaf, ends, bare }
    SegSpan { p0, pm, p1, end }
    Rod { from, to, radius, on, key }
    Flowered { key, lit, radius, buds, ended }
    Shared { radius, gradient, level, pipe }
    Side { way, turned }
    Bore { seg, shoots, shared, side }
    Shot { long, height, out, way }
}

impl Plain for bool {
    fn put(&self, out: &mut Vec<u8>) {
        u8::from(*self).put(out);
    }
    fn get(from: &mut &[u8]) -> Self {
        u8::get(from) != 0
    }
}

impl Plain for usize {
    fn bytes(&self) -> usize {
        size_of::<u64>() // also where a `usize` is four
    }
    fn put(&self, out: &mut Vec<u8>) {
        (*self as u64).put(out);
    }
    fn get(from: &mut &[u8]) -> Self {
        u64::get(from) as usize
    }
}

impl<A: Plain, B: Plain> Plain for (A, B) {
    fn bytes(&self) -> usize {
        self.0.bytes() + self.1.bytes()
    }
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
        self.1.put(out);
    }
    fn get(from: &mut &[u8]) -> Self {
        (A::get(from), B::get(from))
    }
}

impl<T: Plain, const N: usize> Plain for [T; N] {
    fn bytes(&self) -> usize {
        self.iter().map(T::bytes).sum()
    }
    fn put(&self, out: &mut Vec<u8>) {
        T::put_each(self, out);
    }
    fn get(from: &mut &[u8]) -> Self {
        std::array::from_fn(|_| T::get(from))
    }
    fn put_each(all: &[Self], out: &mut Vec<u8>) {
        T::put_each(all.as_flattened(), out);
    }
}

fn no_room(needed: usize) -> Error {
    Error::Memory {
        store: "carried tree",
        needed: needed as u64,
    }
}

/// Writes nothing before there is room for all of it.
#[cfg_attr(target_arch = "wasm32", inline(never))]
fn put_one<T: Plain>(out: &mut Vec<u8>, one: &T) -> Result<()> {
    let needed = one.bytes();
    out.try_reserve(needed).map_err(|_| no_room(needed))?;
    one.put(out);
    Ok(())
}

fn put_all<T: Plain>(out: &mut Vec<u8>, all: &[T]) -> Result<()> {
    put_one(out, &all.len())?;
    let needed = all.len() * all.first().map_or(0, T::bytes);
    out.try_reserve(needed).map_err(|_| no_room(needed))?;
    T::put_each(all, out);
    Ok(())
}

fn get_all<T: Plain>(from: &mut &[u8]) -> Result<Vec<T>> {
    let count = usize::get(from);
    let mut all = Vec::new();
    all.try_reserve_exact(count)
        .map_err(|_| no_room(count * size_of::<T>()))?;
    T::get_each(count, from, &mut all);
    Ok(all)
}

fn get_rings(from: &mut &[u8]) -> Result<Rings> {
    let count = usize::get(from);
    let mut years = Vec::new();
    years
        .try_reserve_exact(count)
        .map_err(|_| no_room(count * size_of::<Vec<u8>>()))?;
    for _ in 0..count {
        years.push(get_all(from)?);
    }
    Ok(Rings::from_years(years))
}

/// Only a tree that was cut writes more than that it was not.
fn put_stood(out: &mut Vec<u8>, stood: &Before) -> Result<()> {
    let Some(stood) = stood.a_cut() else {
        return put_all::<[f64; 5]>(out, &[]);
    };
    let year = f64::from(stood.year);
    put_all(
        out,
        &[[stood.height, stood.stem, stood.volume, stood.crown, year]],
    )?;
    put_all(out, &stood.coats)
}

fn get_stood(from: &mut &[u8]) -> Result<Before> {
    let known: Vec<[f64; 5]> = get_all(from)?;
    let Some(&[height, stem, volume, crown, year]) = known.first() else {
        return Ok(Before::default());
    };
    let stood = Stood {
        height,
        stem,
        volume,
        crown,
        coats: get_all(from)?,
        year: year as u32,
    };
    Ok(stood.into())
}

/// Only a tree cut since its last spring writes more than that it was not.
fn put_unfolded(out: &mut Vec<u8>, leaves: Option<&Unfolded>) -> Result<()> {
    put_one(out, &leaves.is_some())?;
    let Some(Unfolded {
        leaf,
        reach,
        spread,
        spread_whole,
        all,
        wood,
        limbs,
        hung,
    }) = leaves
    else {
        return Ok(());
    };
    put_all(out, leaf)?;
    put_all(out, wood)?;
    put_all(out, hung)?;
    put_one(out, &[*reach, *spread, *spread_whole])?;
    put_one(out, all)?;
    put_one(out, &limbs.len())?;
    for limb in limbs {
        let Uncut {
            limb,
            leaf,
            span,
            heading,
            side,
            flank,
            joints,
            radius,
            sawn,
            held,
        } = limb;
        put_one(out, limb)?;
        put_one(out, leaf)?;
        put_one(out, span)?;
        put_one(out, &[*heading, *side])?;
        put_one(out, flank)?;
        put_all(out, joints)?;
        put_one(out, radius)?;
        put_one(out, sawn)?;
        put_all(out, held)?;
    }
    Ok(())
}

fn get_unfolded(from: &mut &[u8]) -> Result<Option<Unfolded>> {
    if !bool::get(from) {
        return Ok(None);
    }
    let leaf = get_all(from)?;
    let wood = get_all(from)?;
    let hung = get_all(from)?;
    let [reach, spread, spread_whole] = Plain::get(from);
    let all = Plain::get(from);
    let count = usize::get(from);
    let mut limbs = Vec::new();
    limbs
        .try_reserve_exact(count)
        .map_err(|_| no_room(count * size_of::<Uncut>()))?;
    for _ in 0..count {
        let (limb, leaf, span) = (Plain::get(from), Plain::get(from), Plain::get(from));
        let [heading, side] = Plain::get(from);
        limbs.push(Uncut {
            limb,
            leaf,
            span,
            heading,
            side,
            flank: Plain::get(from),
            joints: get_all(from)?,
            radius: Plain::get(from),
            sawn: Plain::get(from),
            held: get_all(from)?,
        });
    }
    Ok(Some(Unfolded {
        leaf,
        reach,
        spread,
        spread_whole,
        all,
        wood,
        limbs,
        hung,
    }))
}

/// Only a tree that remembers last summer writes more than that it does not.
fn put_autumn(out: &mut Vec<u8>, autumn: Option<&Autumn>) -> Result<()> {
    put_one(out, &autumn.is_some())?;
    let Some(Autumn {
        reach,
        flowered,
        bore,
        shots,
        paired,
        cut,
    }) = autumn
    else {
        return Ok(());
    };
    put_one(out, reach)?;
    put_one(out, paired)?;
    put_one(out, &(cut.is_some(), *cut == Some(true)))?;
    put_all(out, flowered)?;
    put_all(out, bore)?;
    put_all(out, shots)
}

fn get_autumn(from: &mut &[u8]) -> Result<Option<Autumn>> {
    if !bool::get(from) {
        return Ok(None);
    }
    Ok(Some(Autumn {
        reach: Plain::get(from),
        paired: Plain::get(from),
        cut: match Plain::get(from) {
            (true, kept) => Some(kept),
            (false, _) => None,
        },
        flowered: get_all(from)?,
        bore: get_all(from)?,
        shots: get_all(from)?,
    }))
}

/// `session` and its `small` part as bytes. A tree among occluders is refused,
/// and so is one whose last year ran out of memory before its end.
pub(crate) fn write(session: &GrowthSession, small: &Small) -> Result<Vec<u8>> {
    // Every field is named, so that a new one is written or left out knowingly.
    let GrowthSession {
        // What the family and its seed give.
        traits: _,
        mc: _,
        site_sky: _,
        wall_nearness: _,
        // What a year works in, and let go of at its end.
        deposits: _,
        light_scratch: _,
        solver_scratch: _,
        sag_scratch: _,
        arena,
        stocks,
        c_res,
        alive,
        age,
        max_eps_flow,
        max_eps_stock,
        external,
        occluders,
        committed_external,
        committed_occluders,
        last_light,
        pending_creep,
        borne,
        shoot_wood,
        climate_z,
    } = session;
    let Arena {
        segs: _, // in `small`
        cohorts: _,
        storage,
        scars,
        dead,
        dead_rings,
        reiter,
        root_frames,
        trims,
        twig_ends,
        saws,
        rings,
        sawn,
        stood,
        unfolded,
        autumn,
    } = arena;
    let LightField {
        low,
        size,
        light,
        density,
        node_count,
        external: lit_external,
        occluders: lit_occluders,
        wood,
        rays13,
    } = last_light;
    if pending_creep.is_some() {
        return Err(Error::InvalidInput("carrying a tree in an unfinished year"));
    }
    if ![occluders, committed_occluders, lit_occluders]
        .map(|o| o.is_empty())
        .iter()
        .all(|e| *e)
    {
        return Err(Error::InvalidInput("carrying a tree among occluders"));
    }
    let mut out = Vec::new();
    put_one(&mut out, age)?;
    put_one(&mut out, alive)?;
    put_one(&mut out, stocks)?;
    put_one(
        &mut out,
        &[*c_res, *max_eps_flow, *max_eps_stock, *climate_z],
    )?;
    put_all(&mut out, shoot_wood)?;
    put_one(&mut out, &small.count)?;
    put_all(&mut out, &small.segs)?;
    put_all(&mut out, &small.cohorts)?;
    put_all(&mut out, storage)?;
    put_all(&mut out, scars)?;
    put_all(&mut out, dead)?;
    put_all(&mut out, dead_rings)?;
    put_all(&mut out, reiter)?;
    put_all(&mut out, root_frames)?;
    put_all(&mut out, trims)?;
    put_all(&mut out, twig_ends)?;
    put_all(&mut out, saws)?;
    put_one(&mut out, &rings.years().len())?;
    for year in rings.years() {
        put_all(&mut out, year)?;
    }
    put_all(&mut out, sawn)?;
    put_stood(&mut out, stood)?;
    put_unfolded(&mut out, unfolded.as_deref())?;
    put_autumn(&mut out, autumn.as_deref())?;
    put_all(&mut out, borne)?;
    put_all(&mut out, external)?;
    put_all(&mut out, committed_external)?;
    put_one(&mut out, low)?;
    put_one(&mut out, size)?;
    put_one(&mut out, node_count)?;
    put_one(&mut out, rays13)?;
    put_all(&mut out, light)?;
    put_all(&mut out, density)?;
    put_all(&mut out, lit_external)?;
    put_all(&mut out, wood.as_slice())?;
    Ok(out)
}

/// Makes `seedling`, a session of the same family just begun, the tree that
/// was written, and returns its small part. What follows it stays in `from`.
pub(crate) fn read(seedling: &mut GrowthSession, from: &mut &[u8]) -> Result<Small> {
    let s = seedling;
    s.age = Plain::get(from);
    s.alive = Plain::get(from);
    s.stocks = Plain::get(from);
    [s.c_res, s.max_eps_flow, s.max_eps_stock, s.climate_z] = Plain::get(from);
    s.shoot_wood = get_all(from)?;
    let small = Small {
        count: Plain::get(from),
        segs: get_all(from)?.into_boxed_slice(),
        cohorts: get_all(from)?.into_boxed_slice(),
    };
    s.arena = Arena {
        segs: Vec::new(),
        cohorts: Vec::new(),
        storage: get_all(from)?,
        scars: get_all(from)?,
        dead: get_all(from)?,
        dead_rings: get_all(from)?,
        reiter: get_all(from)?,
        root_frames: get_all(from)?,
        trims: get_all(from)?,
        twig_ends: get_all(from)?,
        saws: get_all(from)?,
        rings: get_rings(from)?,
        sawn: get_all(from)?,
        stood: get_stood(from)?,
        unfolded: get_unfolded(from)?.map(Into::into),
        autumn: get_autumn(from)?.map(Into::into),
    };
    s.borne = get_all(from)?;
    s.external = get_all(from)?;
    s.committed_external = get_all(from)?;
    s.last_light = LightField {
        low: Plain::get(from),
        size: Plain::get(from),
        node_count: Plain::get(from),
        rays13: Plain::get(from),
        light: get_all(from)?,
        density: get_all(from)?,
        external: get_all(from)?,
        occluders: Default::default(),
        wood: get_all(from)?.pop(),
    };
    Ok(small)
}

#[cfg(all(test, feature = "geometry"))]
#[path = "carry_tests.rs"]
mod tests;
