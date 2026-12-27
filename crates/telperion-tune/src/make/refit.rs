//! `serve --refit`: brings a finished tree back to its measures on today's
//! engine, with no agent. The recipe, the aims and what was moved by hand all
//! stand in the last making's record; the new one is written beside it.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use serde_json::{json, Value};
use telperion_core::params;

use super::aims::{self, Aim};
use super::tint::Wanted;
use super::{record, starts, views, Maker, Making, Shop};
use crate::reply::{refuse, Stop};
use crate::session::read_json;

/// The last making in `folder` that was finished.
fn last(folder: &Path) -> Option<PathBuf> {
    let made = std::fs::read_dir(folder.join("made")).ok()?.flatten();
    let number = |at: &PathBuf| at.file_name()?.to_str()?.parse::<u32>().ok();
    made.map(|entry| entry.path())
        .filter(|at| at.join("record.json").exists() && at.join("family.json").exists())
        .max_by_key(number)
}

/// The species a refit names: one, or `all` that were ever finished.
pub fn named(species: &Path, name: &str) -> Vec<String> {
    if name != "all" {
        return vec![name.to_string()];
    }
    let folders = std::fs::read_dir(species).into_iter().flatten().flatten();
    let mut all: Vec<String> = folders
        .filter(|f| last(&f.path()).is_some())
        .map(|f| f.file_name().to_string_lossy().to_string())
        .collect();
    all.sort();
    all
}

fn aim(name: &str, held: &Value) -> Option<Aim> {
    Some(Aim {
        name: name.to_string(),
        low: held["range"][0].as_f64()?,
        high: held["range"][1].as_f64()?,
        weight: held["weight"].as_f64().unwrap_or(1.0),
        from: held["from"].as_str().unwrap_or_default().to_string(),
        estimate: held["estimate"] == true,
    })
}

fn aims_in(held: &Value) -> Vec<Aim> {
    let each = held.as_object().into_iter().flatten();
    each.filter_map(|(name, held)| aim(name, held)).collect()
}

/// Solves the last tree of `slug` again and writes it as a new making.
pub fn refit(shop: &Shop, slug: &str) -> Result<String, Stop> {
    let begun = Instant::now();
    let folder = shop.species.join(slug);
    let before = last(&folder).ok_or_else(|| {
        let why = format!("{slug} has no finished tree to fit again");
        refuse("not-made", why)
    })?;
    let told = read_json(&before.join("record.json"))?;
    let bytes = std::fs::read(before.join("family.json"));
    let bytes = bytes.map_err(|e| refuse("io", format!("{}: {e}", before.display())))?;
    let family = params::saved::read(&bytes).map_err(|e| refuse("bad-family", e.to_string()))?;
    let from: Vec<(String, f64)> = (told["from"].as_array().into_iter().flatten())
        .filter_map(|pair| Some((pair[0].as_str()?.to_string(), pair[1].as_f64()?)))
        .collect();
    let target = read_json(&folder.join("target.json"))?;
    let mut making = Making {
        slug: slug.to_string(),
        made: record::fresh(&folder)?,
        photographs: views::photographs(&folder, &target),
        target,
        aims: aims_in(&told["aims"]),
        from,
        flowers: told["flowers"].as_f64(),
        wanted: Wanted::default(),
        girth: None,
        age: family.age,
        heavy: told["heavy"] == true,
        steps: Vec::new(),
        told: BTreeSet::new(),
        begun,
        spent: BTreeMap::new(),
    };
    let maker = Maker {
        shop,
        makings: Mutex::default(),
    };
    maker.learnt(&mut making)?;
    let held = super::work::texts(&told, "held").into_iter().collect();
    let kept = aims_in(&told["kept"]);
    let said = json!({"refit": before.display().to_string()});
    maker.solve_and_look(
        &mut making,
        starts::shown(&family, None),
        held,
        Some(kept),
        said,
    )?;
    let words = json!({"gaps": told["gaps"], "left": told["left"]});
    record::finish(&mut making, &words, &shop.room)
}

/// What a refit needs of a making besides its aims.
pub fn keeps(making: &Making, look: usize) -> Value {
    let step = &making.steps[look - 1];
    json!({"flowers": making.flowers, "heavy": making.heavy, "held": step.held,
        "kept": aims::wire(&step.kept)})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_aim_comes_back_from_the_record_as_it_was() {
        let kept = vec![Aim {
            name: "branches".into(),
            low: 3.0,
            high: 4.6,
            weight: 0.15,
            from: "the start".into(),
            estimate: false,
        }];
        let back = aims_in(&aims::wire(&kept));
        assert_eq!(format!("{back:?}"), format!("{kept:?}"));
    }
}
