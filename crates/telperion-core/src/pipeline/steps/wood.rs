//! The wood of a coarse step. Thick wood is drawn as round tubes. The twigs
//! too thin for that are drawn as fewer, thicker ones: in each group's box
//! the longest stays where it is and takes the width of all of them, so a
//! bare crown keeps its haze of twigs.
use super::{
    boxes::{boxes, deep, extent},
    cover::Cover,
    twigs::TwigStick,
    StepWood,
};
use crate::{
    math::{Transcendental, Vec3},
    surface::{BarkAges, Curve, CurvePoint, CurveRun},
};
use std::{
    f64::consts::{FRAC_PI_2, PI, TAU},
    ops::Range,
};

/// Fewer twigs than this are drawn round, since so few flat ones do not look
/// the same from every side. The leader always is: nothing hides it.
const FEW: usize = 512;
/// The angle in radians whose multiples lie evenly round a circle.
const GOLDEN: f64 = 2.399963;

/// How the thin twigs are gathered.
#[derive(Clone, Copy)]
pub(super) struct Gather {
    /// The side of the boxes, one stick each.
    pub(super) size: f64,
    /// Whether a box whose stick would be thicker than wood drawn as it is
    /// gives way to smaller ones.
    pub(super) parted: bool,
    /// Whether a stick reaches as far out as any twig of its box, for a crown
    /// with no leaves there to show its tips.
    pub(super) tips: bool,
}

/// The stretch of a run between two of its points.
pub(super) struct Stretch {
    pub(super) ends: [Vec3; 2],
    pub(super) radii: [f64; 2],
    pub(super) run: usize,
    /// The later of the two, counted from the run's first.
    pub(super) point: usize,
    dead: bool,
    pub(super) sky: f64,
}

impl Stretch {
    pub(super) fn length(&self) -> f64 {
        self.ends[0].distance(self.ends[1])
    }

    /// Half of what it hides from the side.
    pub(super) fn area(&self) -> f64 {
        self.length() * (self.radii[0] + self.radii[1]) / 2.0
    }
}

/// One twig that stands for all in its box, not yet given its width.
struct Stick {
    twig: TwigStick,
    /// Whether it ends in the tree's highest twig.
    leader: bool,
}

/// The sticks of a tree's twigs.
pub(super) struct Sticks(Vec<Stick>);

impl Sticks {
    /// The stretches of `curve` that are twigs: of each run those from the
    /// point `from` says on.
    pub(super) fn stretches(curve: &Curve, from: impl Fn(&CurveRun) -> usize) -> Vec<Stretch> {
        let mut twigs = Vec::new();
        for (run, r) in curve.runs.iter().enumerate() {
            let foot = from(r);
            let points = curve.run_points(r).get(foot..).unwrap_or_default();
            for (k, pair) in points.windows(2).enumerate() {
                let ends = [pair[0].centre, pair[1].centre];
                if ends[0].y.max(ends[1].y) > 0.0 {
                    twigs.push(Stretch {
                        ends,
                        radii: [pair[0].radius, pair[1].radius],
                        run,
                        point: foot + k + 1,
                        dead: r.dead,
                        sky: f64::from(pair[1].sky_visibility),
                    });
                }
            }
        }
        twigs
    }

    /// One stick per box, with a separate leader if sharing its short
    /// chord would make the stick wider than it is long.
    pub(super) fn gathered(twigs: &[Stretch], gather: Gather, thin: f64) -> Self {
        let top = highest(twigs);
        let mut sticks = Vec::new();
        parted(twigs, gather.size, |group, size, wide| {
            let whole = stick(twigs, group, top, size * wide, gather);
            let fits = !gather.parted || whole.twig.half <= thin * wide;
            if !fits && group.len() > 1 {
                return Fit::Halve;
            }
            let [a, b] = whole.twig.ends;
            if whole.leader && 2.0 * whole.twig.half > a.distance(b) {
                let run = twigs[top as usize].run;
                if group.iter().any(|&i| twigs[i as usize].run != run) {
                    return Fit::Separate(run);
                }
            }
            sticks.push(whole);
            Fit::Keep
        });
        Self(sticks)
    }

