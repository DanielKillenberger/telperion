//! A crown as the forest stores it: its leaves or, in their place, the
//! finest groups the core parts it into (`steps::crown_levels`), and up to
//! three levels of groups above, each twice as wide as the last. Every group
//! is drawn by the crown's own leaf, stretched along its axes to lie where
//! the group lies, so `forest_foliage_select.wgsl` can go from a group to
//! those in it, part by part of the view, without drawing any of them twice.
use bytemuck::{Pod, Zeroable};
use telperion_core::{
    foliage::{enlarged, Instances, Leaf, Reference, WITHERED},
    math::Vec3,
    steps::{CrownLevels, CrownPiece},
    surface::STROKE,
};

use super::f16_abs;

/// Levels of groups above the leaves.
pub(crate) const CLUSTER_LEVELS: usize = 3;

/// Low 31 bits of [`ClusterNodeGpu::parent_anchor`] of a group in no other.
pub(crate) const NO_PARENT_CLUSTER: u32 = 0x7FFF_FFFF;

/// Bit 31 of [`ClusterNodeGpu::parent_anchor`]: the group its parent turns
/// into, which wears the same leaf's colour.
pub(crate) const CLUSTER_ANCHOR_BIT: u32 = 0x8000_0000;

/// The same bit in [`CrownLeaf::meta`], and where its parent begins.
const LEAF_ANCHOR_BIT: u32 = 1 << 9;
/// `CLUSTER_CHIRALITY_BIT` there.
const LEAF_CHIRALITY_BIT: u32 = 1 << 10;
const LEAF_PARENT_SHIFT: u32 = 11;
/// Groups a leaf's parent can be told apart in; a larger crown starts at
/// wider groups.
pub(crate) const MOST_PARENTS: usize = (1 << (32 - LEAF_PARENT_SHIFT)) - 1;

/// Bit 16 of [`ClusterNodeGpu::sky_vis`]: which way the spray is turned, that
/// of its anchor all the way down, so none is mirrored as it splits.
pub(crate) const CLUSTER_CHIRALITY_BIT: u32 = 1 << 16;

/// The width of a group on screen, in pixels, at which it begins to split
/// into those in it, and at which it has.
pub(crate) const CLUSTER_SPLIT_LO_PX: f32 = 4.0;
pub(crate) const CLUSTER_SPLIT_HI_PX: f32 = 5.5;

pub(crate) const CLUSTER_NODE_BYTES: u64 = size_of::<ClusterNodeGpu>() as u64;
pub(crate) const CROWN_LEAF_BYTES: u64 = size_of::<CrownLeaf>() as u64;

/// One leaf of a crown, or one group in the place of its leaves.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct CrownLeaf {
    /// The `Leaf` it is drawn as; its scale is that along the leaf's y.
    pub words: Leaf,
    /// Low 16 bits: the limb it moves with. High 16: `stretch`.
    pub shape: u32,
    /// Bits 0..9 its `light`, bit 9 whether it is its parent's anchor, bit 10
    /// which way it is turned, the rest its parent's place among the tree's
    /// first level of groups.
    pub meta: u32,
}

impl CrownLeaf {
    /// Its parent's place among the tree's first level of groups.
    pub(crate) fn parent(&self) -> u32 {
        self.meta >> LEAF_PARENT_SHIFT
    }

    #[cfg(test)]
    pub(crate) fn anchor(&self) -> bool {
        self.meta & LEAF_ANCHOR_BIT != 0
    }
}

/// One group above the leaves.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub(crate) struct ClusterNodeGpu {
    pub words: Leaf,
    /// As a `CrownLeaf`'s.
    pub shape: u32,
    /// Low 31 bits: its parent, counted from the tree's first group, or
    /// `NO_PARENT_CLUSTER`; bit 31
    /// `CLUSTER_ANCHOR_BIT`.
    pub parent_anchor: u32,
    /// Bits 0..9 its `light`, bits 9..11 its level, for the diagnostic draw,
    /// and bit 16 `CLUSTER_CHIRALITY_BIT`.
    pub sky_vis: u32,
}

/// Where one tree's groups lie in a page: level after level from `base`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct ClusterSpan {
    pub base: u32,
    pub counts: [u32; CLUSTER_LEVELS],
    /// How wide the first level's groups are in metres; each next is twice
    /// as wide.
    pub size: f32,
    /// The largest any leaf or group is drawn along any of its axes, as a
    /// multiple of the element.
    pub reach: f32,
    /// How many times as large the finest groups stand for the twigs too that
    /// a near tree draws, at `TWIGS[1]` pixels a metre.
    pub twigs: f32,
}

