//! The tree a `--family` file asks for.
use std::path::Path;
use telperion_core::{params, presets::Family};

/// The tree `path` holds: a partial wire object, laid over `family`; the
/// family itself where there is none.
pub fn laid(family: Family, path: Option<&Path>, flag: &str) -> Result<Family, String> {
    let Some(path) = path else {
        return Ok(family);
    };
    let text = std::fs::read_to_string(path).map_err(|error| format!("{flag}: {error}"))?;
    let rows = serde_json::from_str(&text).map_err(|error| format!("{flag}: {error}"))?;
    params::overlay(&family, &rows).map_err(|error| format!("{flag}: {error:?}"))
}
