//! Compact little-endian binary wire codec for `TreeMesh` hand-off between
//! Web Workers and `WebForestRenderer` (R2, R3, R5).
//!
//! Keeps zero extra crate dependencies and validates every length against the
//! remaining input bytes so malformed buffers return `RenderError::InvalidInput`
//! without panicking or over-allocating.
use std::{ops::Range, sync::Arc};
use telperion_core::{
    foliage::{AnatomyGeometry, Element, FoliageUnit, Instances, LeafShare, Level, Reference},
    math::Vec3,
    mesh::{Foliage, GrowthSession, TreeMesh},
    motion::MotionRig,
    surface::{Bounds, Curve, CurveCluster, CurvePoint, CurveRun, Joints, TrunkCollar, LEVELS},
    tree::{Section, SectionRing},
    Detail,
};

use crate::{
    device::{RenderError, Result},
    forest::{
        curve_arena::WOOD_CURVE_MIN_RADIUS,
        hero_pool::HeroMesh,
        tree::{Crowns, GroupWidths, PackedTree},
    },
    material_atlas::{anatomy, Anatomy},
};

/// The committed summer's full detail (`detail`), even while the session is
/// still growing. `kept` are the widths `pack_session` found, if any.
pub(crate) fn refine_hero(session: &GrowthSession, kept: Option<&[f64]>) -> Result<Vec<u8>> {
    let age = session.age().clamp(1, session.horizon());
    let full = session.drawn_to_pack(f64::from(age), Detail::FULL, WOOD_CURVE_MIN_RADIUS)?;
    let widths = kept.map(|kept| GroupWidths::of(kept, age)).transpose()?;
    encode_detail(&HeroMesh::packed_with(
        Arc::new(full),
        &widths.unwrap_or_default(),
    )?)
}

mod cuts;
mod detail;
mod reader;
pub(crate) use detail::{encode_detail, DetailOrgan, DetailPacket, PacketBytes};
pub(crate) use reader::Reader;

/// How a grown summer is packed.
#[derive(Clone, Copy, Default)]
pub(crate) struct PackedAs {
    /// Every twig is far wood, as a sapling's is.
    pub(crate) full_wood: bool,
    /// Another summer soon takes its place: a share of its leaves stands for
    /// all, and its twigs for none.
    pub(crate) passing: bool,
    /// What `refine_hero` makes of the same summer comes with it.
    pub(crate) hero: bool,
}

/// The committed summer packed for the forest's arenas: what a worker sends
/// in place of the mesh. It is drawn with every leaf and twig, for the groups
/// its far crown is drawn in stand for them all.
pub(crate) fn pack_session(session: &GrowthSession, how: PackedAs) -> Result<PackedYear> {
    let year = session.age().clamp(1, session.horizon());
    let age = f64::from(year);
    let detail = match how.passing && !how.full_wood && !how.hero {
        true => PASSING,
        false => Detail::FULL,
    };
    // Only the wood a far tree is drawn with is read in clusters.
    let clustered = match how.full_wood {
        true => 0.0,
        false => WOOD_CURVE_MIN_RADIUS,
    };
    let mesh = Arc::new(session.drawn_to_pack(age, detail, clustered)?);
    let blade = anatomy(&mesh.foliage.element)?;
    let crowns = Crowns::of(&mesh, how.passing, &GroupWidths::default())?;
    let packed = PackedTree::grouped(&mesh, blade, how.full_wood, &crowns)?;
    let packed = encode_packed_tree(&packed, &mesh.foliage.element)?;
    let hero = match (how.hero, how.full_wood) {
        (false, _) => None,
        (true, false) => Some(HeroMesh::grouped(mesh, &crowns)),
        // A near tree fades its twigs in, however young it is.
        (true, true) => Some(HeroMesh::packed_with(
            mesh,
            &crowns.widths().unwrap_or_default(),
        )?),
    };
    let hero = hero.map(|hero| encode_detail(&hero)).transpose()?;
    Ok(PackedYear {
        packed,
        hero,
        widths: crowns.widths().map(|widths| widths.kept(year)),
    })
}

/// A packed summer, what `refine_hero` makes of it where that was asked for,
/// and what spares it a search later on; a passing summer has none.
pub(crate) struct PackedYear {
    pub(crate) packed: Vec<u8>,
    pub(crate) hero: Option<Vec<u8>>,
    pub(crate) widths: Option<Vec<f64>>,
}

/// What a passing summer is drawn with.
const PASSING: Detail = Detail {
    min_wood_radius: 0.014,
    foliage_prefix: 0.3,
};

mod packed;
pub(crate) use packed::{decode_packed_tree, encode_packed_tree};
pub(super) use packed::{read_array, write_array};

const MAGIC: &[u8; 4] = b"TMW1";
const VERSION: u32 = 24;

/// Takes a packet's bytes piece by piece, in their order.
pub(crate) type Take<'a> = dyn FnMut(&[u8]) + 'a;

