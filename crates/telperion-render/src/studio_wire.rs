//! Compact binary wire codecs for Studio Web Worker hand-off (`STP1` tree
//! packets and `WPK1` synchronous wood-pick snapshots).
//!
//! Validates every length, dimension, and numeric bound against the remaining
//! input bytes so malformed worker messages return `RenderError::InvalidInput`
//! without panicking or over-allocating.

use telperion_core::{
    mesh::{TreeMesh, WoodPickPiece, WoodPickSnapshot},
    wind::WindSolver,
};

use crate::{
    device::{RenderError, Result},
    forest::wire::{decode_tree_mesh, stream_tree_mesh, tree_mesh_bytes, Take},
    mass,
    material_atlas::Anatomy,
    submit::crown_of,
};

const STUDIO_MAGIC: &[u8; 4] = b"STP1";
const STUDIO_VERSION: u32 = 2;
const PICK_MAGIC: &[u8; 4] = b"WPK1";
const PICK_VERSION: u32 = 1;
const PICK_PIECE_BYTES: usize = 156;

/// Decoded Studio growth/build packet ready for fast main-thread GPU upload.
pub(crate) struct StudioPacket {
    pub(crate) mesh: TreeMesh,
    pub(crate) blade: Anatomy,
    pub(crate) colouring: f64,
    pub(crate) foliage_masses: Option<Vec<f32>>,
    pub(crate) organ_masses: Option<Vec<f32>>,
    pub(crate) foliage_limbs: Option<Vec<u32>>,
    pub(crate) organ_limbs: Option<Vec<u32>>,
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self
            .pos
            .checked_add(n)
            .ok_or_else(|| RenderError::InvalidInput("studio wire offset overflow".into()))?;
        if end > self.bytes.len() {
            return Err(RenderError::InvalidInput(
                "truncated studio wire payload".into(),
            ));
        }
        let slice = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn u32(&mut self) -> Result<u32> {
        let b: [u8; 4] = self.take(4)?.try_into().expect("4 bytes");
        Ok(u32::from_le_bytes(b))
    }

    fn f64(&mut self) -> Result<f64> {
        let b: [u8; 8] = self.take(8)?.try_into().expect("8 bytes");
        Ok(f64::from_le_bytes(b))
    }

    fn finite_f64(&mut self) -> Result<f64> {
        let v = self.f64()?;
        if !v.is_finite() {
            return Err(RenderError::InvalidInput(
                "non-finite value in studio wire payload".into(),
            ));
        }
        Ok(v)
    }

    fn vec3(&mut self) -> Result<[f64; 3]> {
        Ok([self.finite_f64()?, self.finite_f64()?, self.finite_f64()?])
    }

    fn count(&mut self, item_bytes: usize) -> Result<usize> {
        let n = self.u32()? as usize;
        let needed = n
            .checked_mul(item_bytes)
            .ok_or_else(|| RenderError::InvalidInput("studio wire count overflow".into()))?;
        if needed > self.remaining() {
            return Err(RenderError::InvalidInput(
                "studio wire count exceeds payload".into(),
            ));
        }
        Ok(n)
    }
}

fn write_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_f64(out: &mut Vec<u8>, v: f64) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn write_vec3(out: &mut Vec<u8>, v: [f64; 3]) {
    write_f64(out, v[0]);
    write_f64(out, v[1]);
    write_f64(out, v[2]);
}

fn write_len(out: &mut Vec<u8>, n: usize) -> Result<()> {
    let len = u32::try_from(n)
        .map_err(|_| RenderError::InvalidInput("studio wire vector exceeds u32::MAX".into()))?;
    write_u32(out, len);
    Ok(())
}

fn write_opt<T: bytemuck::NoUninit>(take: &mut Take<'_>, data: Option<&[T]>) -> Result<()> {
    let mut head = vec![u8::from(data.is_some())];
    if let Some(items) = data {
        write_len(&mut head, items.len())?;
    }
    take(&head);
    data.map(|items| take(bytemuck::cast_slice(items)));
    Ok(())
}

