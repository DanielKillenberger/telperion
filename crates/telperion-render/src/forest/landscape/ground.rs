//! The valley's ground: a winding creek on a flat bed between mossy banks,
//! a narrow rolling floor, wooded gorge flanks climbing to bedded, craggy
//! ridges on both sides, and low hills fading into the haze, as one
//! smooth height field, and the mesh with its four cover weights.
use super::{LandscapeTree, EXTENT_M, MAX_CROWN_RADIUS_M, RESOLUTION};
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

/// Where the creek runs at this distance along the valley. Past 105 m from
/// the middle it swings strongly round a wooded headland, about 105 m by the
/// valley's ends: toward -x upstream and +x downstream, so both aerial and
/// creek-level views end on a rising wooded flank instead of an open notch.
pub fn creek_x(z: f64) -> f64 {
    let headland = z.signum() * 105.0 * smoothstep(105.0, 240.0, z.abs());
    24.0 * (z * 0.0115).sin() + 11.0 * (z * 0.022).cos() + headland
}

/// Tributary cuts follow the flank down towards the creek. The two banks
/// meet the stream at different angles and have independent divides.
fn drainage(x: f64, z: f64, across: f64) -> f64 {
    let bend = 30.0 * (fbm(x / 68.0, z / 52.0, 2, 109) - 0.5);
    let along = z + bend + across * 0.29;
    let divide = fbm(across / 95.0, along / 32.0, 3, 113);
    1.0 - smoothstep(0.0, 0.24, (divide - 0.5).abs())
}

/// A gently dipping bed with a sharper exposed scarp on the upper slopes.
fn strata(height: f64, x: f64, z: f64, d: f64) -> f64 {
    let bed = (height + 0.054 * x - 0.032 * z) / 4.5;
    let t = bed - bed.floor();
    height + 2.05 * smoothstep(55.0, 145.0, d) * (smoothstep(0.48, 0.98, t) - t)
}

/// Where the footpath runs: along the creek's sunlit bank, wandering.
pub fn trail_x(z: f64) -> f64 {
    creek_x(z) - 14.5 - 3.0 * (z * 0.031 + 0.7).sin()
}

/// Height of the ground in metres at a place.
pub fn terrain_height(x: f64, z: f64) -> f64 {
    let across = x - creek_x(z);
    let d = across.abs();
    // The bed lies flat under the water and climbs steep damp banks into a
    // narrow rolling floor between 0.7 and 4.3 m.
    let rise = smoothstep(BED_HALF_WIDTH - 0.2, 11.0, d);
    let meadow = 0.7 + 2.0 * smoothstep(9.0, 40.0, d) + 1.6 * fbm(x / 40.0, z / 40.0, 3, 11);
    let floor = WATER_LEVEL + rise * meadow;
    // Each flank climbs out of the gorge to its own wooded ridge line, about
    // 18 to 42 m, rising and falling along the valley, broken by knolls at
    // two scales and by rocky outcrops so no slope is a smooth wall.
    let side = if across >= 0.0 { 1 } else { 2 };
    let ridge = 22.0 + 16.0 * fbm(z / 120.0 + 7.0 * f64::from(side), 0.5, 2, 23);
    let flank = smoothstep(24.0, 150.0, d) * ridge * (0.85 + 0.3 * fbm(x / 60.0, z / 60.0, 3, 31));
    let knolls =
        4.5 * (fbm(x / 30.0, z / 30.0, 3, 41) - 0.5) + 5.5 * (fbm(x / 80.0, z / 80.0, 4, 37) - 0.5);
    let rolling = smoothstep(18.0, 90.0, d) * knolls;
    let outcrops =
        smoothstep(30.0, 80.0, d) * 2.4 * smoothstep(0.62, 0.8, fbm(x / 22.0, z / 22.0, 2, 97));
    let hills = floor + flank + rolling.max(-0.5 * floor) + outcrops;
    // Past the forested ridge crests (`r > 235 m`), roll the far apron gently
    // down so the tree-clad skyline crests form the silhouette against the
    // distant mountains instead of a bare outer plateau.
    let r = x.hypot(z);
    let angle = z.atan2(x);
    let crest = 14.0 + 12.0 * fbm(angle.cos() * 2.6 + 9.0, angle.sin() * 2.6, 3, 53);
    let horizon = floor + crest * smoothstep(8.0, 52.0, d);
    let blended = hills + smoothstep(232.0, 278.0, r) * (horizon - hills);
    if d <= 24.0 {
        return blended;
    }
    let spur = fbm(x / 53.0, (z + 0.18 * across) / 24.0, 3, 107);
    let relief = 6.0 * (spur - 0.36) - 3.4 * drainage(x, z, across);
    // A low foothill cannot be incised below its floodplain.
    let gain = smoothstep(24.0, 98.0, d) * smoothstep(1.0, 9.0, blended);
    // Let the backslope fall away behind the crest, keeping the aerial reveal open.
    let backslope = 3.0 * smoothstep(165.0, 220.0, d);
    strata(blended + gain * relief, x, z, d) - backslope
}

