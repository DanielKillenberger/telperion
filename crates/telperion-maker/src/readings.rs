//! What was read of a start once, as it is kept and shipped. A reading names the
//! engine that took it and what it was taken of, and is refused where that is
//! not the start and the scale it is asked for.
use std::collections::BTreeMap;

use serde_json::{json, Value};

use crate::reply::{refuse, Stop};
use crate::rows;
use crate::starts::Start;
use crate::sweep::{self, Row, Sweep};

/// What a reading is taken of: every row of the start with its value and, where
/// the reading moved it, the range it was moved on.
fn of(start: &Start, rows: &[Row]) -> BTreeMap<String, Value> {
    let scale: BTreeMap<_, _> = (rows.iter().filter(|r| sweep::shapes(r)))
        .map(|r| (r.entry.path(), json!([r.low, r.high, r.by_ratio()])))
        .collect();
    rows::live()
        .filter_map(|row| {
            let value = row.get(&start.family).number()?;
            // No limit is another number in a page than on a computer.
            let value = Some(value).filter(|v| *v < f64::from(u32::MAX));
            Some((
                row.path().to_string(),
                json!([value, scale.get(row.path())]),
            ))
        })
        .collect()
}

/// `sweep` of `start` as it is kept.
pub fn kept(sweep: &Sweep, engine: &str, start: &Start, rows: &[Row]) -> Value {
    let mut out = sweep.wire();
    (out["engine"], out["of"]) = (json!(engine), json!(of(start, rows)));
    out
}

/// The kept reading `told` of `start`, or why it does not fit. A row the engine
/// has gained since is one the reading does not know, and the solver leaves it.
pub fn fitting(told: &Value, start: &Start, rows: &[Row]) -> Result<Sweep, Stop> {
    let no = |why: String| refuse("no-reading", format!("{}: {why}", start.id));
    let engine = told["engine"].as_str();
    let taken: Option<BTreeMap<String, Value>> = serde_json::from_value(told["of"].clone()).ok();
    let (Some(engine), Some(taken)) = (engine, taken) else {
        return Err(no("has no reading; begin from another start".into()));
    };
    let now = of(start, rows);
    if let Some((row, was)) = taken.iter().find(|(row, was)| now.get(*row) != Some(was)) {
        let is = now.get(row).unwrap_or(&Value::Null);
        return Err(no(format!(
            "its reading was taken by engine {engine} with {row} {was}, which is now {is}; begin from another start"
        )));
    }
    Sweep::unwire(told).ok_or_else(|| no(format!("the reading by engine {engine} is broken")))
}

/// Whether the kept reading `told` was taken of the tree `start` is now, on
/// whatever scale. One from before readings said so is taken at its word.
pub fn same_tree(told: &Value, start: &Start) -> bool {
    let now = of(start, &[]);
    let same = |(row, was): (&String, &Value)| now.get(row).is_none_or(|is| is[0] == was[0]);
    told["of"].as_object().is_none_or(|of| of.iter().all(same))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::starts;

    #[test]
    fn a_reading_of_another_tree_is_refused_by_name() {
        let starts = starts::all(Vec::new());
        let families: Vec<_> = starts.iter().map(|s| s.family.clone()).collect();
        let rows = sweep::rows_of(&families);
        let (one, other) = (&starts[0], &starts[1]);
        let sweep = Sweep {
            base: Default::default(),
            heavy: false,
            effects: Default::default(),
        };
        let told = kept(&sweep, "abc", one, &rows);
        assert!(fitting(&told, one, &rows).is_ok());
        assert!(same_tree(&told, one) && !same_tree(&told, other));
        assert!(
            same_tree(&sweep.wire(), other),
            "it says nothing of its tree"
        );
        // An engine with one row more than the reading knows.
        let mut older = told.clone();
        older["of"].as_object_mut().unwrap().remove("/age");
        assert!(fitting(&older, one, &rows).is_ok());
        let mut gone = told.clone();
        gone["of"]["/no/such"] = json!([1, null]);
        for (told, start) in [(&told, other), (&gone, one), (&sweep.wire(), one)] {
            let Err(Stop::Refused(why)) = fitting(told, start, &rows) else {
                panic!("a reading that does not fit was taken");
            };
            assert_eq!(why.code, "no-reading");
            assert!(why.message.starts_with(&start.id));
        }
    }
}