const MAX_MASS_LEN: usize = mass::HEADER + mass::CELLS * mass::CELLS * mass::CELLS;

fn read_opt_masses(r: &mut Reader<'_>) -> Result<Option<Vec<f32>>> {
    match r.u8()? {
        0 => Ok(None),
        1 => {
            let n = r.count(4)?;
            if n < mass::HEADER || n > MAX_MASS_LEN {
                return Err(RenderError::InvalidInput(
                    "studio wire mass grid length out of range".into(),
                ));
            }
            let bytes = r.take(n * 4)?;
            let mut vals = Vec::with_capacity(n);
            for chunk in bytes.chunks_exact(4) {
                let v = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
                if !v.is_finite() {
                    return Err(RenderError::InvalidInput(
                        "non-finite value in studio wire mass grid".into(),
                    ));
                }
                vals.push(v);
            }
            let cells = n - mass::HEADER;
            let edge = vals[3];
            let nx = vals[4];
            let ny = vals[5];
            let nz = vals[6];
            if cells == 0 {
                if nx != 0.0 || ny != 0.0 || nz != 0.0 {
                    return Err(RenderError::InvalidInput(
                        "studio wire empty mass grid has non-zero dimensions".into(),
                    ));
                }
            } else {
                if edge <= 0.0 {
                    return Err(RenderError::InvalidInput(
                        "studio wire non-empty mass grid requires positive cell edge".into(),
                    ));
                }
                let valid_dim = |d: f32| d >= 1.0 && d <= mass::CELLS as f32 && d.fract() == 0.0;
                if !valid_dim(nx) || !valid_dim(ny) || !valid_dim(nz) {
                    return Err(RenderError::InvalidInput(
                        "studio wire mass grid dimensions out of range".into(),
                    ));
                }
                let expected = (nx as usize)
                    .checked_mul(ny as usize)
                    .and_then(|v| v.checked_mul(nz as usize));
                if expected != Some(cells) {
                    return Err(RenderError::InvalidInput(
                        "studio wire mass grid length mismatch".into(),
                    ));
                }
            }
            Ok(Some(vals))
        }
        flag => Err(RenderError::InvalidInput(format!(
            "invalid studio wire mass flag {flag}"
        ))),
    }
}

fn vec3_finite(v: telperion_core::math::Vec3) -> bool {
    v.x.is_finite() && v.y.is_finite() && v.z.is_finite()
}

fn bounds_valid(b: telperion_core::surface::Bounds) -> bool {
    vec3_finite(b.min)
        && vec3_finite(b.max)
        && b.min.x <= b.max.x
        && b.min.y <= b.max.y
        && b.min.z <= b.max.z
}

fn validate_foliage(f: &telperion_core::mesh::Foliage) -> Result<()> {
    let e = &f.element;
    if !e.section_roundness.is_finite() || !e.stalk.is_finite() || e.stalk < 0.0 {
        return Err(RenderError::InvalidInput(
            "invalid element scalars in studio packet".into(),
        ));
    }
    if !e.coords.is_empty() && e.coords.len() != e.positions.len() * 2 {
        return Err(RenderError::InvalidInput(
            "element coords length mismatch in studio packet".into(),
        ));
    }
    if !e.positions.iter().all(|&p| vec3_finite(p)) || !e.coords.iter().all(|c| c.is_finite()) {
        return Err(RenderError::InvalidInput(
            "non-finite element geometry in studio packet".into(),
        ));
    }
    let inst = &f.instances;
    if !vec3_finite(inst.reference.min)
        || !vec3_finite(inst.reference.extent)
        || !inst.source_prefix.is_finite()
    {
        return Err(RenderError::InvalidInput(
            "non-finite foliage reference in studio packet".into(),
        ));
    }
    Ok(())
}

