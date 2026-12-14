//! The wire form of a packed tree (fast-live-forest-growth): what a worker
//! sends in place of a `TreeMesh` once it has packed the tree itself.
//!
//! A short little-endian header carries the tree's measures and its leaf
//! element; the arrays the arenas store follow as the bytes the GPU reads,
//! so placing the tree is a copy. The element travels with every tree and
//! is decoded only by a forest that has not met it (`PackedWire::element`).
use bytemuck::Pod;
use telperion_core::{
    foliage::{Element, Reference},
    motion::MotionRig,
    surface::Bounds,
};

use super::{read_element, write_element, Reader, Writer};
use crate::{
    device::{RenderError, Result},
    forest::{
        arena::{element_hash, ClusterSpan, PackedFoliage},
        tree::PackedTree,
    },
    material_atlas::Anatomy,
};

const MAGIC: &[u8; 4] = b"TPK1";
const VERSION: u32 = 1;
const FULL_WOOD: u8 = 1;
const HAS_CROWN: u8 = 2;

/// A decoded packed tree, its element still in wire form.
pub(crate) struct PackedWire<'a> {
    pub(crate) tree: PackedTree,
    /// `element_hash` of the element as `element` decodes it.
    pub(crate) element_key: (u64, u64),
    element: &'a [u8],
}

impl PackedWire<'_> {
    /// The tree's leaf element, without the section metadata a worker's
    /// mesh never carried.
    pub(crate) fn element(&self) -> Result<Element> {
        let mut r = Reader::new(self.element);
        let element = read_element(&mut r)?;
        if r.remaining() != 0 {
            return Err(invalid("trailing bytes in packed tree element"));
        }
        Ok(element)
    }
}

fn invalid(what: &str) -> RenderError {
    RenderError::InvalidInput(what.into())
}

fn write_array<T: Pod>(w: &mut Writer, items: &[T]) -> Result<()> {
    w.len(items.len())?;
    w.out.extend_from_slice(bytemuck::cast_slice(items));
    Ok(())
}

fn read_array<T: Pod>(r: &mut Reader<'_>) -> Result<Vec<T>> {
    let count = r.count(size_of::<T>())?;
    let mut items = vec![T::zeroed(); count];
    bytemuck::cast_slice_mut::<T, u8>(&mut items).copy_from_slice(r.take(count * size_of::<T>())?);
    Ok(items)
}

/// Encodes `tree` and the `element` its foliage instances draw.
pub(crate) fn encode_packed_tree(tree: &PackedTree, element: &Element) -> Result<Vec<u8>> {
    let foliage = &tree.foliage;
    let mut w = Writer::new(
        1024 + 32 * tree.points.len()
            + 8 * tree.segments.len()
            + 44 * tree.wood_vertices.len()
            + 4 * tree.wood_indices.len()
            + 12 * foliage.leaves.len()
            + 24 * foliage.nodes.len(),
    );
    w.out.extend_from_slice(MAGIC);
    w.u32(VERSION);
    w.u8(u8::from(tree.full_wood) * FULL_WOOD | u8::from(tree.crown.is_some()) * HAS_CROWN);
    for value in tree.blade.span {
        w.f32(value);
    }
    w.out.extend_from_slice(&tree.blade.geometry.to_le_bytes());
    w.bounds(tree.bounds);
    let m = tree.motion;
    for value in [
        m.height,
        m.trunk_compliance,
        m.trunk_freq,
        m.branch_compliance,
        m.branch_freq,
        m.flutter_amp,
        m.flex_radius,
        m.gust_wavelength,
    ] {
        w.f32(value);
    }
    for value in tree.curve_shape {
        w.f32(value);
    }
    w.f64(tree.section_roundness);
    w.f32(tree.deciduous);
    w.vec3(tree.leaf_reference.min);
    w.vec3(tree.leaf_reference.extent);
    if let Some(crown) = tree.crown {
        w.bounds(crown);
    }
    w.u32(foliage.total_count);
    w.f32(foliage.resident_share);
    w.f32(foliage.max_leaf_scale);
    let c = &foliage.clusters;
    for value in [
        c.l1_base, c.l1_count, c.l2_base, c.l2_count, c.l3_base, c.l3_count,
    ] {
        w.u32(value);
    }
    for value in [c.max_l1_radius, c.max_l2_radius, c.max_l3_radius] {
        w.f32(value);
    }
    for value in c.l1_bins.iter().chain(&c.l2_bins).chain(&c.l3_bins) {
        w.u32(*value);
    }

    // The receiving forest interns the element as it decodes it, so the
    // key is that of the element without its section metadata.
    let bare = Element {
        anatomy: None,
        ..element.clone()
    };
    let (h1, h2) = element_hash(&bare);
    w.out.extend_from_slice(&h1.to_le_bytes());
    w.out.extend_from_slice(&h2.to_le_bytes());
    let mut e = Writer::new(256 + 24 * bare.positions.len() + 8 * bare.indices.len());
    write_element(&mut e, &bare)?;
    w.len(e.out.len())?;
    w.out.extend_from_slice(&e.out);

    write_array(&mut w, &tree.points)?;
    write_array(&mut w, &tree.segments)?;
    write_array(&mut w, &tree.wood_vertices)?;
    write_array(&mut w, &tree.wood_indices)?;
    write_array(&mut w, &foliage.leaves)?;
    write_array(&mut w, &foliage.nodes)?;
    Ok(w.out)
}

