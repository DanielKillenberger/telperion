//! The groups of a crown at doubling sizes, for a renderer that picks a size
//! for every part of the view. They are the groups the steps draw, each in
//! one of the next size, and one stretched leaf stands for each.
use super::{
    boxes::{extent, Boxes},
    cover::{Cover, PASSING, QUICK},
    crown::Crown,
    fit::{Fit, Own},
    solid::Solid,
    solved,
};
use crate::{
    foliage::{Element, Instances},
    math::{sort_by, Vec3},
    pipeline::foliage::margin::Cutout,
};
use std::ops::Range;

/// One leaf in the place of a group, stretched along its own three axes.
#[derive(Debug, Clone, PartialEq)]
pub struct CrownPiece {
    /// The group in `CrownLevels::order`.
    pub leaves: Range<usize>,
    /// The largest of the group, which lends the piece its colour.
    pub largest: u32,
    /// Where the leaf's own origin stands.
    pub at: Vec3,
    /// Where the leaf's own x, y and z point.
    pub turn: [Vec3; 3],
    /// How many times the element's size it is along each.
    pub by: [f64; 3],
    /// The size of one leaf of the group, as a multiple of the element.
    pub leaf: f64,
    /// The mean of the group's sky visibility.
    pub sky: u8,
    /// Of what an eye sees of the group, the share the sun behind it reaches.
    pub lit: f64,
}

/// The groups of one size.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CrownLevel {
    /// How wide a group is at most in metres, twice as wide deep in shade.
    pub size: f64,
    pub pieces: Vec<CrownPiece>,
}

/// Groups at doubling sizes, the finest first. A level's groups lie in the
/// next level's, in the same order.
#[derive(Debug, Clone, PartialEq)]
pub struct CrownLevels {
    /// Every leaf, group after group at each level.
    pub order: Vec<u32>,
    pub levels: Vec<CrownLevel>,
}

impl CrownLevels {
    /// Every leaf by itself.
    fn alone(leaves: usize) -> Self {
        Self {
            order: (0..leaves as u32).collect(),
            levels: Vec::new(),
        }
    }
}

impl Default for CrownLevels {
    fn default() -> Self {
        Self::alone(0)
    }
}

/// The share of the groups allowed that is aimed at, and the guesses it takes.
const NEAR: f64 = 0.95;
const TRIES: usize = 8;

/// The corners of the mesh `indices` draw, each once.
fn corners(element: &Element, indices: &[u32]) -> Vec<Vec3> {
    let mut drawn = indices.to_vec();
    sort_by(&mut drawn, u32::cmp);
    drawn.dedup();
    let at = |&v: &u32| element.positions[v as usize];
    drawn.iter().map(at).collect()
}

/// The mesh the pieces of one size are drawn with, and the box round it.
struct Worn<'a> {
    mesh: &'a [u32],
    solid: Solid<'a>,
    held: (Vec3, Vec3),
}

impl<'a> Worn<'a> {
    fn new(element: &Element, mesh: &'a [u32], cut: Option<Cutout<'a>>) -> Self {
        Self {
            mesh,
            solid: Solid::new(&element.positions, mesh, cut),
            held: extent(corners(element, mesh).into_iter()),
        }
    }
}

/// What a renderer asks of a crown's groups.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrownRequest {
    /// The most groups of the finest size.
    pub most: usize,
    /// How many sizes, or fewer where one group holds it all.
    pub levels: usize,
    /// Another year soon takes this one's place: a rougher look will do.
    pub passing: bool,
    /// How many pixels wide a group gets before it splits.
    pub split: f64,
    /// How many pixels a metre takes where leaves take the finest groups' place.
    pub near: f64,
}

/// The crown in groups, then in groups twice as wide each time, at each size as
/// wide as makes them cover what the leaves do. `drawn` gives the triangles
/// `element` is drawn with where a metre of it takes so many pixels. Stretched
/// over a group a finer mesh covers more, so each size is asked with the finest
/// its groups wear. Wood is no part of it: a leaf stands for leaves alone.
pub fn crown_levels<'a>(
    element: &'a Element,
    drawn: impl Fn(f64) -> &'a [u32],
    instances: &'a Instances,
    request: CrownRequest,
) -> CrownLevels {
    let crown = Crown::new(element, instances, 0).filter(|_| !drawn(0.0).is_empty());
    let Some(crown) = crown else {
        // No coarse mesh to stand for a group: every leaf by itself.
        return CrownLevels::alone(instances.len());
    };
    let coarsest = drawn(0.0);
    // Every piece is laid by its coarsest mesh, whichever it wears.
    let own = Own::square(corners(element, coarsest));
    let at: Vec<Vec3> = crown.middles().collect();
    let (low, high) = extent(at.iter().copied());
    let (middle, sides) = (low.lerp(high, 0.5), high - low);
    let round = (sides.x * sides.x + sides.z * sides.z).sqrt();
    // A leaf alone still fills some of the view.
    let reach = 0.55 * round.max(sides.y) + crown.reach();
    let look = match request.passing {
        true => PASSING,
        false => QUICK,
    };
    let empty = Cover::new(middle, reach, 0.25, look);
    let mut cover = empty.clone();
    crown.cover(std::slice::from_mut(&mut cover));
    let whole = cover.area();
    let boxes = crown.boxes(at, 0.0);
    let (size, mut groups) = finest(&boxes, sides.length(), request.most.max(1));
    let (mut sizes, mut wider) = (Vec::<Vec<_>>::new(), size);
    while sizes.len() < request.levels {
        let (one, finer) = (groups.len() == 1, sizes.last());
        let finer = finer.map_or(&[][..], |f| f);
        sizes.push(crown.laid_groups(&boxes.order, groups, finer, &own));
        if one {
            break;
        }
        wider *= 2.0;
        groups = boxes.groups(wider);
    }
    let order = boxes.into_order();
    crown.reached(&order, &mut sizes, &own);
    let leaf = crown.leaf();
    let mut near = request.near;
    let mut worn = Worn::new(element, coarsest, crown.cutout());
    let (mut size, mut wide) = (size, 1.0);
    let mut levels = Vec::new();
    for groups in sizes {
        let fits: Vec<_> = groups.iter().map(|g| crown.stood(&g.1, &own)).collect();
        let mesh = drawn(leaf * near.max(request.split / size));
        near = 0.0;
        if !std::ptr::eq(mesh, worn.mesh) {
            worn = Worn::new(element, mesh, crown.cutout());
        }
        wide = solved(whole, &empty, wide, &|wide, cover| {
            fits.iter()
                .for_each(|fit| fit.widened(wide).cover(&worn.solid, worn.held, cover));
        });
        let piece = |(group, fit): (&(Range<usize>, _), &Fit)| {
            crown.stamped(&order[group.0.clone()], group, &fit.widened(wide))
        };
        levels.push(CrownLevel {
            size,
            pieces: groups.iter().zip(&fits).map(piece).collect(),
        });
        size *= 2.0;
    }
    CrownLevels { order, levels }
}

