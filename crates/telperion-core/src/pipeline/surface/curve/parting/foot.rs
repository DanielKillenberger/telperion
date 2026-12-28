//! Where a limb the cut leaves whole stands in the wood across it.
use super::super::{Curve, CurvePoint, CutShape, SurfaceChunk, Vec3};
use super::{divide, place, CutEnd, PartedChunk, Parting};

/// The foot of a limb the cut leaves whole, beside the end of its bearer. It
/// is drawn some way into that one's wood. What of it stands there across the
/// cut goes with neither side: a knob of bark would stand out of the face.
pub(super) struct Foot<'a> {
    /// Its bearer's end.
    shape: &'a CutShape,
    ring: [Vec3; 48],
    falls: bool,
    /// How far along the wood it may stand there.
    until: f64,
    /// The metres its mesh's coords span.
    metres: f64,
}

impl Foot<'_> {
    /// How far `at` stands out of the wood across the cut.
    fn clear(&self, at: Vec3) -> f64 {
        let above = self.shape.above(at);
        let own = if self.falls { above } else { -above };
        if own > 0.0 {
            own
        } else {
            own.max(self.shape.outside(&self.ring, at))
        }
    }

    /// The same of the point `share` of the way from vertex `a` to `b`.
    fn drawn(&self, chunk: &SurfaceChunk, [a, b]: [u16; 2], share: f64) -> f64 {
        let along = |v: u16| f64::from(chunk.coords[2 * usize::from(v)]) / 65535.0 * self.metres;
        let off = along(a) + (along(b) - along(a)) * share - self.until;
        if off > 0.0 {
            return off;
        }
        let [a, b] = [a, b].map(|v| place(chunk, v));
        self.clear(a + (b - a) * share)
    }

    pub(super) fn part(&self, chunk: &SurfaceChunk, indices: &[u16], out: &mut PartedChunk) {
        let side = usize::from(self.falls);
        for corners in indices.as_chunks::<3>().0 {
            let off = corners.map(|v| self.drawn(chunk, [v; 2], 0.0));
            match off.iter().filter(|&&off| off > 0.0).count() {
                0 => {}
                3 => out.indices[side].extend(corners),
                clear => {
                    let off = self.crossed(chunk, corners, off, clear == 1);
                    divide(corners, off, true, &mut out.divided[side]);
                }
            }
        }
    }

    /// `off` such that the sides cross where the face truly meets them: a young
    /// limb's rings stand far apart and a tool's face is not flat. One corner
    /// alone is clear, or alone is not.
    fn crossed(
        &self,
        chunk: &SurfaceChunk,
        corners: &[u16; 3],
        off: [f64; 3],
        clear: bool,
    ) -> [f64; 3] {
        /// To a fifth of a millimetre of a ring's length, which is under 20 cm.
        const HALVINGS: usize = 10;
        let alone = off.iter().position(|&off| (off > 0.0) == clear);
        let alone = alone.unwrap_or(0);
        std::array::from_fn(|k| {
            let sign = if clear == (k == alone) { 1.0 } else { -1.0 };
            if k == alone {
                return sign;
            }
            // From the clear corner on, as the triangle beside this one looks.
            let side = [corners[alone], corners[k]];
            let side = if clear { side } else { [side[1], side[0]] };
            let (mut out, mut within) = (0.0, 1.0);
            for _ in 0..HALVINGS {
                let middle = 0.5 * (out + within);
                if self.drawn(chunk, side, middle) > 0.0 {
                    out = middle;
                } else {
                    within = middle;
                }
            }
            let share = 0.5 * (out + within);
            sign * if clear {
                (1.0 - share) / share
            } else {
                share / (1.0 - share)
            }
        })
    }
}

impl Parting {
    /// The foot of a limb that leaves one of `ends`, where it stands in the
    /// wood across the cut.
    pub(super) fn foot<'a>(
        &self,
        curve: &Curve,
        run: u32,
        ends: &'a [CutEnd],
        metres: f64,
    ) -> Option<Foot<'a>> {
        let limb = &curve.runs[run as usize];
        let end = ends
            .binary_search_by_key(&limb.parent, |end| end.run)
            .ok()?;
        let mut foot = Foot {
            shape: &ends[end].shape,
            ring: ends[end].shape.ring(),
            falls: self.kept[run as usize] == f64::NEG_INFINITY,
            until: f64::INFINITY,
            metres,
        };
        // It widens where it leaves: twice its girth is room for that.
        let whole = |p: &CurvePoint| foot.clear(p.centre) > 2.0 * p.radius;
        let points = &curve.points[limb.first as usize..][..limb.count as usize];
        let free = points.iter().position(whole);
        foot.until = free.map_or(f64::INFINITY, |free| points[free].along);
        (free != Some(0)).then_some(foot)
    }
}
