//! The trees a species may start from: the shipped presets of real species and
//! the accepted trees kept as saved documents beside the target sheets.
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

use serde_json::{json, Value};
use telperion_core::{blend, params, Family};

use super::aims::read;
use super::room::Room;
use super::sweep::{self, Row, Sweep, HEAVY};
use super::{tint, SEEDS};
use crate::measure::GENERATOR;
use crate::pictures::seeded;
use crate::reply::{refuse, Refusal, Stop};
use crate::rows::{self, Change};
use crate::session::{read_json, write_json};

pub struct Start {
    pub id: String,
    pub family: Family,
    /// What each row does to it, once read.
    pub sweep: OnceLock<Sweep>,
    /// Held by the one who reads it, so nobody else does the same meanwhile.
    reading: Mutex<()>,
}

impl Start {
    /// A start stands in midsummer, in full leaf, whatever season it was
    /// accepted in.
    fn new(id: &str, mut family: Family) -> Self {
        family.bloom.display_phase = SUMMER;
        let id = id.to_string();
        Self {
            id,
            family,
            sweep: OnceLock::new(),
            reading: Mutex::default(),
        }
    }

    /// How thick its trunk is.
    pub fn trunk(&self, room: &Room) -> Option<f64> {
        match self.sweep.get() {
            Some(sweep) => read(&sweep.base, "trunk_m"),
            None => {
                let first = seeded(&self.family, SEEDS[0]);
                read(&room.one(HEAVY, || sweep::grown(&first, true))?, "trunk_m")
            }
        }
    }

    /// Its flower clusters in few words; nothing where it bears none.
    pub fn flowers(&self) -> Option<String> {
        let b = &self.family.bloom;
        let bears = b.flowering + b.old_wood_flowering + b.lateral_flowering > 0.0;
        let long = 100.0 * b.rachis;
        bears.then(|| format!("{:.0} on {long:.0} cm", b.florets))
    }

    /// Reads what each row does to the start, from `folder` where it was read
    /// before; an older generator's reading still tells the solver where to
    /// begin, and it corrects itself as it goes. `anew` reads it for this one.
    pub fn learn(&self, rows: &[Row], folder: &Path, room: &Room, anew: bool) -> Result<(), Stop> {
        let reading = self.reading.lock();
        let _reading = reading.unwrap_or_else(PoisonError::into_inner);
        if self.sweep.get().is_some() {
            return Ok(());
        }
        let point = json!([params::metadata(&self.family), sweep::scale(rows)]);
        let key = digest(&point.to_string());
        let at = folder.join(format!("{}-{GENERATOR}-{key}{SWEEP}", self.id));
        let older = || (!anew).then(|| newest(folder, &self.id)).flatten();
        let kept = read_json(&at).ok().or_else(older);
        let kept = kept.and_then(|v| Sweep::unwire(&v));
        let swept = match kept {
            Some(kept) => kept,
            None => {
                eprintln!("tune: reading what each parameter does to {}", self.id);
                let swept = sweep::sweep(&self.family, rows, SEEDS[0], room);
                let swept = swept.map_err(|why| refuse("build-refused", why))?;
                write_json(&at, &swept.wire())?;
                swept
            }
        };
        self.sweep.get_or_init(|| swept);
        Ok(())
    }
}

/// The last sweep of the start `id`, by whichever generator.
fn newest(folder: &Path, id: &str) -> Option<Value> {
    let ours = |name: &str| {
        let rest = name.strip_prefix(id).and_then(|n| n.strip_prefix('-'));
        // The generator's name and the digest are both sixteen letters.
        rest.is_some_and(|r| r.len() == 33 + SWEEP.len() && r.ends_with(SWEEP))
    };
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let last = files
        .filter(|f| ours(&f.file_name().to_string_lossy()))
        .max_by_key(|f| f.metadata().and_then(|m| m.modified()).ok())?;
    read_json(&last.path()).ok()
}

/// `family` as it stands at `at`, a share of the year.
pub fn shown(family: &Family, at: Option<f64>) -> Family {
    let mut family = family.clone();
    family.bloom.display_phase = at.unwrap_or(SUMMER).rem_euclid(1.0);
    family
}

/// Midsummer, as a share of the year.
const SUMMER: f64 = 0.5;
const SWEEP: &str = ".sweep.json";

/// FNV-1a of a text.
pub fn digest(text: &str) -> String {
    let mix = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    format!("{:016x}", text.bytes().fold(0xcbf2_9ce4_8422_2325, mix))
}

/// The folder of accepted trees beside the species' own.
pub const FOLDER: &str = "_starts";
const ENDING: &str = ".family.json";
/// The catalogue's number of its first real species; the baseline and the
/// legends stand before it.
const SPECIES: u32 = 3;

fn saved(folder: &Path) -> Vec<Start> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Some(id) = name.strip_suffix(ENDING) else {
            continue;
        };
        let bytes = std::fs::read(entry.path()).unwrap_or_default();
        match params::saved::read(&bytes) {
            Ok(family) => out.push(Start::new(id, family)),
            Err(why) => eprintln!("tune: {name} is no start: {why}"),
        }
    }
    out
}

