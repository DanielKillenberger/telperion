//! One array of an arena page, with the holes replaced trees left in it and
//! the ranges the GPU has not seen yet (fast-live-forest-growth).
//!
//! A growing forest replaces a tree every few milliseconds. Appending each
//! new state and repacking the whole arena once half of it was dead copied
//! every live tree dozens of times over a valley's growth. Here a replaced
//! tree's range becomes a hole, neighbouring holes merge, a hole at the end
//! shortens the array, and the next tree that fits takes the tightest hole.
//! Only the ranges written since the last sync are uploaded.
use std::ops::Range;

use bytemuck::Pod;

use super::{reserve, sync_slice};
use crate::{buffer::Owned, device::Gpu};

/// Past this many separate dirty ranges one upload of their hull is cheaper
/// than the bookkeeping.
const DIRTY_RANGES: usize = 64;

pub(crate) struct Stream<T> {
    pub(crate) cpu: Vec<T>,
    /// Free ranges in ascending order; none touch each other or the end.
    holes: Vec<Range<u32>>,
    dirty: Vec<Range<u32>>,
    gpu: Option<Owned>,
}

/// Where a run of items goes in one stream: a hole, or its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    Hole { index: usize, spare: u32 },
    End,
}

impl<T: Pod> Stream<T> {
    pub(crate) fn new() -> Self {
        Self {
            cpu: Vec::new(),
            holes: Vec::new(),
            dirty: Vec::new(),
            gpu: None,
        }
    }

    /// The tightest hole holding `count` items, else the end while the array
    /// stays within `cap` items. An empty array takes any count: a tree
    /// larger than a page still gets a page of its own.
    pub(crate) fn slot(&self, count: usize, cap: u64) -> Option<Slot> {
        if count == 0 {
            return Some(Slot::End);
        }
        let tightest = self
            .holes
            .iter()
            .enumerate()
            .filter(|(_, hole)| hole.len() >= count)
            .min_by_key(|(_, hole)| hole.len())
            .map(|(index, hole)| Slot::Hole {
                index,
                spare: (hole.len() - count) as u32,
            });
        let fits_end = self.cpu.is_empty() || (self.cpu.len() + count) as u64 <= cap;
        tightest.or(fits_end.then_some(Slot::End))
    }

    /// Writes `items` into `slot` and returns where they start.
    pub(crate) fn place(&mut self, slot: Slot, items: &[T]) -> u32 {
        let start = match slot {
            Slot::End => {
                #[cfg(test)]
                if self.cpu.len() + items.len() > self.cpu.capacity() {
                    crate::trace::moved(size_of_val(&self.cpu[..]));
                }
                self.cpu.extend_from_slice(items);
                self.cpu.len() - items.len()
            }
            Slot::Hole { index, .. } => {
                let hole = &mut self.holes[index];
                let start = hole.start as usize;
                hole.start += items.len() as u32;
                if hole.start == hole.end {
                    self.holes.remove(index);
                }
                self.cpu[start..start + items.len()].copy_from_slice(items);
                start
            }
        };
        self.mark(start as u32..(start + items.len()) as u32);
        start as u32
    }

    /// Gives `range` back. A hole reaching the end shortens the array.
    pub(crate) fn release(&mut self, range: Range<u32>) {
        if range.is_empty() {
            return;
        }
        let mut at = self.holes.partition_point(|hole| hole.start < range.start);
        let mut merged = range;
        if at > 0 && self.holes[at - 1].end == merged.start {
            at -= 1;
            merged.start = self.holes.remove(at).start;
        }
        if self
            .holes
            .get(at)
            .is_some_and(|next| next.start == merged.end)
        {
            merged.end = self.holes.remove(at).end;
        }
        if merged.end as usize == self.cpu.len() {
            self.cpu.truncate(merged.start as usize);
            self.dirty.retain_mut(|range| {
                range.end = range.end.min(merged.start);
                range.start < range.end
            });
        } else {
            self.holes.insert(at, merged);
        }
    }

    /// Items held by holes.
    pub(crate) fn spare(&self) -> u64 {
        self.holes.iter().map(|hole| hole.len() as u64).sum()
    }

    fn mark(&mut self, range: Range<u32>) {
        if range.is_empty() {
            return;
        }
        if let Some(last) = self.dirty.last_mut() {
            if last.end == range.start {
                last.end = range.end;
                return;
            }
        }
        self.dirty.push(range);
        if self.dirty.len() > DIRTY_RANGES {
            let start = self.dirty.iter().map(|r| r.start).min().unwrap_or(0);
            let end = self.dirty.iter().map(|r| r.end).max().unwrap_or(0);
            self.dirty.clear();
            self.dirty.push(start..end);
        }
    }

    /// Uploads what changed. Returns whether the buffer itself is new, which
    /// happens when the array outgrew it.
    pub(crate) fn sync(
        &mut self,
        gpu: &Gpu,
        label: &'static str,
        usage: wgpu::BufferUsages,
        hard_limit: u64,
    ) -> bool {
        if self.dirty.is_empty() {
            return false;
        }
        let bytes: &[u8] = bytemuck::cast_slice(&self.cpu);
        let needed = (bytes.len() as u64).max(4);
        let width = size_of::<T>();
        if let Some(buffer) = self.gpu.as_ref().filter(|b| needed <= b.size()) {
            for range in self.dirty.drain(..) {
                let (start, end) = (range.start as usize * width, range.end as usize * width);
                #[cfg(test)]
                crate::trace::moved(end - start);
                gpu.queue
                    .write_buffer(buffer, start as u64, &bytes[start..end]);
            }
            return false;
        }
        let usage = usage | wgpu::BufferUsages::COPY_DST;
        self.dirty.clear();
        #[cfg(test)]
        crate::trace::moved(bytes.len());
        sync_slice(gpu, &mut self.gpu, label, usage, bytes, 0, hard_limit)
    }