    /// Each `wide` times its width.
    pub(super) fn wide(&self, wide: f64) -> impl Iterator<Item = TwigStick> + '_ {
        self.0.iter().map(move |s| TwigStick {
            half: s.twig.half * wide,
            ..s.twig
        })
    }

    /// Covers them, `wide` times their width.
    pub(super) fn cover(&self, wide: f64, cover: &mut Cover) {
        for s in self.wide(wide) {
            cover.stroke(s.ends[0], s.ends[1], [s.half; 2]);
        }
    }
}

/// The wood of one step, before its twigs are given their width.
pub(super) struct Wood<'a> {
    curve: &'a Curve,
    /// Half the width below which wood is a twig.
    thin: f64,
    stray: f64,
    sticks: Sticks,
}

/// The points of run `run` from its foot to where it is thinner than `thin`.
fn thick(curve: &Curve, run: &CurveRun, thin: f64) -> usize {
    if run.largest_radius < thin {
        return 0;
    }
    let points = curve.run_points(run);
    let last = points.iter().rposition(|p| p.radius >= thin);
    last.map_or(0, |last| last + 1)
}

impl<'a> Wood<'a> {
    /// Tubes down to `thin` in radius that stray at most `stray`, and one
    /// stick for the twigs of each box of `gather`.
    pub(super) fn new(curve: &'a Curve, thin: f64, stray: f64, gather: Gather) -> Self {
        let twigs = Sticks::stretches(curve, |r| thick(curve, r, thin).max(1) - 1);
        let sticks = Sticks::gathered(&twigs, gather, thin);
        Self {
            sticks,
            curve,
            thin,
            stray,
        }
    }

    /// How many of the tree's runs are drawn as they are.
    pub(super) fn kept(&self) -> usize {
        let runs = self.curve.runs.iter();
        runs.filter(|r| thick(self.curve, r, self.thin) > 1).count()
    }

    pub(super) fn cover_tubes(&self, cover: &mut Cover) {
        for run in &self.curve.runs {
            let points = self.curve.run_points(run);
            strokes(&points[..thick(self.curve, run, self.thin)], cover);
        }
    }

    /// Covers the sticks, `wide` times their width.
    pub(super) fn cover_sticks(&self, wide: f64, cover: &mut Cover) {
        self.sticks.cover(wide, cover);
    }

    /// Its sticks `wide` times their width, and its tubes from the last point
    /// of each run that is at least `limb` in radius, or from its foot.
    pub(super) fn mesh(&self, wide: f64, ages: BarkAges, limb: f64) -> StepWood {
        let mut out = StepWood::default();
        for r in &self.curve.runs {
            let from = thick(self.curve, r, limb).saturating_sub(1);
            let points = &self.curve.run_points(r)[from..thick(self.curve, r, self.thin).max(from)];
            if points.len() < 2 {
                continue;
            }
            let sides = sides(r.largest_radius.min(limb), self.stray);
            let first = out.sky_visibility.len();
            for k in simpler(points, self.stray) {
                let p = &points[k];
                let sky = f64::from(p.sky_visibility);
                ring(&mut out, p.centre, [p.normal, p.binormal], p.radius, sides);
                shade(
                    &mut out,
                    ages.codes(p.radius, p.centre.y, r.dead),
                    sky,
                    sides,
                );
            }
            strip(&mut out, first, sides);
        }
        for (k, s) in self.sticks.0.iter().enumerate() {
            let few = self.sticks.0.len() < FEW;
            let (s, leader) = (&s.twig, s.leader);
            if few || leader {
                // Three flat sides, as far from the middle as makes them as
                // wide as a round twig on average over a turn.
                let half = s.half * wide * PI / 3.0;
                let out_by = half / 3.0f64.sqrt();
                for side in 0..3 {
                    ribbon(
                        &mut out,
                        s,
                        [half, out_by],
                        TAU / 3.0 * f64::from(side) + FRAC_PI_2,
                        ages,
                    );
                }
                continue;
            }
            let half = s.half * wide * FRAC_PI_2;
            ribbon(&mut out, s, [half, 0.0], GOLDEN * k as f64, ages);
        }
        out
    }
}

/// Covers all the wood of a tree, at its own width.
pub(super) fn cover_whole(curve: &Curve, cover: &mut Cover) {
    cover_runs(curve, |_| true, cover);
}

/// Covers the runs whose largest radius is `of` those asked for.
pub(super) fn cover_runs(curve: &Curve, of: impl Fn(f64) -> bool, cover: &mut Cover) {
    for run in curve.runs.iter().filter(|r| of(r.largest_radius)) {
        strokes(curve.run_points(run), cover);
    }
}

