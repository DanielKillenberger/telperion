//! A tree's parameters as C passes them: a family is the text of its JSON
//! object, and a parameter is named by its path.

use crate::{
    ffi_guard, ffi_value, map_core_error,
    params::{family_from_json, refused},
    FfiResult, TelperionStatus,
};
use serde_json::{json, Map, Value};
use std::ffi::{c_char, CStr, CString};
use telperion_core::{
    blend,
    catalogue::{self, Kind},
    params,
    presets::by_identity,
    Family,
};

fn null<T>(name: &str) -> FfiResult<T> {
    Err((TelperionStatus::ErrNullPtr, format!("{name} is null")))
}

/// # Safety
/// `text` must be null or point to a NUL-terminated string that outlives `'a`.
unsafe fn read<'a>(text: *const c_char, name: &str) -> FfiResult<&'a str> {
    if text.is_null() {
        return null(name);
    }
    let read = unsafe { CStr::from_ptr(text) }.to_str();
    read.or_else(|_| refused(format!("{name} is not valid UTF-8")))
}

/// # Safety
/// `out` must be writable.
unsafe fn hand_out(family: &Family, out: *mut *mut c_char) {
    let text = params::metadata(family).to_string();
    let text = CString::new(text).expect("JSON escapes NUL");
    unsafe { *out = text.into_raw() };
}

/// The family a document states, judged as the grower judges it.
///
/// # Safety
/// `text` must be null or a NUL-terminated string.
pub(crate) unsafe fn family(text: *const c_char, name: &str) -> FfiResult<Family> {
    let family = family_from_json(unsafe { read(text, name) }?)?;
    family.validate().map_err(map_core_error)?;
    Ok(family)
}

/// # Safety
/// `id` must be null or a NUL-terminated string.
pub(crate) unsafe fn preset(id: *const c_char) -> FfiResult<Family> {
    by_identity(unsafe { read(id, "preset_id") }?).map_err(map_core_error)
}

/// A row's value as the catalogue reads it. Who has only numbers, such as a
/// map of names to numbers, writes a switch as 0 or 1 and a count as 3.0.
fn cell(path: &str, value: &Value) -> FfiResult<Value> {
    let Some(entry) = catalogue::entry(path) else {
        return refused(match catalogue::retired(path) {
            Some(why) => why.into(),
            None => format!("unknown parameter {path}"),
        });
    };
    let kind = entry.get(&Family::default()).kind();
    let Some(number) = value.as_f64() else {
        return Ok(value.clone());
    };
    if kind == Kind::Switch && (number == 0.0 || number == 1.0) {
        return Ok(json!(number == 1.0));
    }
    // Every whole number up to 2^53 is one that a double holds.
    let whole = number.fract() == 0.0 && (0.0..=9_007_199_254_740_992.0).contains(&number);
    if kind.whole() && whole {
        return Ok(json!(number as u64));
    }
    Ok(value.clone())
}

/// `{"/canopy/scatter": 40}` as the nested object `params::overlay` lays.
fn nested(rows: &Map<String, Value>) -> FfiResult<Value> {
    let mut out = json!({});
    for (path, value) in rows {
        let value = cell(path, value)?;
        let mut slot = &mut out;
        for key in path[1..].split('/') {
            slot = &mut slot[key];
        }
        *slot = value;
    }
    Ok(out)
}

/// # Safety
/// `preset_id` must be null or a NUL-terminated string; `out_family` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_preset_family(
    preset_id: *const c_char,
    out_family: *mut *mut c_char,
) -> TelperionStatus {
    ffi_guard(|| {
        if out_family.is_null() {
            return null("out_family");
        }
        let family = unsafe { preset(preset_id) }?;
        unsafe { hand_out(&family, out_family) };
        Ok(())
    })
}

/// # Safety
/// `document` must be null or a NUL-terminated string; every output must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_family_read(
    document: *const c_char,
    out_family: *mut *mut c_char,
    out_seed: *mut u32,
    out_age: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        let family = unsafe { family(document, "document") }?;
        if !out_age.is_null() {
            let years = 1.0..=f64::from(u32::MAX);
            if family.age.fract() != 0.0 || !years.contains(&family.age) {
                return refused(format!(
                    "age = {}: a tree grows whole years, one at least",
                    family.age
                ));
            }
            unsafe { *out_age = family.age as u32 };
        }
        if !out_seed.is_null() {
            unsafe { *out_seed = family.skeleton.seed };
        }
        if !out_family.is_null() {
            unsafe { hand_out(&family, out_family) };
        }
        Ok(())
    })
}

/// # Safety
/// `family` and `rows` must be null or NUL-terminated strings; `out_family` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_family_change(
    family: *const c_char,
    rows: *const c_char,
    out_family: *mut *mut c_char,
) -> TelperionStatus {
    ffi_guard(|| {
        if out_family.is_null() {
            return null("out_family");
        }
        let base = unsafe { self::family(family, "family") }?;
        let rows: Value = match serde_json::from_str(unsafe { read(rows, "rows") }?) {
            Ok(rows) => rows,
            Err(err) => return refused(format!("malformed rows JSON: {err}")),
        };
        let Some(rows) = rows.as_object() else {
            return refused("rows is an object of paths and values".into());
        };
        let changed = params::overlay(&base, &nested(rows)?).map_err(map_core_error)?;
        changed.validate().map_err(map_core_error)?;
        unsafe { hand_out(&changed, out_family) };
        Ok(())
    })
}

/// # Safety
/// `family_a` and `family_b` must be null or NUL-terminated strings; `out_family` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_family_blend(
    family_a: *const c_char,
    family_b: *const c_char,
    t: f64,
    out_family: *mut *mut c_char,
) -> TelperionStatus {
    ffi_guard(|| {
        if out_family.is_null() {
            return null("out_family");
        }
        let a = unsafe { family(family_a, "family_a") }?;
        let b = unsafe { family(family_b, "family_b") }?;
        let blended = blend::families(&a, &b, t).map_err(map_core_error)?;
        unsafe { hand_out(&blended, out_family) };
        Ok(())
    })
}

/// # Safety
/// `text` must be null or text this library handed out, freed at most once.
#[no_mangle]
pub unsafe extern "C" fn telperion_text_free(text: *mut c_char) {
    ffi_value((), || {
        if !text.is_null() {
            drop(unsafe { CString::from_raw(text) });
        }
    });
}
