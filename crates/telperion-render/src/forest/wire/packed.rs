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
    steps::TWIG_LEVELS,
    surface::{Bounds, MAX_TRUNK_COLLARS},
};

use super::{read_element, write_element, Reader, Writer};
use crate::{
    device::{RenderError, Result},
    forest::{
        arena::{
            element_hash, ClusterNodeGpu, ClusterSpan, CrownLeaf, FoliageArena, PackedFoliage,
            NO_PARENT_CLUSTER,
        },
        curve_arena::{
            twigs::{self, TwigSpan},
            CurvePointGpu, CurveSegmentGpu, FLAGS_UNUSED, FLAG_BY_SAW, FLAG_SAWN,
            FLAG_TRUNK_COLLARS,
        },
        tree::{PackedBlossom, PackedTree, Part, MOST_BLOSSOMS},
    },
    material_atlas::Anatomy,
};

const MAGIC: &[u8; 4] = b"TPK1";
const VERSION: u32 = 24;
const LIMB_BYTES: usize = 48;
const FULL_WOOD: u8 = 1;
const HAS_CROWN: u8 = 2;
const HAS_VOLUMETRIC_SKY: u8 = 4;
const HAS_BLOSSOMS: u8 = 8;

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
            bytes: r.lent(count)?,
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
    pub(super) fn write(w: &mut Writer, element: &Element) -> Result<()> {
        let (h1, h2) = element_hash(element);
        w.out.extend_from_slice(&h1.to_le_bytes());
        w.out.extend_from_slice(&h2.to_le_bytes());
        let mut e = Writer::new(256 + 24 * element.positions.len() + 8 * element.indices.len());
        write_element(&mut e, element)?;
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

    /// The element. Verifies that it is the one its key names.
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
    r.items(count)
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
            + 20 * foliage.leaves.len()
            + 24 * foliage.nodes.len(),
    );
    w.out.extend_from_slice(MAGIC);
    w.u32(VERSION);
    w.u8(u8::from(tree.full_wood) * FULL_WOOD
        | u8::from(tree.crown.is_some()) * HAS_CROWN
        | u8::from(tree.volumetric_sky) * HAS_VOLUMETRIC_SKY
        | u8::from(!tree.blossoms.is_empty()) * HAS_BLOSSOMS);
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
    if let Some(crown) = tree.crown {
        w.bounds(crown);
    }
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
    write_twigs(&mut w, &tree.twigs);
    write_array(&mut w, &tree.wood_vertices)?;
    write_array(&mut w, &tree.wood_indices)?;
    if !tree.blossoms.is_empty() {
        write_blossoms(&mut w, &tree.blossoms)?;
    }
    write_crown(&mut w, foliage)?;
    Ok(w.out)
}

pub(super) fn write_twigs(w: &mut Writer, twigs: &TwigSpan) {
    w.u32(twigs.first);
    for count in twigs.counts {
        w.u32(count);
    }
    w.f32(twigs.size);
    w.f32(twigs.reach);
}

/// Reads what `write_twigs` wrote, for `twigs::valid` to check.
pub(super) fn read_twigs(r: &mut Reader<'_>) -> Result<TwigSpan> {
    let first = r.u32()?;
    let mut counts = [0; TWIG_LEVELS];
    for count in &mut counts {
        *count = r.u32()?;
    }
    let (size, reach) = (r.f32()?, r.f32()?);
    TwigSpan {
        first,
        counts,
        size,
        reach,
    }
    .named()
}

fn write_blossoms(w: &mut Writer, blossoms: &[PackedBlossom]) -> Result<()> {
    w.len(blossoms.len())?;
    for blossom in blossoms {
        w.u8(blossom.part as u8);
        w.f32(blossom.ripe);
        WireElement::write(w, &blossom.element)?;
        write_crown(w, &blossom.foliage)?;
    }
    Ok(())
}