/// The most bytes a writer holds before it hands them on.
pub(crate) const PIECE: usize = 1 << 20;

/// Writes into `out`, or by way of it to `take`, so that a large tree's
/// bytes never stand beside the tree.
pub(super) struct Writer<'a> {
    pub(super) out: Vec<u8>,
    take: Option<&'a mut Take<'a>>,
}

impl<'a> Writer<'a> {
    pub(super) fn new(capacity: usize) -> Self {
        Self {
            out: Vec::with_capacity(capacity),
            take: None,
        }
    }

    fn to(take: &'a mut Take<'a>) -> Self {
        Self {
            take: Some(take),
            ..Self::new(PIECE)
        }
    }

    fn put(&mut self, bytes: &[u8]) {
        if self.take.is_some() && self.out.len() + bytes.len() > PIECE {
            self.hand_on();
            for piece in bytes.chunks(PIECE) {
                self.out.extend_from_slice(piece);
                if self.out.len() == PIECE {
                    self.hand_on();
                }
            }
            return;
        }
        self.out.extend_from_slice(bytes);
    }

    fn hand_on(&mut self) {
        if let Some(take) = &mut self.take {
            take(&self.out);
            self.out.clear();
        }
    }

    pub(super) fn u8(&mut self, v: u8) {
        self.put(&[v]);
    }

    pub(super) fn u32(&mut self, v: u32) {
        self.put(&v.to_le_bytes());
    }

    pub(super) fn f32(&mut self, v: f32) {
        self.put(&v.to_le_bytes());
    }

    pub(super) fn f64(&mut self, v: f64) {
        self.put(&v.to_le_bytes());
    }

    pub(super) fn vec3(&mut self, v: Vec3) {
        self.f64(v.x);
        self.f64(v.y);
        self.f64(v.z);
    }

    pub(super) fn bounds(&mut self, b: Bounds) {
        self.vec3(b.min);
        self.vec3(b.max);
    }

    pub(super) fn len(&mut self, n: usize) -> Result<()> {
        let len = u32::try_from(n).map_err(|_| {
            RenderError::InvalidInput("tree mesh vector length exceeds u32::MAX".into())
        })?;
        self.u32(len);
        Ok(())
    }

    fn span(&mut self, span: &Range<usize>) -> Result<()> {
        self.len(span.start)?;
        self.len(span.end)
    }
}

fn write_foliage(w: &mut Writer, f: &Foliage) -> Result<()> {
    write_element(w, &f.element)?;
    write_instances(w, f)
}

/// Takes the element apart by name, so that a new field does not compile until
/// it is sent: one left behind changes the leaves a tree sent here draws.
fn write_element(w: &mut Writer, element: &Element) -> Result<()> {
    let Element {
        section_roundness,
        positions,
        indices,
        coords,
        anatomy,
        level_indices,
        levels,
        stalk,
        hinges,
    } = element;
    w.f64(*section_roundness);
    w.f64(*stalk);
    w.len(positions.len())?;
    for &p in positions {
        w.vec3(p);
    }
    w.len(indices.len())?;
    for &idx in indices {
        w.u32(idx);
    }
    w.len(coords.len())?;
    for &c in coords {
        w.f32(c);
    }
    w.len(level_indices.len())?;
    for &idx in level_indices {
        w.u32(idx);
    }
    w.len(levels.len())?;
    for Level { indices, deviation } in levels {
        w.u32(indices.start);
        w.u32(indices.end);
        w.f64(*deviation);
    }
    w.len(hinges.len())?;
    w.put(bytemuck::cast_slice(hinges));
    write_anatomy(w, anatomy.as_ref())
}

fn write_anatomy(w: &mut Writer, anatomy: Option<&AnatomyGeometry>) -> Result<()> {
    let Some(anatomy) = anatomy else {
        w.u8(0);
        return Ok(());
    };
    let AnatomyGeometry {
        unit,
        outline,
        vertices,
        indices,
        sections,
        share,
        blades,
    } = anatomy;
    w.u8(match unit {
        FoliageUnit::Leaf => 1,
        FoliageUnit::Needle => 2,
    });
    for &value in outline {
        w.f32(value);
    }
    w.span(vertices)?;
    w.span(indices)?;
    w.f64(share.side);
    w.f64(share.within);
    w.f32(*blades);
    w.len(sections.len())?;
    sections.iter().try_for_each(|section| w.span(section))
}

