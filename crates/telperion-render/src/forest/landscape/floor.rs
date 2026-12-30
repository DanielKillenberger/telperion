//! The valley's floor (fn-393): meadow tufts over the gorge floor and lower
//! slopes, fern rosettes in the woods' shade and on the cool damp banks,
//! reed beds hugging both shores of the creek, and stones along the water
//! and among the roots and ledges, scattered deterministically where the
//! flight flies and looks, never on open water or the trodden path.
use std::f64::consts::TAU;

use super::{
    ground::{
        creek_x, fbm, mesh_height, site, smoothstep, trail_distance, unit, water, Shade,
        BED_HALF_WIDTH, WATER_LEVEL,
    },
    LandscapeTree,
};
use crate::forest::{UndergrowthData, UndergrowthInstance};

const TUFTS: usize = 105_000;
const FRONDS: usize = 16_000;
const REEDS: usize = 11_000;
const RIVER_STONES: usize = 450;
const BOULDERS: usize = 700;
/// Nothing is scattered farther than this from the valley's middle.
const REACH_M: f64 = 175.0;
/// The waterline's distance from the creek's middle (`ground.rs`).
const SHORE_M: f64 = BED_HALF_WIDTH + 0.6;

/// The R2 low-discrepancy walk over the unit square, so a layer covers its
/// band evenly without a grid's rows; each layer starts at its own place.
fn r2(n: u64) -> (f64, f64) {
    const A1: f64 = 0.754_877_666_246_692_7;
    const A2: f64 = 0.569_840_290_998_053_3;
    let k = n as f64;
    ((0.5 + k * A1).fract(), (0.5 + k * A2).fract())
}

fn instance(at: [f64; 4], turn: [f64; 4]) -> UndergrowthInstance {
    UndergrowthInstance {
        pos_scale: at.map(|v| v as f32),
        rot_tint: turn.map(|v| v as f32),
    }
}

/// Draws places along a layer's walk until it holds `count` or the walk
/// has taken `tries` steps; `place` turns step `n` at `(a, b)` into an
/// instance or refuses it.
fn scatter(
    count: usize,
    tries: u64,
    start: u64,
    mut place: impl FnMut(u64, f64, f64) -> Option<UndergrowthInstance>,
) -> Vec<UndergrowthInstance> {
    let mut out = Vec::with_capacity(count);
    let mut n = 0;
    while out.len() < count && n < tries {
        let (a, b) = r2(start + n);
        out.extend(place(start + n, a, b));
        n += 1;
    }
    out
}

/// What the floor reads its shade and roots from.
struct Floor<'a> {
    trees: &'a [LandscapeTree],
    shade: Shade,
}

impl Floor<'_> {
    /// Trunk shade as the ground's cover paints it, below 0.82.
    fn shade(&self, x: f64, z: f64) -> f64 {
        self.shade.at(self.trees, x, z)
    }

    fn root_clearance(&self, x: f64, z: f64) -> f64 {
        self.shade.root_clearance(self.trees, x, z)
    }
}

/// Where the stones lie, by `z`, and how far each may reach.
struct Stones(Vec<[f64; 3]>);

impl Stones {
    fn new(stones: &[UndergrowthInstance]) -> Self {
        let round = |stone: &UndergrowthInstance| {
            let [x, _, z, scale] = stone.pos_scale.map(f64::from);
            [z, x, STONE_RADIUS * scale]
        };
        let mut rounds: Vec<_> = stones.iter().map(round).collect();
        rounds.sort_by(|a, b| a[0].total_cmp(&b[0]));
        Self(rounds)
    }

    /// Whether a plant that stands `foot` metres wide would grow through one.
    fn under(&self, x: f64, z: f64, foot: f64) -> bool {
        let most = STONE_RADIUS * STONE_SCALE + foot;
        let first = self.0.partition_point(|stone| stone[0] < z - most);
        (self.0[first..].iter())
            .take_while(|stone| stone[0] < z + most)
            .any(|[sz, sx, reach]| (x - sx).hypot(z - sz) < reach + foot)
    }
}

