//! The valley grows in two cohorts. Mature trees claim canopy space before
//! recruits take the lit edges of gaps or shelter beside established trees.
use std::f64::consts::TAU;
use telperion_core::math::Vec3;

use super::{
    flight,
    ground::{
        creek_x, fbm, mesh_height, shore_clearance, site, smoothstep, trail_clearance, unit, Site,
    },
    LandscapeTree, Stand,
};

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
/// opposite frames the next turn. A second open-grown crown stands
/// beyond the path, where the low meadow still excludes ridge trees.
fn heroes() -> [LandscapeTree; HERO_COUNT] {
    let bank = |z: f64, offset: f64| creek_x(z) + offset;
    [
        tree(Stand::Knoll, 9001, 58.0, bank(30.0, 11.5), 30.0, 0.6),
        tree(Stand::Glade, 9002, 38.0, bank(-2.0, -10.0), -2.0, 1.9),
        tree(Stand::Glade, 9003, 44.0, bank(-7.5, -12.0), -7.5, 4.1),
        tree(Stand::Glade, 9004, 49.0, bank(3.5, -13.0), 3.5, 5.3),
        tree(Stand::Shade, 9005, 54.0, bank(-40.0, 11.0), -40.0, 2.7),
        tree(Stand::Knoll, 9006, 50.0, bank(-56.0, -16.0), -56.0, 0.9),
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
pub(super) fn support(x: f64, z: f64, root: f64) -> (f64, f64) {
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

/// Largest horizontal radius (metres) around `tree` where `tree.position.y`
/// stays within 2.5 cm of the lowest valley terrain triangle in that disc,
/// guaranteeing no surface root bottom floats more than 3 cm above terrain.
pub(super) fn safe_root_reach_m(tree: &LandscapeTree) -> f64 {
    const MAX_PROBE_M: f64 = 6.0;
    const STEP_M: f64 = 0.25;
    const MAX_CLEARANCE_M: f64 = 0.025;
    let p = tree.position;
    let mut prev_r = tree.root_radius_m();
    let mut prev_drop = p.y - support(p.x, p.z, prev_r).0;
    if prev_drop > MAX_CLEARANCE_M {
        return 0.0;
    }
    let mut r = prev_r + STEP_M;
    while r <= MAX_PROBE_M {
        let drop = p.y - support(p.x, p.z, r).0;
        if drop > MAX_CLEARANCE_M {
            let span = (drop - prev_drop).max(1e-9);
            let t = ((MAX_CLEARANCE_M - prev_drop) / span).clamp(0.0, 1.0);
            return prev_r + t * (r - prev_r);
        }
        prev_r = r;
        prev_drop = drop;
        r += STEP_M;
    }
    MAX_PROBE_M
}

/// Smoothly retracts `family.traits.roots` on sloped valley sites so surface
/// roots stay grounded within 3 cm of the terrain mesh in Phase 1.
pub(super) fn apply_slope_root_retraction(
    tree: &LandscapeTree,
    family: &mut telperion_core::Family,
) {
    let reach = family.traits.roots.reach;
    if family.traits.roots.plate <= 0.0 || reach <= 0.0 {
        return;
    }
    let safe_m = safe_root_reach_m(tree);
    // Conservative collar radius bound across all four valley stands up to mature age,
    // dividing by `MAX_ROOT_REACH_VAR = 1.28` so the longest per-root reach stays inside `safe_m`.
    let r0_bound = (0.012 * tree.age.max(1.0).powf(0.85)).max(0.05);
    let max_reach_radii = ((safe_m / r0_bound - 0.90) / 1.28).max(0.0);
    let factor = (max_reach_radii / reach).clamp(0.0, 1.0);
    family.traits.roots.reach *= factor;
    let plate_fade = smoothstep(0.0, 1.5, family.traits.roots.reach);
    family.traits.roots.plate *= plate_fade;
}

/// Seat the downhill flare just under the actual ground triangles. Refuse
/// ledges where that would bury too much trunk on the uphill side.
pub(super) fn seated(
    mut tree: LandscapeTree,
    site: Site,
    track: &[(f64, f64)],
) -> Option<LandscapeTree> {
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

/// One empty cell around the valley makes every 3-by-3 lookup contiguous per row.
struct Neighbours {
    side: usize,
    cell_m: f64,
    cells: Vec<Vec<usize>>,
}

impl Neighbours {
    fn new(radius: f64, reach: f64, trees: &[LandscapeTree]) -> Self {
        let extent = trees.iter().fold(radius, |r, t| {
            r.max(t.position.x.abs()).max(t.position.z.abs())
        });
        // Keep storage linear even for a sparse stand or a tiny query radius.
        let cell_m = reach
            .max(extent / (trees.len() as f64).sqrt().max(12.0))
            .max(1.0);
        let side = 2 * (extent / cell_m).ceil() as usize + 3;
        let mut grid = Self {
            side,
            cell_m,
            cells: vec![Vec::new(); side * side],
        };
        for (i, t) in trees.iter().enumerate() {
            grid.add(i, t);
        }
        grid
    }

    fn slot(&self, p: Vec3) -> usize {
        let axis = |v: f64| ((v / self.cell_m).floor() + (self.side / 2) as f64) as usize;
        axis(p.z) * self.side + axis(p.x)
    }

    fn add(&mut self, index: usize, tree: &LandscapeTree) {
        let slot = self.slot(tree.position);
        self.cells[slot].push(index);
    }

    fn nearby(&self, p: Vec3) -> impl Iterator<Item = usize> + '_ {
        let slot = self.slot(p);
        [slot - self.side, slot, slot + self.side]
            .into_iter()
            .flat_map(|row| &self.cells[row - 1..=row + 1])
            .flatten()
            .copied()
    }

    fn shelter(&self, trees: &[LandscapeTree], x: f64, z: f64) -> f64 {
        self.nearby(Vec3::new(x, 0.0, z))
            .map(|i| {
                let t = &trees[i];
                let d2 = (x - t.position.x).powi(2) + (z - t.position.z).powi(2);
                t.canopy_density() * (1.0 - smoothstep(0.0, (1.5 * t.crown_radius_m()).powi(2), d2))
            })
            .fold(0.0, f64::max)
    }

    fn fits(&self, trees: &[LandscapeTree], candidate: &LandscapeTree) -> bool {
        let p = candidate.position;
        self.nearby(p).all(|i| {
            let q = trees[i].position;
            (p.x - q.x).powi(2) + (p.z - q.z).powi(2)
                >= ecology::separation(candidate, &trees[i]).powi(2)
        })
    }
}

/// Other tree indices within the inclusive horizontal radius, nearest first
/// with input index breaking ties. The cap applies per tree, so only uncapped
/// lists guarantee reciprocal links. With bounded local density and fixed
/// radius and cap, the grid visits a constant number of candidates per tree.
pub fn landscape_competition_neighbors(
    trees: &[LandscapeTree],
    max_distance_m: f64,
    max_neighbors: usize,
) -> Vec<Vec<usize>> {
    if max_neighbors == 0 || max_distance_m < 0.0 || max_distance_m.is_nan() {
        return vec![Vec::new(); trees.len()];
    }
    let grid = Neighbours::new(0.0, max_distance_m, trees);
    let mut candidates = Vec::new();
    let mut result = Vec::with_capacity(trees.len());
    for (i, tree) in trees.iter().enumerate() {
        let p = tree.position;
        candidates.clear();
        for j in grid.nearby(p) {
            let q = trees[j].position;
            let d2 = (p.x - q.x).powi(2) + (p.z - q.z).powi(2);
            if i != j && d2 <= max_distance_m.powi(2) {
                candidates.push((d2, j));
            }
        }
        let order =
            |a: &(f64, usize), b: &(f64, usize)| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1));
        if candidates.len() > max_neighbors {
            candidates.select_nth_unstable_by(max_neighbors, order);
            candidates.truncate(max_neighbors);
        }
        candidates.sort_unstable_by(order);
        result.push(candidates.iter().map(|&(_, j)| j).collect());
    }
    result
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
        let mut grid = Neighbours::new(radius, 2.0 * super::MAX_CROWN_RADIUS_M, &self.trees);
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
            let Some(soil) = ecology::retained_site(x, z, r, young, unit(id, 7)) else {
                continue;
            };
            let shelter = if young {
                grid.shelter(&self.trees, x, z)
            } else {
                0.0
            };
            let stand = ecology::niche(soil, x, z, shelter, unit(id, 3));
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
