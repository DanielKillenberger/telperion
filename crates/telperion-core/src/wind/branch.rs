//! A tree's branches as the solver bends them. The wood is swept in runs, and
//! one branch is often several: a short piece out of its socket, then the
//! shoot, and a piece more at every bend one tangent cannot follow. A hinge
//! at each of those bends nothing a person sees, so the runs that go on from
//! one another's ends are one branch here, with one base and one tip, as far
//! as one straight lever can stand for them.
use super::{damage::LimbSample, math::V3};
use crate::surface::{Curve, CurvePoint, CurveRun, TrunkCollar};

/// No branch, run or limb.
pub(super) const NONE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub(super) struct Branch {
    /// The first of its runs; `Branches::next` names the ones after it.
    run: u32,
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
    /// The branches it bears are `kids` onward: first the `bearing` ones
    /// that bear others in turn, then the rest of the `borne`.
    pub(super) kids: u32,
    pub(super) bearing: u32,
    pub(super) borne: u32,
}

impl Branch {
    pub(super) fn tip(&self) -> V3 {
        self.pivot.add(self.dir.scale(self.len))
    }
}

/// Every branch, each after the one that bears it and beside its siblings.
#[derive(Debug, Default)]
pub(super) struct Branches {
    pub(super) list: Vec<Branch>,
    /// The branch each run belongs to.
    pub(super) of_run: Vec<u32>,
    /// The run each run goes on in, or `NONE` at a tip.
    next: Vec<u32>,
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
}

fn parent(runs: &[CurveRun], run: usize) -> Option<usize> {
    let p = runs[run].parent as usize;
    (p < runs.len() && p != run).then_some(p)
}

fn narrow(p: &CurvePoint) -> V3 {
    V3(p.centre.x as f32, p.centre.y as f32, p.centre.z as f32)
}

/// The thickest of `kids` that starts where `run` ends, or `NONE`. A trunk
/// and a root are their own.
fn next(curve: &Curve, run: &CurveRun, kids: &[u32]) -> u32 {
    let plain = |r: &CurveRun| !r.trunk && !r.root && !r.aerial;
    let Some(end) = curve.run_points(run).last().filter(|_| plain(run)) else {
        return NONE;
    };
    let goes_on = |k: &&u32| {
        let kid = &curve.runs[**k as usize];
        let start = curve.run_points(kid).first();
        plain(kid) && start.is_some_and(|p| (p.centre - end.centre).length() <= end.radius)
    };
    let girth = |k: &u32| curve.runs[*k as usize].largest_radius;
    let thickest = |a: &&u32, b: &&u32| girth(a).total_cmp(&girth(b));
    let on = kids.iter().filter(goes_on).max_by(thickest);
    on.copied().unwrap_or(NONE)
}

/// Whether `wood` and `more` after it stay near the chord from the first of
/// their points to the last: within `bow` of its length or their own radius.
fn straight(wood: &[V3], more: &[CurvePoint], bow: f32, thick: f32) -> bool {
    let (Some(base), Some(tip)) = (wood.first(), more.last().map(narrow)) else {
        return true;
    };
    let chord = tip.sub(*base);
    let bow = (bow * chord.len()).max(thick);
    let near = |p: V3| {
        let rel = p.sub(*base);
        let along = (rel.dot(chord) / chord.len_sq().max(1e-12)).clamp(0.0, 1.0);
        rel.sub(chord.scale(along)).len_sq() <= bow * bow
    };
    wood.iter().copied().all(near) && more.iter().map(narrow).all(near)
}

