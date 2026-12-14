//! Presets and the flat 460-float parameter buffer in catalogue order.

use crate::{ffi_guard, ffi_value, map_core_error, FfiResult, TelperionStatus};
use std::ffi::{c_char, CStr, CString};
use std::sync::OnceLock;
use telperion_core::{
    blend,
    catalogue::{self, Kind},
    presets::{by_identity, CATALOGUE},
    Family,
};

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionPresetInfo {
    pub abi_id: u32,
    pub id: *const c_char,
    pub name: *const c_char,
    pub scientific_note: *const c_char,
}

struct StaticPresetStrings {
    abi_id: u32,
    id: CString,
    name: CString,
    note: CString,
}

fn preset_strings() -> &'static [StaticPresetStrings] {
    static CACHE: OnceLock<Vec<StaticPresetStrings>> = OnceLock::new();
    CACHE.get_or_init(|| {
        CATALOGUE
            .iter()
            .map(|&(abi_id, id, name, note)| StaticPresetStrings {
                abi_id,
                id: CString::new(id).expect("static preset id"),
                name: CString::new(name).expect("static preset name"),
                note: CString::new(note).expect("static preset note"),
            })
            .collect()
    })
}

pub(crate) fn param_count() -> usize {
    static COUNT: OnceLock<usize> = OnceLock::new();
    *COUNT.get_or_init(|| catalogue::entries().count())
}

pub(crate) fn write_family_params(family: &Family, out: &mut [f32]) -> FfiResult {
    let expected = param_count();
    if out.len() != expected {
        return Err((
            TelperionStatus::ErrInvalidArg,
            format!("expected {expected} parameter floats, got {}", out.len()),
        ));
    }
    for (entry, slot) in catalogue::entries().zip(out.iter_mut()) {
        *slot = entry.get(family).number().map_or(f32::NAN, |v| v as f32);
    }
    Ok(())
}

pub(crate) fn family_from_params(params: &[f32]) -> FfiResult<Family> {
    let expected = param_count();
    if params.len() != expected {
        return Err((
            TelperionStatus::ErrInvalidArg,
            format!("expected {expected} parameter floats, got {}", params.len()),
        ));
    }
    let mut family = Family::default();
    for (entry, &val) in catalogue::entries().zip(params.iter()) {
        let kind = entry.get(&family).kind();
        let optional = matches!(kind, Kind::OptionalReal | Kind::OptionalSize);
        if val.is_nan() && optional {
            continue;
        }
        if !val.is_finite() {
            return Err((
                TelperionStatus::ErrInvalidArg,
                format!("non-finite parameter at {}", entry.path()),
            ));
        }
        let b = entry.info().bounds;
        let mut decoded = f64::from(val);
        // Exact f64 bounds such as 0.8 round up to 0.800000011920929 when widened
        // from f32; snap exact f32 endpoint representations back onto the f64 bound.
        if b.high.is_finite() && val == (b.high as f32) && decoded > b.high {
            decoded = b.high;
        }
        if !b.low_open && b.low.is_finite() && val == (b.low as f32) && decoded < b.low {
            decoded = b.low;
        }
        entry.put(&mut family, decoded);
    }
    family.validate().map_err(map_core_error)?;
    Ok(family)
}

#[no_mangle]
pub extern "C" fn telperion_param_count() -> u32 {
    ffi_value(0, || param_count() as u32)
}

#[no_mangle]
pub extern "C" fn telperion_preset_count() -> u32 {
    ffi_value(0, || CATALOGUE.len() as u32)
}

/// # Safety
/// `out_info` must be null or point to a valid writable `TelperionPresetInfo`.
#[no_mangle]
pub unsafe extern "C" fn telperion_preset_info(
    index: u32,
    out_info: *mut TelperionPresetInfo,
) -> TelperionStatus {
    ffi_guard(|| {
        if out_info.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "out_info is null".into()));
        }
        let entries = preset_strings();
        let Some(p) = entries.get(index as usize) else {
            return Err((
                TelperionStatus::ErrOutOfRange,
                format!("preset index {index} out of range (0..{})", entries.len()),
            ));
        };
        unsafe {
            *out_info = TelperionPresetInfo {
                abi_id: p.abi_id,
                id: p.id.as_ptr(),
                name: p.name.as_ptr(),
                scientific_note: p.note.as_ptr(),
            };
        }
        Ok(())
    })
}

/// # Safety
/// `out_params` must be null or point to `len` writable `f32` elements.
#[no_mangle]
pub unsafe extern "C" fn telperion_preset_params(
    preset_index: u32,
    out_params: *mut f32,
    len: u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if out_params.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "out_params is null".into()));
        }
        let Some(&(_, id, _, _)) = CATALOGUE.get(preset_index as usize) else {
            return Err((
                TelperionStatus::ErrOutOfRange,
                format!("preset index {preset_index} out of range"),
            ));
        };
        let family = by_identity(id).map_err(map_core_error)?;
        let out = unsafe { std::slice::from_raw_parts_mut(out_params, len as usize) };
        write_family_params(&family, out)
    })
}

/// # Safety
/// `preset_id` must be null or a valid NUL-terminated UTF-8 string; `out_params`
/// must be null or point to `len` writable `f32` elements.
#[no_mangle]
pub unsafe extern "C" fn telperion_preset_params_by_id(
    preset_id: *const c_char,
    out_params: *mut f32,
    len: u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if preset_id.is_null() || out_params.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "preset_id or out_params is null".into(),
            ));
        }
        let id = unsafe { CStr::from_ptr(preset_id) }.to_str().map_err(|_| {
            (
                TelperionStatus::ErrInvalidArg,
                "preset_id is not valid UTF-8".into(),
            )
        })?;
        let family = by_identity(id).map_err(map_core_error)?;
        let out = unsafe { std::slice::from_raw_parts_mut(out_params, len as usize) };
        write_family_params(&family, out)
    })
}

/// # Safety
/// `out_params` must be null or point to `len` writable `f32` elements.
#[no_mangle]
pub unsafe extern "C" fn telperion_params_default(
    out_params: *mut f32,
    len: u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if out_params.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "out_params is null".into()));
        }
        let family = Family::default();
        let out = unsafe { std::slice::from_raw_parts_mut(out_params, len as usize) };
        write_family_params(&family, out)
    })
}

/// # Safety
/// `params_a` and `params_b` must point to `len` readable `f32` elements and
/// `out_params` to `len` writable `f32` elements. `out_params` may alias
/// `params_a` or `params_b` (both inputs are decoded before `out_params` is written).
#[no_mangle]
pub unsafe extern "C" fn telperion_params_blend(
    params_a: *const f32,
    params_b: *const f32,
    len: u32,
    t: f32,
    out_params: *mut f32,
) -> TelperionStatus {
    ffi_guard(|| {
        if params_a.is_null() || params_b.is_null() || out_params.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "params_a, params_b, or out_params is null".into(),
            ));
        }
        let n = len as usize;
        // Decode both input families before creating the mutable output slice so
        // in-place C calls such as `blend(a, b, 460, 0.5f, a)` never alias `&mut`.
        let (fa, fb) = {
            let a = unsafe { std::slice::from_raw_parts(params_a, n) };
            let b = unsafe { std::slice::from_raw_parts(params_b, n) };
            (family_from_params(a)?, family_from_params(b)?)
        };
        let blended = blend::families(&fa, &fb, f64::from(t)).map_err(map_core_error)?;
        let out = unsafe { std::slice::from_raw_parts_mut(out_params, n) };
        write_family_params(&blended, out)
    })
}