/// The scales of view, in pixels a metre, between which a tree's twigs come
/// to be drawn no thinner than a stroke (`ribbon_weight` in ribbon.wgsl).
const TWIGS: [f64; 2] = [25.0, STROKE[2]];
/// The radius of a stroke at the second, in metres.
pub(super) const TWIG: f64 = STROKE[0] / TWIGS[1];

impl ClusterSpan {
    /// How many times as large its groups are drawn at `scale` pixels a metre
    /// where the tree's twigs are not drawn. A near tree's are `STROKE[0]`
    /// pixels wide at least, so they take less of the view the closer it is.
    pub(crate) fn for_twigs(&self, scale: f32) -> f32 {
        let [from, at] = TWIGS.map(|v| v as f32);
        let t = ((scale - from) / (at - from)).clamp(0.0, 1.0);
        let wider = t * t * (3.0 - 2.0 * t) * at / scale.max(at * 0.25);
        1.0 + (self.twigs - 1.0) * wider
    }

    pub(crate) fn node_count(&self) -> u32 {
        self.counts.iter().sum()
    }

    /// Where `level`, the first being 1, begins and how many it has.
    pub(crate) fn level(&self, level: usize) -> (u32, u32) {
        let before: u32 = self.counts[..level - 1].iter().sum();
        (self.base + before, self.counts[level - 1])
    }
}

/// How a leaf is stretched beside its scale along y, in 16 bits: its x and
/// its z over its y in eighths of a power of two, six bits each, and that y
/// over the size of the leaves it stands for in quarters, four bits. A leaf
/// that is itself has none.
fn stretch(by: [f64; 3], leaf: f64) -> u32 {
    let code = |ratio: f64, steps: f64, low: f64, high: f64| {
        let code = (ratio.max(1e-6).log2() * steps).round();
        code.clamp(low, high) as i32 as u32
    };
    let y = by[1].max(1e-9);
    code(by[0] / y, 8.0, -32.0, 31.0) & 63
        | (code(by[2] / y, 8.0, -32.0, 31.0) & 63) << 6
        | code(y / leaf.max(1e-9), 4.0, 0.0, 15.0) << 12
}

/// The sky a leaf or a group sees in bits 0..6 and, of what is seen of it, the
/// share the sun behind it reaches in bits 6..9.
fn light(sky: u8, lit: f64) -> u32 {
    (u32::from(sky) * 63 + 127) / 255 | ((lit * 7.0).round() as u32) << 6
}

/// The leaves and the groups of a crown, and the box they are stored against.
#[derive(Debug, Default)]
pub(super) struct Packed {
    pub(super) leaves: Vec<CrownLeaf>,
    pub(super) nodes: Vec<ClusterNodeGpu>,
    pub(super) span: ClusterSpan,
    pub(super) reference: Reference,
}

