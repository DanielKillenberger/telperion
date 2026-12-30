//! The maker's own moves: a row by tenths of its working range, or a colour to
//! what a photograph shows.
use std::sync::LazyLock;

use serde_json::Value;
use telperion_core::Family;

use super::free::{row_of, twigs};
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
static BARK: LazyLock<&str> = LazyLock::new(|| colour_of(|f| f.material.bark_red += 0.1));
static LEAF: LazyLock<&str> = LazyLock::new(|| colour_of(|f| f.material.leaf_front_red += 0.1));

fn colour_of(red: fn(&mut Family)) -> &'static str {
    row_of(red).trim_end_matches(CHANNELS[0])
}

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
        bark: named(*BARK),
        leaves: named(*LEAF),
    }
}

/// The first of `moves` that would change `part`.
pub fn touching<'a>(moves: &'a [Move], rows: &[Row], part: Part) -> Option<&'a str> {
    let of = |name: &str| {
        let named = |path: &str| self::row(rows, path);
        named(name).or_else(|| named(&format!("{name}{}", CHANNELS[0])))
    };
    let each = moves.iter().map(|m| m.parameter.as_str());
    each.into_iter()
        .find(|name| of(name).is_some_and(|row| parts::of(&row.entry) == Some(part)))
}

/// The row of a twig that one of the moves names.
pub fn twig(moves: &[Move]) -> Option<&str> {
    let mut each = moves.iter().map(|m| m.parameter.as_str());
    each.find(|path| twigs(path))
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
                        let below = parts::of(&row.entry).map_or(*BARK, |part| match part {
                            Part::Leaves => *LEAF,
                            Part::Bark | Part::Flowers => *BARK,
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

#[cfg(test)]
mod tests {
    use super::super::sweep::rows_of;
    use super::*;
    use serde_json::json;
    use telperion_core::params;

    fn moved(moves: Value) -> Result<(Family, Family, Vec<String>), Stop> {
        let from = params::by_identity("silver-birch").unwrap();
        let rows = rows_of(std::slice::from_ref(&from));
        let (to, paths) = made(&from, &rows, &Move::all(&moves)?)?;
        Ok((from, to, paths))
    }

    #[test]
    fn a_row_moves_by_tenths_and_never_past_its_bounds() {
        let up = json!([{"parameter": "/traits/form/twigReachM", "by": 1}]);
        let (from, to, paths) = moved(up).ok().unwrap();
        assert!(to.traits.form.twig_reach_m > from.traits.form.twig_reach_m);
        assert_eq!(paths, ["/traits/form/twigReachM"]);
        let most = json!([{"parameter": "/traits/form/twigReachM", "by": 10}]);
        assert!(moved(most).ok().unwrap().1.validate().is_ok());
    }

    #[test]
    fn a_colour_is_set_whole_and_asked_of_the_picture() {
        let named = json!([{"parameter": "/material/bark", "colour": "#806040"}]);
        let (_, to, paths) = moved(named.clone()).ok().unwrap();
        assert_eq!(paths.len(), 3);
        assert!(to.material.bark_red > to.material.bark_blue);
        let asked = looks(&Move::all(&named).ok().unwrap());
        assert!(asked.bark.is_some() && asked.leaves.is_none());
    }

    #[test]
    fn what_is_no_move_is_refused() {
        for bad in [
            json!([{"parameter": "/traits/form/twigReachM"}]),
            json!([{"parameter": "/traits/form/twigReachM", "by": 11}]),
            json!([{"parameter": "/traits/form/beauty", "by": 1}]),
        ] {
            assert!(moved(bad.clone()).is_err(), "{bad}");
        }
        // Physiology needs a source, and the maker holds none.
        let mut wood = telperion_core::catalogue::entries();
        let wood = wood.find(|e| e.path().starts_with(GUARDED)).unwrap();
        assert!(moved(json!([{"parameter": wood.path(), "by": 1}])).is_err());
    }
}
