//! The solver: the walk that brings the measures into their ranges. Each round
//! proposes steps from what is known of the rows' effects, grows them all side
//! by side at a few seeds, grows the best at others too and keeps what stands
//! there; what was grown corrects what is known. It moves only rows of growth and form, by degree, within bounds.
use std::collections::BTreeSet;

use telperion_core::Family;

use super::aims::{read, Aim};
use super::alike::{likest, APART};
use super::free::{absent, bladed, measured, sized, texture, whole_blades, LENGTH};
use super::sweep::{mean, nodes, shapes, Known, Row};
use crate::measure::Flat;
use crate::rows::{self, Change};
use crate::{seeded, Grower};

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

const LEAF: &str = "leaf_length_m";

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
/// How far towards each other known tree the first round looks.
const TOWARDS: f64 = 0.4;
/// How many of those are grown at every seed.
const BETTER: usize = 3;
/// The rounds without gain after which more time would find none.
const IDLE: usize = 24;
/// How many of a round's best tries are grown at the seeds that prove them.
const PROVEN: usize = 2;
/// What moving away from the start costs, a row's whole range squared.
const HOME: f64 = 1.0;
/// How far a row moved by hand, or of the crown's texture, gives way beside
/// another.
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
    /// Where it stands at the seeds every try is grown at.
    tried: Vec<Option<f64>>,
}

impl Point {
    /// What this try may cost at every seed, if the others differ from the few
    /// it was grown at as they do for `known`.
    fn hoped(&self, aims: &[Aim], known: &Point) -> f64 {
        let others = known.stands.iter().zip(&known.tried);
        let stands: Vec<_> = (self.tried.iter().zip(others))
            .map(|(is, (all, few))| {
                Some((*is)? + all.zip(*few).map_or(0.0, |(all, few)| all - few))
            })
            .collect();
        self.cost - missed(aims, &self.stands) + missed(aims, &stands)
    }
}

fn missed(aims: &[Aim], stands: &[Option<f64>]) -> f64 {
    aims.iter().zip(stands).map(|(a, s)| a.cost(*s)).sum()
}

