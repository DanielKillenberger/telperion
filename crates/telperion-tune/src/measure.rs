//! What a point measures: the species metrics the core's own tooling takes
//! of a built tree, the crown's profile, and both across the brief's seeds.
//! A build the generator refuses is an answer, not a failure of the harness.
use std::collections::BTreeMap;

use serde_json::{json, Value};
use telperion_core::{
    foliage::{Element, Instances},
    pipeline::{self, Request},
    Family,
};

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

/// FNV-1a over the vertices of the wood and of every leaf and flower where it
/// is placed: two trees of one shape give one string. A row whose extremes
/// give the same string changes nothing here but, at most, shading.
fn geometry(wood: &[f32], organs: &[(&Element, &Instances)]) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    let mut add = |bits: u32| {
        for byte in bits.to_le_bytes() {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    wood.iter().for_each(|v| add(v.to_bits()));
    for (element, placed) in organs {
        for at in &element.positions {
            [at.x, at.y, at.z].map(|v| add((v as f32).to_bits()));
        }
        placed.matrices().flatten().for_each(|v| add(v.to_bits()));
        let grown = &placed.development;
        grown.iter().for_each(|d| add(u32::from_le_bytes(*d)));
    }
    format!("{hash:016x}")
}

/// One specimen of `family` built through the pipeline and measured.
pub fn specimen(family: &Family) -> Result<Value, String> {
    let built = pipeline::build(family, Request::mesh()).map_err(|e| e.to_string())?;
    let (tree, o) = (built.skeleton.tree, built.outputs);
    let (Some(wood), Some(leaves), Some(element)) = (o.wood, o.leaves, o.element) else {
        return Err("the mesh request left an output out".into());
    };
    let wood = wood.flattened().positions;
    let mut m = species_metrics::measure(&tree, &wood, &element, leaves.placed, &leaves.instances)?;
    let ground = tree.nodes.first().map_or(0.0, |n| n.position.y);
    if let Some(height) = m["height_m"]["value"].as_f64().filter(|h| *h > 0.0) {
        m["crown_profile"] = json!(profile(&leaves.instances, ground, height));
    }
    let mut organs = vec![(&element, &leaves.instances)];
    organs.extend(o.organ.iter().map(|f| (&f.element, &f.instances)));
    m["geometry"] = json!(geometry(&wood, &organs));
    m["build_ms"] = json!(o.stages.total_ms);
    Ok(m)
}

/// A specimen's metrics by name: a stated number under its key, a
/// distribution as its `.min`, `.median` and `.max`, the stem count beside
/// the diameter, and each band of the crown's profile.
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
        for part in ["min", "median", "max", "stems"] {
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

/// How far `value` lies outside `[low, high]`, in widths of the range;
/// zero inside. Where the range is a point the gap is told in the point's
/// own magnitude, and as it stands where that point is zero.
fn distance(value: f64, [low, high]: [f64; 2]) -> f64 {
    let gap = (low - value).max(value - high).max(0.0);
    let scale = [high - low, low.abs()].into_iter().find(|s| *s > 0.0);
    gap / scale.unwrap_or(1.0)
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
