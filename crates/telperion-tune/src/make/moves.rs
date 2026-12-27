//! The maker's own moves: a row by tenths of its working range, or a colour
//! lighter or darker with its hue as it is.
use serde_json::Value;
use telperion_core::Family;

use super::sweep::Row;
use crate::reply::{refuse, Refusal, Stop};
use crate::rows::{self, Change, GUARDED};

pub struct Move {
    parameter: String,
    by: f64,
}

/// A colour's three rows end in these.
pub const CHANNELS: [&str; 3] = ["Red", "Green", "Blue"];

impl Move {
    pub fn all(stated: &Value) -> Result<Vec<Self>, Stop> {
        let mut out = Vec::new();
        for each in stated.as_array().into_iter().flatten() {
            let (parameter, by) = (each["parameter"].as_str(), each["by"].as_f64());
            let (Some(parameter), Some(by)) = (parameter, by) else {
                return Err(Stop::Usage("a move is {parameter, by}".into()));
            };
            if by == 0.0 || by.abs() > 10.0 {
                let why = format!("{parameter} by {by}: wants -10 to 10, not 0");
                return Err(refuse("bad-move", why));
            }
            let parameter = parameter.to_string();
            out.push(Self { parameter, by });
        }
        Ok(out)
    }
}

/// `family` with every move made, and the paths of the rows they set.
pub fn made(family: &Family, rows: &[Row], moves: &[Move]) -> Result<(Family, Vec<String>), Stop> {
    let mut changes: Vec<Change> = Vec::new();
    for Move { parameter, by } in moves {
        let row = |path: &str| rows.iter().find(|r| r.entry.path() == path);
        let channels = CHANNELS.map(|c| row(&format!("{parameter}{c}")));
        if let [Some(red), Some(green), Some(blue)] = channels {
            for row in [red, green, blue] {
                let at = row.entry.get(family).number().unwrap_or_default();
                let to = (at * 1.1_f64.powf(*by)).min(row.entry.info().bounds.high);
                changes.push(row.change((to - row.low) / (row.high - row.low)));
            }
            continue;
        }
        let Some(row) = row(parameter) else {
            return Err(unknown(parameter));
        };
        changes.push(row.change(row.place(family) + by / 10.0));
    }
    let made = rows::lay(family, &changes)?;
    Ok((made, changes.into_iter().map(|c| c.path).collect()))
}

fn unknown(parameter: &str) -> Stop {
    if parameter.starts_with(GUARDED) {
        return rows::unsourced(parameter).into();
    }
    match rows::settable(parameter) {
        Err(refusal) => refusal.into(),
        Ok(_) => Refusal::new("unset", format!("{parameter} holds no value on this tree"))
            .at(parameter)
            .into(),
    }
}