/// Water signed-distance channel in `0..=1`: `0.5` at the shoreline
/// (`BED_HALF_WIDTH + 0.6`), `0.0` at `>= +6 m` dry land, `1.0` at `<= -6 m`
/// open water.
pub(super) fn water(x: f64, z: f64) -> f64 {
    let dist = shore_clearance(x, z);
    (0.5 - dist / 12.0).clamp(0.0, 1.0)
}

pub(super) fn trail_distance(x: f64, z: f64) -> f64 {
    (x - trail_x(z)).abs()
}

/// Path signed-distance channel in `0..=1`: `0.5` at the path edge (half width
/// `1.8 m`), `0.0` at `>= +3 m` off-path, `1.0` at `<= -3 m` interior, faded
/// smoothly to `0.0` past `|z| = 205..250 m`.
fn trail(x: f64, z: f64) -> f64 {
    let dist = trail_clearance(x, z);
    (0.5 - dist / 6.0).clamp(0.0, 1.0)
}

/// Sunlit meadow: the gorge's open floor in drifts, thinning up the slopes.
fn meadow(x: f64, z: f64, slope: f64) -> f64 {
    let d = (x - creek_x(z)).abs();
    let floor = 1.0 - smoothstep(14.0, 60.0, d);
    let drift = 0.6 + 0.8 * fbm(x / 30.0, z / 30.0, 2, 61);
    (floor * drift * (1.0 - smoothstep(0.12, 0.35, slope))).clamp(0.0, 1.0)
}

/// Signed distances in metres, positive on dry ground and off the trail.
pub(super) fn shore_clearance(x: f64, z: f64) -> f64 {
    (x - creek_x(z)).abs() - (BED_HALF_WIDTH + 0.6)
}

pub(super) fn trail_clearance(x: f64, z: f64) -> f64 {
    trail_distance(x, z) - 1.8 + smoothstep(205.0, 250.0, z.abs()) * 4.8
}

const SPACING: f64 = EXTENT_M / (RESOLUTION - 1) as f64;

fn coord(i: usize) -> f64 {
    -EXTENT_M / 2.0 + i as f64 * SPACING
}

