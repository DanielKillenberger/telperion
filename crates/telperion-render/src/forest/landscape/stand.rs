//! The valley grows in two cohorts. Mature trees claim canopy space before
//! recruits take the lit edges of gaps or shelter beside established trees.
use std::f64::consts::TAU;
use telperion_core::math::Vec3;

use super::{
    flight,
    ground::{creek_x, fbm, smoothstep, unit},
    LandscapeTree, Stand,
};

// INTEGRATION: replace mod site_compat with super::ground::{Site, site, mesh_height, shore_clearance, trail_clearance}
mod site_compat;
use site_compat::{mesh_height, shore_clearance, site, trail_clearance, Site};
mod ecology;
#[cfg(test)]
mod tests;

/// Nominal sink for a single tree on terrain. The valley seats each flare
/// against its own footprint, using this depth as its burial allowance.
pub const ROOT_SINK: f64 = 0.18;
const FOREST_RADIUS: f64 = 185.0;
const MANTLE_HALF: f64 = 270.0;
const MIN_GAP: f64 = 3.6;
const CORRIDOR_CLEAR: f64 = 8.6;
const FIRST_SEED: u32 = 10_000;
const HERO_COUNT: usize = 8;

fn tree(stand: Stand, seed: u32, age: f64, x: f64, z: f64, yaw: f64) -> LandscapeTree {
    LandscapeTree {
        stand,
        seed,
        age,
        position: Vec3::new(x, 0.0, z),
        yaw,
        hero: seed < FIRST_SEED,
    }
}

/// The bend's open-grown veteran faces the raking sun. The pale grove
/// opposite frames the next turn, with the dark spire beyond the path.
fn heroes() -> [LandscapeTree; HERO_COUNT] {
    let bank = |z: f64, offset: f64| creek_x(z) + offset;
    [
        tree(Stand::Knoll, 9001, 58.0, bank(30.0, 11.5), 30.0, 0.6),
        tree(Stand::Glade, 9002, 38.0, bank(-2.0, -10.0), -2.0, 1.9),
        tree(Stand::Glade, 9003, 44.0, bank(-7.5, -12.0), -7.5, 4.1),
        tree(Stand::Glade, 9004, 49.0, bank(3.5, -13.0), 3.5, 5.3),
        tree(Stand::Shade, 9005, 54.0, bank(-40.0, 11.0), -40.0, 2.7),
        tree(Stand::Ridge, 9006, 50.0, bank(-52.0, -16.0), -52.0, 0.9),
        tree(Stand::Glade, 9007, 46.0, bank(-20.0, 10.5), -20.0, 3.4),
        tree(Stand::Shade, 9008, 52.0, bank(58.0, 12.5), 58.0, 5.9),
    ]
}

/// The closest point on a low-flight chord can fall between eye samples.
fn clears_flight(track: &[(f64, f64)], x: f64, z: f64) -> bool {
    if track.len() < 2 {
        return flight::track_distance(track, x, z) >= CORRIDOR_CLEAR;
    }
    track.windows(2).all(|pair| {
        let (a, b) = (pair[0], pair[1]);
        let (px, pz) = (x - a.0, z - a.1);
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        if px.abs() > CORRIDOR_CLEAR + dx.abs() || pz.abs() > CORRIDOR_CLEAR + dz.abs() {
            return true;
        }
        let length_sq = dx * dx + dz * dz;
        let t = ((px * dx + pz * dz) / length_sq.max(f64::EPSILON)).clamp(0.0, 1.0);
        (px - t * dx).powi(2) + (pz - t * dz).powi(2) >= CORRIDOR_CLEAR.powi(2)
    })
}

