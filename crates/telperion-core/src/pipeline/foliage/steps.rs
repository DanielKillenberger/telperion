//! The steps between a shoot's or a compound leaf's own levels.
//!
//! Such an element is many small parts: needles, scales, leaflets, sheaths.
//! Its levels simplify each part and draw every one, so the next cheaper
//! picture after thousands of parts was a card. Seen ten pixels across, a
//! shoot then drew tens of thousands of triangles a frame, and a crown of
//! them outlasted the card's own time limit.
//!
//! One rule fills any such gap. A step draws each part as one six-cornered
//! blade from its base to its tip, with its surface coordinates, then half as
//! many parts, each as much wider as the ones it stands for need. A part is
//! picked by how much of it is seen from outside: a rachis stays, and the
//! needles buried in a dense shoot are the first to go.
//! The error of a step is how far its outline leaves the part's own: a
//! level is drawn while that is under half a pixel, so no part is ever
//! drawn a pixel wider than it is, nor a long needle half of one. Every
//! step's width is then set so the element hides as much sky as its finest
//! level, seen from six sides.
//! A gap that still stands, before or after a level of the element's own,
//! gets a step of spindles: parts of two triangles, so twice as many.
use super::levels::distance_to_triangle;
use super::{Element, Level};
use crate::math::{ranked, Transcendental, Vec3};
use part::{parts, strip, Blade, Cut, Part, BLADE, SPINDLE};
use sky::Sky;
use turn::Facing;

mod gain;
mod part;
pub(super) mod sky;
mod turn;

/// A ladder is whole while each level has at most this many times the
/// triangles of the one before; the elements' own doubling ladders are.
const JUMP: usize = 4;
/// The most triangles a whole ladder starts at.
const START: usize = 64;
/// The fewest parts a step draws.
const FEWEST: usize = 8;
/// Two levels nearer than this in triangles are not worth a draw each.
const APART: f64 = 1.5;
/// The share of the cheaper level's error a level stands under: one hardly
/// nearer is hardly ever chosen.
pub(super) const NEARER: f64 = 0.9;
/// The most levels left on an element: `select.wgsl` tallies sixteen, and
/// the forest puts one of its own in front.
const MOST: usize = 14;
/// The share of the surface whose parts may stand off farther than a step's
/// error says: a few bent or stunted parts do not speak for a shoot.
const STRAY: f64 = 0.1;
/// How far the sky one of the element's own levels hides may stand from the
/// finest level's: past it, a tree would lighten where the level is drawn.
const COVER: f64 = 0.1;
/// How far a step in a gap may face from the way the finest level does: past
/// it, the sun would light the step as another shoot. The steps of spruce and
/// pine stand 0.01 to 0.04 off, those of a flat spray of scales 0.15 to 0.18.
const FACING: f64 = 0.1;

/// `e` with the steps its ladder misses; one that misses none as it came.
pub(crate) fn complete(e: Element) -> Element {
    let mut e = stepped(e);
    super::cover::keep(&mut e);
    sweep(&mut e);
    e
}

fn stepped(mut e: Element) -> Element {
    if whole(&e) {
        return e;
    }
    let grown = e.clone();
    let Some(shoot) = Shoot::of(&grown) else {
        return e;
    };
    let count = shoot.parts.len();
    let doubling = std::iter::successors(Some(FEWEST), |n| Some(2 * n));
    let mut steps: Vec<Step> = doubling
        .take_while(|n| *n < 2 * count)
        .map(|n| shoot.step(n.min(count), &BLADE))
        .collect();
    steps.extend(shoot.outlined());
    // The far card stays: a tree's far view and its thinning are fitted to it.
    let own = e.levels.iter().enumerate();
    let own = own.filter(|(i, l)| *i == 0 || shoot.covers(l));
    e.levels = own.map(|(_, l)| l.clone()).collect();
    merge(&mut e, steps);
    fill(&mut e, &shoot);
    sweep(&mut e);
    e
}

