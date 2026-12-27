//! A tree's branches as the solver bends them: each swept run of the wood is
//! one, from its socket to its tip, and so is a limb swept in several pieces
//! too short to bend one by one. They are named so that a branch follows the
//! one that bears it and stands beside its siblings.
use super::{damage::LimbSample, math::V3};
use crate::surface::{Curve, CurvePoint, CurveRun, TrunkCollar};
use std::iter::successors;

/// No branch or limb.
pub(super) const NONE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub(super) struct Branch {
    /// The run its base is on, where its pieces start in `Branches::runs` and
    /// how many there are.
    pub(super) run: u32,
    first: u32,
    pieces: u32,
    /// The branch that bears it, or `NONE` on the ground.
    pub(super) parent: u32,
    /// `0` a trunk, `1` a bough on it, and so on outward.
    pub(super) order: u32,
    pub(super) trunk: bool,
    pub(super) root: bool,
    pub(super) aerial: bool,
    pub(super) pivot: V3,
    /// Its axis: the unit chord from its base to its tip, and its length.
    pub(super) dir: V3,
    pub(super) len: f32,
    pub(super) radius: f32,
    /// How far from its base anything it bears can stand, in metres.
    pub(super) reach: f32,
    /// The first branch it bears and how many, and whether one is a shoot.
    pub(super) kids: u32,
    pub(super) borne: u32,
    pub(super) bears: bool,
    /// Whether it bends as a beam of its own where a contact presses it. A
    /// socket's short piece stands on its bearer as a block, a root is in the
    /// ground, and a fine shoot with none on it is one of its bearer's twigs.
    pub(super) bends: bool,
}

/// The least length of a beam, in radii of its wood: five times its depth.
const SLENDER: f32 = 10.0;
/// The largest radius of a shoot that bears none and is still a twig, in
/// metres: the twig flex turns wood by where it hangs, not by its girth.
const TWIG: f32 = 0.002;

impl Branch {
    pub(super) fn tip(&self) -> V3 {
        self.pivot.add(self.dir.scale(self.len))
    }

    /// The branch swept in `pieces`, base to tip.
    fn of(curve: &Curve, pieces: &[u32], parent: u32, order: u32, grounded: bool) -> Self {
        let run = &curve.runs[pieces[0] as usize];
        let end = &curve.runs[pieces[pieces.len() - 1] as usize];
        let mut pivot = curve.run_points(run).first().map_or(V3::ZERO, narrow);
        // Surface roots hold the trunk's hinge at the ground.
        if grounded && run.trunk && pivot.1 < 0.0 {
            pivot.1 = 0.0;
        }
        let tip = curve.run_points(end).last().map_or(pivot, narrow);
        let chord = tip.sub(pivot);
        let long = chord.len();
        let len = long.max(0.08);
        let girths = pieces
            .iter()
            .map(|&p| curve.runs[p as usize].largest_radius);
        let radius = (girths.fold(0.0, f64::max) as f32).max(0.001);
        let trunk = run.trunk || (!run.root && parent == NONE);
        Self {
            run: pieces[0],
            first: 0,
            pieces: pieces.len() as u32,
            parent,
            order: if trunk { 0 } else { order },
            trunk,
            root: run.root,
            aerial: run.aerial,
            pivot,
            dir: if long > 1e-4 {
                chord.scale(1.0 / long)
            } else {
                V3::Y
            },
            len,
            radius,
            reach: len,
            kids: 0,
            borne: 0,
            bears: false,
            bends: !run.root && long > SLENDER * radius,
        }
    }
}

/// Every branch, breadth first from the ground.
#[derive(Debug, Default)]
pub(super) struct Branches {
    pub(super) list: Vec<Branch>,
    /// The branch of each run.
    pub(super) of_run: Vec<u32>,
    /// Every branch's pieces, base to tip, one branch after another.
    runs: Vec<u32>,
}

/// Each run's children, one list after another.
struct Kids {
    start: Vec<u32>,
    list: Vec<u32>,
}

impl Kids {
    fn read(runs: &[CurveRun]) -> Self {
        let mut start = vec![0u32; runs.len() + 1];
        let borne = || (0..runs.len()).filter_map(|i| Some((i, parent(runs, i)?)));
        borne().for_each(|(_, p)| start[p + 1] += 1);
        for i in 1..start.len() {
            start[i] += start[i - 1];
        }
        let mut at = start.clone();
        let mut list = vec![0; start[runs.len()] as usize];
        for (i, p) in borne() {
            list[at[p] as usize] = i as u32;
            at[p] += 1;
        }
        Self { start, list }
    }

