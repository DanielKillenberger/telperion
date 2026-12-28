//! The rows a maker may move, and what each does to the measures, read once a
//! known tree by moving it alone.
use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};
use telperion_core::{
    catalogue::{Entry, Kind, Stage},
    Family,
};

use super::aims::{read, Aim};
use super::SEEDS;
use crate::measure::Flat;
use crate::rows::{self, Change, GUARDED};
use crate::{seeded, Grower};

/// A row the maker may move, and the range it works in: where known trees
/// stand, else its bounds. A place on it is a share of that range, by ratio
/// where the range spans several sizes, so a step suits a shrub as it does a
/// forest tree.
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

    pub(crate) fn by_ratio(&self) -> bool {
        self.low > 0.0 && self.high > 3.0 * self.low
    }

    /// How far past the known trees the row may go, as a share of its range: a
    /// size may leave them, for a dwarf shrub is smaller than any.
    pub fn past(&self) -> f64 {
        if self.by_ratio() {
            0.5
        } else {
            0.1
        }
    }

    /// Where `value` stands on the range.
    pub fn at(&self, value: f64) -> f64 {
        match self.by_ratio() {
            true => (value.max(1e-3 * self.low) / self.low).ln() / (self.high / self.low).ln(),
            false => (value - self.low) / (self.high - self.low),
        }
    }

    pub fn place(&self, family: &Family) -> f64 {
        self.at(self.entry.get(family).number().unwrap_or(self.low))
    }

    /// The value at `place`, as near as the row's bounds and kind admit.
    pub fn value(&self, place: f64) -> f64 {
        let b = self.entry.info().bounds;
        let mut v = match self.by_ratio() {
            true => self.low * (self.high / self.low).powf(place),
            false => self.low + (self.high - self.low) * place,
        };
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
    each.map(|r| json!([r.entry.path(), r.low, r.high, r.by_ratio()]))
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
    /// Whether the tree is heavy, and was read so.
    pub heavy: bool,
    pub effects: BTreeMap<String, [End; 2]>,
}

/// How far a sweep moves a row each way, as a share of its range.
const STRIDE: f64 = 0.15;

/// The nodes from which a tree is read without its finest twigs.
pub const HEAVY: f64 = 2e5;
/// What `family`, of about `size`, measures, and whether it is heavy.
async fn weighed(family: &Family, size: f64, hands: &impl Grower) -> Option<(Flat, bool)> {
    let whole = hands.one(size, family, false).await?;
    match nodes(&whole) > HEAVY {
        true => Some((hands.one(size, family, true).await?, true)),
        false => Some((whole, false)),
    }
}

/// How much younger a tree is tried that stands bare, and the least age.
const YOUNGER: f64 = 0.7;
const LEAST: f64 = 5.0;

/// The next age to try; the engine grows whole years only.
fn younger(age: f64) -> Option<f64> {
    Some((age * YOUNGER).round()).filter(|age| *age >= LEAST)
}

/// `family` at its age, or where it stands bare then, one try younger than the
/// oldest that bears leaves, with what it measures there and whether it is
/// heavy; none where it does not grow.
pub async fn leafy(
    mut family: Family,
    heavy: bool,
    size: f64,
    hands: &impl Grower,
) -> Option<(Family, Flat, bool)> {
    let (mut brink, mut bare, mut oldest) = (false, None, None);
    loop {
        let first = seeded(&family, SEEDS[0]);
        let measured = match heavy {
            true => (hands.one(size, &first, true).await).map(|tree| (tree, true)),
            false => weighed(&first, size, hands).await,
        };
        let (tree, heavy) = measured?;
        let to = younger(family.age);
        let held = (family.clone(), tree, heavy);
        if read(&held.1, "leaf_cover").is_some_and(|cover| cover > 0.0) {
            // Just before it stands bare a tree is no picture of its kind, so
            // the oldest leafy one serves only where no younger one does.
            if !brink {
                return Some(held);
            }
            brink = false;
            oldest.get_or_insert(held);
        } else {
            brink = true;
            bare.get_or_insert(held);
        }
        let Some(age) = to else {
            return oldest.or(bare);
        };
        family.age = age;
    }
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

/// Reads what each of `rows` does to `family` at `seed`.
pub async fn sweep(
    family: &Family,
    rows: &[Row],
    seed: u32,
    hands: &impl Grower,
) -> Result<Sweep, String> {
    let family = seeded(family, seed);
    // Nothing says yet how large it is, so it takes a heavy tree's place.
    let weighed = weighed(&family, HEAVY, hands).await;
    let (base, heavy) = weighed.ok_or("the start does not grow")?;
    let shaping: Vec<&Row> = rows.iter().filter(|r| shapes(r)).collect();
    let tried = |(row, by): (&Row, f64)| {
        let at = row.place(&family);
        let change = row.change(at + by);
        let to = row.at(change.value.unwrap_or_default());
        if (to - at).abs() < 0.01 {
            return None;
        }
        let point = rows::lay(&family, &[change]).ok()?;
        Some((to - at, point))
    };
    let tries: Vec<Option<(f64, Family)>> = (shaping.iter())
        .flat_map(|row| [(*row, -STRIDE), (*row, STRIDE)])
        .map(tried)
        .collect();
    let points: Vec<Family> = tries.iter().flatten().map(|(_, p)| p.clone()).collect();
    let grown = hands.grown(nodes(&base), &points, heavy, None).await;
    let mut grown = grown.into_iter();
    let mut ends = (tries.into_iter()).map(|t| {
        // A row that could not be moved grew no tree.
        let (by, _) = t?;
        Some((by, grown.next()??))
    });
    let effects = (shaping.into_iter())
        .map(|row| {
            let ends = [(); 2].map(|()| ends.next().flatten());
            (row.entry.path().to_string(), ends)
        })
        .collect();
    Ok(Sweep {
        base,
        heavy,
        effects,
    })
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
        json!({"base": self.base, "heavy": self.heavy, "effects": self.effects})
    }

    pub fn unwire(value: &Value) -> Option<Self> {
        Some(Self {
            base: serde_json::from_value(value["base"].clone()).ok()?,
            heavy: value["heavy"] == true,
            effects: serde_json::from_value(value["effects"].clone()).ok()?,
        })
    }
}

/// What the trees a species starts between know, each with its share.
pub type Known<'a> = [(f64, &'a Sweep)];

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::params;

    #[test]
    fn a_bare_start_is_tried_at_ages_the_engine_grows() {
        let mut family = params::by_identity("silver-birch").unwrap();
        let ages: Vec<f64> = std::iter::successors(Some(43.0), |age| younger(*age)).collect();
        assert_eq!(ages, [43.0, 30.0, 21.0, 15.0, 11.0, 8.0, 6.0]);
        for age in ages.into_iter().skip(4) {
            family.age = age;
            assert!(crate::measure::tree(&family, false).is_ok(), "{age} years");
        }
    }
}