impl Branches {
    /// The branches of `curve`, breadth first from the ground. A `bow` parts
    /// one where its wood would stand farther than that share of its chord's
    /// length from the chord.
    pub(super) fn read(curve: &Curve, bow: Option<f32>) -> Self {
        let runs = &curve.runs;
        let kids = Kids::read(runs);
        let on = |i: usize| next(curve, &runs[i], kids.of(i));
        let mut all = Self {
            list: Vec::new(),
            of_run: vec![NONE; runs.len()],
            next: (0..runs.len()).map(on).collect(),
        };
        if let Some(bow) = bow {
            all.part(curve, bow);
        }
        // Surface roots hold the trunk's hinge at the ground.
        let grounded = runs.iter().any(|r| r.root && !r.aerial);
        for run in (0..runs.len()).filter(|&i| parent(runs, i).is_none()) {
            all.push(curve, run, NONE, grounded);
        }
        let mut borne: Vec<u32> = Vec::new();
        let (mut at, mut adrift) = (0, 0);
        loop {
            if at == all.list.len() {
                // A run whose parents only name each other stands alone.
                let Some(run) = (adrift..runs.len()).find(|&i| all.of_run[i] == NONE) else {
                    break;
                };
                adrift = run + 1;
                all.push(curve, run, NONE, grounded);
            }
            borne.clear();
            for run in all.pieces(at) {
                let kids = kids.of(run).iter().copied();
                borne.extend(kids.filter(|&k| all.of_run[k as usize] == NONE));
            }
            let first = all.list.len() as u32;
            let bears = |run: u32| {
                let mut wood = all.from(run as usize);
                let shoot = |k: &u32| !runs[*k as usize].root;
                wood.any(|p| kids.of(p).iter().any(|k| *k != all.next[p] && shoot(k)))
            };
            // Stable, so each kind keeps the order it grew in.
            borne.sort_by_cached_key(|&k| runs[k as usize].root || !bears(k));
            let bearing = borne.partition_point(|&k| !runs[k as usize].root && bears(k));
            for &run in &borne {
                all.push(curve, run as usize, at as u32, grounded);
            }
            let branch = &mut all.list[at];
            (branch.kids, branch.bearing) = (first, bearing as u32);
            branch.borne = borne.len() as u32;
            at += 1;
        }
        all.measure();
        all
    }

    /// Parts the runs that go on from one another wherever the wood so far
    /// and the next run would bow too far from one chord.
    fn part(&mut self, curve: &Curve, bow: f32) {
        let mut heads = vec![true; self.next.len()];
        let on = self.next.iter().filter(|&&n| n != NONE);
        on.for_each(|&n| heads[n as usize] = false);
        let mut wood: Vec<V3> = Vec::new();
        for head in (0..heads.len()).filter(|&i| heads[i]) {
            wood.clear();
            let mut run = head;
            loop {
                wood.extend(curve.run_points(&curve.runs[run]).iter().map(narrow));
                let next = self.next[run];
                if next == NONE {
                    break;
                }
                let more = curve.run_points(&curve.runs[next as usize]);
                let thick = curve.runs[run].largest_radius as f32;
                if !straight(&wood, more, bow, thick) {
                    self.next[run] = NONE;
                    wood.clear();
                }
                run = next as usize;
            }
        }
    }

    fn push(&mut self, curve: &Curve, run: usize, parent: u32, grounded: bool) {
        let id = self.list.len() as u32;
        let first = &curve.runs[run];
        let mut last = run;
        let mut piece = run as u32;
        while piece != NONE && self.of_run[piece as usize] == NONE {
            self.of_run[piece as usize] = id;
            last = piece as usize;
            piece = self.next[last];
        }
        let points = curve.run_points(first);
        let mut pivot = points.first().map_or(V3::ZERO, narrow);
        if grounded && first.trunk && pivot.1 < 0.0 {
            pivot.1 = 0.0;
        }
        let end = curve.run_points(&curve.runs[last]).last();
        let chord = end.map_or(pivot, narrow).sub(pivot);
        let long = chord.len();
        let len = long.max(0.08);
        let trunk = first.trunk || (!first.root && parent == NONE);
        self.list.push(Branch {
            run: run as u32,
            parent,
            order: match parent {
                _ if trunk => 0,
                NONE => 0,
                p => self.list[p as usize].order + 1,
            },
            trunk,
            root: first.root,
            aerial: first.aerial,
            pivot,
            dir: if long > 1e-4 {
                chord.scale(1.0 / long)
            } else {
                V3::Y
            },
            len,
            radius: (first.largest_radius as f32).max(0.001),
            reach: len,
            kids: 0,
            bearing: 0,
            borne: 0,
        });
    }

