//! The nearest simulated limb to a leaf or floret seat, by a uniform grid over
//! the tree's curve samples.
use super::SamplePoint;
use crate::surface::Bounds;

/// Fast uniform 3D spatial grid mapping foliage/organ seats to their nearest `CurveRun`.
pub(super) struct SpatialGrid {
    origin: [f32; 3],
    inv_cell: f32,
    dim: usize,
    offsets: Vec<u32>,
    entries: Vec<SamplePoint>,
}

impl SpatialGrid {
    pub(super) fn build(samples: &[SamplePoint], bounds: Bounds) -> Self {
        // About four cells a sample: a crown's samples crowd along its twigs,
        // and a seat's own cell should hold few of them.
        let dim = ((4.0 * samples.len() as f32).cbrt().ceil() as usize).clamp(24, 128);
        let min = [
            bounds.min.x as f32 - 0.1,
            bounds.min.y as f32 - 0.1,
            bounds.min.z as f32 - 0.1,
        ];
        let span = ((bounds.max.x - bounds.min.x)
            .max(bounds.max.y - bounds.min.y)
            .max(bounds.max.z - bounds.min.z) as f32
            + 0.2)
            .max(0.5);
        let inv_cell = dim as f32 / span;
        let cells = dim * dim * dim;
        let mut counts = vec![0u32; cells];
        let cell_of = |p: [f32; 3]| -> usize {
            let ix =
                (((p[0] - min[0]) * inv_cell).floor() as isize).clamp(0, dim as isize - 1) as usize;
            let iy =
                (((p[1] - min[1]) * inv_cell).floor() as isize).clamp(0, dim as isize - 1) as usize;
            let iz =
                (((p[2] - min[2]) * inv_cell).floor() as isize).clamp(0, dim as isize - 1) as usize;
            ix + dim * (iy + dim * iz)
        };
        for s in samples {
            counts[cell_of(s.pos)] += 1;
        }
        let mut offsets = vec![0u32; cells + 1];
        for i in 0..cells {
            offsets[i + 1] = offsets[i] + counts[i];
        }
        let mut cursor = offsets[..cells].to_vec();
        let mut entries = vec![
            SamplePoint {
                pos: [0.0; 3],
                limb: 0,
            };
            samples.len()
        ];
        for &s in samples {
            let c = cell_of(s.pos);
            entries[cursor[c] as usize] = s;
            cursor[c] += 1;
        }
        Self {
            origin: min,
            inv_cell,
            dim,
            offsets,
            entries,
        }
    }

    /// The limb of the sample nearest `p`.
    pub(super) fn nearest(&self, p: [f32; 3]) -> u32 {
        let dim = self.dim as isize;
        let mut best = (f32::INFINITY, 0u32);
        // Cells `x0..=x1` of one row lie side by side in `entries`.
        let scan = |x0: isize, x1: isize, y: isize, z: isize, best: &mut (f32, u32)| {
            let (x0, x1) = (x0.max(0), x1.min(dim - 1));
            if x0 > x1 || y < 0 || z < 0 || y >= dim || z >= dim {
                return;
            }
            let row = self.dim * (y as usize + self.dim * z as usize);
            let (a, b) = (
                self.offsets[row + x0 as usize],
                self.offsets[row + x1 as usize + 1],
            );
            for e in &self.entries[a as usize..b as usize] {
                let d2 = (e.pos[0] - p[0]).powi(2)
                    + (e.pos[1] - p[1]).powi(2)
                    + (e.pos[2] - p[2]).powi(2);
                if d2 < best.0 {
                    *best = (d2, e.limb);
                }
            }
        };

        // The nearest sample in the first shell of cells round `p`'s own that
        // holds any, then every cell a nearer one could lie in.
        let cell_of = |v: f32, axis: usize| {
            (((v - self.origin[axis]) * self.inv_cell).floor() as isize).clamp(0, dim - 1)
        };
        let (cx, cy, cz) = (cell_of(p[0], 0), cell_of(p[1], 1), cell_of(p[2], 2));
        let mut radius = 0;
        while best.0 == f32::INFINITY && radius < dim {
            for dz in -radius..=radius {
                for dy in -radius..=radius {
                    if dy.abs().max(dz.abs()) == radius {
                        scan(cx - radius, cx + radius, cy + dy, cz + dz, &mut best);
                    } else {
                        scan(cx - radius, cx - radius, cy + dy, cz + dz, &mut best);
                        scan(cx + radius, cx + radius, cy + dy, cz + dz, &mut best);
                    }
                }
            }
            radius += 1;
        }
        let far = best.0.sqrt();
        let span = |axis: usize| (cell_of(p[axis] - far, axis), cell_of(p[axis] + far, axis));
        let ((x0, x1), (y0, y1), (z0, z1)) = (span(0), span(1), span(2));
        for z in z0..=z1 {
            for y in y0..=y1 {
                scan(x0, x1, y, z, &mut best);
            }
        }
        best.1
    }
}
