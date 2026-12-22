//! The 1 m cells kept apart by tree. A cell's sum is the sum of its parts, so
//! a tree that is drawn as itself leaves the sums by weighing its parts less.
use super::{
    grid::Grid,
    summary::{Cell, Summary, INNER, SHOT_SHARE},
};
use std::collections::HashMap;

/// What one tree puts into one cell. A tree is of one species, so its two
/// areas need no species of their own.
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct Part {
    pub tree: u32,
    pub leaf: f32,
    pub wood: f32,
    pub leaf_shot: f32,
    pub wood_shot: f32,
    pub leaf_facing: [f32; 6],
    pub wood_facing: [f32; 6],
    pub leaf_side: [f32; 3],
    /// Within a quarter of a metre, of leaves and wood together and of each
    /// alone. At half a metre it depends on every tree in the cell and is
    /// worked out from the eighths.
    pub uneven: [f32; INNER],
    pub leaf_uneven: [f32; INNER],
    pub wood_uneven: [f32; INNER],
    /// The share of its area in each half-metre child, sixteen bits.
    pub leaf_eighths: [u32; 4],
    pub wood_eighths: [u32; 4],
}

/// A tree added up three times: whole, and its leaves and its wood alone.
pub struct Tree {
    pub all: Summary,
    pub leaves: Summary,
    pub wood: Summary,
}

/// A filled cell: its place in the grid, and its parts.
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
#[repr(C)]
pub struct Place {
    /// x and z in sixteen bits each.
    pub across: u32,
    pub up: u32,
    pub first: u32,
    pub count: u32,
}

pub struct Parts {
    pub cells: Vec<Place>,
    pub parts: Vec<Part>,
}

fn total(v: &[f32]) -> f32 {
    v.iter().sum()
}

fn add(a: &mut [f32], b: &[f32]) {
    a.iter_mut().zip(b).for_each(|(a, b)| *a += b);
}

/// Eight areas as shares of their sum.
fn eighths(areas: &[f64; 8]) -> [u32; 4] {
    let whole: f64 = areas.iter().sum();
    let mut out = [0; 4];
    for (k, a) in areas.iter().enumerate() {
        out[k / 2] |= ((a / whole.max(1e-12) * 65535.0).round() as u32) << (16 * (k % 2));
    }
    out
}

#[derive(Default)]
struct Gathered {
    part: Part,
    leaf: [f64; 8],
    wood: [f64; 8],
}

/// One tree's cells of this grid, each with the areas of its eight children.
fn of_tree(grid: &Grid, tree: u32, own: &Tree) -> HashMap<usize, Gathered> {
    let mut out: HashMap<usize, Gathered> = HashMap::new();
    let mut each = |summary: &Summary, put: &dyn Fn(&mut Gathered, &Cell, usize)| {
        for (key, cell) in summary {
            let at: [usize; 3] =
                std::array::from_fn(|a| (key[a].div_euclid(2) - grid.first[a]) as usize);
            let child = (0..3).fold(0, |c, a| c | (key[a].rem_euclid(2) as usize) << a);
            let slot = grid.index[grid.flat(at)] as usize;
            put(out.entry(slot).or_default(), cell, child);
        }
    };
    each(&own.all, &|g, cell, _| {
        g.part.tree = tree;
        g.part.leaf += total(&cell.leaf);
        g.part.wood += total(&cell.wood);
        add(&mut g.part.leaf_facing, &cell.leaf_facing);
        add(&mut g.part.wood_facing, &cell.wood_facing);
        add(&mut g.part.leaf_side, &cell.leaf_side);
        add(&mut g.part.uneven, &cell.uneven[..INNER]);
    });
    each(&own.leaves, &|g, cell, child| {
        g.part.leaf_shot += cell.shot;
        add(&mut g.part.leaf_uneven, &cell.uneven[..INNER]);
        g.leaf[child] += cell.area();
    });
    each(&own.wood, &|g, cell, child| {
        g.part.wood_shot += cell.shot;
        add(&mut g.part.wood_uneven, &cell.uneven[..INNER]);
        g.wood[child] += cell.area();
    });
    out
}

