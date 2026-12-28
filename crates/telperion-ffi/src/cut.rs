//! Cutting a tree with a tool: the growing tree, or the mesh that is drawn.

use crate::{
    cut_mesh::{bulk, cut_in_two, stems},
    ffi_guard, map_core_error,
    mesh::{ptr_or_null, TelperionMesh},
    session::{TelperionCutOutcome, TelperionCutRegion, TelperionSession},
    FfiResult, TelperionStatus,
};
use telperion_core::{tree::CutTool, wind::WOOD_DENSITY};

pub const TELPERION_CUT_TOOL_CHAINSAW: u32 = 0;
pub const TELPERION_CUT_TOOL_HANDSAW: u32 = 1;
pub const TELPERION_CUT_TOOL_AXE: u32 = 2;
pub const TELPERION_CUT_TOOL_BREAK: u32 = 3;

/// The shape a tool leaves on wood (`telperion_core::tree::CutTool`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TelperionCutTool {
    pub stroke: f64,
    pub stroke_spacing: f64,
    pub stroke_radius: f64,
    pub step: f64,
    pub hinge: f64,
    pub chip: f64,
    pub chip_lean: f64,
    pub roof: f64,
    pub splinter: f64,
    pub splinter_width: f64,
    pub torn_bark: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionCutFacesView {
    pub vertex_count: u32,
    pub index_count: u32,
    pub positions: *const f32,
    pub normals: *const f32,
    pub sky_visibility: *const f32,
    pub places: *const f32,
    pub colors: *const f32,
    pub limb_ids: *const u32,
    pub indices: *const u32,
    pub table_count: u32,
    pub table: *const f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionMeshMass {
    pub volume_m3: f64,
    pub mass_kg: f64,
    pub center: [f64; 3],
}

impl TelperionCutTool {
    fn of(tool: &CutTool) -> Self {
        Self {
            stroke: tool.stroke,
            stroke_spacing: tool.stroke_spacing,
            stroke_radius: tool.stroke_radius,
            step: tool.step,
            hinge: tool.hinge,
            chip: tool.chip,
            chip_lean: tool.chip_lean,
            roof: tool.roof,
            splinter: tool.splinter,
            splinter_width: tool.splinter_width,
            torn_bark: tool.torn_bark,
        }
    }

    fn tool(&self) -> CutTool {
        CutTool {
            stroke: self.stroke,
            stroke_spacing: self.stroke_spacing,
            stroke_radius: self.stroke_radius,
            step: self.step,
            hinge: self.hinge,
            chip: self.chip,
            chip_lean: self.chip_lean,
            roof: self.roof,
            splinter: self.splinter,
            splinter_width: self.splinter_width,
            torn_bark: self.torn_bark,
        }
    }
}

/// An error that names `pointer` where it is null. What it points to is not
/// looked at: a caller's place for an answer may hold nothing yet.
fn set<T>(pointer: *const T, name: &str) -> FfiResult<()> {
    if pointer.is_null() {
        return Err((TelperionStatus::ErrNullPtr, format!("{name} is null")));
    }
    Ok(())
}

/// What `pointer` holds, or an error that names it.
unsafe fn given<'a, T>(pointer: *const T, name: &str) -> FfiResult<&'a T> {
    set(pointer, name)?;
    Ok(unsafe { &*pointer })
}

/// The tool a caller names; a chainsaw where it names none.
unsafe fn tool_or_saw(tool: *const TelperionCutTool) -> CutTool {
    unsafe { tool.as_ref() }.map_or(CutTool::CHAINSAW, TelperionCutTool::tool)
}

/// Fills `out_tool` with a named tool, by `TelperionCutToolKind`.
///
/// # Safety
/// `out_tool` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_cut_tool(
    kind: u32,
    out_tool: *mut TelperionCutTool,
) -> TelperionStatus {
    ffi_guard(|| {
        set(out_tool, "out_tool")?;
        let tool = match kind {
            TELPERION_CUT_TOOL_CHAINSAW => CutTool::CHAINSAW,
            TELPERION_CUT_TOOL_HANDSAW => CutTool::HANDSAW,
            TELPERION_CUT_TOOL_AXE => CutTool::AXE,
            TELPERION_CUT_TOOL_BREAK => CutTool::BREAK,
            _ => return Err((TelperionStatus::ErrInvalidArg, format!("no tool {kind}"))),
        };
        unsafe { out_tool.write(TelperionCutTool::of(&tool)) };
        Ok(())
    })
}

