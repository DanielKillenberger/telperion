//! One array of an arena page: which of its items are taken, and the buffer
//! that holds them.
//!
//! The items live on the card alone. A tree's are written there when it is
//! placed and never read back, so an array that outgrows its buffer has the
//! card copy what it holds into a larger one, and a tree costs the page its
//! own bytes however large the forest is.
//!
//! A growing forest replaces a tree every few milliseconds. Appending each
//! new state and repacking the whole arena once half of it was dead copied
//! every live tree dozens of times over a valley's growth. Here a replaced
//! tree's range becomes a hole, neighbouring holes merge, a hole at the end
//! shortens the array, and the next tree that fits takes the tightest hole
//! (fast-live-forest-growth).
use std::{marker::PhantomData, ops::Range};

use bytemuck::Pod;

use super::{clamped_alloc_size, enlarged, reserve};
use crate::{buffer::Owned, device::Gpu};

pub(crate) struct Stream<T> {
    label: &'static str,
    usage: wgpu::BufferUsages,
    /// Items up to the end of the last one taken.
    len: u32,
    /// Free ranges in ascending order; none touch each other or the end.
    holes: Vec<Range<u32>>,
    gpu: Option<Owned>,
    items: PhantomData<T>,
}

/// Where a run of items goes in one stream: a hole, or its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    Hole { index: usize, spare: u32 },
    End,
}

impl<T: Pod> Stream<T> {
    const WIDTH: u64 = size_of::<T>() as u64;

