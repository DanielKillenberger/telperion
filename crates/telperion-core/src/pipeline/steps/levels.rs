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
    wood::cover_runs,
};
use crate::{
    foliage::{Element, Instances},
    math::{sort_by, Vec3},
    surface::Curve,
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
    /// How many times as large the finest pieces cover what the crown does
    /// with its thin wood as wide as `CrownRequest::stroke`.
    pub near: f64,
}

impl CrownLevels {
    /// Every leaf by itself.
    fn alone(leaves: usize) -> Self {
        Self {
            order: (0..leaves as u32).collect(),
            levels: Vec::new(),
            near: 1.0,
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

/// The mesh every piece is drawn with.
pub(super) struct Stamp {
    pub(super) own: Own,
    solid: Solid,
    held: (Vec3, Vec3),
}

impl Stamp {
    fn new(element: &Element, indices: &[u32]) -> Self {
        let mut drawn = indices.to_vec();
        sort_by(&mut drawn, u32::cmp);
        drawn.dedup();
        let points: Vec<Vec3> = drawn
            .iter()
            .map(|&v| element.positions[v as usize])
            .collect();
        Self {
            solid: Solid::new(&element.positions, indices),
            held: extent(points.iter().copied()),
            own: Own::square(points),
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
    /// Wood under this radius in metres is not drawn beside the groups.
    pub thin: f64,
    /// The least radius in metres a tree near by draws that wood with.
    pub stroke: f64,
    /// Another year soon takes this one's place: a rougher look will do.
    pub passing: bool,
}

/// The crown in groups, then in groups twice as wide each time. The pieces are
/// drawn with the triangles `drawn` of `element`, and at each size as wide as
/// makes them and the wood of `curve` that is drawn beside them cover what the
/// crown and all the wood do.
pub fn crown_levels(
    element: &Element,
    drawn: &[u32],
    instances: &Instances,
    curve: &Curve,
    request: CrownRequest,
) -> CrownLevels {
    let crown = Crown::new(element, instances, 0).filter(|_| !drawn.is_empty());
    let Some(crown) = crown else {
        // No coarse mesh to stand for a group: every leaf by itself.
        return CrownLevels::alone(instances.len());
    };
    let stamp = Stamp::new(element, drawn);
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
    let mut under = Cover::new(middle, reach, 0.25, look);
    cover_runs(curve, |r| r >= request.thin, 0.0, &mut under);
    let mut cover = under.clone();
    cover_runs(curve, |r| r < request.thin, 0.0, &mut cover);
    crown.cover(std::slice::from_mut(&mut cover));
    let whole = cover.area();
    cover_runs(curve, |r| r < request.thin, request.stroke, &mut cover);
    let bold = cover.area();
    let boxes = crown.boxes(at, 0.0);
    let (size, mut groups) = finest(&boxes, sides.length(), request.most.max(1));
    let (mut sizes, mut wider) = (Vec::<Vec<_>>::new(), size);
    while sizes.len() < request.levels {
        let (one, finer) = (groups.len() == 1, sizes.last());
        let finer = finer.map_or(&[][..], |f| f);
        sizes.push(crown.laid_groups(&boxes.order, groups, finer, &stamp));
        if one {
            break;
        }
        wider *= 2.0;
        groups = boxes.groups(wider);
    }
    let order = boxes.into_order();
    crown.reached(&order, &mut sizes, &stamp);
    let (mut size, mut wide) = (size, 1.0);
    let (mut levels, mut near) = (Vec::new(), 1.0);
    for groups in sizes {
        let fits: Vec<_> = groups.iter().map(|g| crown.stood(&g.1, &stamp)).collect();
        wide = solved(whole, &under, wide, &|wide, cover| {
            fits.iter()
                .for_each(|fit| fit.widened(wide).cover(&stamp.solid, stamp.held, cover));
        });
        if levels.is_empty() && bold > whole {
            near = solved(bold, &under, 1.0, &|near, cover| {
                let larger = |fit: &Fit| fit.widened(wide).scaled(near);
                fits.iter()
                    .for_each(|fit| larger(fit).cover(&stamp.solid, stamp.held, cover));
            });
        }
        let piece = |(group, fit): (&(Range<usize>, _), &Fit)| {
            crown.stamped(&order[group.0.clone()], group, &fit.widened(wide))
        };
        levels.push(CrownLevel {
            size,
            pieces: groups.iter().zip(&fits).map(piece).collect(),
        });
        size *= 2.0;
    }
    CrownLevels {
        order,
        levels,
        near,
    }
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

    fn asked(most: usize, levels: usize, thin: f64) -> CrownRequest {
        CrownRequest {
            most,
            levels,
            thin,
            stroke: 0.0,
            passing: false,
        }
    }

    #[test]
    fn every_group_lies_in_one_of_the_next_size_and_no_leaf_is_lost() {
        let tree = spruce();
        let (element, leaves) = (&tree.foliage.element, &tree.foliage.instances);
        let drawn = coarsest(element);
        let most = leaves.len() / 4;
        let crown = crown_levels(element, drawn, leaves, &tree.curve, asked(most, 4, 0.0));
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
    fn the_groups_hide_what_the_twigs_not_drawn_would() {
        let tree = spruce();
        let (element, leaves) = (&tree.foliage.element, &tree.foliage.instances);
        let widths = |thin: f64| {
            let most = leaves.len() / 4;
            let crown = crown_levels(
                element,
                coarsest(element),
                leaves,
                &tree.curve,
                asked(most, 2, thin),
            );
            let wide = |l: &CrownLevel| l.pieces.iter().map(|p| p.by[0]).sum::<f64>();
            crown.levels.iter().map(wide).collect::<Vec<_>>()
        };
        for (all, few) in widths(0.0).into_iter().zip(widths(0.014)) {
            assert!((1.01..1.5).contains(&(few / all)), "{}", few / all);
        }
    }

    #[test]
    fn near_groups_grow_for_twigs_drawn_wider_than_they_are() {
        let tree = spruce();
        let (element, leaves) = (&tree.foliage.element, &tree.foliage.instances);
        let near = |stroke: f64| {
            let asked = CrownRequest {
                stroke,
                ..asked(leaves.len() / 4, 1, 0.014)
            };
            crown_levels(element, coarsest(element), leaves, &tree.curve, asked).near
        };
        let [none, thin, wide] = [0.0, 0.004, 0.008].map(near);
        assert_eq!(none, 1.0);
        assert!(1.0 < thin && thin < wide && wide < 1.5, "{thin} {wide}");
    }

    #[test]
    fn a_leaf_alone_is_itself() {
        let tree = spruce().foliage;
        let mut one = tree.instances.clone();
        one.leaves.truncate(1);
        one.sky_visibility.truncate(1);
        let (element, bare) = (&tree.element, Curve::default());
        let crown = crown_levels(element, coarsest(element), &one, &bare, asked(9, 4, 0.0));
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