fn whole(e: &Element) -> bool {
    let counts: Vec<usize> = e.levels.iter().map(|l| l.indices.len() / 3).collect();
    let doubling = |w: &[usize]| w[1] <= JUMP * w[0].max(1);
    counts.first().is_none_or(|&n| n <= START) && counts.windows(2).all(doubling)
}

/// The parts of an element and the sky they hide together.
struct Shoot<'a> {
    e: &'a Element,
    parts: Vec<Part>,
    sky: Sky,
    finest: f64,
}

/// A step's blades and its error.
struct Step {
    blades: Vec<Blade>,
    error: f64,
}

impl<'a> Shoot<'a> {
    /// The parts of `e`; none where it is one surface with trimmings.
    fn of(e: &'a Element) -> Option<Self> {
        let (mut parts, owner) = parts(e);
        let sheet: f64 = parts.iter().map(|p| p.sheet).sum();
        let largest = parts.iter().map(|p| p.sheet).fold(0., f64::max);
        if parts.len() < FEWEST || largest > 0.4 * sheet {
            return None;
        }
        let sky = Sky::over(&e.positions, &e.indices);
        sky.expose(e, &mut parts, &owner);
        let finest = sky.hidden(&e.positions, &e.indices);
        Some(Self {
            e,
            parts,
            sky,
            finest,
        })
    }

    /// Whether one of the element's own levels hides what the finest does.
    fn covers(&self, l: &Level) -> bool {
        let drawn = &self.e.level_indices[l.indices.start as usize..l.indices.end as usize];
        let hidden = self.sky.hidden(&self.e.positions, drawn);
        (hidden / self.finest - 1.).abs() < COVER || l.deviation == 0.
    }

    /// The step of `n` blades of one cut: the parts at the middles of `n` equal
    /// shares of what is seen, each as wide as its shares ask or as it is by
    /// itself.
    fn step(&self, n: usize, cut: &Cut) -> Step {
        let parts = &self.parts;
        let mut picked: Vec<(&Part, f64)> = Vec::with_capacity(n);
        if n == parts.len() {
            picked.extend(parts.iter().map(|p| (p, p.sheet)));
        } else {
            let share = parts.iter().map(|p| p.seen).sum::<f64>() / n as f64;
            let (mut passed, mut k) = (0., 0);
            for part in parts {
                passed += part.seen;
                let before = k;
                while k < n && (k as f64 + 0.5) * share <= passed {
                    k += 1;
                }
                if k > before {
                    picked.push((part, (k - before) as f64 * share));
                }
            }
        }
        let sides = turn::sides(parts, &picked, cut.turns);
        let lay = |gain: f64| {
            let one = |(&(part, share), &side): (&(&Part, f64), &Vec3)| {
                part.plain((gain * share).max(gain.min(1.) * part.sheet), side, cut)
            };
            picked.iter().zip(&sides).map(one).collect()
        };
        let blades = self.covering(&lay);
        let each = picked.iter().zip(&blades);
        let errors = each.map(|((p, share), b)| (p.off(self.e, b), share.max(p.sheet)));
        let error = usual(errors.collect(), STRAY);
        Step { blades, error }
    }

    /// Every part between its own edges, and one that has none as a plain
    /// blade, where most have and are drawn finely enough for that to be
    /// cheaper.
    fn outlined(&self) -> Option<Step> {
        let traced = |gain: f64| self.parts.iter().map(move |p| p.traced(self.e, gain));
        let found: Vec<_> = self.parts.iter().zip(traced(1.)).collect();
        let sheet = |has: bool| -> f64 {
            let those = found.iter().filter(|(_, b)| b.is_some() == has);
            those.map(|(p, _)| p.sheet).sum()
        };
        let drawn = found.iter().flat_map(|(_, b)| b).map(|b| b.points.len());
        let cheaper = self.e.indices.len() / 3 > JUMP / 2 * drawn.sum::<usize>();
        if !cheaper || sheet(false) > STRAY * sheet(true) {
            return None;
        }
        let blades = self.covering(&|gain| {
            let each = self.parts.iter().zip(traced(gain));
            each.map(|(p, b)| b.unwrap_or_else(|| p.plain(p.sheet, p.side, &BLADE)))
                .collect()
        });
        let each = self.parts.iter().zip(&blades);
        let errors = each.map(|(p, b)| (p.off(self.e, b), p.sheet));
        let error = usual(errors.collect(), STRAY);
        Some(Step { blades, error })
    }

