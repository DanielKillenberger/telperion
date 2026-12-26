//! A saved tree opened for the page, as the package's `TreeEngine.open` does.
use telperion_core::params::saved;
use wasm_bindgen::prelude::*;

/// The saved tree `document` holds, as today's parameters.
#[wasm_bindgen(js_name = openTree)]
pub fn open_tree(document: &str) -> Result<String, JsError> {
    let document = serde_json::from_str(document)?;
    let family = saved::open(&document).map_err(|why| JsError::new(&why))?;
    Ok(saved::stated(&family).to_string())
}