    fn of(&self, run: usize) -> &[u32] {
        &self.list[self.start[run] as usize..self.start[run + 1] as usize]
    }

    /// The run that carries on the limb `run` is a piece of: the thickest that
    /// starts where it ends.
    fn next(&self, curve: &Curve, run: u32) -> Option<u32> {
        let kids = self.of(run as usize);
        kids.first()?;
        let end = curve.run_points(&curve.runs[run as usize]).last()?;
        let on = |&kid: &u32| {
            let kid = &curve.runs[kid as usize];
            let foot = curve.run_points(kid).first();
            !kid.root && foot.is_some_and(|p| (p.centre - end.centre).length() <= end.radius)
        };
        let girth = |run: u32| curve.runs[run as usize].largest_radius;
        let on = kids.iter().copied().filter(on);
        on.max_by(|&a, &b| girth(a).total_cmp(&girth(b)))
    }
}

fn parent(runs: &[CurveRun], run: usize) -> Option<usize> {
    let p = runs[run].parent as usize;
    (p < runs.len() && p != run).then_some(p)
}

fn narrow(p: &CurvePoint) -> V3 {
    V3(p.centre.x as f32, p.centre.y as f32, p.centre.z as f32)
}

fn girth(p: &CurvePoint) -> f32 {
    (p.radius as f32).max(0.0005)
}

/// Radians a newton square to the middle of a beam turns it by from there on,
/// on wood of one pascal: the bending moment over the stiffness `πr⁴/4` of each
/// length between its base and the push. `wood` is its points and their radii,
/// base to tip.
pub(super) fn slack(wood: impl Iterator<Item = (V3, f32)>, base: V3, dir: V3, len: f32) -> f32 {
    let arm = 0.5 * len;
    let mut give = 0.0;
    let mut before: Option<(f32, f32)> = None;
    for (at, radius) in wood {
        let along = at.sub(base).dot(dir).clamp(0.0, arm);
        if let Some((from, thick)) = before {
            let (step, r) = ((along - from).max(0.0), 0.5 * (thick + radius));
            give += step * (arm - 0.5 * (along + from)) / r.powi(4);
        }
        before = Some((along, radius));
    }
    give * 4.0 / std::f32::consts::PI
}

impl Branches {
    pub(super) fn read(curve: &Curve) -> Self {
        let runs = &curve.runs;
        let kids = Kids::read(runs);
        let grounded = runs.iter().any(|r| r.root && !r.aerial);
        let mut all = Self {
            list: Vec::with_capacity(runs.len()),
            of_run: vec![NONE; runs.len()],
            runs: Vec::with_capacity(runs.len()),
        };
        let ground = (0..runs.len()).filter(|&i| parent(runs, i).is_none());
        for run in ground {
            all.push(curve, &kids, run as u32, NONE, grounded);
        }
        let (mut at, mut adrift) = (0, 0);
        loop {
            if at == all.list.len() {
                // A run whose parents only name each other stands alone.
                let Some(run) = (adrift..runs.len()).find(|&i| all.of_run[i] == NONE) else {
                    break;
                };
                adrift = run + 1;
                all.push(curve, &kids, run as u32, NONE, grounded);
            }
            all.list[at].kids = all.list.len() as u32;
            for piece in all.pieces(at) {
                for &kid in kids.of(all.runs[piece] as usize) {
                    if all.of_run[kid as usize] != NONE {
                        continue;
                    }
                    all.list[at].bears |= !runs[kid as usize].root;
                    all.list[at].borne += 1;
                    all.push(curve, &kids, kid, at as u32, grounded);
                }
            }
            at += 1;
        }
        let list = &mut all.list;
        // Reach, from the tips in: the lever arm of a branch and all it bears.
        for i in (0..list.len()).rev() {
            list[i].bends &= list[i].bears || list[i].radius > TWIG;
            let b = list[i];
            if b.parent != NONE && !b.aerial {
                let bearer = &mut list[b.parent as usize];
                let far = b.pivot.sub(bearer.pivot).len() + b.reach;
                bearer.reach = bearer.reach.max(far);
            }
        }
        all
    }