/// Reads and checks what `write_blossoms` wrote.
fn read_blossoms(r: &mut Reader<'_>) -> Result<Vec<PackedBlossom>> {
    let count = r.count(1)?;
    if !(1..=MOST_BLOSSOMS).contains(&count) {
        return Err(invalid("a packed tree bears no blossoms or too many"));
    }
    let one = |_| {
        let part = match r.u8()? {
            0 => Part::Petals,
            1 => Part::Fruit,
            2 => Part::Scales,
            _ => return Err(invalid("a packed blossom is no part of a flower")),
        };
        let ripe = r.f32()?;
        let most = if part == Part::Scales { 2.0 } else { 1.0 };
        if !(0.0..=most).contains(&ripe) {
            return Err(invalid("packed fruit ripeness outside its range"));
        }
        let element = WireElement::read(r)?.decode()?;
        let foliage = read_crown(r)?;
        if foliage.leaves.is_empty() {
            return Err(invalid("a packed blossom has no place it is borne at"));
        }
        Ok(PackedBlossom {
            part,
            ripe,
            element,
            foliage,
        })
    };
    (0..count).map(one).collect()
}

fn write_crown(w: &mut Writer, foliage: &PackedFoliage) -> Result<()> {
    write_crown_head(w, foliage);
    write_array(w, &foliage.leaves)?;
    write_array(w, &foliage.nodes)
}

/// What a crown is besides its leaves and groups.
pub(super) fn write_crown_head(w: &mut Writer, foliage: &PackedFoliage) {
    w.vec3(foliage.reference.min);
    w.vec3(foliage.reference.extent);
    w.u32(foliage.total_count);
    w.f32(foliage.max_leaf_scale);
    w.f32(foliage.worth);
    w.f32(foliage.overlap);
    for count in foliage.clusters.counts {
        w.u32(count);
    }
    w.f32(foliage.clusters.size);
    w.f32(foliage.clusters.reach);
}

/// Reads and checks what `write_crown` wrote.
fn read_crown(r: &mut Reader<'_>) -> Result<PackedFoliage> {
    let mut crown = read_crown_head(r)?;
    crown.leaves = read_array(r)?;
    crown.nodes = read_array(r)?;
    validate_foliage(
        &crown.clusters,
        &crown.leaves,
        &crown.nodes,
        crown.total_count,
        crown.max_leaf_scale,
    )?;
    Ok(crown)
}

