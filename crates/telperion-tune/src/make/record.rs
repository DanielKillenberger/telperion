//! What a making says first and leaves behind: the sheet's facts in few words,
//! the checks for severe faults, and the record beside the recipe.
use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{json, Value};

use super::aims::{self, read, round, Aim};
use super::alike::{self, apart, ALIKE};
use super::belief;
use super::keep::{self, Place};
use super::refit;
use super::room::Room;
use super::starts::{shown, Start};
use super::sweep::{grown, nodes};
use super::work::texts;
use super::{Making, SEEDS};
use crate::fit;
use crate::measure::{Flat, GENERATOR};
use crate::pictures::{seeded, Tile};
use crate::reply::{refuse, Stop};
use crate::session::write_json;

/// Refuses a slug or a file name that would leave its folder.
pub fn plain(name: &str) -> Result<(), Stop> {
    let part = |c: char| c.is_ascii_alphanumeric() || "-_.".contains(c);
    match !name.starts_with('.') && !name.is_empty() && name.chars().all(part) {
        true => Ok(()),
        false => Err(refuse("bad-name", format!("{name:?} is no plain name"))),
    }
}

/// The folder a new making of the species writes into: `made/<n>`.
pub fn fresh(folder: &Path) -> Result<Place, Stop> {
    let made = folder.join("made");
    let io = |e: std::io::Error| refuse("io", format!("{}: {e}", made.display()));
    std::fs::create_dir_all(&made).map_err(io)?;
    for n in 1.. {
        let at = made.join(n.to_string());
        match std::fs::create_dir(&at) {
            Ok(()) => {
                // Whoever looks for a tree left behind may have it this moment.
                if let Some(place) = keep::take(&at, true) {
                    return Ok(place);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(io(e)),
        }
    }
    unreachable!("a free number")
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

/// Grows every seed once more, writes the recipe and the record, and says
/// what was found. `looked` is whether a maker judged its parts.
pub(super) fn finish(
    m: &mut Making,
    args: &Value,
    looked: bool,
    room: &Room,
) -> Result<String, Stop> {
    let (look, step) = m.step(args, "look")?;
    let barren = step.set.barren && m.barren();
    let (asked, mut args) = (args, args.clone());
    belief::fruit(&mut args, barren);
    let (gaps, left) = (texts(&args, "gaps"), texts(&args, "left"));
    let stands = match looked {
        true => Some(belief::read(&args, &gaps)?),
        false => None,
    };
    let (family, set) = (step.family.clone(), step.set.clone());
    let (size, keeps) = (nodes(&step.metrics), refit::keeps(step));
    m.set = set;
    let heavy = m.set.heavy;
    let trees = m.timed("check", |_| {
        room.each(size, &SEEDS, |s| grown(&seeded(&family, *s), heavy))
    });
    let trees: BTreeMap<u32, Option<Flat>> = SEEDS.into_iter().zip(trees).collect();
    let grew: Vec<Flat> = trees.values().flatten().cloned().collect();
    let mut mean = super::sweep::mean(&grew);
    mean.insert(alike::APART.into(), alike::likest(&grew));
    let severe = severe(&trees, &m.aims);
    let belief = belief::of(stands.as_ref(), &severe, &gaps, barren);
    let recipe = m.place.at.join("family.json");
    write_json(
        &recipe,
        &fit::encoded(shown(
            &seeded(&family, SEEDS[0]),
            m.set.flowers.or(m.set.fruit),
        )),
    )?;
    let steps: Vec<Value> = (m.steps.iter().enumerate())
        .map(|(i, s)| json!({"look": i + 1, "said": s.said, "aims": aims::record(&m.aims, &s.metrics)}))
        .collect();
    let spent: BTreeMap<_, _> = m.spent.iter().map(|(k, v)| (k, round(*v))).collect();
    let mut record = json!({
        "species": m.slug, "generator": GENERATOR, "age": family.age, "age_asked": m.target["age_asked"], "from": m.set.from,
        "look": look, "sheet": format!("look-{look}.jpg"), "seeds": SEEDS,
        "aims": aims::record(&m.aims, &mean), "severe": severe, "stands": args["stands"], "belief": belief, "gaps": gaps, "left": left,
        "seconds": round(m.begun.elapsed().as_secs_f64()), "spent": spent, "steps": steps,
    });
    let faults = match severe.is_empty() {
        true => "No severe fault a number sees.".to_string(),
        false => format!("SEVERE: {}.", severe.join("; ")),
    };
    let answer = format!(
        "Written: {}\nBelief: {belief}.\n{faults}\nAt {} seeds:\n{}{} s since begin, {} looks.\n",
        recipe.display(),
        grew.len(),
        aims::table(&m.aims, &mean),
        round(m.begun.elapsed().as_secs_f64()),
        m.steps.len()
    );
    // Asked the same again, this is the answer.
    (record["asked"], record["answer"]) = (asked.clone(), json!(answer));
    if let (Some(all), Value::Object(keeps)) = (record.as_object_mut(), keeps) {
        all.extend(keeps);
    }
    write_json(&m.place.at.join(keep::RECORD), &record)?;
    Ok(answer)
}