/// Check the rim on smooth faces and where it crosses mesh edges. A
/// sharp crease between two triangles can dip below both adjacent samples.
/// The terrain splits each cell along x + z = constant.
fn support(x: f64, z: f64, root: f64) -> (f64, f64) {
    let center = mesh_height(x, z);
    let (mut low, mut high) = (center, center);
    let mut sample = |dx: f64, dz: f64| {
        let y = mesh_height(x + dx, z + dz);
        low = low.min(y);
        high = high.max(y);
    };
    for i in 0..8 {
        let (s, c) = (TAU * f64::from(i) / 8.0).sin_cos();
        sample(root * c, root * s);
    }
    let step = super::EXTENT_M / (super::RESOLUTION - 1) as f64;
    let half = super::EXTENT_M / 2.0;
    let diag = std::f64::consts::FRAC_1_SQRT_2;
    for (nx, nz, pitch) in [
        (1.0, 0.0, step),
        (0.0, 1.0, step),
        (diag, diag, step * diag),
    ] {
        let phase = ((x + half) * nx + (z + half) * nz).rem_euclid(pitch);
        for offset in [-phase, pitch - phase] {
            if offset.abs() <= root {
                let along = (root * root - offset * offset).sqrt();
                sample(nx * offset - nz * along, nz * offset + nx * along);
                sample(nx * offset + nz * along, nz * offset - nx * along);
            }
        }
    }
    // A local extremum inside the disc can only occur at a mesh vertex.
    let vertices = |v: f64| {
        let phase = (v + half).rem_euclid(step);
        [-phase, step - phase]
    };
    for dx in vertices(x) {
        for dz in vertices(z) {
            if dx * dx + dz * dz < root * root {
                sample(dx, dz);
            }
        }
    }
    (low, high)
}

/// Seat the downhill flare just under the actual ground triangles. Refuse
/// ledges where that would bury too much trunk on the uphill side.
fn seated(mut tree: LandscapeTree, site: Site, track: &[(f64, f64)]) -> Option<LandscapeTree> {
    let p = tree.position;
    let root = tree.root_radius_m();
    if site.rock >= 0.75
        || site.slope >= 0.26
        || shore_clearance(p.x, p.z) <= root + 0.35
        || trail_clearance(p.x, p.z) <= root + 0.35
        || !clears_flight(track, p.x, p.z)
    {
        return None;
    }
    let (low, high) = support(p.x, p.z, root);
    if high - low > ROOT_SINK + 0.75 * root {
        return None;
    }
    tree.position.y = low - 0.045;
    Some(tree)
}

/// At most two full-grown crowns can contribute to a pair's clearance.
struct Neighbours {
    side: usize,
    cells: Vec<Vec<usize>>,
}

impl Neighbours {
    const CELL: f64 = 2.0 * super::MAX_CROWN_RADIUS_M;

    fn new(radius: f64, trees: &[LandscapeTree]) -> Self {
        let extent = trees.iter().fold(radius, |r, t| {
            r.max(t.position.x.abs()).max(t.position.z.abs())
        });
        let side = 2 * (extent / Self::CELL).ceil() as usize + 3;
        let mut grid = Self {
            side,
            cells: vec![Vec::new(); side * side],
        };
        for (i, t) in trees.iter().enumerate() {
            grid.add(i, t);
        }
        grid
    }

    fn slot(&self, p: Vec3) -> usize {
        let axis = |v: f64| (v / Self::CELL + (self.side / 2) as f64).floor() as usize;
        axis(p.z) * self.side + axis(p.x)
    }

    fn add(&mut self, index: usize, tree: &LandscapeTree) {
        let slot = self.slot(tree.position);
        self.cells[slot].push(index);
    }

    fn fits(&self, trees: &[LandscapeTree], candidate: &LandscapeTree) -> bool {
        let p = candidate.position;
        let slot = self.slot(p);
        for row in [slot - self.side, slot, slot + self.side] {
            for cell in &self.cells[row - 1..=row + 1] {
                for &i in cell {
                    let other = &trees[i];
                    let q = other.position;
                    if (p.x - q.x).powi(2) + (p.z - q.z).powi(2)
                        < ecology::separation(candidate, other).powi(2)
                    {
                        return false;
                    }
                }
            }
        }
        true
    }
}

