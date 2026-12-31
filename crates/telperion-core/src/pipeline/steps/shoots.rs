//! Fewer of a tree's twigs that still hang together: in each box the longest
//! is kept with all it grows from, down to the thick wood, each bent as it
//! is. Those kept in a box are as much wider as makes them all of its twigs.
use super::{
    twigs::TwigStick,
    wood::{highest, parted, simpler, Fit, Sticks, Stretch},
};
use crate::{
    math::Vec3,
    surface::{Curve, CurveRun},
};

/// The twigs of a tree, and where each grows from.
pub(super) struct Shoots<'a> {
    curve: &'a Curve,
    pub(super) twigs: Vec<Stretch>,
    /// The highest of them.
    top: u32,
    /// The thin run each run grows from, and the point of it just past there.
    from: Vec<Option<(usize, usize)>>,
}

/// How far `p` lies from the line between `a` and `b`.
fn off(p: Vec3, a: Vec3, b: Vec3) -> f64 {
    let along = b - a;
    let t = (p - a).dot(along) / along.length_squared().max(1e-18);
    p.distance(a + along * t.clamp(0.0, 1.0))
}

impl<'a> Shoots<'a> {
    /// The runs of `curve` whose largest radius is `twig`.
    pub(super) fn new(curve: &'a Curve, twig: impl Fn(f64) -> bool) -> Self {
        let twigs = Sticks::stretches(curve, |run| match twig(run.largest_radius) {
            true => 0,
            false => usize::MAX,
        });
        let from = |run: &CurveRun| {
            let bearer = curve.runs.get(run.parent as usize)?;
            let foot = curve.run_points(run).first()?.centre;
            let points = curve.run_points(bearer);
            let away = |k: usize| off(foot, points[k - 1].centre, points[k].centre);
            let nearest = (1..points.len()).min_by(|&a, &b| away(a).total_cmp(&away(b)));
            (twig(bearer.largest_radius)).then_some((run.parent as usize, nearest?))
        };
        let thin = |run: &'a CurveRun| twig(run.largest_radius).then_some(run);
        Self {
            curve,
            top: highest(&twigs),
            twigs,
            from: curve.runs.iter().map(|r| from(thin(r)?)).collect(),
        }
    }

    /// The longest of each box of `size` and all it grows from. They stray at
    /// most `stray` from the twigs they are, and none is wider than `thin` in
    /// half width unless it is by itself: a box that would ask for more is
    /// halved.
    pub(super) fn kept(&self, size: f64, thin: f64, stray: f64) -> Vec<TwigStick> {
        // The boxes, and how far each run is kept: up to which of its points.
        let mut boxes = Vec::new();
        let mut kept = vec![0; self.curve.runs.len()];
        parted(&self.twigs, size, |group, _, wide| {
            let (longest, long) = self.longest(group);
            let fits = self.area(group) <= thin * wide * long || group.len() == 1;
            if !fits {
                return Fit::Halve;
            }
            self.keep(longest, &mut kept);
            boxes.push((group.to_vec(), wide));
            Fit::Keep
        });
        // Half as wide as each stretch is then, by the point it ends in.
        let mut half = vec![0.0; self.curve.points.len()];
        for (group, wide) in &boxes {
            let drawn =
                |&&i: &&u32| self.twigs[i as usize].point <= kept[self.twigs[i as usize].run];
            let here: Vec<u32> = group.iter().filter(drawn).copied().collect();
            let share = self.area(group) / self.area(&here).max(1e-12);
            for i in here {
                let s = &self.twigs[i as usize];
                let own = (s.radii[0] + s.radii[1]) / 2.0;
                let at = self.curve.runs[s.run].first as usize + s.point;
                half[at] = (own * share).min((thin * wide).max(own));
            }
        }
        let mut sticks = Vec::new();
        for (run, &upto) in kept.iter().enumerate().filter(|(_, &upto)| upto > 0) {
            self.bent(run, upto, stray, &half, &mut sticks);
        }
        sticks
    }

    fn area(&self, group: &[u32]) -> f64 {
        group.iter().map(|&i| self.twigs[i as usize].area()).sum()
    }

    /// The last stretch of the longest of a box's twigs, and how long it is
    /// there. In the box of the tree's highest it is of that one, or a longer
    /// side twig would take the leader's place and lower the tree.
    fn longest(&self, group: &[u32]) -> (u32, f64) {
        let at = |i: u32| &self.twigs[i as usize];
        let mut most = (group[0], 0.0);
        for run in group.chunk_by(|&a, &b| at(a).run == at(b).run) {
            let long = run.iter().map(|&i| at(i).length()).sum();
            // One that droops past its highest point keeps its tip.
            let last = run[run.len() - 1];
            if run.contains(&self.top) {
                return (last, long);
            }
            if long > most.1 {
                most = (last, long);
            }
        }
        most
    }

    /// Keeps the twig that `last` is of up to there, and what it grows from.
    fn keep(&self, last: u32, kept: &mut [usize]) {
        let last = &self.twigs[last as usize];
        let mut next = Some((last.run, last.point));
        while let Some((run, upto)) = next.filter(|&(run, upto)| kept[run] < upto) {
            kept[run] = upto;
            next = self.from[run];
        }
    }

    /// The first `upto` stretches of `run` in as few straight ones as stray at
    /// most `stray`, each as wide as those it takes the place of.
    fn bent(&self, run: usize, upto: usize, stray: f64, half: &[f64], out: &mut Vec<TwigStick>) {
        let r = &self.curve.runs[run];
        let points = &self.curve.run_points(r)[..=upto];
        for pair in simpler(points, stray).windows(2) {
            let (a, b) = (&points[pair[0]], &points[pair[1]]);
            if a.centre.y.max(b.centre.y) <= 0.0 {
                continue;
            }
            let (mut long, mut wide, mut thick, mut sky) = (1e-12, 0.0, 0.0, 0.0);
            for k in pair[0] + 1..=pair[1] {
                let length = points[k - 1].centre.distance(points[k].centre);
                long += length;
                wide += length * half[r.first as usize + k];
                thick += length * (points[k - 1].radius + points[k].radius) / 2.0;
                sky += length * f64::from(points[k].sky_visibility);
            }
            out.push(TwigStick {
                ends: [a.centre, b.centre],
                half: wide / long,
                radius: thick / long,
                sky: sky / long,
                run: run as u32,
                dead: r.dead,
            });
        }
    }
}