/// The lowest ground at a place and at four points `rim` metres round it.
fn lowest(x: f64, z: f64, rim: f64) -> f64 {
    [(0.0, 0.0), (rim, 0.0), (-rim, 0.0), (0.0, rim), (0.0, -rim)]
        .iter()
        .map(|&(dx, dz)| mesh_height(x + dx, z + dz))
        .fold(f64::INFINITY, f64::min)
}

fn beyond_reach(x: f64, z: f64) -> bool {
    x.hypot(z) > REACH_M
}

fn tufts(floor: &Floor<'_>, stones: &Stones) -> Vec<UndergrowthInstance> {
    scatter(TUFTS, TUFTS as u64 * 5, 0, |n, a, b| {
        let z = (2.0 * a - 1.0) * 160.0;
        let x = creek_x(z) + (2.0 * b - 1.0) * 80.0;
        let path = trail_distance(x, z);
        if beyond_reach(x, z) || water(x, z) > 0.46 || path < 1.35 {
            return None;
        }
        let margin = 0.25 + 0.75 * smoothstep(1.35, 2.2, path);
        let clump = 0.22 + 0.78 * smoothstep(0.3, 0.7, fbm(x / 7.0, z / 7.0, 3, 701));
        let shade = floor.shade(x, z);
        let lit = 1.0 - 0.55 * smoothstep(0.3, 0.8, shade);
        if unit(n, 11) > margin * clump * lit {
            return None;
        }
        let habitat = site(x, z);
        let light = 0.32 + 0.68 * habitat.meadow;
        if unit(n, 12) > light * (1.0 - habitat.rock) || floor.root_clearance(x, z) < 0.1 {
            return None;
        }
        let sunny = fbm(x / 23.0, z / 23.0, 2, 709);
        let tint = (0.45 * sunny + 0.35 * unit(n, 13) + 0.2 * (1.0 - habitat.moisture))
            * (1.0 - 0.5 * shade);
        let scale = 0.85 + 0.85 * unit(n, 14);
        if stones.under(x, z, FOOT * scale) {
            return None;
        }
        Some(instance(
            [x, lowest(x, z, FOOT * scale), z, scale],
            [TAU * unit(n, 15), 0.26 * (unit(n, 16) - 0.5), shade, tint],
        ))
    })
}

fn fronds(floor: &Floor<'_>, stones: &Stones) -> Vec<UndergrowthInstance> {
    scatter(FRONDS, FRONDS as u64 * 12, 1 << 22, |n, a, b| {
        let z = (2.0 * a - 1.0) * 165.0;
        let across = (2.0 * b - 1.0) * 85.0;
        let x = creek_x(z) + across;
        if beyond_reach(x, z) || water(x, z) > 0.42 || trail_distance(x, z) < 2.0 {
            return None;
        }
        let shade = floor.shade(x, z);
        let from_water = across.abs() - SHORE_M;
        let woods = 0.9 * smoothstep(0.18, 0.42, shade);
        let bank =
            0.5 * smoothstep(1.5, 3.0, from_water) * (1.0 - smoothstep(14.0, 24.0, from_water));
        let clump = 0.15 + 0.85 * smoothstep(0.35, 0.68, fbm(x / 11.0, z / 11.0, 3, 811));
        if unit(n, 21) > woods.max(bank) * clump || floor.root_clearance(x, z) < 0.25 {
            return None;
        }
        let habitat = site(x, z);
        if unit(n, 26) > (0.3 + 0.9 * habitat.moisture) * (1.0 - habitat.rock) {
            return None;
        }
        let scale = 0.75 + 0.9 * unit(n, 22);
        if stones.under(x, z, FOOT * scale) {
            return None;
        }
        Some(instance(
            [x, lowest(x, z, FOOT * scale), z, scale],
            [
                TAU * unit(n, 23),
                0.12 * (unit(n, 24) - 0.5),
                shade,
                unit(n, 25),
            ],
        ))
    })
}

/// A place on one shore, `from_water` metres up from the waterline.
fn shore(n: u64, salt: u64, z: f64, from_water: f64) -> (f64, f64) {
    let side = if unit(n, salt) < 0.5 { -1.0 } else { 1.0 };
    (creek_x(z) + side * (SHORE_M + from_water), side)
}

