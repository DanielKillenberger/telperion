//! The groups of a crown at doubling sizes, for a renderer that picks a size
//! for every part of the view. They are the groups the steps draw, each in
//! one of the next size, and one stretched leaf stands for each.
use super::{
    boxes::{extent, Boxes},
    cover::{Cover, BANDS, PASSING, QUICK},
    crown::Crown,
    fit::{Fit, Own},
    solid::Solid,
    solve::{tapered, Tapered},
};
use crate::{
    foliage::{Element, Instances},
    math::{sort_by, Vec3},
    pipeline::foliage::margin::Cutout,
};
use std::{cell::LazyCell, ops::Range};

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
    /// The widths found for each size.
    pub widths: Vec<CrownWidths>,
}

/// How wide the pieces of one size are drawn at each height of the crown, as
/// natural logarithms.
pub type CrownWidths = [f64; BANDS];

impl CrownLevels {
    /// Every leaf by itself.
    fn alone(leaves: usize) -> Self {
        Self {
            order: (0..leaves as u32).collect(),
            levels: Vec::new(),
            widths: Vec::new(),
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
pub(super) struct Stamp<'a> {
    pub(super) own: Own,
    solid: Solid<'a>,
    held: (Vec3, Vec3),
}

impl<'a> Stamp<'a> {
    fn new(element: &Element, indices: &[u32], cut: Option<Cutout<'a>>) -> Self {
        let mut drawn = indices.to_vec();
        sort_by(&mut drawn, u32::cmp);
        drawn.dedup();
        let points: Vec<Vec3> = drawn
            .iter()
            .map(|&v| element.positions[v as usize])
            .collect();
        Self {
            solid: Solid::new(&element.positions, indices, cut),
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
    /// Another year soon takes this one's place: a rougher look will do.
    pub passing: bool,
}

/// The crown in groups, then in groups twice as wide each time. The pieces are
/// drawn with the triangles `drawn` of `element`, and at each size as wide as
/// makes them cover what the leaves do. Wood is no part of it: a leaf stands
/// for leaves alone. The search for those widths is most of the work, and is
/// left out for the sizes whose `known` ones an earlier call found for the same
/// crown and request.
pub fn crown_levels(
    element: &Element,
    drawn: &[u32],
    instances: &Instances,
    request: CrownRequest,
    known: &[CrownWidths],
) -> CrownLevels {
    let crown = Crown::new(element, instances, 0).filter(|_| !drawn.is_empty());
    let Some(crown) = crown else {
        // No coarse mesh to stand for a group: every leaf by itself.
        return CrownLevels::alone(instances.len());
    };
    let stamp = Stamp::new(element, drawn, crown.cutout());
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
    let empty = Cover::new(middle, reach, 0.25, look).leaning();
    let whole = LazyCell::new(|| {
        let mut cover = empty.clone();
        crown.cover(std::slice::from_mut(&mut cover));
        cover.bands()
    });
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
    let (mut size, mut wide) = (size, Tapered::even(1.0));
    let (mut levels, mut widths) = (Vec::new(), Vec::new());
    for groups in sizes {
        let fits: Vec<_> = groups.iter().map(|g| crown.stood(&g.1, &stamp)).collect();
        let drawn = |fit: &Fit, wide: &Tapered| fit.widened(wide.at(empty.band(fit.middle)));
        wide = match known.get(levels.len()) {
            Some(found) => Tapered(*found),
            None => tapered(*whole, &empty, wide, &|wide, cover| {
                let pieces = fits.iter().map(|fit| drawn(fit, wide));
                pieces.for_each(|fit| fit.cover(&stamp.solid, stamp.held, cover));
            }),
        };
        widths.push(wide.0);
        let piece = |(group, fit): (&(Range<usize>, _), &Fit)| {
            crown.stamped(&order[group.0.clone()], group, &drawn(fit, &wide))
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
        widths,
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
    use crate::{mesh, pipeline::steps::cover::CLOSE, presets::Preset};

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
        }
    }

    #[test]
    fn every_group_lies_in_one_of_the_next_size_and_no_leaf_is_lost() {
        let tree = spruce();
        let (element, leaves) = (&tree.foliage.element, &tree.foliage.instances);
        let drawn = coarsest(element);
        let most = leaves.len() / 4;
        let crown = crown_levels(element, drawn, leaves, asked(most, 4), &[]);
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

    /// Its wide groups are as wide as the whole crown. With one width for all,
    /// solved on a grid its upright edges fell on alike in every row, they hid
    /// 0.69 to 0.84 of what the leaves do up its middle and twice to three
    /// times as much at its tip.
    #[test]
    fn a_slim_crown_keeps_its_breadth_at_every_height_and_size() {
        let json = include_str!(
            "../../../../telperion-render/src/forest/far_cover/italian-cypress.family.json"
        );
        let family = crate::params::saved::read(json.as_bytes()).unwrap();
        let tree = mesh::drawn(&family).unwrap();
        let (element, leaves) = (&tree.foliage.element, &tree.foliage.instances);
        let drawn = coarsest(element);
        let got = crown_levels(element, drawn, leaves, asked(leaves.len() * 3 / 10, 4), &[]);
        let crown = Crown::new(element, leaves, 0).unwrap();
        let (low, high) = extent(crown.middles());
        let views = [0.15, 0.3, 0.45, 0.6, 0.75].map(|up| {
            let empty = Cover::new(low.lerp(high, up), 1.0, 0.1, CLOSE);
            let mut all = empty.clone();
            crown.cover(std::slice::from_mut(&mut all));
            (empty, all.area())
        });
        assert_eq!(got.levels.len(), 4);
        // Of the leaf's thousands of points the few a piece is drawn with.
        let mut used = drawn.to_vec();
        used.sort_unstable();
        used.dedup();
        let place = |v: &u32| used.binary_search(v).unwrap() as u32;
        let few: Vec<u32> = drawn.iter().map(place).collect();
        let cutout = crown.cutout().map(|(cut, on)| {
            let on: Vec<_> = used.iter().map(|&v| on[v as usize]).collect();
            (cut, on)
        });
        let cutout = cutout.as_ref().map(|(cut, on)| (*cut, &on[..]));
        for level in &got.levels {
            let shares = views.each_ref().map(|(empty, all)| {
                let mut seen = empty.clone();
                for piece in &level.pieces {
                    let points: Vec<_> = (used.iter())
                        .map(|&v| {
                            let p = element.positions[v as usize];
                            let own = [p.x, p.y, p.z];
                            (0..3).fold(piece.at, |at, k| {
                                at + piece.turn[k] * (piece.by[k] * own[k])
                            })
                        })
                        .collect();
                    seen.triangles(&points, &few, cutout);
                }
                seen.area() / all
            });
            println!("groups of {:.3} m: {shares:.2?}", level.size);
            assert!(
                shares.iter().all(|s| (0.88..=1.12).contains(s)),
                "{shares:?}"
            );
        }
    }

    #[test]
    fn known_widths_give_the_same_groups_and_are_the_ones_used() {
        let tree = spruce().foliage;
        let (element, leaves) = (&tree.element, &tree.instances);
        let ask = |known: &[CrownWidths]| {
            let most = leaves.len() / 4;
            crown_levels(element, coarsest(element), leaves, asked(most, 4), known)
        };
        let found = ask(&[]);
        assert_eq!(found.widths.len(), 4);
        // All of them, or those of the finest sizes with the rest searched for.
        for some in [4, 2] {
            assert_eq!(ask(&found.widths[..some]), found);
        }
        let other = found.widths.iter().map(|w| w.map(|w| w + 0.1));
        assert_ne!(ask(&other.collect::<Vec<_>>()).levels, found.levels);
    }

    #[test]
    fn a_leaf_alone_is_itself() {
        let tree = spruce().foliage;
        let mut one = tree.instances.clone();
        one.leaves.truncate(1);
        one.sky_visibility.truncate(1);
        let element = &tree.element;
        let crown = crown_levels(element, coarsest(element), &one, asked(9, 4), &[]);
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

    #[test]
    fn leaves_of_no_size_at_one_place_have_finite_groups() {
        let tree = spruce().foliage;
        let element = &tree.element;
        for count in [1, 3] {
            let mut none = tree.instances.clone();
            let [turn, at, last] = none.leaves[0];
            // The scale is the last word's high half.
            none.leaves = vec![[turn, at, last & 0xFFFF]; count];
            none.sky_visibility.truncate(count);
            none.validate().unwrap();
            let crown = crown_levels(element, coarsest(element), &none, asked(9, 4), &[]);
            for piece in crown.levels.iter().flat_map(|l| &l.pieces) {
                let [x, y, z] = [piece.at.x, piece.at.y, piece.at.z];
                let all = [x, y, z].into_iter().chain(piece.by);
                assert!(all.into_iter().all(f64::is_finite), "{piece:?}");
            }
        }
    }
}
