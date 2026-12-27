//! The solver: the walk that brings the measures into their ranges. Each round
//! proposes steps from what is known of the rows' effects, grows them all side
//! by side at two seeds and keeps the best; what was grown corrects what is
//! known. It moves only rows of growth and form, by degree, within bounds.
use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use telperion_core::Family;

use super::aims::{read, Aim};
use super::room::Room;
use super::sweep::{grown, mean, nodes, shapes, Known, Row, Sweep};
use crate::measure::Flat;
use crate::pictures::seeded;
use crate::rows::{self, Change};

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
/// The rounds a tree gets before its time counts strictly.
const FEWEST: usize = 3;
/// The rounds without gain after which more time would find none.
const IDLE: usize = 6;
/// What moving away from the start costs, a row's whole range squared.
const HOME: f64 = 1.0;
/// How far a row moved by hand gives way beside one that was not.
const HELD: f64 = 0.25;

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
    aims.iter().zip(stands).map(|(a, s)| a.cost(*s)).sum()
}

/// The most a first step from zero changes the trunk or the number of leaves
/// of a tree that stays of its kind.
const KIND: f64 = 1.6;

/// Whether the row stands at a zero that says the tree lacks what it moves, as
/// a rosette or a leaf's lobes. Whether it has one is said by hand; opened by
/// a measure, it makes another kind of tree, often with hundreds of times the
/// leaves. A growth row whose first step leaves the tree of its kind is no
/// such row: its zero is only little.
fn absent(row: &Row, family: &Family, known: &Known) -> bool {
    let path = row.entry.path();
    let zero = row.entry.get(family).number() == Some(0.0);
    if row.entry.info().bounds.low != 0.0 || !zero {
        return false;
    }
    let turned = |(_, sweep): &(f64, &Sweep)| {
        let ends = sweep.effects.get(path).into_iter().flatten().flatten();
        let mut all = ends.flat_map(|(_, metrics)| {
            ["trunk_m", "pre_cull_instances"].map(|name| {
                let by = read(metrics, name)? / read(&sweep.base, name)?.max(1e-9);
                Some(by.max(1e-9).ln().abs() > KIND.ln())
            })
        });
        all.any(|turned| turned == Some(true))
    };
    !path.starts_with("/traits/form/") || known.iter().any(turned)
}