/// Reads what `write_crown_head` wrote: a crown still without its arrays.
pub(super) fn read_crown_head(r: &mut Reader<'_>) -> Result<PackedFoliage> {
    let crown = PackedFoliage {
        reference: Reference {
            min: r.vec3()?,
            extent: r.vec3()?,
        },
        total_count: r.u32()?,
        max_leaf_scale: r.f32()?,
        worth: r.f32()?,
        overlap: r.f32()?,
        clusters: ClusterSpan {
            base: 0,
            counts: [r.u32()?, r.u32()?, r.u32()?],
            size: r.f32()?,
            reach: r.f32()?,
        },
        ..PackedFoliage::default()
    };
    if !(crown.worth.is_finite() && crown.worth >= 0.0) {
        return Err(invalid(
            "packed tree leaf worth must be finite and non-negative",
        ));
    }
    if !(0.0..=1.0).contains(&crown.overlap) {
        return Err(invalid("packed tree leaf overlap outside 0 to 1"));
    }
    Ok(crown)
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
    if flags & !(FULL_WOOD | HAS_CROWN | HAS_VOLUMETRIC_SKY | HAS_BLOSSOMS) != 0 {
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
    let crown: Option<Bounds> = (flags & HAS_CROWN != 0)
        .then(|| r.bounds().and_then(spanned))
        .transpose()?;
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
    let twigs = read_twigs(&mut r)?;
    let wood_vertices: Vec<crate::forest::arena::WoodVertex> = read_array(&mut r)?;
    let wood_indices: Vec<u32> = read_array(&mut r)?;
    let blossoms = match flags & HAS_BLOSSOMS != 0 {
        true => read_blossoms(&mut r)?,
        false => Vec::new(),
    };
    let foliage = read_crown(&mut r)?;
    if r.remaining() != 0 {
        return Err(invalid("trailing bytes in packed tree wire payload"));
    }
    // Trees without any runs use identity (ID 0) for leaf placements.
    twigs::valid(&twigs, &points)?;
    let owned = |crown: &PackedFoliage| {
        let leaves = crown.leaves.iter().map(|l| l.shape);
        let mut shapes = leaves.chain(crown.nodes.iter().map(|n| n.shape));
        shapes.all(|s| ((s & 0xffff) as usize) < count.max(1))
    };
    if !owned(&foliage)
        || !blossoms.iter().all(|b| owned(&b.foliage))
        || segments
            .iter()
            .any(|s| ((s.flags >> 8) & 0xffff) as usize >= count || (s.flags & FLAGS_UNUSED) != 0)
        || twigs.limbs(&points).any(|limb| limb as usize >= count)
        || wood_vertices
            .iter()
            .any(|v| (v[10] & 0xffff) as usize >= count)
    {
        return Err(invalid("invalid packed tree limb ownership"));
    }
    let own = points.len() - twigs.rows();
    validate_curve(&points[..own], &segments)?;
    validate_wood(wood_vertices.len(), &wood_indices)?;
    Ok(PackedWire {
        tree: PackedTree {
            bounds,
            motion,
            mid_limbs,
            curve_shape,
            section_roundness,
            crown,
            blade,
            full_wood: flags & FULL_WOOD != 0,
            volumetric_sky: flags & HAS_VOLUMETRIC_SKY != 0,
            points,
            segments,
            twigs,
            wood_vertices,
            wood_indices,
            foliage,
            blossoms,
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
    // The spans of a run share their points, and those of two runs none.
    let mut runs = segments.chunk_by(|a, b| b.p0 == a.p0 + 1);
    if !runs.all(saws_agree) {
        return Err(invalid("packed tree curve marks a saw its limb has not"));
    }

    Ok(())
}

/// Whether a face stands only at the end of `run`, and marks of a saw only on a
/// run with one: the shader looks for the saw from a marked span to the face.
fn saws_agree(run: &[CurveSegmentGpu]) -> bool {
    let has = |s: &CurveSegmentGpu, flag| s.flags & flag != 0;
    let [body @ .., last] = run else { return true };
    let faced = has(last, FLAG_SAWN);
    faced == has(last, FLAG_BY_SAW)
        && !body
            .iter()
            .any(|s| has(s, FLAG_SAWN) || (!faced && has(s, FLAG_BY_SAW)))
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
    leaves: &[CrownLeaf],
    nodes: &[ClusterNodeGpu],
    total_count: u32,
    max_leaf_scale: f32,
) -> Result<()> {
    if !max_leaf_scale.is_finite() || max_leaf_scale < 0.0 {
        return Err(invalid(
            "packed tree max leaf scale must be finite and non-negative",
        ));
    }
    if leaves.len() > total_count as usize {
        return Err(invalid("packed tree resident leaves exceed total count"));
    }
    if ![clusters.size, clusters.reach]
        .iter()
        .all(|v| v.is_finite() && *v >= 0.0)
    {
        return Err(invalid(
            "packed tree cluster sizes must be finite and non-negative",
        ));
    }
    let held: u64 = clusters.counts.iter().map(|&c| u64::from(c)).sum();
    if held != nodes.len() as u64 {
        return Err(invalid("packed tree clusters do not span their nodes"));
    }
    // A size with none ends them.
    if clusters.counts.windows(2).any(|c| c[0] == 0 && c[1] > 0) {
        return Err(invalid("packed tree clusters skip a level"));
    }
    // A leaf lies in a group of the first level, a group in one of the next.
    let first = clusters.counts[0];
    if first > 0 && leaves.iter().any(|l| l.parent() >= first) {
        return Err(invalid("packed tree leaf parent index out of bounds"));
    }
    let mut from = 0u64;
    for (level, &count) in clusters.counts.iter().enumerate() {
        let to = from + u64::from(count);
        let next = clusters.counts.get(level + 1).map_or(0, |&c| u64::from(c));
        let above = to..to + next;
        let lost = |n: &ClusterNodeGpu| match n.parent_anchor & NO_PARENT_CLUSTER {
            NO_PARENT_CLUSTER => next > 0,
            parent => !above.contains(&u64::from(parent)),
        };
        if nodes[from as usize..to as usize].iter().any(lost) {
            return Err(invalid("packed tree cluster parent index out of bounds"));
        }
        from = to;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material_atlas::anatomy;
    use telperion_core::{
        mesh::{self, Foliage},
        Detail, Family,
    };

    fn packed(age: f64, detail: Detail, full_wood: bool) -> (PackedTree, Element) {
        let mut family = Family::default();
        family.age = age;
        let built = mesh::drawn_with_detail(&family, detail).expect("drawn");
        let blade = anatomy(&built.foliage.element).unwrap();
        let tree = PackedTree::of(&built, blade, full_wood).unwrap();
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
            let mut tree = PackedTree::of(&built, blade, full).unwrap();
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
            assert!(f.leaves.iter().any(|l| l.shape & 0xffff != 0));
            let anchors = f.leaves.iter().filter(|l| l.anchor());
            for leaf in anchors {
                let group = f.nodes[leaf.parent() as usize];
                assert_eq!(group.shape & 0xffff, leaf.shape & 0xffff);
            }

            let tail = tree.segments.last().unwrap().p0 as usize + 2;
            assert!(tail < tree.points.len());
            // Its gathered twigs, which no segment knows, lie behind these.
            tree.points.truncate(tree.points.len() - tree.twigs.rows());
            validate_curve(&tree.points, &tree.segments).unwrap();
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

    /// The shader looks for a limb's saw up to the limb's end, so a span near a
    /// saw is taken only from a run that ends in a face.
    #[test]
    fn a_saw_marks_only_the_run_it_ended() {
        use telperion_core::{mesh::GrowthSession, tree::CutTool, Solid};
        let mut session = GrowthSession::begin(Family::default()).unwrap();
        session.grow_to(12.0).unwrap();
        let above = Solid::from_world([0.0; 3], 0.0, &[([0.0, 3.0, 0.0], [0.0, -1.0, 0.0])]);
        session.cut_with(&above, &CutTool::CHAINSAW).unwrap();
        let built = session.drawn(12.0).unwrap();
        let blade = anatomy(&built.foliage.element).unwrap();
        for full in [false, true] {
            let tree = PackedTree::of(&built, blade, full).unwrap();
            let read = |tree: &PackedTree| {
                let bytes = encode_packed_tree(tree, &built.foliage.element).unwrap();
                decode_packed_tree(&bytes).map(|wire| wire.tree)
            };
            assert_eq!(read(&tree).unwrap(), tree);
            let s = &tree.segments;
            let ends = |k: usize| s.get(k + 1).is_none_or(|next| next.p0 != s[k].p0 + 1);
            let saw = FLAG_SAWN | FLAG_BY_SAW;
            let face = s.iter().position(|s| s.flags & FLAG_SAWN != 0).unwrap();
            let whole = |k: &usize| ends(*k) && s[*k].flags & saw == 0;
            let uncut = (0..s.len()).find(whole).expect("an uncut limb");
            for (at, flags) in [
                (uncut, FLAG_BY_SAW),
                (uncut, FLAG_SAWN),
                (face - 1, saw),
                (face, FLAG_BY_SAW),
                (face, FLAG_SAWN),
            ] {
                let mut odd = tree.clone();
                odd.segments[at].flags = s[at].flags & !saw | flags;
                assert!(read(&odd).is_err(), "span {at} with {flags:x}");
            }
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
            // Whole, so that a tree sent here draws the leaves one grown here
            // does: they change shape by the sections in `anatomy`.
            assert!(element.anatomy.is_some());
            assert_eq!(wire.element.decode().unwrap(), element);
            assert_eq!(wire.element.key, element_hash(&element));
            // The same tree encodes to the same bytes, whoever packs it.
            let again = encode_packed_tree(&wire.tree, &element).expect("encode");
            assert_eq!(again, bytes);
        }
    }

    /// A frond keeps its rows while a leaflet is broader than about a pixel, on
    /// the page a browser packs it for as well.
    #[test]
    fn a_packed_frond_opens_its_groups_at_three_leaflets_length() {
        let mut family = telperion_core::presets::Preset::DatePalm.parameters();
        let size = |family: &Family| {
            let built = mesh::drawn(family).unwrap();
            let Foliage { element, instances } = &built.foliage;
            let blade = anatomy(element).unwrap();
            let tree = PackedTree::of(&built, blade, false).unwrap();
            let bytes = encode_packed_tree(&tree, element).unwrap();
            let length = element.positions.iter().fold(0., |l: f64, p| p.y.max(l));
            let scales = (0..instances.len()).map(|i| {
                let m = instances.matrix(i);
                f64::from(m[4].hypot(m[5]).hypot(m[6]))
            });
            let mean = length * scales.sum::<f64>() / instances.len() as f64;
            let read = decode_packed_tree(&bytes).unwrap().tree.foliage;
            f64::from(read.clusters.size) / mean
        };
        assert!(size(&family) < 2., "{}", size(&family));
        family.canopy.acanthophylls = 0.;
        family.canopy.pinna_continuation = 1.;
        assert!((size(&family) - 3.).abs() < 0.05, "{}", size(&family));
    }

    /// A palm's old leaf bases are dead, and with fibre on its trunk some
    /// runs are strands: the page takes both as they were packed.
    #[test]
    fn packed_dead_wood_and_fibre_round_trip() {
        let mut f = telperion_core::presets::Preset::DatePalm.parameters();
        for fibre in [0., 1.] {
            f.canopy.stem_fibre = fibre;
            f.canopy.stem_fibre_length = 0.2;
            let built = mesh::drawn(&f).unwrap();
            assert!(built.curve.runs.iter().any(|r| r.dead));
            assert_eq!(built.curve.runs.iter().any(|r| r.fibre), fibre > 0.);
            for full in [false, true] {
                let blade = anatomy(&built.foliage.element).unwrap();
                let tree = PackedTree::of(&built, blade, full).unwrap();
                let bytes = encode_packed_tree(&tree, &built.foliage.element).unwrap();
                assert_eq!(decode_packed_tree(&bytes).unwrap().tree, tree);
            }
        }
    }

    #[test]
    fn packed_blossoms_round_trip_and_odd_ones_are_refused() {
        let mut family = telperion_core::presets::Preset::YoshinoCherry.parameters();
        family.age = 12.;
        family.bloom.fruit_set = 1.;
        let built = mesh::drawn(&family).unwrap();
        let blade = anatomy(&built.foliage.element).unwrap();
        let tree = PackedTree::of(&built, blade, true).unwrap();
        assert!(!tree.blossoms.is_empty());
        let encode = |tree: &PackedTree| encode_packed_tree(tree, &built.foliage.element).unwrap();
        assert_eq!(decode_packed_tree(&encode(&tree)).unwrap().tree, tree);

        let mut odd = [0; 4].map(|_| tree.clone());
        odd[0].blossoms[0].ripe = f32::NAN;
        odd[1].blossoms[0].foliage.leaves[0].shape = tree.mid_limbs.len() as u32;
        odd[2].blossoms = vec![tree.blossoms[0].clone(); MOST_BLOSSOMS + 1];
        odd[3].blossoms[0].foliage = PackedFoliage::default();
        for odd in odd {
            assert!(decode_packed_tree(&encode(&odd)).is_err());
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
        for other in [VERSION - 1, VERSION + 1] {
            let mut version = bytes.clone();
            version[4] = other as u8;
            assert!(decode_packed_tree(&version).is_err());
        }

        let mut cyclic = tree.clone();
        cyclic.mid_limbs[0].parent = 0;
        let mut bad_leaf = tree.clone();
        bad_leaf.foliage.leaves[0].shape = bad_leaf.mid_limbs.len() as u32;
        for odd in [cyclic, bad_leaf] {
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

        // Groups that are not all there, and leaves and groups in none.
        let (wide, wide_element) = packed(20., Detail::default(), true);
        assert!(wide.foliage.clusters.counts[1] > 0);
        let mut lost = [0; 5].map(|_| wide.clone());
        lost[0].foliage.clusters.counts[0] += 1;
        lost[1].foliage.leaves[0].meta = u32::MAX;
        lost[2].foliage.nodes[0].parent_anchor = wide.foliage.nodes.len() as u32;
        lost[3].foliage.nodes[0].parent_anchor = NO_PARENT_CLUSTER;
        let gap = &mut lost[4].foliage;
        gap.clusters.counts = [0, 1, 0];
        gap.nodes.truncate(1);
        gap.nodes[0].parent_anchor = NO_PARENT_CLUSTER;
        for odd in lost {
            let bytes = encode_packed_tree(&odd, &wide_element).unwrap();
            assert!(decode_packed_tree(&bytes).is_err());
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
        let (h1, _) = element_hash(&element);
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
        let at = count.len() - 4 - 24 * tree.foliage.nodes.len();
        count[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(decode_packed_tree(&count).is_err());
    }
}
