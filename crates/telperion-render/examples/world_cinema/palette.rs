//! Shared 12-species valley stand palette loaded from `apps/world/palette.json`.
//! Both the native cinema capture and the browser Living Forest app map
//! `(stand, spec_index)` to `palette[stand][spec_index % palette[stand].len()]`,
//! using `spec.age` and zero species branches in core or renderer.
use std::collections::{BTreeMap, BTreeSet};

use telperion_core::{
    presets::{by_identity, CATALOGUE},
    Family,
};
use telperion_render::landscape::{LandscapeTree, Stand};

pub const PALETTE_PATH: &str = "apps/world/palette.json";
const PALETTE_JSON: &str = include_str!("../../../../apps/world/palette.json");

#[derive(Debug, Clone)]
pub struct ValleyPalette {
    knoll: Vec<String>,
    glade: Vec<String>,
    shade: Vec<String>,
    ridge: Vec<String>,
}

fn parse_stand(root: &serde_json::Value, key: &str) -> Result<Vec<String>, String> {
    let arr = root
        .get(key)
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| format!("{PALETTE_PATH}: missing array for stand \"{key}\""))?;
    if arr.is_empty() {
        return Err(format!("{PALETTE_PATH}: stand \"{key}\" must not be empty"));
    }
    let mut ids = Vec::with_capacity(arr.len());
    for (idx, item) in arr.iter().enumerate() {
        let id = item
            .as_str()
            .ok_or_else(|| format!("{PALETTE_PATH}: {key}[{idx}] must be a string"))?;
        by_identity(id)
            .map_err(|_| format!("{PALETTE_PATH}: unknown species id \"{id}\" in {key}[{idx}]"))?;
        ids.push(id.to_string());
    }
    Ok(ids)
}

impl ValleyPalette {
    /// Parses and validates `apps/world/palette.json`, ensuring all 12 shipped
    /// catalogue species are present and every entry resolves cleanly.
    pub fn load() -> Result<Self, String> {
        Self::from_json(PALETTE_JSON)
    }

    pub fn from_json(raw: &str) -> Result<Self, String> {
        let root: serde_json::Value =
            serde_json::from_str(raw).map_err(|e| format!("{PALETTE_PATH}: invalid JSON: {e}"))?;
        let palette = Self {
            knoll: parse_stand(&root, "knoll")?,
            glade: parse_stand(&root, "glade")?,
            shade: parse_stand(&root, "shade")?,
            ridge: parse_stand(&root, "ridge")?,
        };
        let mut present = BTreeSet::new();
        for id in palette
            .knoll
            .iter()
            .chain(&palette.glade)
            .chain(&palette.shade)
            .chain(&palette.ridge)
        {
            present.insert(id.as_str());
        }
        let missing: Vec<&str> = CATALOGUE
            .iter()
            .map(|&(_, id, _, _)| id)
            .filter(|id| !present.contains(id))
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "{PALETTE_PATH}: missing catalogue species: {}",
                missing.join(", ")
            ));
        }
        Ok(palette)
    }

    /// Resolves `(stand, spec_index)` via `palette[stand][spec_index % len]`.
    pub fn species_id(&self, stand: Stand, spec_index: usize) -> &str {
        let entries = match stand {
            Stand::Knoll => &self.knoll,
            Stand::Glade => &self.glade,
            Stand::Shade => &self.shade,
            Stand::Ridge => &self.ridge,
        };
        &entries[spec_index % entries.len()]
    }

    /// Builds the valley tree's `Family` from `palette[stand][spec_index % len]`
    /// with `spec.seed`, `spec.age`, and slope root retraction applied.
    pub fn family_for(&self, spec: &LandscapeTree, spec_index: usize) -> Result<Family, String> {
        let id = self.species_id(spec.stand, spec_index);
        let mut family = by_identity(id).map_err(|e| format!("species {id}: {e}"))?;
        family.skeleton.seed = spec.seed;
        family.age = spec.age;
        spec.apply_slope_root_retraction(&mut family);
        Ok(family)
    }

    /// Counts how many trees of each species appear across `specs`.
    pub fn species_counts(&self, specs: &[LandscapeTree]) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for (idx, spec) in specs.iter().enumerate() {
            let id = self.species_id(spec.stand, idx);
            *counts.entry(id.to_string()).or_insert(0) += 1;
        }
        counts
    }
}
