//! What this crate's tests share: text in and out of the ABI, and a session
//! for a preset with some of its rows changed.
use crate::*;
use std::ffi::{c_char, CStr, CString};
use std::ptr;

pub(crate) fn last_error() -> String {
    let message = unsafe { CStr::from_ptr(telperion_last_error()) };
    message.to_str().unwrap().to_owned()
}

/// The text a call hands out, or its status and its words.
pub(crate) fn text(
    call: impl FnOnce(*mut *mut c_char) -> TelperionStatus,
) -> Result<String, (TelperionStatus, String)> {
    let mut out = ptr::null_mut();
    let status = call(&mut out);
    if status != TelperionStatus::Ok {
        assert!(out.is_null(), "a refusal hands out nothing");
        return Err((status, last_error()));
    }
    let read = unsafe { CStr::from_ptr(out) }.to_str().unwrap().to_owned();
    unsafe { telperion_text_free(out) };
    Ok(read)
}

pub(crate) fn preset(id: &str) -> String {
    let id = CString::new(id).unwrap();
    text(|out| unsafe { telperion_preset_family(id.as_ptr(), out) }).unwrap()
}

pub(crate) fn change(family: &str, rows: &str) -> Result<String, (TelperionStatus, String)> {
    let (family, rows) = (CString::new(family).unwrap(), CString::new(rows).unwrap());
    text(|out| unsafe { telperion_family_change(family.as_ptr(), rows.as_ptr(), out) })
}

pub(crate) fn create(
    family: &str,
    seed: u32,
    max_age: u32,
) -> Result<*mut TelperionSession, (TelperionStatus, String)> {
    let family = CString::new(family).unwrap();
    let mut session = ptr::null_mut();
    let status = unsafe { telperion_session_create(family.as_ptr(), seed, max_age, &mut session) };
    match status {
        TelperionStatus::Ok => Ok(session),
        refused => Err((refused, last_error())),
    }
}

/// A session for `species` with `rows` laid over it.
pub(crate) fn session(
    species: &str,
    rows: &[(&str, f64)],
    seed: u32,
    max_age: u32,
) -> *mut TelperionSession {
    let rows = rows
        .iter()
        .map(|&(path, value)| (path.into(), value.into()));
    let rows = serde_json::Value::Object(rows.collect());
    let family = change(&preset(species), &rows.to_string()).unwrap();
    create(&family, seed, max_age).unwrap()
}
