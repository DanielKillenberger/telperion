//! The hectare as one world grid, and its coarser levels, each made only by
//! adding eight children.
use super::summary::{Cell, Summary, BASE_M, INNER, SHOT_SHARE};
use telperion_core::math::Vec3;

pub const NONE: u32 = u32::MAX;
/// Levels kept: cells of 0.5, 1, 2 and 4 m.
pub const LEVELS: usize = 4;
/// Every level's cells must nest, so the grid starts on a multiple of this
/// many base cells and is a multiple of it long.
const BLOCK: i32 = 1 << (LEVELS - 1);

#[derive(Clone, Debug)]
pub struct Grid {
    pub level: usize,
    pub side: f64,
    /// The first cell's number in this level's own cells.
    pub first: [i32; 3],
    pub dims: [usize; 3],
    pub index: Vec<u32>,
    pub cells: Vec<Cell>,
    /// Each stored cell's place in the grid.
    pub at: Vec<[usize; 3]>,
}

impl Grid {
    fn empty(level: usize, first: [i32; 3], dims: [usize; 3]) -> Self {
        Self {
            level,
            side: BASE_M * f64::from(1 << level),
            first,
            dims,
            index: vec![NONE; dims.iter().product()],
            cells: Vec::new(),
            at: Vec::new(),
        }
    }

    fn slot(&mut self, at: [usize; 3]) -> &mut Cell {
        let i = self.flat(at);
        if self.index[i] == NONE {
            self.index[i] = self.cells.len() as u32;
            self.cells.push(Cell::default());
            self.at.push(at);
        }
        &mut self.cells[self.index[i] as usize]
    }

    pub fn flat(&self, [x, y, z]: [usize; 3]) -> usize {
        x + self.dims[0] * (y + self.dims[1] * z)
    }

    pub fn origin(&self) -> Vec3 {
        let [x, y, z] = self.first.map(|v| f64::from(v) * self.side);
        Vec3::new(x, y, z)
    }

    pub fn centre(&self, slot: usize) -> Vec3 {
        let [x, y, z] = self.at[slot].map(|v| (v as f64 + 0.5) * self.side);
        self.origin() + Vec3::new(x, y, z)
    }

    /// The trees added into one grid of base cells.
    pub fn of(trees: &[Summary]) -> Self {
        let mut low = [i32::MAX; 3];
        let mut high = [i32::MIN; 3];
        for (key, _) in trees.iter().flatten() {
            for a in 0..3 {
                low[a] = low[a].min(key[a]);
                high[a] = high[a].max(key[a]);
            }
        }
        let first = low.map(|v| v.div_euclid(BLOCK) * BLOCK);
        let dims: [usize; 3] =
            std::array::from_fn(|a| (((high[a] - first[a]) / BLOCK + 1) * BLOCK) as usize);
        let mut grid = Self::empty(0, first, dims);
        for (key, cell) in trees.iter().flatten() {
            let at = std::array::from_fn(|a| (key[a] - first[a]) as usize);
            grid.slot(at).add(cell);
        }
        grid
    }

    /// The next level: every cell the sum of its eight children, and the
    /// unevenness between those eight.
    pub fn coarser(&self) -> Self {
        let first = self.first.map(|v| v / 2);
        let mut up = Self::empty(self.level + 1, first, self.dims.map(|d| d / 2));
        let mut squares: Vec<f64> = Vec::new();
        for (cell, at) in self.cells.iter().zip(&self.at) {
            let parent = at.map(|v| v / 2);
            up.slot(parent).add(cell);
            let slot = up.index[up.flat(parent)] as usize;
            squares.resize(up.cells.len(), 0.0);
            squares[slot] += cell.area().powi(2);
        }
        for (cell, square) in up.cells.iter_mut().zip(squares) {
            let between = square - cell.area().powi(2) / 8.0;
            let shot = SHOT_SHARE * f64::from(cell.shot);
            cell.uneven[self.level + INNER] = (between - shot) as f32;
        }
        up
    }

    pub fn levels(trees: &[Summary]) -> Vec<Self> {
        let mut out = vec![Self::of(trees)];
        while out.len() < LEVELS {
            out.push(out[out.len() - 1].coarser());
        }
        out
    }

    /// Bytes of the stored cells and of the index that finds them.
    pub fn bytes(&self) -> (usize, usize) {
        (self.cells.len() * size_of::<Cell>(), self.index.len() * 4)
    }
}

/// The additive part of every cell summed in float64: 9 areas, 12 facing
/// moments, 3 side moments, the shot term and the scales inside a base cell.
pub fn totals<'a>(cells: impl Iterator<Item = &'a Cell>) -> [f64; 28] {
    let mut out = [0.0; 28];
    for c in cells {
        let parts = (c.leaf.iter())
            .chain(&c.wood)
            .chain([&c.flower])
            .chain(&c.leaf_facing)
            .chain(&c.wood_facing)
            .chain(&c.leaf_side)
            .chain([&c.shot])
            .chain(&c.uneven[..INNER]);
        out.iter_mut()
            .zip(parts)
            .for_each(|(o, &v)| *o += f64::from(v));
    }
    out
}

/// Each level's totals against the sum over the trees: the largest relative
/// difference. Refused past what float32 storage rounds.
pub fn check(trees: &[Summary], levels: &[Grid]) -> Result<f64, String> {
    let want = totals(trees.iter().flatten().map(|(_, c)| c));
    let scale = want.iter().fold(0.0f64, |a, v| a.max(v.abs()));
    let mut worst = 0.0f64;
    for grid in levels {
        let got = totals(grid.cells.iter());
        for (i, (g, w)) in got.iter().zip(&want).enumerate() {
            // Signed moments may cancel; they are held to the largest total.
            let base = if (9..15).contains(&i) || i < 9 {
                w.abs().max(1e-3 * scale)
            } else {
                scale
            };
            worst = worst.max((g - w).abs() / base);
        }
    }
    match worst < 1e-5 {
        true => Ok(worst),
        false => Err(format!("a level's totals are off by {worst:e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{scene, summary::summarise};

    /// Two grown trees whose crowns share cells: every level holds exactly
    /// what the two trees hold.
    #[test]
    fn every_level_holds_the_sum_of_the_trees() {
        let trees: Vec<Summary> = scene::specs(2, 1)
            .iter()
            .map(|s| {
                let small = scene::Spec { age: 12.0, ..*s };
                let (_, mesh) = scene::grow(&small).unwrap();
                summarise(&mesh, s.species, s.pos, s.yaw)
            })
            .collect();
        let levels = Grid::levels(&trees);
        assert!(check(&trees, &levels).unwrap() < 1e-5);
        assert!(levels
            .windows(2)
            .all(|w| w[1].cells.len() < w[0].cells.len()));
    }
}
