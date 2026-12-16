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
    forest::wire::{decode_tree_mesh, encode_tree_mesh},
    mass,
    material_atlas::Anatomy,
    submit::crown_of,
};

const STUDIO_MAGIC: &[u8; 4] = b"STP1";
const STUDIO_VERSION: u32 = 1;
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

fn write_opt_f32s(out: &mut Vec<u8>, data: Option<&[f32]>) -> Result<()> {
    match data {
        None => out.push(0),
        Some(slice) => {
            out.push(1);
            write_len(out, slice.len())?;
            out.extend_from_slice(bytemuck::cast_slice(slice));
        }
    }
    Ok(())
}

fn write_opt_u32s(out: &mut Vec<u8>, data: Option<&[u32]>) -> Result<()> {
    match data {
        None => out.push(0),
        Some(slice) => {
            out.push(1);
            write_len(out, slice.len())?;
            out.extend_from_slice(bytemuck::cast_slice(slice));
        }
    }
    Ok(())
}

fn read_opt_masses(r: &mut Reader<'_>) -> Result<Option<Vec<f32>>> {
    match r.u8()? {
        0 => Ok(None),
        1 => {
            let n = r.count(4)?;
            if n < mass::HEADER {
                return Err(RenderError::InvalidInput(
                    "studio wire mass grid shorter than header".into(),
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
                let valid_dim = |d: f32| {
                    d >= 1.0 && d <= mass::CELLS as f32 && d.fract() == 0.0
                };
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

/// Encodes a grown `TreeMesh` plus off-thread precomputed mass grids and
/// (when `include_wind_maps` is true) wind leaf-to-limb maps.
pub(crate) fn encode_studio_packet(
    mesh: &TreeMesh,
    colouring: f64,
    include_wind_maps: bool,
) -> Result<Vec<u8>> {
    if !colouring.is_finite() || !(0.0..=1.0).contains(&colouring) {
        return Err(RenderError::InvalidInput(
            "studio packet colouring must be finite in 0..=1".into(),
        ));
    }
    let mesh_bytes = encode_tree_mesh(mesh)?;
    let foliage_masses = (!mesh.foliage.instances.is_empty() && !mesh.foliage.element.levels.is_empty())
        .then(|| mass::grid(&mesh.foliage.instances, crown_of(&mesh.foliage)));
    let organ_masses = mesh.organ.as_ref().and_then(|o| {
        (!o.instances.is_empty() && !o.element.levels.is_empty())
            .then(|| mass::grid(&o.instances, crown_of(o)))
    });
    let (foliage_limbs, organ_limbs) = if include_wind_maps {
        let mut solver = WindSolver::default();
        solver.set_tree(
            &mesh.curve,
            mesh.motion,
            mesh.bounds,
            Some(&mesh.foliage.instances),
            mesh.organ.as_ref().map(|o| &o.instances),
        );
        solver.take_lazy_maps()
    } else {
        (None, None)
    };

    let extra = foliage_masses.as_ref().map_or(0, |v| v.len() * 4)
        + organ_masses.as_ref().map_or(0, |v| v.len() * 4)
        + foliage_limbs.as_ref().map_or(0, |v| v.len() * 4)
        + organ_limbs.as_ref().map_or(0, |v| v.len() * 4);
    let mut out = Vec::with_capacity(32 + mesh_bytes.len() + extra);
    out.extend_from_slice(STUDIO_MAGIC);
    write_u32(&mut out, STUDIO_VERSION);
    write_f64(&mut out, colouring);
    write_len(&mut out, mesh_bytes.len())?;
    out.extend_from_slice(&mesh_bytes);
    write_opt_f32s(&mut out, foliage_masses.as_deref())?;
    write_opt_f32s(&mut out, organ_masses.as_deref())?;
    write_opt_u32s(&mut out, foliage_limbs.as_deref())?;
    write_opt_u32s(&mut out, organ_limbs.as_deref())?;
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
    if !colouring.is_finite() || !(0.0..=1.0).contains(&colouring) {
        return Err(RenderError::InvalidInput(
            "studio packet colouring out of range".into(),
        ));
    }
    let mesh_len = r.count(1)?;
    let mesh_slice = r.take(mesh_len)?;
    let (mesh, blade) = decode_tree_mesh(mesh_slice)?;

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
    use telperion_core::{mesh, mesh::GrowthSession, presets::Preset};

    #[test]
    fn studio_packet_round_trips_with_and_without_wind_maps() {
        let mut oak = Preset::OregonWhiteOak.parameters();
        oak.age = 12.0;
        let built = mesh::drawn(&oak).expect("oak drawn");

        for wind_maps in [false, true] {
            let bytes = encode_studio_packet(&built, 0.75, wind_maps).expect("encode");
            let decoded = decode_studio_packet(&bytes).expect("decode");
            assert_eq!(decoded.colouring, 0.75);
            assert_eq!(decoded.blade.geometry, crate::material_atlas::anatomy(&built.foliage.element).unwrap().geometry);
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
        let mut oak = Preset::OregonWhiteOak.parameters();
        oak.age = 8.0;
        let built = mesh::drawn(&oak).expect("oak drawn");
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
    }

    #[test]
    fn wood_pick_snapshot_matches_live_session_pick() {
        let mut oak = Preset::OregonWhiteOak.parameters();
        oak.age = 10.0;
        let mut session = GrowthSession::begin(oak).expect("begin");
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
