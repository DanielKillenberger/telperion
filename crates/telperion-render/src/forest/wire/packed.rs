//! The wire form of a packed tree (fast-live-forest-growth): what a worker
//! sends in place of a `TreeMesh` once it has packed the tree itself.
//!
//! A short little-endian header carries the tree's measures and its leaf
//! element; the arrays the arenas store follow as the bytes the GPU reads,
//! so placing the tree is a copy. The element travels with every tree and
//! is decoded only by a forest that has not met it (`WireElement`).
use bytemuck::Pod;
use telperion_core::{
    foliage::{Element, Reference},
    motion::{MotionLimb, MotionRig},
    surface::{Bounds, MAX_TRUNK_COLLARS},
};

use super::{read_element, write_element, Reader, Writer};
use crate::{
    device::{RenderError, Result},
    forest::{
        arena::{
            element_hash, ClusterNodeGpu, ClusterSpan, FoliageArena, PackedFoliage, CLUSTER_FANOUT,
            NO_PARENT_CLUSTER,
        },
        curve_arena::{CurvePointGpu, CurveSegmentGpu, FLAG_TRUNK_COLLARS},
        tree::PackedTree,
    },
    material_atlas::Anatomy,
};

const MAGIC: &[u8; 4] = b"TPK1";
const VERSION: u32 = 10;
const LIMB_BYTES: usize = 48;
const FULL_WOOD: u8 = 1;
const HAS_CROWN: u8 = 2;
const HAS_VOLUMETRIC_SKY: u8 = 4;

/// A decoded packed tree, its element still in wire form.
pub(crate) struct PackedWire<'a> {
    pub(crate) tree: PackedTree,
    pub(crate) element: WireElement<&'a [u8]>,
}

/// A leaf element still in wire form, decoded only by a forest that has not
/// met it.
pub(crate) struct WireElement<B> {
    /// `element_hash` of the element as `decode` reads it.
    pub(crate) key: (u64, u64),
    bytes: B,
}

impl<'a> WireElement<&'a [u8]> {
    pub(super) fn read(r: &mut Reader<'a>) -> Result<Self> {
        let key = (r.u64()?, r.u64()?);
        let count = r.count(1)?;
        Ok(Self {
            key,
            bytes: r.take(count)?,
        })
    }

    pub(super) fn owned(self) -> WireElement<Vec<u8>> {
        WireElement {
            key: self.key,
            bytes: self.bytes.to_vec(),
        }
    }
}

impl WireElement<()> {
    /// The receiving forest interns the element as it decodes it, so the
    /// key is that of the element without its section metadata.
    pub(super) fn write(w: &mut Writer, element: &Element) -> Result<()> {
        let bare = Element {
            anatomy: None,
            ..element.clone()
        };
        let (h1, h2) = element_hash(&bare);
        w.out.extend_from_slice(&h1.to_le_bytes());
        w.out.extend_from_slice(&h2.to_le_bytes());
        let mut e = Writer::new(256 + 24 * bare.positions.len() + 8 * bare.indices.len());
        write_element(&mut e, &bare)?;
        write_array(w, &e.out)
    }
}

