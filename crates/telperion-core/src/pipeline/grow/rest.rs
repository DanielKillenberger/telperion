//! A growing tree between two of its years, written small. What a rule gives
//! back bit for bit is left out and what it does not is stored as it is, so a
//! tree that rested is the tree that did not, field for field.

use super::arena::{Arena, Cohort, Segment};
use super::engine::GrowthSession;
use super::propose::continuation_key;
use crate::{Error, Result};

/// In place of a cohort's count: the cohort follows whole.
const WHOLE: u16 = u16::MAX;
/// The bytes of such a cohort, and of any other.
const WHOLE_BYTES: usize = 24;
const SHORT_BYTES: usize = 4;

/// The segments and cohorts of a session, small.
pub struct Small {
    pub(super) segs: Box<[u8]>,
    pub(super) count: usize,
    pub(super) cohorts: Box<[u8]>,
}

impl Small {
    /// Moves them out of `session`. Without the room for it they stay there.
    pub(crate) fn take(session: &mut GrowthSession) -> Result<Self> {
        let small = Self {
            segs: write_segments(session)?,
            count: session.arena.segs.len(),
            cohorts: write_cohorts(session)?,
        };
        Self::leave(session);
        Ok(small)
    }

    /// Lets go of what `give` gave.
    pub(crate) fn leave(session: &mut GrowthSession) {
        session.arena.segs = Vec::new();
        session.arena.cohorts = Vec::new();
    }

    pub(crate) fn held(&self) -> usize {
        self.segs.len() + self.cohorts.len()
    }

    /// Gives them back to the session they came from. Without the room for it
    /// nothing has changed.
    pub(crate) fn give(&self, session: &mut GrowthSession) -> Result<()> {
        let mut segs = read_segments(session, self.count, &self.segs)?;
        let cohorts = read_cohorts(session, &mut segs, &self.cohorts)?;
        session.arena.segs = segs;
        session.arena.cohorts = cohorts;
        Ok(())
    }
}

fn room<T>(count: usize) -> Result<Vec<T>> {
    let mut out = Vec::new();
    out.try_reserve_exact(count)
        .map_err(|_| no_room(count * size_of::<T>()))?;
    Ok(out)
}

fn no_room(needed: usize) -> Error {
    Error::Memory {
        store: "resting tree",
        needed: needed as u64,
    }
}

/// The fields of a segment that a rule gives, in the order they are given: each
/// may build on those before it. Beside each, the bytes it takes where the rule
/// does not hold.
const WIDTH: [usize; 7] = [2, 8, 4, 8, 8, 4, 8];

fn held(s: &Segment) -> [u64; 7] {
    [
        u64::from(s.birth_year),
        s.key,
        u64::from(s.recruitment.to_bits()),
        s.pa.to_bits(),
        s.path_len.to_bits(),
        u64::from(s.drive.to_bits()),
        s.dormant_buds.to_bits(),
    ]
}

fn set(s: &mut Segment, field: usize, bits: u64) {
    match field {
        0 => s.birth_year = bits as u16,
        1 => s.key = bits,
        2 => s.recruitment = f32::from_bits(bits as u32),
        3 => s.pa = f64::from_bits(bits),
        4 => s.path_len = f64::from_bits(bits),
        5 => s.drive = f32::from_bits(bits as u32),
        _ => s.dormant_buds = f64::from_bits(bits),
    }
}

/// What `field` of `s` is if `s` carries its parent on by a year, uncut.
fn given(session: &GrowthSession, parent: &Segment, s: &Segment, field: usize) -> u64 {
    let traits = session.traits();
    match field {
        0 => u64::from(parent.birth_year.wrapping_add(1)),
        1 => continuation_key(parent.key, s.birth_year),
        2 => u64::from(parent.recruitment.to_bits()),
        3 => traits.pa_step_yr(parent.pa, &session.mc).to_bits(),
        4 => (parent.path_len + s.length).to_bits(),
        5 => u64::from(parent.child_drive(s.key, s.order).to_bits()),
        _ => {
            let kept = (1.0 - traits.bud_decay_rate).max(0.0);
            let years = u32::from(s.birth_year)..session.committed();
            let stock = traits.bud_stock_per_m * s.length;
            years.fold(stock, |buds, _| buds * kept).to_bits()
        }
    }
}

/// The most leaf a segment carried as whole shoots, and the steps its sum was
/// rounded away from them.
fn peak_shoots(leaf: f64, peak: f64) -> Option<(u32, i16)> {
    let shoots = (peak / leaf).round() as u32;
    let off = peak
        .to_bits()
        .wrapping_sub(peak_leaf(leaf, shoots, 0).to_bits());
    let off = i16::try_from(off as i64).ok()?;
    Some((shoots, off))
}

fn peak_leaf(leaf: f64, shoots: u32, off: i16) -> f64 {
    let whole = (f64::from(shoots) * leaf).to_bits();
    f64::from_bits(whole.wrapping_add_signed(i64::from(off)))
}

/// Set in a segment's first byte beside the rules that hold: its peak is
/// written as whole shoots.
const PEAK: u8 = 1 << WIDTH.len();

