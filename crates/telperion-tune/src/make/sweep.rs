//! The rows a maker may move, and what each does to the measures, read once a
//! known tree by moving it alone.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};
use telperion_core::{
    catalogue::{Entry, Kind, Stage},
    Family,
};

use super::aims::{read, Aim};
use super::room::Room;
use crate::measure::{self, Flat};
use crate::pictures::seeded;
use crate::rows::{self, Change, GUARDED};

/// A row the maker may move, and the range it works in: where known trees
/// stand, else its bounds. A place on it is a share of that range.
#[derive(Clone)]
pub struct Row {
    pub entry: Entry,
    pub kind: Kind,
    pub low: f64,
    pub high: f64,
}

impl Row {
    /// The row as `known` trees hold it; none where they hold no value.
    fn new(entry: Entry, known: &[Family]) -> Option<Self> {
        let scalar = entry.get(known.first()?);
        let (kind, at) = (scalar.kind(), scalar.number()?);
        let b = entry.info().bounds;
        let held = known.iter().filter_map(|f| entry.get(f).number());
        let (mut low, mut high) = held.fold((at, at), |(l, h), v| (l.min(v), h.max(v)));
        if low == high {
            let ends = rows::end(b.low).zip(rows::end(b.high));
            (low, high) = ends.unwrap_or((at - 0.5 * at.abs(), at + 0.5 * at.abs()));
        }
        (low < high).then_some(Self {
            entry,
            kind,
            low,
            high,
        })
    }

    pub fn place(&self, family: &Family) -> f64 {
        let at = self.entry.get(family).number().unwrap_or(self.low);
        (at - self.low) / (self.high - self.low)
    }

    /// The value at `place`, as near as the row's bounds and kind admit.
    pub fn value(&self, place: f64) -> f64 {
        let b = self.entry.info().bounds;
        let mut v = self.low + (self.high - self.low) * place;
        if self.kind.whole() || self.kind == Kind::Switch {
            v = v.round();
        }
        let v = v.clamp(b.low, b.high);
        match b.admits(v) {
            true => v,
            // An open end: just inside it.
            false => v + 1e-3 * (self.high - self.low),
        }
    }

    pub fn change(&self, place: f64) -> Change {
        Change {
            path: self.entry.path().to_string(),
            kind: self.kind,
            value: Some(self.value(place)),
        }
    }
}

/// Groups no natural tree is made with, and the drawing's own detail.
const NOT_OURS: [&str; 3] = ["/supernatural", "/skeleton/bias", "/skeleton/seed"];

/// Every row the maker may move, of growth, form or material, on the scale the
/// `known` trees give it.
pub fn rows_of(known: &[Family]) -> Vec<Row> {
    let ours = |e: &Entry| {
        let path = e.path();
        path != "/age"
            && !path.starts_with(GUARDED)
            && !NOT_OURS.iter().any(|p| path.starts_with(p))
            && e.info().bounds.high < usize::MAX as f64
            && !known
                .iter()
                .any(|f| matches!(e.get(f).kind(), Kind::Size | Kind::OptionalSize))
    };
    rows::live()
        .filter(ours)
        .filter_map(|e| Row::new(e, known))
        .collect()
}

/// The rows' names and ranges, which a sweep is read on.
pub fn scale(rows: &[Row]) -> Value {
    let each = rows.iter().filter(|r| shapes(r));
    each.map(|r| json!([r.entry.path(), r.low, r.high]))
        .collect()
}

/// Whether a metric can answer for the row: it shapes the tree, by degree,
/// and is no flower's.
pub fn shapes(row: &Row) -> bool {
    row.kind == Kind::Real
        && row.entry.info().reads != [Stage::Draw]
        && !row.entry.path().starts_with("/bloom")
}

/// What moving one row alone did: how far, and the tree's metrics there.
pub type End = Option<(f64, Flat)>;

/// What each row does to one known tree, read once by moving it alone: the
/// row's path to its metrics below and above.
pub struct Sweep {
    pub base: Flat,
    pub effects: BTreeMap<String, [End; 2]>,
}

/// How far a sweep moves a row each way, as a share of its range.
const STRIDE: f64 = 0.15;

pub fn grown(family: &Family) -> Option<Flat> {
    measure::outline(family).ok()
}

/// The mean of several trees' metrics.
pub fn mean(trees: &[Flat]) -> Flat {
    let mut out = Flat::new();
    for name in trees.iter().flat_map(|t| t.keys()).collect::<BTreeSet<_>>() {
        let held: Vec<f64> = (trees.iter())
            .filter_map(|t| t.get(name).copied().flatten())
            .collect();
        let mean = (!held.is_empty()).then(|| held.iter().sum::<f64>() / held.len() as f64);
        out.insert(name.clone(), mean);
    }
    out
}

/// How many nodes a measured tree has.
pub fn nodes(tree: &Flat) -> f64 {
    tree.get("nodes").copied().flatten().unwrap_or(1.0)
}

pub fn sweep(family: &Family, rows: &[Row], seed: u32, room: &Room) -> Result<Sweep, String> {
    let family = seeded(family, seed);
    let base = measure::outline(&family)?;
    let shaping: Vec<&Row> = rows.iter().filter(|r| shapes(r)).collect();
    let tries: Vec<(&Row, f64)> = (shaping.iter())
        .flat_map(|row| [(*row, -STRIDE), (*row, STRIDE)])
        .collect();
    let grown = room.each(nodes(&base), &tries, |(row, by)| {
        let at = row.place(&family);
        let change = row.change(at + by);
        let to = (change.value.unwrap_or_default() - row.low) / (row.high - row.low);
        if (to - at).abs() < 0.01 {
            return None;
        }
        let point = rows::lay(&family, &[change]).ok()?;
        Some((to - at, self::grown(&point)?))
    });
    let mut grown = grown.into_iter();
    let effects = (shaping.into_iter())
        .map(|row| {
            let ends = [(); 2].map(|()| grown.next().flatten());
            (row.entry.path().to_string(), ends)
        })
        .collect();
    Ok(Sweep { base, effects })
}

impl Sweep {
    /// The change of an aim's stand per whole range of the row at `path`.
    pub fn slope(&self, path: &str, aim: &Aim) -> f64 {
        let stand = |m: &Flat| read(m, &aim.name).map(|v| aim.stand(v));
        let Some(ends) = self.effects.get(path) else {
            return 0.0;
        };
        let here = stand(&self.base).map(|s| (0.0, s));
        let [down, up] = [&ends[0], &ends[1]].map(|end| {
            let (by, m) = end.as_ref()?;
            Some((*by, stand(m)?))
        });
        match (down.or(here), up.or(here)) {
            (Some(a), Some(b)) if b.0 > a.0 => ((b.1 - a.1) / (b.0 - a.0)).clamp(-60.0, 60.0),
            _ => 0.0,
        }
    }

    pub fn wire(&self) -> Value {
        json!({"base": self.base, "effects": self.effects})
    }

    pub fn unwire(value: &Value) -> Option<Self> {
        Some(Self {
            base: serde_json::from_value(value["base"].clone()).ok()?,
            effects: serde_json::from_value(value["effects"].clone()).ok()?,
        })
    }
}

/// What the trees a species starts between know, each with its share.
pub type Known<'a> = [(f64, &'a Sweep)];