fn read_anatomy(r: &mut Reader<'_>, element: &Element) -> Result<Option<AnatomyGeometry>> {
    let unit = match r.u8()? {
        0 => return Ok(None),
        1 => FoliageUnit::Leaf,
        2 => FoliageUnit::Needle,
        _ => {
            return Err(RenderError::InvalidInput(
                "element of an unknown foliage unit".into(),
            ))
        }
    };
    let mut outline = [0.0; 12];
    for value in &mut outline {
        *value = r.f32()?;
    }
    let vertices = r.span(element.positions.len())?;
    let indices = r.span(element.indices.len())?;
    let share = LeafShare {
        side: r.f64()?,
        within: r.f64()?,
    };
    let blades = r.f32()?;
    if !(blades.is_finite() && blades >= 1.) {
        return Err(RenderError::InvalidInput(
            "element of less than one blade".into(),
        ));
    }
    let sections = (0..r.count(8)?)
        .map(|_| r.span(element.positions.len()))
        .collect::<Result<_>>()?;
    Ok(Some(AnatomyGeometry {
        unit,
        outline,
        vertices,
        indices,
        sections,
        share,
        blades,
    }))
}

fn write_instances(w: &mut Writer, f: &Foliage) -> Result<()> {
    let inst = &f.instances;
    w.vec3(inst.reference.min);
    w.vec3(inst.reference.extent);
    w.len(inst.thinned)?;
    w.f32(inst.source_prefix);
    w.f32(inst.overlap);
    w.len(inst.leaves.len())?;
    for leaf in &inst.leaves {
        w.u32(leaf[0]);
        w.u32(leaf[1]);
        w.u32(leaf[2]);
    }
    w.len(inst.sky_visibility.len())?;
    w.put(&inst.sky_visibility);
    Ok(())
}

fn read_foliage(r: &mut Reader<'_>) -> Result<Foliage> {
    let element = read_element(r)?;
    let reference = Reference {
        min: r.vec3()?,
        extent: r.vec3()?,
    };
    let thinned = r.u32()? as usize;
    let source_prefix = r.f32()?;
    let overlap = r.f32()?;
    if !(0.0..=1.0).contains(&overlap) {
        return Err(RenderError::InvalidInput(
            "tree mesh leaf overlap outside 0 to 1".into(),
        ));
    }
    let n_leaves = r.count(12)?;
    let mut leaves = Vec::with_capacity(n_leaves);
    for _ in 0..n_leaves {
        leaves.push([r.u32()?, r.u32()?, r.u32()?]);
    }
    let n_sky = r.count(1)?;
    if n_sky != 0 && n_sky != n_leaves {
        return Err(RenderError::InvalidInput(
            "tree mesh foliage sky_visibility length mismatch".into(),
        ));
    }
    let sky_visibility = r.items(n_sky)?;
    let mut instances = Instances::new(reference);
    instances.leaves = leaves;
    instances.sky_visibility = sky_visibility;
    instances.thinned = thinned;
    instances.source_prefix = source_prefix;
    instances.overlap = overlap;

    Ok(Foliage { element, instances })
}

fn read_element(r: &mut Reader<'_>) -> Result<Element> {
    let section_roundness = r.f64()?;
    let stalk = r.f64()?;
    let n_pos = r.count(24)?;
    let mut positions = Vec::with_capacity(n_pos);
    for _ in 0..n_pos {
        positions.push(r.vec3()?);
    }
    let n_idx = r.count(4)?;
    let mut indices = Vec::with_capacity(n_idx);
    for _ in 0..n_idx {
        indices.push(r.u32()?);
    }
    let n_coords = r.count(4)?;
    let mut coords = Vec::with_capacity(n_coords);
    for _ in 0..n_coords {
        coords.push(r.f32()?);
    }
    if n_coords != 0 && n_coords != 2 * n_pos {
        return Err(RenderError::InvalidInput(
            "element coordinates out of step with its vertices".into(),
        ));
    }
    let n_lidx = r.count(4)?;
    let mut level_indices = Vec::with_capacity(n_lidx);
    for _ in 0..n_lidx {
        level_indices.push(r.u32()?);
    }
    let n_levels = r.count(16)?;
    let mut levels = Vec::with_capacity(n_levels);
    let level_idx_len = if !level_indices.is_empty() {
        level_indices.len()
    } else {
        indices.len()
    };
    for &i in &indices {
        if (i as usize) >= positions.len() {
            return Err(RenderError::InvalidInput(
                "element index out of vertex bounds".into(),
            ));
        }
    }
    for &i in &level_indices {
        if (i as usize) >= positions.len() {
            return Err(RenderError::InvalidInput(
                "element level index out of vertex bounds".into(),
            ));
        }
    }
    for _ in 0..n_levels {
        let start = r.u32()?;
        let end = r.u32()?;
        let deviation = r.f64()?;
        if start > end || (end as usize) > level_idx_len {
            return Err(RenderError::InvalidInput(
                "element LOD level index range out of bounds".into(),
            ));
        }
        if !deviation.is_finite() || deviation < 0.0 {
            return Err(RenderError::InvalidInput(
                "element LOD level deviation must be finite and non-negative".into(),
            ));
        }
        levels.push(Level {
            indices: start..end,
            deviation,
        });
    }
    let n_hinges = r.count(24)?;
    if n_hinges != 0 && n_hinges != n_pos {
        return Err(RenderError::InvalidInput(
            "element hinges out of step with its vertices".into(),
        ));
    }
    let mut element = Element {
        section_roundness,
        positions,
        indices,
        coords,
        anatomy: None,
        level_indices,
        levels,
        stalk,
        hinges: r.items(n_hinges)?,
    };
    element.anatomy = read_anatomy(r, &element)?;
    Ok(element)
}