    /// Adds the branch that starts with `run` on branch `parent`. A borne run
    /// too short for a beam takes in the short ones that carry it on, when
    /// together they are long enough for one: a limb is judged by its whole
    /// length, however many pieces it is swept in.
    fn push(&mut self, curve: &Curve, kids: &Kids, run: u32, parent: u32, grounded: bool) {
        let (id, first) = (self.list.len() as u32, self.runs.len());
        let order = match parent {
            NONE => 0,
            p => self.list[p as usize].order + 1,
        };
        let of = |pieces: &[u32]| Branch::of(curve, pieces, parent, order, grounded);
        self.runs.push(run);
        let mut branch = of(&[run]);
        if !branch.bends && !branch.trunk && !branch.root {
            let next = |&run: &u32| {
                let free = |&n: &u32| self.of_run[n as usize] == NONE && !of(&[n]).bends;
                kids.next(curve, run).filter(free)
            };
            if let Some(second) = next(&run) {
                self.runs.extend(successors(Some(second), next));
                let whole = of(&self.runs[first..]);
                if whole.bends {
                    branch = whole;
                } else {
                    self.runs.truncate(first + 1);
                }
            }
        }
        branch.first = first as u32;
        let pieces = &self.runs[first..];
        pieces.iter().for_each(|&r| self.of_run[r as usize] = id);
        self.list.push(branch);
    }

    /// Where the pieces of branch `id` are in `runs`.
    fn pieces(&self, id: usize) -> std::ops::Range<usize> {
        let b = &self.list[id];
        b.first as usize..(b.first + b.pieces) as usize
    }

    /// The points of branch `id`, base to tip.
    fn wood<'a>(&'a self, curve: &'a Curve, id: usize) -> impl Iterator<Item = &'a CurvePoint> {
        let runs = self.runs[self.pieces(id)].iter();
        runs.flat_map(|&run| curve.run_points(&curve.runs[run as usize]))
    }

    /// The radius round its chord that branch `id`'s own wood stays within.
    pub(super) fn core(&self, curve: &Curve, id: usize) -> f32 {
        let b = &self.list[id];
        let run = &curve.runs[b.run as usize];
        self.wood(curve, id).fold(0.0f32, |core, pt| {
            let rel = narrow(pt).sub(b.pivot);
            let along = rel.dot(b.dir).clamp(0.0, b.len);
            let off = rel.sub(b.dir.scale(along)).len();
            core.max(off + skin(curve, run, pt))
        })
    }

    /// `slack` of the wood of branch `id`.
    pub(super) fn slack(&self, curve: &Curve, id: usize) -> f32 {
        let b = &self.list[id];
        slack(
            self.wood(curve, id).map(|pt| (narrow(pt), girth(pt))),
            b.pivot,
            b.dir,
            b.len,
        )
    }

    /// The wood of branch `id` at each share of its length, for a strike.
    pub(super) fn profile(&self, curve: &Curve, id: usize) -> Vec<LimbSample> {
        let mut arc = 0.0f32;
        let mut before: Option<V3> = None;
        let mut profile: Vec<LimbSample> = Vec::new();
        for pt in self.wood(curve, id) {
            let pos = narrow(pt);
            arc += before.map_or(0.0, |b| pos.sub(b).len());
            before = Some(pos);
            profile.push(LimbSample {
                pos,
                radius: girth(pt),
                frac: arc,
            });
        }
        let last = profile.len().saturating_sub(1).max(1) as f32;
        for (k, s) in profile.iter_mut().enumerate() {
            s.frac = if arc > 1e-6 {
                s.frac * (1.0 / arc)
            } else {
                k as f32 / last
            };
        }
        profile
    }
}
/// The most a point's wood stands out from its centre, never less than the
/// surface it is drawn with: its radius, on a trunk every buttress rib's
/// whole amplitude below its rise, and the lobes of its section.
pub(super) fn skin(curve: &Curve, run: &CurveRun, pt: &CurvePoint) -> f32 {
    let ribs = if run.trunk {
        let below = |c: &&TrunkCollar| pt.centre.y < f64::from(c.rise);
        let squared = |c: &TrunkCollar| f64::from(c.amplitude).powi(2);
        curve.collars.iter().filter(below).map(squared).sum::<f64>()
    } else {
        0.0
    };
    ((pt.radius + ribs.sqrt()) * curve.lobe()) as f32
}