/// Interpolate the uploaded triangles, split along b-c, including the last row.
pub(super) fn mesh_height(x: f64, z: f64) -> f64 {
    let cell = |v: f64| {
        let mut i = (((v + EXTENT_M / 2.0) / SPACING) as usize).min(RESOLUTION - 2);
        // The f32 vertex can land a few microns either side of the f64 grid.
        if i > 0 && v < f64::from(coord(i) as f32) {
            i -= 1;
        } else if i + 2 < RESOLUTION && v > f64::from(coord(i + 1) as f32) {
            i += 1;
        }
        let a = f64::from(coord(i) as f32);
        let b = f64::from(coord(i + 1) as f32);
        (i, ((v - a) / (b - a)).clamp(0.0, 1.0))
    };
    let ((i, u), (j, v)) = (cell(x), cell(z));
    let h = |i, j| f64::from(terrain_height(coord(i), coord(j)) as f32);
    let (b, c) = (h(i + 1, j), h(i, j + 1));
    if u + v <= 1.0 {
        h(i, j) * (1.0 - u - v) + b * u + c * v
    } else {
        h(i + 1, j + 1) * (u + v - 1.0) + b * (1.0 - v) + c * (1.0 - u)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Site {
    pub height: f64,
    /// Y-up. The horizontal component points downhill (+X east, +Z south).
    pub normal: [f64; 3],
    pub slope: f64,
    pub moisture: f64,
    pub meadow: f64,
    pub rock: f64,
    pub exposure: f64,
}

fn ground_normal(gx: f64, gz: f64) -> [f64; 3] {
    let len = (gx * gx + 1.0 + gz * gz).sqrt();
    [-gx / len, 1.0 / len, -gz / len]
}

/// Continuous habitat fields before trees cast their shade. Use the mesh's
/// sampling scale so the rock threshold matches forest_terrain.wgsl.
pub(super) fn site(x: f64, z: f64) -> Site {
    let height = terrain_height(x, z);
    let at = |dx, dz| terrain_height(x + dx, z + dz);
    let normal = ground_normal(
        (at(SPACING, 0.0) - at(-SPACING, 0.0)) / (2.0 * SPACING),
        (at(0.0, SPACING) - at(0.0, -SPACING)) / (2.0 * SPACING),
    );
    let slope = 1.0 - normal[1];
    let across = x - creek_x(z);
    let hollow = drainage(x, z, across) * smoothstep(24.0, 98.0, across.abs());
    let high = smoothstep(3.0, 32.0, height);
    let bank = 1.0 - smoothstep(0.0, 19.0, shore_clearance(x, z));
    let moisture = (0.48 - 0.37 * high + 0.52 * bank + 0.42 * hollow - 0.3 * slope).clamp(0.0, 1.0);
    let rock = smoothstep(0.095, 0.26, slope);
    Site {
        height,
        normal,
        slope,
        moisture,
        meadow: meadow(x, z, slope) * (1.0 - rock),
        rock,
        exposure: high * (1.0 - 0.72 * hollow),
    }
}

/// Canopy and trunk shade at a place: how far the trees standing round it
/// darken the floor, scaled by each tree's maturity so dense interlocking
/// groves root into deep mossy woodland humus while open glades stay sunlit.
pub(super) struct Shade {
    cells: Vec<Vec<usize>>,
    side: usize,
    cell: f64,
}

impl Shade {
    pub(super) fn new(trees: &[LandscapeTree]) -> Self {
        let cell = MAX_CROWN_RADIUS_M;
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

    /// Every tree index and distance within one cell of a place.
    fn reaches<'a>(
        &'a self,
        trees: &'a [LandscapeTree],
        x: f64,
        z: f64,
    ) -> impl Iterator<Item = (usize, f64)> + 'a {
        let offsets = [-1.0, 0.0, 1.0];
        offsets
            .into_iter()
            .flat_map(move |dz| offsets.into_iter().map(move |dx| (dx, dz)))
            .filter_map(move |(dx, dz)| {
                Self::index(self.side, self.cell, x + dx * self.cell, z + dz * self.cell)
            })
            .flat_map(move |index| self.cells[index].iter())
            .map(move |&i| (i, (trees[i].position.x - x).hypot(trees[i].position.z - z)))
    }

    /// Persistent shade around a place, separate from a trunk's contact
    /// shadow. Sum projected crown areas weighted by interception and
    /// distance, excluding the strongest so no single tree makes a grove.
    /// The fixed terrain uses the planting's age estimates, like the canopy.
    pub(super) fn closure(&self, trees: &[LandscapeTree], x: f64, z: f64) -> f64 {
        let (mut total, mut strongest) = (0.0, 0.0_f64);
        for (i, distance) in self.reaches(trees, x, z) {
            if distance < self.cell {
                let tree = &trees[i];
                let weight = 1.0 - smoothstep(0.5 * self.cell, self.cell, distance);
                let area = weight * tree.canopy_density() * tree.crown_radius_m().powi(2);
                total += area;
                strongest = strongest.max(area);
            }
        }
        // Beyond the first crown, the equivalent of a 3–6 m opaque
        // crown radius takes the floor from grass to deep litter.
        smoothstep(9.0, 36.0, total - strongest)
    }

    /// Broad shade occupies 0..0.48. Only root collars can lift it to
    /// 0.82, leaving the top of the range for the distant wooded apron.
    pub(super) fn at(&self, trees: &[LandscapeTree], x: f64, z: f64) -> f64 {
        let (mut light, mut contact) = (1.0, 0.0_f64);
        for (i, dist) in self.reaches(trees, x, z) {
            let tree = &trees[i];
            let crown = tree.crown_radius_m();
            let root = tree.root_radius_m();
            light *= 1.0 - tree.canopy_density() * (1.0 - smoothstep(0.25 * crown, crown, dist));
            contact = contact.max(1.0 - smoothstep(0.35 * root, root + 1.25, dist));
        }
        let shade = 0.48 * (1.0 - light);
        shade + (0.82 - shade) * contact
    }

    pub(super) fn root_clearance(&self, trees: &[LandscapeTree], x: f64, z: f64) -> f64 {
        self.reaches(trees, x, z)
            .map(|(i, dist)| dist - trees[i].root_radius_m())
            .fold(f64::INFINITY, f64::min)
    }
}

/// The valley's mesh: `RESOLUTION` vertices a side over `EXTENT_M`, normals
/// from the height field's central differences, and each vertex's cover.
pub fn landscape_terrain(trees: &[LandscapeTree]) -> TerrainMesh {
    let n = RESOLUTION;
    let spacing = SPACING;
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
            let normal = ground_normal(gx, gz);
            let slope = 1.0 - normal[1];
            let far_wood = smoothstep(222.0, 262.0, x.hypot(z));
            let meadow_cover = meadow(x, z, slope) * (1.0 - far_wood);
            // Trees shade the floor below 0.82, so the far woods' whole
            // shade alone reaches the shader's unbroken-woodland paint.
            // Even a gap under a closed canopy retains a little sky
            // occlusion. Open-grown collars still shade individual plants.
            let closure = shade.closure(trees, x, z);
            let trunk_shade = closure * shade.at(trees, x, z).max(0.05);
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
    fn a_grove_accumulates_litter_gradually_but_a_lone_tree_does_not() {
        let mut trees = super::super::landscape_specs(1);
        let mut tree = trees[0];
        let (x, z) = (tree.position.x, tree.position.z);
        let cover = |trees: &[LandscapeTree]| Shade::new(trees).closure(trees, x, z);
        trees[0].age = 25.0;
        assert_eq!(cover(&trees), 0.0);
        trees[0].age = 68.0;
        assert_eq!(cover(&trees), 0.0);
        tree.position.x += 6.0;
        tree.age = 38.0;
        trees.push(tree);
        assert!(cover(&trees) > 0.0 && cover(&trees) < 1.0);
        trees[1].age = 68.0;
        assert_eq!(cover(&trees), 1.0);
        trees[1].position.x += MAX_CROWN_RADIUS_M;
        assert_eq!(cover(&trees), 0.0);
    }

    #[test]
    fn collar_shade_fades_into_the_canopy_within_one_mesh_cell() {
        let trees = super::super::landscape_specs(1);
        let tree = &trees[0];
        let shade = Shade::new(&trees);
        let at = |d| shade.at(&trees, tree.position.x + d, tree.position.z);
        let root = tree.root_radius_m();
        let cell = EXTENT_M / (RESOLUTION - 1) as f64;
        assert!(at(0.0) > 0.48);
        assert!(at(root) < at(0.0));
        assert!(at(root + cell) <= 0.48 * tree.canopy_density());
    }

    #[test]
    fn flight_clears_the_rendered_mesh_at_sixty_frames_per_second() {
        use super::super::{landscape_camera_at, FLIGHT_SECONDS};
        for frame in 0..=(FLIGHT_SECONDS * 60.0) as u32 {
            let eye = landscape_camera_at(f64::from(frame) / 60.0).position;
            assert!(eye.y - mesh_height(eye.x, eye.z) >= 2.8, "frame {frame}");
        }
    }

    #[test]
    fn site_fields_follow_the_ground_and_drainage() {
        for z in (-200..=200).step_by(11).map(f64::from) {
            let bank = site(creek_x(z) + 5.6, z);
            assert!(bank.moisture > 0.9 && bank.exposure == 0.0);
            for d in [-150.0, -35.0, 0.0, 64.0, 165.0] {
                let x = creek_x(z) + d;
                let s = site(x, z);
                assert_eq!(s, site(x, z));
                assert_eq!(s.height, terrain_height(x, z));
                assert!((s.normal.iter().map(|a| a * a).sum::<f64>() - 1.0).abs() < 1e-12);
                assert_eq!(s.slope, 1.0 - s.normal[1]);
                for field in [s.slope, s.moisture, s.meadow, s.rock, s.exposure] {
                    assert!((0.0..=1.0).contains(&field));
                }
                if d.abs() >= 150.0 {
                    assert!(s.moisture < bank.moisture && s.exposure > 0.0);
                }
            }
        }
    }

    #[test]
    fn mesh_height_tracks_both_uploaded_triangles() {
        let mesh = landscape_terrain(&[]);
        for cell in mesh.indices.chunks_exact(6).step_by(137) {
            for tri in cell.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|i| mesh.positions[tri[i] as usize].map(f64::from));
                for t in [0.0, 0.3, 1.0] {
                    let [x, y, z] =
                        [0, 1, 2].map(|i| a[i] * t + (1.0 - t) * (0.4 * b[i] + 0.6 * c[i]));
                    assert!((mesh_height(x, z) - y).abs() < 1e-6, "{x} {z}");
                }
            }
        }
    }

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
            if z.abs() <= 200.0 {
                assert!(trail(trail_x(z), z) > 0.75);
                assert!(
                    (trail(trail_x(z) + 1.8, z) - 0.5).abs() < 1e-12,
                    "path edge must encode 0.5 at z={z}"
                );
            }
            assert_eq!(trail(trail_x(z) + 10.0, z), 0.0);
            let meadow = terrain_height(creek_x(z) + 30.0, z);
            assert!((0.8..=7.5).contains(&meadow), "meadow {meadow} at {z}");
        }
        assert_eq!(trail(trail_x(260.0), 260.0), 0.0);
        assert_eq!(trail(trail_x(-260.0), -260.0), 0.0);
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
        assert!(low > 12.0 && high < 58.0, "ridges {low}..{high}");
    }

    #[test]
    fn the_mesh_is_whole_and_its_normals_point_up() {
        let mesh = landscape_terrain(&[]);
        mesh.validate().unwrap();
        assert_eq!(mesh.positions.len(), RESOLUTION * RESOLUTION);
        assert_eq!(mesh.indices.len(), (RESOLUTION - 1).pow(2) * 6);
        let b = mesh.bounds().unwrap();
        assert!((b.max.x - EXTENT_M / 2.0).abs() < 1e-3 && (b.min.z + EXTENT_M / 2.0).abs() < 1e-3);
        // A wooded gorge, never cliffs: nothing stands 60 m over the creek.
        assert!(b.min.y >= -1e-6 && b.max.y < 60.0, "{b:?}");
        for (normal, cover) in mesh.normals.iter().zip(&mesh.meta) {
            let len = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
            assert!((len - 1.0).abs() < 1e-4 && normal[1] > 0.2, "{normal:?}");
            assert!(cover.iter().all(|c| (0.0..=1.0).contains(c)), "{cover:?}");
        }
        assert!(mesh.meta.iter().any(|m| m[0] > 0.75) && mesh.meta.iter().any(|m| m[2] > 0.7));
    }
}
