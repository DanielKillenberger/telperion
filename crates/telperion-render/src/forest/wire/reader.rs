//! Reads a packet in order, from where it lies.
use std::{borrow::Cow, ops::Range};
use telperion_core::{math::Vec3, surface::Bounds};

use super::PacketBytes;
use crate::device::{RenderError, Result};

fn invalid(what: &str) -> RenderError {
    RenderError::InvalidInput(what.into())
}

/// A packet read in order: one in this memory as it lies, one outside it by
/// way of the piece in hand, so that a large tree is never here twice.
pub(crate) struct Reader<'a> {
    held: Cow<'a, [u8]>,
    pos: usize,
    /// Bytes that may still be taken, in hand or not.
    left: usize,
    rest: Option<Rest<'a>>,
}

/// What of a packet is not in hand yet.
struct Rest<'a> {
    packet: &'a PacketBytes,
    from: usize,
    /// Bytes fetched at a time.
    piece: usize,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(bytes: &'a [u8]) -> Self {
        Self {
            held: Cow::Borrowed(bytes),
            pos: 0,
            left: bytes.len(),
            rest: None,
        }
    }

    /// Reads `packet` by `piece` bytes at a time.
    pub(crate) fn pieces(packet: &'a PacketBytes, piece: usize) -> Self {
        Self {
            held: Cow::Owned(Vec::new()),
            pos: 0,
            left: packet.len(),
            rest: Some(Rest {
                packet,
                from: 0,
                piece,
            }),
        }
    }

    pub(crate) fn remaining(&self) -> usize {
        self.left
    }

    /// Reads the next `n` bytes as a packet of their own; `read` takes them all.
    pub(crate) fn part<T>(
        &mut self,
        n: usize,
        read: impl FnOnce(&mut Self) -> Result<T>,
    ) -> Result<T> {
        let after = self.left.checked_sub(n).ok_or_else(truncated)?;
        self.left = n;
        let part = read(self)?;
        if self.left != 0 {
            return Err(invalid("trailing bytes in a part of a wire payload"));
        }
        self.left = after;
        Ok(part)
    }

    /// Has the next `n` bytes, which the packet does have, in hand.
    fn fetch(&mut self, n: usize) {
        let Some(rest) = &mut self.rest else { return };
        let held = self.held.to_mut();
        held.drain(..self.pos);
        self.pos = 0;
        let start = held.len();
        let end = (rest.from + rest.piece.max(n) - start).min(rest.packet.len());
        held.resize(start + end - rest.from, 0);
        rest.packet.copy(rest.from..end, &mut held[start..]);
        rest.from = end;
    }

    pub(crate) fn take(&mut self, n: usize) -> Result<&[u8]> {
        self.left = self.left.checked_sub(n).ok_or_else(truncated)?;
        if self.held.len() - self.pos < n {
            self.fetch(n);
        }
        let start = self.pos;
        self.pos += n;
        Ok(&self.held[start..self.pos])
    }

    /// The next `n` bytes for as long as the packet lies here, which one read
    /// by the piece does not.
    pub(crate) fn lent(&mut self, n: usize) -> Result<&'a [u8]> {
        let Cow::Borrowed(bytes) = self.held else {
            return Err(invalid("wire payload is not in this memory"));
        };
        self.left = self.left.checked_sub(n).ok_or_else(truncated)?;
        let start = self.pos;
        self.pos += n;
        Ok(&bytes[start..self.pos])
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        Ok(self.take(N)?.try_into().expect("N bytes"))
    }

    pub(crate) fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub(crate) fn u32(&mut self) -> Result<u32> {
        self.array().map(u32::from_le_bytes)
    }

    pub(crate) fn u64(&mut self) -> Result<u64> {
        self.array().map(u64::from_le_bytes)
    }

    pub(crate) fn f32(&mut self) -> Result<f32> {
        self.array().map(f32::from_le_bytes)
    }

    pub(crate) fn f64(&mut self) -> Result<f64> {
        self.array().map(f64::from_le_bytes)
    }

    pub(crate) fn vec3(&mut self) -> Result<Vec3> {
        Ok(Vec3::new(self.f64()?, self.f64()?, self.f64()?))
    }

    pub(crate) fn bounds(&mut self) -> Result<Bounds> {
        Ok(Bounds {
            min: self.vec3()?,
            max: self.vec3()?,
        })
    }

    /// A length, refused where so many items cannot follow it.
    pub(crate) fn count(&mut self, min_item_bytes: usize) -> Result<usize> {
        let n = self.u32()? as usize;
        let needed = n
            .checked_mul(min_item_bytes)
            .ok_or_else(|| invalid("wire count overflow"))?;
        if needed > self.left {
            return Err(invalid("wire count exceeds payload"));
        }
        Ok(n)
    }

    /// The next `n` items of plain data, straight into their own store.
    pub(crate) fn items<T: bytemuck::Pod>(&mut self, n: usize) -> Result<Vec<T>> {
        let size = n
            .checked_mul(size_of::<T>())
            .ok_or_else(|| invalid("wire count overflow"))?;
        if size > self.left {
            return Err(truncated());
        }
        let mut items = vec![T::zeroed(); n];
        let bytes: &mut [u8] = bytemuck::cast_slice_mut(&mut items);
        let piece = self.rest.as_ref().map_or(size, |rest| rest.piece).max(1);
        for bytes in bytes.chunks_mut(piece) {
            bytes.copy_from_slice(self.take(bytes.len())?);
        }
        Ok(items)
    }

    /// A range of `len` things.
    pub(super) fn span(&mut self, len: usize) -> Result<Range<usize>> {
        let (start, end) = (self.u32()? as usize, self.u32()? as usize);
        if start > end || end > len {
            return Err(invalid("element anatomy range out of bounds"));
        }
        Ok(start..end)
    }
}

fn truncated() -> RenderError {
    invalid("truncated wire payload")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_packet_read_by_the_piece_is_never_here_in_whole() {
        let bytes: Vec<u8> = (0..10_000u32).map(|i| i as u8).collect();
        let packet = PacketBytes::Here(bytes.clone().into());
        let mut r = Reader::pieces(&packet, 64);
        let mut read = Vec::new();
        while r.remaining() > 5_000 {
            read.extend(r.u32().unwrap().to_le_bytes());
            read.extend(r.array::<3>().unwrap());
            assert!(r.held.len() <= 64);
        }
        read.extend(r.items::<u8>(r.remaining()).unwrap());
        assert!(r.held.len() <= 64);
        assert_eq!(read, bytes);
        assert!(r.u8().is_err());
    }

    #[test]
    fn a_part_is_read_to_its_end_and_no_further() {
        let packet = PacketBytes::Here((0..32u8).collect());
        let part =
            |n, read: fn(&mut Reader<'_>) -> Result<u32>| Reader::pieces(&packet, 8).part(n, read);
        assert!(part(4, |r| r.u32()).is_ok());
        assert!(part(5, |r| r.u32()).is_err());
        assert!(part(3, |r| r.u32()).is_err());
        assert!(part(33, |r| r.u32()).is_err());
    }
}
