//! Zero-panic C99 ABI (`telperion-ffi`) exposing Telperion's botanical growth
//! engine, rigged wood/foliage/collider mesh buffers, and always-physical
//! `WindSolver` to Unreal Engine 5 and native C/C++ consumers.

mod cut;
mod cut_mesh;
mod cut_wood;
mod family;
mod fruit;
mod materials;
mod mesh;
mod params;
mod relief;
mod session;
mod shedding;
mod stalk;
mod wind;
mod wood_levels;

use std::cell::RefCell;
use std::ffi::{c_char, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use telperion_core::Error;

pub use cut::*;
pub use family::{
    telperion_family_blend, telperion_family_change, telperion_family_open,
    telperion_preset_family, telperion_text_free,
};
pub use fruit::{
    telperion_fruit_age, telperion_fruit_free, telperion_fruit_places, telperion_fruit_view,
    telperion_mesh_fruit, TelperionFruit, TelperionFruitView, TelperionOrganPlace,
    TelperionOrganYear,
};
pub use materials::{
    telperion_bake_bark_maps, telperion_bake_leaf_maps, telperion_baked_maps_free,
    telperion_baked_maps_view, telperion_mesh_bark_rows, telperion_mesh_blade_variation,
    telperion_mesh_exfoliation, telperion_mesh_inner_bark, telperion_mesh_leaf_back_pubescence,
    telperion_mesh_leaf_phase, telperion_mesh_leaf_pose_params, telperion_mesh_material_params,
    TelperionBakedMaps, TelperionBakedMapsView, TelperionUnifiedMaterialParams,
};
pub use mesh::{
    telperion_mesh_colliders, telperion_mesh_foliage, telperion_mesh_foliage_attributes,
    telperion_mesh_foliage_growth, telperion_mesh_free, telperion_mesh_leaf_element,
    telperion_mesh_leaf_element_lods, telperion_mesh_leaf_frames, telperion_mesh_leaf_pivots,
    telperion_mesh_material, telperion_mesh_organ_element, telperion_mesh_organ_element_lods,
    telperion_mesh_organ_hinges, telperion_mesh_organ_opening_draws, telperion_mesh_procedural_pbr,
    telperion_mesh_wood, telperion_mesh_wood_attributes, telperion_mesh_wood_contacts,
    telperion_mesh_wood_growth, telperion_mesh_wood_relief_shares, TelperionCapsule,
    TelperionColliderView, TelperionElementLod, TelperionElementLodView, TelperionElementView,
    TelperionFoliageAttributesView, TelperionFoliageGrowthView, TelperionFoliageInstance,
    TelperionFoliageView, TelperionMaterialInfo, TelperionMesh, TelperionProceduralPbrInfo,
    TelperionWoodAttributesView, TelperionWoodGrowthView, TelperionWoodView,
};
pub use params::{telperion_preset_count, telperion_preset_info, TelperionPresetInfo};
pub use session::{
    telperion_session_add_cut, telperion_session_age, telperion_session_build_mesh,
    telperion_session_build_seasonal_mesh, telperion_session_create,
    telperion_session_create_preset, telperion_session_crown_summary, telperion_session_free,
    telperion_session_season_state, telperion_session_set_obstacles, telperion_session_step_year,
    TelperionCrownSummary, TelperionCutOutcome, TelperionCutRegion, TelperionObstacle,
    TelperionSeasonState, TelperionSession,
};
pub use shedding::telperion_mesh_leaf_fall_clocks;
pub use stalk::{
    telperion_mesh_organ_seats, telperion_mesh_stalk_params, TelperionOrganSeatView,
    TelperionStalkParams,
};
pub use wind::{
    telperion_wind_apply_ground_planes, telperion_wind_apply_strike, telperion_wind_create,
    telperion_wind_deform_point, telperion_wind_free, telperion_wind_go_on_from,
    telperion_wind_isolate_limbs, telperion_wind_limb_count, telperion_wind_limb_damage,
    telperion_wind_limb_info, telperion_wind_limb_poses, telperion_wind_limb_sample,
    telperion_wind_pick_limb, telperion_wind_set_body_motion, telperion_wind_set_contacts,
    telperion_wind_step, telperion_wind_take_fractures, TelperionBodyMotion, TelperionContact,
    TelperionFractureEvent, TelperionGroundPlane, TelperionLimbDamage, TelperionLimbInfo,
    TelperionLimbPose, TelperionStrikeResult, TelperionWindSolver,
};
pub use wind::{
    telperion_wind_deform_twig_point, telperion_wind_twig_poses, telperion_wind_twig_slots,
    TelperionTwigImpulseSlot, TelperionTwigPose,
};

pub use wood_levels::{
    telperion_mesh_wood_level, telperion_mesh_wood_level_count, TelperionWoodLevel,
};

pub const TELPERION_ABI_VERSION: u32 = 2;
pub const TELPERION_LIMB_NONE: u32 = u32::MAX;
pub const TELPERION_TWIG_SLOTS: usize = 8;
pub const TELPERION_CUT_MAX_PLANES: usize = 8;

pub const TELPERION_ORGAN_LEAF: u32 = 0;
pub const TELPERION_ORGAN_FLOWER: u32 = 1;
pub const TELPERION_ORGAN_WITHERED_BIT: u32 = 2;

pub const TELPERION_CUT_HALF_SPACE: u32 = 0;
pub const TELPERION_CUT_ORIENTED_BOX: u32 = 1;
pub const TELPERION_CUT_PLANES: u32 = 2;

pub const TELPERION_FRACTURE_BRANCH_SEVER: u32 = 0;
pub const TELPERION_FRACTURE_TRUNK_FELL: u32 = 1;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TelperionStatus {
    Ok = 0,
    ErrNullPtr = 1,
    ErrInvalidArg = 2,
    ErrOutOfRange = 3,
    ErrMemory = 4,
    ErrInternal = 5,
}

thread_local! {
    static LAST_ERROR: RefCell<CString> = RefCell::new(CString::new("").unwrap());
}

pub(crate) fn clear_last_error() {
    LAST_ERROR.with(|slot| {
        *slot.borrow_mut() = CString::new("").unwrap();
    });
}

pub(crate) fn set_last_error(msg: impl AsRef<str>) {
    let clean: String = msg
        .as_ref()
        .chars()
        .map(|c| if c == '\0' { ' ' } else { c })
        .collect();
    LAST_ERROR.with(|slot| {
        *slot.borrow_mut() = CString::new(clean).unwrap_or_else(|_| CString::new("error").unwrap());
    });
}

pub(crate) fn map_core_error(err: Error) -> (TelperionStatus, String) {
    let status = match &err {
        Error::InvalidInput(_) | Error::InvalidValue { .. } => TelperionStatus::ErrInvalidArg,
        Error::ResourceLimit(_) | Error::Memory { .. } => TelperionStatus::ErrMemory,
    };
    (status, err.to_string())
}

pub(crate) type FfiResult<T = ()> = std::result::Result<T, (TelperionStatus, String)>;

/// Wraps every `extern "C"` function in `catch_unwind`, mapping errors to
/// `TelperionStatus` + thread-local `telperion_last_error()`.
pub(crate) fn ffi_guard<F>(f: F) -> TelperionStatus
where
    F: FnOnce() -> FfiResult<()>,
{
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(Ok(())) => {
            clear_last_error();
            TelperionStatus::Ok
        }
        Ok(Err((status, msg))) => {
            set_last_error(msg);
            status
        }
        Err(_) => {
            set_last_error("internal panic across FFI boundary");
            TelperionStatus::ErrInternal
        }
    }
}

pub(crate) fn ffi_value<T, F>(fallback: T, f: F) -> T
where
    F: FnOnce() -> T,
{
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(fallback)
}

#[no_mangle]
pub extern "C" fn telperion_abi_version() -> u32 {
    TELPERION_ABI_VERSION
}

/// Starts the threads that baking and cutting share, instead of one for each
/// logical core at the first of either.
#[no_mangle]
pub extern "C" fn telperion_start_threads(count: u32) -> TelperionStatus {
    ffi_guard(|| {
        let refused = |why: String| (TelperionStatus::ErrInvalidArg, why);
        if count == 0 {
            return Err(refused("count is 0".into()));
        }
        rayon::ThreadPoolBuilder::new()
            .num_threads(count as usize)
            .build_global()
            .map_err(|e| refused(e.to_string()))
    })
}

#[no_mangle]
pub extern "C" fn telperion_last_error() -> *const c_char {
    LAST_ERROR.with(|slot| slot.borrow().as_ptr())
}

#[cfg(test)]
mod cut_tests;
#[cfg(test)]
mod family_tests;
#[cfg(test)]
mod fruit_tests;
#[cfg(test)]
mod mesh_cut_tests;
#[cfg(test)]
mod season_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wood_level_tests;