/// How sharply the creek turns at `z`: its centreline's bend per metre².
fn bend(z: f64) -> f64 {
    ((creek_x(z + 3.0) - 2.0 * creek_x(z) + creek_x(z - 3.0)) / 9.0).abs()
}

/// Whether a shore place holds a reed bed, in 0..1: long beds broken by a
/// finer gate into separate clumps with open pebble and moss shore between,
/// each shore on its own pattern, kept lush on the bends and among stones.
fn reed_bed(z: f64, side: f64) -> f64 {
    let long = smoothstep(0.4, 0.62, fbm(z / 16.0, side * 9.0 + 3.0, 3, 901));
    let clumps = smoothstep(0.42, 0.6, fbm(z / 5.5, side * 13.0 + 7.0, 2, 907));
    let stony = smoothstep(0.45, 0.7, fbm(z / 9.0, side * 5.0 + 1.0, 2, 1001));
    let lush = smoothstep(0.002, 0.006, bend(z)).max(stony);
    long * (clumps + (1.0 - clumps) * 0.75 * lush)
}

fn reeds(floor: &Floor<'_>, stones: &Stones) -> Vec<UndergrowthInstance> {
    scatter(REEDS, REEDS as u64 * 10, 2 << 22, |n, a, b| {
        let z = (2.0 * a - 1.0) * 170.0;
        let from_water = -0.35 + 2.55 * b;
        let (x, side) = shore(n, 31, z, from_water);
        if beyond_reach(x, z) || trail_distance(x, z) < 1.6 {
            return None;
        }
        let wet = 1.0 - 0.55 * smoothstep(0.0, 2.2, from_water);
        if unit(n, 32) > reed_bed(z, side) * wet || floor.root_clearance(x, z) < 0.2 {
            return None;
        }
        let scale = 0.65 + 0.9 * unit(n, 33);
        if stones.under(x, z, FOOT * scale) {
            return None;
        }
        let y = lowest(x, z, FOOT * scale).max(WATER_LEVEL);
        let drift = fbm(z / 12.0, side * 4.0 + 11.0, 2, 913) - 0.5;
        Some(instance(
            [x, y, z, scale],
            [
                TAU * unit(n, 34),
                0.2 * (unit(n, 35) - 0.5) + 0.12 * drift,
                floor.shade(x, z),
                unit(n, 36),
            ],
        ))
    })
}

/// Sink each stone by a share of its scale below the lowest ground at its
/// middle and four points round its rim, so it never floats on a slope.
fn stone(x: f64, z: f64, scale: f64, sink: f64, turn: [f64; 4]) -> UndergrowthInstance {
    let low = lowest(x, z, 0.75 * scale);
    instance([x, low - sink * scale, z, scale], turn)
}

/// Maximum horizontal radius of the shared stone mesh before scaling.
/// The same bound covers yaw, and squash only changes the vertical axis.
const STONE_RADIUS: f64 = 1.21;
/// The largest stone's scale.
const STONE_SCALE: f64 = 1.45;
/// How far from its middle a blade of a plant of scale one leaves the ground.
const FOOT: f64 = 0.14;

fn river_stones(floor: &Floor<'_>) -> Vec<UndergrowthInstance> {
    scatter(RIVER_STONES, 40_000, 3 << 22, |n, a, b| {
        let z = (2.0 * a - 1.0) * 170.0;
        let from_water = -1.6 + 4.8 * b;
        let (x, side) = shore(n, 41, z, from_water);
        if beyond_reach(x, z) || trail_distance(x, z) < 1.8 {
            return None;
        }
        let clump = 0.2 + 0.8 * smoothstep(0.35, 0.7, fbm(z / 9.0, side * 5.0 + 1.0, 2, 1001));
        if unit(n, 42) > 0.6 * clump {
            return None;
        }
        let size = unit(n, 43);
        let scale = 0.28 + 0.67 * size * size;
        if floor.root_clearance(x, z) <= STONE_RADIUS * scale {
            return None;
        }
        let squash = 0.39 + 0.27 * unit(n, 44);
        Some(stone(
            x,
            z,
            scale,
            0.28,
            [TAU * unit(n, 45), squash, floor.shade(x, z), unit(n, 46)],
        ))
    })
}