fn write_segments(session: &GrowthSession) -> Result<Box<[u8]>> {
    let segs = &session.arena().segs;
    let mut out: Vec<u8> = room(size_of::<Segment>() * segs.len())?;
    let none = Segment::default();
    for (i, s) in segs.iter().enumerate() {
        let parent = segs[..i].get(s.parent as usize).unwrap_or(&none);
        let peak = peak_shoots(session.traits().fine_shoot_leaf_m2, s.peak_distal_leaf);
        let tag = out.len();
        out.push(if peak.is_some() { PEAK } else { 0 });
        out.extend(s.parent.to_le_bytes());
        for v in [s.base, s.tip, s.heading, s.side].as_flattened() {
            out.extend(v.to_le_bytes());
        }
        for v in [s.length, s.section, s.sapwood] {
            out.extend(v.to_le_bytes());
        }
        out.extend(s.cohort_len.to_le_bytes());
        out.extend([s.debt_years, s.order, s.flags, s.wound]);
        if let Some((shoots, off)) = peak {
            out.extend(shoots.to_le_bytes());
            out.extend(off.to_le_bytes());
        } else {
            out.extend(s.peak_distal_leaf.to_le_bytes());
        }
        for (field, bits) in held(s).into_iter().enumerate() {
            if given(session, parent, s, field) == bits {
                out[tag] |= 1 << field;
            } else {
                out.extend(&bits.to_le_bytes()[..WIDTH[field]]);
            }
        }
    }
    Ok(out.into_boxed_slice())
}

fn read_segments(session: &GrowthSession, count: usize, mut from: &[u8]) -> Result<Vec<Segment>> {
    let mut segs: Vec<Segment> = room(count)?;
    let none = Segment::default();
    while !from.is_empty() {
        let [tag] = take(&mut from);
        let mut s = Segment {
            parent: u32::from_le_bytes(take(&mut from)),
            ..none
        };
        for v in [&mut s.base, &mut s.tip, &mut s.heading, &mut s.side] {
            *v = [(); 3].map(|()| f32::from_le_bytes(take(&mut from)));
        }
        for v in [&mut s.length, &mut s.section, &mut s.sapwood] {
            *v = f64::from_le_bytes(take(&mut from));
        }
        s.cohort_len = u16::from_le_bytes(take(&mut from));
        [s.debt_years, s.order, s.flags, s.wound] = take(&mut from);
        s.peak_distal_leaf = if tag & PEAK != 0 {
            let shoots = u32::from_le_bytes(take(&mut from));
            let off = i16::from_le_bytes(take(&mut from));
            peak_leaf(session.traits().fine_shoot_leaf_m2, shoots, off)
        } else {
            f64::from_le_bytes(take(&mut from))
        };
        let parent = segs.get(s.parent as usize).unwrap_or(&none);
        for (field, width) in WIDTH.into_iter().enumerate() {
            let bits = if tag & 1 << field != 0 {
                given(session, parent, &s, field)
            } else {
                let (raw, rest) = from.split_at(width);
                from = rest;
                raw.iter()
                    .rev()
                    .fold(0, |bits, b| bits << 8 | u64::from(*b))
            };
            set(&mut s, field, bits);
        }
        segs.push(s);
    }
    Ok(segs)
}

/// The leaf and wood that `count` whole shoots of `birth_year` carry.
fn whole_shoots(session: &GrowthSession, birth_year: u16, count: u32) -> Option<[f64; 2]> {
    let wood = session.shoot_wood.get(usize::from(birth_year))?;
    let leaf = session.traits().fine_shoot_leaf_m2;
    Some([f64::from(count) * leaf, f64::from(count) * wood])
}

fn write_cohorts(session: &GrowthSession) -> Result<Box<[u8]>> {
    let arena: &Arena = session.arena();
    let all = arena.cohorts.len();
    let mut out: Vec<u8> = room(SHORT_BYTES * all)?;
    let live = (0..arena.segs.len()).flat_map(|i| arena.seg_cohorts(i));
    for (i, c) in live.enumerate() {
        out.extend(c.birth_year.to_le_bytes());
        let held = [c.leaf_area, c.wood_vol].map(f64::to_bits);
        let count = u16::try_from(c.shoot_count).unwrap_or(WHOLE);
        let given = whole_shoots(session, c.birth_year, c.shoot_count);
        if count != WHOLE && given.map(|x| x.map(f64::to_bits)) == Some(held) {
            out.extend(count.to_le_bytes());
        } else {
            // Few come whole. The room of those after it stays theirs.
            let more = WHOLE_BYTES + SHORT_BYTES * (all - i);
            out.try_reserve(more).map_err(|_| no_room(more))?;
            out.extend(WHOLE.to_le_bytes());
            out.extend(c.shoot_count.to_le_bytes());
            out.extend(held.into_iter().flat_map(u64::to_le_bytes));
        }
    }
    Ok(out.into_boxed_slice())
}

fn read_cohorts(
    session: &GrowthSession,
    segs: &mut [Segment],
    mut from: &[u8],
) -> Result<Vec<Cohort>> {
    let count = segs.iter().map(|s| usize::from(s.cohort_len)).sum();
    let mut cohorts = room(count)?;
    while !from.is_empty() {
        let birth_year = u16::from_le_bytes(take(&mut from));
        let count = u16::from_le_bytes(take(&mut from));
        let (shoot_count, [leaf_area, wood_vol]) = if count == WHOLE {
            let count = u32::from_le_bytes(take(&mut from));
            let mut whole = || f64::from_le_bytes(take(&mut from));
            (count, [whole(), whole()])
        } else {
            let count = u32::from(count);
            let given = whole_shoots(session, birth_year, count);
            (
                count,
                given.expect("its year was known when it was written"),
            )
        };
        cohorts.push(Cohort {
            birth_year,
            shoot_count,
            leaf_area,
            wood_vol,
        });
    }
    let mut start = 0;
    for s in segs {
        s.cohort_start = start;
        start += u32::from(s.cohort_len);
    }
    Ok(cohorts)
}

/// The next `N` bytes.
pub(super) fn take<const N: usize>(from: &mut &[u8]) -> [u8; N] {
    let (next, rest) = from.split_first_chunk().expect("written whole");
    *from = rest;
    *next
}

#[cfg(all(test, feature = "geometry"))]
#[path = "rest_tests.rs"]
mod tests;