/// Brings `family` towards `aims` by the `rows` that shape it, for about
/// `time`. A row `held` was moved by hand and gives way only where the others
/// do not suffice.
#[allow(clippy::too_many_arguments)]
pub fn solve(
    family: &Family,
    aims: &[Aim],
    rows: &[Row],
    known: &Known,
    held: &BTreeSet<String>,
    seeds: &[u32],
    heavy: bool,
    room: &Room,
    time: Duration,
) -> Result<Solved, String> {
    let begun = Instant::now();
    let moving: Vec<&Row> = (rows.iter())
        .filter(|r| shapes(r) && !absent(r, family, known))
        .collect();
    let ease: Vec<f64> = (moving.iter())
        .map(|r| {
            if held.contains(r.entry.path()) {
                HELD
            } else {
                1.0
            }
        })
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
        let off = places.iter().zip(&home).zip(&ease);
        let away: f64 = off.map(|((p, h), e)| ((p - h) / e).powi(2)).sum();
        let cost = missed(aims, &stands) + HOME * away;
        Point {
            family,
            places,
            metrics,
            stands,
            cost,
        }
    };
    // Until it is grown, the start's own size stands for the tree's.
    let size = known
        .iter()
        .map(|(_, s)| nodes(&s.base))
        .fold(1.0, f64::max);
    let first: Vec<Flat> = room
        .each(size, seeds, |s| grown(&seeded(family, *s), heavy))
        .into_iter()
        .collect::<Option<_>>()
        .ok_or("the tree the solver starts from does not grow")?;
    let size = nodes(&first[0]);
    // What one tree took says how many a round may grow, for a few rounds.
    let each = begun.elapsed().as_secs_f64();
    let fits = time.as_secs_f64() * room.fits(size) as f64 / each.max(1e-3) / ROUNDS;
    let tried = ((fits / seeds.len() as f64) as usize).clamp(4, DAMPING.len() * MIXES);
    let mut best = judged(family.clone(), home.clone(), &first);
    let mut draw = Draw(1);
    let (mut count, mut rounds, mut idle, mut leash) = (seeds.len(), 0, 0, LEASH);
    // On a busy computer the first rounds may take twice the time.
    let over = |rounds: usize| begun.elapsed() > time * if rounds <= FEWEST { 2 } else { 1 };
    while !over(rounds + 1) && idle < IDLE && missed(aims, &best.stands) > 0.02 {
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
                let open: Vec<f64> = (ease.iter())
                    .map(|e| e.powi(2) * f64::from(mix == 0 || draw.next() > 0.5))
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
                        let past = moving[r].past();
                        to.clamp(best.places[r].min(-past), best.places[r].max(1.0 + past))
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
        // A try of far larger trees may not hold the maker up: what has not
        // begun when the time is over is left out.
        let grew = room.each(size, &trees, |(p, s)| {
            let late = over(rounds);
            (!late)
                .then(|| grown(&seeded(&points[*p].0, *s), heavy))
                .flatten()
        });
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
                // Shorter steps first, then other rows with long ones again.
                leash = if idle % 3 == 0 { LEASH } else { 0.5 * leash };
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

#[cfg(test)]
mod tests {
    use super::super::sweep::{rows_of, sweep};
    use super::*;
    use telperion_core::params;

    const MOVED: [&str; 3] = [
        "/traits/form/shootMaxM",
        "/traits/form/limbLift",
        "/element/length",
    ];

    #[test]
    fn the_solver_reaches_a_height_and_a_leaf_by_the_rows_given() {
        let all = ["japanese-maple", "silver-birch"].map(|id| params::by_identity(id).unwrap());
        let mut family = all[0].clone();
        family.age = 12.0;
        let mut rows = rows_of(&all);
        // A maple has no rosettes: the row is given and must stay.
        let absent = "/traits/form/rosetteLeafCap";
        rows.retain(|r| MOVED.contains(&r.entry.path()) || r.entry.path() == absent);
        assert_eq!(rows.len(), MOVED.len() + 1);
        let room = Room::new(4);
        let known = sweep(&family, &rows, 1, &room).unwrap();
        let aim = |name: &str, by: f64| {
            let at = read(&known.base, name).unwrap() * by;
            Aim {
                name: name.into(),
                low: 0.95 * at,
                high: 1.05 * at,
                weight: 1.0,
                from: String::new(),
                estimate: false,
            }
        };
        let aims = [aim("height_m", 1.25), aim("leaf_length_m", 0.8)];
        let held = BTreeSet::from([MOVED[1].to_string()]);
        let known = [(1.0, &known)];
        let time = Duration::from_secs(20);
        let made = solve(
            &family,
            &aims,
            &rows,
            &known,
            &held,
            &[1, 2],
            false,
            &room,
            time,
        )
        .unwrap();
        for aim in &aims {
            let is = read(&made.metrics, &aim.name).unwrap();
            assert!((aim.low..=aim.high).contains(&is), "{} is {is}", aim.name);
        }
        for e in rows::live().filter(|e| !MOVED.contains(&e.path())) {
            let (was, is) = (e.get(&family).number(), e.get(&made.family).number());
            assert!(was == is, "{} moved", e.path());
        }
    }

    #[test]
    fn a_row_at_zero_moves_unless_its_first_step_makes_another_kind_of_tree() {
        let tree = params::by_identity("oregon-white-oak").unwrap();
        let mut family = tree.clone();
        family.traits.form.crown_clear_frac = 0.0;
        let rows = rows_of(&[tree, family.clone()]);
        let row = |path: &str| rows.iter().find(|r| r.entry.path() == path).unwrap();
        let measured = |leaves: f64| {
            let all = [("dbh_m", 0.5), ("pre_cull_instances", leaves)];
            Flat::from(all.map(|(name, v)| (name.to_string(), Some(v))))
        };
        let [clear, rosette] = ["/traits/form/crownClearFrac", "/traits/form/rosetteLeafCap"];
        let opened = |leaves| [None, Some((0.15, measured(leaves)))];
        let sweep = Sweep {
            base: measured(1e4),
            heavy: false,
            effects: [(clear, 1.1e4), (rosette, 4e6)]
                .map(|(path, leaves)| (path.to_string(), opened(leaves)))
                .into(),
        };
        let known = [(1.0, &sweep)];
        assert!(!absent(row(clear), &family, &known));
        assert!(absent(row(rosette), &family, &known));
        assert!(absent(row("/element/palmate"), &family, &known));
    }
}
