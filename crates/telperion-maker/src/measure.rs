//! What a point measures: the species metrics the core's own tooling takes
//! of a built tree, the crown's profile, and both across the brief's seeds.
//! A build the generator refuses is an answer, not a failure of the harness.
use std::collections::BTreeMap;

use serde_json::{json, Value};
use telperion_core::pipeline::Detail;
use telperion_core::{foliage::Instances, Family};

use crate::{layers, sky};

// The metrics are the core example's module, read where it lives.
#[allow(dead_code)]
#[path = "../../telperion-core/examples/species_metrics/mod.rs"]
mod species_metrics;

/// The generator this build measures with (`build.rs`).
pub const GENERATOR: &str = env!("TUNE_GENERATOR");
/// The height bands a crown's profile is read in.
pub const BANDS: usize = 10;
/// The statuses under which the metrics module states a number.
const STATED: [&str; 3] = ["measured", "measured_proxy", "estimated"];

/// How far `value` lies outside `[low, high]`, in widths of the range;
/// zero inside. Where the range is a point the gap is told in the point's
/// own magnitude, and as it stands where that point is zero.
fn distance(value: f64, [low, high]: [f64; 2]) -> f64 {
    let gap = (low - value).max(value - high).max(0.0);
    let scale = [high - low, low.abs()].into_iter().find(|s| *s > 0.0);
    gap / scale.unwrap_or(1.0)
}

/// Every metric of a measurement by name, none where it could not be taken.
pub type Flat = BTreeMap<String, Option<f64>>;

/// The crown's width in each of `BANDS` equal height bands, as shares of
/// the tree's height: where the leaves stand, read the way the crown's own
/// width is (the wider of its two horizontal spans).
fn profile(leaves: &Instances, ground: f64, height: f64) -> Vec<f64> {
    let mut spans = [[
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ]; BANDS];
    for index in 0..leaves.len() {
        let at = leaves.position(index);
        let band = (((at.y - ground) / height) * BANDS as f64).floor();
        let s = &mut spans[(band.max(0.0) as usize).min(BANDS - 1)];
        *s = [
            s[0].min(at.x),
            s[1].max(at.x),
            s[2].min(at.z),
            s[3].max(at.z),
        ];
    }
    spans
        .iter()
        .map(|s| match s[0].is_finite() {
            true => (s[1] - s[0]).max(s[3] - s[2]) / height,
            false => 0.0,
        })
        .collect()
}

/// The share of the height the crown is widest at: the middle of its widest
/// band, the lowest of equals.
fn widest(bands: &[f64]) -> Value {
    let most = bands.iter().copied().fold(0.0, f64::max);
    match bands.iter().position(|b| *b == most && most > 0.0) {
        Some(at) => json!({"value": (at as f64 + 0.5) / BANDS as f64, "status": "measured"}),
        None => json!({"status": "unavailable"}),
    }
}

/// One specimen of `family` built through the pipeline and measured, with
/// its crown's profile and the time it took.
pub fn specimen(family: &Family) -> Result<Value, String> {
    species_metrics::specimen(family).map(profiled)
}

/// The same read off the grown tree without its mesh, for a search; the leaf
/// area is the whole tree's though `detail` keeps a share of its leaves.
fn outline(family: &Family, detail: Detail) -> Result<Flat, String> {
    let built = species_metrics::outline(family, detail)?;
    let whole = |name: &str| {
        let kept = built.metrics[name]["value"].as_f64();
        kept.map(|area| area / detail.foliage_prefix)
    };
    let (leaf, area) = (whole("leaf_area_m2"), whole("foliage_area_m2"));
    let outline = area.and_then(|area| sky::shares(&built.leaves, area));
    let layers = layers::share(&built.leaves);
    let mut read = flat(&profiled(built));
    read.insert("leaf_area_m2".into(), leaf);
    read.insert("foliage_area_m2".into(), area);
    read.insert("crown_sky_share".into(), outline.map(|o| o.sky));
    read.insert("crown_shoot_share".into(), outline.map(|o| o.shoots));
    read.insert("crown_layers".into(), layers);
    Ok(read)
}

/// How a heavy tree is read: it grows in half the time and a quarter of the
/// memory; a lime of 1.2 million nodes kept its measures within five
/// hundredths, the width of its lowest tenth but for a fifth of the height.
const SPARING: Detail = Detail {
    min_wood_radius: 0.002,
    foliage_prefix: 0.2,
};

/// What `family` measures for a search; a tree known to be heavy is read
/// `sparing`.
pub fn tree(family: &Family, sparing: bool) -> Result<Flat, String> {
    outline(family, if sparing { SPARING } else { Detail::FULL })
}

fn profiled(built: species_metrics::Specimen) -> Value {
    let mut m = built.metrics;
    if let Some(height) = m["height_m"]["value"].as_f64().filter(|h| *h > 0.0) {
        let bands = profile(&built.leaves, built.ground, height);
        m["crown_widest_share"] = widest(&bands);
        m["crown_profile"] = json!(bands);
    }
    m["build_ms"] = json!(built.build_ms);
    m
}