fn validate_decoded_mesh(mesh: &TreeMesh, blade: &Anatomy) -> Result<()> {
    if !blade.span.iter().all(|v| v.is_finite()) || !blade.outline.iter().all(|v| v.is_finite()) {
        return Err(RenderError::InvalidInput(
            "non-finite leaf anatomy in studio packet".into(),
        ));
    }
    if !bounds_valid(mesh.bounds) {
        return Err(RenderError::InvalidInput(
            "invalid tree bounds in studio packet".into(),
        ));
    }
    let m = mesh.motion;
    if ![
        m.height,
        m.trunk_compliance,
        m.trunk_freq,
        m.branch_compliance,
        m.branch_freq,
        m.flutter_amp,
        m.flex_radius,
        m.gust_wavelength,
    ]
    .iter()
    .all(|v| v.is_finite())
        || m.branch_freq <= 0.0
    {
        return Err(RenderError::InvalidInput(
            "invalid motion rig in studio packet".into(),
        ));
    }
    let c = &mesh.curve;
    if !c.cambial_fluting.is_finite()
        || !(0.0..=1.0).contains(&c.cambial_fluting)
        || !c.spiral_grain.is_finite()
        || !(-1.0..=1.0).contains(&c.spiral_grain)
        || !c.furrow_depth.is_finite()
        || !c.height.is_finite()
    {
        return Err(RenderError::InvalidInput(
            "non-finite curve scalars in studio packet".into(),
        ));
    }
    for p in &c.points {
        if !vec3_finite(p.centre)
            || !p.radius.is_finite()
            || p.radius < 0.0
            || !p.along.is_finite()
            || !vec3_finite(p.normal)
            || !vec3_finite(p.binormal)
            || !p.sky_visibility.is_finite()
        {
            return Err(RenderError::InvalidInput(
                "invalid curve point in studio packet".into(),
            ));
        }
    }
    let n_points = c.points.len();
    let n_runs = c.runs.len();
    let n_sections = c.sections.len();
    for run in &c.runs {
        let end = (run.first as usize).checked_add(run.count as usize);
        if end.is_none_or(|e| e > n_points)
            || !run.largest_radius.is_finite()
            || run.largest_radius < 0.0
        {
            return Err(RenderError::InvalidInput(
                "curve run out of bounds in studio packet".into(),
            ));
        }
        if let Some(sec) = run.section {
            if (sec as usize) >= n_sections {
                return Err(RenderError::InvalidInput(
                    "curve run section index out of bounds".into(),
                ));
            }
        }
    }
    for cl in &c.clusters {
        let end = (cl.first as usize).checked_add(cl.count as usize);
        if cl.count == 0
            || (cl.run as usize) >= n_runs
            || end.is_none_or(|e| e > n_points)
            || !vec3_finite(cl.centre)
            || !cl.reach.is_finite()
            || cl.reach < 0.0
            || !bounds_valid(cl.bounds)
            || !cl.largest_radius.is_finite()
            || !cl.smallest_radius.is_finite()
            || !cl.errors.iter().all(|e| e.is_finite())
        {
            return Err(RenderError::InvalidInput(
                "invalid curve cluster in studio packet".into(),
            ));
        }
    }
    for sec in &c.sections {
        if !vec3_finite(sec.origin)
            || !vec3_finite(sec.axis)
            || !vec3_finite(sec.radial)
            || !vec3_finite(sec.across)
            || !sec.flatness.is_finite()
            || !sec.corners.iter().flatten().all(|v| v.is_finite())
            || !sec
                .rings
                .iter()
                .all(|r| r.reach.is_finite() && r.rise.is_finite() && r.scale.is_finite())
        {
            return Err(RenderError::InvalidInput(
                "non-finite curve section in studio packet".into(),
            ));
        }
    }
    for col in &c.collars {
        if ![col.dir_x, col.dir_z, col.sharpness, col.amplitude, col.rise]
            .iter()
            .all(|v| v.is_finite())
        {
            return Err(RenderError::InvalidInput(
                "non-finite trunk collar in studio packet".into(),
            ));
        }
    }
    validate_foliage(&mesh.foliage)?;
    if let Some(organ) = &mesh.organ {
        validate_foliage(organ)?;
    }
    Ok(())
}