/// Every start, an accepted tree in place of a preset of its name.
pub fn all(species: &Path) -> Vec<Start> {
    let mut out = saved(&species.join(FOLDER));
    for (number, id, ..) in params::CATALOGUE {
        if *number < SPECIES || out.iter().any(|s| s.id == *id) {
            continue;
        }
        if let Ok(family) = params::by_identity(id) {
            out.push(Start::new(id, family));
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// Where the picture of every start is kept, by what they are.
pub fn gallery(folder: &Path, starts: &[Start]) -> PathBuf {
    let points: Vec<_> = starts.iter().map(|s| params::metadata(&s.family)).collect();
    let key = digest(&json!(points).to_string());
    folder.join(format!("begin-{GENERATOR}-{key}.jpg"))
}

/// The start called `id`.
pub fn named<'a>(starts: &'a [Start], id: &str) -> Result<&'a Start, Stop> {
    let held = starts.iter().find(|s| s.id == id);
    Ok(held.ok_or_else(|| {
        let known: Vec<&str> = starts.iter().map(|s| s.id.as_str()).collect();
        Refusal::new("unknown-start", format!("{id} is none of {known:?}"))
    })?)
}

/// The start of the largest share in `from`.
pub fn first(from: &[(String, f64)]) -> &str {
    let most = from.iter().max_by(|a, b| a.1.total_cmp(&b.1));
    most.map_or("", |(id, _)| id)
}

/// The point between the starts `named`, each with its weight, at `age`.
pub fn between(starts: &[Start], from: &[(String, f64)], age: f64) -> Result<Family, Stop> {
    let mut points = Vec::new();
    for (id, weight) in from {
        points.push((&named(starts, id)?.family, *weight));
    }
    let bad = |why: String| refuse("bad-start", why);
    let mut family = blend::centroid(&points).map_err(|e| bad(e.to_string()))?;
    family.age = age;
    // Physiology between two species is measured of neither.
    family.traits.wood = named(starts, first(from))?.family.traits.wood;
    let judged = family.validate();
    judged.map_err(|e| bad(format!("at age {age}: {e}")))?;
    Ok(family)
}

/// Gives the petals the colour `#rrggbb`, as a photograph shows it.
pub fn petals(family: &mut Family, colour: &str) -> Result<(), Stop> {
    let read = tint::colour(colour);
    let [r, g, b] = read.ok_or_else(|| Stop::Usage("a flower's colour is #rrggbb".into()))?;
    let m = &mut family.material;
    (m.bloom_front_red, m.bloom_front_green, m.bloom_front_blue) = (r, g, b);
    (m.bloom_back_red, m.bloom_back_green, m.bloom_back_blue) = (r, g, b);
    Ok(())
}

/// Why a maker may leave fruit out.
pub const FRUITLESS: [&str; 2] = ["season", "unseen"];

/// Whether the maker has the tree bear fruit; else it says why it does not.
pub fn fruits(stated: &Value) -> Result<bool, Stop> {
    let alone = stated.as_object().is_some_and(|all| all.len() == 1);
    match stated["none"].as_str() {
        Some(why) if FRUITLESS.contains(&why) && alone => Ok(false),
        None if stated.is_object() && stated["none"].is_null() => Ok(true),
        _ => Err(Stop::Usage(format!(
            "fruit is asked of every tree: {{at, long_m, wide_m, colour, together}}, or {{none}} alone with one of {FRUITLESS:?}"
        ))),
    }
}

/// The share of a year from a tree's first open flower to its ripe fruit.
fn ripens(family: &Family) -> f64 {
    let bloom = &family.bloom;
    // The middle flower's ovary begins at three quarters of its flowering and
    // hangs ripe halfway from there to a year after it opened.
    let life = bloom.lasts * (1.0 - 0.5 * bloom.stagger);
    0.75 * life + RIPE * (1.0 - 0.75 * life) + 0.5 * (bloom.lasts - life)
}

/// When the fruit of `family` hangs ripe, a share of the year.
pub fn ripe(family: &Family) -> f64 {
    (family.bloom.opens + ripens(family)).rem_euclid(1.0)
}

/// Has the tree bear the fruit `stated`: when it hangs ripe, its size, its
/// colour and how many hang together. It flowers as long before as the engine's fruit takes to ripen. What
/// the rows of a fruit do not reach comes back in words.
pub fn fruiting(family: &mut Family, stated: &Value) -> Result<(f64, Vec<String>), Stop> {
    let usage = || Stop::Usage("fruit is {at, long_m, wide_m, colour, together}".into());
    let number = |name: &str| stated[name].as_f64().filter(|n| *n > 0.0).ok_or_else(usage);
    let (at, long, wide) = (number("at")?, number("long_m")?, number("wide_m")?);
    let colour = stated["colour"].as_str().and_then(tint::colour);
    let colour = colour.ok_or_else(usage)?;
    let flowers = at - ripens(family) + 0.5 * family.bloom.lasts;
    flowering(family, Some(flowers.rem_euclid(1.0)));
    let mut to = family.clone();
    let bloom = &mut to.bloom;
    bloom.fruit_set = bloom.fruit_set.max(SET);
    if let Some(together) = stated["together"].as_f64().filter(|n| *n >= 1.0) {
        // A cluster of many flowers keeps few of them; one of few gets more.
        bloom.florets = bloom.florets.max(together);
        bloom.fruit_set = together / bloom.florets;
    }
    bloom.ovary_expansion = 0.5 * wide / bloom.petal_length;
    bloom.axial_expansion = long / wide;
    let m = &mut to.material;
    [m.fruit_red, m.fruit_green, m.fruit_blue] = colour;
    let (made, short) = bounded(family, &to)?;
    *family = made;
    Ok((at, short))
}

/// `to` with every row that differs from `was` held inside its bounds, and what
/// that kept from being as told.
fn bounded(was: &Family, to: &Family) -> Result<(Family, Vec<String>), Stop> {
    let (mut changes, mut short) = (Vec::new(), Vec::new());
    for row in rows::live().filter(|e| e.get(was).number() != e.get(to).number()) {
        let (value, bounds) = (row.get(to).number().unwrap_or_default(), row.info().bounds);
        let held = value.clamp(bounds.low, bounds.high);
        if held != value {
            short.push(format!("{} stands at {held}, not {value:.3}", row.path()));
        }
        changes.push(Change {
            path: row.path().into(),
            kind: row.get(to).kind(),
            value: Some(held),
        });
    }
    Ok((rows::lay(was, &changes)?, short))
}

/// Where a ripe fruit hangs in its time from the flower's end to a year on.
const RIPE: f64 = 0.55;
/// The least share of flowers that set fruit where a tree is to show it.
const SET: f64 = 0.4;

/// Has the tree flower round `at`, a share of the year; with none, it bears
/// no flowers. It is made in summer leaf either way.
pub fn flowering(family: &mut Family, at: Option<f64>) {
    let bloom = &mut family.bloom;
    match at {
        Some(at) => {
            bloom.opens = (at - 0.5 * bloom.lasts).rem_euclid(1.0);
            // A tree of a start that never flowers would bear none.
            if bloom.flowering + bloom.old_wood_flowering + bloom.lateral_flowering == 0.0 {
                bloom.flowering = 1.0;
            }
        }
        None => {
            (bloom.flowering, bloom.old_wood_flowering) = (0.0, 0.0);
            bloom.lateral_flowering = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mix_keeps_the_wood_of_its_largest_share() {
        let start = |id: &str| Start::new(id, params::by_identity(id).unwrap());
        let starts = [start("norway-spruce"), start("european-beech")];
        let of = |beech: f64| {
            let from = [(starts[0].id.clone(), 1.0), (starts[1].id.clone(), beech)];
            between(&starts, &from, 40.0).unwrap().traits.wood
        };
        let own = |n: usize| format!("{:?}", starts[n].family.traits.wood);
        assert_ne!(own(0), own(1));
        assert_eq!(format!("{:?}", of(0.5)), own(0));
        assert_eq!(format!("{:?}", of(2.0)), own(1));
    }

    #[test]
    fn a_maker_says_of_fruit_what_hangs_or_why_none_does() {
        let told = |stated: Value| fruits(&stated).ok();
        assert_eq!(told(json!({"at": 0.7})), Some(true));
        assert_eq!(told(json!({"none": "unseen"})), Some(false));
        for silent in [json!(null), json!({"none": "forgot"}), json!({"none": 1})] {
            assert_eq!(told(silent), None);
        }
    }

    #[test]
    fn fruit_hangs_when_it_is_said_to_and_no_flower_with_it() {
        let organs = |family: &Family, at: f64| {
            let mesh = crate::stage::grown(&seeded(&shown(family, Some(at)), 1)).unwrap();
            mesh.organ.map_or(0, |o| o.instances.len())
        };
        let mut cherry = params::by_identity("yoshino-cherry").unwrap();
        cherry.age = 12.0;
        let stated = json!({"at": 0.6, "long_m": 0.03, "wide_m": 0.02, "colour": "#aa2010"});
        assert_eq!(fruiting(&mut cherry, &stated).unwrap(), (0.6, vec![]));
        let mut melon = stated.clone();
        melon["wide_m"] = json!(9.0);
        assert_eq!(fruiting(&mut cherry.clone(), &melon).unwrap().1.len(), 2);
        let hangs = organs(&cherry, 0.6);
        let mut alone = cherry.clone();
        let mut one = stated.clone();
        one["together"] = json!(1);
        fruiting(&mut alone, &one).unwrap();
        assert!((alone.bloom.fruit_set * alone.bloom.florets - 1.0).abs() < 1e-9);
        assert!(organs(&alone, 0.6) < hangs && organs(&alone, 0.6) > 0);
        assert!((ripe(&cherry) - 0.6).abs() < 1e-9);
        cherry.bloom.fruit_set = 0.0;
        assert!(hangs > organs(&cherry, 0.6));
        assert!(organs(&cherry, 0.97) < hangs);
    }
}
