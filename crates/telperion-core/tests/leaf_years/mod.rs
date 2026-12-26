//! How much of a crown's foliage comes and goes from one year to the next.
//! Leaves are counted in half-metre cells. A cell flips when one of three
//! years running holds at least `FEWEST` leaves and the middle year has under
//! half of its smaller neighbour or over twice its larger one.
use std::collections::HashMap;
use telperion_core::{mesh::GrowthSession, mesh::TreeMesh, Family};

const CELL: f64 = 0.5;
const FEWEST: u32 = 20;

/// Leaves by cell in one year's tree.
pub type Crown = HashMap<[i32; 3], u32>;

pub fn crown(mesh: &TreeMesh) -> Crown {
    let mut cells = Crown::new();
    let instances = &mesh.foliage.instances;
    for &leaf in &instances.leaves {
        let p = instances.reference.position(leaf);
        let cell = [p.x, p.y, p.z].map(|v| (v / CELL).floor() as i32);
        *cells.entry(cell).or_default() += 1;
    }
    cells
}

/// The flipped leaves of three years running, as a share of every cell's
/// largest count.
pub fn flipping_share(years: [&Crown; 3]) -> f64 {
    let mut most: HashMap<[i32; 3], u32> = HashMap::new();
    for (&cell, &n) in years.into_iter().flatten() {
        let m = most.entry(cell).or_default();
        *m = n.max(*m);
    }
    let count = |year: &Crown, cell: &[i32; 3]| year.get(cell).copied().unwrap_or(0);
    let flips = |cell: &[i32; 3]| {
        let [before, middle, after] = years.map(|y| count(y, cell));
        2 * middle < before.min(after) || middle > 2 * before.max(after)
    };
    let (mut flipped, mut all) = (0u64, 0u64);
    for (cell, &n) in &most {
        all += u64::from(n);
        if n >= FEWEST && flips(cell) {
            flipped += u64::from(n);
        }
    }
    flipped as f64 / all.max(1) as f64
}

/// The tree in leaf at each age from `from` to `to`, handed to `each`.
pub fn over_years(mut family: Family, from: u32, to: u32, mut each: impl FnMut(u32, &TreeMesh)) {
    family.age = f64::from(to);
    let mut session = GrowthSession::begin(family).unwrap();
    for age in from..=to {
        session.grow_to(f64::from(age)).unwrap();
        each(age, &session.drawn(f64::from(age)).unwrap());
    }
}