/// A specimen's metrics by name: a stated number under its key, a
/// distribution as its `.min`, `.median` and `.max`, what is told beside a
/// number (the stems beside the diameter, what a
/// root plate is short by) under both names, and each band of the crown's profile.
pub fn flat(metrics: &Value) -> Flat {
    let mut out = Flat::new();
    for (key, entry) in metrics.as_object().into_iter().flatten() {
        if let Some(bands) = entry.as_array() {
            for (i, band) in bands.iter().enumerate() {
                out.insert(format!("{key}.{i}"), band.as_f64());
            }
        }
        let status = entry["status"].as_str().unwrap_or_default();
        if status == "unavailable" {
            out.insert(key.clone(), None);
        }
        if !STATED.contains(&status) {
            continue;
        }
        if let Some(value) = entry["value"].as_f64() {
            out.insert(key.clone(), Some(value));
        }
        for part in [
            "min", "median", "max", "stems", "foot", "canes", "from", "lean_deg", "short_by",
            "low", "middle", "high",
        ] {
            if let Some(value) = entry[part].as_f64() {
                out.insert(format!("{key}.{part}"), Some(value));
            }
        }
    }
    out
}

/// `family` at each seed, built side by side: every seed's metrics, or the
/// first seed's refusal in the generator's words.
pub fn seeds(family: &Family, seeds: &[u32]) -> Result<BTreeMap<u32, Value>, String> {
    let built: Vec<(u32, Result<Value, String>)> = std::thread::scope(|scope| {
        let running: Vec<_> = seeds
            .iter()
            .map(|&seed| {
                let mut specimen_family = family.clone();
                specimen_family.skeleton.seed = seed;
                (seed, scope.spawn(move || specimen(&specimen_family)))
            })
            .collect();
        running
            .into_iter()
            .map(|(seed, run)| {
                let outcome = run
                    .join()
                    .unwrap_or_else(|_| Err("the generator panicked".into()));
                (seed, outcome)
            })
            .collect()
    });
    built
        .into_iter()
        .map(|(seed, outcome)| Ok((seed, outcome.map_err(|e| format!("seed {seed}: {e}"))?)))
        .collect()
}

/// Each metric's mean over the seeds that measured it, and its lowest and
/// highest seed.
fn across(seeds: &BTreeMap<u32, Value>) -> (Flat, BTreeMap<String, [f64; 2]>) {
    let mut held = BTreeMap::<String, Vec<f64>>::new();
    for metrics in seeds.values() {
        for (name, value) in flat(metrics) {
            held.entry(name).or_default().extend(value);
        }
    }
    let mean = held
        .iter()
        .map(|(name, v)| {
            let mean = (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64);
            (name.clone(), mean)
        })
        .collect();
    let spread = held
        .iter()
        .filter(|(_, v)| !v.is_empty())
        .map(|(name, v)| {
            let low = v.iter().copied().fold(f64::INFINITY, f64::min);
            let high = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            (name.clone(), [low, high])
        })
        .collect();
    (mean, spread)
}

/// Each target judged against the seeds' mean: where the mean stands and
/// how far out, with the largest distance and whether every target is met.
pub fn judge(mean: &Flat, targets: &BTreeMap<String, [f64; 2]>) -> Value {
    let mut judged = json!({});
    let (mut worst, mut met) = (0.0_f64, true);
    for (name, range) in targets {
        let value = mean.get(name).copied().flatten();
        let (status, far) = match value {
            None => ("unmeasured", None),
            Some(v) if v < range[0] => ("below", Some(distance(v, *range))),
            Some(v) if v > range[1] => ("above", Some(distance(v, *range))),
            Some(_) => ("inside", Some(0.0)),
        };
        met &= status == "inside";
        worst = worst.max(far.unwrap_or(0.0));
        judged[name] = json!({"range": range, "value": value, "status": status, "distance": far});
    }
    json!({"targets": judged, "distance": worst, "met": met})
}

/// A point's whole measurement, as `metrics.json` keeps it.
pub fn measured(
    seeds: &BTreeMap<u32, Value>,
    age: f64,
    targets: &BTreeMap<String, [f64; 2]>,
) -> Value {
    let (mean, spread) = across(seeds);
    let mut out = judge(&mean, targets);
    out["status"] = json!("ok");
    out["generator"] = json!(GENERATOR);
    out["age"] = json!(age);
    out["mean"] = json!(mean);
    out["spread"] = json!(spread);
    out["seeds"] = seeds
        .iter()
        .map(|(seed, m)| (seed.to_string(), m.clone()))
        .collect();
    out
}

/// What `metrics.json` keeps of a build the generator refused.
pub fn refused(why: &str, age: f64) -> Value {
    json!({"status": "refused", "generator": GENERATOR, "age": age, "refusal": why})
}

/// The metrics a measurement names, for a brief's targets to be checked
/// against.
pub fn names(metrics: &Value) -> Vec<String> {
    let mean = metrics["mean"].as_object();
    mean.into_iter().flatten().map(|(k, _)| k.clone()).collect()
}