    pub(crate) fn new(label: &'static str, usage: wgpu::BufferUsages) -> Self {
        Self {
            label,
            // Copied out of when a larger one takes its place.
            usage: usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC,
            len: 0,
            holes: Vec::new(),
            gpu: None,
            items: PhantomData,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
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
        let fits_end = self.is_empty() || u64::from(self.len) + count as u64 <= cap;
        tightest.or(fits_end.then_some(Slot::End))
    }

    /// Takes `slot` for `count` items and returns where they start.
    pub(crate) fn seat(&mut self, slot: Slot, count: usize) -> u32 {
        let count = count as u32;
        match slot {
            Slot::End => {
                self.len += count;
                self.len - count
            }
            Slot::Hole { index, .. } => {
                let hole = &mut self.holes[index];
                let start = hole.start;
                hole.start += count;
                if hole.start == hole.end {
                    self.holes.remove(index);
                }
                start
            }
        }
    }

    /// Takes `slot` for `items` and hands them to the card: where they start,
    /// and whether the buffer is new. Without a card only the place is taken,
    /// as tests of the places have it.
    pub(crate) fn place(
        &mut self,
        gpu: Option<&Gpu>,
        hard_limit: u64,
        slot: Slot,
        items: &[T],
    ) -> (u32, bool) {
        let before = self.len;
        let start = self.seat(slot, items.len());
        let Some(gpu) = gpu.filter(|_| !items.is_empty()) else {
            return (start, false);
        };
        let fresh = self.hold(gpu, before, hard_limit);
        if let Some(buffer) = &self.gpu {
            #[cfg(test)]
            crate::trace::moved(size_of_val(items));
            let at = u64::from(start) * Self::WIDTH;
            gpu.queue
                .write_buffer(buffer, at, bytemuck::cast_slice(items));
        }
        (start, fresh)
    }

    /// Makes room for the whole array, of which the first `kept` items are in
    /// the buffer it has. Returns whether the buffer is new.
    fn hold(&mut self, gpu: &Gpu, kept: u32, hard_limit: u64) -> bool {
        let needed = u64::from(self.len) * Self::WIDTH;
        let (label, usage) = (self.label, self.usage);
        match &self.gpu {
            Some(old) if needed > old.size() => {
                let size = clamped_alloc_size(needed, hard_limit, true);
                let kept = u64::from(kept) * Self::WIDTH;
                self.gpu = Some(enlarged(gpu, old, label, usage, size, &[(0, 0, kept)]));
                true
            }
            _ => reserve(gpu, &mut self.gpu, label, usage, needed, hard_limit),
        }
    }

    /// Has the card copy `count` items from `from` of `other` to `to` here,
    /// where their place is already taken. Returns whether the buffer is new.
    pub(crate) fn copy(
        &mut self,
        (gpu, encoder): (&Gpu, &mut wgpu::CommandEncoder),
        hard_limit: u64,
        other: &Self,
        (from, to, count): (u32, u32, u32),
    ) -> bool {
        if count == 0 {
            return false;
        }
        let fresh = self.hold(gpu, 0, hard_limit);
        if let (Some(old), Some(new)) = (&other.gpu, &self.gpu) {
            let [from, to, bytes] = [from, to, count].map(|n| u64::from(n) * Self::WIDTH);
            encoder.copy_buffer_to_buffer(old, from, new, to, bytes);
        }
        fresh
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
        if merged.end == self.len {
            self.len = merged.start;
        } else {
            self.holes.insert(at, merged);
        }
    }

    /// Items held by holes.
    pub(crate) fn spare(&self) -> u64 {
        self.holes.iter().map(|hole| hole.len() as u64).sum()
    }

    /// Items a tree has.
    pub(crate) fn taken(&self) -> u64 {
        u64::from(self.len) - self.spare()
    }

    /// Makes room for `needed` bytes the caller writes itself. Returns whether
    /// the buffer is new.
    pub(crate) fn reserve(&mut self, gpu: &Gpu, needed: u64, hard_limit: u64) -> bool {
        let (label, usage) = (self.label, self.usage);
        reserve(gpu, &mut self.gpu, label, usage, needed, hard_limit)
    }

    pub(crate) fn buffer(&self) -> Option<&wgpu::Buffer> {
        self.gpu.as_deref()
    }

    pub(crate) fn bytes(&self) -> u64 {
        self.gpu.as_ref().map_or(0, |buffer| buffer.size())
    }

    /// What the card holds of the array.
    #[cfg(all(test, not(target_arch = "wasm32")))]
    pub(crate) fn read(&self, gpu: &Gpu) -> Vec<T> {
        let Some(buffer) = self.buffer().filter(|_| !self.is_empty()) else {
            return Vec::new();
        };
        let bytes =
            crate::buffer::read_first(gpu, buffer, u64::from(self.len) * Self::WIDTH).unwrap();
        bytemuck::pod_collect_to_vec(&bytes)
    }
}

/// `spans` in the order they are moved in: page by page, and as they come within
/// one. A page is let go once it has been moved, so little is held twice.
pub(in crate::forest) fn by_page<'a, S>(
    spans: impl Iterator<Item = &'a mut S>,
    page: impl Fn(&S) -> u32,
) -> Vec<&'a mut S> {
    let mut spans: Vec<_> = spans.collect();
    spans.sort_by_key(|span| page(span));
    spans
}