/// Encodes a drawn `TreeMesh` (curve + foliage + optional organ + bounds + motion)
/// into a compact little-endian byte buffer for worker hand-off.
pub(crate) fn encode_tree_mesh(mesh: &TreeMesh) -> Result<Vec<u8>> {
    let mut w = Writer::new(tree_mesh_bytes(mesh)?);
    write_tree_mesh(&mut w, mesh)?;
    Ok(w.out)
}

/// `encode_tree_mesh`'s bytes, handed to `take` in pieces.
pub(crate) fn stream_tree_mesh(mesh: &TreeMesh, take: &mut Take<'_>) -> Result<()> {
    let mut w = Writer::to(take);
    write_tree_mesh(&mut w, mesh)?;
    w.hand_on();
    Ok(())
}

/// How many bytes `write_tree_mesh` writes, counted by writing them nowhere.
/// A buffer a few bytes short of its tree doubles.
pub(crate) fn tree_mesh_bytes(mesh: &TreeMesh) -> Result<usize> {
    let mut bytes = 0;
    stream_tree_mesh(mesh, &mut |piece| bytes += piece.len())?;
    Ok(bytes)
}

fn write_tree_mesh(w: &mut Writer, mesh: &TreeMesh) -> Result<()> {
    w.put(MAGIC);
    w.u32(VERSION);
    // The atlas descriptor comes ahead, for a reader that wants no more.
    let blade = anatomy(&mesh.foliage.element)?;
    for value in blade.span.into_iter().chain(blade.outline) {
        w.f32(value);
    }
    w.put(&blade.geometry.to_le_bytes());

    w.bounds(mesh.bounds);
    let m = mesh.motion;
    w.f32(m.height);
    w.f32(m.trunk_compliance);
    w.f32(m.trunk_freq);
    w.f32(m.branch_compliance);
    w.f32(m.branch_freq);
    w.f32(m.flutter_amp);
    w.f32(m.flex_radius);
    w.f32(m.gust_wavelength);

    let c = &mesh.curve;
    w.f64(c.cambial_fluting);
    w.f64(c.spiral_grain);
    w.f64(c.furrow_depth);
    for v in c.bark_relief {
        w.f32(v);
    }
    w.u32(c.flute_seed);
    w.f64(c.height);
    w.f64(c.stood_crown);
    let j = c.joints;
    for v in [j.apart, j.year, j.turn, j.paired, j.high] {
        w.f64(v);
    }

    w.len(c.points.len())?;
    for p in &c.points {
        w.vec3(p.centre);
        w.f64(p.radius);
        w.f64(p.along);
        w.vec3(p.normal);
        w.vec3(p.binormal);
        w.f32(p.sky_visibility);
    }

    w.len(c.runs.len())?;
    for run in &c.runs {
        w.u32(run.first);
        w.u32(run.count);
        w.u8(u8::from(run.trunk)
            | (u8::from(run.root) << 1)
            | (u8::from(run.aerial) << 2)
            | (u8::from(run.cut) << 3)
            | (u8::from(run.dead) << 4)
            | (u8::from(run.fibre) << 5));
        w.u32(run.parent);
        w.u32(run.section.unwrap_or(u32::MAX));
        w.f64(run.largest_radius);
    }

    w.len(c.clusters.len())?;
    for cl in &c.clusters {
        w.u32(cl.run);
        w.u32(cl.first);
        w.u32(cl.count);
        w.vec3(cl.centre);
        w.f64(cl.reach);
        w.bounds(cl.bounds);
        w.f64(cl.largest_radius);
        w.f64(cl.smallest_radius);
        for &err in &cl.errors {
            w.f32(err);
        }
    }

    w.len(c.sections.len())?;
    for sec in &c.sections {
        w.u32(sec.node);
        w.vec3(sec.origin);
        w.vec3(sec.axis);
        w.vec3(sec.radial);
        w.vec3(sec.across);
        for corner in &sec.corners {
            w.f64(corner[0]);
            w.f64(corner[1]);
        }
        w.f64(sec.flatness);
        w.f64(sec.packed);
        for ring in &sec.rings {
            w.f64(ring.reach);
            w.f64(ring.rise);
            w.f64(ring.scale);
        }
    }

    w.len(c.collars.len())?;
    for col in &c.collars {
        w.f32(col.dir_x);
        w.f32(col.dir_z);
        w.f32(col.sharpness);
        w.f32(col.amplitude);
        w.f32(col.rise);
    }

    w.len(c.sites.len())?;
    for s in &c.sites {
        w.u32(s.first);
        for x in s.packed() {
            w.f32(x);
        }
    }
    w.len(c.fillets.len())?;
    for f in &c.fillets {
        for word in f.words() {
            w.u32(word);
        }
    }
    cuts::write(w, &c.faces, &c.saws)?;
    write_foliage(w, &mesh.foliage)?;
    // What reads a tree here draws it, prickles among the flowers.
    match crate::thorn::borne(mesh).as_deref() {
        Some(organ) => {
            let data = &organ.instances.development;
            if !data.is_empty() && data.len() != organ.instances.len() {
                return Err(RenderError::InvalidInput(
                    "organ development length mismatch".into(),
                ));
            }
            let scales = &organ.instances.scales;
            if !scales.is_empty() && scales.len() != data.len() {
                return Err(RenderError::InvalidInput(
                    "organ scales length mismatch".into(),
                ));
            }
            w.u8(match (data.is_empty(), scales.is_empty()) {
                (true, _) => 1,
                (_, true) => 2,
                _ => 3,
            });
            write_foliage(w, organ)?;
            w.put(bytemuck::cast_slice(data));
            w.put(bytemuck::cast_slice(scales));
        }
        None => w.u8(0),
    }

    Ok(())
}

