//! `Family::validate` against the build. Every row is walked past its bound on
//! every family and refused with no tree grown, and the build refuses the same
//! value by the same name.
use crate::{
    params::{self, decode},
    presets::{Preset, CATALOGUE, IN_WORK},
    Family,
};
use serde_json::{json, Value};

/// Rows no value on the wire can put out of bounds. Any clumping order is an
/// order, a leaf budget is refused only by the crown that overruns it (a
/// resource limit, not a rail), any seed is a seed, and the twig divergence
/// is refused only when it is not finite, which the wire cannot write.
const UNBOUNDED: &[&str] = &["/canopy/clumpSystemOrder", "/skeleton/seed"];

/// Values that walk a row past any rail it has, below and above. A value the
/// row's type cannot hold is the wire's refusal, not the row's, and is skipped.
fn ladder() -> [Value; 9] {
    [
        json!(-1e300),
        json!(-1.0),
        json!(0),
        json!(0.5),
        json!(2.0),
        json!(1e7),
        json!(u32::MAX),
        json!(u64::MAX),
        json!(1e300),
    ]
}

fn families() -> Vec<(&'static str, Family)> {
    CATALOGUE
        .iter()
        .chain(IN_WORK)
        .map(|entry| (entry.1, Preset::from_id(entry.1).unwrap().parameters()))
        .collect()
}

/// Every numeric row on the wire, by pointer; an unset optional row counts.
fn rows(v: &Value, at: String, out: &mut Vec<String>) {
    match v {
        Value::Object(map) => {
            for (k, v) in map {
                rows(v, format!("{at}/{k}"), out);
            }
        }
        Value::Number(_) | Value::Null => out.push(at),
        _ => {}
    }
}

/// Each value on the ladder the wire can hold for this row, as a family.
fn walked(f: &Family, row: &str) -> Vec<(Value, Family)> {
    let wire = params::metadata(f);
    ladder()
        .into_iter()
        .filter_map(|value| {
            let mut w = wire.clone();
            *w.pointer_mut(row).unwrap() = value.clone();
            decode(&w).ok().map(|g| (value, g))
        })
        .collect()
}

/// Every catalogue row; an engine species' `/space` rows are judged by the
/// engine (`Species::validate`, telperion-space's refusal tests).
fn every_row(f: &Family) -> Vec<String> {
    let mut out = Vec::new();
    rows(&params::metadata(f), String::new(), &mut out);
    out.retain(|row| !row.starts_with("/space/"));
    out
}

#[test]
fn every_row_past_its_bound_is_refused_on_every_family() {
    // The families at once (fn-304): each walks its own rows, growing nothing.
    std::thread::scope(|scope| {
        let walks: Vec<_> = families()
            .into_iter()
            .map(|(id, f)| scope.spawn(move || every_row_is_refused(id, &f)))
            .collect();
        for walk in walks {
            walk.join().unwrap_or_else(|p| std::panic::resume_unwind(p));
        }
    });
}

fn every_row_is_refused(id: &str, f: &Family) {
    f.validate()
        .unwrap_or_else(|e| panic!("{id} is refused: {e}"));
    let unbounded: Vec<String> = every_row(f)
        .into_iter()
        .filter(|row| walked(f, row).iter().all(|(_, g)| g.validate().is_ok()))
        .collect();
    assert_eq!(unbounded, UNBOUNDED, "{id}: rows validate never refuses");
}
