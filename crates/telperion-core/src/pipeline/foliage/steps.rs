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
use super::levels::distance_to_triangle;
use super::{Element, Level};
use crate::math::{ranked, Vec3};
use part::{parts, strip, Blade, Part};
use sky::Sky;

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
/// The share of the cheaper level's error a level stands under. One hardly
/// nearer is hardly ever chosen, and few broad blades do not take the light
/// as many needles do: a pine's 32 for its 630 parts drew a tenth too bright.
const NEARER: f64 = 0.75;
/// The most levels left on an element: `select.wgsl` tallies sixteen, and
/// the forest puts one of its own in front.
const MOST: usize = 14;
/// The share of the surface whose parts may stand off farther than a step's
/// error says, and of its shares that may find no part of their own: a few bent
/// or stunted parts do not speak for a shoot.
const STRAY: f64 = 0.1;
/// How far the sky one of the element's own levels hides may stand from the
/// finest level's: past it, a tree would lighten where the level is drawn.
const COVER: f64 = 0.1;

/// `e` with the steps its ladder misses; one that misses none as it came. A
/// leaf placed by itself is one of the `mates` that make a shoot, and is judged
/// as its share of one: every bound here is a shoot's. `sheet` says whether its
/// leaflets are joined (`joined::share`).
pub(crate) fn complete(e: Element, mates: usize, sheet: bool) -> Element {
    let mut e = stepped(e, mates);
    super::cover::keep(&mut e, sheet);
    sweep(&mut e);
    e
}

fn stepped(mut e: Element, mates: usize) -> Element {
    if whole(&e, mates) {
        return e;
    }
    let Some(shoot) = Shoot::of(&e, mates) else {
        return e;
    };
    let count = shoot.parts.len();
    let doubling = std::iter::successors(Some((FEWEST / mates).max(1)), |n| Some(2 * n));
    let mut steps: Vec<Step> = doubling
        .take_while(|n| *n < 2 * count)
        .filter_map(|n| shoot.step(n.min(count)))
        .collect();
    steps.extend(shoot.outlined());
    // The far card stays: a tree's far view and its thinning are fitted to it.
    let own = e.levels.iter().enumerate();
    let own = own.filter(|(i, l)| *i == 0 || shoot.covers(l) && !shoot.thins(l));
    e.levels = own.map(|(_, l)| l.clone()).collect();
    merge(&mut e, steps);
    e
}

fn whole(e: &Element, mates: usize) -> bool {
    let counts: Vec<usize> = e.levels.iter().map(|l| l.indices.len() / 3).collect();
    let doubling = |w: &[usize]| w[1] <= JUMP * w[0].max(1);
    counts.first().is_none_or(|&n| n * mates <= START) && counts.windows(2).all(doubling)
}

/// The parts of an element and the sky they hide together.
struct Shoot<'a> {
    e: &'a Element,
    mates: usize,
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
    fn of(e: &'a Element, mates: usize) -> Option<Self> {
        let (mut parts, owner) = parts(e);
        let sheet: f64 = parts.iter().map(|p| p.sheet).sum();
        let largest = parts.iter().map(|p| p.sheet).fold(0., f64::max);
        if parts.len() * mates < FEWEST || largest > 0.4 * sheet * mates as f64 {
            return None;
        }
        let sky = Sky::over(&e.positions, &e.indices);
        sky.expose(e, &mut parts, &owner);
        let finest = sky.hidden(&e.positions, &e.indices);
        Some(Self {
            e,
            mates,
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

    /// Whether one of the element's own levels hides less from some side. One
    /// plain enough to start a ladder may: it is drawn where a shoot is a
    /// pixel or two, and a crown's shoots stand every way.
    fn thins(&self, l: &Level) -> bool {
        let sides = |drawn| self.sky.hidden_from_each(&self.e.positions, drawn);
        let drawn = &self.e.level_indices[l.indices.start as usize..l.indices.end as usize];
        let less = |(own, finest): (f64, f64)| own < (1. - COVER) * finest;
        drawn.len() / 3 * self.mates > START && {
            let mut each = sides(drawn).into_iter().zip(sides(&self.e.indices));
            each.any(less)
        }
    }

    /// The step of `n` blades: the parts at the middles of `n` equal shares
    /// of what is seen, each as wide as its shares ask or as it is by itself.
    /// None where many shares fall on parts that have one: it would be hardly
    /// finer than the step before.
    fn step(&self, n: usize) -> Option<Step> {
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
            if (picked.len() as f64) < (1. - STRAY) * n as f64 {
                return None;
            }
        }
        let sides = turn::sides(parts, &picked);
        let lay = |gain: f64| {
            let one = |(&(part, share), &side): (&(&Part, f64), &Vec3)| {
                part.plain((gain * share).max(gain.min(1.) * part.sheet), side)
            };
            picked.iter().zip(&sides).map(one).collect()
        };
        let blades = self.covering(&lay);
        let each = picked.iter().zip(&blades);
        let errors = each.map(|((p, share), b)| (p.off(self.e, b), share.max(p.sheet)));
        let error = usual(errors.collect(), STRAY);
        Some(Step { blades, error })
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
        let all: Vec<_> = self.parts.iter().map(|p| (p, p.sheet)).collect();
        let sides = turn::sides(&self.parts, &all);
        let blades = self.covering(&|gain| {
            let each = self.parts.iter().zip(&sides).zip(traced(gain));
            each.map(|((p, &side), b)| b.unwrap_or_else(|| p.plain(p.sheet, side)))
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
/// the finest than every cheaper one, and worth a draw beside the finest.
fn merge(e: &mut Element, steps: Vec<Step>) {
    let mut ladder: Vec<Level> = std::mem::take(&mut e.levels);
    for s in steps {
        let start = e.level_indices.len() as u32;
        let first = e.positions.len() as u32;
        e.level_indices.extend(indices(&s.blades, first));
        for Blade { points, coords } in &s.blades {
            e.positions.extend(points);
            if !e.coords.is_empty() {
                e.coords.extend(coords.as_flattened());
            }
        }
        ladder.push(Level {
            indices: start..e.level_indices.len() as u32,
            deviation: s.error,
        });
    }
    let order = ranked(ladder.iter().zip(0..).map(|(l, i)| match l.deviation {
        0. => (f64::INFINITY, i),
        _ => (l.indices.len() as f64, i),
    }));
    let most = e.indices.len() as f64 / APART;
    let mut nearest = f64::INFINITY;
    let mut ladder: Vec<Level> = order.into_iter().map(|i| ladder[i].clone()).collect();
    ladder.retain(|l| {
        let worth = l.deviation == 0. || l.indices.len() as f64 <= most;
        let nearer = worth && l.deviation < NEARER * nearest;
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
    sweep(e);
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