/// Brings `family` towards `aims` by the `rows` that shape it, for about
/// `time` seconds. A row `held` was moved by hand and gives way only where the others
/// do not suffice.
#[allow(clippy::too_many_arguments)]
pub async fn solve(
    family: &Family,
    aims: &[Aim],
    rows: &[Row],
    known: &Known<'_>,
    others: &[&Family],
    held: &BTreeSet<String>,
    seeds: &[u32],
    proof: &[u32],
    heavy: bool,
    hands: &impl Grower,
    time: f64,
) -> Result<Solved, String> {
    let begun = hands.now();
    // Until it is grown, the start's own size stands for the tree's.
    let size = known
        .iter()
        .map(|(_, s)| nodes(&s.base))
        .fold(1.0, f64::max);
    let grow = async |family: &Family| -> Result<(Vec<Flat>, f64), String> {
        let at = hands.now();
        let trees = each_seed(family, seeds);
        let trees = hands.grown(size, &trees, heavy, None).await;
        let trees = trees.into_iter().collect::<Option<_>>();
        let trees = trees.ok_or("the tree the solver starts from does not grow")?;
        Ok((trees, hands.now() - at))
    };
    let (mut first, mut each) = grow(family).await?;
    // A blade is made as long as asked before all else, and no other measure
    // may trade that away.
    let blade = aims.iter().find(|a| a.name == LEAF && bladed(family));
    let is = blade.and_then(|_| read(&mean(&first), LEAF));
    let sized = blade.zip(is).and_then(|(aim, is)| {
        let off = !(aim.low..=aim.high).contains(&is) && is > 0.0;
        off.then(|| sized(family, (aim.low + aim.high) / 2.0 / is))?
    });
    if let Some(sized) = &sized {
        (first, each) = grow(sized).await?;
    }
    let family = sized.as_ref().unwrap_or(family);
    let moving: Vec<&Row> = (rows.iter())
        .filter(|r| shapes(r) && measured(r.entry.path(), family) && !absent(r, family, known))
        .filter(|r| blade.is_none() || r.entry.path() != *LENGTH)
        .collect();
    let ease: Vec<f64> = (moving.iter())
        .map(|r| {
            if held.contains(r.entry.path()) || texture(r.entry.path()) {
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
        let mut metrics = mean(trees);
        metrics.insert(APART.into(), likest(trees));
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
            tried: stands.clone(),
            stands,
            cost,
        }
    };
    let size = nodes(&first[0]);
    // The best of many tries at few seeds is mostly the luckiest: what is kept
    // has stood at seeds no try was chosen by.
    let proven = async |tries: Vec<(Point, Vec<Flat>)>, until: Option<f64>| -> Vec<Point> {
        let trees: Vec<Family> = (tries.iter())
            .flat_map(|(point, _)| each_seed(&point.family, proof))
            .collect();
        let grew = hands.grown(size, &trees, heavy, until).await;
        (tries.into_iter().zip(grew.chunks(proof.len())))
            .filter_map(|((point, mut trees), more)| {
                trees.extend(more.iter().cloned().collect::<Option<Vec<_>>>()?);
                Some(Point {
                    tried: point.tried,
                    ..judged(point.family, point.places, &trees)
                })
            })
            .collect()
    };
    // What one tree took says how many a round may grow, for a few rounds.
    let fits = time * hands.fits(size) as f64 / each.max(1e-3) / ROUNDS;
    let tries = fits - (PROVEN * proof.len()) as f64;
    let tried = ((tries / seeds.len() as f64) as usize).clamp(4, DAMPING.len() * MIXES);
    let best = judged(family.clone(), home.clone(), &first);
    let start = proven(vec![(best, first)], None).await.pop();
    let mut best = start.ok_or("the tree the solver starts from does not grow at every seed")?;
    let mut draw = Draw(1);
    let (mut count, mut rounds, mut idle, mut leash) = (seeds.len(), 0, 0, LEASH);
    // A build no small step leads to may lie towards another known tree.
    let towards: Vec<(Family, Vec<f64>)> = (others.iter())
        .filter_map(|other| {
            let places: Vec<f64> = (moving.iter().zip(&home).zip(&ease))
                .map(|((row, home), ease)| home + TOWARDS * ease * (row.place(other) - home))
                .collect();
            let changes = moving.iter().zip(&places).map(|(row, to)| row.change(*to));
            let point = rows::lay(family, &whole_blades(changes.collect(), family)).ok()?;
            Some((point, places))
        })
        .collect();
    let points: Vec<Family> = (towards.iter())
        .map(|(point, _)| seeded(point, seeds[0]))
        .collect();
    let half = Some(begun + time / 2.0);
    let early = hands.grown(size, &points, heavy, half).await;
    count += towards.len();
    let mut early: Vec<_> = (towards.into_iter().zip(early))
        .filter_map(|((point, places), tree)| {
            let tree = tree?;
            Some((judged(point, places, std::slice::from_ref(&tree)), tree))
        })
        .collect();
    early.sort_by(|a, b| a.0.cost.total_cmp(&b.0.cost));
    early.truncate(BETTER);
    let mut whole = Vec::new();
    for (point, tree) in early {
        let rest = each_seed(&point.family, &seeds[1..]);
        let rest = hands.grown(size, &rest, heavy, None).await;
        count += rest.len();
        let Some(rest) = rest.into_iter().collect::<Option<Vec<_>>>() else {
            continue;
        };
        let trees: Vec<Flat> = std::iter::once(tree).chain(rest).collect();
        whole.push((judged(point.family, point.places, &trees), trees));
    }
    count += proof.len() * (1 + whole.len());
    for point in proven(whole, None).await {
        if point.cost < best.cost {
            best = point;
        }
    }
    // On a busy computer the first rounds may take twice the time; a heavy tree
    // has more of it from the start.
    let longer = |rounds: usize| !heavy && rounds <= FEWEST;
    let ends = |rounds: usize| begun + time * if longer(rounds) { 2.0 } else { 1.0 };
    while hands.now() <= ends(rounds + 1) && idle < IDLE && missed(aims, &best.stands) > 0.02 {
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
                if let Ok(point) = rows::lay(&best.family, &whole_blades(changes, &best.family)) {
                    points.push((point, places));
                }
            }
        }
        let trees: Vec<Family> = (points.iter())
            .flat_map(|(point, _)| each_seed(point, seeds))
            .collect();
        // A try of far larger trees may not hold the maker up: what has not
        // begun when the time is over is left out.
        let grew = hands.grown(size, &trees, heavy, Some(ends(rounds))).await;
        count += trees.len();
        let mut tried: Vec<(Point, Vec<Flat>)> = (points.into_iter().zip(grew.chunks(seeds.len())))
            .filter_map(|((family, places), trees)| {
                let trees = trees.iter().cloned().collect::<Option<Vec<Flat>>>()?;
                Some((judged(family, places, &trees), trees))
            })
            .collect();
        for (point, _) in &tried {
            learn(&mut slopes, &best, point);
        }
        let hoped = |(point, _): &(Point, Vec<Flat>)| point.hoped(aims, &best);
        tried.sort_by(|a, b| hoped(a).total_cmp(&hoped(b)));
        tried.truncate(PROVEN);
        count += tried.len() * proof.len();
        let next = proven(tried, Some(ends(rounds))).await;
        let next = next.into_iter().min_by(|a, b| a.cost.total_cmp(&b.cost));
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

/// `family` at each of `seeds`.
fn each_seed(family: &Family, seeds: &[u32]) -> Vec<Family> {
    seeds.iter().map(|s| seeded(family, *s)).collect()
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
        let (Some(was), Some(is)) = (from.tried[i], to.tried[i]) else {
            continue;
        };
        let told: f64 = row.iter().zip(&step).map(|(s, d)| s * d).sum();
        let off = TRUST * (is - was - told).clamp(-3.0, 3.0) / length;
        row.iter_mut().zip(&step).for_each(|(s, d)| *s += off * d);
    }
}

#[cfg(test)]
#[path = "solve_tests.rs"]
mod tests;
