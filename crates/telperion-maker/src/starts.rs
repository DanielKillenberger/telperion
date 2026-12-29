//! The trees a species may start from: the shipped presets of real species and
//! the accepted trees.
use std::sync::{Mutex, OnceLock};

use serde_json::Value;
use telperion_core::{blend, params, Family};

use super::aims::read;
use super::sweep::{Sweep, HEAVY};
use super::{seeded, tint, Grower, SEEDS};
use crate::reply::{refuse, Refusal, Stop};
use crate::rows::{self, Change};

pub struct Start {
    pub id: String,
    pub family: Family,
    /// What each row does to it, once read.
    pub sweep: OnceLock<Sweep>,
    /// Held by the one who reads it, so nobody else does the same meanwhile.
    pub reading: Mutex<()>,
}

impl Start {
    /// A start stands in midsummer, in full leaf, whatever season it was
    /// accepted in.
    pub fn new(id: &str, mut family: Family) -> Self {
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
    pub async fn trunk(&self, hands: &impl Grower) -> Option<f64> {
        match self.sweep.get() {
            Some(sweep) => read(&sweep.base, "trunk_m"),
            None => {
                let first = seeded(&self.family, SEEDS[0]);
                read(&hands.one(HEAVY, &first, true).await?, "trunk_m")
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
}

/// `family` as it stands at `at`, a share of the year.
pub fn shown(family: &Family, at: Option<f64>) -> Family {
    let mut family = family.clone();
    family.bloom.display_phase = at.unwrap_or(SUMMER).rem_euclid(1.0);
    family
}

/// Midsummer, as a share of the year.
const SUMMER: f64 = 0.5;

/// FNV-1a of a text.
pub fn digest(text: &str) -> String {
    let mix = |h: u64, b: u8| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    format!("{:016x}", text.bytes().fold(0xcbf2_9ce4_8422_2325, mix))
}

/// The catalogue's number of its first real species; the baseline and the
/// legends stand before it.
const SPECIES: u32 = 3;

/// Every start: the accepted trees `saved`, and the shipped presets of real
/// species of no such name.
pub fn all(saved: Vec<Start>) -> Vec<Start> {
    let mut out = saved;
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

/// The point between the starts `named`, each with its weight, at `age`. The
/// one of the largest share lends its wood, so two of equal shares are refused.
pub fn between(starts: &[Start], from: &[(String, f64)], age: f64) -> Result<Family, Stop> {
    let lead = first(from);
    let most = from.iter().map(|f| f.1).fold(0.0, f64::max);
    if from.iter().filter(|f| f.1 == most).count() > 1 {
        let why = "two starts weigh the same: the heavier lends its wood, so give more to the one whose timber is nearer the species'";
        return Err(refuse("equal-starts", why));
    }
    let mut points = Vec::new();
    for (id, weight) in from {
        points.push((&named(starts, id)?.family, *weight));
    }
    let bad = |why: String| refuse("bad-start", why);
    let mut family = blend::centroid(&points).map_err(|e| bad(e.to_string()))?;
    family.age = age;
    // Physiology between two species is measured of neither.
    family.traits.wood = named(starts, lead)?.family.traits.wood;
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

/// When the fruit of `family` hangs ripe, a share of the year.
pub fn ripe(family: &Family) -> f64 {
    (family.bloom.opens + family.bloom.ripens()).rem_euclid(1.0)
}

/// Has the tree bear the fruit `stated`: when it hangs ripe and until when, its
/// size, its colour and how many hang together. It ripens from the flowers that
/// stand open at `flowers`; where nobody tells when, they are set back from the
/// harvest by the time the start's own fruit takes. What the rows of a fruit do
/// not reach comes back in words.
pub fn fruiting(
    family: &mut Family,
    stated: &Value,
    flowers: Option<f64>,
) -> Result<(f64, Vec<String>), Stop> {
    let usage = || {
        let all = "at, flowers, until, long_m, wide_m, colour, together";
        Stop::Usage(format!(
            "fruit is {{{all}}}; its times are shares of the year"
        ))
    };
    let time = |name: &str| match &stated[name] {
        Value::Null => Ok(None),
        told => told
            .as_f64()
            .filter(|t| (0.0..=1.0).contains(t))
            .map(Some)
            .ok_or_else(usage),
    };
    let (flowers, until) = (flowers.or(time("flowers")?), time("until")?);
    let number = |name: &str| stated[name].as_f64().filter(|n| *n > 0.0).ok_or_else(usage);
    let at = time("at")?.ok_or_else(usage)?;
    let (long, wide) = (number("long_m")?, number("wide_m")?);
    let colour = stated["colour"].as_str().and_then(tint::colour);
    let colour = colour.ok_or_else(usage)?;
    let own = family.bloom.ripens() - 0.5 * family.bloom.lasts;
    let stays = until.map(|gone| (gone - at).rem_euclid(1.0));
    // Flowers nobody dated wait until the last year's fruit has fallen.
    let own = stays.map_or(own, |stays| own.min(1.0 - stays - 0.5 * family.bloom.lasts));
    let middle = flowers.unwrap_or(at - own).rem_euclid(1.0);
    flowering(family, Some(middle));
    let ripe = (at - middle).rem_euclid(1.0);
    let mut to = family.clone();
    let bloom = &mut to.bloom;
    if flowers.is_some() || until.is_some() {
        bloom.ripen(ripe, stays.map(|stays| ripe + stays));
    }
    bloom.fruit_set = bloom.fruit_set.max(SET);
    let few = || Stop::Usage("fruit.together counts from 1".into());
    if let Some(together) = stated["together"].as_f64() {
        let together = Some(together).filter(|n| *n >= 1.0).ok_or_else(few)?;
        // A cluster of many flowers keeps few of them; one of few gets more.
        bloom.florets = bloom.florets.max(together);
        bloom.fruit_set = together / bloom.florets;
    }
    bloom.ovary_expansion = 0.5 * wide / bloom.petal_length;
    bloom.axial_expansion = long / wide;
    let m = &mut to.material;
    [m.fruit_red, m.fruit_green, m.fruit_blue] = colour;
    let (made, mut short) = bounded(family, &to)?;
    *family = made;
    let bloom = &family.bloom;
    if let Some(gone) = until {
        let falls = (bloom.opens + bloom.falls()).rem_euclid(1.0);
        if apart(falls, gone) > 0.01 {
            short.push(format!("the last have fallen at {falls:.3}, not {gone:.3}"));
        }
    }
    let shown = if bloom.hangs_ripe(ripe) {
        at
    } else {
        self::ripe(family)
    };
    Ok((shown, short))
}

/// How far two times of the year lie apart, the shorter way round.
fn apart(a: f64, b: f64) -> f64 {
    let ahead = (a - b).rem_euclid(1.0);
    ahead.min(1.0 - ahead)
}

/// `to` with every row that differs from `was` held inside its bounds, and what
/// that kept from being as told.
fn bounded(was: &Family, to: &Family) -> Result<(Family, Vec<String>), Stop> {
    let (mut changes, mut short) = (Vec::new(), Vec::new());
    for row in rows::live().filter(|e| e.get(was).number() != e.get(to).number()) {
        let (value, bounds) = (row.get(to).number().unwrap_or_default(), row.info().bounds);
        let held = value.clamp(bounds.low, bounds.high);
        if (held - value).abs() > 1e-9 {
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
    use serde_json::json;

    use super::*;

    fn drawn(family: &Family) -> Result<telperion_core::mesh::TreeMesh, String> {
        telperion_core::mesh::drawn(family).map_err(|e| e.to_string())
    }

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
        let even = starts.each_ref().map(|s| (s.id.clone(), 0.5));
        assert!(between(&starts, &even, 40.0).is_err(), "no order decides");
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

    /// Open flowers and hanging fruit of `family` at `at`.
    fn organs(family: &Family, at: f64) -> [usize; 2] {
        let mesh = drawn(&seeded(&shown(family, Some(at)), 1)).unwrap();
        let organ = mesh.organ.unwrap();
        [0, 1].map(|n| {
            organ
                .instances
                .development
                .iter()
                .filter(|d| d[n] > 128)
                .count()
        })
    }

    #[test]
    fn an_apple_flowers_in_spring_and_is_ripe_in_autumn() {
        let mut apple = params::by_identity("yoshino-cherry").unwrap();
        apple.age = 12.0;
        let (flowers, ripe) = (0.33, 0.735);
        let stated = json!({"at": ripe, "long_m": 0.07, "wide_m": 0.075, "colour": "#aa2010"});
        assert_eq!(
            fruiting(&mut apple, &stated, Some(flowers)).unwrap().1,
            [""; 0]
        );
        assert!(organs(&apple, flowers)[0] > 0, "it flowers in spring");
        let (green, full) = (organs(&apple, 0.45)[1], organs(&apple, ripe)[1]);
        assert!(full > 0 && green < full, "{full} hang in autumn");
        assert!((super::ripe(&apple) - ripe).abs() < 1e-9);
        let mut told = stated.clone();
        (told["flowers"], told["until"]) = (json!(flowers), json!(0.8));
        fruiting(&mut apple, &told, None).unwrap();
        assert!(organs(&apple, ripe)[1] > 0 && organs(&apple, 0.82)[1] == 0);
        // A harvest three days after the flower is no fruit's.
        told["at"] = json!(flowers + 0.01);
        let short = fruiting(&mut apple, &told, None).unwrap().1;
        assert!(short[0].starts_with("/bloom/fruitRipening"), "{short:?}");
        // A fruit that is told to hang on into the next flowers is a gap.
        (told["at"], told["until"]) = (json!(0.7), json!(0.4));
        let short = fruiting(&mut apple, &told, None).unwrap().1;
        assert!(short.iter().any(|s| s.starts_with("the last")), "{short:?}");
        told["until"] = json!("October");
        assert!(fruiting(&mut apple, &told, None).is_err());
    }

    #[test]
    fn a_fruit_keeps_every_date_that_can_be_kept() {
        for (flowers, at, until) in [
            (Some(0.33), 0.42, None),         // A month after its flower.
            (Some(0.6), 0.0, Some(0.1)),      // At New Year.
            (Some(0.33), 0.735, Some(0.785)), // The last falls soon after.
            (Some(0.3), 0.7, Some(0.735)),    // As short as a fruit can hang.
            (Some(0.3), 0.38, Some(0.65)),    // Ripe as soon as one can be.
            (None, 0.6, Some(0.45)),          // Held until the next flowers.
            (None, 0.6, Some(0.15)),          // Held long, and no flower dated.
        ] {
            let mut tree = params::by_identity("yoshino-cherry").unwrap();
            (tree.bloom.lasts, tree.bloom.stagger) = (0.1, 0.5);
            let fruit = json!({"at": at, "flowers": flowers, "until": until,
                "long_m": 0.03, "wide_m": 0.02, "colour": "#aa2010"});
            let (shown, short) = fruiting(&mut tree, &fruit, None).unwrap();
            assert_eq!((shown, short), (at, Vec::<String>::new()), "{fruit}");
        }
    }

    #[test]
    fn fruit_hangs_when_it_is_said_to_and_no_flower_with_it() {
        let organs = |family: &Family, at: f64| {
            let mesh = drawn(&seeded(&shown(family, Some(at)), 1)).unwrap();
            mesh.organ.map_or(0, |o| o.instances.len())
        };
        let mut cherry = params::by_identity("yoshino-cherry").unwrap();
        cherry.age = 12.0;
        let stated = json!({"at": 0.6, "long_m": 0.03, "wide_m": 0.02, "colour": "#aa2010"});
        let (at, short) = fruiting(&mut cherry, &stated, None).unwrap();
        assert!((at - 0.6).abs() < 1e-9 && short.is_empty());
        let mut melon = stated.clone();
        melon["wide_m"] = json!(9.0);
        assert_eq!(
            fruiting(&mut cherry.clone(), &melon, None).unwrap().1.len(),
            2
        );
        let hangs = organs(&cherry, 0.6);
        let mut alone = cherry.clone();
        let mut one = stated.clone();
        one["together"] = json!(1);
        fruiting(&mut alone, &one, None).unwrap();
        assert!((alone.bloom.fruit_set * alone.bloom.florets - 1.0).abs() < 1e-9);
        assert!(organs(&alone, 0.6) < hangs && organs(&alone, 0.6) > 0);
        assert!((ripe(&cherry) - 0.6).abs() < 1e-9);
        cherry.bloom.fruit_set = 0.0;
        assert!(hangs > organs(&cherry, 0.6));
        assert!(organs(&cherry, 0.97) < hangs);
    }
}
