//! Sparse directory appended to a tree's packed points. Offsets are local
//! to the tail so an arena page move leaves the directory intact.
use super::{CurvePointGpu, CurveSegmentGpu};
use telperion_core::surface::CambialSite;
pub(in crate::forest) const FLAG_DIRECTORY: u32 = 64;
pub(in crate::forest) const FLAG_SITES: u32 = 32;

#[derive(Default)]
pub(super) struct Directory<'a>(Vec<(u32, u32, &'a [CambialSite])>);
impl<'a> Directory<'a> {
    pub(super) fn add(&mut self, start: usize, len: usize, sites: &'a [CambialSite]) -> u32 {
        if sites.is_empty() {
            return 0;
        }
        self.0.push((start as u32, (start + len) as u32, sites));
        FLAG_SITES
    }
    pub(super) fn append(self, points: &mut Vec<CurvePointGpu>, segments: &mut [CurveSegmentGpu]) {
        if self.0.is_empty() {
            return;
        }
        segments[0].flags |= FLAG_DIRECTORY;
        let base = points.len();
        points.resize(base + 1 + self.0.len(), [0; 8]);
        points[base][1] = self.0.len() as u32;
        for (i, (start, end, sites)) in self.0.into_iter().enumerate() {
            points[base + 1 + i] = [
                start,
                end,
                (points.len() - base) as u32,
                sites.len() as u32,
                0,
                0,
                0,
                0,
            ];
            points.extend(sites.iter().map(|s| s.packed().map(f32::to_bits)));
        }
        points[base][0] = (points.len() - base) as u32;
    }
}

pub(in crate::forest) fn valid_tail(tail: &[CurvePointGpu], segments: &[CurveSegmentGpu]) -> bool {
    if tail.is_empty() != (segments[0].flags & FLAG_DIRECTORY == 0) {
        return false;
    }
    let has = |s: &CurveSegmentGpu| s.flags & FLAG_SITES != 0;
    let Some(header) = tail.first() else {
        return !segments.iter().any(has);
    };
    let count = header[1] as usize;
    if header[0] as usize != tail.len() || count == 0 || count >= tail.len() {
        return false;
    }
    let mut next = count + 1;
    let mut last = 0;
    for entry in &tail[1..=count] {
        let (start, end) = (entry[0] as usize, entry[1] as usize);
        if start < last
            || start >= end
            || end > segments.len()
            || entry[2] as usize != next
            || entry[3] == 0
            || entry[3] as usize > tail.len() - next
            || segments[last..start].iter().any(has)
            || !segments[start..end].iter().all(has)
        {
            return false;
        }
        next += entry[3] as usize;
        last = end;
    }
    next == tail.len()
        && !segments[last..].iter().any(has)
        && tail[count + 1..].iter().all(|row| {
            let v = row.map(f32::from_bits);
            v.iter().all(|x| x.is_finite()) && v[4] > 0. && v[5] >= 0. && v[6] >= 0.
        })
}
