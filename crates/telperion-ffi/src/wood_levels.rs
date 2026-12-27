//! The wood of an engine's coarser detail levels.
//!
//! Every level holds the twig under each leaf: a coarser one has fewer sides
//! and rings, and leaves out only a twig shorter than its error. That error says
//! how far it stands from the wood it is cut from, so an engine shows it from
//! the distance where it is too small to see.

use crate::{
    ffi_guard, map_core_error,
    mesh::{
        ptr_or_null, TelperionMesh, TelperionWoodAttributesView, TelperionWoodGrowthView,
        TelperionWoodView,
    },
    relief::{finalize_wood_buffers, OwnedWoodBuffers},
    TelperionStatus,
};
use telperion_core::{material::MaterialParams, mesh::GrowthMetadata, surface::Curve, Error};

/// The levels' errors in metres, finest first.
pub(crate) const WOOD_LEVEL_ERRORS_M: [f64; 4] = [0.0035, 0.01, 0.03, 0.09];

pub(crate) struct WoodLevel {
    pub error_m: f32,
    pub wood: OwnedWoodBuffers,
}

/// The levels of `curve`, each only where it can be cut to its error and draws at
/// most three fifths of the one before it, the first against `finest_indices`:
/// an engine holds every level in memory, so one that saves little costs more.
#[allow(clippy::too_many_arguments)]
pub(crate) fn cut_wood_levels(
    curve: &Curve,
    finest_indices: usize,
    along_max: f32,
    mat: &MaterialParams,
    growth: Option<&GrowthMetadata>,
    place: [f32; 2],
    limb_of: &impl Fn(u32) -> u32,
) -> Result<Vec<WoodLevel>, (TelperionStatus, String)> {
    let mut levels = Vec::new();
    let mut finer = finest_indices;
    for error in WOOD_LEVEL_ERRORS_M {
        let cut = match curve.wood_level(error) {
            Ok(cut) => cut,
            // Wood with more folds than a ring has sides for: finer wood is drawn from farther instead.
            Err(Error::InvalidInput(_)) => continue,
            Err(e) => return Err(map_core_error(e)),
        };
        if cut.mesh.indices.is_empty() || cut.mesh.indices.len() * 5 > finer * 3 {
            continue;
        }
        finer = cut.mesh.indices.len();
        let limbs = cut.vertex_runs.iter().map(|&run| limb_of(run)).collect();
        let sky = cut.mesh.sky_visibility.iter();
        let wood = finalize_wood_buffers(
            cut.mesh.positions,
            cut.mesh.normals,
            cut.mesh.coords,
            cut.vertex_runs,
            limbs,
            sky.map(|&v| f32::from(v) * (1.0 / 255.0)).collect(),
            None,
            None,
            None,
            cut.mesh.indices,
            curve,
            along_max,
            mat,
            growth,
            place,
            &|_, _, _| 0.0,
        );
        levels.push(WoodLevel {
            error_m: error as f32,
            wood,
        });
    }
    Ok(levels)
}

/// One coarser level of the wood. All pointers are borrowed for the mesh lifetime.
#[repr(C)]
pub struct TelperionWoodLevel {
    pub wood: TelperionWoodView,
    pub attributes: TelperionWoodAttributesView,
    /// Zero vertices on a mesh built without its season.
    pub growth: TelperionWoodGrowthView,
    /// How far, in metres, the level stands from the wood it is cut from.
    pub error_m: f32,
}

/// How many coarser wood levels the mesh has; 0 for null.
///
/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_wood_level_count(mesh: *const TelperionMesh) -> u32 {
    unsafe { mesh.as_ref() }.map_or(0, |m| m.wood_levels.len() as u32)
}

/// Level `index`, finest first, of the wood behind `telperion_mesh_wood`.
///
/// # Safety
/// `mesh` must be null or a valid `TelperionMesh` handle; `out_level` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_wood_level(
    mesh: *const TelperionMesh,
    index: u32,
    out_level: *mut TelperionWoodLevel,
) -> TelperionStatus {
    ffi_guard(|| {
        let (Some(m), false) = (unsafe { mesh.as_ref() }, out_level.is_null()) else {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_level is null".into(),
            ));
        };
        let level = m.wood_levels.get(index as usize).ok_or_else(|| {
            (
                TelperionStatus::ErrInvalidArg,
                format!(
                    "no wood level {index}: the mesh has {}",
                    m.wood_levels.len()
                ),
            )
        })?;
        unsafe { out_level.write(view(level, m)) };
        Ok(())
    })
}

fn view(level: &WoodLevel, mesh: &TelperionMesh) -> TelperionWoodLevel {
    let (w, b) = (&level.wood, mesh.bounds);
    TelperionWoodLevel {
        wood: TelperionWoodView {
            vertex_count: (w.positions.len() / 3) as u32,
            index_count: w.indices.len() as u32,
            positions: ptr_or_null(&w.positions),
            normals: ptr_or_null(&w.normals),
            tangents: ptr_or_null(&w.tangents),
            uvs: ptr_or_null(&w.uvs),
            colors: ptr_or_null(&w.colors),
            limb_ids: ptr_or_null(&w.limb_ids),
            bark_maturation: ptr_or_null(&w.bark_maturation),
            indices: ptr_or_null(&w.indices),
            bounds_min: [b.min.x as f32, b.min.y as f32, b.min.z as f32],
            bounds_max: [b.max.x as f32, b.max.y as f32, b.max.z as f32],
        },
        attributes: TelperionWoodAttributesView {
            vertex_count: w.radii.len() as u32,
            radii: ptr_or_null(&w.radii),
            sky_visibility: ptr_or_null(&w.sky_visibility),
            has_volumetric_sky: u32::from(mesh.has_wood_volumetric_sky),
        },
        growth: TelperionWoodGrowthView {
            vertex_count: w.collapse_deltas.len() as u32,
            collapse_deltas: ptr_or_null(&w.collapse_deltas).cast(),
        },
        error_m: level.error_m,
    }
}
