//! A saved tree opened for the page, as the package's `TreeEngine.open` does.
use telperion_core::params::saved;
use wasm_bindgen::prelude::*;

/// The saved tree `document` holds, as today's parameters.
#[wasm_bindgen(js_name = openTree)]
pub fn open_tree(document: &str) -> Result<String, JsError> {
    let family = saved::read(document.as_bytes()).map_err(|why| JsError::new(&why))?;
    Ok(saved::stated(&family).to_string())
}