fn mantle_count(count: usize) -> usize {
    count.saturating_sub(HERO_COUNT) * 22 / 64
}

/// A uniform proposal mixed with short-range dispersal from mature trees
/// and new recruits. Keep an independent tail so every gap stays reachable.
fn proposal(id: u64, radius: f64, crest: bool, nurses: &[LandscapeTree]) -> (f64, f64) {
    if !nurses.is_empty() && unit(id, 8) < 0.80 {
        let nurse = &nurses[(unit(id, 9) * nurses.len() as f64) as usize];
        let distance = MIN_GAP + unit(id, 10) * (2.0 + nurse.crown_radius_m());
        let (s, c) = (TAU * unit(id, 11)).sin_cos();
        (
            nurse.position.x + distance * c,
            nurse.position.z + distance * s,
        )
    } else if crest {
        (
            (2.0 * unit(id, 1) - 1.0) * radius,
            (2.0 * unit(id, 2) - 1.0) * radius,
        )
    } else {
        let r = radius * unit(id, 1).sqrt();
        let (s, c) = (TAU * unit(id, 2)).sin_cos();
        (r * c, r * s)
    }
}

struct Planting {
    trees: Vec<LandscapeTree>,
    track: Vec<(f64, f64)>,
    attempt: u64,
}

impl Planting {
    fn scatter(&mut self, target: usize, radius: f64, crest: bool) {
        let start = self.trees.len();
        let mature_end = target - ((target - start) * 35 + 50) / 100;
        let mut grid = Neighbours::new(radius, &self.trees);
        let end = self.attempt + 500_000;
        while self.trees.len() < target && self.attempt < end {
            self.attempt += 1;
            let id = self.attempt;
            let young = self.trees.len() >= mature_end;
            let nurses = if young { &self.trees[start..] } else { &[] };
            let (x, z) = proposal(id, radius, crest, nurses);
            let r = x.hypot(z);
            if (crest && (r < FOREST_RADIUS || x.abs().max(z.abs()) > radius))
                || (!crest && r > radius)
            {
                continue;
            }
            let soil = site(x, z);
            if unit(id, 7) >= ecology::retention(soil, x, z, young) {
                continue;
            }
            let stand = ecology::niche(soil, x, z, unit(id, 3));
            let age = if young {
                12.0 + (unit(id, 4) * 14.0).floor()
            } else {
                36.0 + (unit(id, 4) * 33.0).floor()
            };
            let seed = FIRST_SEED + (self.trees.len() - HERO_COUNT) as u32;
            let candidate = tree(stand, seed, age, x, z, TAU * unit(id, 5));
            if !grid.fits(&self.trees, &candidate) {
                continue;
            }
            if let Some(t) = seated(candidate, soil, &self.track) {
                grid.add(self.trees.len(), &t);
                self.trees.push(t);
            }
        }
    }
}

/// The eight showcases first, then the woodland and its skyline. An
/// unusually large requested population can expand past the default disc.
pub fn landscape_specs(count: usize) -> Vec<LandscapeTree> {
    let track = flight::corridor_track();
    let trees = heroes()
        .into_iter()
        .take(count)
        .map(|t| {
            let p = t.position;
            seated(t, site(p.x, p.z), &track).expect("showcase tree needs clear, supported ground")
        })
        .collect();
    let mut planting = Planting {
        trees,
        track,
        attempt: 0,
    };
    let gorge = count - mantle_count(count);
    let mut radius = FOREST_RADIUS;
    while planting.trees.len() < gorge {
        planting.scatter(gorge, radius, false);
        radius += 15.0;
    }
    if planting.trees.len() < count {
        planting.scatter(count, MANTLE_HALF, true);
    }
    while planting.trees.len() < count {
        planting.scatter(count, radius, false);
        radius += 15.0;
    }
    planting.trees
}
