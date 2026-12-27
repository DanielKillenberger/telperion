//! What a making says first and leaves behind: the sheet's facts in few words,
//! the checks for severe faults, and the record beside the recipe.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use telperion_core::params;

use super::aims::{self, read, round, Aim};
use super::refit;
use super::room::Room;
use super::starts::{shown, Start};
use super::sweep::{grown, nodes};
use super::work::texts;
use super::{Making, SEEDS};
use crate::measure::{Flat, GENERATOR};
use crate::pictures::{seeded, Tile};
use crate::reply::{refuse, Stop};
use crate::session::write_json;

/// The folder a new making of the species writes into: `made/<n>`.
pub fn fresh(folder: &Path) -> Result<PathBuf, Stop> {
    let made = folder.join("made");
    let io = |e: std::io::Error| refuse("io", format!("{}: {e}", made.display()));
    std::fs::create_dir_all(&made).map_err(io)?;
    for n in 1.. {
        let at = made.join(n.to_string());
        match std::fs::create_dir(&at) {
            Ok(()) => return Ok(at),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(io(e)),
        }
    }
    unreachable!("a free number")
}

/// The groups of a sheet that are told in words, and how many sayings each.
const WORDS: [&str; 7] = [
    "habit",
    "trunk",
    "limbs_open",
    "bark_at_age",
    "leaf_size",
    "leaf_arrangement",
    "flower_or_fruit",
];
const SAYINGS: usize = 3;
const ROOM: usize = 160;

fn short(text: &str) -> String {
    text.chars().take(ROOM).collect()
}

fn said(group: &Value) -> Vec<String> {
    let all = group["says"].as_array().into_iter().flatten();
    let words = all.filter_map(|s| s["value"].as_str().or(s["quote"].as_str()));
    words.take(SAYINGS).map(short).collect()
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
    for group in WORDS {
        let told = said(&target["target"][group]);
        if !told.is_empty() {
            out += &format!("{group}: {}\n", told.join(" | "));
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
            "- {slot}: {}; {}; usable: {}\n",
            told("shows"),
            told("stand"),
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

/// The least two seeds of one species differ by, as the mean difference of
/// their outlines and proportions.
const ALIKE: f64 = 0.03;

/// How differently two trees are built: the mean difference of their crown's
/// width in five heights and of their height, as shares.
fn apart(a: &Flat, b: &Flat) -> f64 {
    let both = |name: &str| read(a, name).zip(read(b, name));
    let mut off: Vec<f64> = (aims::OUTLINE.iter())
        .filter_map(|o| both(o).map(|(x, y)| (x - y).abs()))
        .collect();
    off.extend(both("height_m").map(|(x, y)| (x / y.max(1e-6)).ln().abs()));
    off.iter().sum::<f64>() / off.len().max(1) as f64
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
/// what was found.
pub(super) fn finish(m: &mut Making, args: &Value, room: &Room) -> Result<String, Stop> {
    let (gaps, left) = (texts(args, "gaps"), texts(args, "left"));
    let look = args["look"].as_u64().unwrap_or(m.steps.len() as u64);
    let family = m.step(Some(look))?.family.clone();
    let size = nodes(&m.step(Some(look))?.metrics);
    let heavy = m.heavy;
    let trees = m.timed("check", |_| {
        room.each(size, &SEEDS, |s| grown(&seeded(&family, *s), heavy))
    });
    let trees: BTreeMap<u32, Option<Flat>> = SEEDS.into_iter().zip(trees).collect();
    let grew: Vec<Flat> = trees.values().flatten().cloned().collect();
    let mean = super::sweep::mean(&grew);
    let severe = severe(&trees, &m.aims);
    let recipe = m.made.join("family.json");
    write_json(
        &recipe,
        &params::saved::stated(&shown(&seeded(&family, SEEDS[0]), m.flowers)),
    )?;
    let steps: Vec<Value> = (m.steps.iter().enumerate())
        .map(|(i, s)| json!({"look": i + 1, "said": s.said, "aims": aims::record(&m.aims, &s.metrics)}))
        .collect();
    let spent: BTreeMap<_, _> = m.spent.iter().map(|(k, v)| (*k, round(*v))).collect();
    let mut record = json!({
        "species": m.slug, "generator": GENERATOR, "age": family.age, "age_asked": m.target["age_asked"], "from": m.from,
        "look": look, "sheet": format!("look-{look}.jpg"), "seeds": SEEDS,
        "aims": aims::record(&m.aims, &mean), "severe": severe, "gaps": gaps, "left": left,
        "seconds": round(m.begun.elapsed().as_secs_f64()), "spent": spent, "steps": steps,
    });
    if let (Some(all), Value::Object(keeps)) =
        (record.as_object_mut(), refit::keeps(m, look as usize))
    {
        all.extend(keeps);
    }
    write_json(&m.made.join("record.json"), &record)?;
    let faults = match severe.is_empty() {
        true => "No severe fault a number sees.".to_string(),
        false => format!("SEVERE: {}.", severe.join("; ")),
    };
    Ok(format!(
        "Written: {}\n{faults}\nAt {} seeds:\n{}{} s since begin, {} looks.\n",
        recipe.display(),
        grew.len(),
        aims::table(&m.aims, &mean),
        round(m.begun.elapsed().as_secs_f64()),
        m.steps.len()
    ))
}
