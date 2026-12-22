//! The trees as sums at every size of cell from 6 cm to 4 m, each level made
//! only by adding eight cells of the one below. Fine levels stay apart by
//! tree, so that a tree can leave them; coarse ones hold all trees at once.
use super::scene::BARKS;
use super::summary::{pour, Kind, Patch, Sink, SCALES_M, SHOT_SHARE};
use std::collections::HashMap;
use telperion_core::{math::Vec3, mesh::TreeMesh};

/// The finest cell, metres. Below it leaves are single sheets, not a spread.
pub const FINEST_M: f64 = SCALES_M[0];
/// Cells of 6, 12, 25 and 50 cm by tree, and of 1, 2 and 4 m of all trees.
pub const BY_TREE: usize = 4;
pub const LEVELS: usize = 7;

pub fn side(level: usize) -> f64 {
    FINEST_M * f64::from(1 << level)
}

/// What one cell holds. All of it adds, but for the unevenness between the
/// eight cells just added, which is new at every level.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sum {
    /// Sheet area by species, m2.
    pub leaf: [f32; 4],
    pub wood: [f32; 4],
    /// Area times normal times normal: xx yy zz xy xz yz.
    pub leaf_facing: [f32; 6],
    pub wood_facing: [f32; 6],
    /// Area times normal: which face of the leaf, which side of the stem.
    pub leaf_side: [f32; 3],
    pub wood_side: [f32; 3],
    /// Area times the area of the single sheets it is of.
    pub leaf_shot: f32,
    pub wood_shot: f32,
    /// Area of the wood that is young, and of that which is old: as one
    /// species' cell keeps its colour. And area times colour, as all do.
    pub ages: [f32; 2],
    pub bark: [f32; 3],
    /// Per scale: of all sheets, of the leaves alone and of the wood alone.
    pub uneven: [[f32; 3]; SCALES_M.len()],
}

pub type Sums = HashMap<[i32; 3], Sum>;

impl Sum {
    pub fn leaves(&self) -> f32 {
        self.leaf.iter().sum()
    }

    pub fn woods(&self) -> f32 {
        self.wood.iter().sum()
    }

    /// Of all sheets, of leaves and of wood.
    fn areas(&self) -> [f64; 3] {
        let (leaf, wood) = (self.leaves().into(), self.woods().into());
        [leaf + wood, leaf, wood]
    }

    pub fn add(&mut self, o: &Self) {
        let each = |a: &mut [f32], b: &[f32]| a.iter_mut().zip(b).for_each(|(a, b)| *a += b);
        each(&mut self.leaf, &o.leaf);
        each(&mut self.wood, &o.wood);
        each(&mut self.leaf_facing, &o.leaf_facing);
        each(&mut self.wood_facing, &o.wood_facing);
        each(&mut self.leaf_side, &o.leaf_side);
        each(&mut self.wood_side, &o.wood_side);
        each(&mut self.ages, &o.ages);
        each(&mut self.bark, &o.bark);
        (self.uneven.iter_mut().zip(&o.uneven)).for_each(|(a, b)| each(a, b));
        self.leaf_shot += o.leaf_shot;
        self.wood_shot += o.wood_shot;
    }
}

/// One tree's cells of the finest level.
#[derive(Default)]
struct Finest(Sums);

impl Sink for Finest {
    fn put(&mut self, kind: Kind, p: &Patch, unit: f64) {
        let key = [p.at.x, p.at.y, p.at.z].map(|v| (v / FINEST_M).floor() as i32);
        let cell = self.0.entry(key).or_default();
        let (area, facing, side, shot) = match kind {
            Kind::Leaf(s) => (
                &mut cell.leaf[s],
                &mut cell.leaf_facing,
                &mut cell.leaf_side,
                &mut cell.leaf_shot,
            ),
            Kind::Wood(s, ages) => {
                let colour = BARKS[s].colour(ages);
                (0..2).for_each(|i| cell.ages[i] += (ages[i] * p.area) as f32);
                (0..3).for_each(|i| cell.bark[i] += (colour[i] * p.area) as f32);
                (
                    &mut cell.wood[s],
                    &mut cell.wood_facing,
                    &mut cell.wood_side,
                    &mut cell.wood_shot,
                )
            }
            // The drawn trees leave them out too, and `of` refuses them.
            Kind::Flower => return,
        };
        *area += p.area as f32;
        *shot += (p.area * unit) as f32;
        (0..6).for_each(|i| facing[i] += p.facing[i] as f32);
        let n = [p.side.x, p.side.y, p.side.z];
        (0..3).for_each(|i| side[i] += n[i] as f32);
    }
}

/// `tree` as it stands, in cells of the finest level.
pub fn of(tree: &TreeMesh, species: usize, pos: Vec3, yaw: f64, kept: f64) -> Result<Sums, String> {
    if tree.organ.as_ref().is_some_and(|o| !o.instances.is_empty()) {
        return Err("a tree in flower or fruit has no sums yet".into());
    }
    let mut finest = Finest::default();
    pour(tree, species, pos, yaw, kept, &mut finest);
    Ok(finest.0)
}

/// Cells of `level` from those below it.
pub fn raise(below: &Sums, level: usize) -> Sums {
    let mut up: HashMap<[i32; 3], (Sum, [f64; 3])> = HashMap::with_capacity(below.len() / 3);
    let mut keys: Vec<&[i32; 3]> = below.keys().collect();
    keys.sort_unstable();
    for key in keys {
        let cell = &below[key];
        let (sum, squares) = up.entry(key.map(|v| v.div_euclid(2))).or_default();
        sum.add(cell);
        (squares.iter_mut().zip(cell.areas())).for_each(|(s, a)| *s += a * a);
    }
    up.into_iter()
        .map(|(key, (mut sum, squares))| {
            let (leaf, wood) = (sum.leaf_shot.into(), sum.wood_shot.into());
            let shots: [f64; 3] = [leaf + wood, leaf, wood];
            for (i, area) in sum.areas().iter().enumerate() {
                let between = squares[i] - area * area / 8.0 - SHOT_SHARE * shots[i];
                sum.uneven[level - 1][i] = between as f32;
            }
            (key, sum)
        })
        .collect()
}

/// Area, facing and side of all cells: what no level may change.
pub fn total(cells: &Sums) -> [f64; 26] {
    let mut out = [0.0; 26];
    for c in cells.values() {
        let all = (c.leaf.iter()).chain(&c.wood).chain(&c.leaf_facing);
        let all = all.chain(&c.wood_facing).chain(&c.leaf_side);
        let all = all.chain(&c.wood_side);
        (out.iter_mut().zip(all)).for_each(|(o, &v)| *o += f64::from(v));
    }
    out
}
