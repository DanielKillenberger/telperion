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
    const DIM: usize = 24;

    pub(super) fn build(samples: &[SamplePoint], bounds: Bounds) -> Self {
        let dim = Self::DIM;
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

    pub(super) fn nearest(&self, p: [f32; 3]) -> u32 {
        let dim = self.dim as isize;
        let cx = (((p[0] - self.origin[0]) * self.inv_cell).floor() as isize).clamp(0, dim - 1);
        let cy = (((p[1] - self.origin[1]) * self.inv_cell).floor() as isize).clamp(0, dim - 1);
        let cz = (((p[2] - self.origin[2]) * self.inv_cell).floor() as isize).clamp(0, dim - 1);

        let mut best_d2 = f32::INFINITY;
        let mut best_limb = 0u32;
        for radius in [0isize, 1isize, 3isize] {
            for dz in -radius..=radius {
                let z = cz + dz;
                if z < 0 || z >= dim {
                    continue;
                }
                for dy in -radius..=radius {
                    let y = cy + dy;
                    if y < 0 || y >= dim {
                        continue;
                    }
                    for dx in -radius..=radius {
                        let x = cx + dx;
                        if x < 0 || x >= dim {
                            continue;
                        }
                        let c = x as usize + self.dim * (y as usize + self.dim * z as usize);
                        let a = self.offsets[c] as usize;
                        let b = self.offsets[c + 1] as usize;
                        for e in &self.entries[a..b] {
                            let d2 = (e.pos[0] - p[0]).powi(2)
                                + (e.pos[1] - p[1]).powi(2)
                                + (e.pos[2] - p[2]).powi(2);
                            if d2 < best_d2 {
                                best_d2 = d2;
                                best_limb = e.limb;
                            }
                        }
                    }
                }
            }
            if best_d2.is_finite() {
                return best_limb;
            }
        }
        // Final fallback for outlier placements far from any branch sample.
        for e in &self.entries {
            let d2 =
                (e.pos[0] - p[0]).powi(2) + (e.pos[1] - p[1]).powi(2) + (e.pos[2] - p[2]).powi(2);
            if d2 < best_d2 {
                best_d2 = d2;
                best_limb = e.limb;
            }
        }
        best_limb
    }
}