/// The crown in `most` groups or a few less, and their size.
fn finest(boxes: &Boxes, across: f64, most: usize) -> (f64, Vec<Range<usize>>) {
    // Leaves lie about the outside of a crown: half the size, four times
    // the groups. A crown that differs is met by the next guess.
    let next = |size: f64, groups: usize| size * (groups as f64 / (NEAR * most as f64)).sqrt();
    let mut size = across * (most as f64).sqrt().recip();
    let mut held = (across, boxes.groups(across));
    for _ in 0..TRIES {
        let groups = boxes.groups(size);
        let count = groups.len();
        if count <= most && count > held.1.len() {
            held = (size, groups);
        }
        if held.1.len() as f64 > (2.0 * NEAR - 1.0) * most as f64 {
            break;
        }
        size = next(size, count);
    }
    held
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mesh, presets::Preset};

    fn spruce() -> mesh::TreeMesh {
        let mut f = Preset::NorwaySpruce.parameters();
        f.age = 12.0;
        mesh::drawn(&f).unwrap()
    }

    fn coarsest(element: &Element) -> &[u32] {
        let drawn = element.levels[0].indices.clone();
        &element.level_indices[drawn.start as usize..drawn.end as usize]
    }

    fn asked(most: usize, levels: usize) -> CrownRequest {
        CrownRequest {
            most,
            levels,
            passing: false,
            split: 5.5,
            near: 0.0,
        }
    }

    #[test]
    fn every_group_lies_in_one_of_the_next_size_and_no_leaf_is_lost() {
        let tree = spruce();
        let (element, leaves) = (&tree.foliage.element, &tree.foliage.instances);
        let drawn = coarsest(element);
        let most = leaves.len() / 4;
        let crown = crown_levels(element, |_| drawn, leaves, asked(most, 4));
        assert_eq!(crown.levels.len(), 4);
        let finest = crown.levels[0].pieces.len();
        assert!((most / 2..=most).contains(&finest), "{finest} of {most}");
        let mut held = crown.order.clone();
        held.sort_unstable();
        assert!(held.into_iter().eq(0..leaves.len() as u32));
        for pair in crown.levels.windows(2) {
            assert_eq!(pair[1].size, 2.0 * pair[0].size);
            let mut fine = pair[0].pieces.iter().peekable();
            for wide in &pair[1].pieces {
                let mut at = wide.leaves.start;
                while let Some(p) = fine.next_if(|p| p.leaves.start < wide.leaves.end) {
                    assert_eq!(p.leaves.start, at);
                    at = p.leaves.end;
                }
                assert_eq!(at, wide.leaves.end);
            }
            assert!(fine.next().is_none());
        }
    }

    #[test]
    fn a_leaf_alone_is_itself() {
        let tree = spruce().foliage;
        let mut one = tree.instances.clone();
        one.leaves.truncate(1);
        one.sky_visibility.truncate(1);
        let element = &tree.element;
        let crown = crown_levels(element, |_| coarsest(element), &one, asked(9, 4));
        let [level] = &crown.levels[..] else {
            panic!("{} levels", crown.levels.len())
        };
        let (piece, leaf) = (&level.pieces[0], one.matrix(0));
        assert_eq!((piece.leaves.clone(), piece.largest), (0..1, 0));
        // Along its axis; across it, it is as wide as the crown's cover asks.
        let p = Vec3::new(0.0, 0.05, 0.0);
        let own = [p.x, p.y, p.z];
        let put = (0..3).fold(piece.at, |at, k| {
            at + piece.turn[k] * (piece.by[k] * own[k])
        });
        let meant = crate::foliage::transform_point(&leaf, p);
        assert!(
            (put - meant).length() < 0.01 * p.length() * piece.leaf,
            "{put:?} {meant:?}"
        );
    }
}