/// Has the card copy every span of the pages `old` to where `moves` says it
/// went, first where it was and then where it is. An old page is let go once
/// its last span has left it, and before the next copy is begun, which would
/// keep it: so that little is held twice.
pub(in crate::forest) fn settle<P, S>(
    gpu: &Gpu,
    old: Vec<P>,
    moves: &[(S, S)],
    page: impl Fn(&S) -> u32,
    mut copy: impl FnMut(&mut wgpu::CommandEncoder, &P, &S, &S),
) {
    let page = |span: &S| page(span) as usize;
    let mut left = vec![0; old.len()];
    for (from, _) in moves {
        left[page(from)] += 1;
    }
    let held = |(page, &left): (P, &usize)| (left > 0).then_some(page);
    let mut old: Vec<Option<P>> = old.into_iter().zip(&left).map(held).collect();
    let mut copies = None;
    for (from, to) in moves {
        let at = page(from);
        if let Some(page) = &old[at] {
            let encoder = copies.get_or_insert_with(|| gpu.encoder(&Default::default()));
            copy(encoder, page, from, to);
        }
        left[at] -= 1;
        if left[at] == 0 {
            gpu.submit(copies.take().map(|done| done.finish()));
            old[at] = None;
        }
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
            let empty = a.is_empty() && b.is_empty();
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

    fn empty() -> Stream<u32> {
        Stream::new("test items", wgpu::BufferUsages::STORAGE)
    }

    fn filled(spans: &[u32]) -> (Stream<u32>, Vec<Range<u32>>) {
        let mut stream = empty();
        let ranges = spans
            .iter()
            .map(|&len| {
                let start = stream.seat(Slot::End, len as usize);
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
        assert_eq!((stream.len, stream.spare()), (4, 0));
        assert_eq!(stream.slot(7, 10), None);
        assert_eq!(stream.slot(6, 10), Some(Slot::End));
    }

    #[test]
    fn a_hole_is_refilled_in_place_and_keeps_its_remainder() {
        let (mut stream, spans) = filled(&[3, 5, 3]);
        stream.release(spans[1].clone());
        let slot = stream.slot(2, 100).unwrap();
        assert_eq!((stream.seat(slot, 2), stream.len), (3, 11));
        assert_eq!(stream.spare(), 3);
        assert_eq!(stream.slot(3, 100), Some(Slot::Hole { index: 0, spare: 0 }));
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn an_array_keeps_its_items_through_larger_buffers_and_a_move() {
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        let (card, limit) = (Some(&gpu), 1 << 20);
        let mut stream = empty();
        let runs = [[1, 2, 3], [4, 5, 6], [7, 8, 9]];
        let fresh = runs.map(|run| stream.place(card, limit, Slot::End, &run).1);
        assert_eq!(fresh, [true, true, true]);
        assert_eq!(stream.read(&gpu), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
        stream.release(3..6);
        let slot = stream.slot(2, 100).unwrap();
        assert_eq!(stream.place(card, limit, slot, &[10, 11]), (3, false));
        assert_eq!(stream.read(&gpu), [1, 2, 3, 10, 11, 6, 7, 8, 9]);

        let mut moved = empty();
        moved.seat(Slot::End, 5);
        let mut encoder = gpu.encoder(&Default::default());
        assert!(moved.copy((&gpu, &mut encoder), limit, &stream, (6, 0, 3)));
        assert!(!moved.copy((&gpu, &mut encoder), limit, &stream, (3, 3, 2)));
        gpu.submit([encoder.finish()]);
        assert_eq!(moved.read(&gpu), [7, 8, 9, 10, 11]);
    }

    /// Trees that grew have their neighbours on every page. Moved page by page
    /// only one page is held twice, though half of each is holes. It shows the
    /// order alone: these pages go when dropped, a card's only once no encoder
    /// begun before keeps them.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn a_repack_holds_one_page_twice() {
        use std::{cell::Cell, collections::BTreeSet, rc::Rc};
        struct Page(Rc<Cell<usize>>);
        impl Drop for Page {
            fn drop(&mut self) {
                self.0.set(self.0.get() - 1);
            }
        }
        let Ok(gpu) = pollster::block_on(Gpu::request(None)) else {
            return;
        };
        const PAGES: usize = 8;
        let held = Rc::new(Cell::new(PAGES));
        let old = (0..PAGES).map(|_| Page(held.clone())).collect();
        // Four trees a page where it has room for eight.
        let mut spans: Vec<u32> = (0..PAGES as u32).cycle().take(4 * PAGES).collect();
        let moved = by_page(spans.iter_mut(), |page| *page)
            .into_iter()
            .enumerate();
        let moves: Vec<_> = moved.map(|(i, page)| (*page, i as u32 / 8)).collect();
        let (mut new, mut most) = (BTreeSet::new(), 0);
        settle(
            &gpu,
            old,
            &moves,
            |&page| page,
            |_, _, _, to| {
                new.insert(*to);
                most = most.max(held.get() + new.len());
            },
        );
        assert_eq!((held.get(), new.len(), most), (0, PAGES / 2, PAGES + 1));
    }

    #[test]
    fn a_span_goes_where_both_arrays_take_it() {
        let (mut a, spans_a) = filled(&[4, 4, 4]);
        let (b, _) = filled(&[2, 2, 2]);
        a.release(spans_a[1].clone());
        let empty_a = empty();
        let empty_b = empty();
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
