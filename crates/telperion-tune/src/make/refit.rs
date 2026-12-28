//! `serve --refit`: brings a finished tree back to its measures on today's
//! engine, with no agent. The recipe, the aims and what was moved by hand all
//! stand in the last making's record; the new one is written beside it.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::{json, Value};
use telperion_core::{params, Family};

use super::aims::{self, Aim};
use super::tint::Wanted;
use super::{record, starts, views, Maker, Making, Setting, Shop, Step};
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

pub fn aims_in(held: &Value) -> Vec<Aim> {
    let each = held.as_object().into_iter().flatten();
    each.filter_map(|(name, held)| aim(name, held)).collect()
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
    let begun = Instant::now();
    record::plain(slug)?;
    let folder = shop.species.join(slug);
    let before = last(&folder).ok_or_else(|| {
        let why = format!("{slug} has no finished tree to fit again");
        refuse("not-made", why)
    })?;
    let told = read_json(&before.join("record.json"))?;
    let bytes = std::fs::read(before.join("family.json"));
    let bytes = bytes.map_err(|e| refuse("io", format!("{}: {e}", before.display())))?;
    let family = params::saved::read(&bytes).map_err(|e| refuse("bad-family", e.to_string()))?;
    let family = crate::fit::unlimited(family);
    let from: Vec<(String, f64)> = (told["from"].as_array().into_iter().flatten())
        .filter_map(|pair| Some((pair[0].as_str()?.to_string(), pair[1].as_f64()?)))
        .collect();
    let target = read_json(&folder.join("target.json"))?;
    let mut making = Making {
        slug: slug.to_string(),
        place: record::fresh(&folder)?,
        photographs: views::photographs(&folder, &target),
        target,
        aims: aims_in(&told["aims"]),
        set: Setting {
            from,
            flowers: told["flowers"].as_f64(),
            fruit: ripe(&told, &family),
            wanted: Wanted::default(),
            age: family.age,
            heavy: told["heavy"] == true,
            barren: false,
            bare: false,
        },
        girth: None,
        steps: Vec::new(),
        told: BTreeSet::new(),
        begun,
        spent: BTreeMap::new(),
    };
    let maker = Maker {
        shop,
        makings: Maker::nothing(),
    };
    maker.learnt(&mut making)?;
    let held = super::work::texts(&told, "held").into_iter().collect();
    let kept = aims_in(&told["kept"]);
    let said = json!({"refit": before.display().to_string()});
    maker.solve_and_look(&mut making, starts::shown(&family, None), held, kept, said)?;
    let words = json!({"gaps": told["gaps"], "left": told["left"]});
    record::finish(&mut making, &words, false, &shop.room)
}

/// What a refit needs of a making besides its aims.
pub fn keeps(step: &Step) -> Value {
    json!({"flowers": step.set.flowers, "fruit": step.set.fruit, "heavy": step.set.heavy, "held": step.held,
        "kept": aims::wire(&step.kept)})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recipe_opens_as_a_saved_tree_and_as_a_sessions_family() {
        let tree = params::by_identity("silver-birch").unwrap();
        let stated = crate::fit::encoded(tree.clone());
        assert!(stated["canopy"]["maxInstances"].as_f64().unwrap() < 5e9);
        let back = params::saved::read(stated.to_string().as_bytes()).unwrap();
        let same = [crate::fit::unlimited(back), tree].map(|f| params::metadata(&f));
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
        let mut told = kept.clone();
        told[0].from = "the sheet".into();
        for (was, held) in [
            (&kept, aims::wire(&kept)),
            (&told, aims::record(&told, &Default::default())),
        ] {
            assert_eq!(format!("{:?}", aims_in(&held)), format!("{was:?}"));
        }
    }
}
