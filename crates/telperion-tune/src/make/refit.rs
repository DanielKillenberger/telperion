//! `serve --refit`: brings a finished tree back to its measures on today's
//! engine, with no agent. The recipe, the aims and what was moved by hand all
//! stand in the last making's record; the new one is written beside it.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pollster::block_on;
use serde_json::{json, Value};
use telperion_core::{params, Family};
use telperion_maker::{aims, record, starts, texts, unlimited, Making};

use super::hands::{now, Shop};
use super::{keep, views, Held};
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

/// When the fruit of the recipe hangs ripe; an older record says so only where
/// it was asked for.
fn ripe(told: &Value, family: &Family) -> Option<f64> {
    if told.get("fruit").is_some() {
        return told["fruit"].as_f64();
    }
    // The start this look came from asked for it, not one that was given up.
    let steps = told["steps"].as_array()?;
    let mut look = told["look"].as_u64().map_or(steps.len(), |n| n as usize);
    loop {
        let said = &steps.get(look.checked_sub(1)?)?["said"];
        if said["moves"].is_null() {
            let asked = said["fruit"]["at"].is_number();
            return asked.then(|| starts::ripe(family));
        }
        let back = said["back_to"].as_u64().map_or(look - 1, |n| n as usize);
        look = back.min(look - 1);
    }
}

/// Solves the last tree of `slug` again and writes it as a new making.
pub fn refit(shop: &Shop, slug: &str) -> Result<String, Stop> {
    let begun = now();
    record::slug(slug)?;
    let folder = shop.species.join(slug);
    let before = last(&folder).ok_or_else(|| {
        let why = format!("{slug} has no finished tree to fit again");
        refuse("not-made", why)
    })?;
    let told = read_json(&before.join("record.json"))?;
    let bytes = std::fs::read(before.join("family.json"));
    let bytes = bytes.map_err(|e| refuse("io", format!("{}: {e}", before.display())))?;
    let family = params::saved::read(&bytes).map_err(|e| refuse("bad-family", e.to_string()))?;
    let family = unlimited(family);
    let from: Vec<(String, f64)> = (told["from"].as_array().into_iter().flatten())
        .filter_map(|pair| Some((pair[0].as_str()?.to_string(), pair[1].as_f64()?)))
        .collect();
    let target = read_json(&folder.join("target.json"))?;
    let photographs = views::photographs(&folder, &target);
    let mut making = Making::new(slug, target, photographs, begun);
    making.aims = aims::unwire(&told["aims"]);
    let set = &mut making.set;
    (set.from, set.age, set.heavy) = (from, family.age, told["heavy"] == true);
    (set.flowers, set.fruit) = (told["flowers"].as_f64(), ripe(&told, &family));
    let place = keep::fresh(&folder)?;
    let shelf = shop.starts.now();
    let mut held = Held {
        making,
        place,
        shelf: shelf.clone(),
    };
    let maker = shop.maker(&shelf);
    block_on(maker.learnt(&mut held.making))?;
    let moved = texts(&told, "held").into_iter().collect();
    let kept = aims::unwire(&told["kept"]);
    let said = json!({"refit": before.display().to_string()});
    let family = starts::shown(&family, None);
    let look = maker.solve_and_look(&mut held.making, family, moved, kept, said);
    let look = block_on(look);
    held.log(&BTreeMap::new());
    held.drawn(&look?)?;
    let words = json!({"gaps": told["gaps"], "left": told["left"]});
    held.finish(shop, &words, false)
}

#[cfg(test)]
mod tests {
    use telperion_maker::encoded;

    use super::*;

    #[test]
    fn a_recipe_opens_as_a_saved_tree_and_as_a_sessions_family() {
        let tree = params::by_identity("silver-birch").unwrap();
        let stated = encoded(tree.clone());
        assert!(stated["canopy"]["maxInstances"].as_f64().unwrap() < 5e9);
        let back = params::saved::read(stated.to_string().as_bytes()).unwrap();
        let same = [unlimited(back), tree].map(|f| params::metadata(&f));
        assert_eq!(same[0], same[1]);
        let at = std::env::temp_dir().join(format!("tune-recipe-{}", std::process::id()));
        std::fs::write(&at, stated.to_string()).unwrap();
        let session = crate::fit::unwire(&at);
        std::fs::remove_file(&at).unwrap();
        assert!(session.is_ok());
    }

    #[test]
    fn an_older_record_tells_its_fruit_by_what_was_asked() {
        let mut tree = params::by_identity("silver-birch").unwrap();
        tree.bloom.opens = 0.3;
        let asked = json!({"flowers": 0.4, "steps": [{"said": {"fruit": {"at": 0.67}}}]});
        let ripe = |told: &Value| super::ripe(told, &tree);
        assert_eq!(ripe(&asked), Some(starts::ripe(&tree)));
        assert_eq!(ripe(&json!({"flowers": 0.4, "steps": [{}]})), None);
        assert_eq!(ripe(&json!({"fruit": null, "steps": asked["steps"]})), None);
        assert_eq!(ripe(&json!({"fruit": 0.7})), Some(0.7));
        // Begun with fruit, then again without, and at last from the first.
        let of = |look: usize| {
            let steps = [
                json!({"fruit": {"at": 0.67}}),
                json!({"from": {}}),
                json!({"moves": []}),
                json!({"moves": [], "back_to": 1}),
            ];
            let steps = steps.map(|said| json!({"said": said}));
            ripe(&json!({"look": look, "steps": steps})).is_some()
        };
        assert_eq!([1, 2, 3, 4].map(of), [true, false, false, true]);
    }
}