    /// The blades `lay` gives at the gain in width where they hide as much
    /// sky as the finest level.
    fn covering(&self, lay: &dyn Fn(f64) -> Vec<Blade>) -> Vec<Blade> {
        let lay = |gain: f64| {
            let mut blades = lay(gain);
            for p in blades.iter_mut().flat_map(|b| &mut b.points) {
                *p = self.sky.within(*p);
            }
            blades
        };
        let hidden = |blades: &[Blade]| {
            let points: Vec<Vec3> = blades.iter().flat_map(|b| &b.points).copied().collect();
            self.sky.hidden(&points, &indices(blades, 0))
        };
        lay(gain::passing(self.finest, |gain| hidden(&lay(gain))))
    }
}

/// The error all but `stray` of the surface keeps, of parts' errors and
/// their shares of it.
pub(super) fn usual(errors: Vec<(f64, f64)>, stray: f64) -> f64 {
    let most = stray * errors.iter().map(|e| e.1).sum::<f64>();
    let mut beyond = 0.;
    let mut worst = ranked(errors.iter().map(|e| -e.0).zip(0..)).into_iter();
    let within = worst.find(|&i| {
        beyond += errors[i].1;
        beyond > most
    });
    within.map_or(0., |i| errors[i].0)
}

/// The blades' triangles that have a surface, over their points laid end to
/// end from `first`.
fn indices(blades: &[Blade], mut first: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for Blade { points, .. } in blades {
        for t in strip(points.len() as u32 / 2 - 1) {
            let [a, b, c] = t.map(|i| points[i as usize]);
            if (b - a).cross(c - a).length_squared() > 0. {
                out.extend(t.map(|i| first + i));
            }
        }
        first += points.len() as u32;
    }
    out
}

/// Puts the steps among the element's levels: cheapest first, each nearer
/// the finest than every cheaper one.
fn merge(e: &mut Element, steps: Vec<Step>) {
    let mut ladder: Vec<Level> = std::mem::take(&mut e.levels);
    ladder.extend(steps.iter().map(|s| lay(e, s)));
    let order = ranked(ladder.iter().zip(0..).map(|(l, i)| match l.deviation {
        0. => (f64::INFINITY, i),
        _ => (l.indices.len() as f64, i),
    }));
    let mut nearest = f64::INFINITY;
    let mut ladder: Vec<Level> = order.into_iter().map(|i| ladder[i].clone()).collect();
    ladder.retain(|l| {
        let nearer = l.deviation < NEARER * nearest;
        if nearer {
            nearest = l.deviation;
        }
        nearer
    });
    // The level whose loss leaves the smallest jump goes first.
    while ladder.len() > 2 {
        let jump = |i: &usize| {
            ladder[i + 1].indices.len() as f64 / ladder[i - 1].indices.len().max(1) as f64
        };
        let least = (1..ladder.len() - 1).min_by(|a, b| jump(a).total_cmp(&jump(b)));
        match least {
            Some(i) if ladder.len() > MOST || jump(&i) < APART * APART => ladder.remove(i),
            _ => break,
        };
    }
    e.levels = ladder;
}

/// The blades of `step` behind the element's own triangles, as a level.
fn lay(e: &mut Element, step: &Step) -> Level {
    let start = e.level_indices.len() as u32;
    let first = e.positions.len() as u32;
    e.level_indices.extend(indices(&step.blades, first));
    for Blade { points, coords } in &step.blades {
        e.positions.extend(points);
        if !e.coords.is_empty() {
            e.coords.extend(coords.as_flattened());
        }
    }
    Level {
        indices: start..e.level_indices.len() as u32,
        deviation: step.error,
    }
}