fn boulders(floor: &Floor<'_>) -> Vec<UndergrowthInstance> {
    scatter(BOULDERS, 60_000, 4 << 22, |n, a, b| {
        let z = (2.0 * a - 1.0) * 165.0;
        let side = if unit(n, 51) < 0.5 { -1.0 } else { 1.0 };
        let x = creek_x(z) + side * (5.0 + 90.0 * b);
        if beyond_reach(x, z) || water(x, z) > 0.3 {
            return None;
        }
        let scale = STONE_SCALE - 1.0 + unit(n, 52).powf(1.5);
        if trail_distance(x, z) < 2.4 + scale || floor.root_clearance(x, z) <= STONE_RADIUS * scale
        {
            return None;
        }
        let shade = floor.shade(x, z);
        let rocky = site(x, z).rock;
        let rooted = smoothstep(0.2, 0.45, shade);
        if unit(n, 53) > 0.5 * (0.12 + 0.55 * rocky + 0.35 * rooted) {
            return None;
        }
        // Low slabs merge into the exposed ledges on steeper slopes.
        let squash = 0.62 + 0.30 * unit(n, 54);
        Some(stone(
            x,
            z,
            scale,
            0.37 + 0.07 * rocky,
            [TAU * unit(n, 55), squash, shade, unit(n, 56)],
        ))
    })
}

/// The valley's undergrowth for these trees, the same on every machine:
/// about 105,000 tufts, 16,000 fern rosettes, 11,000 reed clumps and
/// 1,150 stones within 175 m of the middle, densest along the creek.
pub fn landscape_undergrowth(trees: &[LandscapeTree]) -> UndergrowthData {
    let floor = Floor {
        trees,
        shade: Shade::new(trees),
    };
    let mut stones = river_stones(&floor);
    stones.extend(boulders(&floor));
    let lain = Stones::new(&stones);
    UndergrowthData {
        tufts: tufts(&floor, &lain),
        fronds: fronds(&floor, &lain),
        reeds: reeds(&floor, &lain),
        stones,
    }
}

#[cfg(test)]
mod tests {
    use super::super::landscape_specs;
    use super::*;
    use crate::forest::undergrowth::{
        blades, fern,
        mesh::{self, GrowthMesh},
    };

    #[test]
    fn hillside_boulders_sit_deeper_than_the_river_bed_offset() {
        let trees = landscape_specs(8);
        let floor = Floor {
            trees: &trees,
            shade: Shade::new(&trees),
        };
        let stones = boulders(&floor);
        assert!(!stones.is_empty());
        for item in stones {
            let [x, y, z, scale] = item.pos_scale.map(f64::from);
            assert!(y <= mesh_height(x, z) - 0.35 * scale, "{item:?}");
        }
    }

    #[test]
    fn both_stone_beds_clear_root_collars() {
        let trees = landscape_specs(1024);
        let floor = Floor {
            trees: &trees,
            shade: Shade::new(&trees),
        };
        for stones in [river_stones(&floor), boulders(&floor)] {
            assert!(!stones.is_empty());
            for item in stones {
                let [x, _, z, scale] = item.pos_scale.map(f64::from);
                for tree in &trees {
                    let root = tree.root_radius_m();
                    let dist = (tree.position.x - x).hypot(tree.position.z - z);
                    assert!(dist > root + STONE_RADIUS * scale, "{item:?} at {tree:?}");
                }
            }
        }
    }