fn read_opt_limbs(r: &mut Reader<'_>, expected_len: usize) -> Result<Option<Vec<u32>>> {
    match r.u8()? {
        0 => Ok(None),
        1 => {
            let n = r.count(4)?;
            if n != expected_len {
                return Err(RenderError::InvalidInput(
                    "studio wire limb map length mismatch".into(),
                ));
            }
            let bytes = r.take(n * 4)?;
            let mut vals = Vec::with_capacity(n);
            for chunk in bytes.chunks_exact(4) {
                vals.push(u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
            }
            Ok(Some(vals))
        }
        flag => Err(RenderError::InvalidInput(format!(
            "invalid studio wire limb flag {flag}"
        ))),
    }
}

/// A grown `TreeMesh` as a packet, with its mass grids and (when
/// `include_wind_maps` is true) wind leaf-to-limb maps worked out. The tree's
/// own bytes are made as they are taken: beside a large tree there is no room
/// for them.
pub(crate) struct Packer<'m> {
    mesh: &'m TreeMesh,
    mesh_bytes: usize,
    colouring: f64,
    masses: [Option<Vec<f32>>; 2],
    limbs: [Option<Vec<u32>>; 2],
}

impl<'m> Packer<'m> {
    pub(crate) fn new(mesh: &'m TreeMesh, colouring: f64, include_wind_maps: bool) -> Result<Self> {
        if !colouring.is_finite() || !(-1.0..=1.0).contains(&colouring) {
            return Err(RenderError::InvalidInput(
                "studio packet colouring must be finite in -1..=1".into(),
            ));
        }
        let masses = [Some(&mesh.foliage), mesh.organ.as_ref()].map(|crown| {
            crown
                .filter(|f| !f.instances.is_empty() && !f.element.levels.is_empty())
                .map(|f| mass::grid(&f.instances, crown_of(f)))
        });
        let limbs = if include_wind_maps {
            let mut solver = WindSolver::waking();
            solver.set_tree(
                &mesh.curve,
                mesh.motion,
                mesh.bounds,
                Some(&mesh.foliage.instances),
                mesh.organ.as_ref().map(|o| &o.instances),
            );
            solver.take_lazy_maps().into()
        } else {
            [None, None]
        };
        Ok(Self {
            mesh,
            mesh_bytes: tree_mesh_bytes(mesh)?,
            colouring,
            masses,
            limbs,
        })
    }

    /// How many bytes `write` hands out.
    pub(crate) fn bytes(&self) -> usize {
        let masses = self.masses.iter().flatten().map(Vec::len);
        let limbs = self.limbs.iter().flatten().map(Vec::len);
        let arrays: usize = masses.chain(limbs).map(|n| 4 + 4 * n).sum();
        20 + self.mesh_bytes + 4 + arrays
    }

    /// Hands the packet to `take`, the tree in pieces.
    pub(crate) fn write(&self, take: &mut Take<'_>) -> Result<()> {
        let mut head = STUDIO_MAGIC.to_vec();
        write_u32(&mut head, STUDIO_VERSION);
        write_f64(&mut head, self.colouring);
        write_len(&mut head, self.mesh_bytes)?;
        take(&head);
        stream_tree_mesh(self.mesh, take)?;
        for grid in &self.masses {
            write_opt(take, grid.as_deref())?;
        }
        for map in &self.limbs {
            write_opt(take, map.as_deref())?;
        }
        Ok(())
    }
}

/// The whole packet in this memory, for a test to read.
#[cfg(test)]
pub(crate) fn encode_studio_packet(
    mesh: &TreeMesh,
    colouring: f64,
    include_wind_maps: bool,
) -> Result<Vec<u8>> {
    let packer = Packer::new(mesh, colouring, include_wind_maps)?;
    let mut out = Vec::new();
    packer.write(&mut |piece| {
        assert!(piece.len() <= crate::forest::wire::PIECE || out.len() >= packer.mesh_bytes);
        out.extend_from_slice(piece);
    })?;
    assert_eq!(out.len(), packer.bytes());
    Ok(out)
}

