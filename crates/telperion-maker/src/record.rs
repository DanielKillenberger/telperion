//! What a making says first and leaves behind: the sheet's facts in few words,
//! the checks for severe faults, and the record beside the recipe.
use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::aims::{self, read, round, Aim};
use super::alike::{self, apart, ALIKE};
use super::belief;
use super::starts::{shown, Start};
use super::sweep::nodes;
use super::{encoded, seeded, texts, Hands, Maker, Making, Step, SEEDS};
use crate::measure::{Flat, GENERATOR};
use crate::reply::{refuse, Stop};
use crate::sheet::Tile;

/// Refuses a species' name that is no folder's, or that holds a capital: a
/// Mac's disk opens the same folder under another case, as another species.
pub fn slug(name: &str) -> Result<(), Stop> {
    match name.contains(|c: char| c.is_ascii_uppercase()) {
        true => Err(refuse("bad-name", format!("{name:?}: in small letters"))),
        false => plain(name),
    }
}

/// Refuses a file name that would leave its folder.
pub fn plain(name: &str) -> Result<(), Stop> {
    let part = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    match !name.starts_with('.') && !name.is_empty() && name.chars().all(part) {
        true => Ok(()),
        false => Err(refuse("bad-name", format!("{name:?} is no plain name"))),
    }
}

/// The groups of a sheet that are told in words, and how many sayings each.
const WORDS: [&str; 6] = [
    "habit",
    "trunk",
    "limbs_open",
    "bark_at_age",
    "leaf_size",
    "leaf_arrangement",
];
const SAYINGS: usize = 3;
const ROOM: usize = 160;

fn short(text: &str) -> String {
    text.chars().take(ROOM).collect()
}

/// What `group` says of what begins with `of`.
fn said(group: &Value, of: &str) -> Vec<String> {
    let all = group["says"].as_array().into_iter().flatten();
    let all = all.filter(|s| s["what"].as_str().unwrap_or_default().starts_with(of));
    let words = all.filter_map(|s| s["value"].as_str().or(s["quote"].as_str()));
    match of {
        // Its size, colour and number are asked for, and stand anywhere in it.
        "fruit" => words.map(String::from).collect(),
        _ => words.take(SAYINGS).map(short).collect(),
    }
}

/// The reply of `begin`: who the plant is, what is known of it, what the
/// photographs show and the starts by number.
pub fn opening(target: &Value, aims: &[Aim], photographs: &[Tile], starts: &[Start]) -> String {
    let word = |name: &str| target[name].as_str().unwrap_or_default();
    let mut out = format!(
        "{} ({}), age {}\n",
        word("common"),
        word("scientific"),
        target["age_asked"]
    );
    for point in target["diagnostic"].as_array().into_iter().flatten() {
        out += &format!("- {}\n", point.as_str().unwrap_or_default());
    }
    let words = WORDS.map(|group| (group, group, ""));
    let bears = ["flower", "fruit"].map(|of| (of, "flower_or_fruit", of));
    for (name, group, of) in words.into_iter().chain(bears) {
        let told = said(&target["target"][group], of);
        if !told.is_empty() {
            out += &format!("{name}: {}\n", told.join(" | "));
        }
    }
    out += "The solver fits by itself:";
    for aim in aims {
        out += &format!(" {} {}..{};", aim.name, round(aim.low), round(aim.high));
    }
    out += "\nPhotographs, left to right:\n";
    for (slot, _) in photographs {
        let photo = &target["photographs"][slot];
        let told = |name: &str| photo[name].as_str().unwrap_or("?").to_string();
        out += &format!(
            "- {slot}: {}; {}; {}; usable: {}\n",
            told("shows"),
            told("stand"),
            told("season"),
            told("usable")
        );
    }
    let named: Vec<String> = (starts.iter().enumerate())
        .map(|(n, s)| format!("{} {}", n + 1, s.id))
        .collect();
    let flowers: Vec<String> = (starts.iter())
        .filter_map(|s| Some(format!("{} {}", s.id, s.flowers()?)))
        .collect();
    let start = word("start");
    out + &format!(
        "Starts: {}. The sheet suggests {start}.\nTheir flower clusters, florets on an axis: {}.\n",
        named.join(", "),
        flowers.join(", ")
    )
}