    #[test]
    fn the_floor_is_the_same_every_time_and_keeps_off_the_water_and_the_path() {
        let trees = landscape_specs(64);
        let floor = landscape_undergrowth(&trees);
        assert_eq!(floor, landscape_undergrowth(&trees));
        let targets = [TUFTS, FRONDS, REEDS, RIVER_STONES + BOULDERS];
        for (layer, target) in floor.layers().into_iter().zip(targets) {
            assert!(
                layer.len() * 4 >= target && layer.len() <= target,
                "{} of {target}",
                layer.len()
            );
        }
        floor.validate().unwrap();
        for item in floor.layers().into_iter().flatten() {
            let [x, y, z, _] = item.pos_scale.map(f64::from);
            assert!(x.hypot(z) <= REACH_M + 1e-6, "{item:?}");
            assert!(
                (y - mesh_height(x, z).max(WATER_LEVEL)).abs() < 3.0,
                "{item:?}"
            );
        }
        for item in floor.tufts.iter().chain(&floor.fronds) {
            let [x, y, z, _] = item.pos_scale.map(f64::from);
            assert!(
                water(x, z) <= 0.46 && trail_distance(x, z) >= 1.35,
                "{item:?}"
            );
            assert!((-0.4..1e-3).contains(&(y - mesh_height(x, z))), "{item:?}");
        }
        for item in &floor.stones {
            let [x, y, z, scale] = item.pos_scale.map(f64::from);
            assert!(
                y <= mesh_height(x, z) - 0.25 * scale,
                "a stone floats: {item:?}"
            );
            assert!((0.28..=1.46).contains(&scale), "{item:?}");
        }
    }

    /// Whether a stone's surface lies over a place at `ground`.
    fn covers(
        mesh: &GrowthMesh,
        stone: &UndergrowthInstance,
        [x, z]: [f64; 2],
        ground: f64,
    ) -> bool {
        let [sx, sy, sz, scale] = stone.pos_scale.map(f64::from);
        let (dx, dz) = (x - sx, z - sz);
        if dx.hypot(dz) > STONE_RADIUS * scale {
            return false;
        }
        // Back into the mesh's own metres.
        let (s, c) = f64::from(stone.rot_tint[0]).sin_cos();
        let own = [(dx * c - dz * s) / scale, (dx * s + dz * c) / scale];
        let over = (ground - sy) / (scale * f64::from(stone.rot_tint[1]));
        mesh.indices.chunks(3).any(|tri| {
            let [a, b, c] = [0, 1, 2].map(|k| mesh.vertices[tri[k] as usize].pos.map(f64::from));
            let area = |o: [f64; 3], p: [f64; 3], [x, z]: [f64; 2]| {
                (p[0] - o[0]) * (z - o[2]) - (p[2] - o[2]) * (x - o[0])
            };
            let whole = area(a, b, [c[0], c[2]]);
            let (u, v) = (area(c, a, own) / whole, area(a, b, own) / whole);
            let inside = u >= 0.0 && v >= 0.0 && u + v <= 1.0;
            inside && a[1] * (1.0 - u - v) + b[1] * u + c[1] * v > over
        })
    }

    #[test]
    fn every_blade_leaves_the_ground_and_none_a_stone() {
        let floor = landscape_undergrowth(&landscape_specs(64));
        let mesh = mesh::stone();
        for (layer, blades) in [
            (&floor.tufts, blades::tuft()),
            (&floor.fronds, fern::fern().0),
            (&floor.reeds, blades::reed()),
        ] {
            let feet: Vec<[f32; 3]> = (blades.iter())
                .filter(|blade| !matches!(blade.part, blades::Part::Leaflet { .. }))
                .map(|blade| blade.at(0.0).at)
                .collect();
            for item in layer {
                let [x, y, z, scale] = item.pos_scale.map(f64::from);
                let (s, c) = f64::from(item.rot_tint[0]).sin_cos();
                let near = |stone: &&UndergrowthInstance| {
                    (x - f64::from(stone.pos_scale[0])).abs() < 3.0
                        && (z - f64::from(stone.pos_scale[2])).abs() < 3.0
                };
                let stones: Vec<_> = floor.stones.iter().filter(near).collect();
                for foot in &feet {
                    let [fx, fy, fz] = foot.map(|v| f64::from(v) * scale);
                    let at = [x + fx * c + fz * s, z - fx * s + fz * c];
                    let ground = mesh_height(at[0], at[1]);
                    assert!(y + fy < ground, "a foot hangs over the ground: {item:?}");
                    let through = |stone: &&UndergrowthInstance| covers(&mesh, stone, at, ground);
                    let stone = stones.iter().find(|stone| through(stone));
                    assert_eq!(stone, None, "{item:?} grows through it");
                }
            }
        }
    }
}