/// Decodes a tree encoded by `encode_packed_tree`. Every length is checked
/// against the bytes left, so a malformed payload is refused by name.
pub(crate) fn decode_packed_tree(bytes: &[u8]) -> Result<PackedWire<'_>> {
    let mut r = Reader::new(bytes);
    if r.take(4)? != MAGIC {
        return Err(invalid("packed tree wire header mismatch"));
    }
    let version = r.u32()?;
    if version != VERSION {
        return Err(RenderError::InvalidInput(format!(
            "unsupported packed tree wire version {version}"
        )));
    }
    let flags = r.u8()?;
    if flags & !(FULL_WOOD | HAS_CROWN) != 0 {
        return Err(invalid("invalid packed tree flags"));
    }
    let blade = Anatomy {
        span: [r.f32()?, r.f32()?, r.f32()?, r.f32()?],
        geometry: r.u64()?,
    };
    let bounds = r.bounds()?;
    let motion = MotionRig {
        height: r.f32()?,
        trunk_compliance: r.f32()?,
        trunk_freq: r.f32()?,
        branch_compliance: r.f32()?,
        branch_freq: r.f32()?,
        flutter_amp: r.f32()?,
        flex_radius: r.f32()?,
        gust_wavelength: r.f32()?,
    };
    let curve_shape = [r.f32()?, r.f32()?, r.f32()?, r.f32()?];
    let section_roundness = r.f64()?;
    let deciduous = r.f32()?;
    if !(0.0..=1.0).contains(&deciduous) {
        return Err(invalid("packed tree sheds a share outside 0 to 1"));
    }
    let leaf_reference = Reference {
        min: r.vec3()?,
        extent: r.vec3()?,
    };
    let crown: Option<Bounds> = (flags & HAS_CROWN != 0).then(|| r.bounds()).transpose()?;
    let total_count = r.u32()?;
    let resident_share = r.f32()?;
    let max_leaf_scale = r.f32()?;
    let mut clusters = ClusterSpan {
        l1_base: r.u32()?,
        l1_count: r.u32()?,
        l2_base: r.u32()?,
        l2_count: r.u32()?,
        l3_base: r.u32()?,
        l3_count: r.u32()?,
        max_l1_radius: r.f32()?,
        max_l2_radius: r.f32()?,
        max_l3_radius: r.f32()?,
        ..ClusterSpan::default()
    };
    for bins in [
        &mut clusters.l1_bins,
        &mut clusters.l2_bins,
        &mut clusters.l3_bins,
    ] {
        for bin in bins {
            *bin = r.u32()?;
        }
    }
    let element_key = (r.u64()?, r.u64()?);
    let element_bytes = r.count(1)?;
    let element = r.take(element_bytes)?;

    let points = read_array(&mut r)?;
    let segments = read_array(&mut r)?;
    let wood_vertices = read_array(&mut r)?;
    let wood_indices = read_array(&mut r)?;
    let leaves = read_array(&mut r)?;
    let nodes = read_array(&mut r)?;
    if r.remaining() != 0 {
        return Err(invalid("trailing bytes in packed tree wire payload"));
    }
    let span_nodes =
        u64::from(clusters.l1_count) + u64::from(clusters.l2_count) + u64::from(clusters.l3_count);
    if clusters.l1_base != 0 || span_nodes != nodes.len() as u64 {
        return Err(invalid("packed tree clusters do not span their nodes"));
    }
    Ok(PackedWire {
        tree: PackedTree {
            bounds,
            motion,
            curve_shape,
            section_roundness,
            deciduous,
            leaf_reference,
            crown,
            blade,
            full_wood: flags & FULL_WOOD != 0,
            points,
            segments,
            wood_vertices,
            wood_indices,
            foliage: PackedFoliage {
                leaves,
                nodes,
                clusters,
                total_count,
                resident_share,
                max_leaf_scale,
            },
        },
        element_key,
        element,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{forest::arena::DEFAULT_RESIDENT_PREFIX, material_atlas::anatomy};
    use telperion_core::{mesh, Detail, Family};

    fn packed(age: f64, leaf_years: f64, detail: Detail, full_wood: bool) -> (PackedTree, Element) {
        let mut family = Family::default();
        family.age = age;
        family.traits.wood.leaf_years = leaf_years;
        let built = mesh::drawn_with_detail(&family, detail).expect("drawn");
        let blade = anatomy(&built.foliage.element).unwrap();
        let tree =
            PackedTree::of(&built, &family, blade, full_wood, DEFAULT_RESIDENT_PREFIX).unwrap();
        (tree, built.foliage.element)
    }

    #[test]
    fn packed_tree_wire_round_trips_every_field_exactly() {
        let coarse = Detail {
            min_wood_radius: 0.014,
            foliage_prefix: 0.30,
        };
        // A deciduous sapling, a semi-evergreen tree and an evergreen conifer.
        let cases = [
            (3., 1., 1., Detail::default(), true),
            (14., 2.5, 0.5, coarse, false),
            (14., 4., 0., coarse, false),
        ];
        for (age, leaf_years, sheds, detail, full_wood) in cases {
            let (tree, element) = packed(age, leaf_years, detail, full_wood);
            assert!(!tree.points.is_empty() && !tree.foliage.leaves.is_empty());
            assert_eq!(tree.deciduous, sheds);
            let bytes = encode_packed_tree(&tree, &element).expect("encode");
            let wire = decode_packed_tree(&bytes).expect("decode");
            assert_eq!(wire.tree, tree);
            let bare = Element {
                anatomy: None,
                ..element
            };
            assert_eq!(wire.element().unwrap(), bare);
            assert_eq!(wire.element_key, element_hash(&bare));
            // The same tree encodes to the same bytes, whoever packs it.
            let again = encode_packed_tree(&wire.tree, &bare).expect("encode");
            assert_eq!(again, bytes);
        }
    }

    #[test]
    fn packed_tree_wire_refuses_what_it_did_not_write() {
        let (tree, element) = packed(5., 1., Detail::default(), true);
        let bytes = encode_packed_tree(&tree, &element).expect("encode");
        for sheds in [1.5, -0.1, f32::NAN] {
            let odd = PackedTree {
                deciduous: sheds,
                ..tree.clone()
            };
            let bytes = encode_packed_tree(&odd, &element).expect("encode");
            assert!(decode_packed_tree(&bytes).is_err());
        }
        assert!(decode_packed_tree(b"NOPE").is_err());
        assert!(decode_packed_tree(&bytes[..bytes.len() - 1]).is_err());
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(decode_packed_tree(&longer).is_err());
        let mut version = bytes.clone();
        version[4] = 9;
        assert!(decode_packed_tree(&version).is_err());
        // A mesh on the mesh wire is not a packed tree, nor the reverse.
        assert!(crate::forest::wire::decode_tree_mesh(&bytes).is_err());
        // A count past the payload is refused before anything is allocated.
        let mut count = bytes;
        let at = count.len() - 4 - 24 * tree.foliage.nodes.len();
        count[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(decode_packed_tree(&count).is_err());
    }
}