/// Decodes and validates a `StudioPacket` produced by `encode_studio_packet`.
pub(crate) fn decode_studio_packet(bytes: &[u8]) -> Result<StudioPacket> {
    let mut r = Reader::new(bytes);
    if r.take(4)? != STUDIO_MAGIC {
        return Err(RenderError::InvalidInput(
            "studio packet wire header mismatch".into(),
        ));
    }
    let version = r.u32()?;
    if version != STUDIO_VERSION {
        return Err(RenderError::InvalidInput(format!(
            "unsupported studio packet wire version {version}"
        )));
    }
    let colouring = r.f64()?;
    if !colouring.is_finite() || !(-1.0..=1.0).contains(&colouring) {
        return Err(RenderError::InvalidInput(
            "studio packet colouring out of range".into(),
        ));
    }
    let mesh_len = r.count(1)?;
    let mesh_slice = r.take(mesh_len)?;
    let (mesh, blade) = decode_tree_mesh(mesh_slice)?;
    validate_decoded_mesh(&mesh, &blade)?;

    let foliage_masses = read_opt_masses(&mut r)?;
    let organ_masses = read_opt_masses(&mut r)?;
    if organ_masses.is_some() && mesh.organ.is_none() {
        return Err(RenderError::InvalidInput(
            "studio packet has organ masses without organ foliage".into(),
        ));
    }
    let foliage_limbs = read_opt_limbs(&mut r, mesh.foliage.instances.len())?;
    let organ_len = mesh.organ.as_ref().map_or(0, |o| o.instances.len());
    let organ_limbs = read_opt_limbs(&mut r, organ_len)?;
    if organ_limbs.is_some() && mesh.organ.is_none() {
        return Err(RenderError::InvalidInput(
            "studio packet has organ limb map without organ foliage".into(),
        ));
    }
    if r.remaining() != 0 {
        return Err(RenderError::InvalidInput(
            "trailing bytes in studio packet wire payload".into(),
        ));
    }
    Ok(StudioPacket {
        mesh,
        blade,
        colouring,
        foliage_masses,
        organ_masses,
        foliage_limbs,
        organ_limbs,
    })
}

/// Encodes a `WoodPickSnapshot` into `WPK1` bytes for synchronous pruning picks.
pub(crate) fn encode_wood_pick(snapshot: &WoodPickSnapshot) -> Result<Vec<u8>> {
    let pieces = snapshot.pieces();
    let mut out = Vec::with_capacity(12 + pieces.len() * PICK_PIECE_BYTES);
    out.extend_from_slice(PICK_MAGIC);
    write_u32(&mut out, PICK_VERSION);
    write_len(&mut out, pieces.len())?;
    for p in pieces {
        write_vec3(&mut out, p.a);
        write_vec3(&mut out, p.b);
        write_f64(&mut out, p.radius);
        write_u32(&mut out, p.segment);
        write_f64(&mut out, p.from);
        write_f64(&mut out, p.to);
        write_vec3(&mut out, p.pose_base);
        write_vec3(&mut out, p.pose_tip);
        write_vec3(&mut out, p.rest_axis);
        write_f64(&mut out, p.structural_radius);
    }
    Ok(out)
}