/// Packs `crown`'s levels, below them every leaf if `whole`. `owners` holds
/// the limb of each leaf.
pub(super) fn pack(
    instances: &Instances,
    crown: &CrownLevels,
    owners: &[u32],
    whole: bool,
) -> Packed {
    let reference = around(instances.reference, crown);
    let (own, groups) = match whole {
        true => (None, &crown.levels[..]),
        false => (crown.levels.first(), crown.levels.get(1..).unwrap_or(&[])),
    };
    let groups = &groups[..groups.len().min(CLUSTER_LEVELS)];
    let limb = |leaf: u32| owners.get(leaf as usize).copied().unwrap_or(0) & 0xFFFF;
    let words = |p: &CrownPiece| {
        let withered = instances.leaves[p.largest as usize][2] & WITHERED;
        let [x, y, z] = p.turn.map(|v| v * p.by[1]);
        let m = [
            [x.x, x.y, x.z, 0.0],
            [y.x, y.y, y.z, 0.0],
            [z.x, z.y, z.z, 0.0],
            [p.at.x, p.at.y, p.at.z, 1.0],
        ];
        let m = std::array::from_fn(|i| m[i / 4][i % 4] as f32);
        withering(reference.pack(&m), withered)
    };
    let shape = |p: &CrownPiece| limb(p.largest) | stretch(p.by, p.leaf) << 16;

    // Its parent and whether it is its anchor, for each of a level's groups.
    let parents =
        |level: usize, fine: &mut dyn Iterator<Item = (usize, u32)>| -> Vec<(u32, bool)> {
            let Some(above) = groups.get(level) else {
                return Vec::new();
            };
            let mut at = 0;
            fine.map(|(start, largest)| {
                while above.pieces[at].leaves.end <= start {
                    at += 1;
                }
                (at as u32, above.pieces[at].largest == largest)
            })
            .collect()
        };

    let grown = enlarged(instances.source_prefix, instances.overlap).into();
    let alone = |i: u32| {
        let own = instances.leaves[i as usize];
        instances.reference.moved(own, &reference, grown)
    };
    let turned = |i: u32| u32::from(mirrored(alone(i))) * LEAF_CHIRALITY_BIT;
    let mut leaves: Vec<CrownLeaf> = match own {
        Some(level) => {
            let leaf = |p: &CrownPiece| CrownLeaf {
                words: words(p),
                shape: shape(p),
                meta: light(p.sky, p.lit) | turned(p.largest),
            };
            level.pieces.iter().map(leaf).collect()
        }
        None => {
            let leaf = |&i: &u32| {
                let sky = instances.sky_visibility.get(i as usize);
                CrownLeaf {
                    words: alone(i),
                    shape: limb(i),
                    meta: light(sky.copied().unwrap_or(255), 1.0) | turned(i),
                }
            };
            crown.order.iter().map(leaf).collect()
        }
    };
    let above = match own {
        Some(level) => parents(
            0,
            &mut level.pieces.iter().map(|p| (p.leaves.start, p.largest)),
        ),
        None => parents(0, &mut crown.order.iter().copied().enumerate()),
    };
    let mut turned: Vec<bool> = leaves
        .iter()
        .map(|l| l.meta & LEAF_CHIRALITY_BIT != 0)
        .collect();
    for (leaf, (parent, anchor)) in leaves.iter_mut().zip(&above) {
        leaf.meta |= parent << LEAF_PARENT_SHIFT | u32::from(*anchor) * LEAF_ANCHOR_BIT;
    }

    let mut nodes = Vec::with_capacity(groups.iter().map(|g| g.pieces.len()).sum());
    let mut counts = [0; CLUSTER_LEVELS];
    let mut below = above;
    for (k, level) in groups.iter().enumerate() {
        let mut turns = vec![false; level.pieces.len()];
        for (&(parent, _), &turn) in below.iter().zip(&turned).filter(|((_, anchor), _)| *anchor) {
            turns[parent as usize] = turn;
        }
        let next = (nodes.len() + level.pieces.len()) as u32;
        below = parents(
            k + 1,
            &mut level.pieces.iter().map(|p| (p.leaves.start, p.largest)),
        );
        nodes.extend(level.pieces.iter().enumerate().map(|(i, p)| {
            let parent = below.get(i).map_or(NO_PARENT_CLUSTER, |&(parent, anchor)| {
                (next + parent) | u32::from(anchor) * CLUSTER_ANCHOR_BIT
            });
            ClusterNodeGpu {
                words: words(p),
                shape: shape(p),
                parent_anchor: parent,
                sky_vis: light(p.sky, p.lit)
                    | (k as u32 + 1) << 9
                    | u32::from(turns[i]) * CLUSTER_CHIRALITY_BIT,
            }
        }));
        turned = turns;
        counts[k] = level.pieces.len() as u32;
    }
    let widest = |p: &CrownPiece| p.by.into_iter().fold(0.0, f64::max) as f32;
    let pieces = crown.levels.iter().flat_map(|l| &l.pieces).map(widest);
    let singles = leaves.iter().map(|l| f16_abs((l.words[2] >> 16) as u16));
    Packed {
        span: ClusterSpan {
            base: 0,
            counts,
            size: groups.first().map_or(0.0, |g| g.size as f32),
            reach: pieces
                .chain(singles)
                .filter(|r| r.is_finite())
                .fold(0.0, f32::max),
            twigs: crown.near as f32,
        },
        leaves,
        nodes,
        reference,
    }
}

fn withering(words: Leaf, withered: u32) -> Leaf {
    [words[0], words[1], words[2] | withered]
}

/// Whether a leaf with these words is drawn mirrored (`leaf_chirality`).
fn mirrored(words: Leaf) -> bool {
    telperion_materials::inputs::leaf_chirality_flip(words[0] ^ words[1] ^ words[2])
}