fn strokes(points: &[CurvePoint], cover: &mut Cover) {
    for pair in points.windows(2) {
        let [a, b] = [pair[0], pair[1]];
        if a.centre.y.max(b.centre.y) > 0.0 {
            cover.stroke(a.centre, b.centre, [a.radius, b.radius]);
        }
    }
}

/// The one of `twigs` that ends highest.
pub(super) fn highest(twigs: &[Stretch]) -> u32 {
    let height = |&i: &usize| twigs[i].ends[1].y;
    let top = (0..twigs.len()).max_by(|a, b| height(a).total_cmp(&height(b)));
    top.map_or(0, |i| i as u32)
}

pub(super) enum Fit {
    Keep,
    Halve,
    /// Fit this run and its neighbours separately at the same box size.
    Separate(usize),
}

/// Hands `take` the twigs of each box of `size`, with the size and how many
/// times as wide a box may be there. Twigs that lie in one place, as the feet of two
/// opposite shoots do, no box can part: each comes alone, and is to be taken.
pub(super) fn parted(all: &[Stretch], size: f64, mut take: impl FnMut(&[u32], f64, f64) -> Fit) {
    let middle = |i: u32| all[i as usize].ends[0].lerp(all[i as usize].ends[1], 0.5);
    let every: Vec<u32> = (0..all.len() as u32).collect();
    let halved = |group: &[u32], size: f64| {
        let middles: Vec<Vec3> = group.iter().map(|&i| middle(i)).collect();
        let sky = |i: u32| all[group[i as usize] as usize].sky;
        let (order, parts) = boxes(&middles, sky, size);
        let part = |at: Range<usize>| order[at].iter().map(|&i| group[i as usize]).collect();
        let parts = parts.into_iter().rev().map(|at| (part(at), size));
        parts.collect::<Vec<(Vec<u32>, f64)>>()
    };
    let mut left = halved(&every, size);
    while let Some((group, size)) = left.pop() {
        let wide = deep(group.iter().map(|&i| all[i as usize].sky));
        match take(&group, size, wide) {
            Fit::Keep => continue,
            Fit::Separate(run) => {
                let (leader, rest) = group.into_iter().partition(|&i| all[i as usize].run == run);
                left.push((rest, size));
                left.push((leader, size));
                continue;
            }
            Fit::Halve => {}
        }
        let (low, high) = extent(group.iter().map(|&i| middle(i)));
        if low.distance(high) > 0.0 {
            left.extend(halved(&group, size / 2.0));
        } else {
            for &i in &group {
                take(&[i], size, wide);
            }
        }
    }
}

/// The run a stick stands for, from where it comes into the box, `size` across,
/// to where it ends or, with `tips`, as far out as any there: the longest, or
/// in a box that is not parted the one with the most wood, since that may be the
/// trunk. In the box of the tree's highest twig, `top`, it is the run that ends
/// there, or a longer side twig would take the leader's place and lower the tree.
fn stick(all: &[Stretch], group: &[u32], top: u32, size: f64, gather: Gather) -> Stick {
    let at = |i: u32| &all[i as usize];
    let (mut ends, mut most, mut of) = ([at(group[0]).ends[0]; 2], 0.0, group[0]);
    for run in group.chunk_by(|&a, &b| at(a).run == at(b).run) {
        if run.contains(&top) {
            (ends, of) = ([at(run[0]).ends[0], at(top).ends[1]], top);
            break;
        }
        let chord = [at(run[0]).ends[0], at(run[run.len() - 1]).ends[1]];
        let much = if gather.parted {
            chord[0].distance_squared(chord[1])
        } else {
            run.iter().map(|&i| at(i).area()).sum()
        };
        if much > most {
            (ends, most, of) = (chord, much, run[0]);
        }
    }
    // It reaches as far out as any twig there, so no box loses its tips.
    let out = (ends[1] - ends[0]).normalized();
    let (mut past, mut length, mut area, mut sky) = (0.0f64, 1e-12, 0.0, 0.0);
    for &i in group {
        let s = at(i);
        past = past.max((s.ends[1] - ends[1]).dot(out));
        length += s.length();
        area += s.area();
        sky += s.length() * s.sky;
    }
    if gather.tips && !group.contains(&top) {
        ends[1] += out * past;
    }
    Stick {
        twig: TwigStick {
            ends,
            // A box whose twigs are all short stubs does not swell into a ball.
            half: area / ends[0].distance(ends[1]).max(size / 2.0),
            radius: area / length,
            sky: sky / length,
            run: at(of).run as u32,
            dead: at(of).dead,
        },
        leader: group.contains(&top),
    }
}