/// Cuts the growing tree, as `telperion_session_add_cut` does, with `tool`: a
/// chainsaw where that is null.
///
/// # Safety
/// `session` must be null or valid; `cut` and `tool` must be null or readable;
/// `out_outcome` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_cut(
    session: *mut TelperionSession,
    cut: *const TelperionCutRegion,
    tool: *const TelperionCutTool,
    out_outcome: *mut TelperionCutOutcome,
) -> TelperionStatus {
    ffi_guard(|| {
        let region = unsafe { given(cut, "cut") }?.to_solid()?;
        set(session, "session")?;
        let (session, tool) = unsafe { (&mut *session, tool_or_saw(tool)) };
        let cut = session.inner.cut_with(&region, &tool);
        let outcome = cut.map_err(map_core_error)?;
        if !out_outcome.is_null() {
            let outcome = TelperionCutOutcome {
                severed: outcome.severed,
                removed_segments: outcome.removed_segments,
                removed_carbon: outcome.removed_carbon,
                removed_reserve: outcome.removed_reserve,
            };
            unsafe { out_outcome.write(outcome) };
        }
        Ok(())
    })
}

/// Cuts a mesh in two: `out_standing` keeps what stays and `out_piece` gets
/// what falls. Both are null where the cut meets no wood. The mesh and the
/// session are only read, so another thread may draw the one meanwhile.
///
/// # Safety
/// `mesh` and `session` must be null or valid, and not be changed or freed
/// meanwhile; `cut` and `tool` must be null or readable; `out_standing` and
/// `out_piece` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_cut(
    mesh: *const TelperionMesh,
    session: *const TelperionSession,
    cut: *const TelperionCutRegion,
    tool: *const TelperionCutTool,
    out_standing: *mut *mut TelperionMesh,
    out_piece: *mut *mut TelperionMesh,
) -> TelperionStatus {
    ffi_guard(|| {
        set(out_standing, "out_standing")?;
        set(out_piece, "out_piece")?;
        unsafe {
            out_standing.write(std::ptr::null_mut());
            out_piece.write(std::ptr::null_mut());
        }
        let mesh = unsafe { given(mesh, "mesh") }?;
        let session = unsafe { given(session, "session") }?;
        let region = unsafe { given(cut, "cut") }?.to_solid()?;
        if mesh.cut.as_ref().is_some_and(|cut| cut.is_piece()) {
            let message = "a piece that fell is not cut again".into();
            return Err((TelperionStatus::ErrInvalidArg, message));
        }
        let tool = unsafe { tool_or_saw(tool) };
        if let Some([standing, piece]) = cut_in_two(mesh, &session.inner, &region, &tool)? {
            unsafe {
                out_standing.write(Box::into_raw(Box::new(standing)));
                out_piece.write(Box::into_raw(Box::new(piece)));
            }
        }
        Ok(())
    })
}