impl<B: AsRef<[u8]>> WireElement<B> {
    /// Deterministic 128-bit hash of the raw wire element slice, computed on
    /// the receiver so cached lookups never trust an unverified header hash.
    fn wire_hash(&self) -> (u64, u64) {
        let bytes = self.bytes.as_ref();
        let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
        let mut h2: u64 = 0x8422_2325_cbf2_9ce4;
        for chunk in bytes.chunks(8) {
            let mut buf = [0u8; 8];
            buf[..chunk.len()].copy_from_slice(chunk);
            let word = u64::from_le_bytes(buf);
            h1 = (h1 ^ word).wrapping_mul(0x0100_0000_01b3);
            h2 = (h2 ^ word.rotate_left(23)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
        (h1 ^ (bytes.len() as u64), h2)
    }

    /// The element, without the section metadata a worker's mesh never
    /// carried. Verifies that it is the one its key names.
    pub(crate) fn decode(&self) -> Result<Element> {
        let mut r = Reader::new(self.bytes.as_ref());
        let element = read_element(&mut r)?;
        if r.remaining() != 0 {
            return Err(invalid("trailing bytes in packed tree element"));
        }
        if element_hash(&element) != self.key {
            return Err(invalid("packed tree element hash mismatch"));
        }
        Ok(element)
    }

    /// The element's bucket in `arena`, verified and interned on first sight.
    pub(crate) fn bucket(&self, arena: &mut FoliageArena) -> Result<u32> {
        let hash = self.wire_hash();
        if let Some(bucket) = arena.bucket_of_wire(hash, self.key) {
            return Ok(bucket);
        }
        let bucket = arena.intern_element(&self.decode()?)?;
        arena.cache_wire_bucket(hash, self.key, bucket);
        Ok(bucket)
    }
}

pub(super) fn invalid(what: &str) -> RenderError {
    RenderError::InvalidInput(what.into())
}

/// A box a tree can stand in: finite, and no corner past its opposite.
fn spanned(b: Bounds) -> Result<Bounds> {
    let ordered = |min: f64, max: f64| min.is_finite() && max.is_finite() && min <= max;
    let whole = ordered(b.min.x, b.max.x) && ordered(b.min.y, b.max.y) && ordered(b.min.z, b.max.z);
    whole
        .then_some(b)
        .ok_or_else(|| invalid("packed tree bounds are not a finite box"))
}

pub(in crate::forest) fn write_array<T: Pod>(w: &mut Writer, items: &[T]) -> Result<()> {
    w.len(items.len())?;
    w.out.extend_from_slice(bytemuck::cast_slice(items));
    Ok(())
}

pub(in crate::forest) fn read_array<T: Pod>(r: &mut Reader<'_>) -> Result<Vec<T>> {
    let count = r.count(size_of::<T>())?;
    let mut items = vec![T::zeroed(); count];
    bytemuck::cast_slice_mut::<T, u8>(&mut items).copy_from_slice(r.take(count * size_of::<T>())?);
    Ok(items)
}

pub(super) fn write_clusters(w: &mut Writer, c: &ClusterSpan) {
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
}

pub(super) fn read_clusters(r: &mut Reader<'_>) -> Result<ClusterSpan> {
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
    Ok(clusters)
}

/// Encodes `tree` and the `element` its foliage instances draw.
pub(crate) fn encode_packed_tree(tree: &PackedTree, element: &Element) -> Result<Vec<u8>> {
    let foliage = &tree.foliage;
    let mut w = Writer::new(
        1024 + 32 * tree.points.len()
            + 8 * tree.segments.len()
            + 44 * tree.wood_vertices.len()
            + 4 * tree.wood_indices.len()
            + LIMB_BYTES * tree.mid_limbs.len()
            + 16 * foliage.leaves.len()
            + foliage.sky_vis.len()
            + 28 * foliage.nodes.len(),
    );
    w.out.extend_from_slice(MAGIC);
    w.u32(VERSION);
    w.u8(u8::from(tree.full_wood) * FULL_WOOD
        | u8::from(tree.crown.is_some()) * HAS_CROWN
        | u8::from(tree.volumetric_sky) * HAS_VOLUMETRIC_SKY);
    for value in tree.blade.span.into_iter().chain(tree.blade.outline) {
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
    w.vec3(tree.leaf_reference.min);
    w.vec3(tree.leaf_reference.extent);
    if let Some(crown) = tree.crown {
        w.bounds(crown);
    }
    w.u32(foliage.total_count);
    w.f32(foliage.resident_share);
    w.f32(foliage.max_leaf_scale);
    w.f32(foliage.overlap);
    write_clusters(&mut w, &foliage.clusters);
    WireElement::write(&mut w, element)?;

    w.len(tree.mid_limbs.len())?;
    for limb in &tree.mid_limbs {
        w.u32(limb.run);
        w.u32(limb.parent);
        for v in limb.pivot.into_iter().chain(limb.tip).chain([
            limb.radius,
            limb.compliance,
            limb.frequency,
            limb.phase,
        ]) {
            w.f32(v);
        }
    }
    write_array(&mut w, &tree.points)?;
    write_array(&mut w, &tree.segments)?;
    write_array(&mut w, &tree.wood_vertices)?;
    write_array(&mut w, &tree.wood_indices)?;
    write_array(&mut w, &foliage.leaves)?;
    write_array(&mut w, &foliage.limbs)?;
    write_array(&mut w, &foliage.sky_vis)?;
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
    if flags & !(FULL_WOOD | HAS_CROWN | HAS_VOLUMETRIC_SKY) != 0 {
        return Err(invalid("invalid packed tree flags"));
    }
    let blade = Anatomy {
        span: [r.f32()?, r.f32()?, r.f32()?, r.f32()?],
        outline: [
            r.f32()?,
            r.f32()?,
            r.f32()?,
            r.f32()?,
            r.f32()?,
            r.f32()?,
            r.f32()?,
            r.f32()?,
        ],
        geometry: r.u64()?,
    };
    let bounds = spanned(r.bounds()?)?;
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
    let leaf_reference = Reference {
        min: r.vec3()?,
        extent: r.vec3()?,
    };
    let crown: Option<Bounds> = (flags & HAS_CROWN != 0)
        .then(|| r.bounds().and_then(spanned))
        .transpose()?;
    let total_count = r.u32()?;
    let resident_share = r.f32()?;
    let max_leaf_scale = r.f32()?;
    let overlap = r.f32()?;
    if !(0.0..=1.0).contains(&overlap) {
        return Err(invalid("packed tree leaf overlap outside 0 to 1"));
    }
    let clusters = read_clusters(&mut r)?;
    let element = WireElement::read(&mut r)?;

    let count = r.count(LIMB_BYTES)?;
    if count > u16::MAX as usize + 1 {
        return Err(invalid("packed tree motion exceeds 16-bit local IDs"));
    }
    let mut mid_limbs = Vec::with_capacity(count);
    for i in 0..count {
        let limb = MotionLimb {
            run: r.u32()?,
            parent: r.u32()?,
            pivot: [r.f32()?, r.f32()?, r.f32()?],
            tip: [r.f32()?, r.f32()?, r.f32()?],
            radius: r.f32()?,
            compliance: r.f32()?,
            frequency: r.f32()?,
            phase: r.f32()?,
        };
        if (limb.parent != u32::MAX && limb.parent as usize >= i)
            || !limb
                .pivot
                .into_iter()
                .chain(limb.tip)
                .chain([limb.radius, limb.compliance, limb.frequency, limb.phase])
                .all(f32::is_finite)
        {
            return Err(invalid("invalid packed tree motion limb"));
        }
        mid_limbs.push(limb);
    }
    let points: Vec<CurvePointGpu> = read_array(&mut r)?;
    let segments: Vec<CurveSegmentGpu> = read_array(&mut r)?;
    let wood_vertices: Vec<crate::forest::arena::WoodVertex> = read_array(&mut r)?;
    let wood_indices: Vec<u32> = read_array(&mut r)?;
    let leaves = read_array(&mut r)?;
    let limbs: Vec<u32> = read_array(&mut r)?;
    let sky_vis: Vec<u8> = read_array(&mut r)?;
    let nodes: Vec<ClusterNodeGpu> = read_array(&mut r)?;
    if r.remaining() != 0 {
        return Err(invalid("trailing bytes in packed tree wire payload"));
    }
    if !sky_vis.is_empty() && sky_vis.len() != leaves.len() {
        return Err(invalid("packed tree sky_vis length mismatches leaves"));
    }
    // Trees without any runs use identity (ID 0) for leaf placements.
    if limbs.len() != leaves.len()
        || limbs.iter().any(|&id| id as usize >= count.max(1))
        || nodes
            .iter()
            .any(|n| (n.limb_geom & 0xffff) as usize >= count.max(1))
        || segments
            .iter()
            .any(|s| ((s.flags >> 8) & 0xffff) as usize >= count || (s.flags & 0x7f00_0000) != 0)
        || wood_vertices
            .iter()
            .any(|v| (v[10] & 0xffff) as usize >= count)
    {
        return Err(invalid("invalid packed tree limb ownership"));
    }
    validate_curve(&points, &segments)?;
    validate_wood(wood_vertices.len(), &wood_indices)?;
    validate_foliage(
        &clusters,
        leaves.len(),
        &nodes,
        total_count,
        resident_share,
        max_leaf_scale,
    )?;
    Ok(PackedWire {
        tree: PackedTree {
            bounds,
            motion,
            mid_limbs,
            curve_shape,
            section_roundness,
            leaf_reference,
            crown,
            blade,
            full_wood: flags & FULL_WOOD != 0,
            volumetric_sky: flags & HAS_VOLUMETRIC_SKY != 0,
            points,
            segments,
            wood_vertices,
            wood_indices,
            foliage: PackedFoliage {
                leaves,
                limbs,
                sky_vis,
                nodes,
                clusters,
                total_count,
                resident_share,
                max_leaf_scale,
                overlap,
            },
        },
        element,
    })
}

fn validate_curve(points: &[CurvePointGpu], segments: &[CurveSegmentGpu]) -> Result<()> {
    if segments.is_empty() {
        return if points.is_empty() {
            Ok(())
        } else {
            Err(invalid("packed tree curve has points without segments"))
        };
    }
    let n_pts = points.len();
    if n_pts < 2 {
        return Err(invalid("packed tree curve has fewer than two points"));
    }
    let first_p0 = segments[0].p0 as usize;
    let has_collars = (segments[0].flags & FLAG_TRUNK_COLLARS) != 0;
    if has_collars {
        if first_p0 == 0 || first_p0 >= n_pts {
            return Err(invalid("packed tree curve collar prefix out of bounds"));
        }
        let count = points[first_p0 - 1][0] as usize;
        if count > MAX_TRUNK_COLLARS || first_p0 != count + 1 {
            return Err(invalid("packed tree curve collar header mismatch"));
        }
    } else if first_p0 != 0 {
        return Err(invalid("packed tree curve does not start at point zero"));
    }
    let end = (segments.last().unwrap().p0 as usize).saturating_add(2);
    if end > n_pts || !crate::forest::curve_arena::sites::valid_tail(&points[end..], segments) {
        return Err(invalid("invalid packed curve site directory"));
    }
    for seg in segments {
        if !has_collars && (seg.flags & FLAG_TRUNK_COLLARS) != 0 {
            return Err(invalid(
                "packed tree curve segment sets collar flag without prefix",
            ));
        }
        let p0 = seg.p0 as usize;
        if p0 < first_p0 || p0.saturating_add(2) > end {
            return Err(invalid(
                "packed tree curve segment point index out of bounds",
            ));
        }
    }

    Ok(())
}

fn validate_wood(vertex_count: usize, indices: &[u32]) -> Result<()> {
    if !indices.len().is_multiple_of(3) {
        return Err(invalid("packed tree wood indices are not whole triangles"));
    }
    for &idx in indices {
        if (idx as usize) >= vertex_count {
            return Err(invalid("packed tree wood index out of vertex bounds"));
        }
    }
    Ok(())
}

fn validate_foliage(
    clusters: &ClusterSpan,
    leaves_len: usize,
    nodes: &[ClusterNodeGpu],
    total_count: u32,
    resident_share: f32,
    max_leaf_scale: f32,
) -> Result<()> {
    if !resident_share.is_finite() || !(0.0..=1.0).contains(&resident_share) {
        return Err(invalid("packed tree resident share outside 0 to 1"));
    }
    if !max_leaf_scale.is_finite() || max_leaf_scale < 0.0 {
        return Err(invalid(
            "packed tree max leaf scale must be finite and non-negative",
        ));
    }
    if leaves_len > total_count as usize {
        return Err(invalid("packed tree resident leaves exceed total count"));
    }
    let expected_l1 = if leaves_len <= 1 {
        0
    } else {
        leaves_len.div_ceil(CLUSTER_FANOUT)
    };
    let expected_l2 = if expected_l1 <= 1 {
        0
    } else {
        expected_l1.div_ceil(CLUSTER_FANOUT)
    };
    let expected_l3 = if expected_l2 <= 1 {
        0
    } else {
        expected_l2.div_ceil(CLUSTER_FANOUT)
    };
    if clusters.l1_count as usize != expected_l1
        || clusters.l2_count as usize != expected_l2
        || clusters.l3_count as usize != expected_l3
    {
        return Err(invalid("packed tree cluster level counts mismatch leaves"));
    }
    let l2_base = clusters.l1_count;
    let l3_base = l2_base
        .checked_add(clusters.l2_count)
        .ok_or_else(|| invalid("packed tree cluster base overflow"))?;
    let total_nodes = u64::from(l3_base) + u64::from(clusters.l3_count);
    let l2_ok = clusters.l2_count == 0 || clusters.l2_base == l2_base;
    let l3_ok = clusters.l3_count == 0 || clusters.l3_base == l3_base;
    if clusters.l1_base != 0 || !l2_ok || !l3_ok || total_nodes != nodes.len() as u64 {
        return Err(invalid("packed tree clusters do not span their nodes"));
    }
    for node in nodes {
        let parent = node.parent_anchor & NO_PARENT_CLUSTER;
        if parent != NO_PARENT_CLUSTER && (parent as usize) >= nodes.len() {
            return Err(invalid("packed tree cluster parent index out of bounds"));
        }
    }
    for (bins, count) in [
        (&clusters.l1_bins, clusters.l1_count),
        (&clusters.l2_bins, clusters.l2_count),
        (&clusters.l3_bins, clusters.l3_count),
    ] {
        let sum: u64 = bins.iter().map(|&b| u64::from(b)).sum();
        if sum != u64::from(count) {
            return Err(invalid("packed tree cluster bin counts do not match level"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{forest::arena::DEFAULT_RESIDENT_PREFIX, material_atlas::anatomy};
    use telperion_core::{mesh, Detail, Family};

    fn packed(age: f64, detail: Detail, full_wood: bool) -> (PackedTree, Element) {
        let mut family = Family::default();
        family.age = age;
        let built = mesh::drawn_with_detail(&family, detail).expect("drawn");
        let blade = anatomy(&built.foliage.element).unwrap();
        let tree = PackedTree::of(&built, blade, full_wood, DEFAULT_RESIDENT_PREFIX).unwrap();
        (tree, built.foliage.element)
    }

    #[test]
    fn packed_tree_wire_round_trips_site_directory() {
        let mut f = telperion_core::presets::Preset::OregonWhiteOak.parameters();
        f.age = 30.;
        f.traits.wood.storage_focus = 0.9;
        f.traits.wood.storage_parenchyma = 11.5;
        f.surface.cambial_fluting = 0.8;
        let built = mesh::drawn(&f).unwrap();
        for full in [false, true] {
            let blade = anatomy(&built.foliage.element).unwrap();
            let mut tree = PackedTree::of(&built, blade, full, DEFAULT_RESIDENT_PREFIX).unwrap();
            let bytes = encode_packed_tree(&tree, &built.foliage.element).unwrap();
            let decoded = decode_packed_tree(&bytes).unwrap().tree;
            assert_eq!(decoded, tree);
            assert!(decoded.mid_limbs.len() > 1);
            assert!(decoded.mid_limbs.len() < built.curve.runs.len());
            for (i, limb) in decoded.mid_limbs.iter().enumerate() {
                let parent = built.curve.runs[limb.run as usize].parent;
                if parent == u32::MAX {
                    assert_eq!(limb.parent, u32::MAX);
                } else {
                    assert!((limb.parent as usize) < i);
                    assert_eq!(decoded.mid_limbs[limb.parent as usize].run, parent);
                }
            }
            assert!(decoded
                .segments
                .iter()
                .any(|s| ((s.flags >> 8) & 0xffff) != 0));
            let f = &decoded.foliage;
            assert!(f.limbs.iter().any(|&id| id != 0));
            for (i, node) in f.nodes[..f.clusters.l1_count as usize].iter().enumerate() {
                assert_eq!(node.limb_geom & 0xffff, f.limbs[i * CLUSTER_FANOUT]);
            }

            let tail = tree.segments.last().unwrap().p0 as usize + 2;
            assert!(tail < tree.points.len());
            let h = (tail + 1..=tail + tree.points[tail][1] as usize)
                .find(|&i| tree.points[i][5] != 0)
                .unwrap();
            let offset = tree.points[h][4];
            tree.points[h][4] = u32::MAX;
            assert!(validate_curve(&tree.points, &tree.segments).is_err());
            tree.points[h][4] = offset;
            let k = tail + offset as usize;
            let radius = tree.points[k][1];
            tree.points[k][1] = f32::NAN.to_bits();
            assert!(validate_curve(&tree.points, &tree.segments).is_err());
            tree.points[k][1] = radius;
            let index = tree
                .points
                .iter()
                .enumerate()
                .skip(tail + 1 + tree.points[tail][1] as usize)
                .find(|(_, v)| f32::from_bits(v[6]) < 0.)
                .unwrap()
                .0;
            let row = tree.points[index];
            for (field, value) in [(6, 0.), (4, 0.), (7, 0.), (6, -99.), (1, f32::NAN)] {
                tree.points[index][field] = value.to_bits();
                assert!(validate_curve(&tree.points, &tree.segments).is_err());
                tree.points[index] = row;
            }
            tree.points[tail][1] = u32::MAX;
            assert!(validate_curve(&tree.points, &tree.segments).is_err());
        }
    }

    #[test]
    fn packed_tree_wire_round_trips_every_field_exactly() {
        let coarse = Detail {
            min_wood_radius: 0.014,
            foliage_prefix: 0.30,
        };
        // A sapling that keeps every twig and an older tree at coarse detail.
        let cases = [(3., Detail::default(), true), (14., coarse, false)];
        for (age, detail, full_wood) in cases {
            let (tree, element) = packed(age, detail, full_wood);
            assert!(!tree.points.is_empty() && !tree.foliage.leaves.is_empty());
            let bytes = encode_packed_tree(&tree, &element).expect("encode");
            let wire = decode_packed_tree(&bytes).expect("decode");
            assert_eq!(wire.tree, tree);
            let bare = Element {
                anatomy: None,
                ..element
            };
            assert_eq!(wire.element.decode().unwrap(), bare);
            assert_eq!(wire.element.key, element_hash(&bare));
            // The same tree encodes to the same bytes, whoever packs it.
            let again = encode_packed_tree(&wire.tree, &bare).expect("encode");
            assert_eq!(again, bytes);
        }
    }

    #[test]
    fn packed_tree_wire_refuses_what_it_did_not_write() {
        let (tree, element) = packed(5., Detail::default(), true);
        let bytes = encode_packed_tree(&tree, &element).expect("encode");
        assert!(decode_packed_tree(b"NOPE").is_err());
        assert!(decode_packed_tree(&bytes[..bytes.len() - 1]).is_err());
        let mut longer = bytes.clone();
        longer.push(0);
        assert!(decode_packed_tree(&longer).is_err());
        let mut version = bytes.clone();
        version[4] = VERSION as u8 + 1;
        assert!(decode_packed_tree(&version).is_err());

        let mut cyclic = tree.clone();
        cyclic.mid_limbs[0].parent = 0;
        let mut bad_leaf = tree.clone();
        bad_leaf.foliage.limbs[0] = bad_leaf.mid_limbs.len() as u32;
        let mut orphaned = tree.clone();
        orphaned.foliage.limbs.pop();
        for odd in [cyclic, bad_leaf, orphaned] {
            let bytes = encode_packed_tree(&odd, &element).unwrap();
            assert!(decode_packed_tree(&bytes).is_err());
        }

        // Bounds no forest can stand a tree in: not finite, or inside out.
        let mut endless = tree.clone();
        endless.bounds.max.y = f64::INFINITY;
        let mut inverted = tree.clone();
        std::mem::swap(&mut inverted.bounds.min, &mut inverted.bounds.max);
        let mut crownless = tree.clone();
        crownless.crown.as_mut().expect("a crown").min.x = f64::NAN;
        for odd in [endless, inverted, crownless] {
            let bytes = encode_packed_tree(&odd, &element).expect("encode");
            assert!(decode_packed_tree(&bytes).is_err());
        }

        // Malformed curve segment referencing out-of-bounds collar prefix.
        let mut bad_collar = tree.clone();
        bad_collar.segments[0].flags |= FLAG_TRUNK_COLLARS;
        bad_collar.segments[0].p0 = (bad_collar.points.len() + 4) as u32;
        let bad_collar_bytes = encode_packed_tree(&bad_collar, &element).unwrap();
        assert!(decode_packed_tree(&bad_collar_bytes).is_err());

        // Later segment setting FLAG_TRUNK_COLLARS without a collar prefix.
        let mut late_collar = tree.clone();
        if (late_collar.segments[0].flags & FLAG_TRUNK_COLLARS) != 0 {
            let prefix = late_collar.segments[0].p0 as usize;
            late_collar.points.drain(..prefix);
            for seg in &mut late_collar.segments {
                seg.p0 -= prefix as u32;
                seg.flags &= !FLAG_TRUNK_COLLARS;
            }
        }
        late_collar.segments.last_mut().unwrap().flags |= FLAG_TRUNK_COLLARS;
        let late_collar_bytes = encode_packed_tree(&late_collar, &element).unwrap();
        assert!(decode_packed_tree(&late_collar_bytes).is_err());

        // Cluster level count undersized for resident leaf count (e.g. 8 leaves, 1 L1 node).
        let mut undersized = tree.clone();
        if undersized.foliage.leaves.len() >= 8 && !undersized.foliage.nodes.is_empty() {
            undersized.foliage.leaves.truncate(8);
            undersized.foliage.limbs.truncate(8);
            undersized.foliage.nodes.truncate(1);
            undersized.foliage.nodes[0].parent_anchor = NO_PARENT_CLUSTER;
            undersized.foliage.clusters = ClusterSpan {
                l1_base: 0,
                l1_count: 1,
                l1_bins: [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                ..ClusterSpan::default()
            };
            let undersized_bytes = encode_packed_tree(&undersized, &element).unwrap();
            assert!(decode_packed_tree(&undersized_bytes).is_err());
        }

        // Forged last segment p0 extending beyond points span.
        let mut bad_last = tree.clone();
        bad_last.segments.last_mut().unwrap().p0 = bad_last.points.len() as u32;
        let bad_last_bytes = encode_packed_tree(&bad_last, &element).unwrap();
        assert!(decode_packed_tree(&bad_last_bytes).is_err());

        // Out-of-bounds wood index.
        let mut bad_wood = tree.clone();
        bad_wood.wood_indices = vec![0, 1, bad_wood.wood_vertices.len() as u32];
        let bad_wood_bytes = encode_packed_tree(&bad_wood, &element).unwrap();
        assert!(decode_packed_tree(&bad_wood_bytes).is_err());

        // Out-of-bounds cluster parent pointer and mismatched bin counts.
        let mut bad_cluster = tree.clone();
        bad_cluster.foliage.clusters.l1_bins[0] = bad_cluster.foliage.clusters.l1_count + 1;
        let bad_cluster_bytes = encode_packed_tree(&bad_cluster, &element).unwrap();
        assert!(decode_packed_tree(&bad_cluster_bytes).is_err());

        let mut bad_parent = tree.clone();
        let n_nodes = bad_parent.foliage.nodes.len() as u32;
        if let Some(first) = bad_parent.foliage.nodes.first_mut() {
            first.parent_anchor = n_nodes;
            let bad_parent_bytes = encode_packed_tree(&bad_parent, &element).unwrap();
            assert!(decode_packed_tree(&bad_parent_bytes).is_err());
        }

        // Reversed element LOD level range is refused before morphing.
        let mut bad_elem = element.clone();
        bad_elem.levels = vec![telperion_core::foliage::Level {
            indices: 3..1,
            deviation: 0.0,
        }];
        let bad_elem_bytes = encode_packed_tree(&tree, &bad_elem).unwrap();
        let bad_wire = decode_packed_tree(&bad_elem_bytes).unwrap();
        assert!(bad_wire.element.decode().is_err());

        // Forged element_key mismatching the supplied element bytes is refused.
        let mut forged = bytes.clone();
        // Flip the first byte of element_key (right before element byte length).
        let (h1, _) = element_hash(&Element {
            anatomy: None,
            ..element.clone()
        });
        let needle = h1.to_le_bytes();
        let pos = forged
            .windows(8)
            .position(|w| w == needle)
            .expect("element hash in wire");
        forged[pos] ^= 0xff;
        let forged_wire = decode_packed_tree(&forged).unwrap();
        assert!(forged_wire.element.decode().is_err());
        // Previous packed version (v3, retired lobe layout) is rejected by name.
        let mut v3 = bytes.clone();
        v3[4..8].copy_from_slice(&3u32.to_le_bytes());
        assert!(decode_packed_tree(&v3).is_err());

        // A mesh on the mesh wire is not a packed tree, nor the reverse.
        assert!(crate::forest::wire::decode_tree_mesh(&bytes).is_err());
        // A count past the payload is refused before anything is allocated.
        let mut count = bytes;
        let at = count.len() - 4 - 28 * tree.foliage.nodes.len();
        count[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(decode_packed_tree(&count).is_err());
    }
}