/// The sides a tube needs to stray at most `stray` from its circle.
fn sides(radius: f64, stray: f64) -> usize {
    let flat = (1.0 - stray / radius.max(stray)).max(0.0);
    (PI / flat.acos_fixed().max(0.05)).ceil().max(3.0) as usize
}

/// The points between which the run is straight and even to within `stray`,
/// its two ends among them.
pub(super) fn simpler(points: &[CurvePoint], stray: f64) -> Vec<usize> {
    let mut kept = vec![0];
    let mut open = vec![points.len() - 1];
    while let Some(&last) = open.last() {
        let first = kept[kept.len() - 1];
        let (a, b) = (&points[first], &points[last]);
        let chord = b.centre - a.centre;
        let off = |k: usize| {
            let p = &points[k];
            let along = (p.centre - a.centre).dot(chord) / chord.length_squared().max(1e-18);
            let t = along.clamp(0.0, 1.0);
            let bend = p.centre.distance(a.centre + chord * t);
            bend.max((p.radius - a.radius - (b.radius - a.radius) * t).abs())
        };
        let (mut far, mut most) = (first, stray);
        for k in first + 1..last {
            let by = off(k);
            if by > most {
                (far, most) = (k, by);
            }
        }
        if far > first {
            open.push(far);
        } else {
            kept.push(last);
            open.pop();
        }
    }
    kept
}

/// A ring of `sides` vertices. It stands out from the circle as far as makes
/// it as wide as the circle on average over a turn.
fn ring(out: &mut StepWood, centre: Vec3, across: [Vec3; 2], radius: f64, sides: usize) {
    let part = PI / sides as f64;
    let radius = radius * part / part.sin_fixed();
    for k in 0..sides {
        let (sin, cos) = (2.0 * part * k as f64).sin_cos_fixed();
        let outward = across[0] * cos + across[1] * sin;
        super::push(&mut out.positions, centre + outward * radius);
        super::push_normal(&mut out.normals, outward, 1.0);
    }
}

/// A flat strip along a twig, `half` as wide as it is and `out_by` off its
/// middle the way it faces. A strip as wide as a round twig is on average over
/// a turn stands for one: each is turned another way, so that many together
/// look the same from any side, and face together every way round ones do.
fn ribbon(
    out: &mut StepWood,
    stick: &TwigStick,
    [half, out_by]: [f64; 2],
    turn: f64,
    ages: BarkAges,
) {
    let first = out.sky_visibility.len();
    let along = (stick.ends[1] - stick.ends[0]).normalized();
    let (sin, cos) = turn.sin_cos_fixed();
    let side = along.perpendicular() * cos + along.cross(along.perpendicular()) * sin;
    let face = along.cross(side);
    for end in stick.ends {
        for edge in [-side, side] {
            super::push(&mut out.positions, end + edge * half + face * out_by);
            super::push_normal(&mut out.normals, face, 1.0);
        }
        shade(
            out,
            ages.codes(stick.radius, end.y, stick.dead),
            stick.sky,
            2,
        );
    }
    let corners = [0, 2, 1, 1, 2, 3].map(|corner| (first + corner) as u32);
    out.indices.extend(corners);
}

fn shade(out: &mut StepWood, ages: [u8; 2], sky: f64, count: usize) {
    let filled = out.sky_visibility.len() + count;
    out.bark_ages.extend(ages.iter().cycle().take(2 * count));
    out.sky_visibility
        .resize(filled, (sky * 255.0).round() as u8);
}

/// Joins the rings from vertex `first` on, each to the next.
fn strip(out: &mut StepWood, first: usize, sides: usize) {
    for at in first..out.sky_visibility.len() - sides {
        let k = (at - first) % sides;
        let next = if k + 1 == sides {
            at + 1 - sides
        } else {
            at + 1
        };
        let quad = [at, next, at + sides, next, next + sides, at + sides];
        out.indices.extend(quad.map(|i| i as u32));
    }
}

#[cfg(test)]
mod tests;