    /// Makes room for `needed` bytes the caller writes itself. Returns whether
    /// the buffer is new.
    pub(crate) fn reserve(
        &mut self,
        gpu: &Gpu,
        label: &'static str,
        needed: u64,
        hard_limit: u64,
    ) -> bool {
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST;
        reserve(gpu, &mut self.gpu, label, usage, needed, hard_limit)
    }

    pub(crate) fn buffer(&self) -> Option<&wgpu::Buffer> {
        self.gpu.as_deref()
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.gpu.as_ref().map_or(0, |buffer| buffer.size())
    }
}

/// The page and slots for a span of `need.0` and `need.1` items that must
/// share a page: holes before ends, then the least spare left behind.
/// `None` when no page takes both.
pub(crate) fn fit<'p, A: Pod, B: Pod>(
    pages: impl Iterator<Item = (&'p Stream<A>, &'p Stream<B>)>,
    need: (usize, usize),
    cap: (u64, u64),
) -> Option<(usize, Slot, Slot)> {
    let cost = |slot: Slot| match slot {
        Slot::Hole { spare, .. } => (0u32, u64::from(spare)),
        Slot::End => (1, 0),
    };
    pages
        .enumerate()
        .filter_map(|(page, (a, b))| {
            // An empty page takes a whole span whatever its size; a used one
            // only what both of its arrays still have room for.
            let empty = a.cpu.is_empty() && b.cpu.is_empty();
            let (cap_a, cap_b) = if empty { (u64::MAX, u64::MAX) } else { cap };
            Some((page, a.slot(need.0, cap_a)?, b.slot(need.1, cap_b)?))
        })
        .min_by_key(|&(_, a, b)| {
            let (a, b) = (cost(a), cost(b));
            (a.0 + b.0, a.1 + b.1)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(spans: &[u32]) -> (Stream<u32>, Vec<Range<u32>>) {
        let mut stream = Stream::new();
        let ranges = spans
            .iter()
            .enumerate()
            .map(|(id, &len)| {
                let start = stream.place(Slot::End, &vec![id as u32; len as usize]);
                start..start + len
            })
            .collect();
        (stream, ranges)
    }

    #[test]
    fn released_ranges_merge_shorten_the_end_and_refill_tightest_first() {
        let (mut stream, spans) = filled(&[4, 6, 3, 5, 2]);
        stream.release(spans[1].clone());
        stream.release(spans[3].clone());
        assert_eq!(stream.spare(), 11);
        // Six fits the first hole exactly; four takes the five, not the six.
        assert_eq!(stream.slot(4, 100), Some(Slot::Hole { index: 1, spare: 1 }));
        assert_eq!(stream.slot(6, 100), Some(Slot::Hole { index: 0, spare: 0 }));
        // The middle span joins both neighbours into one hole of fourteen.
        stream.release(spans[2].clone());
        assert_eq!(
            stream.slot(14, 100),
            Some(Slot::Hole { index: 0, spare: 0 })
        );
        // Freeing the last span reaches back through that hole to span 0.
        stream.release(spans[4].clone());
        assert_eq!((stream.cpu.len(), stream.spare()), (4, 0));
        assert_eq!(stream.cpu, [0; 4]);
        assert_eq!(stream.slot(7, 10), None);
        assert_eq!(stream.slot(6, 10), Some(Slot::End));
    }

    #[test]
    fn a_hole_is_rewritten_in_place_and_keeps_its_remainder() {
        let (mut stream, spans) = filled(&[3, 5, 3]);
        stream.release(spans[1].clone());
        let slot = stream.slot(2, 100).unwrap();
        assert_eq!(stream.place(slot, &[9, 9]), 3);
        assert_eq!(stream.cpu, [0, 0, 0, 9, 9, 1, 1, 1, 2, 2, 2]);
        assert_eq!(stream.spare(), 3);
        assert_eq!(stream.slot(3, 100), Some(Slot::Hole { index: 0, spare: 0 }));
    }

    #[test]
    fn a_span_goes_where_both_arrays_take_it() {
        let (mut a, spans_a) = filled(&[4, 4, 4]);
        let (b, _) = filled(&[2, 2, 2]);
        a.release(spans_a[1].clone());
        let empty_a = Stream::<u32>::new();
        let empty_b = Stream::<u32>::new();
        // Page 0 has a hole for the first array and room at the end for the
        // second; it beats the empty page, which would grow both.
        let pages = || [(&a, &b), (&empty_a, &empty_b)].into_iter();
        assert_eq!(
            fit(pages(), (3, 2), (100, 100)),
            Some((0, Slot::Hole { index: 0, spare: 1 }, Slot::End))
        );
        // Past the cap of the used page the span takes the empty one, whole.
        assert_eq!(
            fit(pages(), (30, 30), (12, 12)),
            Some((1, Slot::End, Slot::End))
        );
        assert_eq!(fit([(&a, &b)].into_iter(), (30, 30), (12, 12)), None);
    }
}
