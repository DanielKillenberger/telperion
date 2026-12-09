//! The valley's ground: a winding creek on a flat bed, a sunlit meadow
//! floor, rolling wooded hills on both flanks and low hills fading into
//! the haze,
//! as one smooth height field, and the mesh with its four cover weights.
use super::{LandscapeTree, EXTENT_M, RESOLUTION};
use crate::forest::TerrainMesh;

/// Water stands at this height on the creek's flat bed.
pub const WATER_LEVEL: f64 = 0.0;
/// Half the width of the creek's flat bed, in metres.
pub(super) const BED_HALF_WIDTH: f64 = 5.0;

pub(super) fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A value in 0..1 from a seed and a salt, the same on every machine.
pub(super) fn unit(seed: u64, salt: u64) -> f64 {
    (splitmix64(seed ^ salt.wrapping_mul(0xd6e8_feb8_6659_fd93)) >> 11) as f64 / (1u64 << 53) as f64
}

fn lattice(ix: i64, iz: i64, salt: u64) -> f64 {
    let key = (ix as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (iz as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    unit(key, salt)
}

fn ease(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

pub(super) fn smoothstep(low: f64, high: f64, x: f64) -> f64 {
    ease(((x - low) / (high - low)).clamp(0.0, 1.0))
}

/// Smooth value noise in 0..1 on a unit lattice.
fn value(x: f64, z: f64, salt: u64) -> f64 {
    let (cx, cz) = (x.floor(), z.floor());
    let (fx, fz) = (ease(x - cx), ease(z - cz));
    let (ix, iz) = (cx as i64, cz as i64);
    let below = lattice(ix, iz, salt) * (1.0 - fx) + lattice(ix + 1, iz, salt) * fx;
    let above = lattice(ix, iz + 1, salt) * (1.0 - fx) + lattice(ix + 1, iz + 1, salt) * fx;
    below * (1.0 - fz) + above * fz
}

/// Value noise over octaves, each turned off the last one's grid, in 0..1.
pub(super) fn fbm(x: f64, z: f64, octaves: u32, salt: u64) -> f64 {
    let (mut px, mut pz) = (x, z);
    let (mut sum, mut weight, mut total) = (0.0, 0.5, 0.0);
    for octave in 0..octaves {
        sum += weight * value(px, pz, salt.wrapping_add(u64::from(octave)));
        total += weight;
        (px, pz) = (
            (0.8 * px - 0.6 * pz) * 2.03 + 5.2,
            (0.6 * px + 0.8 * pz) * 2.03 + 1.3,
        );
        weight *= 0.5;
    }
    sum / total
}

/// Where the creek runs at this distance along the valley.
pub fn creek_x(z: f64) -> f64 {
    24.0 * (z * 0.0115).sin() + 11.0 * (z * 0.022).cos()
}

/// Where the footpath runs: along the creek's sunlit bank, wandering.
pub fn trail_x(z: f64) -> f64 {
    creek_x(z) - 14.5 - 3.0 * (z * 0.031 + 0.7).sin()
}

/// Height of the ground in metres at a place.
pub fn terrain_height(x: f64, z: f64) -> f64 {
    let across = x - creek_x(z);
    let d = across.abs();
    // The bed lies flat under the water and rises through damp banks into
    // a gently rolling meadow floor between 0.8 and 5 m.
    let rise = smoothstep(BED_HALF_WIDTH - 0.2, 13.0, d);
    let meadow = 0.8 + 2.4 * smoothstep(10.0, 70.0, d) + 1.8 * fbm(x / 48.0, z / 48.0, 3, 11);
    let floor = WATER_LEVEL + rise * meadow;
    // Each flank climbs gently to its own wooded ridge line, about 22 to
    // 38 m, rising and falling along the valley, broken by knolls at two
    // scales so no slope is a smooth wall.
    let side = if across >= 0.0 { 1 } else { 2 };
    let ridge = 20.0 + 8.0 * fbm(z / 130.0 + 7.0 * f64::from(side), 0.5, 2, 23);
    let flank = smoothstep(50.0, 190.0, d) * ridge * (0.85 + 0.3 * fbm(x / 70.0, z / 70.0, 3, 31));
    let knolls =
        5.0 * (fbm(x / 36.0, z / 36.0, 3, 41) - 0.5) + 6.0 * (fbm(x / 95.0, z / 95.0, 4, 37) - 0.5);
    let rolling = smoothstep(25.0, 110.0, d) * knolls;
    let hills = floor + flank + rolling.max(-0.5 * floor);
    // Past the forest the ground settles into low hills, about 16 to 32 m,
    // that fade into the haze, still notched where the creek leaves.
    let r = x.hypot(z);
    let angle = z.atan2(x);
    let crest = 12.0 + 16.0 * fbm(angle.cos() * 2.6 + 9.0, angle.sin() * 2.6, 3, 53);
    let horizon = floor + crest * smoothstep(8.0, 70.0, d);
    hills + smoothstep(280.0, 330.0, r) * (horizon - hills)
}

/// Water signed-distance channel in `0..=1`: `0.5` at the shoreline
/// (`BED_HALF_WIDTH + 0.6`), `0.0` at `>= +6 m` dry land, `1.0` at `<= -6 m`
/// open water.
pub(super) fn water(x: f64, z: f64) -> f64 {
    let dist = (x - creek_x(z)).abs() - (BED_HALF_WIDTH + 0.6);
    (0.5 - dist / 12.0).clamp(0.0, 1.0)
}

pub(super) fn trail_distance(x: f64, z: f64) -> f64 {
    (x - trail_x(z)).abs()
}

/// Path signed-distance channel in `0..=1`: `0.5` at the path edge (half width
/// `1.8 m`), `0.0` at `>= +3 m` off-path, `1.0` at `<= -3 m` interior, faded
/// smoothly to `0.0` past `|z| = 250..300 m`.
fn trail(x: f64, z: f64) -> f64 {
    let end_push = smoothstep(250.0, 300.0, z.abs()) * 4.8;
    let dist = trail_distance(x, z) - 1.8 + end_push;
    (0.5 - dist / 6.0).clamp(0.0, 1.0)
}

/// Sunlit meadow: the open valley floor in drifts, thinning up the slopes.
fn meadow(x: f64, z: f64, slope: f64) -> f64 {
    let d = (x - creek_x(z)).abs();
    let floor = 1.0 - smoothstep(30.0, 100.0, d);
    let drift = 0.6 + 0.8 * fbm(x / 30.0, z / 30.0, 2, 61);
    (floor * drift * (1.0 - smoothstep(0.12, 0.35, slope))).clamp(0.0, 1.0)
}

/// Trunk shade at a place: how far the trees standing round it darken the
/// floor, each over ten metres, combined as overlapping shade.
struct Shade {
    cells: Vec<Vec<usize>>,
    side: usize,
    cell: f64,
}

impl Shade {
    const REACH: f64 = 10.0;

    fn new(trees: &[LandscapeTree]) -> Self {
        let cell = Self::REACH;
        let side = (EXTENT_M / cell).ceil() as usize + 1;
        let mut cells = vec![Vec::new(); side * side];
        for (i, tree) in trees.iter().enumerate() {
            if let Some(index) = Self::index(side, cell, tree.position.x, tree.position.z) {
                cells[index].push(i);
            }
        }
        Self { cells, side, cell }
    }

    fn index(side: usize, cell: f64, x: f64, z: f64) -> Option<usize> {
        let col = ((x + EXTENT_M / 2.0) / cell).floor();
        let row = ((z + EXTENT_M / 2.0) / cell).floor();
        let inside = |v: f64| v >= 0.0 && (v as usize) < side;
        (inside(col) && inside(row)).then(|| row as usize * side + col as usize)
    }

    fn at(&self, trees: &[LandscapeTree], x: f64, z: f64) -> f64 {
        let mut open = 1.0;
        for dz in [-1.0, 0.0, 1.0] {
            for dx in [-1.0, 0.0, 1.0] {
                let (px, pz) = (x + dx * self.cell, z + dz * self.cell);
                let Some(index) = Self::index(self.side, self.cell, px, pz) else {
                    continue;
                };
                for &i in &self.cells[index] {
                    let p = trees[i].position;
                    let reach = (p.x - x).hypot(p.z - z);
                    open *= 1.0 - 0.8 * (1.0 - smoothstep(2.0, Self::REACH, reach));
                }
            }
        }
        1.0 - open
    }
}

/// The valley's mesh: `RESOLUTION` vertices a side over `EXTENT_M`, normals
/// from the height field's central differences, and each vertex's cover.
pub fn landscape_terrain(trees: &[LandscapeTree]) -> TerrainMesh {
    let n = RESOLUTION;
    let spacing = EXTENT_M / (n - 1) as f64;
    let coord = |i: usize| -EXTENT_M / 2.0 + i as f64 * spacing;
    let heights: Vec<f64> = (0..n * n)
        .map(|k| terrain_height(coord(k % n), coord(k / n)))
        .collect();
    let height = |col: usize, row: usize| heights[row * n + col];
    let shade = Shade::new(trees);
    let mut mesh = TerrainMesh {
        positions: Vec::with_capacity(n * n),
        normals: Vec::with_capacity(n * n),
        meta: Vec::with_capacity(n * n),
        indices: Vec::with_capacity((n - 1) * (n - 1) * 6),
    };
    for row in 0..n {
        for col in 0..n {
            let (x, z) = (coord(col), coord(row));
            let (l, r) = (col.saturating_sub(1), (col + 1).min(n - 1));
            let (b, f) = (row.saturating_sub(1), (row + 1).min(n - 1));
            let gx = (height(r, row) - height(l, row)) / ((r - l) as f64 * spacing);
            let gz = (height(col, f) - height(col, b)) / ((f - b) as f64 * spacing);
            let len = (gx * gx + 1.0 + gz * gz).sqrt();
            let normal = [-gx / len, 1.0 / len, -gz / len];
            let slope = 1.0 - normal[1];
            let far_wood = smoothstep(300.0, 340.0, x.hypot(z));
            let meadow_cover = meadow(x, z, slope) * (1.0 - far_wood);
            let trunk_shade = shade.at(trees, x, z);
            let canopy_shade = 1.0 - (1.0 - trunk_shade) * (1.0 - far_wood);
            mesh.positions
                .push([x as f32, height(col, row) as f32, z as f32]);
            mesh.normals.push(normal.map(|v| v as f32));
            mesh.meta.push([
                water(x, z) as f32,
                meadow_cover as f32,
                trail(x, z) as f32,
                canopy_shade as f32,
            ]);
        }
    }
    for row in 0..n - 1 {
        for col in 0..n - 1 {
            let a = (row * n + col) as u32;
            let (b, c, d) = (a + 1, a + n as u32, a + n as u32 + 1);
            mesh.indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_lies_flat_on_the_bed_and_the_flanks_rise_into_ridges() {
        for z in (-220..=220).step_by(25).map(f64::from) {
            let bed = terrain_height(creek_x(z), z);
            assert!((bed - WATER_LEVEL).abs() < 1e-9, "the bed at {z} is {bed}");
            assert!(water(creek_x(z), z) > 0.75);
            assert!(
                (water(creek_x(z) + BED_HALF_WIDTH + 0.6, z) - 0.5).abs() < 1e-12,
                "waterline must encode 0.5 at z={z}"
            );
            assert_eq!(water(creek_x(z) + 20.0, z), 0.0);
            assert!(trail(trail_x(z), z) > 0.75);
            assert!(
                (trail(trail_x(z) + 1.8, z) - 0.5).abs() < 1e-12,
                "path edge must encode 0.5 at z={z}"
            );
            assert_eq!(trail(trail_x(z) + 10.0, z), 0.0);
            let meadow = terrain_height(creek_x(z) + 30.0, z);
            assert!((0.8..=7.5).contains(&meadow), "meadow {meadow} at {z}");
        }
        assert_eq!(trail(trail_x(305.0), 305.0), 0.0);
        assert_eq!(trail(trail_x(-305.0), -305.0), 0.0);
        let ridges: Vec<f64> = (-200..=200)
            .step_by(40)
            .flat_map(|z| {
                let z = f64::from(z);
                [-1.0, 1.0].map(|s| terrain_height(creek_x(z) + s * 185.0, z))
            })
            .collect();
        let (low, high) = ridges
            .iter()
            .fold((f64::MAX, f64::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        assert!(low > 14.0 && high < 46.0, "ridges {low}..{high}");
    }

    #[test]
    fn the_mesh_is_whole_and_its_normals_point_up() {
        let mesh = landscape_terrain(&[]);
        mesh.validate().unwrap();
        assert_eq!(mesh.positions.len(), RESOLUTION * RESOLUTION);
        assert_eq!(mesh.indices.len(), (RESOLUTION - 1).pow(2) * 6);
        let b = mesh.bounds().unwrap();
        assert!((b.max.x - EXTENT_M / 2.0).abs() < 1e-3 && (b.min.z + EXTENT_M / 2.0).abs() < 1e-3);
        // Wooded hills, never walls: nothing stands 60 m over the creek.
        assert!(b.min.y >= -1e-6 && b.max.y < 60.0, "{b:?}");
        for (normal, cover) in mesh.normals.iter().zip(&mesh.meta) {
            let len = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
            assert!((len - 1.0).abs() < 1e-4 && normal[1] > 0.2, "{normal:?}");
            assert!(cover.iter().all(|c| (0.0..=1.0).contains(c)), "{cover:?}");
        }
        assert!(mesh.meta.iter().any(|m| m[0] > 0.75) && mesh.meta.iter().any(|m| m[2] > 0.7));
    }
}
