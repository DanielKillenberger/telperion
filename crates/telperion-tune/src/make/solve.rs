//! The solver: what each row does to the measures, read by moving it alone
//! (`Sweep`), and the walk that brings the measures into their ranges. Each
//! round proposes steps from what is known of the rows' effects, grows them all
//! side by side at two seeds and keeps the best; what was grown corrects what
//! is known. It moves only rows of growth and form, by degree, within bounds.
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use telperion_core::{
    catalogue::{Entry, Kind, Stage},
    Family,
};

use super::aims::{read, Aim};
use crate::explore::each_on;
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
fn shapes(row: &Row) -> bool {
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

/// The threads a tree of this size leaves room for: a leafy old one holds over
/// a gigabyte while it grows.
fn room(tree: &Flat, threads: usize) -> usize {
    const NODES: f64 = 3e6;
    let nodes = tree.get("nodes").copied().flatten().unwrap_or(1.0);
    threads.min((NODES / nodes.max(1.0)) as usize).max(1)
}

pub fn sweep(family: &Family, rows: &[Row], seed: u32, threads: usize) -> Result<Sweep, String> {
    let family = seeded(family, seed);
    let base = measure::outline(&family)?;
    let shaping: Vec<&Row> = rows.iter().filter(|r| shapes(r)).collect();
    let tries: Vec<(&Row, f64)> = (shaping.iter())
        .flat_map(|row| [(*row, -STRIDE), (*row, STRIDE)])
        .collect();
    let grown = each_on(room(&base, threads), &tries, |(row, by)| {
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
    fn slope(&self, path: &str, aim: &Aim) -> f64 {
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

/// Solves `a x = b` for a small symmetric positive `a`.
fn solved(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for i in 0..n {
        for j in i + 1..n {
            let share = a[j][i] / a[i][i];
            let row = a[i].clone();
            (i..n).for_each(|k| a[j][k] -= share * row[k]);
            b[j] -= share * b[i];
        }
    }
    for i in (0..n).rev() {
        let rest: f64 = (i + 1..n).map(|k| a[i][k] * b[k]).sum();
        b[i] = (b[i] - rest) / a[i][i];
    }
    b
}

/// A seeded walk of numbers in `[0, 1)` (SplitMix64).
struct Draw(u64);
impl Draw {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// How dear a step is beside a miss: small, and large steps are dear.
const DAMPING: [f64; 4] = [0.3, 2.0, 10.0, 40.0];
/// The steps a round proposes for each damping: with every row, and with a
/// half of them left out at random, so no row the sweep misread decides all.
const MIXES: usize = 4;
/// The rounds the time given is meant to hold.
const ROUNDS: f64 = 6.0;
/// The farthest one round moves a row, as a share of its range.
const LEASH: f64 = 0.3;
/// What moving away from the start costs, a row's whole range squared.
const HOME: f64 = 0.15;

pub struct Solved {
    pub family: Family,
    /// The mean over the seeds the solver grew.
    pub metrics: Flat,
    pub grown: usize,
    pub rounds: usize,
}

struct Point {
    family: Family,
    places: Vec<f64>,
    metrics: Flat,
    stands: Vec<Option<f64>>,
    cost: f64,
}

fn missed(aims: &[Aim], stands: &[Option<f64>]) -> f64 {
    (aims.iter().zip(stands))
        .map(|(a, s)| a.weight * a.miss(*s).powi(2))
        .sum()
}

/// Brings `family` towards `aims` by the `rows` that shape it and are not
/// `held`, for about `time`.
#[allow(clippy::too_many_arguments)]
pub fn solve(
    family: &Family,
    aims: &[Aim],
    rows: &[Row],
    known: &Known,
    held: &BTreeSet<String>,
    seeds: &[u32],
    threads: usize,
    time: Duration,
) -> Result<Solved, String> {
    let begun = Instant::now();
    let moving: Vec<&Row> = (rows.iter())
        .filter(|r| shapes(r) && !held.contains(r.entry.path()))
        .collect();
    let slope = |row: &Row, aim: &Aim| -> f64 {
        let each = known
            .iter()
            .map(|(share, s)| share * s.slope(row.entry.path(), aim));
        each.sum()
    };
    // slopes[aim][row]
    let mut slopes: Vec<Vec<f64>> = (aims.iter())
        .map(|a| moving.iter().map(|r| slope(r, a)).collect())
        .collect();
    let home: Vec<f64> = moving.iter().map(|r| r.place(family)).collect();
    let judged = |family: Family, places: Vec<f64>, trees: &[Flat]| -> Point {
        let metrics = mean(trees);
        let stands: Vec<_> = (aims.iter())
            .map(|a| read(&metrics, &a.name).map(|v| a.stand(v)))
            .collect();
        let away: f64 = places.iter().zip(&home).map(|(p, h)| (p - h).powi(2)).sum();
        let cost = missed(aims, &stands) + HOME * away;
        Point {
            family,
            places,
            metrics,
            stands,
            cost,
        }
    };
    let first: Vec<Flat> = each_on(threads, seeds, |s| grown(&seeded(family, *s)))
        .into_iter()
        .collect::<Option<_>>()
        .ok_or("the tree the solver starts from does not grow")?;
    let threads = room(&first[0], threads);
    // What one tree took says how many a round may grow, for a few rounds.
    let each = begun.elapsed().as_secs_f64();
    let fits = time.as_secs_f64() * threads as f64 / each.max(1e-3) / ROUNDS;
    let tried = ((fits / seeds.len() as f64) as usize).clamp(4, DAMPING.len() * MIXES);
    let mut best = judged(family.clone(), home.clone(), &first);
    let mut draw = Draw(1);
    let (mut count, mut rounds, mut idle, mut leash) = (seeds.len(), 0, 0, LEASH);
    while begun.elapsed() < time && idle < 3 && missed(aims, &best.stands) > 0.02 {
        rounds += 1;
        let misses: Vec<f64> = (aims.iter().zip(&best.stands))
            .map(|(a, s)| s.map_or(0.0, |s| a.miss(Some(s))) * a.weight.sqrt())
            .collect();
        let mut points: Vec<(Family, Vec<f64>)> = Vec::new();
        for mix in 0..MIXES {
            for damping in DAMPING {
                if points.len() == tried {
                    break;
                }
                let open: Vec<f64> = (0..moving.len())
                    .map(|_| f64::from(mix == 0 || draw.next() > 0.5))
                    .collect();
                let a: Vec<Vec<f64>> = (0..aims.len())
                    .map(|i| {
                        let mut row: Vec<f64> = (0..aims.len())
                            .map(|j| {
                                let each = slopes[i].iter().zip(&slopes[j]).zip(&open);
                                let dot: f64 = each.map(|((x, y), o)| x * y * o).sum();
                                dot * (aims[i].weight * aims[j].weight).sqrt()
                            })
                            .collect();
                        row[i] += damping;
                        row
                    })
                    .collect();
                let pull = solved(a, misses.clone());
                let places: Vec<f64> = (0..moving.len())
                    .map(|r| {
                        let step: f64 = (0..aims.len())
                            .map(|i| slopes[i][r] * aims[i].weight.sqrt() * pull[i])
                            .sum();
                        let to = best.places[r] - open[r] * step.clamp(-leash, leash);
                        to.clamp(best.places[r].min(-0.1), best.places[r].max(1.1))
                    })
                    .collect();
                let changes: Vec<Change> = (moving.iter().zip(&places).zip(&best.places))
                    .filter(|((_, to), from)| (**to - **from).abs() > 1e-4)
                    .map(|((row, to), _)| row.change(*to))
                    .collect();
                if let Ok(point) = rows::lay(&best.family, &changes) {
                    points.push((point, places));
                }
            }
        }
        let trees: Vec<(usize, u32)> = (0..points.len())
            .flat_map(|p| seeds.iter().map(move |s| (p, *s)))
            .collect();
        let grew = each_on(threads, &trees, |(p, s)| grown(&seeded(&points[*p].0, *s)));
        count += trees.len();
        let tried: Vec<Point> = (points.into_iter().zip(grew.chunks(seeds.len())))
            .filter_map(|((family, places), trees)| {
                let trees: Option<Vec<Flat>> = trees.iter().cloned().collect();
                Some(judged(family, places, &trees?))
            })
            .collect();
        for point in &tried {
            learn(&mut slopes, &best, point);
        }
        let next = tried.into_iter().min_by(|a, b| a.cost.total_cmp(&b.cost));
        match next {
            Some(next) if next.cost < best.cost => {
                idle = usize::from(next.cost > 0.97 * best.cost) * (idle + 1);
                best = next;
            }
            _ => {
                idle += 1;
                leash *= 0.5;
            }
        }
    }
    Ok(Solved {
        family: best.family,
        metrics: best.metrics,
        grown: count,
        rounds,
    })
}

/// Corrects the slopes by what the step from `from` to `to` really did, a
/// part at a time because a tree answers a step with chance too.
fn learn(slopes: &mut [Vec<f64>], from: &Point, to: &Point) {
    const TRUST: f64 = 0.15;
    let step: Vec<f64> = to
        .places
        .iter()
        .zip(&from.places)
        .map(|(a, b)| a - b)
        .collect();
    let length: f64 = step.iter().map(|s| s * s).sum();
    if length < 1e-4 {
        return;
    }
    for (i, row) in slopes.iter_mut().enumerate() {
        let (Some(was), Some(is)) = (from.stands[i], to.stands[i]) else {
            continue;
        };
        let told: f64 = row.iter().zip(&step).map(|(s, d)| s * d).sum();
        let off = TRUST * (is - was - told).clamp(-3.0, 3.0) / length;
        row.iter_mut().zip(&step).for_each(|(s, d)| *s += off * d);
    }
}