/// The box round the leaves and every group's own origin, the leaves' own
/// where it holds them all: a leaf's colour hangs on its words in it.
fn around(leaves: Reference, crown: &CrownLevels) -> Reference {
    let (low, high) = (leaves.min, leaves.max());
    let (mut min, mut max) = (low, high);
    for p in crown.levels.iter().flat_map(|l| &l.pieces) {
        min = Vec3::new(min.x.min(p.at.x), min.y.min(p.at.y), min.z.min(p.at.z));
        max = Vec3::new(max.x.max(p.at.x), max.y.max(p.at.y), max.z.max(p.at.z));
    }
    // What f32 may be off by.
    let far = min.length().max(max.length()) * f64::from(f32::EPSILON);
    let past = (low - min) + (max - high);
    if past.x.max(past.y).max(past.z) <= far {
        return leaves;
    }
    let round = Vec3::new(far, far, far);
    Reference::spanning(min - round, max + round)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forest::arena::{Groups, PackedFoliage};
    use telperion_core::{mesh, presets::Preset};

    fn spruce(whole: bool) -> (mesh::Foliage, PackedFoliage) {
        let mut family = Preset::NorwaySpruce.parameters();
        family.age = 18.0;
        let mesh::TreeMesh { foliage, curve, .. } = mesh::drawn(&family).unwrap();
        let packed = PackedFoliage::of(
            &foliage,
            &Groups::of(&foliage, (&curve, 0.014), false).unwrap(),
            whole,
            &[],
        );
        (foliage, packed)
    }

    #[test]
    fn every_group_has_one_anchor_and_lies_in_one_of_the_next_level() {
        for whole in [true, false] {
            let (foliage, crown) = spruce(whole);
            assert_eq!(crown.leaves.len() == foliage.instances.len(), whole);
            let of = |level: usize| {
                let (first, count) = crown.clusters.level(level);
                first as usize..(first + count) as usize
            };
            let mut below: Vec<(u32, bool)> = crown
                .leaves
                .iter()
                .map(|l| (l.parent(), l.anchor()))
                .collect();
            for level in 1..=CLUSTER_LEVELS {
                let mut anchors = vec![0; crown.nodes.len()];
                for &(parent, anchor) in &below {
                    assert!(of(level).contains(&(parent as usize)));
                    anchors[parent as usize] += u32::from(anchor);
                }
                assert!(anchors[of(level)].iter().all(|&n| n == 1));
                let up = |n: &ClusterNodeGpu| {
                    let parent = n.parent_anchor & NO_PARENT_CLUSTER;
                    (parent, n.parent_anchor & CLUSTER_ANCHOR_BIT != 0)
                };
                below = crown.nodes[of(level)].iter().map(up).collect();
            }
            assert!(below.iter().all(|b| b.0 == NO_PARENT_CLUSTER));
        }
    }

    #[test]
    fn both_pages_of_a_tree_hold_the_same_groups_in_the_same_box() {
        let ((_, near), (_, far)) = (spruce(true), spruce(false));
        assert_eq!(near.reference, far.reference);
        let (first, count) = near.clusters.level(1);
        let groups = &near.nodes[first as usize..(first + count) as usize];
        assert_eq!(groups.len(), far.leaves.len());
        for (group, leaf) in groups.iter().zip(&far.leaves) {
            assert_eq!((group.words, group.shape), (leaf.words, leaf.shape));
            assert_eq!(group.sky_vis & 0x1FF, leaf.meta & 0x1FF);
            let turned = leaf.meta & LEAF_CHIRALITY_BIT != 0;
            assert_eq!(group.sky_vis & CLUSTER_CHIRALITY_BIT != 0, turned);
        }
    }

    #[test]
    fn a_stretch_is_stored_to_a_sixteenth_of_a_power_of_two() {
        // As `crown_stretch` and `crown_leaf_share` read it.
        let read = |s: u32| {
            let six = |s: u32| f64::from((s << 26) as i32 >> 26) / 8.0;
            (
                six(s).exp2(),
                six(s >> 6).exp2(),
                (-0.25 * f64::from(s >> 12)).exp2(),
            )
        };
        for (by, leaf) in [
            ([0.4, 2.0, 0.2], 0.5),
            ([1.0; 3], 1.0),
            ([3.0, 1.5, 9.0], 1.2),
        ] {
            let (x, z, share) = read(stretch(by, leaf));
            assert!((x * by[1] / by[0]).log2().abs() <= 1.0 / 16.0 + 1e-9);
            assert!((z * by[1] / by[2]).log2().abs() <= 1.0 / 16.0 + 1e-9);
            assert!((share * by[1] / leaf).log2().abs() <= 1.0 / 8.0 + 1e-9);
        }
        assert_eq!(stretch([0.7; 3], 0.7), 0);
    }
}