/// Decodes a `TreeMesh` previously encoded by `encode_tree_mesh`.
#[cfg(test)]
pub(crate) fn decode_tree_mesh(bytes: &[u8]) -> Result<(TreeMesh, Anatomy)> {
    read_tree_mesh(&mut Reader::new(bytes))
}

/// The tree `r` holds and nothing more, every length checked.
pub(crate) fn read_tree_mesh(r: &mut Reader<'_>) -> Result<(TreeMesh, Anatomy)> {
    if r.take(4)? != MAGIC {
        return Err(RenderError::InvalidInput(
            "tree mesh wire header mismatch".into(),
        ));
    }
    let version = r.u32()?;
    if version != VERSION {
        return Err(RenderError::InvalidInput(format!(
            "unsupported tree mesh wire version {version}"
        )));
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

    let cambial_fluting = r.f64()?;
    let spiral_grain = r.f64()?;
    let furrow_depth = r.f64()?;
    let mut bark_relief = [0.0f32; 7];
    for v in &mut bark_relief {
        let x = r.f32()?;
        if !x.is_finite() || x < 0.0 {
            return Err(RenderError::InvalidInput(
                "invalid curve bark relief parameters".into(),
            ));
        }
        *v = x;
    }
    let flute_seed = r.u32()?;
    let height = r.f64()?;
    let stood_crown = r.f64()?;
    let joints = Joints {
        apart: r.f64()?,
        year: r.f64()?,
        turn: r.f64()?,
        paired: r.f64()?,
        high: r.f64()?,
    };

    let n_points = r.count(92)?;
    let mut points = Vec::with_capacity(n_points);
    for _ in 0..n_points {
        points.push(CurvePoint {
            centre: r.vec3()?,
            radius: r.f64()?,
            along: r.f64()?,
            normal: r.vec3()?,
            binormal: r.vec3()?,
            sky_visibility: r.f32()?,
        });
    }

    let n_runs = r.count(25)?;
    let mut runs = Vec::with_capacity(n_runs);
    for _ in 0..n_runs {
        let first = r.u32()?;
        let count = r.u32()?;
        let run_flags = r.u8()?;
        let trunk = (run_flags & 1) != 0;
        let root = (run_flags & 2) != 0;
        let parent = r.u32()?;
        let sec = r.u32()?;
        let largest_radius = r.f64()?;
        runs.push(CurveRun {
            first,
            count,
            trunk,
            root,
            aerial: root && run_flags & 4 != 0,
            cut: run_flags & 8 != 0,
            dead: run_flags & 16 != 0,
            fibre: run_flags & 32 != 0,
            parent,
            section: (sec != u32::MAX).then_some(sec),
            largest_radius,
        });
    }

    let n_clusters = r.count(108 + LEVELS * 4)?;
    let mut clusters = Vec::with_capacity(n_clusters);
    for _ in 0..n_clusters {
        let run = r.u32()?;
        let first = r.u32()?;
        let count = r.u32()?;
        let centre = r.vec3()?;
        let reach = r.f64()?;
        let cbounds = r.bounds()?;
        let largest_radius = r.f64()?;
        let smallest_radius = r.f64()?;
        let mut errors = [0.0f32; LEVELS];
        for err in &mut errors {
            *err = r.f32()?;
        }
        clusters.push(CurveCluster {
            run,
            first,
            count,
            centre,
            reach,
            bounds: cbounds,
            largest_radius,
            smallest_radius,
            errors,
        });
    }

    let n_sections = r.count(220)?;
    let mut sections = Vec::with_capacity(n_sections);
    for _ in 0..n_sections {
        let node = r.u32()?;
        let origin = r.vec3()?;
        let axis = r.vec3()?;
        let radial = r.vec3()?;
        let across = r.vec3()?;
        let corners = [[r.f64()?, r.f64()?], [r.f64()?, r.f64()?]];
        let flatness = r.f64()?;
        let packed = r.f64()?;
        let rings = [
            SectionRing {
                reach: r.f64()?,
                rise: r.f64()?,
                scale: r.f64()?,
            },
            SectionRing {
                reach: r.f64()?,
                rise: r.f64()?,
                scale: r.f64()?,
            },
            SectionRing {
                reach: r.f64()?,
                rise: r.f64()?,
                scale: r.f64()?,
            },
        ];
        sections.push(Section {
            node,
            origin,
            axis,
            radial,
            across,
            corners,
            flatness,
            packed,
            rings,
        });
    }

    let n_collars = r.count(20)?;
    let mut collars = Vec::with_capacity(n_collars);
    for _ in 0..n_collars {
        collars.push(TrunkCollar {
            dir_x: r.f32()?,
            dir_z: r.f32()?,
            sharpness: r.f32()?,
            amplitude: r.f32()?,
            rise: r.f32()?,
        });
    }

    let n = r.count(36)?;
    let mut sites = Vec::with_capacity(n);
    let mut previous = 0;
    for _ in 0..n {
        let first = r.u32()?;
        let s = telperion_core::surface::CambialSite {
            first,
            direction: [r.f32()?, r.f32()?, r.f32()?],
            along: r.f32()?,
            span: r.f32()?,
            amplitude: r.f32()?,
            sharpness: r.f32()?,
            fold: r.f32()?,
        };
        if first < previous
            || runs.binary_search_by_key(&first, |run| run.first).is_err()
            || !telperion_core::surface::CambialSite::valid_record(s.packed())
        {
            return Err(RenderError::InvalidInput("invalid cambial site".into()));
        }
        previous = first;
        sites.push(s);
    }
    let n = r.count(telperion_core::surface::Fillet::WORDS * 4)?;
    let mut fillets = Vec::with_capacity(n);
    let invalid = || RenderError::InvalidInput("invalid branch fillet".into());
    for _ in 0..n {
        let mut words = [0; telperion_core::surface::Fillet::WORDS];
        for word in &mut words {
            *word = r.u32()?;
        }
        let f = telperion_core::surface::Fillet::decode(&words).ok_or_else(invalid)?;
        let i = runs
            .binary_search_by_key(&f.first, |run| run.first)
            .map_err(|_| invalid())?;
        let run = &runs[i];
        let child = points
            .get(run.first as usize..run.first.checked_add(run.count).ok_or_else(invalid)? as usize)
            .ok_or_else(invalid)?;
        let invalid_surface_root = run.root
            && !run.aerial
            && runs
                .get(run.parent as usize)
                .is_none_or(|p| p.root || p.section.is_some() || p.count < 2);
        if run.trunk
            || invalid_surface_root
            || run.section.is_some()
            || run.count < 2
            || f.header[0] != child[1].radius as f32
            || f.header[3] != child[0].along as f32
            || f.meridians
                .iter()
                .any(|m| m[0] > child.last().unwrap().along as f32)
            || fillets
                .last()
                .is_some_and(|last: &telperion_core::surface::Fillet| last.first >= f.first)
        {
            return Err(invalid());
        }
        fillets.push(f);
    }
    let (faces, saws) = cuts::read(r, &runs, &points)?;
    let curve = Curve {
        fillets,
        sites,
        faces,
        saws,
        points,
        runs,
        clusters,
        unclustered: None,
        sections,
        collars,
        cambial_fluting,
        spiral_grain,
        furrow_depth,
        bark_relief,
        flute_seed,
        height,
        stood_crown,
        joints,
    };

    let foliage = read_foliage(r)?;
    let organ = match r.u8()? {
        0 => None,
        1 => Some(read_foliage(r)?),
        flag @ (2 | 3) => {
            let mut organ = read_foliage(r)?;
            organ.instances.development = r.items(organ.instances.len())?;
            if flag == 3 {
                organ.instances.scales = r.items(organ.instances.len())?;
            }
            Some(organ)
        }
        flag => {
            return Err(RenderError::InvalidInput(format!(
                "invalid organ flag {flag} in tree mesh wire"
            )));
        }
    };
    if r.remaining() != 0 {
        return Err(RenderError::InvalidInput(
            "trailing bytes in tree mesh wire payload".into(),
        ));
    }

    Ok((
        TreeMesh {
            wood: None,
            curve,
            foliage,
            organ,
            thorns: None,
            bounds,
            motion,
        },
        blade,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{mesh, Family};

    #[test]
    fn refine_hero_uses_grown_summer_with_sub_threshold_twigs() {
        let mut family = Family::default();
        family.age = 60.0;
        let mut session = mesh::GrowthSession::begin(family).unwrap();
        session.grow_to(8.0).unwrap();
        let full = session.drawn(8.0).unwrap();
        assert!(full
            .curve
            .runs
            .iter()
            .any(|run| !run.trunk && run.count >= 2 && run.largest_radius < 0.014));
        let packed = HeroMesh::packed(Arc::new(full)).unwrap();
        let sent = refine_hero(&session, None).unwrap();
        assert_eq!(sent, encode_detail(&packed).unwrap());
        // A pack that brings its detail along brings the very same.
        for full_wood in [false, true] {
            let how = PackedAs {
                full_wood,
                hero: true,
                ..PackedAs::default()
            };
            let year = pack_session(&session, how).unwrap();
            assert!(year.hero.is_some_and(|hero| hero == sent), "{full_wood}");
            let again = refine_hero(&session, year.widths.as_deref());
            assert!(again.unwrap() == sent, "{full_wood}, with what it kept");
        }
    }

    /// A tree with no stout wood yet is drawn from afar with all it has.
    #[test]
    fn a_tree_of_thin_wood_alone_is_packed_with_every_run() {
        let mut thin = Vec::new();
        for &(_, name, ..) in telperion_core::presets::CATALOGUE {
            let preset = telperion_core::presets::Preset::from_id(name).unwrap();
            let mut session = mesh::GrowthSession::begin(preset.parameters()).unwrap();
            for age in [1.0, 2.0, 4.0] {
                session.grow_to(age).unwrap();
                let packed = |clustered| {
                    let mesh = session.drawn_to_pack(age, Detail::FULL, clustered).unwrap();
                    let blade = anatomy(&mesh.foliage.element).unwrap();
                    let crowns = Crowns::of(&mesh, false, &GroupWidths::default()).unwrap();
                    let tree = PackedTree::grouped(&mesh, blade, false, &crowns).unwrap();
                    let bytes = encode_packed_tree(&tree, &mesh.foliage.element).unwrap();
                    (mesh.curve.runs, bytes)
                };
                let ((runs, all), (_, some)) = (packed(0.0), packed(WOOD_CURVE_MIN_RADIUS));
                let radii = || runs.iter().map(|r| r.largest_radius);
                let widest = radii().fold(0.0, f64::max);
                if widest < WOOD_CURVE_MIN_RADIUS && radii().any(|r| r < widest) {
                    thin.push((name, age));
                }
                assert!(all == some, "{name} at {age}");
            }
        }
        println!("{thin:?}");
        assert!(!thin.is_empty(), "none had several runs, all of them thin");
    }

    #[test]
    fn tree_mesh_wire_round_trips_coarse_and_full_drawn_trees() {
        let mut family = Family::default();
        family.age = 8.0;
        let full = mesh::drawn(&family).expect("full drawn");
        let coarse = mesh::drawn_with_detail(
            &family,
            Detail {
                min_wood_radius: 0.014,
                foliage_prefix: 0.30,
            },
        )
        .expect("coarse drawn");

        let mut cut = full.clone();
        cut.curve
            .runs
            .iter_mut()
            .step_by(3)
            .for_each(|r| r.cut = true);

        for original in [&full, &coarse, &cut] {
            let bytes = encode_tree_mesh(original).expect("encode");
            let (decoded, blade) = decode_tree_mesh(&bytes).expect("decode");
            assert_eq!(blade, anatomy(&original.foliage.element).unwrap());
            assert_eq!(decoded.bounds, original.bounds);
            assert_eq!(decoded.motion, original.motion);
            assert_eq!(decoded.curve, original.curve);
            assert_eq!(
                decoded.foliage.element.positions,
                original.foliage.element.positions
            );
            assert_eq!(
                decoded.foliage.element.indices,
                original.foliage.element.indices
            );
            assert_eq!(
                decoded.foliage.element.coords,
                original.foliage.element.coords
            );
            assert_eq!(
                decoded.foliage.element.levels,
                original.foliage.element.levels
            );
            assert_eq!(
                decoded.foliage.element.anatomy,
                original.foliage.element.anatomy
            );
            assert_eq!(
                decoded.foliage.instances.reference,
                original.foliage.instances.reference
            );
            assert_eq!(
                decoded.foliage.instances.leaves,
                original.foliage.instances.leaves
            );
            assert_eq!(
                decoded.foliage.instances.source_prefix,
                original.foliage.instances.source_prefix
            );
            assert_eq!(decoded.organ.is_some(), original.organ.is_some());
        }
    }

    #[test]
    fn every_species_leaf_arrives_whole() {
        for &(_, name, ..) in telperion_core::presets::CATALOGUE {
            let preset = telperion_core::presets::Preset::from_id(name).unwrap();
            let mut family = preset.parameters();
            family.age = 6.;
            let sent = mesh::drawn(&family).unwrap().foliage.element;
            let mut w = Writer::new(0);
            write_element(&mut w, &sent).unwrap();
            let read = read_element(&mut Reader::new(&w.out)).unwrap();
            macro_rules! same {
                ($($field:ident),*) => {$(
                    assert_eq!(read.$field, sent.$field, "{name} lost {}", stringify!($field));
                )*};
            }
            same!(section_roundness, stalk, positions, indices, coords);
            same!(level_indices, levels, anatomy);
            assert_eq!(read, sent, "{name} lost a field not named above");
            let without = Element {
                anatomy: None,
                ..sent
            };
            let mut bare = Writer::new(0);
            write_element(&mut bare, &without).unwrap();
            println!("{name}: {} bytes of anatomy", w.out.len() - bare.out.len());
        }
    }

    #[test]
    fn a_leaf_of_less_than_one_blade_is_refused() {
        let mut element = mesh::drawn(&Family::default()).unwrap().foliage.element;
        for (blades, taken) in [(1., true), (137.5, true), (0.9, false), (f32::NAN, false)] {
            element.anatomy.as_mut().unwrap().blades = blades;
            let mut w = Writer::new(0);
            write_element(&mut w, &element).unwrap();
            let read = read_element(&mut Reader::new(&w.out));
            assert_eq!(read.is_ok_and(|e| e == element), taken, "{blades}");
        }
    }

    #[test]
    fn tree_mesh_wire_rejects_bad_headers_and_truncation() {
        assert!(decode_tree_mesh(b"NOPE").is_err());
        let mut family = Family::default();
        family.age = 5.0;
        let built = mesh::drawn(&family).expect("drawn");
        let bytes = encode_tree_mesh(&built).expect("encode");
        assert!(decode_tree_mesh(&bytes[..bytes.len() - 1]).is_err());
        let mut extra = bytes.clone();
        extra.push(0);
        assert!(decode_tree_mesh(&extra).is_err());
        let mut short = built.clone();
        short.foliage.element.coords.pop();
        assert!(decode_tree_mesh(&encode_tree_mesh(&short).unwrap()).is_err());
    }

    #[test]
    fn tree_mesh_wire_preserves_localized_bough_sites() {
        let mut f = telperion_core::presets::Preset::OregonWhiteOak.parameters();
        f.age = 30.;
        f.traits.wood.storage_focus = 0.9;
        f.traits.wood.storage_parenchyma = 11.5;
        let built = mesh::drawn(&f).unwrap();
        assert!(!built.curve.sites.is_empty());
        let (decoded, _) = decode_tree_mesh(&encode_tree_mesh(&built).unwrap()).unwrap();
        assert_eq!(decoded.curve.sites, built.curve.sites);
        f.surface.cambial_fluting = 0.8;
        let active = mesh::drawn(&f).unwrap();
        let (decoded, _) = decode_tree_mesh(&encode_tree_mesh(&active).unwrap()).unwrap();
        assert_eq!(decoded.curve.sites, active.curve.sites);
        assert!(!active.curve.fillets.is_empty());
        assert_eq!(decoded.curve.fillets, active.curve.fillets);
        assert!(active.curve.sites.iter().any(|s| s.strand()));
        // Changing socket clearance may change the runs' radius ranking.
        // Compare each patch at its actual bearer endpoint, not its offset.
        let patches = |c: &telperion_core::surface::Curve| {
            let mut rows: Vec<_> = c
                .sites
                .iter()
                .filter(|s| !s.strand())
                .map(|s| {
                    let run = &c.runs[c.runs.binary_search_by_key(&s.first, |r| r.first).unwrap()];
                    let end = c.run_points(run).last().unwrap().centre;
                    (
                        [end.x.to_bits(), end.y.to_bits(), end.z.to_bits()],
                        s.packed().map(f32::to_bits),
                    )
                })
                .collect();
            rows.sort_unstable();
            rows
        };
        assert_eq!(patches(&active.curve), patches(&built.curve));
    }

    #[test]
    fn tree_mesh_wire_round_trips_a_palms_leaf_bases() {
        let mut family = telperion_core::presets::Preset::DatePalm.parameters();
        family.age = 12.;
        let built = mesh::drawn(&family).unwrap();
        assert!(!built.curve.sections.is_empty());
        let (decoded, _) = decode_tree_mesh(&encode_tree_mesh(&built).unwrap()).unwrap();
        assert_eq!(decoded.curve.sections, built.curve.sections);
    }

    #[test]
    fn tree_mesh_wire_round_trips_trunk_buttress_collars() {
        let mut family = telperion_core::presets::Preset::OregonWhiteOak.parameters();
        family.age = 20.0;
        let built = mesh::drawn(&family).expect("drawn oak");
        assert!(
            !built.curve.collars.is_empty(),
            "oak must carry trunk buttress collars"
        );
        let bytes = encode_tree_mesh(&built).expect("encode");
        let (decoded, _) = decode_tree_mesh(&bytes).expect("decode");
        assert_eq!(decoded.curve.collars, built.curve.collars);
    }
}
