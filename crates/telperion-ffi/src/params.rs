//! The presets by name, and the family a JSON object states.

use crate::{ffi_guard, ffi_value, map_core_error, FfiResult, TelperionStatus};
use serde_json::Value;
use std::ffi::{c_char, CString};
use std::sync::OnceLock;
use telperion_core::{catalogue, params, presets::CATALOGUE, Family};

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

pub(crate) fn refused<T>(why: String) -> FfiResult<T> {
    Err((TelperionStatus::ErrInvalidArg, why))
}

/// The first path `rows` states that the catalogue does not hold: core refuses
/// an unknown parameter without saying which one it was.
fn unknown_path(rows: &Value, at: &str) -> Option<String> {
    rows.as_object()?.iter().find_map(|(key, value)| {
        let path = format!("{at}/{key}");
        if catalogue::entries().any(|e| e.path() == path) {
            return None;
        }
        let group = format!("{path}/");
        if catalogue::entries().any(|e| e.path().starts_with(&group)) {
            return unknown_path(value, &path);
        }
        Some(path)
    })
}

/// Whether `rows` states any value, however deep in its groups.
fn states_parameter(rows: &Value) -> bool {
    rows.as_object()
        .map_or(true, |rows| rows.values().any(states_parameter))
}

/// The family a JSON object states; `telperion_family_open` reads a document
/// that was saved.
pub(crate) fn family_from_json(text: &str) -> FfiResult<Family> {
    let rows: Value = match serde_json::from_str(text) {
        Ok(rows) => rows,
        Err(err) => return refused(format!("malformed family JSON: {err}")),
    };
    // Core reads the retired engine species' rows and drops them.
    if rows.get("space").is_some() {
        return refused("unknown family parameter (/space)".into());
    }
    let family = params::parse(&rows).map_err(|err| {
        let (status, why) = map_core_error(err);
        match unknown_path(&rows, "") {
            Some(path) => (status, format!("{why} ({path})")),
            None => (status, why),
        }
    })?;
    if !states_parameter(&rows) {
        return refused("family JSON states no parameters".into());
    }
    Ok(family)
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