    /// Reach, from the tips in: the lever arm of a branch and all it bears.
    fn measure(&mut self) {
        for i in (0..self.list.len()).rev() {
            let b = self.list[i];
            if b.parent != NONE && !b.aerial {
                let bearer = &mut self.list[b.parent as usize];
                let far = b.pivot.sub(bearer.pivot).len() + b.reach;
                bearer.reach = bearer.reach.max(far);
            }
        }
    }

    fn from(&self, run: usize) -> impl Iterator<Item = usize> + '_ {
        let on = |&run: &usize| Some(self.next[run] as usize).filter(|&n| n != NONE as usize);
        std::iter::successors(Some(run), on)
    }

    /// The runs of branch `id`, base to tip.
    pub(super) fn pieces(&self, id: usize) -> impl Iterator<Item = usize> + '_ {
        let mine = move |&run: &usize| self.of_run[run] == id as u32;
        self.from(self.list[id].run as usize).take_while(mine)
    }

    /// The wood of branch `id`, base to tip: each point and its run.
    fn wood<'a>(
        &'a self,
        curve: &'a Curve,
        id: usize,
    ) -> impl Iterator<Item = (&'a CurveRun, &'a CurvePoint)> + 'a {
        self.pieces(id).flat_map(move |run| {
            let run = &curve.runs[run];
            curve.run_points(run).iter().map(move |p| (run, p))
        })
    }

    /// The radius round its chord that branch `id`'s own wood stays within.
    pub(super) fn core(&self, curve: &Curve, id: usize) -> f32 {
        let b = &self.list[id];
        self.wood(curve, id).fold(0.0f32, |core, (run, pt)| {
            let rel = narrow(pt).sub(b.pivot);
            let along = rel.dot(b.dir).clamp(0.0, b.len);
            let off = rel.sub(b.dir.scale(along)).len();
            core.max(off + skin(curve, run, pt))
        })
    }

    /// Radians a newton square to the middle of branch `id` turns its wood by
    /// from there on: the bending moment over the stiffness `E·πr⁴/4` of each
    /// length between its base and the push, for wood of `youngs` pascals.
    pub(super) fn give(&self, curve: &Curve, id: usize, youngs: f32) -> f32 {
        let b = &self.list[id];
        let arm = 0.5 * b.len;
        let mut give = 0.0;
        let mut before: Option<(f32, f32)> = None;
        for (_, pt) in self.wood(curve, id) {
            let along = narrow(pt).sub(b.pivot).dot(b.dir).clamp(0.0, arm);
            let radius = (pt.radius as f32).max(0.0005);
            if let Some((from, thick)) = before {
                let (step, r) = ((along - from).max(0.0), 0.5 * (thick + radius));
                give += step * (arm - 0.5 * (along + from)) / r.powi(4);
            }
            before = Some((along, radius));
        }
        give * 4.0 / (std::f32::consts::PI * youngs)
    }

    /// The wood of branch `id` at each share of its length, for a strike.
    pub(super) fn profile(&self, curve: &Curve, id: usize) -> Vec<LimbSample> {
        let mut arc = 0.0f32;
        let mut before: Option<V3> = None;
        let mut profile: Vec<LimbSample> = Vec::new();
        for (_, pt) in self.wood(curve, id) {
            let pos = narrow(pt);
            arc += before.map_or(0.0, |b| pos.sub(b).len());
            before = Some(pos);
            profile.push(LimbSample {
                pos,
                radius: (pt.radius as f32).max(0.0005),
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
