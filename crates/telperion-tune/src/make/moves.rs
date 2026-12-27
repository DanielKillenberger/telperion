//! The maker's own moves: a row by tenths of its working range, or a colour to
//! what a photograph shows.
use serde_json::Value;
use telperion_core::Family;

use super::parts::{self, Part};
use super::sweep::Row;
use super::tint::{self, Colour, Wanted};
use crate::reply::{refuse, Refusal, Stop};
use crate::rows::{self, Change, GUARDED};

enum How {
    By(f64),
    To(Colour),
}

pub struct Move {
    parameter: String,
    how: How,
}

/// A colour's three rows end in these.
pub const CHANNELS: [&str; 3] = ["Red", "Green", "Blue"];

impl Move {
    pub fn all(stated: &Value) -> Result<Vec<Self>, Stop> {
        let mut out = Vec::new();
        for each in stated.as_array().into_iter().flatten() {
            let usage = || Stop::Usage("a move is {parameter, by} or {parameter, colour}".into());
            let parameter = each["parameter"].as_str().ok_or_else(usage)?;
            let to = each["colour"].as_str().and_then(tint::colour);
            let how = match (to, each["by"].as_f64()) {
                (Some(colour), _) => How::To(colour),
                (None, Some(by)) if by.abs() <= 10.0 => How::By(by),
                (None, Some(by)) => {
                    let why = format!("{parameter} by {by}: wants -10 to 10");
                    return Err(refuse("bad-move", why));
                }
                (None, None) => return Err(usage()),
            };
            let parameter = parameter.to_string();
            out.push(Self { parameter, how });
        }
        Ok(out)
    }
}

/// The colours a tree is seen by; the others lie over them.
const BARK: &str = "/material/bark";
const LEAF: &str = "/material/leafFront";

/// How the bark and the leaves shall look where a move names their colour.
pub fn looks(moves: &[Move]) -> Wanted {
    let named = |name: &str| {
        let held = moves.iter().rev().find(|m| m.parameter == name)?;
        match held.how {
            How::To(colour) => Some(colour),
            How::By(_) => None,
        }
    };
    Wanted {
        bark: named(BARK),
        leaves: named(LEAF),
    }
}

fn row<'a>(rows: &'a [Row], path: &str) -> Option<&'a Row> {
    rows.iter().find(|r| r.entry.path() == path)
}

/// `family` with every move made, and the paths of the rows they set.
pub fn made(family: &Family, rows: &[Row], moves: &[Move]) -> Result<(Family, Vec<String>), Stop> {
    let mut changes: Vec<Change> = Vec::new();
    for Move { parameter, how } in moves {
        let row = |path: &str| self::row(rows, path);
        let channels = CHANNELS.map(|c| row(&format!("{parameter}{c}")));
        if let [Some(red), Some(green), Some(blue)] = channels {
            for (n, row) in [red, green, blue].into_iter().enumerate() {
                let bounds = row.entry.info().bounds;
                let to = match how {
                    // A tint is what stands between its colour and the one below.
                    How::To(colour) if bounds.low < 0.0 => {
                        let below = parts::of(&row.entry).map_or(BARK, |part| match part {
                            Part::Bark => BARK,
                            Part::Leaves => LEAF,
                        });
                        let below = self::row(rows, &format!("{below}{}", CHANNELS[n]));
                        let below = below.and_then(|r| r.entry.get(family).number());
                        (colour[n] - below.unwrap_or_default()).max(bounds.low)
                    }
                    How::To(colour) => colour[n],
                    How::By(by) => {
                        row.entry.get(family).number().unwrap_or_default() * 1.1_f64.powf(*by)
                    }
                };
                changes.push(row.change(row.at(to.min(bounds.high))));
            }
            continue;
        }
        let (Some(row), How::By(by)) = (row(parameter), how) else {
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