/// Severe faults a number sees, in words.
fn severe(trees: &BTreeMap<u32, Option<Flat>>, aims: &[Aim]) -> Vec<String> {
    let mut out = Vec::new();
    let grew: Vec<(&u32, &Flat)> = (trees.iter())
        .filter_map(|(seed, t)| t.as_ref().map(|t| (seed, t)))
        .collect();
    for (seed, tree) in trees {
        if tree.is_none() {
            out.push(format!("seed {seed} does not grow"));
        }
    }
    for (seed, tree) in &grew {
        if read(tree, "leaf_cover").is_none_or(|c| c <= 0.0) {
            out.push(format!("seed {seed} bears no leaves"));
        }
    }
    for (i, (one, a)) in grew.iter().enumerate() {
        for (other, b) in &grew[i + 1..] {
            if apart(a, b) < ALIKE {
                out.push(format!("seeds {one} and {other} are built alike"));
            }
        }
    }
    let far = |a: &&Aim| a.weight >= 1.0;
    for aim in aims.iter().filter(far) {
        let held: Vec<f64> = grew
            .iter()
            .filter_map(|(_, t)| read(t, &aim.name))
            .collect();
        let mean = held.iter().sum::<f64>() / held.len().max(1) as f64;
        if !held.is_empty() && aim.stand(mean).abs() > 3.0 {
            let (low, high) = (round(aim.low), round(aim.high));
            let is = round(mean);
            out.push(format!("{} is {is}, far from {low}..{high}", aim.name));
        }
    }
    out
}

/// A finished tree: its recipe, its record and what is said of it.
pub struct Finished {
    pub recipe: Value,
    pub record: Value,
    pub answer: String,
}

/// What a refit needs of a making besides its aims.
fn keeps(step: &Step) -> Value {
    json!({"flowers": step.set.flowers, "fruit": step.set.fruit, "heavy": step.set.heavy, "held": step.held,
        "kept": aims::wire(&step.kept)})
}

impl<H: Hands> Maker<'_, H> {
    /// Grows every seed once more and says what was found; the recipe is said
    /// to be `written` there. `looked` is whether a maker judged its parts.
    pub async fn finish(
        &self,
        m: &mut Making,
        args: &Value,
        looked: bool,
        written: &str,
    ) -> Result<Finished, Stop> {
        let (look, step) = m.step(args, "look")?;
        let barren = m.barren(step);
        let (asked, mut args) = (args, args.clone());
        belief::fruit(&mut args, barren);
        let (gaps, left) = (texts(&args, "gaps"), texts(&args, "left"));
        let stands = match looked {
            true => Some(belief::read(&args, &gaps)?),
            false => None,
        };
        let (family, set) = (step.family.clone(), step.set.clone());
        let (size, keeps) = (nodes(&step.metrics), keeps(step));
        m.set = set;
        let at = self.hands.now();
        let trees = SEEDS.map(|seed| seeded(&family, seed));
        let trees = self.hands.grown(size, &trees, m.set.heavy, None).await;
        m.book("check", self.hands.now() - at);
        let trees: BTreeMap<u32, Option<Flat>> = SEEDS.into_iter().zip(trees).collect();
        let grew: Vec<Flat> = trees.values().flatten().cloned().collect();
        let mut mean = super::sweep::mean(&grew);
        mean.insert(alike::APART.into(), alike::likest(&grew));
        let severe = severe(&trees, &m.aims);
        let belief = belief::of(stands.as_ref(), &severe, &gaps, barren);
        let when = m.set.flowers.or(m.set.fruit);
        let recipe = encoded(shown(&seeded(&family, SEEDS[0]), when));
        let steps: Vec<Value> = (m.steps.iter().enumerate())
            .map(|(i, s)| json!({"look": i + 1, "said": s.said, "aims": aims::record(&m.aims, &s.metrics)}))
            .collect();
        let spent: BTreeMap<_, _> = m.spent.iter().map(|(k, v)| (k, round(*v))).collect();
        let seconds = round(self.hands.now() - m.begun);
        let mut record = json!({
            "species": m.slug, "generator": GENERATOR, "age": family.age, "age_asked": m.target["age_asked"], "from": m.set.from,
            "look": look, "sheet": format!("look-{look}.jpg"), "seeds": SEEDS,
            "aims": aims::record(&m.aims, &mean), "severe": severe, "stands": args["stands"], "belief": belief, "gaps": gaps, "left": left,
            "seconds": seconds, "spent": spent, "steps": steps,
        });
        let faults = match severe.is_empty() {
            true => "No severe fault a number sees.".to_string(),
            false => format!("SEVERE: {}.", severe.join("; ")),
        };
        let answer = format!(
            "Written: {written}\nBelief: {belief}.\n{faults}\nAt {} seeds:\n{}{}{seconds} s since begin, {} looks.\n",
            grew.len(),
            aims::table(&m.aims, &mean),
            aims::boughs(&mean),
            m.steps.len()
        );
        // Asked the same again, this is the answer.
        (record["asked"], record["answer"]) = (asked.clone(), json!(answer));
        if let (Some(all), Value::Object(keeps)) = (record.as_object_mut(), keeps) {
            all.extend(keeps);
        }
        Ok(Finished {
            recipe,
            record,
            answer,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{plain, slug};

    #[test]
    fn a_species_has_one_spelling_and_a_photograph_any() {
        assert!(slug("english-yew").is_ok());
        assert!(slug("English-Yew").is_err() && slug("../yew").is_err());
        assert!(plain("Whole1.JPG").is_ok());
    }
}
