//! The tree a `--family` file asks for.
use std::path::Path;
use telperion_core::{
    params::{self, saved},
    presets::Family,
};

/// The tree `path` holds: a whole saved one of any release (`saved::read`),
/// or a partial wire object laid over `family`; the family itself where there
/// is no path.
pub fn laid(family: Family, path: Option<&Path>, flag: &str) -> Result<Family, String> {
    let Some(path) = path else {
        return Ok(family);
    };
    let text = std::fs::read_to_string(path).map_err(|error| format!("{flag}: {error}"))?;
    let rows = serde_json::from_str(&text).map_err(|error| format!("{flag}: {error}"))?;
    saved::read(text.as_bytes()).or_else(|whole| {
        params::overlay(&family, &rows).map_err(|part| {
            format!("{flag}: no saved tree ({whole}) and no rows over the preset ({part})")
        })
    })
}