/// Puts a step into each gap left below the finest level, nearest its middle.
///
/// A step's error is the width its blades gained, a level of the grower's is
/// judged by its whole outline: a pod of 16 needles claims to stand nearer
/// than 32 blades do, which then are left out. More parts than the pod has
/// stand nearer than it, so a step in a gap takes an error between its
/// neighbours', as far along as its triangles are. Spindles are two triangles
/// each: twice as many parts as blades, which hide more evenly from all sides.
/// Where so few do not face as the whole shoot does, the gap stays.
fn fill(e: &mut Element, shoot: &Shoot) {
    let finest = Facing::of(&e.positions, &e.indices);
    let mut i = 0;
    while i + 2 < e.levels.len() && e.levels.len() < MOST {
        let [low, high] = [i, i + 1].map(|i| e.levels[i].clone());
        i += 1;
        let apart = |a: usize, b: usize| b as f64 / a.max(1) as f64;
        let [least, most] = [&low, &high].map(|l| l.indices.len() / 3);
        if most <= JUMP * least {
            continue;
        }
        let jumps = |n: usize| [apart(least, 2 * n), apart(2 * n, most)];
        let jump = |n: &usize| f64::max(jumps(*n)[0], jumps(*n)[1]);
        let doubling = std::iter::successors(Some(2 * FEWEST), |n| Some(2 * n));
        let middle = doubling
            .take_while(|n| *n < shoot.parts.len())
            .min_by(|a, b| jump(a).total_cmp(&jump(b)));
        let Some(mut step) = middle.map(|n| shoot.step(n, &SPINDLE)) else {
            continue;
        };
        let points = step.blades.iter().flat_map(|b| &b.points);
        let points: Vec<Vec3> = points.copied().collect();
        let drawn = indices(&step.blades, 0);
        // One part may stand for several shares, so there may be fewer.
        let count = drawn.len() / 3;
        let near = apart(least, count).min(apart(count, most)) < APART;
        if near || Facing::of(&points, &drawn).apart(&finest) > FACING {
            continue;
        }
        let along = apart(least, count).ln() / apart(least, most).ln();
        step.error = low.deviation * (high.deviation / low.deviation).powf(along);
        let level = lay(e, &step);
        e.levels.insert(i, level);
        i -= 1;
    }
}

/// Takes out the triangles and vertices of the levels that were left out,
/// so no buffer carries what is never drawn. The finest level's vertices
/// and the anatomy's stay in their places, by which its parts are found.
fn sweep(e: &mut Element) {
    let mut kept = Vec::new();
    for l in &mut e.levels {
        let start = kept.len() as u32;
        kept.extend(&e.level_indices[l.indices.start as usize..l.indices.end as usize]);
        l.indices = start..kept.len() as u32;
    }
    let mut place = vec![u32::MAX; e.positions.len()];
    let finest = e.indices.iter().max().map_or(0, |&i| i as usize + 1);
    let anatomy = e.anatomy.as_ref().map_or(0, |a| a.vertices.end);
    place[..finest.max(anatomy)].fill(0);
    kept.iter().for_each(|&i| place[i as usize] = 0);
    let mut n = 0;
    for i in 0..place.len() {
        if place[i] == 0 {
            place[i] = n as u32;
            e.positions[n] = e.positions[i];
            if !e.coords.is_empty() {
                e.coords.copy_within(2 * i..2 * i + 2, 2 * n);
            }
            n += 1;
        }
    }
    e.positions.truncate(n);
    e.coords.truncate(2 * n);
    kept.iter_mut().for_each(|i| *i = place[*i as usize]);
    e.level_indices = kept;
}

#[cfg(all(test, feature = "geometry"))]
mod tests;
