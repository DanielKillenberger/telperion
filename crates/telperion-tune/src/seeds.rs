//! One tree at several seeds, each measured on a thread of its own.
use std::collections::BTreeMap;

use serde_json::Value;
use telperion_core::Family;
use telperion_maker::measure;

/// `family` at each seed, built side by side: every seed's metrics, or the
/// first seed's refusal in the generator's words.
pub fn measured(family: &Family, seeds: &[u32]) -> Result<BTreeMap<u32, Value>, String> {
    let built: Vec<(u32, Result<Value, String>)> = std::thread::scope(|scope| {
        let running: Vec<_> = seeds
            .iter()
            .map(|&seed| {
                let mut specimen_family = family.clone();
                specimen_family.skeleton.seed = seed;
                (
                    seed,
                    scope.spawn(move || measure::specimen(&specimen_family)),
                )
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