/// Parts a piece that fell into the stems nothing joins any more, the heaviest
/// first, each of `least_kg` or more in a mesh of its own and all lighter ones
/// in a last one. `out_count` gets how many meshes that is, `out_loose` how
/// many stems the last holds if it is one of lighter ones, else 0, and
/// `out_stems` the meshes where it has room for them all.
///
/// # Safety
/// `piece` must be null or valid; `out_stems` must be null or have room for
/// `capacity` meshes; `out_count` and `out_loose` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_stems(
    piece: *const TelperionMesh,
    least_kg: f64,
    out_stems: *mut *mut TelperionMesh,
    capacity: u32,
    out_count: *mut u32,
    out_loose: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        set(out_count, "out_count")?;
        set(out_loose, "out_loose")?;
        unsafe { (out_count.write(0), out_loose.write(0)) };
        let piece = unsafe { given(piece, "piece") }?;
        let refused = |message: &str| (TelperionStatus::ErrInvalidArg, message.to_string());
        if least_kg.is_nan() || least_kg < 0.0 {
            return Err(refused("least_kg is below 0 or no number"));
        }
        let cut = piece.cut.as_ref();
        let parted = cut.and_then(|cut| cut.stems(&piece.curve));
        let parted = parted.ok_or_else(|| refused("only what one cut took off is parted"))?;
        let own = parted.heavy(least_kg / f64::from(WOOD_DENSITY));
        let loose = parted.bulk.len() - own;
        let count = own + usize::from(loose > 0);
        if !out_stems.is_null() && capacity as usize >= count {
            let meshes = stems::part(piece, &parted, own).unwrap_or_default();
            for (k, mesh) in meshes.into_iter().enumerate() {
                unsafe { out_stems.add(k).write(Box::into_raw(Box::new(mesh))) };
            }
        }
        unsafe { (out_count.write(count as u32), out_loose.write(loose as u32)) };
        Ok(())
    })
}

/// Borrows the faces cuts left on a mesh, as they go with one level of its
/// wood: 0 with `telperion_mesh_wood`, `k` with level `k - 1`. All counts are
/// zero on a mesh never cut.
///
/// # Safety
/// `mesh` must be null or valid; `out_faces` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_cut_faces(
    mesh: *const TelperionMesh,
    level: u32,
    out_faces: *mut TelperionCutFacesView,
) -> TelperionStatus {
    ffi_guard(|| {
        let mesh = unsafe { given(mesh, "mesh") }?;
        set(out_faces, "out_faces")?;
        let levels = 1 + mesh.wood_levels.len();
        if level as usize >= levels {
            let message = format!("no wood level {level}: the mesh has {levels}");
            return Err((TelperionStatus::ErrInvalidArg, message));
        }
        let (none, empty) = Default::default();
        let (faces, table) = mesh.cut.as_ref().map_or((&none, &empty), |cut| {
            (&cut.levels[level as usize], &cut.table)
        });
        let view = TelperionCutFacesView {
            vertex_count: faces.limb_ids.len() as u32,
            index_count: faces.indices.len() as u32,
            positions: ptr_or_null(&faces.positions),
            normals: ptr_or_null(&faces.normals),
            sky_visibility: ptr_or_null(&faces.sky),
            places: ptr_or_null(&faces.places),
            colors: ptr_or_null(&faces.colors),
            limb_ids: ptr_or_null(&faces.limb_ids),
            indices: ptr_or_null(&faces.indices),
            table_count: table.len() as u32,
            table: ptr_or_null(table),
        };
        unsafe { out_faces.write(view) };
        Ok(())
    })
}

/// The volume, the mass and the centre of mass of a mesh's wood, green as it
/// stands. Leaves are not weighed.
///
/// # Safety
/// `mesh` must be null or valid; `out_mass` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_mass(
    mesh: *const TelperionMesh,
    out_mass: *mut TelperionMeshMass,
) -> TelperionStatus {
    ffi_guard(|| {
        let mesh = unsafe { given(mesh, "mesh") }?;
        set(out_mass, "out_mass")?;
        let whole = |_| [f64::NEG_INFINITY, f64::INFINITY];
        let cut = mesh.cut.as_ref().map(|cut| cut.bulk);
        let wood = cut.unwrap_or_else(|| bulk(&mesh.curve, whole));
        let centre = wood.centre();
        let mass = TelperionMeshMass {
            volume_m3: wood.volume,
            mass_kg: wood.volume * f64::from(WOOD_DENSITY),
            center: [centre.x, centre.y, centre.z],
        };
        unsafe { out_mass.write(mass) };
        Ok(())
    })
}