pub fn of(grid: &Grid, trees: &[Tree]) -> Parts {
    let mut by_cell: Vec<Vec<Part>> = vec![Vec::new(); grid.cells.len()];
    for (i, own) in trees.iter().enumerate() {
        for (slot, g) in of_tree(grid, i as u32, own) {
            by_cell[slot].push(Part {
                leaf_eighths: eighths(&g.leaf),
                wood_eighths: eighths(&g.wood),
                ..g.part
            });
        }
    }
    let mut parts = Vec::new();
    let cells = (by_cell.into_iter().zip(&grid.at))
        .map(|(mut own, at)| {
            own.sort_unstable_by_key(|p| p.tree);
            let first = parts.len() as u32;
            let count = own.len() as u32;
            parts.append(&mut own);
            Place {
                across: at[0] as u32 | (at[2] as u32) << 16,
                up: at[1] as u32,
                first,
                count,
            }
        })
        .collect();
    Parts { cells, parts }
}

/// The parts of a cell added up again, as the card does it. The areas by
/// species are left out: only the tree knows them.
fn joined(parts: &[Part]) -> (Cell, f64) {
    let mut cell = Cell::default();
    let mut areas = [0.0f64; 8];
    for p in parts {
        for (k, area) in areas.iter_mut().enumerate() {
            let share = |e: &[u32; 4]| f64::from(e[k / 2] >> (16 * (k % 2)) & 65535) / 65535.0;
            *area += f64::from(p.leaf) * share(&p.leaf_eighths);
            *area += f64::from(p.wood) * share(&p.wood_eighths);
        }
        let part = Cell {
            leaf: [p.leaf, 0.0, 0.0, 0.0],
            wood: [p.wood, 0.0, 0.0, 0.0],
            leaf_facing: p.leaf_facing,
            wood_facing: p.wood_facing,
            leaf_side: p.leaf_side,
            uneven: std::array::from_fn(|i| if i < INNER { p.uneven[i] } else { 0.0 }),
            shot: p.leaf_shot + p.wood_shot,
            ..Cell::default()
        };
        cell.add(&part);
    }
    let square: f64 = areas.iter().map(|a| a * a).sum();
    let half = square - cell.area().powi(2) / 8.0 - SHOT_SHARE * f64::from(cell.shot);
    cell.uneven[INNER] = half as f32;
    let area = cell.area();
    (cell, area)
}

/// The largest difference between a cell and its parts added up, as a share
/// of the cell's area (of its square for the unevenness).
pub fn apart(grid: &Grid, made: &Parts) -> f64 {
    let mut worst = 0.0f64;
    for (cell, place) in grid.cells.iter().zip(&made.cells) {
        let own = &made.parts[place.first as usize..(place.first + place.count) as usize];
        let (sum, area) = joined(own);
        let mut check =
            |a: f32, b: f32, of: f64| worst = worst.max((f64::from(a) - f64::from(b)).abs() / of);
        check(total(&cell.leaf), total(&sum.leaf), area);
        check(total(&cell.wood), total(&sum.wood), area);
        check(cell.shot, sum.shot, area);
        (0..6).for_each(|i| check(cell.leaf_facing[i], sum.leaf_facing[i], area));
        (0..6).for_each(|i| check(cell.wood_facing[i], sum.wood_facing[i], area));
        (0..3).for_each(|i| check(cell.leaf_side[i], sum.leaf_side[i], area));
        // Below a fine cell of 6 cm nothing is told apart: small areas are noise.
        let square = area.max(0.01).powi(2);
        (0..=INNER).for_each(|i| check(cell.uneven[i], sum.uneven[i], square));
    }
    worst
}