/// Decodes and validates a `WPK1` wood-pick snapshot.
pub(crate) fn decode_wood_pick(bytes: &[u8]) -> Result<WoodPickSnapshot> {
    let mut r = Reader::new(bytes);
    if r.take(4)? != PICK_MAGIC {
        return Err(RenderError::InvalidInput(
            "wood pick wire header mismatch".into(),
        ));
    }
    let version = r.u32()?;
    if version != PICK_VERSION {
        return Err(RenderError::InvalidInput(format!(
            "unsupported wood pick wire version {version}"
        )));
    }
    let count = r.count(PICK_PIECE_BYTES)?;
    let mut pieces = Vec::with_capacity(count);
    for _ in 0..count {
        let a = r.vec3()?;
        let b = r.vec3()?;
        let radius = r.finite_f64()?;
        let segment = r.u32()?;
        let from = r.finite_f64()?;
        let to = r.finite_f64()?;
        let pose_base = r.vec3()?;
        let pose_tip = r.vec3()?;
        let rest_axis = r.vec3()?;
        let structural_radius = r.finite_f64()?;
        if radius < 0.0 || structural_radius < 0.0 || from < 0.0 || to > 1.0 || from > to {
            return Err(RenderError::InvalidInput(
                "wood pick piece bounds out of range".into(),
            ));
        }
        pieces.push(WoodPickPiece {
            a,
            b,
            radius,
            segment,
            from,
            to,
            pose_base,
            pose_tip,
            rest_axis,
            structural_radius,
        });
    }
    if r.remaining() != 0 {
        return Err(RenderError::InvalidInput(
            "trailing bytes in wood pick wire payload".into(),
        ));
    }
    Ok(WoodPickSnapshot::from_pieces(pieces))
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{mesh, mesh::GrowthSession, Family};

    #[test]
    fn studio_packet_round_trips_with_and_without_wind_maps() {
        let mut family = Family::default();
        family.age = 12.0;
        let built = mesh::drawn(&family).expect("tree drawn");

        for wind_maps in [false, true] {
            let bytes = encode_studio_packet(&built, 0.75, wind_maps).expect("encode");
            let decoded = decode_studio_packet(&bytes).expect("decode");
            assert_eq!(decoded.colouring, 0.75);
            assert_eq!(
                decoded.blade.geometry,
                crate::material_atlas::anatomy(&built.foliage.element)
                    .unwrap()
                    .geometry
            );
            assert_eq!(decoded.mesh.bounds, built.bounds);
            assert_eq!(decoded.mesh.curve.points.len(), built.curve.points.len());
            assert_eq!(
                decoded.mesh.foliage.instances.len(),
                built.foliage.instances.len()
            );
            assert!(decoded.foliage_masses.is_some());
            assert!(decoded.organ_masses.is_none());
            assert!(decoded.organ_limbs.is_none());
            assert_eq!(decoded.foliage_limbs.is_some(), wind_maps);
            if let Some(limbs) = &decoded.foliage_limbs {
                assert_eq!(limbs.len(), built.foliage.instances.len());
            }
        }
    }

    #[test]
    fn studio_packet_rejects_malformed_inputs() {
        let mut family = Family::default();
        family.age = 8.0;
        let built = mesh::drawn(&family).expect("tree drawn");
        let valid = encode_studio_packet(&built, 1.0, true).expect("encode");

        assert!(decode_studio_packet(b"BAD!").is_err());
        assert!(decode_studio_packet(&valid[..valid.len() - 1]).is_err());

        let mut trailing = valid.clone();
        trailing.push(0);
        assert!(decode_studio_packet(&trailing).is_err());

        let mut bad_ver = valid.clone();
        bad_ver[4..8].copy_from_slice(&99u32.to_le_bytes());
        assert!(decode_studio_packet(&bad_ver).is_err());

        let mut bad_col = valid.clone();
        bad_col[8..16].copy_from_slice(&f64::NAN.to_le_bytes());
        assert!(decode_studio_packet(&bad_col).is_err());

        // Non-finite anatomy float inside nested TMW1 payload must be rejected.
        // Header: 4 (magic) + 4 (ver) + 8 (colouring) + 4 (mesh_len) + 4 (TMW1) + 4 (ver) = 28.
        let mut bad_anatomy = valid.clone();
        bad_anatomy[28..32].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(decode_studio_packet(&bad_anatomy).is_err());

        // Invalid cluster run index inside nested TMW1 must be rejected before GPU packing.
        let mut bad_cluster_mesh = built.clone();
        bad_cluster_mesh.curve.clusters[0].run = u32::MAX;
        let mut limp = built.clone();
        limp.motion.branch_freq = 0.0;
        let limp = encode_studio_packet(&limp, 1.0, false).expect("encode");
        assert!(decode_studio_packet(&limp).is_err());

        let bad_cluster_pkt = encode_studio_packet(&bad_cluster_mesh, 1.0, false).expect("encode");
        assert!(decode_studio_packet(&bad_cluster_pkt).is_err());

        // Empty cluster span (count = 0) must be rejected before Curve::demand underflows.
        let mut empty_cluster_mesh = built.clone();
        empty_cluster_mesh.curve.clusters[0].count = 0;
        let empty_cluster_pkt =
            encode_studio_packet(&empty_cluster_mesh, 1.0, false).expect("encode");
        assert!(decode_studio_packet(&empty_cluster_pkt).is_err());

        // Short element coords array must be rejected before BandShares::of indexes out of bounds.
        let mut short_coords_mesh = built.clone();
        let blade = crate::material_atlas::anatomy(&built.foliage.element).expect("anatomy");
        if short_coords_mesh.foliage.element.coords.len() > 2 {
            short_coords_mesh.foliage.element.coords.truncate(2);
            assert!(validate_decoded_mesh(&short_coords_mesh, &blade).is_err());
        }

        // Invalid run point range inside nested TMW1 must be rejected.
        let mut bad_run_mesh = built.clone();
        bad_run_mesh.curve.runs[0].count = u32::MAX;
        let bad_run_pkt = encode_studio_packet(&bad_run_mesh, 1.0, false).expect("encode");
        assert!(decode_studio_packet(&bad_run_pkt).is_err());

        // Non-empty mass grid with zero cell edge must be rejected.
        let mesh_len = u32::from_le_bytes(valid[16..20].try_into().unwrap()) as usize;
        let mass_flag_pos = 20 + mesh_len;
        assert_eq!(valid[mass_flag_pos], 1);
        let mut zero_edge = valid.clone();
        let edge_pos = mass_flag_pos + 1 + 4 + 3 * 4;
        zero_edge[edge_pos..edge_pos + 4].copy_from_slice(&0.0f32.to_le_bytes());
        assert!(decode_studio_packet(&zero_edge).is_err());

        // Mass grid claiming more than HEADER + CELLS^3 entries must be rejected before allocation.
        let mut huge_mass = valid[..mass_flag_pos + 1].to_vec();
        let bad_count = (MAX_MASS_LEN + 1) as u32;
        huge_mass.extend_from_slice(&bad_count.to_le_bytes());
        huge_mass.resize(huge_mass.len() + (bad_count as usize) * 4, 0);
        assert!(decode_studio_packet(&huge_mass).is_err());
    }

    #[test]
    fn wood_pick_snapshot_matches_live_session_pick() {
        let mut family = Family::default();
        family.age = 10.0;
        let mut session = GrowthSession::begin(family).expect("begin");
        session.grow_to(10.0).expect("grow");
        let snap = session.pick_snapshot().expect("snapshot");
        let bytes = encode_wood_pick(&snap).expect("encode pick");
        let decoded = decode_wood_pick(&bytes).expect("decode pick");

        let origin = [0.0, 1.0, 4.0];
        let ray = [0.0, 0.0, -1.0];
        let live_hit = session.pick_wood(origin, ray, 0.05).expect("live pick");
        let snap_hit = decoded.pick_wood(origin, ray, 0.05).expect("snap pick");
        assert!(live_hit.is_some(), "ray through trunk should hit");
        assert_eq!(live_hit, snap_hit);

        assert!(decode_wood_pick(b"NOPE").is_err());
        assert!(decode_wood_pick(&bytes[..bytes.len() - 1]).is_err());
        let mut extra = bytes;
        extra.push(1);
        assert!(decode_wood_pick(&extra).is_err());
    }
}
